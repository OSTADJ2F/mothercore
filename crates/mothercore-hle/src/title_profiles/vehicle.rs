//! Supported vehicle-controls profile data.
//!
//! Build hashes and offsets used by `crate::vehicle` live here so the engine
//! module remains profile-driven.

use mothercore_core::TitleProfile;

/// Prefix of the supported build's BLAKE3 hash.
pub const BUILD_1_0_2_1: &str = "b99f876b74d4a77f";

pub const UI_FRONTEND_ACTIVE: usize = 0x0984_8c01;
pub const USER_PAUSE: usize = 0x0abb_e2e0;
pub const MENU_PAUSE: usize = 0x0abb_e2e1;
pub const SYS_PAUSE: usize = 0x0744_6278;
pub const LOCAL_PLAYER: usize = 0x0ab5_6e38;
pub const AUTO_CENTER_CALL_SITE: usize = 0x007c_5ee1;
pub const AUTO_CENTER_UPDATE: usize = 0x00b6_9900;
pub const CAM_GAMEPLAY_DIRECTOR: usize = 0x099f_ece8;
pub const CAM_CINEMATIC_DIRECTOR: usize = 0x098c_1470;
pub const CAM_CINEMATIC_ALT_DIRECTOR: usize = 0x098c_1478;
pub const CAM_DOMINANT_DIRECTOR: usize = 0x098c_14e8;
pub const CAM_DIR_RENDER_STATE_OFF: u64 = 0x258;
pub const CAM_DIR_PAUSED_OFF: u64 = 0x25e;
pub const AUTO_CENTER_IDLE_DELAY_US: u64 = 1_500_000;
pub const ENTITY_TYPE_VEHICLE: u8 = 2;
pub const ENTITY_TYPE_PED: u8 = 3;
pub const INVALID_HANDLE_IDX: u32 = 0x0001_ffff;
pub const MODEL_TYPE_MASK: u8 = 0x07;
pub const MODEL_TYPE_VEHICLE: u8 = 5;
pub const VEH_MODEL_TYPE_OFF: u64 = 0x1dc;
pub const VEH_TYPE_AIRCRAFT_MASK: u32 = 0x62;
pub const PED_COMP_STRIDE: usize = 0x0abb_eecc;
pub const PED_COMP_MAP: usize = 0x0abb_eed8;
pub const PED_COMP_POOLS: usize = 0x0abb_eee8;
pub const PED_COMP_VEH_ALT: usize = 0x46;
pub const PED_COMP_VEHICLE: usize = 0x47;
pub const PED_COMP_WEAPON: usize = 0x4b;
pub const PED_WEAPON_HASH_OFF: u64 = 0x1714;
pub const WEAPON_UNARMED_HASH: u32 = 0xa271_9263;
pub const PED_IN_VEHICLE_BIT: u32 = 0x20;
pub const PED_POOL: usize = 0x0abb_6918;
pub const ENTITY_POOL_PED: usize = 0x0abb_e7d8;
pub const GLOBAL_COMP_REGISTRY: usize = 0x0abb_f3b0;
pub const GLOBAL_COMP_REG_STRIDE: usize = 0x238;
pub const VEH_SEAT_COMP_SLOT_OFF: usize = 0x77;

/// Neutral descriptor and build identity for the vehicle profile.
#[derive(Debug, Clone, Copy)]
pub struct VehicleProfile {
    pub title: TitleProfile,
    pub build_prefix: &'static str,
    pub local_player: usize,
    pub auto_center_call_site: usize,
    pub auto_center_update: usize,
}

pub const SUPPORTED: VehicleProfile = VehicleProfile {
    title: TitleProfile { id: "supported-vehicle", build_hash: BUILD_1_0_2_1 },
    build_prefix: BUILD_1_0_2_1,
    local_player: LOCAL_PLAYER,
    auto_center_call_site: AUTO_CENTER_CALL_SITE,
    auto_center_update: AUTO_CENTER_UPDATE,
};

/// Looks up a vehicle profile by executable BLAKE3 hash prefix.
pub fn profile_for_prefix(blake3_hex: &str) -> Option<&'static VehicleProfile> {
    let lower = blake3_hex.to_ascii_lowercase();
    lower.starts_with(SUPPORTED.build_prefix).then_some(&SUPPORTED)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn supported_profile_matches_prefix() {
        assert!(profile_for_prefix("b99f876b74d4a77f").is_some());
        assert!(profile_for_prefix("0000000000000000").is_none());
    }
}
