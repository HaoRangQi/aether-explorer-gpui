//! 工作区浮层跟随挂载生命周期，既不保存旧内容，也不接管操作计时。
use gpui_kit::{App, Pixels, Window, px};
use gpui_kit_material::motion::{MotionToken, TokenTransitionState};

pub(super) struct Entrance(f32);

impl Entrance {
    // 使用本帧读取的系统偏好，GPUI 全局值要到绘制结束后才会同步。
    pub(super) fn sample(
        id: &'static str,
        reduced: bool,
        window: &mut Window,
        cx: &mut App,
    ) -> Self {
        let token = MotionToken::FastEffects;
        let state = window.use_keyed_state(id, cx, |window, cx| {
            (!reduced).then(|| {
                let progress = TokenTransitionState::default();
                progress.follow(0., token, window, cx);
                progress
            })
        });
        // 完成或中途开启减少动态效果后只保留挂载标记，不重播或逐帧重建过渡。
        let Some(progress) = state.read(cx).clone() else {
            return Self(1.);
        };
        let value = if reduced {
            1.
        } else {
            progress.follow(1., token, window, cx)
        };
        if value >= 1. {
            state.update(cx, |progress, _| *progress = None);
        }
        Self(value.clamp(0., 1.))
    }

    pub(super) fn offset(&self, distance: f32) -> Pixels {
        px(distance * (1. - self.0))
    }

    pub(super) fn opacity(&self) -> f32 {
        // 首帧即可辨识内容；不从透明开始，避免叠层文字透出过多背景。
        0.55 + 0.45 * self.0
    }
}
