//! 原生 UI 专项在系统读取边界注入动态效果偏好；作用域外仍读取真实系统。
use super::SystemAppearance;
use std::{cell::Cell, marker::PhantomData, rc::Rc};

thread_local! {
    static REDUCE_MOTION: Cell<Option<bool>> = const { Cell::new(None) };
    static SURFACE_POLICY: Cell<Option<(bool, bool)>> = const { Cell::new(None) };
}

#[must_use = "Keep the guard alive while exercising the surface preferences"]
pub struct SurfacePolicyOverride {
    previous: Option<(bool, bool)>,
    _thread: PhantomData<Rc<()>>,
}

/// 在系统读取边界覆盖透明度／对比度，重绘时不会被真实系统值覆盖。
pub fn override_surface_policy(
    reduce_transparency: bool,
    increase_contrast: bool,
) -> SurfacePolicyOverride {
    let previous = SURFACE_POLICY
        .with(|current| current.replace(Some((reduce_transparency, increase_contrast))));
    SurfacePolicyOverride {
        previous,
        _thread: PhantomData,
    }
}

impl Drop for SurfacePolicyOverride {
    fn drop(&mut self) {
        SURFACE_POLICY.with(|current| current.set(self.previous));
    }
}

#[must_use = "Keep the guard alive while exercising the system preference"]
pub struct ReduceMotionOverride {
    previous: Option<bool>,
    _thread: PhantomData<Rc<()>>,
}

/// 仅覆盖当前线程的 Reduce Motion；嵌套作用域按栈顺序恢复原来源。
pub fn override_reduce_motion(value: bool) -> ReduceMotionOverride {
    let previous = REDUCE_MOTION.with(|current| current.replace(Some(value)));
    ReduceMotionOverride {
        previous,
        _thread: PhantomData,
    }
}

impl Drop for ReduceMotionOverride {
    fn drop(&mut self) {
        REDUCE_MOTION.with(|current| current.set(self.previous));
    }
}

pub(super) fn apply(mut appearance: SystemAppearance) -> SystemAppearance {
    if let Some((reduce_transparency, increase_contrast)) = SURFACE_POLICY.with(Cell::get) {
        appearance.reduce_transparency = reduce_transparency;
        appearance.increase_contrast = increase_contrast;
    }
    if let Some(value) = REDUCE_MOTION.with(Cell::get) {
        appearance.reduce_motion = value;
    }
    appearance
}

#[cfg(test)]
mod tests {
    use super::*;

    fn system(reduce_motion: bool) -> SystemAppearance {
        SystemAppearance {
            dark: true,
            reduce_transparency: true,
            increase_contrast: true,
            reduce_motion,
        }
    }

    #[test]
    fn surface_policy_override_is_scoped_nested_and_thread_local() {
        let real = system(true);
        let outer = override_surface_policy(false, false);
        let applied = apply(real);
        assert!(!applied.reduce_transparency && !applied.increase_contrast);
        assert_eq!(
            (applied.dark, applied.reduce_motion),
            (real.dark, real.reduce_motion)
        );
        {
            let _inner = override_surface_policy(true, false);
            let applied = apply(real);
            assert!(applied.reduce_transparency && !applied.increase_contrast);
        }
        assert!(!apply(real).reduce_transparency);
        assert!(
            std::thread::spawn(|| apply(system(true)).increase_contrast)
                .join()
                .unwrap()
        );
        drop(outer);
        assert!(apply(real).reduce_transparency && apply(real).increase_contrast);
    }

    #[test]
    fn scoped_reduce_motion_restores_nested_and_real_policy_without_changing_other_fields() {
        let real = system(true);
        assert!(apply(real).reduce_motion);
        let outer = override_reduce_motion(false);
        let applied = apply(real);
        assert!(!applied.reduce_motion);
        assert_eq!(applied.dark, real.dark);
        assert_eq!(applied.reduce_transparency, real.reduce_transparency);
        assert_eq!(applied.increase_contrast, real.increase_contrast);
        {
            let _inner = override_reduce_motion(true);
            assert!(apply(system(false)).reduce_motion);
        }
        assert!(!apply(real).reduce_motion);
        drop(outer);
        assert!(apply(real).reduce_motion);
        assert!(!apply(system(false)).reduce_motion);
    }

    #[test]
    fn reduce_motion_override_cannot_affect_another_threads_system_policy() {
        let _override = override_reduce_motion(true);
        assert!(apply(system(false)).reduce_motion);
        assert!(
            !std::thread::spawn(|| apply(system(false)).reduce_motion)
                .join()
                .unwrap()
        );
    }
}
