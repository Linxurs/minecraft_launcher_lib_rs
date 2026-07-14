// mcl-rs — news module
// Translated from minecraft_launcher_lib/news.py

use crate::error::Result;
use crate::helper::get_user_agent;
use crate::types::{JavaPatchNotes, MinecraftNews};

/// Returns general news about Minecraft.
pub async fn get_minecraft_news(client: &reqwest::Client) -> Result<MinecraftNews> {
    let res = client
        .get("https://launchercontent.mojang.com/news.json")
        .header("user-agent", get_user_agent())
        .send()
        .await?;
    let news: MinecraftNews = res.json().await?;
    Ok(news)
}

/// Returns the patch notes for Minecraft Java Edition.
pub async fn get_java_patch_notes(client: &reqwest::Client) -> Result<JavaPatchNotes> {
    let res = client
        .get("https://launchercontent.mojang.com/javaPatchNotes.json")
        .header("user-agent", get_user_agent())
        .send()
        .await?;
    let notes: JavaPatchNotes = res.json().await?;
    Ok(notes)
}
