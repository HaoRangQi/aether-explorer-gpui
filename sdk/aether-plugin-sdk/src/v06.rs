//! 远程目录筛选：每个叶名对应一个可见位，不能增加、改名或重排目录项。
#[allow(clippy::all, dead_code, unused_imports, async_fn_in_trait)]
pub mod bindings {
    wit_bindgen::generate!({
        path: "wit-v06",
        world: "remote-visibility-plugin",
        runtime_path: "wit_bindgen_rt",
        pub_export_macro: true,
        export_macro_name: "export_remote_visibility_component",
    });
}

pub use bindings::{Decision, Guest};

#[macro_export]
macro_rules! export_remote_visibility_plugin {
    ($implementation:ident) => {
        #[cfg(target_arch = "wasm32")]
        $crate::v06::bindings::export_remote_visibility_component!($implementation with_types_in $crate::v06::bindings);
    };
}
