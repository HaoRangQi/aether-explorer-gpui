//! 可组合行为。进入时传给下一层或直接返回，退出时可读取本层原始输入。
#[allow(clippy::all, dead_code, unused_imports, async_fn_in_trait)]
pub mod bindings {
    wit_bindgen::generate!({
        path: "wit-v04",
        world: "behavior-plugin",
        runtime_path: "wit_bindgen_rt",
        pub_export_macro: true,
        export_macro_name: "export_behavior_component",
    });
}

pub use bindings::{Decision, Guest, SurfaceStyle, Value, WindowStyle};

#[macro_export]
macro_rules! export_behavior_plugin {
    ($implementation:ident) => {
        #[cfg(target_arch = "wasm32")]
        $crate::v04::bindings::export_behavior_component!($implementation with_types_in $crate::v04::bindings);
    };
}
