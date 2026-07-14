// mcl-rs — java_utils module
// Translated from minecraft_launcher_lib/java_utils.py

use crate::error::{McError, Result};
use crate::types::JavaInformation;

use std::path::{Path, PathBuf};
use std::process::Command;
use std::os::windows::process::CommandExt;

// Flag to prevent console window on Windows
const CREATE_NO_WINDOW: u32 = 0x08000000;

/// Returns some information about the given Java installation.
pub fn get_java_information(path: &Path) -> Result<JavaInformation> {
    let java_executable = if cfg!(target_os = "windows") {
        path.join("bin").join("java.exe")
    } else {
        path.join("bin").join("java")
    };

    if !java_executable.is_file() {
        return Err(McError::Other(format!(
            "{} was not found",
            java_executable.display()
        )));
    }

    let mut cmd = Command::new(&java_executable);
    cmd.arg("-showversion");

    #[cfg(target_os = "windows")]
    cmd.creation_flags(CREATE_NO_WINDOW);

    let output = cmd.output()?;
    let stderr = String::from_utf8_lossy(&output.stderr);
    let lines: Vec<&str> = stderr.lines().collect();

    if lines.is_empty() {
        return Err(McError::Other("No output from java -showversion".into()));
    }

    let first_line = lines[0];
    let version_regex = regex::Regex::new(r#"(?<=version ")[\d|\.|_]+"#)?;
    let version = version_regex
        .find(first_line)
        .map(|m| m.as_str().to_string())
        .unwrap_or_else(|| "Unknown".to_string());

    let is_64bit = lines.iter().any(|l| l.contains("64-Bit"));
    let openjdk = first_line.starts_with("openjdk");

    let java_path = java_executable.to_string_lossy().to_string();
    let javaw_path = if cfg!(target_os = "windows") {
        Some(path.join("bin").join("javaw.exe").to_string_lossy().to_string())
    } else {
        None
    };

    Ok(JavaInformation {
        path: path.to_string_lossy().to_string(),
        name: path.file_name().unwrap_or_default().to_string_lossy().to_string(),
        version,
        java_path,
        javaw_path,
        is_64bit,
        openjdk,
    })
}

fn search_java_directory(path: &Path) -> Vec<PathBuf> {
    if !path.is_dir() {
        return Vec::new();
    }

    let mut java_list = Vec::new();
    if let Ok(entries) = std::fs::read_dir(path) {
        for entry in entries.flatten() {
            let current_entry = entry.path();
            if current_entry.is_file() || current_entry.read_link().is_ok() {
                continue;
            }

            if current_entry.join("bin").join("java").is_file()
                || current_entry.join("bin").join("java.exe").is_file()
            {
                java_list.push(current_entry);
            }
        }
    }
    java_list
}

/// Try to find all Java versions installed on the system.
pub fn find_system_java_versions(additional_directories: Option<&[&Path]>) -> Vec<PathBuf> {
    let mut java_list = Vec::new();

    if cfg!(target_os = "windows") {
        java_list.extend(search_java_directory(Path::new(r"C:\Program Files (x86)\Java")));
        java_list.extend(search_java_directory(Path::new(r"C:\Program Files\Java")));
    } else if cfg!(target_os = "linux") {
        java_list.extend(search_java_directory(Path::new("/usr/lib/jvm")));
        java_list.extend(search_java_directory(Path::new("/usr/lib/sdk")));
    }

    if let Some(dirs) = additional_directories {
        for d in dirs {
            java_list.extend(search_java_directory(d));
        }
    }

    java_list
}

/// Same as find_system_java_versions, but uses get_java_information to get some Information.
pub fn find_system_java_versions_information(
    additional_directories: Option<&[&Path]>,
) -> Vec<JavaInformation> {
    find_system_java_versions(additional_directories)
        .into_iter()
        .filter_map(|p| get_java_information(&p).ok())
        .collect()
}
