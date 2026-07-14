// mcl-rs — error types
// Translated from minecraft_launcher_lib/exceptions.py

use std::path::PathBuf;
use thiserror::Error;

/// Unified error type for mcl-rs, translated from Python exceptions.
#[derive(Debug, Error)]
pub enum McError {
    /// The given version does not exist.
    #[error("Version {version} was not found")]
    VersionNotFound { version: String },

    /// The given version is not supported by a mod loader.
    #[error("Version {version} is not supported")]
    UnsupportedVersion { version: String },

    /// A file should be placed outside the given Minecraft directory.
    #[error("Tried to place {path} outside {minecraft_directory}")]
    FileOutsideMinecraftDirectory {
        path: PathBuf,
        minecraft_directory: PathBuf,
    },

    /// A file did not match its expected checksum.
    #[error("{path} has the wrong checksum (expected {expected} got {actual})")]
    InvalidChecksum {
        url: String,
        path: PathBuf,
        expected: String,
        actual: String,
    },

    /// An external program failed to execute.
    #[error("External program failed: {message}")]
    ExternalProgramError {
        command: Vec<String>,
        stdout: Vec<u8>,
        stderr: Vec<u8>,
        message: String,
    },

    /// The refresh token is invalid.
    #[error("Invalid refresh token")]
    InvalidRefreshToken,

    /// The Azure App does not have permission to use the Minecraft API.
    #[error("Your Azure App does not have permission to use the Minecraft API")]
    AzureAppNotPermitted,

    /// The current platform is not supported.
    #[error("Your platform is not supported")]
    PlatformNotSupported,

    /// The account does not own Minecraft.
    #[error("This account does not own Minecraft")]
    AccountNotOwnMinecraft,

    /// An invalid vanilla launcher profile was provided.
    #[error("Invalid VanillaLauncherProfile")]
    InvalidVanillaLauncherProfile,

    /// An HTTP request failed.
    #[error("HTTP error: {0}")]
    Http(#[from] reqwest::Error),

    /// An I/O error occurred.
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    /// A JSON parsing error occurred.
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),

    /// A ZIP file error occurred.
    #[error("ZIP error: {0}")]
    Zip(#[from] zip::result::ZipError),

    /// A regex error occurred.
    #[error("Regex error: {0}")]
    Regex(#[from] regex::Error),

    /// An assertion failed.
    #[error("Assertion failed")]
    AssertionError,

    /// A generic error with a message.
    #[error("{0}")]
    Other(String),
}

/// Result type alias for mcl-rs.
pub type Result<T> = std::result::Result<T, McError>;
