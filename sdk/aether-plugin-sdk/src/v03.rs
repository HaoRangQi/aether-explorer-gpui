//! Geometry-only component. No Aether imports or file capabilities.
#[allow(clippy::all, dead_code, unused_imports, async_fn_in_trait)]
pub mod bindings {
    wit_bindgen::generate!({
        path: "wit-v03",
        world: "surface-plugin",
        runtime_path: "wit_bindgen_rt",
        pub_export_macro: true,
        export_macro_name: "export_surface_component",
    });
}

pub use bindings::Guest;

#[macro_export]
macro_rules! export_surface_plugin {
    ($implementation:ident) => {
        #[cfg(target_arch = "wasm32")]
        $crate::v03::bindings::export_surface_component!($implementation with_types_in $crate::v03::bindings);
    };
}
