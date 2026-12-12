use super::{RemoteConnection, RemoteProtocol, invalid};
use crate::{AppError, AppErrorKind, Result};

impl RemoteConnection {
    pub fn from_smb_address(name: &str, address: &str) -> Result<Self> {
        let url = url::Url::parse(address.trim())
            .map_err(|_| invalid("Invalid SMB address").with_code("smb.invalid_address"))?;
        if url.scheme() != "smb"
            || url.host().is_none()
            || !url.username().is_empty()
            || url.password().is_some()
            || url.query().is_some()
            || url.fragment().is_some()
        {
            return Err(invalid("SMB requires a host and separate credentials")
                .with_code("smb.invalid_address"));
        }
        let host = match url.host().ok_or_else(|| {
            invalid("SMB requires a host and separate credentials").with_code("smb.invalid_address")
        })? {
            url::Host::Ipv6(host) => host.to_string(),
            host => host.to_string(),
        };
        let mut connection = Self::new(
            if name.trim().is_empty() { &host } else { name },
            RemoteProtocol::Smb,
            &host,
        );
        connection.port = url.port().unwrap_or(445);
        connection.base_path = percent_encoding::percent_decode_str(url.path())
            .decode_utf8()
            .map_err(|_| invalid("Invalid SMB path encoding").with_code("smb.invalid_address"))?
            .into_owned();
        if connection.base_path.is_empty() {
            connection.base_path = "/".into();
        }
        connection.validate()?;
        Ok(connection)
    }

    pub fn smb_url(&self) -> Result<String> {
        self.validate()?;
        if self.protocol != RemoteProtocol::Smb {
            return Err(invalid("SMB connection required"));
        }
        let host = if self.host.contains(':') {
            format!("[{}]", self.host)
        } else {
            self.host.clone()
        };
        let mut url =
            url::Url::parse(&format!("smb://{host}/")).map_err(|_| invalid("Invalid SMB host"))?;
        if self.port != 445 {
            url.set_port(Some(self.port))
                .map_err(|_| invalid("Invalid SMB port"))?;
        }
        url.set_path(&self.base_path);
        Ok(url.to_string())
    }
}

pub(super) fn system_mount_required() -> AppError {
    AppError::new(
        AppErrorKind::Unsupported,
        "SMB browsing requires a system-mounted share",
    )
    .with_code("smb.system_mount_required")
}
