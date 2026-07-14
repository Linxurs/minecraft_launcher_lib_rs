// mcl-rs — mod_loader/base module
// Translated from minecraft_launcher_lib/mod_loader/_base.py

use crate::error::Result;
use std::path::Path;
use async_trait::async_trait;

#[async_trait]
pub trait ModLoaderBase: Send + Sync {
    /// Returns the ID of the mod loader
    fn get_id(&self) -> &str;

    /// Returns the name of the mod loader
    fn get_name(&self) -> &str;

    /// Returns a list of all Minecraft versions the loader supports
    async fn get_minecraft_versions(
        &self,
        client: &reqwest::Client,
        stable_only: bool,
    ) -> Result<Vec<String>>;

    /// Returns all versions of the mod loader
    async fn get_loader_versions(
        &self,
        client: &reqwest::Client,
        minecraft_version: &str,
        stable_only: bool,
    ) -> Result<Vec<String>>;

    /// Returns the URL to the installer
    fn get_installer_url(&self, minecraft_version: &str, loader_version: &str) -> String;

    /// Get the version under which the mod loader is installed
    fn get_installed_version(&self, minecraft_version: &str, loader_version: &str) -> String;

    /// Installs the mod loader
    async fn install(
        &self,
        client: &reqwest::Client,
        minecraft_version: &str,
        minecraft_directory: &Path,
        java: &str,
        loader_version: &str,
    ) -> Result<()>;
}
