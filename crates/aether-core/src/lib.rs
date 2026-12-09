#![recursion_limit = "256"]
pub mod ai;
pub mod archive;
pub mod domain;
pub mod file_trays;
pub mod finder_plugins;
pub mod fs;
pub mod history;
pub mod icon_plugins;
pub mod import;
pub mod language_plugins;
pub mod material_plugins;
pub mod menu_plugins;
pub mod operations;
mod os;
pub mod platform;
pub mod plugins;
pub mod remote;
pub mod secrets;
pub mod settings;
pub mod storage;
pub mod theme_plugins;
pub mod transfer;
pub mod workbench;

pub use domain::*;
pub use settings::Settings;
pub use storage::Store;
