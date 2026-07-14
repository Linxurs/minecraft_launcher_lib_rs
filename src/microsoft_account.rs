// mcl-rs — microsoft_account module
// Translated from minecraft_launcher_lib/microsoft_account.py

use crate::error::{McError, Result};
use crate::helper::get_user_agent;
use crate::microsoft_types::*;

use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use url::Url;

const AUTH_URL: &str = "https://login.microsoftonline.com/consumers/oauth2/v2.0/authorize";
const TOKEN_URL: &str = "https://login.microsoftonline.com/consumers/oauth2/v2.0/token";
const SCOPE: &str = "XboxLive.signin offline_access";

/// Generate a login url.
pub fn get_login_url(client_id: &str, redirect_uri: &str) -> String {
    let mut url = Url::parse(AUTH_URL).unwrap();
    url.query_pairs_mut()
        .append_pair("client_id", client_id)
        .append_pair("response_type", "code")
        .append_pair("redirect_uri", redirect_uri)
        .append_pair("response_mode", "query")
        .append_pair("scope", SCOPE);
    url.into()
}

/// Generates the PKCE code challenge and code verifier
fn generate_pkce_data() -> (String, String, String) {
    let code_verifier = hex::encode(rand::random::<[u8; 32]>()); // 64 chars
    let mut hasher = Sha256::new();
    hasher.update(code_verifier.as_bytes());
    let code_challenge = URL_SAFE_NO_PAD.encode(hasher.finalize());
    let code_challenge_method = "S256".to_string();
    (code_verifier, code_challenge, code_challenge_method)
}

/// Generates a random state
pub fn generate_state() -> String {
    URL_SAFE_NO_PAD.encode(rand::random::<[u8; 16]>())
}

/// Generates the login data for a secure login with pkce and state.
pub fn get_secure_login_data(
    client_id: &str,
    redirect_uri: &str,
    state: Option<&str>,
) -> (String, String, String) {
    let (code_verifier, code_challenge, code_challenge_method) = generate_pkce_data();
    let actual_state = state.map(|s| s.to_string()).unwrap_or_else(generate_state);

    let mut url = Url::parse(AUTH_URL).unwrap();
    url.query_pairs_mut()
        .append_pair("client_id", client_id)
        .append_pair("response_type", "code")
        .append_pair("redirect_uri", redirect_uri)
        .append_pair("response_mode", "query")
        .append_pair("scope", SCOPE)
        .append_pair("state", &actual_state)
        .append_pair("code_challenge", &code_challenge)
        .append_pair("code_challenge_method", &code_challenge_method);

    (url.into(), actual_state, code_verifier)
}

/// Checks if the given url contains an authorization code
pub fn url_contains_auth_code(url_str: &str) -> bool {
    if let Ok(url) = Url::parse(url_str) {
        url.query_pairs().any(|(k, _)| k == "code")
    } else {
        false
    }
}

/// Get the authorization code from the url.
pub fn get_auth_code_from_url(url_str: &str) -> Option<String> {
    if let Ok(url) = Url::parse(url_str) {
        url.query_pairs()
            .find(|(k, _)| k == "code")
            .map(|(_, v)| v.into_owned())
    } else {
        None
    }
}

/// Parse the authorization code url and check the state.
pub fn parse_auth_code_url(url_str: &str, expected_state: Option<&str>) -> Result<String> {
    let url = Url::parse(url_str).map_err(|_| McError::Other("Invalid URL".into()))?;

    let mut code = None;
    let mut state = None;

    for (k, v) in url.query_pairs() {
        if k == "code" {
            code = Some(v.into_owned());
        } else if k == "state" {
            state = Some(v.into_owned());
        }
    }

    if let Some(expected) = expected_state {
        let actual = state.ok_or_else(|| McError::AssertionError)?;
        if actual != expected {
            return Err(McError::AssertionError);
        }
    }

    code.ok_or_else(|| McError::Other("Missing code in URL".into()))
}

/// Get the authorization token.
pub async fn get_authorization_token(
    client: &reqwest::Client,
    client_id: &str,
    client_secret: Option<&str>,
    redirect_uri: &str,
    auth_code: &str,
    code_verifier: Option<&str>,
) -> Result<AuthorizationTokenResponse> {
    let mut params = HashMap::new();
    params.insert("client_id", client_id);
    params.insert("scope", SCOPE);
    params.insert("code", auth_code);
    params.insert("redirect_uri", redirect_uri);
    params.insert("grant_type", "authorization_code");

    if let Some(secret) = client_secret {
        params.insert("client_secret", secret);
    }
    if let Some(verifier) = code_verifier {
        params.insert("code_verifier", verifier);
    }

    let res = client
        .post(TOKEN_URL)
        .header("Content-Type", "application/x-www-form-urlencoded")
        .header("user-agent", get_user_agent())
        .form(&params)
        .send()
        .await?;

    let text = res.text().await?;
    let json: AuthorizationTokenResponse = serde_json::from_str(&text)?;
    Ok(json)
}

/// Refresh the authorization token.
pub async fn refresh_authorization_token(
    client: &reqwest::Client,
    client_id: &str,
    client_secret: Option<&str>,
    _redirect_uri: Option<&str>,
    refresh_token: &str,
) -> Result<AuthorizationTokenResponse> {
    let mut params = HashMap::new();
    params.insert("client_id", client_id);
    params.insert("scope", SCOPE);
    params.insert("refresh_token", refresh_token);
    params.insert("grant_type", "refresh_token");

    if let Some(secret) = client_secret {
        params.insert("client_secret", secret);
    }

    let res = client
        .post("https://login.live.com/oauth20_token.srf")
        .header("Content-Type", "application/x-www-form-urlencoded")
        .header("user-agent", get_user_agent())
        .form(&params)
        .send()
        .await?;

    let text = res.text().await?;
    if text.contains("error") {
        return Err(McError::InvalidRefreshToken);
    }

    let json: AuthorizationTokenResponse = serde_json::from_str(&text)?;
    Ok(json)
}

/// Authenticate with Xbox Live.
pub async fn authenticate_with_xbl(
    client: &reqwest::Client,
    access_token: &str,
) -> Result<XblResponse> {
    let payload = serde_json::json!({
        "Properties": {
            "AuthMethod": "RPS",
            "SiteName": "user.auth.xboxlive.com",
            "RpsTicket": format!("d={}", access_token)
        },
        "RelyingParty": "http://auth.xboxlive.com",
        "TokenType": "JWT"
    });

    let res = client
        .post("https://user.auth.xboxlive.com/user/authenticate")
        .header("Content-Type", "application/json")
        .header("Accept", "application/json")
        .header("user-agent", get_user_agent())
        .json(&payload)
        .send()
        .await?;

    let json: XblResponse = res.json().await?;
    Ok(json)
}

/// Authenticate with XSTS.
pub async fn authenticate_with_xsts(
    client: &reqwest::Client,
    xbl_token: &str,
) -> Result<XstsResponse> {
    let payload = serde_json::json!({
        "Properties": {
            "SandboxId": "RETAIL",
            "UserTokens": [xbl_token]
        },
        "RelyingParty": "rp://api.minecraftservices.com/",
        "TokenType": "JWT"
    });

    let res = client
        .post("https://xsts.auth.xboxlive.com/xsts/authorize")
        .header("Content-Type", "application/json")
        .header("Accept", "application/json")
        .header("user-agent", get_user_agent())
        .json(&payload)
        .send()
        .await?;

    let json: XstsResponse = res.json().await?;
    Ok(json)
}

/// Authenticate with Minecraft.
pub async fn authenticate_with_minecraft(
    client: &reqwest::Client,
    userhash: &str,
    xsts_token: &str,
) -> Result<MinecraftAuthenticateResponse> {
    let payload = serde_json::json!({
        "identityToken": format!("XBL3.0 x={};{}", userhash, xsts_token)
    });

    let res = client
        .post("https://api.minecraftservices.com/authentication/login_with_xbox")
        .header("Content-Type", "application/json")
        .header("Accept", "application/json")
        .header("user-agent", get_user_agent())
        .json(&payload)
        .send()
        .await?;

    let json: MinecraftAuthenticateResponse = res.json().await?;
    Ok(json)
}

/// Get the store information.
pub async fn get_store_information(
    client: &reqwest::Client,
    access_token: &str,
) -> Result<MinecraftStoreResponse> {
    let res = client
        .get("https://api.minecraftservices.com/entitlements/mcstore")
        .header("Authorization", format!("Bearer {}", access_token))
        .header("user-agent", get_user_agent())
        .send()
        .await?;

    let json: MinecraftStoreResponse = res.json().await?;
    Ok(json)
}

/// Get the profile.
pub async fn get_profile(
    client: &reqwest::Client,
    access_token: &str,
) -> Result<MinecraftProfileResponse> {
    let res = client
        .get("https://api.minecraftservices.com/minecraft/profile")
        .header("Authorization", format!("Bearer {}", access_token))
        .header("user-agent", get_user_agent())
        .send()
        .await?;

    let json: MinecraftProfileResponse = res.json().await?;
    Ok(json)
}

/// Do the complete login process.
pub async fn complete_login(
    client: &reqwest::Client,
    client_id: &str,
    client_secret: Option<&str>,
    redirect_uri: &str,
    auth_code: &str,
    code_verifier: Option<&str>,
) -> Result<CompleteLoginResponse> {
    let token_request = get_authorization_token(
        client,
        client_id,
        client_secret,
        redirect_uri,
        auth_code,
        code_verifier,
    )
    .await?;

    let token = &token_request.access_token;
    let xbl_request = authenticate_with_xbl(client, token).await?;
    let xbl_token = &xbl_request.token;

    let userhash = xbl_request
        .display_claims
        .xui
        .get(0)
        .ok_or_else(|| McError::Other("Missing XUI in XBL response".into()))?
        .uhs
        .clone();

    let xsts_request = authenticate_with_xsts(client, xbl_token).await?;
    let xsts_token = &xsts_request.token;

    let account_request = authenticate_with_minecraft(client, &userhash, xsts_token).await;
    let account_request = match account_request {
        Ok(r) => r,
        Err(_) => return Err(McError::AzureAppNotPermitted),
    };

    if account_request.access_token.is_empty() {
        return Err(McError::AzureAppNotPermitted);
    }

    let access_token = &account_request.access_token;
    let profile = get_profile(client, access_token).await?;

    if let Some(err) = &profile.error {
        if err == "NOT_FOUND" {
            return Err(McError::AccountNotOwnMinecraft);
        }
    }

    Ok(CompleteLoginResponse {
        profile,
        access_token: account_request.access_token,
        refresh_token: token_request.refresh_token,
    })
}

/// Do the complete login process with a refresh token.
pub async fn complete_refresh(
    client: &reqwest::Client,
    client_id: &str,
    client_secret: Option<&str>,
    redirect_uri: Option<&str>,
    refresh_token: &str,
) -> Result<CompleteLoginResponse> {
    let token_request = refresh_authorization_token(
        client,
        client_id,
        client_secret,
        redirect_uri,
        refresh_token,
    )
    .await?;

    let token = &token_request.access_token;
    let xbl_request = authenticate_with_xbl(client, token).await?;
    let xbl_token = &xbl_request.token;

    let userhash = xbl_request
        .display_claims
        .xui
        .get(0)
        .ok_or_else(|| McError::Other("Missing XUI in XBL response".into()))?
        .uhs
        .clone();

    let xsts_request = authenticate_with_xsts(client, xbl_token).await?;
    let xsts_token = &xsts_request.token;

    let account_request = authenticate_with_minecraft(client, &userhash, xsts_token).await;
    let account_request = match account_request {
        Ok(r) => r,
        Err(_) => return Err(McError::AzureAppNotPermitted),
    };

    let access_token = &account_request.access_token;
    let profile = get_profile(client, access_token).await?;

    if let Some(err) = &profile.error {
        if err == "NOT_FOUND" {
            return Err(McError::AccountNotOwnMinecraft);
        }
    }

    Ok(CompleteLoginResponse {
        profile,
        access_token: account_request.access_token,
        refresh_token: token_request.refresh_token,
    })
}
