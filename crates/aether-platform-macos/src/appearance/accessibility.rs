//! AppKit 回调只投递 revision，偏好读取和 Explorer 更新由原 UI 调度消费。
use aether_core::Result;
use block2::RcBlock;
use objc2::{MainThreadMarker, rc::Retained, runtime::ProtocolObject};
use objc2_app_kit::NSWorkspace;
use objc2_foundation::{
    NSNotification, NSNotificationCenter, NSObjectProtocol, NSOperationQueue, NSString,
};
use std::ptr::NonNull;
use tokio::sync::watch;

pub(super) struct AccessibilityObserver {
    center: Retained<NSNotificationCenter>,
    token: Option<Retained<ProtocolObject<dyn NSObjectProtocol>>>,
    _handler: RcBlock<dyn Fn(NonNull<NSNotification>)>,
    revision: watch::Sender<u64>,
    #[cfg(feature = "test-support")]
    probe: super::testing::ObserverProbe,
    _main_thread: MainThreadMarker,
}

impl AccessibilityObserver {
    pub fn new() -> Result<Self> {
        let marker = super::super::main_thread()?;
        let center = NSWorkspace::sharedWorkspace().notificationCenter();
        let (revision, _) = watch::channel(0u64);
        let send = revision.clone();
        #[cfg(feature = "test-support")]
        let (probe, delivery) = super::testing::ObserverProbe::new();
        let handler = RcBlock::new(move |_: NonNull<NSNotification>| {
            #[cfg(feature = "test-support")]
            delivery.record();
            send.send_modify(|revision| *revision = revision.wrapping_add(1));
        });
        let token = unsafe {
            center.addObserverForName_object_queue_usingBlock(
                Some(&NSString::from_str(
                    "NSWorkspaceAccessibilityDisplayOptionsDidChangeNotification",
                )),
                None,
                Some(&NSOperationQueue::mainQueue()),
                &handler,
            )
        };
        Ok(Self {
            center,
            token: Some(token),
            _handler: handler,
            revision,
            _main_thread: marker,
            #[cfg(feature = "test-support")]
            probe,
        })
    }

    pub fn revision(&self) -> u64 {
        *self.revision.borrow()
    }

    pub fn subscribe(&self) -> watch::Receiver<u64> {
        self.revision.subscribe()
    }

    pub fn stop(&mut self) {
        if let Some(token) = self.token.take() {
            unsafe { self.center.removeObserver((*token).as_ref()) };
        }
    }

    #[cfg(feature = "test-support")]
    pub fn testing_probe(&self) -> super::testing::ObserverProbe {
        self.probe.clone()
    }
}

impl Drop for AccessibilityObserver {
    fn drop(&mut self) {
        // 先注销，再释放 token 与 handler 捕获；不能让 native 回调访问 UI owner。
        self.stop();
    }
}
