use aether_core::remote::{RemoteConnection, RemoteProtocol};

#[test]
fn smb_address_retains_host_share_and_unicode_without_persisting_credentials() {
    let host = RemoteConnection::from_smb_address("NAS", "smb://192.0.2.10").unwrap();
    assert_eq!(host.protocol, RemoteProtocol::Smb);
    assert_eq!(host.port, 445);
    assert_eq!(host.base_path, "/");
    assert_eq!(host.smb_url().unwrap(), "smb://192.0.2.10/");
    let share = RemoteConnection::from_smb_address("", "smb://[::1]:1445/设计/文件").unwrap();
    assert_eq!(share.base_path, "/设计/文件");
    assert_eq!(share.port, 1445);
    assert_eq!(
        RemoteConnection::from_smb_address("", &share.smb_url().unwrap())
            .unwrap()
            .base_path,
        share.base_path
    );
    for url in [
        "smb://user:secret@server/share",
        "smb://server/share?query=1",
        "smb://server/#fragment",
        "sftp://server/share",
        "smb:///",
    ] {
        assert!(
            RemoteConnection::from_smb_address("", url).is_err(),
            "{url}"
        );
    }
    let saved = serde_json::to_string(&host).unwrap();
    assert_eq!(
        serde_json::from_str::<RemoteConnection>(&saved)
            .unwrap()
            .protocol,
        RemoteProtocol::Smb
    );
}
