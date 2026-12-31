use super::{RemoteConnection, RemoteProtocol, invalid};
use crate::Result;

impl RemoteProtocol {
    pub fn scheme(self) -> &'static str {
        match self {
            Self::Sftp => "sftp",
            Self::Smb => "smb",
            Self::Ftp => "ftp",
            Self::WebDavHttp => "http",
            Self::WebDavHttps => "https",
        }
    }

    pub fn from_scheme(scheme: &str) -> Option<Self> {
        [
            Self::Sftp,
            Self::Smb,
            Self::WebDavHttps,
            Self::WebDavHttp,
            Self::Ftp,
        ]
        .into_iter()
        .find(|p| p.scheme().eq_ignore_ascii_case(scheme))
    }
}

impl RemoteConnection {
    /// 允许直接粘贴地址；账号、密码只能从独立字段输入。
    pub fn from_address(name: &str, protocol: RemoteProtocol, address: &str) -> Result<Self> {
        let address = address.trim();
        let address = if address.parse::<std::net::Ipv6Addr>().is_ok() {
            format!("{}://[{address}]", protocol.scheme())
        } else if address.contains("://") {
            address.to_owned()
        } else {
            format!("{}://{address}", protocol.scheme())
        };
        if protocol == RemoteProtocol::Smb {
            return Self::from_smb_address(name, &address);
        }
        let bad_address = || invalid("Invalid remote address");
        let url = url::Url::parse(&address).map_err(|_| bad_address())?;
        if url.scheme() != protocol.scheme()
            || !url.username().is_empty()
            || url.password().is_some()
            || url.query().is_some()
            || url.fragment().is_some()
            || address.contains(['\\', '\r', '\n', '\t'])
        {
            return Err(bad_address());
        }
        let host = match url.host().ok_or_else(bad_address)? {
            url::Host::Ipv6(host) => host.to_string(),
            host => host.to_string(),
        };
        let mut config = Self::new(
            if name.trim().is_empty() { &host } else { name },
            protocol,
            &host,
        );
        config.port = url.port().unwrap_or(protocol.default_port());
        if !url.path().is_empty() {
            config.base_path = percent_encoding::percent_decode_str(url.path())
                .decode_utf8()
                .map_err(|_| bad_address())?
                .into_owned();
        }
        config.validate()?;
        Ok(config)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use RemoteProtocol::*;

    #[test]
    fn pasted_addresses_and_bare_hosts_match_the_selected_protocol() {
        for protocol in [Sftp, Smb, Ftp, WebDavHttp, WebDavHttps] {
            assert_eq!(
                RemoteProtocol::from_scheme(&protocol.scheme().to_uppercase()),
                Some(protocol)
            );
            let c = RemoteConnection::from_address("", protocol, "files.local").unwrap();
            assert_eq!(c.port, protocol.default_port());
            assert_eq!(c.name, "files.local");
            assert_eq!(c.base_path, "/");
            let c = RemoteConnection::from_address(
                "Team",
                protocol,
                &format!("{}://[::1]:4567/my%20files", protocol.scheme()),
            )
            .unwrap();
            assert_eq!(
                (c.host.as_str(), c.port, c.base_path.as_str()),
                ("::1", 4567, "/my files")
            );
        }
        assert_eq!(
            RemoteConnection::from_address("", Sftp, "::1")
                .unwrap()
                .host,
            "::1"
        );
        assert!(RemoteProtocol::from_scheme("unknown").is_none());
    }

    #[test]
    fn unsupported_shares_never_fall_back_to_the_selected_protocol() {
        for scheme in ["afp", "nfs", "cloud-drive"] {
            assert_eq!(RemoteProtocol::from_scheme(scheme), None);
            let address = format!("{scheme}://files.local/team");
            for protocol in [Sftp, Smb, Ftp, WebDavHttp, WebDavHttps] {
                assert!(
                    RemoteConnection::from_address("", protocol, &address).is_err(),
                    "{address} as {protocol:?}"
                );
            }
        }
    }

    #[test]
    fn invalid_or_credential_bearing_addresses_are_not_accepted() {
        for address in [
            "",
            "http://files.local",
            "https://me:pass@files.local",
            "files.local?key=x",
            "files.local#x",
            "files.local:0",
            "files.local/%00",
        ] {
            assert!(
                RemoteConnection::from_address("", WebDavHttps, address).is_err(),
                "{address}"
            );
        }
    }
}
