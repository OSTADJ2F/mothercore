//! Neutral boundary for title-specific profiles and hook descriptors.
//!
//! Build-specific offsets, signatures and raw tables live in the private
//! `title_data` module; callers identify a supported build through
//! [`TitleProfile`] and receive descriptors through this facade.

use mothercore_core::{HookDescriptor, TitleProfile};

/// The build hash for the supported profile.
const SUPPORTED_BUILD: &str = "b99f876b74d4a77f03af5f878223b27bd647b5c35a79d5decd9f716504239e93";

/// Profiles this runtime knows about.
pub const SUPPORTED_PROFILES: &[TitleProfile] = &[TitleProfile {
    id: "supported",
    build_hash: SUPPORTED_BUILD,
}];

/// Looks up the supported title profile by executable BLAKE3 hash.
pub fn profile_for(blake3_hex: &str) -> Option<&'static TitleProfile> {
    SUPPORTED_PROFILES.iter().find(|profile| profile.matches(blake3_hex))
}

/// Looks up build-specific hook descriptors by executable BLAKE3 hash.
pub fn hooks(blake3_hex: &str) -> Option<&'static crate::title_data::hooks::Hooks> {
    crate::title_data::hooks::hooks(blake3_hex)
}

/// Looks up build-specific mip descriptors by executable BLAKE3 hash.
pub fn mips(blake3_hex: &str) -> Option<&'static crate::title_data::mips::Mips> {
    crate::title_data::mips::mips(blake3_hex)
}

/// Build-specific subrender tables for the supported profile.
pub fn subrender() -> &'static crate::title_data::subrender::Subrender {
    &crate::title_data::subrender::SUBRENDER
}

/// Describes a build-specific hook entry in neutral metadata terms.
pub fn hook_descriptor(name: &'static str, function: &crate::title_data::hooks::Function) -> HookDescriptor {
    HookDescriptor::new(name, function.rva, function.entry)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn supported_profile_matches_only_its_build_hash() {
        assert!(profile_for(SUPPORTED_BUILD).is_some());
        assert!(profile_for("0000000000000000").is_none());
        assert!(hooks(SUPPORTED_BUILD).is_some());
        assert!(mips(SUPPORTED_BUILD).is_some());
    }
}
