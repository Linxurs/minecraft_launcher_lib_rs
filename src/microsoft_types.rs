// mcl-rs — microsoft_types module
// Translated from minecraft_launcher_lib/microsoft_types.py

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthorizationTokenResponse {
    pub access_token: String,
    pub token_type: String, // Typically "Bearer"
    pub expires_in: i64,
    pub scope: String,
    pub refresh_token: String,
    // Add additional fields that MS might send occasionally to prevent parsing errors
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Xui {
    pub uhs: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DisplayClaims {
    pub xui: Vec<Xui>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct XblResponse {
    pub issue_instant: String,
    pub not_after: String,
    pub token: String,
    pub display_claims: DisplayClaims,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct XstsResponse {
    pub issue_instant: String,
    pub not_after: String,
    pub token: String,
    // The python code had a typo "DisplayClaimns" in TypedDict, but let's handle the correct one too
    #[serde(alias = "DisplayClaimns")]
    pub display_claims: DisplayClaims,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MinecraftStoreItem {
    pub name: String,
    pub signature: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MinecraftStoreResponse {
    pub items: Vec<MinecraftStoreItem>,
    pub signature: String,
    #[serde(rename = "keyId")]
    pub key_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MinecraftAuthenticateResponse {
    pub username: String,
    pub roles: Vec<serde_json::Value>,
    pub access_token: String,
    pub token_type: String,
    pub expires_in: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MinecraftProfileInfo {
    pub id: String,
    pub state: String, // "ACTIVE" or "INACTIVE"
    pub url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MinecraftProfileSkin {
    #[serde(flatten)]
    pub info: MinecraftProfileInfo,
    pub variant: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MinecraftProfileCape {
    #[serde(flatten)]
    pub info: MinecraftProfileInfo,
    pub alias: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MinecraftProfileResponse {
    pub id: String,
    pub name: String,
    pub skins: Vec<MinecraftProfileSkin>,
    pub capes: Vec<MinecraftProfileCape>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none", rename = "errorMessage")]
    pub error_message: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompleteLoginResponse {
    #[serde(flatten)]
    pub profile: MinecraftProfileResponse,
    pub access_token: String,
    pub refresh_token: String,
}
