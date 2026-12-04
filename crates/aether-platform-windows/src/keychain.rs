use aether_core::{
    AppError, AppErrorKind, Result,
    secrets::{SecretId, SecretRead, SecretStore, SecretString},
};
#[derive(Clone, Copy, Debug, Default)]
pub struct WindowsSecretStore;
impl WindowsSecretStore {
    fn entry(id: &SecretId) -> Result<keyring::Entry> {
        keyring::Entry::new(super::paths::APP_ID, &id.0).map_err(error)
    }
}
fn error(_: keyring::Error) -> AppError {
    AppError::new(
        AppErrorKind::Authentication,
        "Windows Credential Manager operation failed",
    )
}
impl SecretStore for WindowsSecretStore {
    fn get(&self, id: &SecretId) -> Result<SecretRead> {
        match Self::entry(id)?.get_password() {
            Ok(value) => Ok(SecretRead::Available(SecretString::new(value))),
            Err(keyring::Error::NoEntry) => Ok(SecretRead::Missing),
            Err(_) => Ok(SecretRead::LockedOrDenied),
        }
    }
    fn set(&self, id: &SecretId, value: &SecretString) -> Result<()> {
        Self::entry(id)?
            .set_password(value.expose_secret())
            .map_err(error)
    }
    fn delete(&self, id: &SecretId) -> Result<()> {
        match Self::entry(id)?.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
            Err(e) => Err(error(e)),
        }
    }
}
