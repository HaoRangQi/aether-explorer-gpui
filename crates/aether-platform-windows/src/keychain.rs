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
fn error(error: keyring::Error) -> AppError {
    match error {
        keyring::Error::NoStorageAccess(_) => AppError::new(
            AppErrorKind::PermissionDenied,
            "Windows Credential Manager is unavailable or access was denied",
        ),
        _ => AppError::new(
            AppErrorKind::Internal,
            "Windows Credential Manager operation failed",
        ),
    }
}
impl SecretStore for WindowsSecretStore {
    fn get(&self, id: &SecretId) -> Result<SecretRead> {
        match Self::entry(id)?.get_password() {
            Ok(value) => Ok(SecretRead::Available(SecretString::new(value))),
            Err(keyring::Error::NoEntry) => Ok(SecretRead::Missing),
            Err(keyring::Error::NoStorageAccess(_)) => Ok(SecretRead::LockedOrDenied),
            Err(cause) => Err(error(cause)),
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
