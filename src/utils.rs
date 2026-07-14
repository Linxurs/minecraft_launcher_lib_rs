// mcl-rs — utils module
// Translated from minecraft_launcher_lib/utils.py

use crate::error::Result;
use crate::helper;
use crate::types::*;

use chrono::DateTime;
use std::path::{Path, PathBuf};

/// Returns the default path to the .minecraft directory.
pub fn get_minecraft_directory() -> PathBuf {
    if cfg!(target_os = "windows") {
        if let Some(appdata) = std::env::var_os("APPDATA") {
            PathBuf::from(appdata).join(".minecraft")
        } else {
            dirs::home_dir()
                .unwrap_or_else(|| PathBuf::from("."))
                .join("AppData")
                .join("Roaming")
                .join(".minecraft")
        }
    } else if cfg!(target_os = "macos") {
        dirs::home_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("Library")
            .join("Application Support")
            .join("minecraft")
    } else {
        dirs::home_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join(".minecraft")
    }
}

/// Returns the latest version of Minecraft (release + snapshot).
pub async fn get_latest_version(client: &reqwest::Client) -> Result<LatestMinecraftVersions> {
    let text = helper::get_response_cached(client, helper::version_manifest_url()).await?;
    let manifest: VersionManifest = serde_json::from_str(&text)?;
    Ok(manifest.latest)
}

/// Returns all versions that Mojang offers to download.
pub async fn get_version_list(client: &reqwest::Client) -> Result<Vec<MinecraftVersionInfo>> {
    let text = helper::get_response_cached(client, helper::version_manifest_url()).await?;
    let manifest: VersionManifest = serde_json::from_str(&text)?;

    let mut result = Vec::new();
    for v in &manifest.versions {
        let release_time = DateTime::parse_from_rfc3339(&v.release_time)
            .map(|dt| dt.with_timezone(&chrono::Utc))
            .unwrap_or_else(|_| chrono::Utc::now());

        result.push(MinecraftVersionInfo {
            id: v.id.clone(),
            version_type: v.version_type.clone(),
            release_time,
            compliance_level: v.compliance_level,
        });
    }
    Ok(result)
}

/// Returns all installed versions from the given minecraft directory.
pub fn get_installed_versions(minecraft_directory: &Path) -> Vec<MinecraftVersionInfo> {
    let versions_dir = minecraft_directory.join("versions");
    let dir_list = match std::fs::read_dir(&versions_dir) {
        Ok(entries) => entries,
        Err(_) => return Vec::new(),
    };

    let mut version_list = Vec::new();
    for entry in dir_list.flatten() {
        let dir_name = entry.file_name().to_string_lossy().to_string();
        let json_path = versions_dir.join(&dir_name).join(format!("{}.json", dir_name));

        if !json_path.is_file() {
            continue;
        }

        let file = match std::fs::File::open(&json_path) {
            Ok(f) => f,
            Err(_) => continue,
        };

        let data: ClientJson = match serde_json::from_reader(file) {
            Ok(d) => d,
            Err(_) => continue,
        };

        let release_time = data
            .release_time
            .as_deref()
            .and_then(|rt| DateTime::parse_from_rfc3339(rt).ok())
            .map(|dt| dt.with_timezone(&chrono::Utc))
            .unwrap_or_else(|| {
                chrono::DateTime::from_timestamp(0, 0).unwrap_or_else(chrono::Utc::now)
            });

        version_list.push(MinecraftVersionInfo {
            id: data.id,
            version_type: data.version_type.unwrap_or_else(|| "unknown".to_string()),
            release_time,
            compliance_level: data.compliance_level.unwrap_or(0),
        });
    }

    version_list
}

/// Returns all installed versions and all versions from Mojang combined.
pub async fn get_available_versions(
    client: &reqwest::Client,
    minecraft_directory: &Path,
) -> Result<Vec<MinecraftVersionInfo>> {
    let mut version_list = get_version_list(client).await?;
    let mut seen: std::collections::HashSet<String> =
        version_list.iter().map(|v| v.id.clone()).collect();

    for v in get_installed_versions(minecraft_directory) {
        if !seen.contains(&v.id) {
            seen.insert(v.id.clone());
            version_list.push(v);
        }
    }

    Ok(version_list)
}

/// Tries to find the path to the default java executable.
pub fn get_java_executable() -> String {
    if cfg!(target_os = "windows") {
        // Check JAVA_HOME
        if let Ok(java_home) = std::env::var("JAVA_HOME") {
            let path = PathBuf::from(&java_home).join("bin").join("javaw.exe");
            if path.is_file() {
                return path.to_string_lossy().to_string();
            }
        }

        // Check common Oracle path
        let oracle_path = r"C:\Program Files (x86)\Common Files\Oracle\Java\javapath\javaw.exe";
        if Path::new(oracle_path).is_file() {
            return oracle_path.to_string();
        }

        // Try which
        if let Ok(output) = std::process::Command::new("where").arg("javaw").output() {
            let stdout = String::from_utf8_lossy(&output.stdout);
            if let Some(first_line) = stdout.lines().next() {
                let trimmed = first_line.trim();
                if !trimmed.is_empty() {
                    return trimmed.to_string();
                }
            }
        }

        "javaw".to_string()
    } else if cfg!(target_os = "macos") {
        if let Ok(java_home) = std::env::var("JAVA_HOME") {
            let path = PathBuf::from(&java_home).join("bin").join("java");
            if path.is_file() {
                return path.to_string_lossy().to_string();
            }
        }

        if let Ok(output) = std::process::Command::new("which").arg("java").output() {
            let stdout = String::from_utf8_lossy(&output.stdout);
            let trimmed = stdout.trim();
            if !trimmed.is_empty() {
                return trimmed.to_string();
            }
        }

        "java".to_string()
    } else {
        // Linux
        if let Ok(java_home) = std::env::var("JAVA_HOME") {
            let path = PathBuf::from(&java_home).join("bin").join("java");
            if path.is_file() {
                return path.to_string_lossy().to_string();
            }
        }

        let alt_path = Path::new("/etc/alternatives/java");
        if alt_path.is_symlink() {
            if let Ok(target) = std::fs::read_link(alt_path) {
                return target.to_string_lossy().to_string();
            }
        }

        let jvm_link = Path::new("/usr/lib/jvm/default-runtime");
        if jvm_link.is_symlink() {
            if let Ok(target) = std::fs::read_link(jvm_link) {
                let java_path = Path::new("/usr/lib/jvm")
                    .join(target)
                    .join("bin")
                    .join("java");
                return java_path.to_string_lossy().to_string();
            }
        }

        if let Ok(output) = std::process::Command::new("which").arg("java").output() {
            let stdout = String::from_utf8_lossy(&output.stdout);
            let trimmed = stdout.trim();
            if !trimmed.is_empty() {
                return trimmed.to_string();
            }
        }

        "java".to_string()
    }
}

/// Returns the version of mcl-rs (minecraft-launcher-lib).
pub fn get_library_version() -> &'static str {
    "7.0"
}

/// Generates test options to launch Minecraft (for debugging only).
pub fn generate_test_options() -> MinecraftOptions {
    use rand::Rng;
    let mut rng = rand::thread_rng();
    let num: u32 = rng.gen_range(100..1000);

    MinecraftOptions {
        username: Some(format!("Player{}", num)),
        uuid: Some(uuid::Uuid::new_v4().to_string()),
        token: Some(String::new()),
        ..Default::default()
    }
}

/// Checks if the given version exists (installed or available from Mojang).
pub async fn is_version_valid(
    client: &reqwest::Client,
    version: &str,
    minecraft_directory: &Path,
) -> Result<bool> {
    if minecraft_directory.join("versions").join(version).is_dir() {
        return Ok(true);
    }
    let versions = get_version_list(client).await?;
    Ok(versions.iter().any(|v| v.id == version))
}

/// Checks if the given version is a vanilla version (offered by Mojang).
pub async fn is_vanilla_version(client: &reqwest::Client, version: &str) -> Result<bool> {
    let versions = get_version_list(client).await?;
    Ok(versions.iter().any(|v| v.id == version))
}

/// Checks if the current platform is supported.
pub fn is_platform_supported() -> bool {
    cfg!(target_os = "windows") || cfg!(target_os = "macos") || cfg!(target_os = "linux")
}

/// Checks if there is an existing Minecraft installation in the given directory.
pub fn is_minecraft_installed(minecraft_directory: &Path) -> bool {
    minecraft_directory.join("versions").is_dir()
        && minecraft_directory.join("libraries").is_dir()
        && minecraft_directory.join("assets").is_dir()
}
