//! 在元素自己的层级合成材质。只委托一次布局和事件，不插入占位子项。
use super::*;
use std::cell::Cell;

// 同一个声明可能有多个 use。只在工作室收集可见实例，优先显示需要处理的原因。
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Ord, PartialOrd)]
pub(crate) enum PaintOutcome {
    #[default]
    Hidden,
    Painted,
    Pending,
    Unavailable,
    Budget,
    Failed,
}

#[derive(Default)]
pub(in crate::views) struct MaterialFeedback {
    current: Cell<PaintOutcome>,
    shown: Cell<PaintOutcome>,
}

impl MaterialFeedback {
    pub fn begin_frame(&self) -> PaintOutcome {
        let last = self.current.replace(PaintOutcome::Hidden);
        self.shown.set(last);
        last
    }

    fn record(self: &Rc<Self>, outcome: PaintOutcome, window: &mut Window) {
        let combined = self.current.get().max(outcome);
        self.current.set(combined);
        if combined != self.shown.get() {
            let sample = self.clone();
            window.on_next_frame(move |w, _| {
                if sample.current.get() != sample.shown.get() {
                    w.refresh();
                }
            });
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct ComponentLens {
    pub path: u128,
    pub bounds: Bounds<Pixels>,
    pub mask: Bounds<Pixels>,
    pub radius: u8,
    pub base: Rgba,
    pub foreground: Option<[Rgba; 2]>,
}

impl Layout {
    pub(super) fn register(&mut self, lens: ComponentLens) -> Option<usize> {
        let size = lens.bounds.size;
        let visible = lens.mask.size;
        if size.width < px(2.)
            || size.height < px(2.)
            || visible.width <= px(0.)
            || visible.height <= px(0.)
            || f32::from(size.width) * f32::from(size.height)
                > 4. * super::super::optics::MAX_SLOT_SAMPLES as f32
        {
            return None;
        }
        let index = self
            .components
            .iter()
            .position(|c| c.path == lens.path)
            .unwrap_or(self.components.len());
        if index >= super::super::MAX_COMPONENTS {
            return None;
        }
        if index == self.components.len() {
            self.components.push(lens);
        } else {
            self.components[index] = lens;
        }
        Some(super::super::HOST_SLOTS + index)
    }
}

pub(in crate::views) struct ComponentPaint {
    pub feedback: Option<Rc<MaterialFeedback>>,
    pub path: u128,
    pub radius: u8,
    pub base: Rgba,
    pub foreground: Option<[Rgba; 2]>,
    pub control: bool,
}

struct Component {
    style: ComponentPaint,
    frame: Rc<RefCell<Layout>>,
    paint: SharedPaint,
    #[cfg(all(feature = "toolbar-glass", target_os = "macos"))]
    control: Option<crate::glass_pilot::Control>,
    child: AnyElement,
}

impl GlassUi {
    pub(in crate::views) fn component(
        &self,
        style: ComponentPaint,
        child: AnyElement,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        #[cfg(not(all(feature = "toolbar-glass", target_os = "macos")))]
        let _ = (window, cx);
        Component {
            #[cfg(all(feature = "toolbar-glass", target_os = "macos"))]
            control: style
                .control
                .then(|| self.controls.control(style.path, window, cx)),
            style,
            child,
            frame: self.frame.clone(),
            paint: self.paint.clone(),
        }
        .into_any_element()
    }
}

impl Element for Component {
    type RequestLayoutState = ();
    type PrepaintState = Option<usize>;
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
        (self.child.request_layout(window, cx), ())
    }
    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) -> Option<usize> {
        let mask = window
            .content_mask()
            .bounds
            .intersect(&bounds)
            .intersect(&Bounds::new(point(px(0.), px(0.)), window.viewport_size()));
        let index = if self.style.control {
            None
        } else {
            self.frame.borrow_mut().register(ComponentLens {
                path: self.style.path,
                bounds,
                mask,
                radius: self.style.radius,
                base: self.style.base,
                foreground: self.style.foreground,
            })
        };
        self.child.prepaint(window, cx);
        index
    }
    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        index: &mut Option<usize>,
        window: &mut Window,
        cx: &mut App,
    ) {
        let radius =
            px(f32::from(self.style.radius)).min(bounds.size.width.min(bounds.size.height) / 2.);
        let mut outcome = if index.is_some() {
            PaintOutcome::Pending
        } else if window.content_mask().bounds.intersect(&bounds).size.width <= px(0.)
            || window.content_mask().bounds.intersect(&bounds).size.height <= px(0.)
        {
            PaintOutcome::Hidden
        } else {
            PaintOutcome::Budget
        };
        if let Some(i) = *index
            && let Some(frame) = self.paint.borrow().as_ref()
        {
            if frame.status() == PaintStatus::Failed {
                outcome = PaintOutcome::Failed;
            } else if let Some(texture) = frame.slot_texture(i) {
                let painted = window.paint_dynamic_texture(bounds, texture).is_ok();
                outcome = if painted {
                    PaintOutcome::Painted
                } else {
                    PaintOutcome::Failed
                };
                frame.record(painted);
            } else {
                // 已有对应的整帧，但当前组件未通过采样预算或前景对比度检查。
                outcome = PaintOutcome::Unavailable;
            }
        }
        #[cfg(all(feature = "toolbar-glass", target_os = "macos"))]
        if let Some(control) = &self.control {
            outcome = control.paint(bounds, radius, self.style.base, window, cx);
        }
        if let Some(feedback) = &self.style.feedback {
            feedback.record(outcome, window);
        }
        if outcome != PaintOutcome::Painted {
            window.paint_quad(fill(bounds, self.style.base.alpha(1.)).corner_radii(radius));
        }
        self.child.paint(window, cx);
    }
}
