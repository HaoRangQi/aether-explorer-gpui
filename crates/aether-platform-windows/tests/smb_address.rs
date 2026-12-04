#[path = "../src/smb/address.rs"]
mod address;
use aether_core::remote::RemoteConnection;

#[test]
fn unicode_and_percent_encoded_share_names_become_literal_unc_paths() {
    let connection =
        RemoteConnection::from_smb_address("NAS", "smb://server/中文%20共享/100%25").unwrap();
    assert_eq!(
        address::unc_path(&connection).unwrap().to_str().unwrap(),
        "\\\\server\\中文 共享\\100%"
    );
}

#[test]
fn share_root_is_required_and_nonstandard_ports_are_not_silently_ignored() {
    let root = RemoteConnection::from_smb_address("NAS", "smb://server/").unwrap();
    assert!(address::unc_path(&root).is_err());
    let port = RemoteConnection::from_smb_address("NAS", "smb://server:1445/share").unwrap();
    assert_eq!(
        address::unc_path(&port).unwrap_err().kind,
        aether_core::AppErrorKind::Unsupported
    );
}

#[test]
fn ipv6_uses_windows_literal_host_syntax() {
    let connection =
        RemoteConnection::from_smb_address("NAS", "smb://[2001:db8::1]/share").unwrap();
    assert_eq!(
        address::unc_path(&connection).unwrap().to_str().unwrap(),
        "\\\\2001-db8--1.ipv6-literal.net\\share"
    );
}
