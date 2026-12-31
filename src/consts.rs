use std::{path::PathBuf, sync::LazyLock};

pub const CLIENT_ID: &str = "09515159-7237-4370-9b40-3806e67c0891";
pub const REDIRECT_URI: &str = "com.scee.psxandroid.scecompcall://redirect";
pub const SCOPE: &str = "psn:mobile.v2.core psn:clientapp";
pub const DUID: &str = "00000007000801a800000000000000986422fbf0fd5dbf3a20202053616d73756e673a2020534d2d413532384200000000000000000000000000000000";

pub const MOBILE_APP_ID: u32 = 100001;

pub const OAUTH_USER_AGENT: &str = "com.sony.snei.np.android.sso.share.oauth.versa.USER_AGENT";
pub const BASIC_USER_AGENT: &str = "okhttp/4.12.0";

pub const APP_VER_BARE: &str = "26.11.2";
pub const APP_VER: &str = "PlayStationApp-Android/26.11.2";
pub const OS_VER: &str = "12";

pub const BASIC_AUTH: &str =
    "Basic MDk1MTUxNTktNzIzNy00MzcwLTliNDAtMzgwNmU2N2MwODkxOnVjUGprYTV0bnRCMktxc1A=";

pub const DATA_PATH: LazyLock<PathBuf> = LazyLock::new(|| {
    dirs::data_local_dir()
        .expect("Could not find local data directory")
        .join("rustation")
});

pub const AUTHORIZE_URL: &str = "https://ca.account.sony.com/api/authz/v3/oauth/authorize";
pub const TOKEN_URL: &str = "https://ca.account.sony.com/api/authz/v3/oauth/token";
pub const LIST_PARTY_URL: &str =
    "https://m.np.playstation.com/api/sessionManager/v2/sys/gameBase/parties/bulkGet";
pub const PUSHCL_URL: &str = "https://mobile-pushcl.np.communication.playstation.net/np/serveraddr?keepAliveStatusType=6&fields=keepAliveStatus&version=3.0";
pub const MY_ACCOUNT_URL: &str = "https://dms.api.playstation.com/api/v1/devices/accounts/me";

pub const WS_PATH: &str = "/np/pushNotification";

pub fn build_member_party_session_url(session_id: &str) -> String {
    format!(
        "https://m.np.playstation.com/api/sessionManager/v2/partySessions/{}/members",
        session_id
    )
}

// WIP
pub fn build_data4(_mute: bool) -> String {
    "WyIiLCIiLCIxIiwiMCIsIjYuMi4wIiwiMCIsIjAiLCIwIiwiIiwiIl0=".to_string()
}
