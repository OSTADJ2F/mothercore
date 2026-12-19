//! Supported vehicle-notch profile addresses.

use mothercore_core::TitleProfile;

/// Build identity for the supported profile.
pub const BUILD_PREFIX: &str = "b99f876b74d4a77f";

pub const CALL_SITE: usize = 0xd1_ab6a;
pub const PRODUCER: usize = 0xd1_b510;
pub const PLAYER_VEHICLE: usize = 0x4dd_7540;
pub const CONTROL_MODE: usize = 0x74_f3b0;
pub const PROFILE_CHOOSER: usize = 0xd1_bc90;
pub const PRODUCER_GATE: usize = 0xd1_bab0;
pub const SOURCE_FIND: usize = 0xd1_b0b0;
pub const SOURCE_GET: usize = 0xd1_b010;
pub const COMPONENT_12: usize = 0x4ec_2d10;
pub const COMPONENT_17: usize = 0x4e2_4670;
pub const NOTCH_SOURCE: u32 = 1_937_662_562;
pub const SOURCE_TYPE: u32 = 3_185_043_843;

/// Neutral descriptor for the supported vehicle-notch profile.
#[derive(Debug, Clone, Copy)]
pub struct VehicleNotchProfile {
    pub title: TitleProfile,
    pub call_site: usize,
    pub producer: usize,
}

pub const SUPPORTED: VehicleNotchProfile = VehicleNotchProfile {
    title: TitleProfile { id: "supported-vehicle-notch", build_hash: BUILD_PREFIX },
    call_site: CALL_SITE,
    producer: PRODUCER,
};