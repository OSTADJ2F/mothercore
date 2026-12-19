//! Supported weather-fix profile data.
//!
//! All build-specific hashes, offsets, signature bytes and address-check
//! tables for `crate::weather` live here.

use mothercore_core::TitleProfile;

/// Build hash for the supported profile.
pub const RETAIL_BUILD: &str = "b99f876b74d4a77f03af5f878223b27bd647b5c35a79d5decd9f716504239e93";

pub const WEATHER_UPDATE: usize = 0x237_0f50;
pub const WEATHER_UPDATE_PROLOGUE: [u8; 5] = [0x56, 0x48, 0x83, 0xec, 0x50];
pub const HOLD_EXPIRED: usize = 0x237_10a0;
pub const HOLD_EXPIRED_ENTRY: [u8; 9] = [0x56, 0x48, 0x83, 0xec, 0x40, 0xc5, 0xfc, 0x10, 0x01];
pub const CLEAR_FORCED: usize = 0x237_0e70;
pub const CLEAR_FORCED_ENTRY: [u8; 18] =
    [0x48, 0x83, 0xec, 0x28, 0xc5, 0xf0, 0x57, 0xc9, 0xb9, 0xff, 0xff, 0xff, 0xff, 0x41, 0xb0, 0x01, 0xc7, 0x05];
pub const SET_CYCLE_BY_HASH: usize = 0x237_0890;
pub const SET_CYCLE_BY_HASH_ENTRY: [u8; 5] = [0x56, 0x44, 0x0f, 0xb7, 0x0d];
pub const WEATHER_LOCK: usize = 0xab4_5e60;
pub const LOCK: usize = 0x4b40;
pub const UNLOCK: usize = 0x4d9_dab0;
pub const OVER_TYPE: usize = 0xab4_61b0;
pub const HOLD_UNTIL: usize = 0xab4_61c8;
pub const FORCED_TYPE: usize = 0xab4_61cc;
pub const FROZEN: usize = 0xab4_61d0;
pub const TRANSITION_FROM: usize = 0xab4_61e8;
pub const SETS: usize = 0xab4_6538;
pub const SET_COUNT: usize = 0xab4_6540;
pub const ACTIVE_SET: usize = 0xab4_6548;
pub const ACTIVE_CYCLE: usize = 0xab4_654c;
pub const CLOCK: usize = 0xab5_cdc0;
pub const FLAGS_CAPACITY: usize = 0x9df_7a28;
pub const FLAGS_USED: usize = 0x9df_7a2c;
pub const FLAGS_ENTRIES: usize = 0x9df_7a30;
pub const SET_BYTES: usize = 0x18;
pub const CYCLE_BYTES: usize = 0x28;
pub const FLAG_BYTES: usize = 12;
pub const SEASONS: usize = 4;
pub const MAX_CYCLES: usize = 8;
pub const MAX_FLAG_SLOTS: u32 = 65_536;
pub const SEASON_HASHES: [u32; SEASONS] = [0x3eac_282a, 0x6a4f_dbc9, 0x91f6_d955, 0x6c51_f409];
pub const STORY: [(u32, u32, u32, &str); 5] = [
    (0x9817_5b29, 0x6c51_f409, 0xb0f3_4e0c, "autumn, cycle 0"),
    (0x47b0_3a5c, 0x91f6_d955, 0xe402_eeea, "summer, cycle 0"),
    (0x35c1_167e, 0x6a4f_dbc9, 0x6f9d_6d8a, "spring, cycle 1"),
    (0x63f7_f2eb, 0x6a4f_dbc9, 0x011c_fbc6, "spring, cycle 0"),
    (0x0161_2dbb, 0x3eac_282a, 0xd74c_17e3, "winter, cycle 1"),
];

/// An instruction of the title that uses one of the profile addresses.
pub type Use = (usize, usize, usize, &'static [u8], usize, &'static str);

pub const USES: [Use; 22] = [
    (0x237_0f62, 7, 2, &[0x80, 0x3d], FROZEN, "the update's frozen test"),
    (0x237_0f9b, 7, 2, &[0x83, 0x3d], FORCED_TYPE, "the update's forced type test"),
    (0x237_0976, 6, 2, &[0x8b, 0x05], TRANSITION_FROM, "the scripted transition read"),
    (0x237_0fa8, 6, 2, &[0x8b, 0x05], ACTIVE_SET, "the update's active set read"),
    (0x237_0fae, 7, 3, &[0x48, 0x8b, 0x0d], SETS, "the update's season sets read"),
    (0x237_0fb5, 6, 2, &[0x8b, 0x15], ACTIVE_CYCLE, "the update's active cycle read"),
    (0x236_fb3c, 7, 3, &[0x0f, 0xb7, 0x15], SET_COUNT, "the season set count read"),
    (0x237_0891, 8, 4, &[0x44, 0x0f, 0xb7, 0x0d], SET_COUNT, "set-cycle-by-hash's set count read"),
    (0x237_089e, 7, 3, &[0x4c, 0x8b, 0x15], SETS, "set-cycle-by-hash's season sets read"),
    (0x237_1038, 8, 4, &[0xc5, 0xfc, 0x10, 0x05], CLOCK, "the update's clock read"),
    (0x237_104c, 5, 1, &[0xe8], HOLD_EXPIRED, "the update's expired hold test"),
    (0x237_1055, 10, 2, &[0xc7, 0x05], HOLD_UNTIL, "the update's expired hold clear"),
    (0x237_10df, 6, 2, &[0x8b, 0x35], HOLD_UNTIL, "the expired hold test's read"),
    (0x237_0e80, 10, 2, &[0xc7, 0x05], FORCED_TYPE, "the release's forced type write"),
    (0x237_0e8f, 7, 2, &[0xc6, 0x05], FROZEN, "the release's frozen write"),
    (0x237_1b69, 6, 2, &[0x8b, 0x0d], OVER_TYPE, "the timed transition's type read"),
    (0x1ac_662f, 7, 3, &[0x44, 0x8b, 0x05], FLAGS_CAPACITY, "the flag lookup's capacity read"),
    (0x1ac_6642, 7, 3, &[0x48, 0x8b, 0x05], FLAGS_ENTRIES, "the flag lookup's entries read"),
    (0x3b2_6d10, 6, 2, &[0xff, 0x05], FLAGS_USED, "the flag insert's count"),
    (0x4c3_9b00, 7, 3, &[0x48, 0x8d, 0x0d], WEATHER_LOCK, "the weather lock"),
    (0x4c3_9b07, 5, 1, &[0xe8], LOCK, "the lock call"),
    (0x4c3_9b46, 5, 1, &[0xe8], SET_CYCLE_BY_HASH, "the set-cycle-by-hash call"),
];

pub const ENTRIES: [(usize, &[u8], &str); 4] = [
    (WEATHER_UPDATE, &WEATHER_UPDATE_PROLOGUE, "the weather update"),
    (HOLD_EXPIRED, &HOLD_EXPIRED_ENTRY, "the expired hold test"),
    (CLEAR_FORCED, &CLEAR_FORCED_ENTRY, "the forced weather's release"),
    (SET_CYCLE_BY_HASH, &SET_CYCLE_BY_HASH_ENTRY, "set-cycle-by-hash"),
];

pub const UNLOCK_JUMP: Use = (0x4c3_9b59, 5, 1, &[0xe9], UNLOCK, "the unlock jump");

/// Neutral descriptor and build identity for the weather profile.
#[derive(Debug, Clone, Copy)]
pub struct WeatherProfile {
    pub title: TitleProfile,
    pub weather_update: usize,
    pub weather_update_prologue: [u8; 5],
    pub hold_expired: usize,
    pub clear_forced: usize,
    pub set_cycle_by_hash: usize,
    pub weather_lock: usize,
    pub lock: usize,
    pub unlock: usize,
}

pub const SUPPORTED: WeatherProfile = WeatherProfile {
    title: TitleProfile { id: "supported-weather", build_hash: RETAIL_BUILD },
    weather_update: WEATHER_UPDATE,
    weather_update_prologue: WEATHER_UPDATE_PROLOGUE,
    hold_expired: HOLD_EXPIRED,
    clear_forced: CLEAR_FORCED,
    set_cycle_by_hash: SET_CYCLE_BY_HASH,
    weather_lock: WEATHER_LOCK,
    lock: LOCK,
    unlock: UNLOCK,
};

/// Looks up a weather profile by executable BLAKE3 hash.
pub fn profile_for(blake3_hex: &str) -> Option<&'static WeatherProfile> {
    SUPPORTED.title.matches(blake3_hex).then_some(&SUPPORTED)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn supported_profile_lookup_matches_hash() {
        assert!(profile_for(RETAIL_BUILD).is_some());
        assert!(profile_for("00000000").is_none());
        assert_eq!(SUPPORTED.title.build_hash, RETAIL_BUILD);
    }
}
