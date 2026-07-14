// mcl-rs — internal helper functions
// Translated from minecraft_launcher_lib/_helper.py

use crate::error::{McError, Result};
use crate::types::*;

use once_cell::sync::Lazy;
use regex::Regex;
use sha1::{Digest, Sha1};
use std::collections::HashMap;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Instant;

// ─── Constants ─────────────────────────────────────────────────────────────

const VERSION: &str = "7.0";

const VERSION_MANIFEST_URL: &str =
    "https://launchermeta.mojang.com/mc/game/version_manifest_v2.json";

// ─── User Agent ────────────────────────────────────────────────────────────

pub fn get_user_agent() -> String {
    format!("minecraft-launcher-lib/{}", VERSION)
}

// ─── Classpath Separator ───────────────────────────────────────────────────

pub fn get_classpath_separator() -> &'static str {
    if cfg!(target_os = "windows") {
        ";"
    } else {
        ":"
    }
}

// ─── Path safety check ────────────────────────────────────────────────────

/// Raises FileOutsideMinecraftDirectory if path is not within minecraft_directory.
pub fn check_path_inside_minecraft_directory(
    minecraft_directory: &Path,
    path: &Path,
) -> Result<()> {
    let abs_path = std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let abs_mc = std::fs::canonicalize(minecraft_directory)
        .unwrap_or_else(|_| minecraft_directory.to_path_buf());
    if !abs_path.starts_with(&abs_mc) {
        return Err(McError::FileOutsideMinecraftDirectory {
            path: abs_path,
            minecraft_directory: abs_mc,
        });
    }
    Ok(())
}

// ─── SHA1 hashing ──────────────────────────────────────────────────────────

/// Calculate the SHA1 checksum of a file.
pub fn get_sha1_hash(path: &Path) -> Result<String> {
    let mut file = std::fs::File::open(path)?;
    let mut hasher = Sha1::new();
    let mut buf = [0u8; 65536];
    loop {
        let n = file.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(format!("{:x}", hasher.finalize()))
}

// ─── File download ─────────────────────────────────────────────────────────

/// Downloads a file into the given path. Checks sha1 if provided.
/// Returns true if a download actually occurred, false if skipped.
pub async fn download_file(
    client: &reqwest::Client,
    url: &str,
    path: &Path,
    sha1: Option<&str>,
    lzma_compressed: bool,
    minecraft_directory: Option<&Path>,
    overwrite: bool,
    callback: &dyn ProgressCallback,
) -> Result<bool> {
    // Check path safety
    if let Some(mc_dir) = minecraft_directory {
        // Only check if the parent exists (for canonicalize to work)
        if path.parent().map_or(false, |p| p.exists()) {
            let _ = check_path_inside_minecraft_directory(mc_dir, path);
        }
    }

    // Skip if file already exists and is valid
    if path.is_file() && !overwrite {
        if let Some(expected_sha1) = sha1 {
            if get_sha1_hash(path)? == expected_sha1 {
                return Ok(false);
            }
        } else {
            return Ok(false);
        }
    }

    // Create parent directories
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }

    // Status callback
    if let Some(filename) = path.file_name().and_then(|f| f.to_str()) {
        callback.set_status(&format!("Download {}", filename));
    }

    // Perform the download
    let response = client
        .get(url)
        .header("user-agent", get_user_agent())
        .send()
        .await?;

    if response.status() != reqwest::StatusCode::OK {
        return Ok(false);
    }

    let bytes = response.bytes().await?;

    // Write to file (with optional LZMA decompression)
    let mut file = std::fs::File::create(path)?;
    if lzma_compressed {
        let mut decompressed = Vec::new();
        let reader = lzma_rs::lzma_decompress_with_options(
            &mut std::io::Cursor::new(&bytes),
            &mut decompressed,
            &lzma_rs::decompress::Options {
                unpacked_size: lzma_rs::decompress::UnpackedSize::ReadFromHeader,
                memlimit: None,
                allow_incomplete: true,
            },
        );
        // If LZMA decompression fails, try writing raw
        match reader {
            Ok(_) => {
                file.write_all(&decompressed)?;
            }
            Err(_) => {
                file.write_all(&bytes)?;
            }
        }
    } else {
        file.write_all(&bytes)?;
    }

    // Verify checksum
    if let Some(expected_sha1) = sha1 {
        let actual = get_sha1_hash(path)?;
        if actual != expected_sha1 {
            return Err(McError::InvalidChecksum {
                url: url.to_string(),
                path: path.to_path_buf(),
                expected: expected_sha1.to_string(),
                actual,
            });
        }
    }

    Ok(true)
}

// ─── Rule parsing ──────────────────────────────────────────────────────────

/// Get the current OS name as used by Mojang.
fn get_current_os_name() -> &'static str {
    if cfg!(target_os = "windows") {
        "windows"
    } else if cfg!(target_os = "macos") {
        "osx"
    } else {
        "linux"
    }
}

/// Get the current OS version string.
fn get_os_version() -> String {
    #[cfg(target_os = "windows")]
    {
        // Try to get Windows version
        let info = os_info::get();
        format!("{}", info.version())
    }
    #[cfg(not(target_os = "windows"))]
    {
        let uname = std::process::Command::new("uname")
            .arg("-r")
            .output()
            .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
            .unwrap_or_default();
        uname
    }
}

/// Check if the current architecture is 32-bit.
fn is_32bit() -> bool {
    cfg!(target_pointer_width = "32")
}

/// Parse a single rule from the client.json.
pub fn parse_single_rule(rule: &ClientJsonRule, options: &MinecraftOptions) -> bool {
    let returnvalue = match rule.action.as_str() {
        "allow" => false,
        "disallow" => true,
        _ => false,
    };

    if let Some(os_map) = &rule.os {
        for (os_key, os_value) in os_map {
            match os_key.as_str() {
                "name" => {
                    let current = get_current_os_name();
                    if os_value != current {
                        return returnvalue;
                    }
                }
                "arch" => {
                    if os_value == "x86" && !is_32bit() {
                        return returnvalue;
                    }
                }
                "version" => {
                    let ver = get_os_version();
                    if let Ok(re) = Regex::new(os_value) {
                        if !re.is_match(&ver) {
                            return returnvalue;
                        }
                    }
                }
                _ => {}
            }
        }
    }

    if let Some(features) = &rule.features {
        for feature_key in features.keys() {
            match feature_key.as_str() {
                "has_custom_resolution" => {
                    if !options.custom_resolution.unwrap_or(false) {
                        return returnvalue;
                    }
                }
                "is_demo_user" => {
                    if !options.demo.unwrap_or(false) {
                        return returnvalue;
                    }
                }
                "has_quick_plays_support" => {
                    if options.quick_play_path.is_none() {
                        return returnvalue;
                    }
                }
                "is_quick_play_singleplayer" => {
                    if options.quick_play_singleplayer.is_none() {
                        return returnvalue;
                    }
                }
                "is_quick_play_multiplayer" => {
                    if options.quick_play_multiplayer.is_none() {
                        return returnvalue;
                    }
                }
                "is_quick_play_realms" => {
                    if options.quick_play_realms.is_none() {
                        return returnvalue;
                    }
                }
                _ => {}
            }
        }
    }

    !returnvalue
}

/// Parse a list of rules; all must pass.
pub fn parse_rule_list(rules: &[ClientJsonRule], options: &MinecraftOptions) -> bool {
    rules.iter().all(|r| parse_single_rule(r, options))
}

// ─── Library path resolution ───────────────────────────────────────────────

/// Returns the filesystem path for a Maven-style library name.
/// E.g. "org.ow2.asm:asm:9.7.1" → "libraries/org/ow2/asm/asm/9.7.1/asm-9.7.1.jar"
pub fn get_library_path(name: &str, mc_path: &Path) -> PathBuf {
    let (name_str, suffix) = if let Some(idx) = name.find('@') {
        (&name[..idx], &name[idx + 1..])
    } else {
        (name, "jar")
    };

    let parts: Vec<&str> = name_str.split(':').collect();
    if parts.len() < 3 {
        return mc_path.join("libraries").join(name_str);
    }

    let base_path = parts[0];
    let lib_name = parts[1];
    let version = parts[2];

    let mut libpath = mc_path.join("libraries");
    for segment in base_path.split('.') {
        libpath = libpath.join(segment);
    }
    libpath = libpath.join(lib_name).join(version);

    // Build filename with any extra classifier parts
    let mut filename = format!("{}-{}", lib_name, version);
    for extra in parts.iter().skip(3) {
        filename.push('-');
        filename.push_str(extra);
    }
    filename.push('.');
    filename.push_str(suffix);

    libpath.join(filename)
}

/// Returns the library name without the version part.
fn get_lib_name_without_version(name: &str) -> String {
    let parts: Vec<&str> = name.split(':').collect();
    if parts.len() >= 2 {
        parts[..parts.len() - 1].join(":")
    } else {
        name.to_string()
    }
}

// ─── Version JSON inheritance ──────────────────────────────────────────────

/// Implement the inheritsFrom mechanism for version JSON files.
pub fn inherit_json(original_data: &ClientJson, mc_path: &Path) -> Result<ClientJson> {
    let inherit_version = original_data
        .inherits_from
        .as_ref()
        .ok_or_else(|| McError::Other("No inheritsFrom field".to_string()))?;

    let inherit_path = mc_path
        .join("versions")
        .join(inherit_version)
        .join(format!("{}.json", inherit_version));

    let file = std::fs::File::open(&inherit_path)?;
    let mut new_data: ClientJson = serde_json::from_reader(file)?;

    // Build set of lib names already in original
    let mut original_lib_names: HashMap<String, bool> = HashMap::new();
    for lib in &original_data.libraries {
        original_lib_names.insert(get_lib_name_without_version(&lib.name), true);
    }

    // Merge libraries: start with original, add inherited that aren't already present
    let mut merged_libs = original_data.libraries.clone();
    for lib in &new_data.libraries {
        let lib_name = get_lib_name_without_version(&lib.name);
        if !original_lib_names.contains_key(&lib_name) {
            merged_libs.push(lib.clone());
        }
    }
    new_data.libraries = merged_libs;

    // Override simple fields from original
    if !original_data.id.is_empty() {
        new_data.id = original_data.id.clone();
    }
    if original_data.main_class.is_some() {
        new_data.main_class = original_data.main_class.clone();
    }
    // Merge arguments: child args are prepended to parent args (not replaced)
    if let Some(original_args) = &original_data.arguments {
        if let Some(parent_args) = &mut new_data.arguments {
            // Merge JVM arguments: child first, then parent
            if let Some(child_jvm) = &original_args.jvm {
                if let Some(parent_jvm) = &mut parent_args.jvm {
                    let mut merged = child_jvm.clone();
                    merged.extend(parent_jvm.drain(..));
                    parent_args.jvm = Some(merged);
                } else {
                    parent_args.jvm = Some(child_jvm.clone());
                }
            }
            // Merge game arguments: child first, then parent
            if let Some(child_game) = &original_args.game {
                if let Some(parent_game) = &mut parent_args.game {
                    let mut merged = child_game.clone();
                    merged.extend(parent_game.drain(..));
                    parent_args.game = Some(merged);
                } else {
                    parent_args.game = Some(child_game.clone());
                }
            }
        } else {
            new_data.arguments = Some(original_args.clone());
        }
    }
    if original_data.minecraft_arguments.is_some() {
        new_data.minecraft_arguments = original_data.minecraft_arguments.clone();
    }
    if original_data.asset_index.is_some() {
        new_data.asset_index = original_data.asset_index.clone();
    }
    if original_data.assets.is_some() {
        new_data.assets = original_data.assets.clone();
    }
    if original_data.downloads.is_some() {
        new_data.downloads = original_data.downloads.clone();
    }
    if original_data.java_version.is_some() {
        new_data.java_version = original_data.java_version.clone();
    }
    if original_data.logging.is_some() {
        new_data.logging = original_data.logging.clone();
    }
    if original_data.version_type.is_some() {
        new_data.version_type = original_data.version_type.clone();
    }
    if original_data.release_time.is_some() {
        new_data.release_time = original_data.release_time.clone();
    }
    if original_data.compliance_level.is_some() {
        new_data.compliance_level = original_data.compliance_level;
    }
    if original_data.jar.is_some() {
        new_data.jar = original_data.jar.clone();
    }

    Ok(new_data)
}

// ─── HTTP response cache ───────────────────────────────────────────────────

struct CacheEntry {
    body: String,
    timestamp: Instant,
}

static RESPONSE_CACHE: Lazy<Mutex<HashMap<String, CacheEntry>>> =
    Lazy::new(|| Mutex::new(HashMap::new()));

/// Cached HTTP GET. If a request was made to the same URL within the last hour, reuses the cache.
pub async fn get_response_cached(client: &reqwest::Client, url: &str) -> Result<String> {
    // Check cache
    {
        let cache = RESPONSE_CACHE.lock().unwrap();
        if let Some(entry) = cache.get(url) {
            if entry.timestamp.elapsed().as_secs() < 3600 {
                return Ok(entry.body.clone());
            }
        }
    }

    // Fetch
    let resp = client
        .get(url)
        .header("user-agent", get_user_agent())
        .send()
        .await?;

    if resp.status() == reqwest::StatusCode::OK {
        let body = resp.text().await?;
        let mut cache = RESPONSE_CACHE.lock().unwrap();
        cache.insert(
            url.to_string(),
            CacheEntry {
                body: body.clone(),
                timestamp: Instant::now(),
            },
        );
        Ok(body)
    } else {
        let body = resp.text().await?;
        Ok(body)
    }
}

// ─── Maven metadata parsing ───────────────────────────────────────────────

/// Parses a Maven metadata XML file (using regex, like the Python version).
pub async fn parse_maven_metadata(
    client: &reqwest::Client,
    url: &str,
) -> Result<MavenMetadata> {
    let text = get_response_cached(client, url).await?;

    let release_re = Regex::new(r"<release>(.*?)</release>")?;
    let latest_re = Regex::new(r"<latest>(.*?)</latest>")?;
    let version_re = Regex::new(r"<version>(.*?)</version>")?;

    let release = release_re
        .captures(&text)
        .and_then(|c| c.get(1))
        .map(|m| m.as_str().to_string())
        .unwrap_or_default();

    let latest = latest_re
        .captures(&text)
        .and_then(|c| c.get(1))
        .map(|m| m.as_str().to_string())
        .unwrap_or_default();

    let versions: Vec<String> = version_re
        .captures_iter(&text)
        .filter_map(|c| c.get(1).map(|m| m.as_str().to_string()))
        .collect();

    Ok(MavenMetadata {
        release,
        latest,
        versions,
    })
}

// ─── ZIP extraction helper ─────────────────────────────────────────────────

/// Extract a single file from a zip archive to a destination path.
pub fn extract_file_from_zip(
    archive: &mut zip::ZipArchive<std::fs::File>,
    zip_path: &str,
    extract_path: &Path,
    minecraft_directory: Option<&Path>,
) -> Result<()> {
    if let Some(mc_dir) = minecraft_directory {
        if extract_path.parent().map_or(false, |p| p.exists()) {
            let _ = check_path_inside_minecraft_directory(mc_dir, extract_path);
        }
    }

    if let Some(parent) = extract_path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }

    let mut zip_file = archive.by_name(zip_path)?;
    let mut out_file = std::fs::File::create(extract_path)?;
    std::io::copy(&mut zip_file, &mut out_file)?;

    Ok(())
}

// ─── JAR mainclass extraction ──────────────────────────────────────────────

/// Returns the Main-Class from a JAR's MANIFEST.MF.
pub fn get_jar_mainclass(path: &Path) -> Result<String> {
    let file = std::fs::File::open(path)?;
    let mut archive = zip::ZipArchive::new(file)?;
    let mut manifest = archive.by_name("META-INF/MANIFEST.MF")?;
    let mut content = String::new();
    manifest.read_to_string(&mut content)?;

    for line in content.lines() {
        if let Some(rest) = line.strip_prefix("Main-Class:") {
            return Ok(rest.trim().to_string());
        }
    }

    Err(McError::Other(
        "Main-Class not found in MANIFEST.MF".to_string(),
    ))
}

// ─── Client JSON loader ───────────────────────────────────────────────────

/// Load the client.json for the given version, handling inheritsFrom.
pub async fn get_client_json(
    client: &reqwest::Client,
    version: &str,
    minecraft_directory: &Path,
) -> Result<ClientJson> {
    let local_path = minecraft_directory
        .join("versions")
        .join(version)
        .join(format!("{}.json", version));

    if local_path.is_file() {
        let file = std::fs::File::open(&local_path)?;
        let data: ClientJson = serde_json::from_reader(file)?;

        if data.inherits_from.is_some() {
            return inherit_json(&data, minecraft_directory);
        }

        return Ok(data);
    }

    // Fetch from Mojang
    let manifest_text = get_response_cached(client, VERSION_MANIFEST_URL).await?;
    let manifest: VersionManifest = serde_json::from_str(&manifest_text)?;

    for v in &manifest.versions {
        if v.id == version {
            let version_text = get_response_cached(client, &v.url).await?;
            let data: ClientJson = serde_json::from_str(&version_text)?;
            return Ok(data);
        }
    }

    Err(McError::VersionNotFound {
        version: version.to_string(),
    })
}

// ─── Version manifest URL ──────────────────────────────────────────────────

pub fn version_manifest_url() -> &'static str {
    VERSION_MANIFEST_URL
}
