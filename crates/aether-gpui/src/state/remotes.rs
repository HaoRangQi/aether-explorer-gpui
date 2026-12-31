use aether_core::{
    CancelToken,
    remote::{HostKey, RemoteConnection, RemoteProtocol},
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SecretIntent {
    #[default]
    Keep,
    Set,
    Clear,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RemoteWork {
    Test,
    Save,
    Delete,
}

pub struct RemoteDraft {
    pub advanced: bool,
    pub connection: RemoteConnection,
    pub secret: SecretIntent,
    pub generation: u64,
    pub cancel: CancelToken,
    pub work: Option<RemoteWork>,
    pub host_key: Option<HostKey>,
    pub tested: bool,
    pub allow_cleartext: bool,
    pub confirm_delete: bool,
}

impl Default for RemoteDraft {
    fn default() -> Self {
        Self {
            advanced: false,
            connection: RemoteConnection::new("", RemoteProtocol::Sftp, ""),
            secret: SecretIntent::Keep,
            generation: 0,
            cancel: CancelToken::new(),
            work: None,
            host_key: None,
            tested: false,
            allow_cleartext: false,
            confirm_delete: false,
        }
    }
}

impl RemoteDraft {
    pub fn invalidate(&mut self) {
        self.cancel.cancel();
        self.generation += 1;
        self.work = None;
        self.host_key = None;
        self.tested = false;
        self.allow_cleartext = false;
        self.confirm_delete = false;
        self.secret = SecretIntent::Keep;
    }

    pub fn begin(&mut self, work: RemoteWork) -> (u64, CancelToken) {
        self.cancel.cancel();
        self.cancel = CancelToken::new();
        self.generation += 1;
        self.work = Some(work);
        (self.generation, self.cancel.clone())
    }

    pub fn accepts(&self, generation: u64) -> bool {
        generation == self.generation && !self.cancel.is_cancelled()
    }

    pub fn can_close(&self) -> bool {
        !matches!(self.work, Some(RemoteWork::Save | RemoteWork::Delete))
    }
}

impl Drop for RemoteDraft {
    fn drop(&mut self) {
        self.cancel.cancel();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn editing_endpoint_cancels_the_test_and_rejects_its_late_result() {
        let mut draft = RemoteDraft::default();
        let (request, cancel) = draft.begin(RemoteWork::Test);
        draft.secret = SecretIntent::Clear;
        draft.tested = true;
        draft.allow_cleartext = true;
        draft.host_key = Some(HostKey {
            host: "fixture.invalid".into(),
            port: 22,
            algorithm: "ssh-ed25519".into(),
            fingerprint: "synthetic".into(),
            public_key: vec![1],
        });
        draft.invalidate();
        assert!(cancel.is_cancelled());
        assert!(!draft.accepts(request));
        assert!(draft.host_key.is_none());
        assert!(!draft.tested);
        assert_eq!(draft.secret, SecretIntent::Keep);
        assert!(!draft.allow_cleartext);
    }

    #[test]
    fn a_new_test_has_a_fresh_token_but_commit_cannot_be_dismissed() {
        let mut draft = RemoteDraft::default();
        let (old, cancel) = draft.begin(RemoteWork::Test);
        assert!(draft.can_close());
        let (new, fresh) = draft.begin(RemoteWork::Test);
        assert!(cancel.is_cancelled());
        assert!(!fresh.is_cancelled());
        assert!(!draft.accepts(old));
        assert!(draft.accepts(new));
        draft.begin(RemoteWork::Save);
        assert!(!draft.can_close());
        draft.work = Some(RemoteWork::Delete);
        assert!(!draft.can_close());
    }
}
