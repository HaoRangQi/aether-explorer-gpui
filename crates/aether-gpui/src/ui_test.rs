//! Layout probes are inert in production. The feature-gated runner sends real
//! pointer/key events through the same GPUI dispatch path as native input.
use gpui_kit::*;

pub fn is_running_smoke() -> bool {
    cfg!(feature = "visual-test")
        && std::env::args_os().any(|argument| argument == "--ui-smoke")
        && std::env::var("AETHER_UI_SCENARIO").as_deref() != Ok("duplicate-tab")
        && !matches!(std::env::var("AETHER_UI_SCENARIO").as_deref(), Ok("ai-settings" | "ai-settings-reload"))
        && !matches!(std::env::var("AETHER_UI_SCENARIO").as_deref(), Ok("liquid-glass" | "liquid-glass-product" | "liquid-glass-native"))
        // This scenario exercises the production AppKit tracking and hit-test path.
        && !matches!(std::env::var("AETHER_UI_SCENARIO").as_deref(), Ok("single-tab-native" | "native-menus" | "native-experience" | "dialog-history" | "permanent-delete" | "home" | "grid-media" | "preview" | "list-columns" | "list-columns-reload" | "settings-density" | "global-types" | "directory-responsiveness" | "closed-tabs" | "native-share" | "md3-settings" | "settings-controls" | "settings-customization" | "settings-customization-reload" | "terminal-scripts" | "terminal-scripts-reload"))
}

pub fn probe(id: impl Into<ElementId>, element: impl IntoElement) -> AnyElement {
    #[cfg(feature = "visual-test")]
    {
        Probe {
            id: id.into(),
            element: element.into_any_element(),
        }
        .into_any_element()
    }
    #[cfg(not(feature = "visual-test"))]
    {
        let _ = id;
        element.into_any_element()
    }
}

#[cfg(feature = "visual-test")]
thread_local! {
    static BOUNDS: std::cell::RefCell<std::collections::HashMap<(WindowId, ElementId), Bounds<Pixels>>> = Default::default();
    pub(crate) static SIDEBAR_MOTION: std::cell::RefCell<Vec<(f32, f32)>> = const { std::cell::RefCell::new(Vec::new()) };
    pub(crate) static FAIL_NEXT_TAB_WINDOW: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    pub(crate) static SETTINGS_SCROLLS: std::cell::RefCell<std::collections::HashMap<(WindowId, usize), ScrollHandle>> = Default::default();
    pub(crate) static FONT_SCROLLS: std::cell::RefCell<std::collections::HashMap<WindowId, ScrollHandle>> = Default::default();
    pub(crate) static SETTINGS_MOTION: std::cell::RefCell<std::collections::HashMap<WindowId, (usize, f32, f32, bool)>> = Default::default();
}

#[cfg(feature = "visual-test")]
struct Probe {
    id: ElementId,
    element: AnyElement,
}

#[cfg(feature = "visual-test")]
impl Element for Probe {
    type RequestLayoutState = ();
    type PrepaintState = ();
    fn id(&self) -> Option<ElementId> {
        None
    }
    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }
    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        (self.element.request_layout(window, cx), ())
    }
    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        BOUNDS.with(|all| {
            all.borrow_mut().insert(
                (window.window_handle().window_id(), self.id.clone()),
                bounds,
            );
        });
        self.element.prepaint(window, cx);
    }
    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.element.paint(window, cx);
    }
}

#[cfg(feature = "visual-test")]
pub mod runner;

#[cfg(feature = "visual-test")]
pub(crate) mod responsiveness;

#[cfg(feature = "ui-profiler")]
pub(crate) mod phase_timing;
