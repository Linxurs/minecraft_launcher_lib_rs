// mcl-rs — install module
// Translated from minecraft_launcher_lib/install.py

use crate::error::{McError, Result};
use crate::helper;
use crate::natives::{extract_natives_file, get_natives};
use crate::runtime::install_jvm_runtime;
use crate::types::*;

use std::path::Path;

/// Install all libraries for a version (concurrent downloads).
pub async fn install_libraries(
    id: &str,
    libraries: &[ClientJsonLibrary],
    path: &Path,
    callback: &dyn ProgressCallback,
) -> Result<()> {
    let client = reqwest::Client::new();
    let default_options = MinecraftOptions::default();

    callback.set_status("Download Libraries");
    callback.set_max(libraries.len() as i64 - 1);

    let mut count: i64 = 0;

    for lib in libraries {
        // Check rules
        if let Some(rules) = &lib.rules {
            if !helper::parse_rule_list(rules, &default_options) {
                count += 1;
                callback.set_progress(count);
                continue;
            }
        }

        // Build download URL and path
        let parts: Vec<&str> = lib.name.split(':').collect();
        if parts.len() < 3 {
            count += 1;
            callback.set_progress(count);
            continue;
        }

        let download_base = lib
            .url
            .as_deref()
            .map(|u| u.trim_end_matches('/'))
            .unwrap_or("https://libraries.minecraft.net");

        let (lib_path_str, lib_name, version_raw) = (parts[0], parts[1], parts[2]);

        let (version, file_ext) = if let Some(idx) = version_raw.find('@') {
            (&version_raw[..idx], &version_raw[idx + 1..])
        } else {
            (version_raw, "jar")
        };

        // Build URL path
        let mut url_path = download_base.to_string();
        let mut current_path = path.join("libraries");
        for segment in lib_path_str.split('.') {
            url_path = format!("{}/{}", url_path, segment);
            current_path = current_path.join(segment);
        }
        url_path = format!("{}/{}/{}", url_path, lib_name, version);
        current_path = current_path.join(lib_name).join(version);

        let native = get_natives(lib);
        let jar_filename = format!("{}-{}.{}", lib_name, version, file_ext);
        let download_url = format!("{}/{}", url_path, jar_filename);

        // Download the main library jar
        let _ = helper::download_file(
            &client,
            &download_url,
            &current_path.join(&jar_filename),
            None,
            false,
            Some(path),
            false,
            callback,
        )
        .await;

        // Handle downloads section
        if let Some(downloads) = &lib.downloads {
            if let Some(artifact) = &downloads.artifact {
                if !artifact.url.is_empty() {
                    if let Some(art_path) = &artifact.path {
                        let _ = helper::download_file(
                            &client,
                            &artifact.url,
                            &path.join("libraries").join(art_path),
                            Some(&artifact.sha1),
                            false,
                            Some(path),
                            false,
                            callback,
                        )
                        .await;
                    }
                }
            }

            // Download native classifier
            if !native.is_empty() {
                if let Some(classifiers) = &downloads.classifiers {
                    if let Some(native_info) = classifiers.get(&native) {
                        let native_filename =
                            format!("{}-{}-{}.jar", lib_name, version, native);
                        let _ = helper::download_file(
                            &client,
                            &native_info.url,
                            &current_path.join(&native_filename),
                            Some(&native_info.sha1),
                            false,
                            Some(path),
                            false,
                            callback,
                        )
                        .await;

                        // Extract natives
                        let extract_path = path.join("versions").join(id).join("natives");
                        let exclude = lib
                            .extract
                            .as_ref()
                            .map(|e| e.exclude.clone())
                            .unwrap_or_default();
                        let _ = extract_natives_file(
                            &current_path.join(&native_filename),
                            &extract_path,
                            &exclude,
                        );
                    }
                }
            }
        } else if !native.is_empty() {
            // Old-style extract without downloads section
            if lib.extract.is_some() {
                let native_filename = format!("{}-{}-{}.jar", lib_name, version, native);
                let extract_path = path.join("versions").join(id).join("natives");
                let exclude = lib
                    .extract
                    .as_ref()
                    .map(|e| e.exclude.clone())
                    .unwrap_or_default();
                let _ = extract_natives_file(
                    &current_path.join(&native_filename),
                    &extract_path,
                    &exclude,
                );
            }
        }

        count += 1;
        callback.set_progress(count);
    }

    Ok(())
}

/// Install all assets for a version.
pub async fn install_assets(
    data: &ClientJson,
    path: &Path,
    callback: &dyn ProgressCallback,
) -> Result<()> {
    let asset_index = match &data.asset_index {
        Some(ai) => ai,
        None => return Ok(()),
    };

    callback.set_status("Download Assets");
    let client = reqwest::Client::new();

    // Download the asset index
    let assets_name = data.assets.as_deref().unwrap_or(&data.id);
    let index_path = path
        .join("assets")
        .join("indexes")
        .join(format!("{}.json", assets_name));

    helper::download_file(
        &client,
        &asset_index.url,
        &index_path,
        Some(&asset_index.sha1),
        false,
        None,
        false,
        callback,
    )
    .await?;

    // Read the asset index
    let file = std::fs::File::open(&index_path)?;
    let assets_data: AssetsJson = serde_json::from_reader(file)?;

    // Deduplicate by hash
    let mut unique_hashes: std::collections::HashSet<String> = std::collections::HashSet::new();
    for asset in assets_data.objects.values() {
        unique_hashes.insert(asset.hash.clone());
    }

    callback.set_max(unique_hashes.len() as i64 - 1);
    let mut count: i64 = 0;

    for filehash in &unique_hashes {
        let prefix = &filehash[..2];
        let url = format!(
            "https://resources.download.minecraft.net/{}/{}",
            prefix, filehash
        );
        let asset_path = path
            .join("assets")
            .join("objects")
            .join(prefix)
            .join(filehash);

        let _ = helper::download_file(
            &client,
            &url,
            &asset_path,
            Some(filehash),
            false,
            Some(path),
            false,
            callback,
        )
        .await;

        count += 1;
        callback.set_progress(count);
    }

    Ok(())
}

/// Internal function: install a version by its data.
async fn do_version_install(
    versionid: &str,
    path: &Path,
    callback: &dyn ProgressCallback,
    url: Option<&str>,
    sha1: Option<&str>,
) -> Result<()> {
    let client = reqwest::Client::new();

    // Download version JSON if URL provided
    if let Some(version_url) = url {
        let json_path = path
            .join("versions")
            .join(versionid)
            .join(format!("{}.json", versionid));
        helper::download_file(
            &client,
            version_url,
            &json_path,
            sha1,
            false,
            Some(path),
            false,
            callback,
        )
        .await?;
    }

    // Read version JSON
    let json_path = path
        .join("versions")
        .join(versionid)
        .join(format!("{}.json", versionid));
    let file = std::fs::File::open(&json_path)?;
    let mut version_data: ClientJson = serde_json::from_reader(file)?;

    // Handle inheritance (Forge)
    if version_data.inherits_from.is_some() {
        let inherits = version_data.inherits_from.clone().unwrap();
        let _ = Box::pin(install_minecraft_version(&inherits, path, callback)).await;
        version_data = helper::inherit_json(&version_data, path)?;
    }

    // Install libraries
    install_libraries(&version_data.id, &version_data.libraries, path, callback).await?;

    // Install assets
    install_assets(&version_data, path, callback).await?;

    // Download logging config
    if let Some(logging) = &version_data.logging {
        if let Some(client_logging) = logging.get("client") {
            let logger_file = path
                .join("assets")
                .join("log_configs")
                .join(&client_logging.file.id);
            let _ = helper::download_file(
                &client,
                &client_logging.file.url,
                &logger_file,
                Some(&client_logging.file.sha1),
                false,
                Some(path),
                false,
                callback,
            )
            .await;
        }
    }

    // Download minecraft.jar
    if let Some(downloads) = &version_data.downloads {
        if let Some(client_download) = downloads.get("client") {
            let jar_path = path
                .join("versions")
                .join(&version_data.id)
                .join(format!("{}.jar", version_data.id));
            let _ = helper::download_file(
                &client,
                &client_download.url,
                &jar_path,
                Some(&client_download.sha1),
                false,
                Some(path),
                false,
                callback,
            )
            .await;
        }
    }

    // Copy JAR for old Forge versions
    let jar_path = path
        .join("versions")
        .join(&version_data.id)
        .join(format!("{}.jar", version_data.id));
    if !jar_path.is_file() {
        if let Some(inherits) = &version_data.inherits_from {
            let source = path
                .join("versions")
                .join(inherits)
                .join(format!("{}.jar", inherits));
            if source.is_file() {
                let _ = std::fs::copy(&source, &jar_path);
            }
        }
    }

    // Install Java runtime if needed
    if let Some(java_ver) = &version_data.java_version {
        callback.set_status("Install java runtime");
        install_jvm_runtime(&java_ver.component, path, callback).await?;
    }

    callback.set_status("Installation complete");
    Ok(())
}

/// Installs a Minecraft version. Verifies and repairs existing installations.
/// Only missing or corrupted files will be downloaded.
pub async fn install_minecraft_version(
    version: &str,
    minecraft_directory: &Path,
    callback: &dyn ProgressCallback,
) -> Result<()> {
    let path = minecraft_directory;

    // Check if version JSON already exists locally
    let local_json = path
        .join("versions")
        .join(version)
        .join(format!("{}.json", version));
    if local_json.is_file() {
        return do_version_install(version, path, callback, None, None).await;
    }

    // Fetch version manifest to find the version URL
    let client = reqwest::Client::new();
    let manifest_text =
        helper::get_response_cached(&client, helper::version_manifest_url()).await?;
    let manifest: VersionManifest = serde_json::from_str(&manifest_text)?;

    for v in &manifest.versions {
        if v.id == version {
            return do_version_install(version, path, callback, Some(&v.url), Some(&v.sha1))
                .await;
        }
    }

    Err(McError::VersionNotFound {
        version: version.to_string(),
    })
}
