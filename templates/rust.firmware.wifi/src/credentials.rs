//! The Wi-Fi network to join, set when the firmware is built.
//!
//! `WIFI_SSID` and `WIFI_PASSWORD` are read at build time
//! (`WIFI_SSID=home WIFI_PASSWORD=... just build`), so they never sit in the
//! repo.

/// The network to join.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Credentials {
    /// Network name.
    pub ssid: String,
    /// Passphrase; empty for an open network.
    pub password: String,
}

impl Credentials {
    /// The network the build was given, if any.
    #[must_use]
    pub fn from_build() -> Option<Self> {
        Self::new(option_env!("WIFI_SSID"), option_env!("WIFI_PASSWORD"))
    }

    /// Credentials for `ssid`, or `None` when it's unset or blank.
    #[must_use]
    pub fn new(ssid: Option<&str>, password: Option<&str>) -> Option<Self> {
        let ssid = ssid.map(str::trim).filter(|ssid| !ssid.is_empty())?;
        Some(Self {
            ssid: ssid.to_owned(),
            password: password.unwrap_or_default().to_owned(),
        })
    }

    /// Whether the network takes no passphrase.
    #[must_use]
    pub fn is_open(&self) -> bool {
        self.password.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_ssid_means_no_network() {
        assert_eq!(Credentials::new(None, Some("secret")), None);
        assert_eq!(Credentials::new(Some("  "), None), None);
    }

    #[test]
    fn a_missing_password_is_an_open_network() {
        let creds = Credentials::new(Some("Wokwi-GUEST"), None).unwrap();
        assert!(creds.is_open());
    }

    #[test]
    fn the_ssid_is_trimmed() {
        let creds = Credentials::new(Some(" home "), Some("secret")).unwrap();
        assert_eq!(creds.ssid, "home");
        assert!(!creds.is_open());
    }
}
