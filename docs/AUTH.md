This doc comes from reverse engineering PS App. Only relevant parts are present.
`npsso` is never used, we use `access_token` and `refresh_token`.

## Authentication

### 1. `code` and `cid`

**URL:** `GET https://ca.account.sony.com/api/authz/v3/oauth/authorize`

**Query params:**
```text
traceId=<random_16_hex_chars>
support_scheme=sneiprls
device_base_font_size=10
access_type=offline
smcid=psapp:signin:aos
enable_scheme_error_code=true
method=SIGN_IN
service_logo=ps
device_profile=mobile
PlatformPrivacyWs1=minimal
ui=pr
elements_visibility=no_aclink
turnOnTrustedBrowser=true
client_id=09515159-7237-4370-9b40-3806e67c0891
response_type=code
scope=psn:mobile.v2.core psn:clientapp
redirect_uri=com.scee.psxandroid.scecompcall://redirect
service_entity=urn:service-entity:psn
duid=<device_unique_id_hex>
```
*(Example `duid`: `00000007000801a800000000000000986422fbf0fd5dbf3a20202053616d73756e673a2020534d2d413532384200000000000000000000000000000000`)*

**Headers:**
```json
{
  "X-Requested-With": "com.scee.psxandroid"
}
```

**Response:**
- **Body:** can vary, not relevant
- **Headers:**
```json
{
  "Location": "com.scee.psxandroid.scecompcall://redirect/?code=<code>&cid=<cid>"
}
```

`code` is temporary and expires in a few minutes.

---

### 2. `access_token`

**URL:** `POST https://ca.account.sony.com/api/authz/v3/oauth/token`

**Headers:**
```json
{
  "Content-Type": "application/x-www-form-urlencoded",
  "User-Agent": "com.sony.snei.np.android.sso.share.oauth.versa.USER_AGENT",
  "Authorization": "Basic MDk1MTUxNTktNzIzNy00MzcwLTliNDAtMzgwNmU2N2MwODkxOnVjUGprYTV0bnRCMktxc1A="
}
```
*(Decoded `Authorization` is `09515159-7237-4370-9b40-3806e67c0891:ucPjka5tntB2KqsP`, i.e. `client_id:client_secret`.)*

#### From `code` and `cid`

**Body (`application/x-www-form-urlencoded`):**
```text
code=<code>
redirect_uri=com.scee.psxandroid.scecompcall://redirect
grant_type=authorization_code
token_format=jwt
scope=psn:mobile.v2.core psn:clientapp
support_scheme=sneiprls
access_type=offline
enable_scheme_error_code=true
service_logo=ps
elements_visibility=no_aclink
turnOnTrustedBrowser=true
cid=<cid>
```

**Response:**
```json
{
  "access_token": "<access_token>",
  "expires_in": "<expires_in>",
  "refresh_token": "<refresh_token>",
  "refresh_token_expires_in": "<refresh_token_expires_in>"
}
```

#### From `refresh_token`

**Body (`application/x-www-form-urlencoded`):**
```text
support_scheme=sneiprls
access_type=offline
enable_scheme_error_code=true
service_logo=ps
elements_visibility=no_aclink
turnOnTrustedBrowser=true
token_format=jwt
grant_type=refresh_token
scope=psn:mobile.v2.core psn:clientapp
refresh_token=<refresh_token>
```

**Response:**
```json
{
  "access_token": "<access_token>",
  "expires_in": "<expires_in>",
  "refresh_token": "<refresh_token>",
  "refresh_token_expires_in": "<refresh_token_expires_in>"
}
```

- `access_token` expires in 1 hour.
- `refresh_token` expires in ~2 months.
