// mcl-rs — mrpack module
// Translated from minecraft_launcher_lib/mrpack.py

use crate::error::Result;
use crate::helper::{check_path_inside_minecraft_directory, download_file};
use crate::install::install_minecraft_version;
use crate::mod_loader::get_mod_loader;
use crate::types::{MrpackFile, MrpackIndex, MrpackInformation, MrpackInstallOptions};

use std::fs::File;
use std::path::Path;

fn filter_mrpack_files(
    file_list: &[MrpackFile],
    options: &MrpackInstallOptions,
) -> Vec<MrpackFile> {
    let mut filtered_list = Vec::new();

    let optional_files = options.optional_files.clone().unwrap_or_default();

    for file in file_list {
        if let Some(env) = &file.env {
            if env.client == "required" {
                filtered_list.push(file.clone());
            } else if env.client == "optional" && optional_files.contains(&file.path) {
                filtered_list.push(file.clone());
            }
        } else {
            filtered_list.push(file.clone());
        }
    }

    filtered_list
}

fn read_mrpack_index(path: &Path) -> Result<MrpackIndex> {
    let file = File::open(path)?;
    let mut archive = zip::ZipArchive::new(file)?;

    let mut index_file = archive.by_name("modrinth.index.json")?;
    let index: MrpackIndex = serde_json::from_reader(&mut index_file)?;

    Ok(index)
}

/// Gets some Information from a .mrpack file
pub fn get_mrpack_information(path: &Path) -> Result<MrpackInformation> {
    let index = read_mrpack_index(path)?;

    let mut optional_files = Vec::new();
    for file in &index.files {
        if let Some(env) = &file.env {
            if env.client == "optional" {
                optional_files.push(file.path.clone());
            }
        }
    }

    Ok(MrpackInformation {
        name: index.name,
        summary: index.summary.unwrap_or_default(),
        version_id: index.version_id,
        format_version: index.format_version,
        minecraft_version: index.dependencies.minecraft,
        optional_files,
    })
}

/// Installs a .mrpack file
pub async fn install_mrpack(
    client: &reqwest::Client,
    path: &Path,
    minecraft_directory: &Path,
    modpack_directory: Option<&Path>,
    options: Option<&MrpackInstallOptions>,
    callback: &dyn crate::types::ProgressCallback,
) -> Result<()> {
    let modpack_dir = modpack_directory.unwrap_or(minecraft_directory);
    let opts = options.cloned().unwrap_or_default();

    let index = read_mrpack_index(path)?;

    // Download files
    callback.set_status("Download mrpack files");
    let file_list = filter_mrpack_files(&index.files, &opts);
    callback.set_max(file_list.len() as i64);

    for (count, file) in file_list.iter().enumerate() {
        let full_path = modpack_dir.join(&file.path);
        check_path_inside_minecraft_directory(modpack_dir, &full_path)?;

        if let Some(url) = file.downloads.first() {
            download_file(
                client,
                url,
                &full_path,
                Some(&file.hashes.sha1),
                false,
                None,
                false,
                callback,
            )
            .await?;
        }

        callback.set_progress((count + 1) as i64);
    }

    // Extract overrides
    callback.set_status("Extract overrides");
    let file = File::open(path)?;
    let mut archive = zip::ZipArchive::new(file)?;

    for i in 0..archive.len() {
        let mut zip_file = archive.by_index(i)?;
        let name = zip_file.name().to_string();

        if (name.starts_with("overrides/") || name.starts_with("client-overrides/"))
            && zip_file.is_file()
        {
            let file_name = if name.starts_with("client-overrides/") {
                name.strip_prefix("client-overrides/").unwrap()
            } else {
                name.strip_prefix("overrides/").unwrap()
            };

            let full_path = modpack_dir.join(file_name);
            check_path_inside_minecraft_directory(modpack_dir, &full_path)?;

            callback.set_status(&format!("Extract {}", name));

            if let Some(parent) = full_path.parent() {
                std::fs::create_dir_all(parent)?;
            }

            let mut out = File::create(&full_path)?;
            std::io::copy(&mut zip_file, &mut out)?;
        }
    }

    if opts.skip_dependencies_install.unwrap_or(false) {
        return Ok(());
    }

    // Install dependencies
    let mc_version = &index.dependencies.minecraft;
    callback.set_status(&format!("Installing Minecraft {}", mc_version));
    let _ = Box::pin(install_minecraft_version(
        mc_version,
        minecraft_directory,
        callback,
    ))
    .await;

    if let Some(forge_ver) = &index.dependencies.forge {
        callback.set_status(&format!(
            "Installing Forge {} for Minecraft {}",
            forge_ver, mc_version
        ));
        let loader = get_mod_loader("forge")?;
        loader
            .install(
                client,
                mc_version,
                minecraft_directory,
                Some(forge_ver),
                None,
                callback,
            )
            .await?;
    } else if let Some(neo_ver) = &index.dependencies.neoforge {
        callback.set_status(&format!(
            "Installing Neoforge {} for Minecraft {}",
            neo_ver, mc_version
        ));
        let loader = get_mod_loader("neoforge")?;
        loader
            .install(
                client,
                mc_version,
                minecraft_directory,
                Some(neo_ver),
                None,
                callback,
            )
            .await?;
    } else if let Some(fabric_ver) = &index.dependencies.fabric_loader {
        callback.set_status(&format!(
            "Installing Fabric {} for Minecraft {}",
            fabric_ver, mc_version
        ));
        let loader = get_mod_loader("fabric")?;
        loader
            .install(
                client,
                mc_version,
                minecraft_directory,
                Some(fabric_ver),
                None,
                callback,
            )
            .await?;
    } else if let Some(quilt_ver) = &index.dependencies.quilt_loader {
        callback.set_status(&format!(
            "Installing Quilt {} for Minecraft {}",
            quilt_ver, mc_version
        ));
        let loader = get_mod_loader("quilt")?;
        loader
            .install(
                client,
                mc_version,
                minecraft_directory,
                Some(quilt_ver),
                None,
                callback,
            )
            .await?;
    }

    Ok(())
}

/// Returns the Version that needs to be used with command::get_minecraft_command
pub fn get_mrpack_launch_version(path: &Path) -> Result<String> {
    let index = read_mrpack_index(path)?;

    if let Some(forge) = index.dependencies.forge {
        Ok(format!("{}-forge-{}", index.dependencies.minecraft, forge))
    } else if let Some(neoforge) = index.dependencies.neoforge {
        Ok(format!("neoforge-{}", neoforge))
    } else if let Some(fabric) = index.dependencies.fabric_loader {
        Ok(format!(
            "fabric-loader-{}-{}",
            fabric, index.dependencies.minecraft
        ))
    } else if let Some(quilt) = index.dependencies.quilt_loader {
        Ok(format!(
            "quilt-loader-{}-{}",
            quilt, index.dependencies.minecraft
        ))
    } else {
        Ok(index.dependencies.minecraft.clone())
    }
}
