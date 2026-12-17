//! Cell configuration overrides module.
//!
//! This module defines structures and functions for overriding
//! Cell configuration settings in Holochain applications.

/// Overrides for Cell configuration settings.
///
/// This struct holds optional override values for Cell configurations
/// such as bootstrap URLs, relay server URLs, and authentication material.
///
/// [`Debug`] redacts both auth fields. The values are still stored in full
/// and compared by [`PartialEq`].
#[derive(Default, Clone, PartialEq, Eq)]
pub struct CellConfigOverrides {
    /// URL of the bootstrap server to use for all Cells created
    /// for an app. If not overridden, the bootstrap server
    /// specified in the conductor config file will be used.
    pub bootstrap_url: Option<String>,
    /// URL of the relay server to use for all Cells created
    /// for an app. If not overridden, the relay server
    /// specified in the conductor config file will be used.
    pub relay_url: Option<String>,
    /// Base64-encoded authentication material for bootstrap services.
    /// If not overridden, the auth material specified in the conductor
    /// config file will be used.
    pub base64_auth_material: Option<String>,

    /// Standard base64 authentication material for this space's relay.
    ///
    /// Holochain stores this as `base64_relay_auth_material`. The p2p actor
    /// copies it to Kitsune2's `auth_material_relay_base64` on the per-space
    /// config that `configure_for_space` reads. Kitsune ignores that key on
    /// the global module config. The conductor-wide relay credential stays
    /// on the transport builder so the default space can still use it;
    /// setting this does not clear it.
    ///
    /// A conductor space override fills an unset value from its own relay
    /// credential, or from its bootstrap credential when it has none.
    pub base64_relay_auth_material: Option<String>,
}

impl std::fmt::Debug for CellConfigOverrides {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CellConfigOverrides")
            .field("bootstrap_url", &self.bootstrap_url)
            .field("relay_url", &self.relay_url)
            .field(
                "base64_auth_material",
                &redacted_auth(&self.base64_auth_material),
            )
            .field(
                "base64_relay_auth_material",
                &redacted_auth(&self.base64_relay_auth_material),
            )
            .finish()
    }
}

fn redacted_auth(secret: &Option<String>) -> Option<&'static str> {
    secret.as_ref().map(|_| "<redacted>")
}

impl CellConfigOverrides {
    /// Check if any override is set.
    ///
    /// Returns `true` if at least one override field is [`Some`], otherwise returns `false`.
    pub fn is_overriding(&self) -> bool {
        self.bootstrap_url.is_some()
            || self.relay_url.is_some()
            || self.base64_auth_material.is_some()
            || self.base64_relay_auth_material.is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_should_tell_whether_is_overriding() {
        let overrides = CellConfigOverrides {
            bootstrap_url: None,
            relay_url: None,
            base64_auth_material: None,
            base64_relay_auth_material: None,
        };
        assert!(!overrides.is_overriding());

        let overrides = CellConfigOverrides {
            bootstrap_url: Some("http://localhost:1234".to_string()),
            relay_url: None,
            base64_auth_material: None,
            base64_relay_auth_material: None,
        };
        assert!(overrides.is_overriding());

        let overrides = CellConfigOverrides {
            bootstrap_url: None,
            relay_url: Some("ws://localhost:5678".to_string()),
            base64_auth_material: None,
            base64_relay_auth_material: None,
        };
        assert!(overrides.is_overriding());

        let overrides = CellConfigOverrides {
            bootstrap_url: Some("http://localhost:1234".to_string()),
            relay_url: Some("ws://localhost:5678".to_string()),
            base64_auth_material: None,
            base64_relay_auth_material: None,
        };
        assert!(overrides.is_overriding());

        let overrides = CellConfigOverrides {
            bootstrap_url: None,
            relay_url: None,
            base64_auth_material: Some("dGVzdA==".to_string()),
            base64_relay_auth_material: None,
        };
        assert!(overrides.is_overriding());

        let overrides = CellConfigOverrides {
            bootstrap_url: None,
            relay_url: None,
            base64_auth_material: None,
            base64_relay_auth_material: Some("cmVsYXk=".to_string()),
        };
        assert!(overrides.is_overriding());
    }

    #[test]
    fn debug_redacts_auth_material() {
        let bootstrap_secret = "super-secret-bootstrap-token-9f3a";
        let relay_secret = "super-secret-relay-token-9f3a";
        let overrides = CellConfigOverrides {
            bootstrap_url: Some("https://boot.example".to_string()),
            relay_url: Some("https://relay.example".to_string()),
            base64_auth_material: Some(bootstrap_secret.to_string()),
            base64_relay_auth_material: Some(relay_secret.to_string()),
        };

        let rendered = format!("{overrides:?}");
        assert!(
            !rendered.contains(bootstrap_secret),
            "bootstrap secret leaked into Debug: {rendered}"
        );
        assert!(
            !rendered.contains(relay_secret),
            "relay secret leaked into Debug: {rendered}"
        );
        assert!(
            rendered.contains("<redacted>"),
            "Debug should mark a set secret as redacted: {rendered}"
        );
        assert!(
            rendered.contains("https://relay.example"),
            "relay URL is not a secret and stays visible: {rendered}"
        );
    }
}
