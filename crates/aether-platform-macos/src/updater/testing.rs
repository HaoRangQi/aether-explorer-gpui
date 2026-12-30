//! 只派发 Sparkle 的委托消息，不构造更新源、不安装，也不会退出应用。
use super::*;

pub struct Relaunch {
    delegate: Retained<UpdateDelegate>,
    pub postponed: bool,
    calls: Rc<Cell<usize>>,
}

impl Relaunch {
    pub fn request() -> Result<Self> {
        let marker = crate::main_thread()?;
        let delegate: Retained<UpdateDelegate> =
            unsafe { msg_send![UpdateDelegate::alloc(marker), init] };
        let calls = Rc::new(Cell::new(0));
        let count = calls.clone();
        let handler = RcBlock::new(move || count.set(count.get() + 1));
        // 委托只观察任务状态，两个未读取的对象参数用本地占位对象代替。
        let stub = NSObject::new();
        let postponed: bool = unsafe {
            msg_send![&*delegate, updater: &*stub,
                shouldPostponeRelaunchForUpdate: &*stub, untilInvokingBlock: &*handler]
        };
        Ok(Self {
            delegate,
            postponed,
            calls,
        })
    }

    pub fn calls(&self) -> usize {
        self.calls.get()
    }
}

impl Drop for Relaunch {
    fn drop(&mut self) {
        let stub = NSObject::new();
        unsafe {
            let _: () = msg_send![&*self.delegate, updater: &*stub, didAbortWithError: &*stub];
        }
    }
}
