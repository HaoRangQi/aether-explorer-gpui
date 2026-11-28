use aether_core::{
    AppError, AppErrorKind, Result,
    secrets::{SecretId, SecretRead, SecretStore, SecretString},
};

#[derive(Clone, Copy, Debug, Default)]
pub struct MacSecretStore;

impl MacSecretStore {
    fn entry(id: &SecretId) -> Result<keyring::Entry> {
        if !(id.0.starts_with("remote:") || id.0.starts_with("ai:")) || id.0.contains('\0') {
            return Err(AppError::new(
                AppErrorKind::InvalidPath,
                "Invalid application credential identifier",
            ));
        }
        keyring::Entry::new(super::paths::APP_ID, &id.0).map_err(map_error)
    }
}

fn map_error(error: keyring::Error) -> AppError {
    // OS errors can include account names; never include the credential value.
    match error {
        keyring::Error::NoEntry => {
            AppError::new(AppErrorKind::Authentication, "Credential is missing")
        }
        keyring::Error::NoStorageAccess(_) => AppError::new(
            AppErrorKind::PermissionDenied,
            "Keychain is locked or access was denied",
        ),
        _ => AppError::new(AppErrorKind::Internal, "Keychain operation failed"),
    }
}

impl SecretStore for MacSecretStore {
    fn get(&self, id: &SecretId) -> Result<SecretRead> {
        match Self::entry(id)?.get_password() {
            Ok(value) => Ok(SecretRead::Available(SecretString::new(value))),
            Err(keyring::Error::NoEntry) => Ok(SecretRead::Missing),
            Err(keyring::Error::NoStorageAccess(_)) => Ok(SecretRead::LockedOrDenied),
            Err(error) => Err(map_error(error)),
        }
    }
    fn set(&self, id: &SecretId, value: &SecretString) -> Result<()> {
        Self::entry(id)?
            .set_password(value.expose_secret())
            .map_err(map_error)
    }
    fn delete(&self, id: &SecretId) -> Result<()> {
        match Self::entry(id)?.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
            Err(error) => Err(map_error(error)),
        }
    }
}
