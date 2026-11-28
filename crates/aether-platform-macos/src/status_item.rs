use aether_core::Result;
use objc2::{DefinedClass, MainThreadOnly, define_class, msg_send, rc::Retained, sel};
use objc2_app_kit::{
    NSApplication, NSEventMask, NSEventType, NSMenu, NSMenuItem, NSStatusBar, NSStatusBarButton,
    NSStatusItem,
};
use objc2_foundation::{NSObject, NSObjectProtocol, NSString};
use std::sync::mpsc::{self, Receiver, Sender};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StatusAction {
    ShowWindow,
    NewWindow,
    Refresh,
    CheckUpdates,
    Quit,
}
struct BridgeState {
    sender: Sender<StatusAction>,
    menu: Retained<NSMenu>,
}
define_class!(
    #[unsafe(super=NSObject)]
    #[thread_kind=MainThreadOnly]
    #[ivars=BridgeState]
    struct StatusBridge;
    unsafe impl NSObjectProtocol for StatusBridge{}
    impl StatusBridge{
        #[unsafe(method(statusClicked:))]
        fn clicked(&self,sender:&NSStatusBarButton){
            let event=NSApplication::sharedApplication(self.mtm()).currentEvent();
            if let Some(event)=event.filter(|e|e.r#type()==NSEventType::RightMouseUp){NSMenu::popUpContextMenu_withEvent_forView(&self.ivars().menu,&event,sender);}
            else{let _=self.ivars().sender.send(StatusAction::ShowWindow);}
        }
        #[unsafe(method(performStatusAction:))]
        fn perform(&self,sender:&NSMenuItem){
            let action=match sender.tag(){1=>StatusAction::NewWindow,2=>StatusAction::Refresh,3=>StatusAction::CheckUpdates,4=>StatusAction::Quit,_=>StatusAction::ShowWindow};
            let _=self.ivars().sender.send(action);
        }
    }
);

/// Main-thread owner; UI drains receiver and routes through the same typed
/// actions as its menus and keyboard shortcuts (including quit/task handling).
pub struct StatusItem {
    item: Retained<NSStatusItem>,
    _bridge: Retained<StatusBridge>,
    pub receiver: Receiver<StatusAction>,
}
impl StatusItem {
    pub fn new() -> Result<Self> {
        let marker = super::main_thread()?;
        let (sender, receiver) = mpsc::channel();
        let menu = NSMenu::initWithTitle(
            NSMenu::alloc(marker),
            &NSString::from_str("Aether Explorer GPUI"),
        );
        let allocated = StatusBridge::alloc(marker).set_ivars(BridgeState {
            sender,
            menu: menu.clone(),
        });
        let bridge: Retained<StatusBridge> = unsafe { msg_send![super(allocated), init] };
        let item = NSStatusBar::systemStatusBar().statusItemWithLength(-1.0);
        if let Some(button) = item.button(marker) {
            button.setTitle(&NSString::from_str("Æ"));
            button.setToolTip(Some(&NSString::from_str("Aether Explorer GPUI")));
            unsafe {
                button.setTarget(Some(&bridge));
                button.setAction(Some(sel!(statusClicked:)));
            }
            button.sendActionOn(NSEventMask::LeftMouseUp | NSEventMask::RightMouseUp);
        }
        for (tag, title) in [
            (0, "显示窗口"),
            (1, "新建窗口"),
            (2, "刷新"),
            (3, "检查更新"),
            (4, "退出"),
        ] {
            let entry = unsafe {
                NSMenuItem::initWithTitle_action_keyEquivalent(
                    NSMenuItem::alloc(marker),
                    &NSString::from_str(title),
                    Some(sel!(performStatusAction:)),
                    &NSString::new(),
                )
            };
            entry.setTag(tag);
            unsafe {
                entry.setTarget(Some(&bridge));
            }
            menu.addItem(&entry);
        }
        Ok(Self {
            item,
            _bridge: bridge,
            receiver,
        })
    }
}
impl Drop for StatusItem {
    fn drop(&mut self) {
        NSStatusBar::systemStatusBar().removeStatusItem(&self.item);
    }
}
