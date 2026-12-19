//! Loader-hosted title-specific profile data.

use mothercore_core::TitleProfile;

pub mod vehicle_notch;

/// Descriptor for the supported profile.
pub const SUPPORTED: TitleProfile = TitleProfile {
    id: "supported-profile",
    build_hash: "b99f876b74d4a77f",
};