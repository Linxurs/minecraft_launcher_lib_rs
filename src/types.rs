// mcl-rs — public types
// Translated from minecraft_launcher_lib/types.py

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

// ─── Callback trait ────────────────────────────────────────────────────────

/// Progress callback trait — translated from Python's CallbackDict.
///
/// All methods have default empty implementations so you only
/// need to override what you care about.
pub trait ProgressCallback: Send + Sync {
    /// Called to set a status message (e.g. "Downloading libraries").
    fn set_status(&self, _status: &str) {}
    /// Called to set the current progress value.
    fn set_progress(&self, _progress: i64) {}
    /// Called to set the maximum progress value.
    fn set_max(&self, _max: i64) {}
}

/// A simple no-op callback for when you don't care about progress.
pub struct NoopCallback;
impl ProgressCallback for NoopCallback {}

/// A Dict-style callback for easy interop. Wraps closures.
pub struct CallbackDict {
    pub set_status: Option<Box<dyn Fn(&str) + Send + Sync>>,
    pub set_progress: Option<Box<dyn Fn(i64) + Send + Sync>>,
    pub set_max: Option<Box<dyn Fn(i64) + Send + Sync>>,
}

impl Default for CallbackDict {
    fn default() -> Self {
        Self {
            set_status: None,
            set_progress: None,
            set_max: None,
        }
    }
}

impl ProgressCallback for CallbackDict {
    fn set_status(&self, status: &str) {
        if let Some(f) = &self.set_status {
            f(status);
        }
    }
    fn set_progress(&self, progress: i64) {
        if let Some(f) = &self.set_progress {
            f(progress);
        }
    }
    fn set_max(&self, max: i64) {
        if let Some(f) = &self.set_max {
            f(max);
        }
    }
}

// ─── Minecraft launch options ──────────────────────────────────────────────

/// Options for launching Minecraft — translated from Python's MinecraftOptions TypedDict.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MinecraftOptions {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uuid: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub executable_path: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_executable_path: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub jvm_arguments: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub launcher_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub launcher_version: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub game_directory: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub demo: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom_resolution: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resolution_width: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resolution_height: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub server: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub port: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub natives_directory: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enable_logging_config: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disable_multiplayer: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disable_chat: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quick_play_path: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quick_play_singleplayer: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quick_play_multiplayer: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quick_play_realms: Option<String>,
}

// ─── Version info types ────────────────────────────────────────────────────

/// Latest Minecraft versions (release + snapshot).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LatestMinecraftVersions {
    pub release: String,
    pub snapshot: String,
}

/// Information about a Minecraft version.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MinecraftVersionInfo {
    pub id: String,
    #[serde(rename = "type")]
    pub version_type: String,
    pub release_time: DateTime<Utc>,
    #[serde(default)]
    pub compliance_level: i32,
}

// ─── JVM / Runtime types ───────────────────────────────────────────────────

/// Information about an installed Java version.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JavaInformation {
    pub path: String,
    pub name: String,
    pub version: String,
    pub java_path: String,
    pub javaw_path: Option<String>,
    pub is_64bit: bool,
    pub openjdk: bool,
}

/// Information about a JVM runtime.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JvmRuntimeInformation {
    pub name: String,
    pub released: DateTime<Utc>,
}

/// Runtime information for a specific Minecraft version.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VersionRuntimeInformation {
    pub name: String,
    pub java_major_version: i32,
}

// ─── Internal JSON schema types (client.json) ──────────────────────────────
// These map to _internal_types/shared_types.py

/// Rule action in client.json
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClientJsonRule {
    pub action: String, // "allow" or "disallow"
    #[serde(default)]
    pub os: Option<std::collections::HashMap<String, String>>,
    #[serde(default)]
    pub features: Option<std::collections::HashMap<String, bool>>,
}

/// An argument rule entry in the client.json arguments section.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ArgumentEntry {
    Simple(String),
    Complex(ArgumentRule),
}

/// Complex argument rule with conditions.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArgumentRule {
    #[serde(default, rename = "compatibilityRules")]
    pub compatibility_rules: Option<Vec<ClientJsonRule>>,
    #[serde(default)]
    pub rules: Option<Vec<ClientJsonRule>>,
    #[serde(default)]
    pub value: Option<ArgumentValue>,
}

/// An argument value: either a single string or a list.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ArgumentValue {
    Single(String),
    Multiple(Vec<String>),
}

/// Asset index in client.json.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssetIndex {
    pub id: String,
    pub sha1: String,
    pub size: i64,
    #[serde(rename = "totalSize")]
    pub total_size: Option<i64>,
    pub url: String,
}

/// Download artifact info.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DownloadInfo {
    pub sha1: String,
    pub size: i64,
    pub url: String,
}

/// Java version specification.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JavaVersionSpec {
    pub component: String,
    pub major_version: i32,
}

/// Library download artifact with path.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LibraryDownloadArtifact {
    #[serde(default)]
    pub path: Option<String>,
    pub url: String,
    pub sha1: String,
    pub size: i64,
}

/// Library downloads section.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LibraryDownloads {
    #[serde(default)]
    pub artifact: Option<LibraryDownloadArtifact>,
    #[serde(default)]
    pub classifiers: Option<std::collections::HashMap<String, LibraryDownloadArtifact>>,
}

/// A library entry in client.json.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClientJsonLibrary {
    pub name: String,
    #[serde(default)]
    pub downloads: Option<LibraryDownloads>,
    #[serde(default)]
    pub extract: Option<ExtractInfo>,
    #[serde(default)]
    pub rules: Option<Vec<ClientJsonRule>>,
    #[serde(default)]
    pub natives: Option<std::collections::HashMap<String, String>>,
    #[serde(default)]
    pub url: Option<String>,
}

/// Extract exclusion info for natives.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExtractInfo {
    #[serde(default)]
    pub exclude: Vec<String>,
}

/// Logging file info.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoggingFileInfo {
    pub id: String,
    pub sha1: String,
    pub size: i64,
    pub url: String,
}

/// Logging configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoggingConfig {
    pub argument: String,
    pub file: LoggingFileInfo,
    #[serde(rename = "type")]
    pub log_type: String,
}

/// Arguments section with game and jvm arrays.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArgumentsSection {
    #[serde(default)]
    pub game: Option<Vec<ArgumentEntry>>,
    #[serde(default)]
    pub jvm: Option<Vec<ArgumentEntry>>,
}

/// The main client.json structure (version metadata).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClientJson {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub jar: Option<String>,
    #[serde(default)]
    pub arguments: Option<ArgumentsSection>,
    #[serde(default, rename = "minecraftArguments")]
    pub minecraft_arguments: Option<String>,
    #[serde(default, rename = "assetIndex")]
    pub asset_index: Option<AssetIndex>,
    #[serde(default)]
    pub assets: Option<String>,
    #[serde(default)]
    pub downloads: Option<std::collections::HashMap<String, DownloadInfo>>,
    #[serde(default, rename = "javaVersion")]
    pub java_version: Option<JavaVersionSpec>,
    #[serde(default)]
    pub libraries: Vec<ClientJsonLibrary>,
    #[serde(default)]
    pub logging: Option<std::collections::HashMap<String, LoggingConfig>>,
    #[serde(default, rename = "mainClass")]
    pub main_class: Option<String>,
    #[serde(default, rename = "minimumLauncherVersion")]
    pub minimum_launcher_version: Option<i32>,
    #[serde(default, rename = "releaseTime")]
    pub release_time: Option<String>,
    #[serde(default)]
    pub time: Option<String>,
    #[serde(default, rename = "type")]
    pub version_type: Option<String>,
    #[serde(default, rename = "complianceLevel")]
    pub compliance_level: Option<i32>,
    #[serde(default, rename = "inheritsFrom")]
    pub inherits_from: Option<String>,
}

// ─── Assets JSON (for install) ─────────────────────────────────────────────

/// A single asset object entry.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssetObject {
    pub hash: String,
    pub size: i64,
}

/// The assets index JSON file structure.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssetsJson {
    pub objects: std::collections::HashMap<String, AssetObject>,
}

// ─── Version manifest (Mojang API) ─────────────────────────────────────────

/// A version entry in the version manifest.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VersionManifestEntry {
    pub id: String,
    #[serde(rename = "type")]
    pub version_type: String,
    pub url: String,
    pub time: String,
    pub release_time: String,
    pub sha1: String,
    #[serde(default)]
    pub compliance_level: i32,
}

/// The version manifest from Mojang.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VersionManifest {
    pub latest: LatestMinecraftVersions,
    pub versions: Vec<VersionManifestEntry>,
}

// ─── Maven metadata (parsed from XML) ──────────────────────────────────────

/// Parsed Maven metadata.
#[derive(Debug, Clone)]
pub struct MavenMetadata {
    pub release: String,
    pub latest: String,
    pub versions: Vec<String>,
}

// ─── Runtime types ─────────────────────────────────────────────────────────

/// Runtime manifest entry.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuntimeManifestEntry {
    pub manifest: RuntimeManifestFile,
    pub version: RuntimeVersion,
}

/// Manifest file reference.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuntimeManifestFile {
    pub sha1: String,
    pub size: i64,
    pub url: String,
}

/// Runtime version info.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuntimeVersion {
    pub name: String,
    pub released: String,
}

/// A file in the platform-specific runtime manifest.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlatformManifestFile {
    #[serde(default)]
    pub downloads: Option<std::collections::HashMap<String, RuntimeDownload>>,
    #[serde(rename = "type")]
    pub file_type: String,
    #[serde(default)]
    pub executable: Option<bool>,
    #[serde(default)]
    pub target: Option<String>,
}

/// Download info for a runtime file.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuntimeDownload {
    pub sha1: String,
    pub size: i64,
    pub url: String,
}

/// Platform manifest containing all runtime files.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlatformManifest {
    pub files: std::collections::HashMap<String, PlatformManifestFile>,
}

// ─── News types ────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewsEntryPlayPageImage {
    pub title: String,
    pub url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewsEntryNewsPageImageDimensions {
    pub width: i32,
    pub height: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewsEntryNewsPageImage {
    pub title: String,
    pub url: String,
    pub dimensions: NewsEntryNewsPageImageDimensions,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewsEntry {
    pub title: String,
    pub category: String,
    pub date: String,
    pub text: String,
    pub play_page_image: Option<NewsEntryPlayPageImage>,
    pub news_page_image: Option<NewsEntryNewsPageImage>,
    pub read_more_link: String,
    pub news_type: Vec<String>,
    pub id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MinecraftNews {
    pub version: i32,
    pub entries: Vec<NewsEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JavaPatchNoteEntryImage {
    pub url: String,
    pub title: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JavaPatchNoteEntry {
    pub title: String,
    #[serde(rename = "type")]
    pub note_type: String, // "release" or "snapshot"
    pub version: String,
    pub image: JavaPatchNoteEntryImage,
    pub body: String,
    pub content_path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JavaPatchNotes {
    pub version: i32,
    pub entries: Vec<JavaPatchNoteEntry>,
}

// ─── Vanilla Launcher Types ────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct VanillaLauncherProfile {
    pub name: String,
    pub version_type: String, // "latest-release", "latest-snapshot", "custom"
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub game_directory: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub java_executable: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub java_arguments: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom_resolution: Option<CustomResolution>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CustomResolution {
    pub width: i32,
    pub height: i32,
}

// ─── Mrpack Types ──────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MrpackInformation {
    pub name: String,
    pub summary: String,
    pub version_id: String,
    pub format_version: i32,
    pub minecraft_version: String,
    pub optional_files: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct MrpackInstallOptions {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub optional_files: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub skip_dependencies_install: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MrpackFileHashes {
    pub sha1: String,
    pub sha256: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MrpackFileEnv {
    pub client: String, // "required", "optional", "unsupported"
    pub server: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MrpackFile {
    pub path: String,
    pub hashes: MrpackFileHashes,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub env: Option<MrpackFileEnv>,
    pub downloads: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file_size: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct MrpackDependencies {
    pub minecraft: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub forge: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub neoforge: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fabric_loader: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quilt_loader: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MrpackIndex {
    pub format_version: i32,
    pub game: String,
    pub version_id: String,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
    pub files: Vec<MrpackFile>,
    pub dependencies: MrpackDependencies,
}



