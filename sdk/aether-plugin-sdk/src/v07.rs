//! 仅建议本次选区的新叶名，宿主负责原生审阅和文件操作。
#[allow(clippy::all, dead_code, unused_imports, async_fn_in_trait)]
pub mod bindings {
    wit_bindgen::generate!({
        path: "wit-v07",
        world: "rename-plugin",
        runtime_path: "wit_bindgen_rt",
        pub_export_macro: true,
        export_macro_name: "export_rename_component",
    });
}
pub use bindings::{Candidate, Guest, SelectedName};

#[macro_export]
macro_rules! export_rename_plugin {
    ($implementation:ident) => {
        #[cfg(target_arch = "wasm32")]
        $crate::v07::bindings::export_rename_component!($implementation with_types_in $crate::v07::bindings);
    };
}
