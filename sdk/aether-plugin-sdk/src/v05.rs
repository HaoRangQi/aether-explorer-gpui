//! AI 格式适配，不公开网络、凭据或文件导入。
#[allow(clippy::all, dead_code, unused_imports, async_fn_in_trait)]
pub mod bindings {
    wit_bindgen::generate!({
        path: "wit-v05", world: "ai-codec", runtime_path: "wit_bindgen_rt",
        pub_export_macro: true, export_macro_name: "export_ai_codec_component",
    });
}

pub use bindings::{Guest, Operation, Provider};

#[macro_export]
macro_rules! export_ai_codec {
    ($implementation:ident) => {
        #[cfg(target_arch = "wasm32")]
        $crate::v05::bindings::export_ai_codec_component!($implementation with_types_in $crate::v05::bindings);
    };
}
