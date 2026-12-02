//! WASM extension SDK surface. The runtime and capability enforcement land in M2.1.

/// Capabilities an extension can declare in its manifest.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Capability {
    Storage,
    Network,
    Ui,
    Game,
    Room,
}

impl Capability {
    /// Parse a manifest capability name. Unknown names stay unknown; the host
    /// rejects them before the extension is loaded.
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "storage" => Some(Self::Storage),
            "network" => Some(Self::Network),
            "ui" => Some(Self::Ui),
            "game" => Some(Self::Game),
            "room" => Some(Self::Room),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_capabilities_parse() {
        for (name, expected) in [
            ("storage", Capability::Storage),
            ("network", Capability::Network),
            ("ui", Capability::Ui),
            ("game", Capability::Game),
            ("room", Capability::Room),
        ] {
            assert_eq!(Capability::parse(name), Some(expected));
        }
    }

    #[test]
    fn unknown_capability_is_rejected() {
        assert_eq!(Capability::parse("filesystem"), None);
        assert_eq!(Capability::parse(""), None);
    }
}
