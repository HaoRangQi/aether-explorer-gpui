//! 透明委托现有 Tab 子元素，只把真实前景布局记录到同一个帧寄存器。
use super::*;

pub(super) fn probe(
    frame: Rc<RefCell<Layout>>,
    id: u64,
    kind: TabForeground,
    element: AnyElement,
) -> AnyElement {
    ForegroundProbe {
        frame,
        id,
        kind,
        element,
    }
    .into_any_element()
}

struct ForegroundProbe {
    frame: Rc<RefCell<Layout>>,
    id: u64,
    kind: TabForeground,
    element: AnyElement,
}

impl Element for ForegroundProbe {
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
        self.frame.borrow_mut().tab_foregrounds[self.kind as usize] = Some(Placement::new(
            self.id,
            bounds,
            window.content_mask().bounds,
        ));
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
