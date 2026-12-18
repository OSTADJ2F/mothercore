//! Launcher profile presets: Series S, Series X, PS5 Pro and Performance.
//!
//! Each profile keeps its tunable hooks in one place so the defaults for PS5 Pro and Performance
//! can be adjusted later without changing the UI or launch plumbing. `allow_gate_violations`
//! defaults to false for every profile; Performance's relaxed hooks are only applied when the
//! user explicitly enables that override.

/// One profile: its console/device base and its launcher setting hooks.
pub struct ProfileDef {
    pub id: &'static str,
    pub label: &'static str,
    pub description: &'static str,
    /// The `--console` value the runtime receives (existing Xbox values for Series S/X).
    pub base_console: &'static str,
    /// Preset hooks applied when the user selects this profile.
    pub hooks: &'static [(&'static str, &'static str)],
    /// Additional relaxed scaling/parity hooks, applied only when Performance is selected AND the
    /// explicit `allow_gate_violations` override is ON.
    pub gate_violation_hooks: &'static [(&'static str, &'static str)],
    /// Default of the explicit gate-violation override for this profile (always false).
    pub allow_gate_violations_default: bool,
}

pub const SERIES_X: ProfileDef = ProfileDef {
    id: "series-x",
    label: "Series X",
    description: "Existing Xbox Series X behaviour; no preset overrides.",
    base_console: "series-x",
    hooks: &[],
    gate_violation_hooks: &[],
    allow_gate_violations_default: false,
};

pub const SERIES_S: ProfileDef = ProfileDef {
    id: "series-s",
    label: "Series S",
    description: "Existing Xbox Series S behaviour; no preset overrides.",
    base_console: "series-s",
    hooks: &[],
    gate_violation_hooks: &[],
    allow_gate_violations_default: false,
};

/// High-fidelity preset: upscaled 4K-style output with stronger RT/LOD quality. Ultra quality
/// stays off by default; users can still turn it on manually in Advanced.
pub const PS5_PRO: ProfileDef = ProfileDef {
    id: "ps5-pro",
    label: "PS5 Pro",
    description: "High-fidelity profile: upscaled 4K-style output, stronger RT/LOD quality (Ultra quality off by default).",
    base_console: "series-x",
    hooks: &[
        ("resolution", "3840x2160"),
        ("upscaler", "fsr quality"),
        ("frame_rate", "60"),
        ("texture_detail", "full"),
        ("frame_generation", "off"),
        ("quality_ultra", "off"),
    ],
    gate_violation_hooks: &[],
    allow_gate_violations_default: false,
};

/// FPS-first preset. Allow Gate Violations stays OFF unless explicitly enabled; it only applies the
/// Performance preset hooks and non-parity tag, never shader-loop/pipeline/G1-G4 gate relaxations.
pub const PERFORMANCE: ProfileDef = ProfileDef {
    id: "performance",
    label: "Performance",
    description: "FPS-first profile: lower render target and performance upscaler. Allow Gate Violations stays OFF by default; when enabled it only applies the Performance preset hooks (1280x720, FSR ultra performance, priority) and a non-parity tag.",
    base_console: "series-x",
    hooks: &[
        ("resolution", "1920x1080"),
        ("upscaler", "fsr performance"),
        ("frame_rate", "60"),
        ("texture_detail", "1 level down"),
        ("frame_generation", "off"),
        ("quality_ultra", "off"),
    ],
    gate_violation_hooks: &[
        ("resolution", "1280x720"),
        ("upscaler", "fsr ultra performance"),
        ("priority", "on"),
    ],
    allow_gate_violations_default: false,
};

pub const PROFILES: [ProfileDef; 4] = [SERIES_S, SERIES_X, PS5_PRO, PERFORMANCE];

pub fn get(id: &str) -> Option<&'static ProfileDef> {
    PROFILES.iter().find(|p| p.id.eq_ignore_ascii_case(id.trim()))
}

pub fn label(id: &str) -> &'static str {
    get(id).map_or("Series X", |p| p.label)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn profiles_are_explicit_and_gate_defaults_are_false() {
        assert_eq!(PROFILES.len(), 4);
        for id in ["series-s", "series-x", "ps5-pro", "performance"] {
            let p = get(id).expect("profile");
            assert!(!p.allow_gate_violations_default, "{} must default gate violations off", p.id);
        }
        assert!(get("ps5-pro").unwrap().hooks.iter().any(|(k, v)| *k == "quality_ultra" && *v == "off"));
        for p in PROFILES {
            assert!(!p.hooks.iter().any(|(k, v)| *k == "quality_ultra" && *v == "on"), "{} must default ultra off", p.id);
        }
        assert_eq!(get("performance").unwrap().base_console, "series-x");
        assert!(get("performance").unwrap().hooks.iter().any(|(k, _)| *k == "upscaler"));
        assert!(get("performance").unwrap().gate_violation_hooks.iter().any(|(k, _)| *k == "upscaler"));
    }
}
