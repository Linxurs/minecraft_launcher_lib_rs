// mcl-rs — vanilla_launcher module
// Translated from minecraft_launcher_lib/vanilla_launcher.py

use crate::error::{McError, Result};
use crate::types::{CustomResolution, MinecraftOptions, VanillaLauncherProfile};
use crate::utils::get_latest_version;

use chrono::Utc;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::Path;
use uuid::Uuid;

// Internal schema for launcher_profiles.json
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct VanillaLauncherProfilesJson {
    pub profiles: HashMap<String, VanillaLauncherProfilesJsonProfile>,
    pub settings: HashMap<String, serde_json::Value>,
    pub version: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
struct VanillaLauncherProfilesJsonProfile {
    pub name: String,
    #[serde(rename = "type")]
    pub profile_type: String,
    pub last_version_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub game_dir: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub java_dir: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub java_args: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resolution: Option<CustomResolution>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_used: Option<String>,
}

fn is_vanilla_launcher_profile_valid(vanilla_profile: &VanillaLauncherProfile) -> bool {
    let vt = vanilla_profile.version_type.as_str();
    if vt != "latest-release" && vt != "latest-snapshot" && vt != "custom" {
        return false;
    }

    if vt == "custom" && vanilla_profile.version.is_none() {
        return false;
    }

    true
}

/// Loads the profiles of the Vanilla Launcher from the given Minecraft directory.
pub fn load_vanilla_launcher_profiles(minecraft_directory: &Path) -> Result<Vec<VanillaLauncherProfile>> {
    let profiles_path = minecraft_directory.join("launcher_profiles.json");
    if !profiles_path.is_file() {
        return Ok(Vec::new());
    }

    let file = std::fs::File::open(profiles_path)?;
    let data: VanillaLauncherProfilesJson = serde_json::from_reader(file)?;

    let mut profile_list = Vec::new();
    for value in data.profiles.values() {
        let name = match value.profile_type.as_str() {
            "latest-release" => "Latest release".to_string(),
            "latest-snapshot" => "Latest snapshot".to_string(),
            _ => value.name.clone(),
        };

        let (version_type, version) = match value.last_version_id.as_str() {
            "latest-release" => ("latest-release".to_string(), None),
            "latest-snapshot" => ("latest-snapshot".to_string(), None),
            vid => ("custom".to_string(), Some(vid.to_string())),
        };

        let java_arguments = value
            .java_args
            .as_ref()
            .map(|args| args.split(' ').map(|s| s.to_string()).collect());

        profile_list.push(VanillaLauncherProfile {
            name,
            version_type,
            version,
            game_directory: value.game_dir.clone(),
            java_executable: value.java_dir.clone(),
            java_arguments,
            custom_resolution: value.resolution.clone(),
        });
    }

    Ok(profile_list)
}

/// Converts a VanillaLauncherProfile into MinecraftOptions.
pub fn vanilla_launcher_profile_to_minecraft_options(
    vanilla_profile: &VanillaLauncherProfile,
) -> Result<MinecraftOptions> {
    if !is_vanilla_launcher_profile_valid(vanilla_profile) {
        return Err(McError::InvalidVanillaLauncherProfile);
    }

    let mut options = MinecraftOptions::default();

    if let Some(gd) = &vanilla_profile.game_directory {
        options.game_directory = Some(gd.clone());
    }
    if let Some(je) = &vanilla_profile.java_executable {
        options.executable_path = Some(je.clone());
    }
    if let Some(ja) = &vanilla_profile.java_arguments {
        options.jvm_arguments = Some(ja.clone());
    }
    if let Some(res) = &vanilla_profile.custom_resolution {
        options.custom_resolution = Some(true);
        options.resolution_width = Some(res.width.to_string());
        options.resolution_height = Some(res.height.to_string());
    }

    Ok(options)
}

/// Returns the Minecraft version of the VanillaProfile.
pub async fn get_vanilla_launcher_profile_version(
    client: &reqwest::Client,
    vanilla_profile: &VanillaLauncherProfile,
) -> Result<String> {
    if !is_vanilla_launcher_profile_valid(vanilla_profile) {
        return Err(McError::InvalidVanillaLauncherProfile);
    }

    match vanilla_profile.version_type.as_str() {
        "latest-release" => {
            let latest = get_latest_version(client).await?;
            Ok(latest.release)
        }
        "latest-snapshot" => {
            let latest = get_latest_version(client).await?;
            Ok(latest.snapshot)
        }
        "custom" => {
            vanilla_profile
                .version
                .clone()
                .ok_or(McError::InvalidVanillaLauncherProfile)
        }
        _ => Err(McError::InvalidVanillaLauncherProfile),
    }
}

/// Adds a new Profile to the Vanilla Launcher.
pub fn add_vanilla_launcher_profile(
    minecraft_directory: &Path,
    vanilla_profile: &VanillaLauncherProfile,
) -> Result<()> {
    if !is_vanilla_launcher_profile_valid(vanilla_profile) {
        return Err(McError::InvalidVanillaLauncherProfile);
    }

    let profiles_path = minecraft_directory.join("launcher_profiles.json");
    
    // Read or create base data
    let mut data: VanillaLauncherProfilesJson = if profiles_path.is_file() {
        let file = std::fs::File::open(&profiles_path)?;
        serde_json::from_reader(file).unwrap_or_else(|_| VanillaLauncherProfilesJson {
            profiles: HashMap::new(),
            settings: HashMap::new(),
            version: 3,
        })
    } else {
        VanillaLauncherProfilesJson {
            profiles: HashMap::new(),
            settings: HashMap::new(),
            version: 3,
        }
    };

    let last_version_id = match vanilla_profile.version_type.as_str() {
        "latest-release" => "latest-release".to_string(),
        "latest-snapshot" => "latest-snapshot".to_string(),
        _ => vanilla_profile.version.clone().unwrap(),
    };

    let java_args = vanilla_profile
        .java_arguments
        .as_ref()
        .map(|args| args.join(" "));

    let now_iso = Utc::now().to_rfc3339();

    let new_profile = VanillaLauncherProfilesJsonProfile {
        name: vanilla_profile.name.clone(),
        profile_type: "custom".to_string(),
        last_version_id,
        game_dir: vanilla_profile.game_directory.clone(),
        java_dir: vanilla_profile.java_executable.clone(),
        java_args,
        resolution: vanilla_profile.custom_resolution.clone(),
        created: Some(now_iso.clone()),
        last_used: Some(now_iso),
    };

    // Find unique key
    let mut key = Uuid::new_v4().to_string();
    while data.profiles.contains_key(&key) {
        key = Uuid::new_v4().to_string();
    }

    data.profiles.insert(key, new_profile);

    let file = std::fs::File::create(&profiles_path)?;
    serde_json::to_writer_pretty(file, &data)?;

    Ok(())
}

/// Checks if profiles from the vanilla launcher can be found.
pub fn do_vanilla_launcher_profiles_exists(minecraft_directory: &Path) -> bool {
    minecraft_directory.join("launcher_profiles.json").is_file()
}

/// Creates a launcher_profiles.json file with the correct structure.
pub fn create_empty_vanilla_launcher_profiles_file(minecraft_directory: &Path) -> Result<()> {
    let profiles_path = minecraft_directory.join("launcher_profiles.json");
    let data = VanillaLauncherProfilesJson {
        profiles: HashMap::new(),
        settings: HashMap::new(),
        version: 3,
    };
    let file = std::fs::File::create(&profiles_path)?;
    serde_json::to_writer_pretty(file, &data)?;
    Ok(())
}

/// Creates empty profiles file if it doesn't exist.
pub fn ensure_vanilla_launcher_profiles_exists(minecraft_directory: &Path) -> Result<()> {
    if !do_vanilla_launcher_profiles_exists(minecraft_directory) {
        create_empty_vanilla_launcher_profiles_file(minecraft_directory)?;
    }
    Ok(())
}
