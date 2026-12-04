use aether_core::Result;
use std::rc::Rc;
pub fn set_installation_guard(_guard: Rc<dyn Fn() -> bool>) -> Result<()> {
    Ok(())
}
pub fn installation_pending() -> bool {
    false
}
pub fn poll_pending_install() -> Result<bool> {
    Ok(false)
}
pub fn check_for_updates() -> Result<bool> {
    if let Some(url) = option_env!("AETHER_WINDOWS_RELEASE_URL") {
        super::workspace::open_url(url)?;
        Ok(true)
    } else {
        Ok(false)
    }
}
