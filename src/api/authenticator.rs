use std::sync::Arc;

use reqwest::RequestBuilder;
use reqwest::{Client, redirect::Policy};
use serde::Serialize;
use tokio::sync::RwLock;
use url::Url;

use uuid::Uuid;

use anyhow::{Context, Result};

use crate::consts::*;
use crate::models::{Token, TokensPairs};
use crate::raw::auth::RawTokenResult;
use crate::utils::{self, random_hex};

struct AuthResult {
    pub code: String,
    pub cid: String,
}

// For code and cid
#[derive(Serialize)]
struct AuthQuery<'a> {
    #[serde(rename = "traceId")]
    trace_id: &'a str,
    support_scheme: &'static str,
    device_base_font_size: u8,
    access_type: &'static str,
    smcid: &'static str,
    enable_scheme_error_code: bool,
    method: &'static str,
    service_logo: &'static str,
    device_profile: &'static str,
    #[serde(rename = "PlatformPrivacyWs1")]
    platform_privacy_ws1: &'static str,
    ui: &'static str,
    elements_visibility: &'static str,
    #[serde(rename = "turnOnTrustedBrowser")]
    turn_on_trusted_browser: bool,
    client_id: &'static str,
    response_type: &'static str,
    scope: &'static str,
    redirect_uri: &'static str,
    service_entity: &'static str,
    duid: &'static str,
}

impl<'a> AuthQuery<'a> {
    fn new(trace_id: &'a str) -> Self {
        Self {
            trace_id,
            support_scheme: "sneiprls",
            device_base_font_size: 10,
            access_type: "offline",
            smcid: "psapp:signin:aos",
            enable_scheme_error_code: true,
            method: "SIGN_IN",
            service_logo: "ps",
            device_profile: "mobile",
            platform_privacy_ws1: "minimal",
            ui: "pr",
            elements_visibility: "no_aclink",
            turn_on_trusted_browser: true,
            client_id: CLIENT_ID,
            response_type: "code",
            scope: SCOPE,
            redirect_uri: REDIRECT_URI,
            service_entity: "urn:service-entity:psn",
            duid: DUID,
        }
    }
}

// For tokens
#[derive(Serialize)]
struct TokenForm<'a> {
    grant_type: &'static str,
    token_format: &'static str,
    scope: &'static str,
    support_scheme: &'static str,
    access_type: &'static str,
    enable_scheme_error_code: bool,
    service_logo: &'static str,
    elements_visibility: &'static str,
    #[serde(rename = "turnOnTrustedBrowser")]
    turn_on_trusted_browser: bool,

    #[serde(skip_serializing_if = "Option::is_none")]
    code: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    cid: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    redirect_uri: Option<&'static str>,

    #[serde(skip_serializing_if = "Option::is_none")]
    refresh_token: Option<&'a str>,
}

impl<'a> TokenForm<'a> {
    fn base(grant_type: &'static str) -> Self {
        Self {
            grant_type,
            token_format: "jwt",
            scope: SCOPE,
            support_scheme: "sneiprls",
            access_type: "offline",
            enable_scheme_error_code: true,
            service_logo: "ps",
            elements_visibility: "no_aclink",
            turn_on_trusted_browser: true,
            code: None,
            cid: None,
            redirect_uri: None,
            refresh_token: None,
        }
    }

    fn from_code(code: &'a str, cid: &'a str) -> Self {
        Self {
            code: Some(code),
            cid: Some(cid),
            redirect_uri: Some(REDIRECT_URI),
            ..Self::base("authorization_code")
        }
    }

    fn from_refresh(refresh_token: &'a str) -> Self {
        Self {
            refresh_token: Some(refresh_token),
            ..Self::base("refresh_token")
        }
    }
}

fn extract_code_and_cid(location: &str) -> Result<AuthResult> {
    let parsed = Url::parse(location)?;
    let mut code = None;
    let mut cid = None;

    for (key, value) in parsed.query_pairs() {
        match key.as_ref() {
            "code" => code = Some(value.into_owned()),
            "cid" => cid = Some(value.into_owned()),
            _ => {}
        }
    }

    Ok(AuthResult {
        code: code.context("Missing 'code' in redirect location (expired or invalid npsso)")?,
        cid: cid.context("Missing 'cid' in redirect location")?,
    })
}

async fn request_tokens(client: &Client, form: &TokenForm<'_>) -> Result<TokensPairs> {
    let raw: RawTokenResult = client
        .post(TOKEN_URL)
        .header("User-Agent", OAUTH_USER_AGENT)
        .header("Authorization", BASIC_AUTH)
        .form(form)
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;

    let now = utils::now_secs();

    Ok(TokensPairs {
        access_token: Token {
            token: raw.access_token,
            expires_at: now + raw.expires_in.saturating_sub(60),
        },
        refresh_token: Token {
            token: raw.refresh_token,
            expires_at: now + raw.refresh_token_expires_in.saturating_sub(60),
        },
    })
}

pub async fn token_from_npsso(npsso: &str) -> Result<TokensPairs> {
    let client = Client::builder().redirect(Policy::none()).build()?;

    let auth_response = client
        .get(AUTHORIZE_URL)
        .header("X-Requested-With", "com.scee.psxandroid")
        .header("cookie", format!("npsso={npsso}"))
        .query(&AuthQuery::new(&random_hex(8)))
        .send()
        .await?
        .error_for_status()?;

    let location = auth_response
        .headers()
        .get("location")
        .context("Missing 'Location' header")?
        .to_str()?;

    let result = extract_code_and_cid(location)?;
    request_tokens(&client, &TokenForm::from_code(&result.code, &result.cid)).await
}

pub async fn token_from_refresh(refresh_token: &str) -> Result<TokensPairs> {
    let client = Client::new();
    request_tokens(&client, &TokenForm::from_refresh(refresh_token)).await
}

fn add_common_headers(request: RequestBuilder, access_token: &str) -> RequestBuilder {
    request
        .header("user-agent", BASIC_USER_AGENT)
        .header("x-psn-request-id", Uuid::new_v4().to_string())
        .header("x-psn-sampled", "0")
        .header("x-psn-span-id", random_hex(8))
        .header("x-psn-trace-id", random_hex(8))
        .header("x-psn-app-ver", APP_VER)
        .header("authorization", format!("Bearer {}", access_token))
        .header("accept-language", "en-US")
}

#[derive(Clone)]
pub struct Authenticator {
    // To share tokens between cloned auth
    tokens: Arc<RwLock<TokensPairs>>,
    client: Client,
}

impl Authenticator {
    // pub fn new(refresh_token: Token, access_token: Token, client: Client) -> Authenticator {
    //     Authenticator {
    //         refresh_token: refresh_token,
    //         access_token: access_token,
    //         client: client,
    //     }
    // }
    pub fn from_tokens(tokens: TokensPairs) -> Result<Self> {
        Ok(Self {
            tokens: Arc::new(RwLock::new(tokens)),
            client: Client::builder()
                .danger_accept_invalid_certs(true)
                .build()?,
        })
    }
    pub async fn from_npsso(npsso: &str) -> Result<Self> {
        let result = token_from_npsso(npsso).await?;
        Ok(Self {
            tokens: Arc::new(RwLock::new(result)),
            client: Client::builder().build()?,
        })
    }
    pub async fn from_refresh(refresh_token: &str) -> Result<Self> {
        let result = token_from_refresh(refresh_token).await?;
        Ok(Self {
            tokens: Arc::new(RwLock::new(result)),
            client: Client::builder().build()?,
        })
    }
    pub async fn get_pairs(&self) -> TokensPairs {
        self.tokens.read().await.clone()
    }

    pub async fn ensure_valid_access_token(&self) -> Result<()> {
        {
            if !self.tokens.read().await.access_token.is_expired() {
                return Ok(());
            }
        }

        let mut tokens = self.tokens.write().await;
        if tokens.access_token.is_expired() {
            let result = token_from_refresh(&tokens.refresh_token.token).await?;
            (*tokens).access_token = result.access_token;
            (*tokens).refresh_token = result.refresh_token;
        }

        Ok(())
    }

    #[allow(dead_code)]
    pub async fn get(&self, url: &str) -> Result<RequestBuilder> {
        self.ensure_valid_access_token().await?;
        Ok(add_common_headers(
            self.client.get(url),
            &self.tokens.read().await.access_token.token,
        ))
    }
    pub async fn post(&self, url: &str) -> Result<RequestBuilder> {
        self.ensure_valid_access_token().await?;
        Ok(add_common_headers(
            self.client.post(url),
            &self.tokens.read().await.access_token.token,
        ))
    }

    pub async fn delete(&self, url: &str) -> Result<RequestBuilder> {
        self.ensure_valid_access_token().await?;
        Ok(add_common_headers(
            self.client.delete(url),
            &self.tokens.read().await.access_token.token,
        ))
    }

    pub async fn patch(&self, url: &str) -> Result<RequestBuilder> {
        self.ensure_valid_access_token().await?;
        Ok(add_common_headers(
            self.client.patch(url),
            &self.tokens.read().await.access_token.token,
        ))
    }
}
