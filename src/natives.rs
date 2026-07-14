// mcl-rs — natives module
// Translated from minecraft_launcher_lib/natives.py

use crate::error::{McError, Result};
use crate::helper;
use crate::types::*;

use std::io::Read;
use std::path::Path;

/// Returns the native classifier string for the current platform.
/// Returns empty string if no native is needed.
pub fn get_natives(lib: &ClientJsonLibrary) -> String {
    let arch_type = if cfg!(target_pointer_width = "32") {
        "32"
    } else {
        "64"
    };

    if let Some(natives_map) = &lib.natives {
        let key = if cfg!(target_os = "windows") {
            "windows"
        } else if cfg!(target_os = "macos") {
            "osx"
        } else {
            "linux"
        };

        if let Some(native_val) = natives_map.get(key) {
            return native_val.replace("${arch}", arch_type);
        }
    }

    String::new()
}

/// Unpack natives from a JAR file, excluding specified paths.
pub fn extract_natives_file(
    filename: &Path,
    extract_path: &Path,
    exclude: &[String],
) -> Result<()> {
    let _ = std::fs::create_dir_all(extract_path);

    let file = std::fs::File::open(filename)?;
    let mut archive = zip::ZipArchive::new(file)?;

    for i in 0..archive.len() {
        let mut entry = archive.by_index(i)?;
        let name = entry.name().to_string();

        // Check if this entry should be excluded
        let should_exclude = exclude.iter().any(|e| name.starts_with(e.as_str()));
        if should_exclude {
            continue;
        }

        // Skip directories
        if entry.is_dir() {
            continue;
        }

        let out_path = extract_path.join(&name);
        if let Some(parent) = out_path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }

        let mut buf = Vec::new();
        entry.read_to_end(&mut buf)?;
        std::fs::write(&out_path, &buf)?;
    }

    Ok(())
}

/// Extract all native libraries from a version into the given directory.
pub fn extract_natives(
    version: &str,
    minecraft_directory: &Path,
    extract_path: &Path,
) -> Result<()> {
    let json_path = minecraft_directory
        .join("versions")
        .join(version)
        .join(format!("{}.json", version));

    if !json_path.is_file() {
        return Err(McError::VersionNotFound {
            version: version.to_string(),
        });
    }

    let file = std::fs::File::open(&json_path)?;
    let mut data: ClientJson = serde_json::from_reader(file)?;

    if data.inherits_from.is_some() {
        data = helper::inherit_json(&data, minecraft_directory)?;
    }

    let default_options = MinecraftOptions::default();

    for lib in &data.libraries {
        // Check rules
        if let Some(rules) = &lib.rules {
            if !helper::parse_rule_list(rules, &default_options) {
                continue;
            }
        }

        let current_path = helper::get_library_path(&lib.name, minecraft_directory);
        let native = get_natives(lib);

        if native.is_empty() {
            continue;
        }

        // Build native JAR path
        let stem = current_path
            .file_stem()
            .unwrap_or_default()
            .to_string_lossy();
        let ext = current_path
            .extension()
            .map(|e| e.to_string_lossy().to_string())
            .unwrap_or_else(|| "jar".to_string());
        let native_path = current_path.with_file_name(format!("{}-{}.{}", stem, native, ext));

        let exclude = lib
            .extract
            .as_ref()
            .map(|e| e.exclude.clone())
            .unwrap_or_default();

        let _ = extract_natives_file(&native_path, extract_path, &exclude);
    }

    Ok(())
}
