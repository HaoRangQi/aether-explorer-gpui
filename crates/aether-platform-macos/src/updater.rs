use aether_core::{AppError, AppErrorKind, Result};
use block2::{Block, RcBlock};
use objc2::{
    MainThreadOnly, define_class, msg_send,
    rc::{Allocated, Retained},
    runtime::{AnyClass, AnyObject},
};
use objc2_foundation::{NSBundle, NSObject, NSObjectProtocol, NSString};
use serde::{Deserialize, Serialize};
use std::time::Duration;
use std::{
    cell::{Cell, RefCell},
    marker::PhantomData,
    rc::Rc,
};

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UpdateConfig {
    pub release_url: Option<String>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UpdateStatus {
    NotConfigured,
    ManualReleasePage { url: String },
}

/// Native Sparkle owns download validation, user approval, installation, and
/// relaunch. The app supplies its independent signed feed and public EdDSA key
/// through Info.plist; no old product feed or signing identity is inherited.
pub struct SparkleUpdater {
    controller: Option<Retained<AnyObject>>,
    _delegate: Option<Retained<UpdateDelegate>>,
    _main_thread: PhantomData<Rc<()>>,
}
define_class!(
    #[unsafe(super=NSObject)]
    #[thread_kind=MainThreadOnly]
    struct UpdateDelegate;
    unsafe impl NSObjectProtocol for UpdateDelegate{}
    impl UpdateDelegate{
        #[unsafe(method(updater:willInstallUpdate:))]
        fn will_install(&self,_updater:&AnyObject,_item:&AnyObject){
            INSTALLING.with(|state|state.set(true));
        }
        #[unsafe(method(updater:shouldPostponeRelaunchForUpdate:untilInvokingBlock:))]
        fn postpone(&self,_updater:&AnyObject,_item:&AnyObject,handler:&Block<dyn Fn()>)->bool{
            INSTALLING.with(|state|state.set(true));
            if installation_is_safe(){false}else{PENDING_INSTALL.with(|state|*state.borrow_mut()=Some(handler.copy()));true}
        }
        #[unsafe(method(updater:didAbortWithError:))]
        fn aborted(&self,_updater:&AnyObject,_error:&AnyObject){
            PENDING_INSTALL.with(|state|state.borrow_mut().take());INSTALLING.with(|state|state.set(false));
        }
    }
);
thread_local! {
    static INSTALL_GUARD:RefCell<Option<Rc<dyn Fn()->bool>>>=const{RefCell::new(None)};
    static PENDING_INSTALL:RefCell<Option<RcBlock<dyn Fn()>>>=const{RefCell::new(None)};
    static INSTALLING:Cell<bool>=const{Cell::new(false)};
}
fn installation_is_safe() -> bool {
    INSTALL_GUARD.with(|guard| guard.borrow().as_ref().is_some_and(|guard| guard()))
}
#[cfg(feature = "test-support")]
pub mod testing;

/// Install before starting Sparkle. The UI's one guard checks its shared task
/// manager; absent a guard, updates wait instead of interrupting file writes.
pub fn set_installation_guard(guard: Rc<dyn Fn() -> bool>) -> Result<()> {
    super::main_thread()?;
    INSTALL_GUARD.with(|state| *state.borrow_mut() = Some(guard));
    Ok(())
}
/// While true the UI must reject new file mutations, just as during final quit.
pub fn installation_pending() -> bool {
    INSTALLING.with(Cell::get)
}
/// Call from the existing main-thread task/status tick after tasks drain.
pub fn poll_pending_install() -> Result<bool> {
    super::main_thread()?;
    if !installation_is_safe() {
        return Ok(false);
    }
    let handler = PENDING_INSTALL.with(|state| state.borrow_mut().take());
    if let Some(handler) = handler {
        handler.call(());
        Ok(true)
    } else {
        Ok(false)
    }
}
impl SparkleUpdater {
    pub fn from_bundle() -> Result<Self> {
        super::main_thread()?;
        let bundle = NSBundle::mainBundle();
        let string = |key: &str| {
            bundle
                .objectForInfoDictionaryKey(&NSString::from_str(key))
                .and_then(|value| value.downcast_ref::<NSString>().map(|s| s.to_string()))
        };
        let feed = string("SUFeedURL").filter(|s| !s.trim().is_empty());
        let public_key = string("SUPublicEDKey").filter(|s| !s.trim().is_empty());
        let (Some(feed), Some(public_key)) = (feed, public_key) else {
            return Ok(Self {
                controller: None,
                _delegate: None,
                _main_thread: PhantomData,
            });
        };
        let url = url::Url::parse(&feed)
            .map_err(|_| AppError::new(AppErrorKind::InvalidPath, "Sparkle feed URL is invalid"))?;
        if url.scheme() != "https"
            || !url.username().is_empty()
            || url.password().is_some()
            || public_key.len() != 44
        {
            return Err(AppError::new(
                AppErrorKind::InvalidPath,
                "Sparkle requires an independent HTTPS feed and a base64 Ed25519 public key",
            ));
        }
        if AnyClass::get(c"SPUStandardUpdaterController").is_none() {
            let app = super::workspace::url_path(&bundle.bundleURL())?;
            let framework = app.join("Contents/Frameworks/Sparkle.framework");
            let framework_url = super::workspace::file_url(&framework)?;
            let native = NSBundle::bundleWithURL(&framework_url).ok_or_else(|| {
                AppError::new(
                    AppErrorKind::NotFound,
                    "Sparkle.framework is missing from the application bundle",
                )
            })?;
            // App-bundled code is retained by the Objective-C runtime. It must
            // never be unloaded while its classes or updater timers exist.
            unsafe { native.loadAndReturnError() }.map_err(|_| {
                AppError::new(
                    AppErrorKind::Internal,
                    "Sparkle.framework could not be loaded",
                )
            })?;
        }
        let class = AnyClass::get(c"SPUStandardUpdaterController").ok_or_else(|| {
            AppError::new(
                AppErrorKind::Unsupported,
                "Sparkle standard updater is unavailable",
            )
        })?;
        let delegate: Retained<UpdateDelegate> =
            unsafe { msg_send![UpdateDelegate::alloc(super::main_thread()?), init] };
        let allocated: Allocated<AnyObject> = unsafe { msg_send![class, alloc] };
        let controller: Option<Retained<AnyObject>> = unsafe {
            msg_send![allocated,initWithStartingUpdater:true,updaterDelegate:&*delegate,userDriverDelegate:std::ptr::null::<AnyObject>()]
        };
        let controller = controller.ok_or_else(|| {
            AppError::new(
                AppErrorKind::Internal,
                "Sparkle updater failed to initialize",
            )
        })?;
        Ok(Self {
            controller: Some(controller),
            _delegate: Some(delegate),
            _main_thread: PhantomData,
        })
    }
    pub fn is_configured(&self) -> bool {
        self.controller.is_some()
    }
    /// Returns false only for NotConfigured. A true result means Sparkle's
    /// standard update UI was invoked, not that an update was found or installed.
    pub fn check_for_updates(&self) -> Result<bool> {
        super::main_thread()?;
        if let Some(controller) = &self.controller {
            unsafe {
                let _: () = msg_send![&**controller,checkForUpdates:std::ptr::null::<AnyObject>()];
            }
            Ok(true)
        } else {
            Ok(false)
        }
    }
}

thread_local! {static SPARKLE:RefCell<Option<SparkleUpdater>>=const{RefCell::new(None)};}
/// Main-thread menu action. Keeps the native controller alive for callbacks,
/// download, installation and relaunch across all application windows.
pub fn check_for_updates() -> Result<bool> {
    super::main_thread()?;
    SPARKLE.with(|state| {
        let mut state = state.borrow_mut();
        if state.is_none() {
            *state = Some(SparkleUpdater::from_bundle()?);
        }
        state.as_ref().expect("initialized").check_for_updates()
    })
}

/// The independent product has no signed Sparkle feed yet. A user-configured
/// release page can be checked and opened without inventing an update result.
pub fn check(config: &UpdateConfig) -> Result<UpdateStatus> {
    let Some(raw) = config.release_url.as_ref().filter(|s| !s.trim().is_empty()) else {
        return Ok(UpdateStatus::NotConfigured);
    };
    let url = url::Url::parse(raw)
        .map_err(|_| AppError::new(AppErrorKind::InvalidPath, "Invalid release URL"))?;
    if url.scheme() != "https" || !url.username().is_empty() || url.password().is_some() {
        return Err(AppError::new(
            AppErrorKind::InvalidPath,
            "Release URL must use HTTPS without credentials",
        ));
    }
    let client = reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(15))
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .map_err(|_| AppError::new(AppErrorKind::Network, "Could not initialize update check"))?;
    let response = client
        .head(url.clone())
        .send()
        .map_err(|_| AppError::new(AppErrorKind::Network, "Release page check failed"))?;
    if !response.status().is_success() {
        return Err(AppError::new(
            AppErrorKind::Network,
            format!("Release page returned HTTP {}", response.status().as_u16()),
        ));
    }
    Ok(UpdateStatus::ManualReleasePage { url: url.into() })
}
