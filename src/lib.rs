// mcl-rs — Rust translation of minecraft-launcher-lib
// SPDX-License-Identifier: BSD-2-Clause
// Original: https://github.com/JakobDev/minecraft-launcher-lib

//! # mcl-rs
//!
//! A Rust translation of the Python `minecraft-launcher-lib` library.
//! Provides utilities for installing, launching, and managing Minecraft.

pub mod command;
pub mod error;
pub mod helper;
pub mod install;
pub mod java_utils;
pub mod microsoft_account;
pub mod microsoft_types;
pub mod mod_loader;
pub mod mrpack;
pub mod natives;
pub mod news;
pub mod runtime;
pub mod types;
pub mod utils;
pub mod vanilla_launcher;

// Re-export main types for convenience
pub use error::{McError, Result};
pub use types::{CallbackDict, MinecraftOptions};
