//! `MOTHERCORE_TEXTURE_POLICY`: how much card memory the kept mip levels
//! (`crate::mips`, the store of levels the title let go of) may hold. Read
//! once; default off.
//!
//! | value                      | meaning |
//! |----------------------------|---------|
//! | unset, empty, `0`, `off`   | The kept levels keep their fixed ceiling (`crate::mips` `kept_limit`). |
//! | `1`, `vram`                | The ceiling follows the card's budget: the kept levels grow into memory the card has spare after [`headroom`] for the driver, ray-tracing structures and the swap chain, up to [`kept_ceiling`], and shrink as that spare goes. |
//!
//! Any other value reads as `off`, with a warning. `MOTHERCORE_KEPT_MIPS_MB`
//! and `MOTHERCORE_KEPT_MIPS_AUTO_GB` win over the policy.
//!
//! Nothing here drops a level in use: the store holds only levels the title
//! already let go of, so shrinking it costs a reread, never a visible level.
//!
//! Ported from Tequila (`texture_policy.rs`, GPL-3.0-or-later; see NOTICE),
//! without its `full` value: the adaptive allowance for the title's mip
//! requests it adds is not in this layer.

use std::sync::OnceLock;

const MIB: u64 = 1 << 20;
const GIB: u64 = 1 << 30;

/// The policy, from `MOTHERCORE_TEXTURE_POLICY`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Policy {
    Off,
    Vram,
}

/// A raw value's policy; `None` for one that names none.
fn parse(value: Option<&str>) -> Option<Policy> {
    let Some(value) = value else {
        return Some(Policy::Off);
    };
    let v = value.trim();
    if v.is_empty() || v == "0" || v.eq_ignore_ascii_case("off") {
        Some(Policy::Off)
    } else if v == "1" || v.eq_ignore_ascii_case("vram") {
        Some(Policy::Vram)
    } else {
        None
    }
}

/// The policy in force, read once.
pub(crate) fn policy() -> Policy {
    static POLICY: OnceLock<Policy> = OnceLock::new();
    *POLICY.get_or_init(|| {
        let raw = std::env::var("MOTHERCORE_TEXTURE_POLICY").ok();
        let policy = parse(raw.as_deref()).unwrap_or_else(|| {
            tracing::warn!("MOTHERCORE_TEXTURE_POLICY: {raw:?} is neither off nor vram; read as off");
            Policy::Off
        });
        if policy == Policy::Vram {
            tracing::info!("texture policy: vram (the kept mip levels follow the card's budget)");
        }
        policy
    })
}

/// Whether the kept levels' ceiling follows the card's budget.
pub(crate) fn vram() -> bool {
    policy() == Policy::Vram
}

/// Card memory left untouched for the driver, ray-tracing structures and
/// the swap chain, on top of the layer's own reserve: a sixteenth of the
/// budget, between 512 MiB and 1.5 GiB (1 GiB at a 16 GiB budget).
pub(crate) fn headroom(budget: u64) -> u64 {
    (budget / 16).clamp(512 * MIB, 3 * GIB / 2)
}

/// The most the kept levels may hold under the policy: three sixteenths of
/// the budget, at most 4 GiB (3 GiB at a 16 GiB budget), and never under
/// `base`, the fixed ceiling. A budget under 10 GiB keeps `base`.
pub(crate) fn kept_ceiling(budget: u64, base: u64) -> u64 {
    if budget < 10 * GIB {
        return base;
    }
    (budget / 16 * 3).min(4 * GIB).max(base)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_reads_every_documented_word() {
        assert_eq!(parse(None), Some(Policy::Off));
        for off in ["", " ", "0", "off", "OFF", " off "] {
            assert_eq!(parse(Some(off)), Some(Policy::Off), "{off:?}");
        }
        for vram in ["1", "vram", "VRAM", "vram "] {
            assert_eq!(parse(Some(vram)), Some(Policy::Vram), "{vram:?}");
        }
        for bad in ["yes", "on", "2", "full", "max"] {
            assert_eq!(parse(Some(bad)), None, "{bad:?}");
        }
    }

    #[test]
    fn headroom_is_bounded() {
        assert_eq!(headroom(4 * GIB), 512 * MIB);
        assert_eq!(headroom(12 * GIB), 768 * MIB);
        assert_eq!(headroom(16 * GIB), GIB);
        assert_eq!(headroom(24 * GIB), 3 * GIB / 2);
        assert_eq!(headroom(48 * GIB), 3 * GIB / 2);
    }

    #[test]
    fn kept_ceiling_grows_only_on_large_cards() {
        let base = 512 * MIB;
        assert_eq!(kept_ceiling(8 * GIB, base), base);
        assert_eq!(kept_ceiling(10 * GIB - 1, base), base);
        assert_eq!(kept_ceiling(12 * GIB, base), 12 * GIB / 16 * 3);
        assert_eq!(kept_ceiling(16 * GIB, base), 3 * GIB);
        assert_eq!(kept_ceiling(24 * GIB, base), 4 * GIB);
        assert_eq!(kept_ceiling(12 * GIB, 4 * GIB), 4 * GIB);
    }
}
