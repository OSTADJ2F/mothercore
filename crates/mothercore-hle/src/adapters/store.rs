//! Neutral store adapter: platform identifiers and ownership policy.
//!
//! COM-facing modules keep the entry points and vtable wiring; the exact
//! contract identifiers and the environment-driven ownership switch live here
//! behind a neutral adapter type.

use std::sync::OnceLock;

use crate::modules::xgameruntime::{Guid, HRESULT};

/// Contract identifiers required by the supported platform interface.
#[derive(Debug, Clone, Copy)]
pub struct StoreIdentifiers {
    pub provider: Guid,
    pub interface: Guid,
    pub durables_interface: Guid,
    pub network_error: HRESULT,
}

/// Neutral store adapter data.
#[derive(Debug, Clone, Copy)]
pub struct StoreAdapter {
    pub identifiers: StoreIdentifiers,
    pub ownership_env: &'static str,
}

/// The active store adapter.
pub const STORE: StoreAdapter = StoreAdapter {
    identifiers: StoreIdentifiers {
        provider: Guid::new(
            0x0dd1_12ac,
            0x7c24,
            0x448c,
            [0xb9, 0x2b, 0x39, 0x60, 0xfb, 0x5b, 0xd3, 0x0c],
        ),
        interface: Guid::new(
            0xb09d_803c,
            0x2414,
            0x4a05,
            [0x82, 0xc6, 0x66, 0xdf, 0xdc, 0x9e, 0x9a, 0x44],
        ),
        durables_interface: Guid::new(
            0x2d42_fea5,
            0xe71d,
            0x4b76,
            [0x97, 0xcd, 0xc5, 0x0a, 0xfb, 0xb3, 0xae, 0x5d],
        ),
        network_error: 0x8924_5301_u32 as i32,
    },
    ownership_env: "MOTHERCORE_OWNED",
};

/// Parses the comma-separated, trimmed, non-empty store IDs declared owned.
pub fn parse_owned(value: &str) -> Vec<String> {
    value
        .split(',')
        .map(|s| s.trim().to_owned())
        .filter(|s| !s.is_empty())
        .collect()
}

/// Returns the declared owned durables, read once from the adapter's env var.
pub fn owned_durables() -> &'static [String] {
    static OWNED: OnceLock<Vec<String>> = OnceLock::new();
    OWNED.get_or_init(|| {
        std::env::var(STORE.ownership_env).map_or_else(|_| Vec::new(), |v| parse_owned(&v))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn owned_ids_are_the_comma_separated_non_empty_ones() {
        assert_eq!(parse_owned("upgrade,pack"), ["upgrade", "pack"]);
        assert_eq!(parse_owned(" a , ,b,"), ["a", "b"]);
        assert!(parse_owned("").is_empty());
        assert!(parse_owned(" , ").is_empty());
    }
}
