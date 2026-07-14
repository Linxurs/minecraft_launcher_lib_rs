// mcl-rs — command module
// Translated from minecraft_launcher_lib/command.py

use crate::error::{McError, Result};
use crate::helper;
use crate::natives::get_natives;
use crate::runtime::get_executable_path;
use crate::types::*;
use crate::utils::get_library_version;

use std::path::Path;

/// Returns the argument with all libs that come after -cp.
fn get_libraries_classpath(data: &ClientJson, path: &Path) -> String {
    let sep = helper::get_classpath_separator();
    let default_options = MinecraftOptions::default();
    let mut libstr = String::new();

    for lib in &data.libraries {
        if let Some(rules) = &lib.rules {
            if !helper::parse_rule_list(rules, &default_options) {
                continue;
            }
        }

        let lib_path = helper::get_library_path(&lib.name, path);
        libstr.push_str(&lib_path.to_string_lossy());
        libstr.push_str(sep);

        let native = get_natives(lib);
        if !native.is_empty() {
            if let Some(downloads) = &lib.downloads {
                if let Some(classifiers) = &downloads.classifiers {
                    if let Some(native_info) = classifiers.get(&native) {
                        if let Some(native_path) = &native_info.path {
                            libstr.push_str(
                                &path
                                    .join("libraries")
                                    .join(native_path)
                                    .to_string_lossy(),
                            );
                            libstr.push_str(sep);
                        }
                    }
                }
            } else {
                let native_name = format!("{}-{}", lib.name, native);
                let native_path = helper::get_library_path(&native_name, path);
                libstr.push_str(&native_path.to_string_lossy());
                libstr.push_str(sep);
            }
        }
    }

    // Add the main JAR
    let jar_name = data.jar.as_deref().unwrap_or(&data.id);
    let jar_path = path
        .join("versions")
        .join(jar_name)
        .join(format!("{}.jar", jar_name));
    libstr.push_str(&jar_path.to_string_lossy());

    libstr
}

/// Replace all ${placeholder} values in an argument string.
fn replace_arguments(
    argstr: &str,
    version_data: &ClientJson,
    path: &Path,
    options: &MinecraftOptions,
    classpath: &str,
) -> String {
    let natives_dir = options
        .natives_directory
        .as_deref()
        .unwrap_or("natives");

    let path_str = path.to_string_lossy().to_string();
    let game_dir = options
        .game_directory
        .as_deref()
        .unwrap_or(&path_str);

    let assets_name = version_data
        .assets
        .as_deref()
        .unwrap_or(&version_data.id);

    let version_type = version_data
        .version_type
        .as_deref()
        .unwrap_or("release");

    argstr
        .replace("${natives_directory}", natives_dir)
        .replace(
            "${launcher_name}",
            options
                .launcher_name
                .as_deref()
                .unwrap_or("minecraft-launcher-lib"),
        )
        .replace(
            "${launcher_version}",
            options
                .launcher_version
                .as_deref()
                .unwrap_or(get_library_version()),
        )
        .replace("${classpath}", classpath)
        .replace(
            "${auth_player_name}",
            options.username.as_deref().unwrap_or("{username}"),
        )
        .replace("${version_name}", &version_data.id)
        .replace("${game_directory}", game_dir)
        .replace(
            "${assets_root}",
            &path.join("assets").to_string_lossy(),
        )
        .replace("${assets_index_name}", assets_name)
        .replace(
            "${auth_uuid}",
            options.uuid.as_deref().unwrap_or("{uuid}"),
        )
        .replace(
            "${auth_access_token}",
            options.token.as_deref().unwrap_or("{token}"),
        )
        .replace("${user_type}", "msa")
        .replace("${version_type}", version_type)
        .replace("${user_properties}", "{}")
        .replace(
            "${resolution_width}",
            options.resolution_width.as_deref().unwrap_or("854"),
        )
        .replace(
            "${resolution_height}",
            options.resolution_height.as_deref().unwrap_or("480"),
        )
        .replace(
            "${game_assets}",
            &path
                .join("assets")
                .join("virtual")
                .join("legacy")
                .to_string_lossy(),
        )
        .replace(
            "${auth_session}",
            options.token.as_deref().unwrap_or("{token}"),
        )
        .replace(
            "${library_directory}",
            &path.join("libraries").to_string_lossy(),
        )
        .replace("${classpath_separator}", helper::get_classpath_separator())
        .replace(
            "${quickPlayPath}",
            options
                .quick_play_path
                .as_deref()
                .unwrap_or("{quickPlayPath}"),
        )
        .replace(
            "${quickPlaySingleplayer}",
            options
                .quick_play_singleplayer
                .as_deref()
                .unwrap_or("{quickPlaySingleplayer}"),
        )
        .replace(
            "${quickPlayMultiplayer}",
            options
                .quick_play_multiplayer
                .as_deref()
                .unwrap_or("{quickPlayMultiplayer}"),
        )
        .replace(
            "${quickPlayRealms}",
            options
                .quick_play_realms
                .as_deref()
                .unwrap_or("{quickPlayRealms}"),
        )
}

/// Parse the old-style minecraftArguments string into a list.
fn get_arguments_string(
    version_data: &ClientJson,
    path: &Path,
    options: &MinecraftOptions,
    classpath: &str,
) -> Vec<String> {
    let mc_args = version_data
        .minecraft_arguments
        .as_deref()
        .unwrap_or("");

    let mut arglist: Vec<String> = mc_args
        .split_whitespace()
        .map(|v| replace_arguments(v, version_data, path, options, classpath))
        .collect();

    if options.custom_resolution.unwrap_or(false) {
        arglist.push("--width".to_string());
        arglist.push(
            options
                .resolution_width
                .as_deref()
                .unwrap_or("854")
                .to_string(),
        );
        arglist.push("--height".to_string());
        arglist.push(
            options
                .resolution_height
                .as_deref()
                .unwrap_or("480")
                .to_string(),
        );
    }

    if options.demo.unwrap_or(false) {
        arglist.push("--demo".to_string());
    }

    arglist
}

/// Parse the new-style arguments array from client.json.
fn get_arguments(
    data: &[ArgumentEntry],
    version_data: &ClientJson,
    path: &Path,
    options: &MinecraftOptions,
    classpath: &str,
) -> Vec<String> {
    let mut arglist = Vec::new();

    for entry in data {
        match entry {
            ArgumentEntry::Simple(s) => {
                arglist.push(replace_arguments(s, version_data, path, options, classpath));
            }
            ArgumentEntry::Complex(rule) => {
                // Check compatibility rules
                if let Some(compat_rules) = &rule.compatibility_rules {
                    if !helper::parse_rule_list(compat_rules, options) {
                        continue;
                    }
                }
                if let Some(rules) = &rule.rules {
                    if !helper::parse_rule_list(rules, options) {
                        continue;
                    }
                }

                // Process the value
                if let Some(value) = &rule.value {
                    match value {
                        ArgumentValue::Single(s) => {
                            arglist.push(replace_arguments(
                                s,
                                version_data,
                                path,
                                options,
                                classpath,
                            ));
                        }
                        ArgumentValue::Multiple(list) => {
                            for v in list {
                                arglist.push(replace_arguments(
                                    v,
                                    version_data,
                                    path,
                                    options,
                                    classpath,
                                ));
                            }
                        }
                    }
                }
            }
        }
    }

    arglist
}

/// Returns the command to run Minecraft as a list of strings.
///
/// The returned command can be executed using `std::process::Command`.
pub fn get_minecraft_command(
    version: &str,
    minecraft_directory: &Path,
    options: &MinecraftOptions,
) -> Result<Vec<String>> {
    let path = minecraft_directory;

    if !path.join("versions").join(version).is_dir() {
        return Err(McError::VersionNotFound {
            version: version.to_string(),
        });
    }

    // Deep clone options so we can modify them
    let mut options = options.clone();

    // Read version JSON
    let json_path = path
        .join("versions")
        .join(version)
        .join(format!("{}.json", version));
    let file = std::fs::File::open(&json_path)?;
    let mut data: ClientJson = serde_json::from_reader(file)?;

    if data.inherits_from.is_some() {
        data = helper::inherit_json(&data, path)?;
    }

    // Set default natives directory
    if options.natives_directory.is_none() {
        options.natives_directory = Some(
            path.join("versions")
                .join(&data.id)
                .join("natives")
                .to_string_lossy()
                .to_string(),
        );
    }

    let classpath = get_libraries_classpath(&data, path);
    let mut command: Vec<String> = Vec::new();

    // Add Java executable
    if let Some(exec_path) = &options.executable_path {
        command.push(exec_path.clone());
    } else if let Some(java_ver) = &data.java_version {
        if let Some(java_path) = get_executable_path(&java_ver.component, path) {
            command.push(java_path.to_string_lossy().to_string());
        } else {
            command.push("java".to_string());
        }
    } else {
        command.push(
            options
                .default_executable_path
                .as_deref()
                .unwrap_or("java")
                .to_string(),
        );
    }

    // Add custom JVM arguments
    if let Some(jvm_args) = &options.jvm_arguments {
        command.extend(jvm_args.iter().cloned());
    }

    // Add JVM arguments from client.json (newer versions)
    if let Some(arguments) = &data.arguments {
        if let Some(jvm_args) = &arguments.jvm {
            command.extend(get_arguments(jvm_args, &data, path, &options, &classpath));
        } else {
            command.push(format!(
                "-Djava.library.path={}",
                options.natives_directory.as_deref().unwrap_or("natives")
            ));
            command.push("-cp".to_string());
            command.push(classpath.clone());
        }
    } else {
        command.push(format!(
            "-Djava.library.path={}",
            options.natives_directory.as_deref().unwrap_or("natives")
        ));
        command.push("-cp".to_string());
        command.push(classpath.clone());
    }

    // Logging config
    if options.enable_logging_config.unwrap_or(false) {
        if let Some(logging) = &data.logging {
            if let Some(client_logging) = logging.get("client") {
                let logger_file = path
                    .join("assets")
                    .join("log_configs")
                    .join(&client_logging.file.id);
                let arg = client_logging
                    .argument
                    .replace("${path}", &logger_file.to_string_lossy());
                command.push(arg);
            }
        }
    }

    // Main class
    if let Some(main_class) = &data.main_class {
        command.push(main_class.clone());
    }

    // Game arguments
    if data.minecraft_arguments.is_some() {
        command.extend(get_arguments_string(&data, path, &options, &classpath));
    } else if let Some(arguments) = &data.arguments {
        if let Some(game_args) = &arguments.game {
            command.extend(get_arguments(game_args, &data, path, &options, &classpath));
        }
    }

    // Server connection
    if let Some(server) = &options.server {
        command.push("--server".to_string());
        command.push(server.clone());
        if let Some(port) = &options.port {
            command.push("--port".to_string());
            command.push(port.clone());
        }
    }

    // Disable multiplayer/chat
    if options.disable_multiplayer.unwrap_or(false) {
        command.push("--disableMultiplayer".to_string());
    }
    if options.disable_chat.unwrap_or(false) {
        command.push("--disableChat".to_string());
    }

    Ok(command)
}
