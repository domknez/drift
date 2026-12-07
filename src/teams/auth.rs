//! Signing in the way the Teams web client does: a Microsoft sign-in in a webview
//! gives an authorization code, the code a refresh token (kept in the keychain), and
//! that refresh token the access tokens each Teams service wants, plus the skype
//! token the chat service takes.
//!
//! Two kinds of account sign in differently: a work or school account (Microsoft
//! Entra ID, `teams.microsoft.com`), and a personal Microsoft account (outlook.com,
//! hotmail.com, live.com or any address signed up as one: Teams for personal use,
//! `teams.live.com`). A personal
//! account is refused by the work sign-in ("Guest user OID is missing") and has its
//! own client id, redirect, scopes and services.

use super::http::{self, Body, Method};
use crate::backend::{Error, Result};
use crate::model::time::now_ms;
use serde_json::Value;
use std::collections::HashMap;

/// The Teams web client's public client id.
pub const CLIENT_ID: &str = "1fec8e78-bce4-4aaf-ab1b-5451cc387264";
/// Where Microsoft sends the code; the login window catches the redirect.
pub const REDIRECT: &str = "https://login.microsoftonline.com/common/oauth2/nativeclient";
const AUTHORITY: &str = "https://login.microsoftonline.com/organizations/oauth2/v2.0";
const AUTHZ: &str = "https://teams.microsoft.com/api/authsvc/v1.0/authz";
/// Teams for personal use: its public client id.
const PERSONAL_CLIENT_ID: &str = "8ec6bc83-69c8-4392-8f08-b3c986009232";
/// Teams for personal use only takes this native app redirect (a web redirect is
/// refused with invalid_request); the login window catches it like the other.
const PERSONAL_REDIRECT: &str = "msauth.com.microsoft.teams://auth";
const PERSONAL_AUTHORITY: &str = "https://login.microsoftonline.com/consumers/oauth2/v2.0";
const PERSONAL_AUTHZ: &str = "https://teams.live.com/api/auth/v1.0/authz/consumer";
/// A personal account's chat service: one address, whatever the region.
pub const PERSONAL_CHAT_SERVICE: &str = "https://teams.live.com/api/chatsvc/consumer";
/// The middle tier of Teams for personal use (people's names, pictures): the
/// audience its endpoints take, and the one a personal sign-in asks for first.
pub const PERSONAL_MIDDLE_TIER: &str = "https://mtsvc.fl.teams.microsoft.com";
/// The chat service's audience; the sign-in asks for it first.
pub const SPACES: &str = "https://api.spaces.skype.com";
/// The audience of Microsoft 365 search (finding messages).
pub const SEARCH: &str = "https://outlook.office.com/search";
/// The audience of the chat service aggregator (teams, channels, chats).
pub const CHAT_AGGREGATOR: &str = "https://chatsvcagg.teams.microsoft.com";
/// Microsoft Graph (the user's OneDrive, channels' files).
pub const GRAPH: &str = "https://graph.microsoft.com";
/// The audience of the presence service (status).
pub const PRESENCE: &str = "https://presence.teams.microsoft.com";
/// Tokens are renewed when they have less than this left (ms).
const MARGIN: i64 = 5 * 60 * 1000;
/// A personal account's id not read yet is asked for again after this long.
const ID_AGAIN: i64 = 60 * 1000;
/// The keychain key of the refresh token.
pub const LOGIN_KEY: &str = "teams";
/// The keychain key of a personal account's refresh token.
pub const PERSONAL_LOGIN_KEY: &str = "teams-personal";

/// Which kind of Microsoft account signs in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Account {
    /// A work or school account (Microsoft Entra ID).
    Work,
    /// A personal Microsoft account (Teams for personal use).
    Personal,
}

impl Account {
    /// How the login window is told which kind it signs in (`drift --login <arg>`).
    pub fn arg(self) -> &'static str {
        match self {
            Account::Work => "work",
            Account::Personal => "personal",
        }
    }

    pub fn from_arg(arg: &str) -> Option<Account> {
        [Account::Work, Account::Personal].into_iter().find(|a| a.arg() == arg)
    }

    fn client_id(self) -> &'static str {
        match self {
            Account::Work => CLIENT_ID,
            Account::Personal => PERSONAL_CLIENT_ID,
        }
    }

    fn authority(self) -> &'static str {
        match self {
            Account::Work => AUTHORITY,
            Account::Personal => PERSONAL_AUTHORITY,
        }
    }

    /// Where Microsoft sends the code for this kind of account.
    pub fn redirect(self) -> &'static str {
        match self {
            Account::Work => REDIRECT,
            Account::Personal => PERSONAL_REDIRECT,
        }
    }

    fn authz(self) -> &'static str {
        match self {
            Account::Work => AUTHZ,
            Account::Personal => PERSONAL_AUTHZ,
        }
    }

    fn login_key(self) -> &'static str {
        match self {
            Account::Work => LOGIN_KEY,
            Account::Personal => PERSONAL_LOGIN_KEY,
        }
    }

    /// The audience the sign-in asks for first (and redeems the code for).
    fn first(self) -> &'static str {
        match self {
            Account::Work => SPACES,
            Account::Personal => PERSONAL_MIDDLE_TIER,
        }
    }
}

fn scope(account: Account, resource: &str) -> String {
    match (account, resource) {
        // A personal account's skype token comes from a token for this legacy scope.
        (Account::Personal, SPACES) => "service::api.fl.spaces.skype.com::MBI_SSL openid profile offline_access".to_string(),
        (Account::Personal, PERSONAL_MIDDLE_TIER) => {
            format!("{PERSONAL_MIDDLE_TIER}/teams.mt.readwrite openid profile offline_access")
        }
        _ => format!("{resource}/.default openid profile offline_access"),
    }
}

/// The page the login window opens.
pub fn authorize_url(account: Account) -> String {
    format!(
        "{}/authorize?client_id={}&response_type=code&prompt=select_account&redirect_uri={}&scope={}",
        account.authority(),
        account.client_id(),
        http::encode(account.redirect()),
        http::encode(&scope(account, account.first()))
    )
}

/// The authorization code in the redirect the login window caught.
pub fn code_from_redirect(account: Account, url: &str) -> Option<String> {
    let query = url.strip_prefix(account.redirect())?.trim_start_matches(['/', '?']);
    query.split('&').find_map(|p| p.strip_prefix("code=")).map(http::decode).filter(|c| !c.is_empty())
}

/// The chat service's endpoints and token, from the authz service.
#[derive(Clone, Debug)]
pub struct Skype {
    pub token: String,
    /// `https://<region>.ng.msg.teams.microsoft.com`
    pub chat_service: String,
    /// `https://teams.microsoft.com/api/csa/<geo>`
    pub aggregator: String,
    /// `https://teams.microsoft.com/api/mt/part/<partition>`
    pub middle_tier: String,
    /// Where pictures and files live: `https://<region>-prod.asyncgw.teams.microsoft.com`
    pub ams: String,
    /// The presence service (status) for this user's region:
    /// `https://teams.microsoft.com/ups/<geo>`. (`presence.teams.microsoft.com`
    /// refuses the same requests.)
    pub presence: String,
    expires: i64,
}

struct Token {
    value: String,
    expires: i64,
}

/// Who signed in, from the sign-in's id token.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Identity {
    /// The chat service's id for the user: `8:orgid:<object id>`.
    pub id: String,
    pub name: String,
}

/// A signed-in session: the refresh token and the tokens it gave, renewed as they run out.
pub struct Session {
    account: Account,
    refresh: String,
    tokens: HashMap<String, Token>,
    skype: Option<Skype>,
    identity: Option<Identity>,
    /// When a personal account's id was last asked for (ms).
    id_asked: Option<i64>,
}

impl Session {
    /// The session stored in the keychain, if there is one.
    pub fn stored() -> Option<Session> {
        [Account::Work, Account::Personal]
            .into_iter()
            .find_map(|account| crate::credentials::load(account.login_key()).map(|refresh| Session::with_refresh(account, refresh)))
    }

    fn with_refresh(account: Account, refresh: String) -> Session {
        Session { account, refresh, tokens: HashMap::new(), skype: None, identity: None, id_asked: None }
    }

    /// Whether this is a personal Microsoft account (Teams for personal use).
    pub fn personal(&self) -> bool {
        self.account == Account::Personal
    }

    /// Redeem the login window's code, and keep the refresh token it gives.
    pub fn sign_in(account: Account, code: &str) -> Result<Session> {
        let mut session = Session::with_refresh(account, String::new());
        let first = account.first();
        let answer = token_request(
            account,
            &[
                ("grant_type", "authorization_code"),
                ("code", code),
                ("redirect_uri", account.redirect()),
                ("scope", &scope(account, first)),
            ],
        )?;
        session.keep(first, &answer)?;
        Ok(session)
    }

    /// Forget the stored sign-in.
    pub fn sign_out() {
        crate::credentials::clear(LOGIN_KEY);
        crate::credentials::clear(PERSONAL_LOGIN_KEY);
    }

    /// An access token for a service's audience (`SPACES`, `CHAT_AGGREGATOR`).
    pub fn access(&mut self, resource: &str) -> Result<String> {
        if let Some(t) = self.tokens.get(resource).filter(|t| t.expires - MARGIN > now_ms()) {
            return Ok(t.value.clone());
        }
        let answer = token_request(
            self.account,
            &[("grant_type", "refresh_token"), ("refresh_token", &self.refresh), ("scope", &scope(self.account, resource))],
        )?;
        self.keep(resource, &answer)
    }

    /// The skype token and the chat service's endpoints for this user's region.
    pub fn skype(&mut self) -> Result<Skype> {
        if let Some(s) = self.skype.as_ref().filter(|s| s.expires - MARGIN > now_ms()) {
            return Ok(s.clone());
        }
        let bearer = format!("Bearer {}", self.access(SPACES)?);
        let answer = http::request(
            Method::Post,
            self.account.authz(),
            &[("Authorization", &bearer), ("Accept", "application/json; ver=1.0")],
            Body::None,
        )?;
        let skype = parse_authz(self.account, &answer).ok_or_else(|| Error::Service("no chat service in the sign-in answer".into()))?;
        log_info!("chat service {} (region {})", skype.chat_service, answer["region"].as_str().unwrap_or("?"));
        if self.personal() {
            // Which services the answer names (their names only), to find the rest by.
            let keys: Vec<&str> = answer["regionGtms"].as_object().map(|o| o.keys().map(String::as_str).collect()).unwrap_or_default();
            log_debug!("personal account: regionGtms names {keys:?}");
        }
        self.skype = Some(skype.clone());
        Ok(skype)
    }

    /// The signed-in user's id. A personal account's isn't in its tokens: the chat
    /// service says it, asked until it has (at most once a minute).
    pub fn my_id(&mut self) -> String {
        let known = self.identity.as_ref().map(|i| i.id.clone()).unwrap_or_default();
        if !known.is_empty() || !self.personal() || self.id_asked.is_some_and(|at| now_ms() - at < ID_AGAIN) {
            return known;
        }
        self.id_asked = Some(now_ms());
        match self.skype().and_then(|skype| personal_id(&skype)) {
            Ok(id) => {
                self.identity.get_or_insert_with(Identity::default).id = id.clone();
                id
            }
            Err(e) => {
                log_warn!("personal account: could not read who signed in: {e}");
                known
            }
        }
    }

    /// Who signed in; known once a token has been fetched.
    pub fn identity(&self) -> Option<&Identity> {
        self.identity.as_ref()
    }

    /// Forget the skype token (after the chat service refused it).
    pub fn drop_skype(&mut self) {
        self.skype = None;
    }

    fn keep(&mut self, resource: &str, answer: &Value) -> Result<String> {
        let value = answer["access_token"].as_str().ok_or(Error::SignedOut)?.to_string();
        let expires = now_ms() + answer["expires_in"].as_i64().unwrap_or(3600) * 1000;
        // The refresh token rotates: the newest one is the one to keep.
        if let Some(refresh) = answer["refresh_token"].as_str().filter(|r| *r != self.refresh) {
            self.refresh = refresh.to_string();
            crate::credentials::save(self.account.login_key(), refresh);
        }
        if let Some(mut identity) = answer["id_token"].as_str().and_then(identity) {
            if self.personal() {
                // The id token's object id isn't a personal account's chat id: keep
                // the one the chat service gave, if it has.
                identity.id = self.identity.as_ref().map(|i| i.id.clone()).unwrap_or_default();
            }
            self.identity = Some(identity);
        }
        self.tokens.insert(resource.to_string(), Token { value: value.clone(), expires });
        Ok(value)
    }
}

/// A personal account's chat id (`8:live:.cid.<hex>`, or `8:<skype name>` for one
/// that began as a Skype account), from the chat service's own properties.
fn personal_id(skype: &Skype) -> Result<String> {
    let url = format!("{}/v1/users/ME/properties", skype.chat_service);
    let headers = personal_chat_headers(&skype.token);
    let headers: Vec<(&str, &str)> = headers.iter().map(|(k, v)| (*k, v.as_str())).collect();
    let me = http::request(Method::Get, &url, &headers, Body::None)?;
    let name = me["primaryMemberName"]
        .as_str()
        .or(me["skypeName"].as_str())
        .filter(|n| !n.is_empty())
        .ok_or_else(|| Error::Service("no name in the account's properties".into()))?;
    Ok(if name.starts_with("8:") { name.to_string() } else { format!("8:{name}") })
}

/// The headers a personal account's chat service takes: the skype token as
/// `Authentication` only (it refuses `X-Skypetoken`), and the consumer product.
pub fn personal_chat_headers(token: &str) -> Vec<(&'static str, String)> {
    vec![
        ("Authentication", format!("skypetoken={token}")),
        ("ms-ic3-product", "tfl".into()),
        ("ms-ic3-additional-product", "Sfl".into()),
        ("X-MS-Client-Consumer-Type", "teams4life".into()),
        ("BehaviorOverride", "redirectAs404".into()),
        ("Accept", "application/json; ver=1.0;".into()),
        ("Origin", "https://teams.live.com".into()),
        ("Referer", "https://teams.live.com/".into()),
    ]
}

fn token_request(account: Account, form: &[(&str, &str)]) -> Result<Value> {
    let mut form = form.to_vec();
    form.push(("client_id", account.client_id()));
    let url = format!("{}/token", account.authority());
    // The work client is a single-page app: its tokens are redeemed cross-origin.
    // The personal one has a native redirect and takes no origin.
    let headers: &[(&str, &str)] = match account {
        Account::Work => &[("Origin", "https://teams.microsoft.com")],
        Account::Personal => &[],
    };
    // A busy or throttling sign-in service is asked again, a little later.
    let mut answer = Err(Error::Network(String::new()));
    for pause in [0, 1, 3] {
        std::thread::sleep(std::time::Duration::from_secs(pause));
        answer = http::request(Method::Post, &url, headers, Body::Form(&form));
        match &answer {
            Err(Error::Service(e)) if passing(e) => continue,
            Err(Error::Network(_)) => continue,
            _ => break,
        }
    }
    answer.map_err(token_error)
}

/// A status the sign-in service may answer differently soon (throttled, down).
fn passing(error: &str) -> bool {
    ["HTTP 429", "HTTP 500", "HTTP 502", "HTTP 503", "HTTP 504"].iter().any(|s| error.starts_with(s))
}

/// Only an expired or revoked refresh token (400 invalid_grant) means signing in
/// again; anything else (an outage, a scope the tenant refuses) keeps the sign-in.
fn token_error(e: Error) -> Error {
    match e {
        Error::Service(s) if s.ends_with(" invalid_grant") => Error::SignedOut,
        e => e,
    }
}

/// The user's id and name from an id token (a JWT: its claims are the middle part).
fn identity(jwt: &str) -> Option<Identity> {
    let claims: Value = serde_json::from_slice(&base64url(jwt.split('.').nth(1)?)?).ok()?;
    let oid = claims["oid"].as_str()?;
    let name = claims["name"].as_str().or(claims["preferred_username"].as_str()).unwrap_or("");
    Some(Identity { id: format!("8:orgid:{oid}"), name: name.to_string() })
}

/// Base64, standard or URL-safe, padded or not.
pub(super) fn base64url(s: &str) -> Option<Vec<u8>> {
    let value = |c: u8| match c {
        b'A'..=b'Z' => Some(c - b'A'),
        b'a'..=b'z' => Some(c - b'a' + 26),
        b'0'..=b'9' => Some(c - b'0' + 52),
        b'-' | b'+' => Some(62),
        b'_' | b'/' => Some(63),
        _ => None,
    };
    let mut out = Vec::with_capacity(s.len() * 3 / 4);
    let (mut acc, mut bits) = (0u32, 0);
    for c in s.bytes().take_while(|&c| c != b'=') {
        acc = (acc << 6) | u32::from(value(c)?);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((acc >> bits) as u8);
        }
    }
    Some(out)
}

fn parse_authz(account: Account, v: &Value) -> Option<Skype> {
    // The work service answers `tokens.skypeToken`; the consumer one may answer
    // `skypeToken.skypetoken` instead.
    let (token, expires_in) = match v["tokens"]["skypeToken"].as_str() {
        Some(t) => (t, v["tokens"]["expiresIn"].as_i64()),
        None => (v["skypeToken"]["skypetoken"].as_str()?, v["skypeToken"]["expiresIn"].as_i64()),
    };
    let token = token.to_string();
    let expires = now_ms() + expires_in.unwrap_or(3600) * 1000;
    let gtms = &v["regionGtms"];
    let region = v["region"].as_str().unwrap_or("emea");
    let personal = account == Account::Personal;
    let chat_service = if personal {
        // Teams for personal use has one chat service, whatever the answer names.
        PERSONAL_CHAT_SERVICE.to_string()
    } else {
        gtms["chatService"].as_str().map_or_else(|| format!("https://{region}.ng.msg.teams.microsoft.com"), str::to_string)
    };
    let origin = if personal { "https://teams.live.com" } else { "https://teams.microsoft.com" };
    let aggregator = gtms["chatSvcAggAfd"].as_str().map_or_else(|| format!("{origin}/api/csa"), str::to_string);
    let middle_tier = gtms["middleTier"]
        .as_str()
        .map_or_else(|| if personal { format!("{origin}/api/mt") } else { format!("{origin}/api/mt/{region}") }, str::to_string);
    let ams = gtms["ams"].as_str().or(gtms["amsV2"].as_str()).map_or_else(|| format!("{origin}/api/amsMTProd"), str::to_string);
    let presence =
        gtms["presenceUPS"].as_str().or(gtms["unifiedPresence"].as_str()).unwrap_or("https://presence.teams.microsoft.com").to_string();
    let trim = |s: String| s.trim_end_matches('/').to_string();
    Some(Skype {
        token,
        chat_service: trim(chat_service),
        aggregator: trim(aggregator),
        middle_tier: trim(middle_tier),
        ams: trim(ams),
        presence: trim(presence),
        expires,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_revoked_sign_in_signs_out() {
        assert!(matches!(token_error(Error::Service("HTTP 400 invalid_grant".into())), Error::SignedOut));
        for kept in ["HTTP 503", "HTTP 429", "HTTP 400 invalid_scope", "HTTP 400 interaction_required", "HTTP 500 server_error"] {
            assert!(matches!(token_error(Error::Service(kept.into())), Error::Service(_)), "{kept}");
        }
        assert!(matches!(token_error(Error::Network("down".into())), Error::Network(_)));
        assert!(passing("HTTP 503") && passing("HTTP 429 throttled") && !passing("HTTP 400 invalid_grant"));
    }

    #[test]
    fn finds_the_code_in_the_redirect() {
        let url = format!("{REDIRECT}?code=0.AX%2Fabc&session_state=s1");
        assert_eq!(code_from_redirect(Account::Work, &url).as_deref(), Some("0.AX/abc"));
        assert_eq!(code_from_redirect(Account::Work, &format!("{REDIRECT}?error=access_denied")), None);
        assert_eq!(code_from_redirect(Account::Work, "https://example.com/?code=x"), None);
        // A personal account comes back on the native app's redirect.
        let personal = format!("{PERSONAL_REDIRECT}?code=M.C5_abc%21&state=s");
        assert_eq!(code_from_redirect(Account::Personal, &personal).as_deref(), Some("M.C5_abc!"));
        assert_eq!(code_from_redirect(Account::Work, &personal), None);
        assert_eq!(code_from_redirect(Account::Personal, &url), None);
    }

    #[test]
    fn each_kind_of_account_signs_in_its_own_way() {
        for account in [Account::Work, Account::Personal] {
            assert_eq!(Account::from_arg(account.arg()), Some(account));
        }
        assert_eq!(Account::from_arg("nope"), None);
        let work = authorize_url(Account::Work);
        assert!(work.starts_with(AUTHORITY) && work.contains(CLIENT_ID) && work.contains("api.spaces.skype.com"));
        let personal = authorize_url(Account::Personal);
        assert!(personal.starts_with(PERSONAL_AUTHORITY) && personal.contains(PERSONAL_CLIENT_ID));
        assert!(personal.contains("teams.mt.readwrite") && personal.contains("msauth.com.microsoft.teams"));
        assert!(scope(Account::Personal, SPACES).starts_with("service::api.fl.spaces.skype.com::MBI_SSL "));
        assert_eq!(scope(Account::Work, GRAPH), "https://graph.microsoft.com/.default openid profile offline_access");
    }

    #[test]
    fn reads_a_personal_authz_answer() {
        let v = serde_json::json!({"skypeToken": {"skypetoken": "t", "expiresIn": 86_400}, "region": "emea"});
        let s = parse_authz(Account::Personal, &v).unwrap();
        assert_eq!((s.token.as_str(), s.chat_service.as_str()), ("t", PERSONAL_CHAT_SERVICE));
        assert_eq!(s.middle_tier, "https://teams.live.com/api/mt");
        // Whatever chat service the answer names, a personal account's is the consumer one.
        let v =
            serde_json::json!({"tokens": {"skypeToken": "t"}, "regionGtms": {"chatService": "https://emea.ng.msg.teams.microsoft.com"}});
        assert_eq!(parse_authz(Account::Personal, &v).unwrap().chat_service, PERSONAL_CHAT_SERVICE);
    }

    #[test]
    fn reads_who_signed_in() {
        // {"oid":"abc-1","name":"Alex Morgan"}
        let jwt = "e30.eyJvaWQiOiJhYmMtMSIsIm5hbWUiOiJBbGV4IE1vcmdhbiJ9.sig";
        assert_eq!(identity(jwt), Some(Identity { id: "8:orgid:abc-1".into(), name: "Alex Morgan".into() }));
        assert_eq!(identity("not a token"), None);
    }

    #[test]
    fn reads_the_authz_answer() {
        let v = serde_json::json!({
            "tokens": {"skypeToken": "t", "expiresIn": 86_400},
            "region": "amer",
            "regionGtms": {"chatService": "https://amer.ng.msg.teams.microsoft.com/", "chatSvcAggAfd": "https://teams.microsoft.com/api/csa/amer", "middleTier": "https://teams.microsoft.com/api/mt/part/amer-03"}
        });
        let s = parse_authz(Account::Work, &v).unwrap();
        assert_eq!(s.chat_service, "https://amer.ng.msg.teams.microsoft.com");
        assert_eq!(
            (s.aggregator.as_str(), s.middle_tier.as_str()),
            ("https://teams.microsoft.com/api/csa/amer", "https://teams.microsoft.com/api/mt/part/amer-03")
        );
        assert!(parse_authz(Account::Work, &serde_json::json!({})).is_none());
    }
}
