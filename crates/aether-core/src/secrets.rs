use crate::Result;
use serde::{Deserialize, Serialize};

pub const SERVICE: &str = "com.aether.explorer.gpui";
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct SecretId(pub String);
pub struct SecretString(String);
impl SecretString {
    pub fn new(value: impl Into<String>) -> Self {
        Self(value.into())
    }
    pub fn expose_secret(&self) -> &str {
        &self.0
    }
}
pub enum SecretRead {
    Missing,
    LockedOrDenied,
    Available(SecretString),
}
pub enum SecretChange {
    Keep,
    Set(SecretString),
    Clear,
}
pub trait SecretStore: Send + Sync {
    fn get(&self, id: &SecretId) -> Result<SecretRead>;
    fn set(&self, id: &SecretId, value: &SecretString) -> Result<()>;
    fn delete(&self, id: &SecretId) -> Result<()>;
}
