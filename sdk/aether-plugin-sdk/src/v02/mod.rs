//! API 0.2 archive streams. The API 0.1 exports remain at the crate root.
use std::io;

#[allow(clippy::all, dead_code, unused_imports, async_fn_in_trait)]
pub mod bindings {
    wit_bindgen::generate!({
        path: "wit-v02",
        world: "archive-plugin",
        runtime_path: "wit_bindgen_rt",
        pub_export_macro: true,
        export_macro_name: "export_archive_component",
    });
}

pub use bindings::aether::plugin::{host, types};
pub use bindings::exports::aether::plugin::extension::Guest;
pub use types::{
    ArchiveContext, ArchiveEntry, ArchiveEntryKind, CommandContext, ErrorCode, PluginError,
};

mod streams;
pub use streams::{ArchiveWriter, EntryReader};

pub fn failed(message: impl Into<String>) -> PluginError {
    PluginError {
        code: ErrorCode::Failed,
        message: message.into(),
    }
}

/// Preserve a typed broker error through a third-party codec's I/O wrapper.
pub fn io_error(error: io::Error) -> PluginError {
    let message = error.to_string();
    match error.into_inner() {
        Some(cause) => match cause.downcast::<PluginError>() {
            Ok(error) => *error,
            Err(error) => failed(error.to_string()),
        },
        None => failed(message),
    }
}

#[macro_export]
macro_rules! export_archive_plugin {
    ($implementation:ident) => {
        #[cfg(target_arch = "wasm32")]
        $crate::v02::bindings::export_archive_component!($implementation with_types_in $crate::v02::bindings);
    };
}

#[cfg(test)]
mod tests;
