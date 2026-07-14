// mcl-rs — runtime module
// Translated from minecraft_launcher_lib/runtime.py

use crate::error::{McError, Result};
use crate::helper;
use crate::types::*;

use std::path::{Path, PathBuf};

const JVM_MANIFEST_URL: &str = "https://launchermeta.mojang.com/v1/products/java-runtime/2ec0cc96c44e5a76b9c8b7c39df7210883d12871/all.json";

/// Get the platform string used to identify the current platform in runtime manifests.
fn get_jvm_platform_string() -> &'static str {
    if cfg!(target_os = "windows") {
        if cfg!(target_pointer_width = "32") {
            "windows-x86"
        } else {
            "windows-x64"
        }
    } else if cfg!(target_os = "linux") {
        if cfg!(target_pointer_width = "32") {
            "linux-i386"
        } else {
            "linux"
        }
    } else if cfg!(target_os = "macos") {
        if cfg!(target_arch = "aarch64") {
            "mac-os-arm64"
        } else {
            "mac-os"
        }
    } else {
        "gamecore"
    }
}

/// Returns a list of all available JVM runtimes.
pub async fn get_jvm_runtimes(client: &reqwest::Client) -> Result<Vec<String>> {
    let text = helper::get_response_cached(client, JVM_MANIFEST_URL).await?;
    let manifest: serde_json::Value = serde_json::from_str(&text)?;
    let platform = get_jvm_platform_string();

    let mut jvm_list = Vec::new();
    if let Some(platform_obj) = manifest.get(platform).and_then(|v| v.as_object()) {
        for key in platform_obj.keys() {
            jvm_list.push(key.clone());
        }
    }

    Ok(jvm_list)
}

/// Returns a list of all installed JVM runtimes.
pub fn get_installed_jvm_runtimes(minecraft_directory: &Path) -> Vec<String> {
    let runtime_dir = minecraft_directory.join("runtime");
    match std::fs::read_dir(&runtime_dir) {
        Ok(entries) => entries
            .filter_map(|e| {
                e.ok()
                    .and_then(|entry| entry.file_name().into_string().ok())
            })
            .collect(),
        Err(_) => Vec::new(),
    }
}

/// Installs the given JVM runtime version.
pub async fn install_jvm_runtime(
    jvm_version: &str,
    minecraft_directory: &Path,
    callback: &dyn ProgressCallback,
) -> Result<()> {
    let client = reqwest::Client::new();
    let text = helper::get_response_cached(&client, JVM_MANIFEST_URL).await?;
    let manifest: serde_json::Value = serde_json::from_str(&text)?;
    let platform = get_jvm_platform_string();

    // Check if the JVM version exists
    let platform_data = manifest
        .get(platform)
        .ok_or_else(|| McError::PlatformNotSupported)?;

    let jvm_data = platform_data
        .get(jvm_version)
        .ok_or_else(|| McError::VersionNotFound {
            version: jvm_version.to_string(),
        })?;

    let jvm_array = jvm_data
        .as_array()
        .ok_or_else(|| McError::VersionNotFound {
            version: jvm_version.to_string(),
        })?;

    if jvm_array.is_empty() {
        return Ok(());
    }

    // Get the platform manifest URL
    let manifest_url = jvm_array[0]["manifest"]["url"]
        .as_str()
        .ok_or_else(|| McError::Other("Missing manifest URL".to_string()))?;

    let version_name = jvm_array[0]["version"]["name"]
        .as_str()
        .unwrap_or(jvm_version);

    // Download and parse the platform manifest
    let platform_manifest_text = helper::get_response_cached(&client, manifest_url).await?;
    let platform_manifest: PlatformManifest = serde_json::from_str(&platform_manifest_text)?;

    let base_path = minecraft_directory
        .join("runtime")
        .join(jvm_version)
        .join(platform)
        .join(jvm_version);

    let file_count = platform_manifest.files.len();
    callback.set_max(file_count as i64 - 1);
    let mut count: i64 = 0;
    let mut file_list: Vec<String> = Vec::new();

    for (key, value) in &platform_manifest.files {
        let current_path = base_path.join(key);

        match value.file_type.as_str() {
            "file" => {
                if let Some(downloads) = &value.downloads {
                    // Prefer LZMA compressed
                    if let Some(lzma_info) = downloads.get("lzma") {
                        if let Some(raw_info) = downloads.get("raw") {
                            let _ = helper::download_file(
                                &client,
                                &lzma_info.url,
                                &current_path,
                                Some(&raw_info.sha1),
                                true,
                                None,
                                false,
                                callback,
                            )
                            .await;
                        }
                    } else if let Some(raw_info) = downloads.get("raw") {
                        let _ = helper::download_file(
                            &client,
                            &raw_info.url,
                            &current_path,
                            Some(&raw_info.sha1),
                            false,
                            None,
                            false,
                            callback,
                        )
                        .await;
                    }

                    // Make executable on Unix
                    #[cfg(unix)]
                    {
                        if value.executable.unwrap_or(false) {
                            use std::os::unix::fs::PermissionsExt;
                            if let Ok(metadata) = std::fs::metadata(&current_path) {
                                let mut perms = metadata.permissions();
                                perms.set_mode(0o755);
                                let _ = std::fs::set_permissions(&current_path, perms);
                            }
                        }
                    }

                    file_list.push(key.clone());
                }
            }
            "directory" => {
                let _ = std::fs::create_dir_all(&current_path);
            }
            "link" => {
                if let Some(target) = &value.target {
                    if let Some(parent) = current_path.parent() {
                        let _ = std::fs::create_dir_all(parent);
                    }
                    #[cfg(unix)]
                    {
                        let _ = std::os::unix::fs::symlink(target, &current_path);
                    }
                    #[cfg(windows)]
                    {
                        // On Windows, symlinks might need admin privileges
                        // Try to create a junction or just skip
                        let _ = std::os::windows::fs::symlink_file(target, &current_path);
                    }
                }
            }
            _ => {}
        }

        count += 1;
        callback.set_progress(count);
    }

    // Write .version file
    let version_path = minecraft_directory
        .join("runtime")
        .join(jvm_version)
        .join(platform)
        .join(".version");
    if let Some(parent) = version_path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let _ = std::fs::write(&version_path, version_name);

    // Write .sha1 file
    let sha1_path = minecraft_directory
        .join("runtime")
        .join(jvm_version)
        .join(platform)
        .join(format!("{}.sha1", jvm_version));

    let mut sha1_content = String::new();
    for file_key in &file_list {
        let file_path = base_path.join(file_key);
        if let Ok(sha1) = helper::get_sha1_hash(&file_path) {
            if let Ok(meta) = std::fs::metadata(&file_path) {
                // Approximate ctime_ns with modified time
                let ctime = meta
                    .modified()
                    .ok()
                    .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                    .map(|d| d.as_nanos())
                    .unwrap_or(0);
                sha1_content.push_str(&format!("{} /#// {} {}\n", file_key, sha1, ctime));
            }
        }
    }
    let _ = std::fs::write(&sha1_path, sha1_content);

    Ok(())
}

/// Returns the path to the Java executable for a given JVM runtime version.
/// Returns None if not found.
pub fn get_executable_path(jvm_version: &str, minecraft_directory: &Path) -> Option<PathBuf> {
    let platform = get_jvm_platform_string();
    let base = minecraft_directory
        .join("runtime")
        .join(jvm_version)
        .join(platform)
        .join(jvm_version);

    // Standard path
    let java_path = base.join("bin").join("java");
    if java_path.is_file() {
        return Some(java_path);
    }

    // Windows .exe
    let java_exe = base.join("bin").join("java.exe");
    if java_exe.is_file() {
        return Some(java_exe);
    }

    // macOS jre.bundle path
    let mac_path = base
        .join("jre.bundle")
        .join("Contents")
        .join("Home")
        .join("bin")
        .join("java");
    if mac_path.is_file() {
        return Some(mac_path);
    }

    None
}

/// Returns information about a JVM runtime version.
pub async fn get_jvm_runtime_information(
    client: &reqwest::Client,
    jvm_version: &str,
) -> Result<JvmRuntimeInformation> {
    let text = helper::get_response_cached(client, JVM_MANIFEST_URL).await?;
    let manifest: serde_json::Value = serde_json::from_str(&text)?;
    let platform = get_jvm_platform_string();

    let jvm_data = manifest
        .get(platform)
        .and_then(|p| p.get(jvm_version))
        .ok_or_else(|| McError::VersionNotFound {
            version: jvm_version.to_string(),
        })?;

    let jvm_array = jvm_data
        .as_array()
        .ok_or_else(|| McError::VersionNotFound {
            version: jvm_version.to_string(),
        })?;

    if jvm_array.is_empty() {
        return Err(McError::PlatformNotSupported);
    }

    let name = jvm_array[0]["version"]["name"]
        .as_str()
        .unwrap_or("")
        .to_string();

    let released_str = jvm_array[0]["version"]["released"]
        .as_str()
        .unwrap_or("1970-01-01T00:00:00Z");

    let released = chrono::DateTime::parse_from_rfc3339(released_str)
        .map(|dt| dt.with_timezone(&chrono::Utc))
        .unwrap_or_else(|_| chrono::Utc::now());

    Ok(JvmRuntimeInformation { name, released })
}

/// Returns runtime information for a specific Minecraft version.
pub async fn get_version_runtime_information(
    client: &reqwest::Client,
    version: &str,
    minecraft_directory: &Path,
) -> Result<Option<VersionRuntimeInformation>> {
    let data = helper::get_client_json(client, version, minecraft_directory).await?;

    match data.java_version {
        Some(jv) => Ok(Some(VersionRuntimeInformation {
            name: jv.component,
            java_major_version: jv.major_version,
        })),
        None => Ok(None),
    }
}
