//! Neutral descriptors shared by title-specific profile adapters.
//!
//! A profile is selected by the title executable's content hash. Hook
//! descriptors name a function, its image offset, and the bytes checked
//! before a detour is installed. Callers use these neutral records instead
//! of carrying raw title offsets themselves.

/// A supported title build profile.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TitleProfile {
    /// Stable identifier for logs and manifests.
    pub id: &'static str,
    /// BLAKE3 hash of the supported executable, lower-case hex.
    pub build_hash: &'static str,
}

impl TitleProfile {
    /// Whether `blake3_hex` names this profile's executable.
    pub fn matches(&self, blake3_hex: &str) -> bool {
        self.build_hash.eq_ignore_ascii_case(blake3_hex)
    }
}

/// A title function a detour expects to find.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HookDescriptor {
    /// Human-readable function name used in logs.
    pub name: &'static str,
    /// Offset from the image base.
    pub rva: usize,
    /// Leading instructions checked before installing the detour.
    pub signature: &'static [u8],
}

impl HookDescriptor {
    /// Creates a descriptor for a named function.
    pub const fn new(name: &'static str, rva: usize, signature: &'static [u8]) -> Self {
        Self { name, rva, signature }
    }
}

#[cfg(test)]
mod tests {
    use super::{HookDescriptor, TitleProfile};

    #[test]
    fn profile_matching_is_case_insensitive() {
        let profile = TitleProfile { id: "supported", build_hash: "abcdef" };
        assert!(profile.matches("ABCDEF"));
        assert!(profile.matches("abcdef"));
        assert!(!profile.matches("abcde0"));
    }

    #[test]
    fn descriptor_keeps_name_rva_and_signature() {
        let hook = HookDescriptor::new("update", 0x1234, &[0x48, 0x83]);
        assert_eq!(hook.name, "update");
        assert_eq!(hook.rva, 0x1234);
        assert_eq!(hook.signature, &[0x48, 0x83]);
    }
}
