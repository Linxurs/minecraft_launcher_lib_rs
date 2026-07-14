// mcl-rs — mod_loader/mod.rs module
// Translated from minecraft_launcher_lib/mod_loader/__init__.py

pub mod base;
// pub mod fabric;
// pub mod quilt;
// pub mod forge;
// pub mod neoforge;

use crate::error::{McError, Result};
use crate::install::install_minecraft_version;
use crate::utils::is_version_valid;
use base::ModLoaderBase;
use std::path::Path;
use std::sync::Arc;

pub struct ModLoader {
    base: Arc<dyn ModLoaderBase>,
}

impl ModLoader {
    pub fn new(base: Arc<dyn ModLoaderBase>) -> Self {
        Self { base }
    }

    pub fn get_id(&self) -> &str {
        self.base.get_id()
    }

    pub fn get_name(&self) -> &str {
        self.base.get_name()
    }

    pub async fn get_minecraft_versions(
        &self,
        client: &reqwest::Client,
        stable_only: bool,
    ) -> Result<Vec<String>> {
        self.base.get_minecraft_versions(client, stable_only).await
    }

    pub async fn is_minecraft_version_supported(
        &self,
        client: &reqwest::Client,
        minecraft_version: &str,
    ) -> Result<bool> {
        let versions = self.get_minecraft_versions(client, false).await?;
        Ok(versions.iter().any(|v| v == minecraft_version))
    }

    pub async fn get_loader_versions(
        &self,
        client: &reqwest::Client,
        minecraft_version: &str,
        stable_only: bool,
    ) -> Result<Vec<String>> {
        self.base
            .get_loader_versions(client, minecraft_version, stable_only)
            .await
    }

    pub async fn get_latest_loader_version(
        &self,
        client: &reqwest::Client,
        minecraft_version: &str,
    ) -> Result<String> {
        let stable_versions = self.get_loader_versions(client, minecraft_version, true).await?;
        if let Some(v) = stable_versions.first() {
            return Ok(v.clone());
        }

        let unstable_versions = self.get_loader_versions(client, minecraft_version, false).await?;
        if let Some(v) = unstable_versions.first() {
            return Ok(v.clone());
        }

        Err(McError::Other(format!("Unsupported version: {}", minecraft_version)))
    }

    pub fn get_installed_version(&self, minecraft_version: &str, loader_version: &str) -> String {
        self.base.get_installed_version(minecraft_version, loader_version)
    }

    pub async fn install(
        &self,
        client: &reqwest::Client,
        minecraft_version: &str,
        minecraft_directory: &Path,
        loader_version: Option<&str>,
        java: Option<&str>,
        callback: &dyn crate::types::ProgressCallback,
    ) -> Result<String> {
        if !is_version_valid(client, minecraft_version, minecraft_directory).await? {
            return Err(McError::Other(format!("Version not found: {}", minecraft_version)));
        }

        if !self.is_minecraft_version_supported(client, minecraft_version).await? {
            return Err(McError::Other(format!("Unsupported version: {}", minecraft_version)));
        }

        let actual_java = java.unwrap_or("java");

        let actual_loader_version = match loader_version {
            Some(v) => v.to_string(),
            None => self.get_latest_loader_version(client, minecraft_version).await?,
        };

        // Ensure vanilla version is installed
        let _ = Box::pin(install_minecraft_version(
            minecraft_version,
            minecraft_directory,
            callback,
        ))
        .await;

        self.base
            .install(
                client,
                minecraft_version,
                minecraft_directory,
                actual_java,
                &actual_loader_version,
            )
            .await?;

        let installed_version =
            self.get_installed_version(minecraft_version, &actual_loader_version);

        let _ = Box::pin(install_minecraft_version(
            &installed_version,
            minecraft_directory,
            callback,
        ))
        .await;

        Ok(installed_version)
    }
}

pub fn get_mod_loader(_id: &str) -> Result<ModLoader> {
    // TODO: match id and return Arc<Fabric>, Arc<Forge>, etc.
    Err(McError::Other(format!("Mod loader {} not implemented yet", _id)))
}

pub fn list_mod_loader() -> Vec<String> {
    vec![
        // "forge".to_string(),
        // "neoforge".to_string(),
        // "fabric".to_string(),
        // "quilt".to_string(),
    ]
}
