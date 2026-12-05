use gpui_kit::{base::MotionStatus, prelude::*, *};
use gpui_kit_material::motion::{MotionToken, TokenTransitionState};

#[derive(Default)]
struct CategoryMotion {
    section: Option<usize>,
    spatial: TokenTransitionState<f32>,
    effects: TokenTransitionState<f32>,
}

impl CategoryMotion {
    fn sample(&mut self, section: usize, window: &mut Window, cx: &mut App) -> (f32, f32, bool) {
        let position = self
            .spatial
            .sample(1., MotionToken::DefaultSpatial, window, cx);
        let opacity = self
            .effects
            .sample(1., MotionToken::DefaultEffects, window, cx);
        let running = is_running(position.status) || is_running(opacity.status);
        if self.section != Some(section) && !running {
            self.spatial = TokenTransitionState::default();
            self.effects = TokenTransitionState::default();
            self.spatial
                .sample(0., MotionToken::DefaultSpatial, window, cx);
            self.effects
                .sample(0., MotionToken::DefaultEffects, window, cx);
        }
        // 动画中改选沿用已绘制的进度；只保留当前分类，不排队或挂载旧表单。
        self.section = Some(section);
        let position = self
            .spatial
            .sample(1., MotionToken::DefaultSpatial, window, cx);
        let opacity = self
            .effects
            .sample(1., MotionToken::DefaultEffects, window, cx);
        (
            12. * (1. - position.value),
            opacity.value.clamp(0., 1.),
            is_running(position.status) || is_running(opacity.status),
        )
    }
}

fn is_running(status: MotionStatus) -> bool {
    matches!(status, MotionStatus::Running | MotionStatus::Delayed)
}

pub(super) fn category_content(
    section: usize,
    content: Div,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let state = window.use_keyed_state("settings-category-motion", cx, |_, _| {
        CategoryMotion::default()
    });
    let (offset, opacity, running) =
        state.update(cx, |state, cx| state.sample(section, window, cx));
    #[cfg(all(feature = "visual-test", target_os = "macos"))]
    crate::ui_test::SETTINGS_MOTION.with(|all| {
        all.borrow_mut().insert(
            window.window_handle().window_id(),
            (section, offset, opacity, running),
        );
    });
    #[cfg(not(all(feature = "visual-test", target_os = "macos")))]
    let _ = running;
    content
        .relative()
        .top(px(offset))
        .opacity(opacity)
        .into_any_element()
}
