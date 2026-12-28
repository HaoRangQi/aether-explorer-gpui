//! Public, dependency-light SDK for Aether Explorer Wasm component plugins.
//!
//! The generated bindings are deliberately part of this crate's public surface. A plugin
//! only implements [`Guest`] and calls the typed host functions; it never links to the
//! application, Store, GPUI, or platform crates.

#[allow(clippy::all, dead_code, unused_imports, async_fn_in_trait)]
pub mod bindings {
    wit_bindgen::generate!({
        path: "wit",
        world: "plugin",
        runtime_path: "wit_bindgen_rt",
        pub_export_macro: true,
        export_macro_name: "export_plugin_component",
    });
}

pub use bindings::aether::plugin::{host, types};
pub use bindings::exports::aether::plugin::extension::Guest;

mod reader;
pub use reader::{SelectedFileReader, reader_error};

#[cfg(feature = "archive")]
pub mod v02;

#[cfg(feature = "surface")]
pub mod v03;

#[cfg(feature = "behavior")]
pub mod v04;

#[cfg(feature = "ai-codec")]
pub mod v05;

#[cfg(feature = "remote-visibility")]
pub mod v06;

#[cfg(feature = "rename")]
pub mod v07;

pub type SelectedFile = types::SelectedFile;
pub type CommandContext = types::CommandContext;
pub type Progress = types::Progress;
pub type TableColumn = types::TableColumn;
pub type TableRow = types::TableRow;
pub type TableUpdate = types::TableUpdate;
pub type PluginError = types::PluginError;
pub type ErrorCode = types::ErrorCode;

/// Build a typed plugin error without exposing host implementation details.
pub fn failed(message: impl Into<String>) -> PluginError {
    PluginError {
        code: ErrorCode::Failed,
        message: message.into(),
    }
}

/// Export a component implementation from a plugin crate.
#[macro_export]
macro_rules! export_plugin {
    ($implementation:ident) => {
        #[cfg(target_arch = "wasm32")]
        $crate::bindings::export_plugin_component!($implementation with_types_in $crate::bindings);
    };
}
