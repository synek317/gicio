use anyhow::{bail, Result};
use std::fmt;
use std::path::PathBuf;

/// The host of a forge, lower case, maybe with a port: `github.com`, `gitlab.example.com:8443`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ForgeHost(String);

impl ForgeHost {
    pub fn new(raw: &str) -> Result<Self> {
        let host = raw.trim().to_ascii_lowercase();
        let (name, port) = host.split_once(':').unwrap_or((&host, ""));
        let name_ok = !name.is_empty() && !name.starts_with(['.', '-']) && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-');
        if !name_ok || !port.chars().all(|c| c.is_ascii_digit()) || (host.contains(':') && port.is_empty()) {
            bail!("not a host name: {raw:?}");
        }
        Ok(Self(host))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Without the port: remotes reach the same host over ssh on another one.
    pub fn name(&self) -> &str {
        self.0.split(':').next().unwrap_or(&self.0)
    }

    /// A directory name for this host (no `:`, which some systems do not allow).
    pub fn dir(&self) -> PathBuf {
        PathBuf::from(self.0.replace(':', "_"))
    }
}

impl fmt::Display for ForgeHost {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lower_cases_and_keeps_the_port() {
        let h = ForgeHost::new("GitLab.Example.com:8443").unwrap();
        assert_eq!(h.as_str(), "gitlab.example.com:8443");
        assert_eq!(h.name(), "gitlab.example.com");
        assert_eq!(h.dir(), PathBuf::from("gitlab.example.com_8443"));
    }

    #[test]
    fn rejects_what_is_not_a_host() {
        for bad in ["", "a b", "-x.com", "x.com:", "x.com:80a", "x/y"] {
            assert!(ForgeHost::new(bad).is_err(), "{bad}");
        }
    }
}
