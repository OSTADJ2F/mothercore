//! Release manifest for baseline and CPU-feature-tuned runtime binaries.
//!
//! The manifest is plain text so release packaging can generate and verify it
//! without a serialization dependency. Public identifiers are generic
//! (`baseline`, `feature-tuned`) and describe required CPU features rather
//! than processor model names.

use std::ffi::OsStr;
use std::fmt;

/// Environment variable that forces a named manifest variant.
pub const CPU_VARIANT_ENV: &str = "MOTHERCORE_CPU_VARIANT";

/// A CPU feature that a runtime variant can require.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CpuFeature {
    Sse42,
    Avx2,
    Avx512F,
    Avx512Vl,
    Avx512Dq,
    Avx512Bw,
}

impl CpuFeature {
    /// Every feature the manifest schema understands.
    pub const ALL: [Self; 6] = [
        Self::Sse42,
        Self::Avx2,
        Self::Avx512F,
        Self::Avx512Vl,
        Self::Avx512Dq,
        Self::Avx512Bw,
    ];

    /// Schema name for this feature.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Sse42 => "sse4_2",
            Self::Avx2 => "avx2",
            Self::Avx512F => "avx512f",
            Self::Avx512Vl => "avx512vl",
            Self::Avx512Dq => "avx512dq",
            Self::Avx512Bw => "avx512bw",
        }
    }

    /// Parses a schema feature name, case-insensitively.
    pub fn parse(text: &str) -> Result<Self, ManifestError> {
        let text = text.trim();
        Self::ALL
            .into_iter()
            .find(|feature| feature.as_str().eq_ignore_ascii_case(text))
            .ok_or_else(|| ManifestError(format!("unknown cpu feature: {text}")))
    }

    const fn bit(self) -> u32 {
        match self {
            Self::Sse42 => 1 << 0,
            Self::Avx2 => 1 << 1,
            Self::Avx512F => 1 << 2,
            Self::Avx512Vl => 1 << 3,
            Self::Avx512Dq => 1 << 4,
            Self::Avx512Bw => 1 << 5,
        }
    }
}

impl fmt::Display for CpuFeature {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// A set of detected or required CPU features.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CpuFeatureSet {
    bits: u32,
}

impl CpuFeatureSet {
    /// An empty feature set.
    pub const fn empty() -> Self {
        Self { bits: 0 }
    }

    /// Adds `feature`; returns whether it was newly inserted.
    pub fn insert(&mut self, feature: CpuFeature) -> bool {
        let old = self.bits;
        self.bits |= feature.bit();
        self.bits != old
    }

    /// Adds `feature` with horizontal-friendly builder syntax.
    pub fn with(mut self, feature: CpuFeature) -> Self {
        self.insert(feature);
        self
    }

    /// Whether `feature` is present.
    pub const fn contains(self, feature: CpuFeature) -> bool {
        self.bits & feature.bit() != 0
    }

    /// Whether every feature in `required` is present.
    pub const fn contains_all(self, required: Self) -> bool {
        self.bits & required.bits == required.bits
    }

    /// Number of features present.
    pub const fn len(self) -> usize {
        self.bits.count_ones() as usize
    }

    /// Whether no features are present.
    pub const fn is_empty(self) -> bool {
        self.bits == 0
    }

    /// Detects features supported by the current CPU.
    pub fn detect() -> Self {
        Self::detect_current()
    }

    #[cfg(target_arch = "x86_64")]
    fn detect_current() -> Self {
        #[allow(unused_unsafe)]
        let max = unsafe { std::arch::x86_64::__cpuid(0).eax };
        let mut features = Self::empty();
        if max >= 1 {
            #[allow(unused_unsafe)]
            let leaf1 = unsafe { std::arch::x86_64::__cpuid(1) };
            if leaf1.ecx & (1 << 20) != 0 {
                features.insert(CpuFeature::Sse42);
            }
        }
        if max >= 7 {
            #[allow(unused_unsafe)]
            let leaf7 = unsafe { std::arch::x86_64::__cpuid_count(7, 0) };
            if leaf7.ebx & (1 << 5) != 0 {
                features.insert(CpuFeature::Avx2);
            }
            if leaf7.ebx & (1 << 16) != 0 {
                features.insert(CpuFeature::Avx512F);
            }
            if leaf7.ebx & (1 << 17) != 0 {
                features.insert(CpuFeature::Avx512Dq);
            }
            if leaf7.ebx & (1 << 30) != 0 {
                features.insert(CpuFeature::Avx512Bw);
            }
            if leaf7.ebx & (1 << 31) != 0 {
                features.insert(CpuFeature::Avx512Vl);
            }
        }
        features
    }

    #[cfg(not(target_arch = "x86_64"))]
    fn detect_current() -> Self {
        Self::empty()
    }
}

impl fmt::Display for CpuFeatureSet {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut first = true;
        for feature in CpuFeature::ALL {
            if self.contains(feature) {
                if !first {
                    f.write_str(",")?;
                }
                f.write_str(feature.as_str())?;
                first = false;
            }
        }
        Ok(())
    }
}

/// A runtime binary built for a baseline or a feature-tuned target.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuntimeVariant {
    /// Generic variant identifier (`baseline`, `feature-tuned`, ...).
    pub name: String,
    /// Executable filename inside the release archive.
    pub binary: String,
    /// CPU features the binary requires.
    pub cpu_features: CpuFeatureSet,
    /// Expected SHA-256 of the binary, lower-case 64-character hex.
    pub sha256: String,
    /// Whether this is the baseline variant selected by default.
    pub default: bool,
}

impl RuntimeVariant {
    /// Whether this variant requires no optional CPU features.
    pub fn is_baseline(&self) -> bool {
        self.cpu_features.is_empty()
    }
}

/// A release manifest listing the runtime binaries and their requirements.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReleaseManifest {
    /// Schema version; currently 1.
    pub version: u32,
    /// Declared runtime variants, including the baseline default.
    pub variants: Vec<RuntimeVariant>,
}

/// Manifest parse, validation, or variant-selection error.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ManifestError(pub String);

impl fmt::Display for ManifestError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for ManifestError {}

#[derive(Default)]
struct VariantBuilder {
    name: Option<String>,
    binary: Option<String>,
    cpu_features: Option<String>,
    sha256: Option<String>,
    default: Option<bool>,
}

impl ReleaseManifest {
    /// Parses and validates a manifest from its plain-text representation.
    pub fn parse(text: &str) -> Result<Self, ManifestError> {
        let mut version = None;
        let mut variants = Vec::new();
        let mut current: Option<VariantBuilder> = None;
        for (line_number, raw) in text.lines().enumerate() {
            let line = raw.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if line.starts_with("[[") {
                if line != "[[variant]]" {
                    return Err(ManifestError(format!(
                        "line {}: unsupported section: {line}",
                        line_number + 1
                    )));
                }
                if let Some(builder) = current.take() {
                    variants.push(builder.finish()?);
                }
                current = Some(VariantBuilder::default());
                continue;
            }
            let (key, value) = line.split_once('=').ok_or_else(|| {
                ManifestError(format!("line {}: expected key = value: {line}", line_number + 1))
            })?;
            let key = key.trim().to_ascii_lowercase();
            let value = value.trim();
            if let Some(builder) = current.as_mut() {
                builder.set(&key, value).map_err(|err| {
                    ManifestError(format!("line {}: {}", line_number + 1, err.0))
                })?;
            } else if key == "version" {
                if version.is_some() {
                    return Err(ManifestError(format!("line {}: duplicate version", line_number + 1)));
                }
                version = Some(value.parse::<u32>().map_err(|_| {
                    ManifestError(format!("line {}: invalid version: {value}", line_number + 1))
                })?);
            } else {
                return Err(ManifestError(format!(
                    "line {}: unknown top-level key: {key}",
                    line_number + 1
                )));
            }
        }
        if let Some(builder) = current.take() {
            variants.push(builder.finish()?);
        }
        let version = version.ok_or_else(|| ManifestError("missing version".to_owned()))?;
        let manifest = Self { version, variants };
        manifest.validate()?;
        Ok(manifest)
    }

    /// Renders the manifest in its plain-text schema form.
    pub fn render(&self) -> String {
        let mut out = format!("version = {}\n", self.version);
        for variant in &self.variants {
            out.push_str("\n[[variant]]\n");
            out.push_str(&format!("name = {}\n", variant.name));
            out.push_str(&format!("binary = {}\n", variant.binary));
            out.push_str(&format!("cpu_features = {}\n", variant.cpu_features));
            out.push_str(&format!("sha256 = {}\n", variant.sha256));
            out.push_str(&format!("default = {}\n", variant.default));
        }
        out
    }

    /// Validates schema invariants.
    pub fn validate(&self) -> Result<(), ManifestError> {
        if self.version != 1 {
            return Err(ManifestError(format!("unsupported manifest version: {}", self.version)));
        }
        if self.variants.is_empty() {
            return Err(ManifestError("manifest has no variants".to_owned()));
        }
        let mut defaults = 0usize;
        for (index, variant) in self.variants.iter().enumerate() {
            if variant.name.trim().is_empty() {
                return Err(ManifestError(format!("variant {index} has an empty name")));
            }
            if variant.binary.trim().is_empty() {
                return Err(ManifestError(format!("variant {} has an empty binary", variant.name)));
            }
            if variant.sha256.len() != 64 || !variant.sha256.bytes().all(|b| b.is_ascii_hexdigit()) {
                return Err(ManifestError(format!(
                    "variant {} has an invalid sha256",
                    variant.name
                )));
            }
            if self.variants[..index].iter().any(|other| other.name == variant.name) {
                return Err(ManifestError(format!("duplicate variant name: {}", variant.name)));
            }
            if variant.default {
                defaults += 1;
                if !variant.cpu_features.is_empty() {
                    return Err(ManifestError(
                        "the default baseline variant must not require cpu features".to_owned(),
                    ));
                }
            }
        }
        if defaults != 1 {
            return Err(ManifestError(format!(
                "manifest must declare exactly one default variant (found {defaults})"
            )));
        }
        Ok(())
    }

    /// The declared baseline variant.
    pub fn baseline(&self) -> Option<&RuntimeVariant> {
        self.variants.iter().find(|variant| variant.default)
    }

    /// Selects a variant for `detected` features, honoring an optional override.
    pub fn select(
        &self,
        detected: CpuFeatureSet,
        override_env: Option<&OsStr>,
    ) -> Result<&RuntimeVariant, ManifestError> {
        if let Some(raw) = override_env {
            let raw = raw
                .to_str()
                .ok_or_else(|| ManifestError("cpu variant override is not valid UTF-8".to_owned()))?;
            let requested = raw.trim();
            if !requested.is_empty() {
                return self
                    .variants
                    .iter()
                    .find(|variant| variant.name == requested)
                    .ok_or_else(|| ManifestError(format!("unknown cpu variant override: {requested}")));
            }
        }
        let mut best = self.baseline().ok_or_else(|| ManifestError("missing default variant".to_owned()))?;
        for variant in &self.variants {
            if !detected.contains_all(variant.cpu_features) {
                continue;
            }
            if variant.cpu_features.len() > best.cpu_features.len() {
                best = variant;
            }
        }
        if !detected.contains_all(best.cpu_features) {
            return Err(ManifestError("no runtime variant matches the current cpu".to_owned()));
        }
        Ok(best)
    }

    /// Selects a variant using the process environment and detected features.
    pub fn select_current(&self) -> Result<&RuntimeVariant, ManifestError> {
        let requested = std::env::var_os(CPU_VARIANT_ENV);
        self.select(CpuFeatureSet::detect(), requested.as_deref())
    }
}

impl VariantBuilder {
    fn set(&mut self, key: &str, value: &str) -> Result<(), ManifestError> {
        match key {
            "name" => self.name = Some(value.to_owned()),
            "binary" => self.binary = Some(value.to_owned()),
            "cpu_features" => self.cpu_features = Some(value.to_owned()),
            "sha256" => self.sha256 = Some(value.to_ascii_lowercase()),
            "default" => {
                let parsed = match value.to_ascii_lowercase().as_str() {
                    "true" => true,
                    "false" => false,
                    _ => return Err(ManifestError(format!("invalid boolean: {value}"))),
                };
                self.default = Some(parsed);
            }
            _ => return Err(ManifestError(format!("unknown variant key: {key}"))),
        }
        Ok(())
    }

    fn finish(self) -> Result<RuntimeVariant, ManifestError> {
        let name = self.name.ok_or_else(|| ManifestError("variant is missing name".to_owned()))?;
        let binary = self.binary.ok_or_else(|| ManifestError("variant is missing binary".to_owned()))?;
        let sha256 = self.sha256.ok_or_else(|| ManifestError("variant is missing sha256".to_owned()))?;
        let default = self.default.ok_or_else(|| ManifestError("variant is missing default".to_owned()))?;
        let mut cpu_features = CpuFeatureSet::empty();
        if let Some(features) = self.cpu_features {
            for part in features.split(',').map(str::trim).filter(|part| !part.is_empty()) {
                let feature = CpuFeature::parse(part)?;
                if !cpu_features.insert(feature) {
                    return Err(ManifestError(format!("duplicate cpu feature: {part}")));
                }
            }
        }
        Ok(RuntimeVariant { name, binary, cpu_features, sha256, default })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn manifest_text() -> String {
        let sha = "a".repeat(64);
        format!(
            "version = 1\n\n[[variant]]\nname = baseline\nbinary = runtime.exe\ncpu_features =\nsha256 = {sha}\ndefault = true\n\n[[variant]]\nname = feature-tuned\nbinary = runtime-avx2.exe\ncpu_features = sse4_2,avx2\nsha256 = {sha}\ndefault = false\n"
        )
    }

    #[test]
    fn manifest_roundtrips_through_parse_and_render() {
        let manifest = ReleaseManifest::parse(&manifest_text()).unwrap();
        assert_eq!(manifest.version, 1);
        assert_eq!(manifest.variants.len(), 2);
        let rendered = manifest.render();
        let parsed = ReleaseManifest::parse(&rendered).unwrap();
        assert_eq!(parsed, manifest);
        let tuned = &parsed.variants[1];
        assert!(tuned.cpu_features.contains(CpuFeature::Sse42));
        assert!(tuned.cpu_features.contains(CpuFeature::Avx2));
        assert_eq!(tuned.cpu_features.len(), 2);
    }

    #[test]
    fn invalid_manifests_are_rejected() {
        let sha = "b".repeat(64);
        let cases = [
            format!("version = 1\n[[variant]]\nname = baseline\nbinary = a.exe\ncpu_features =\nsha256 = {sha}\ndefault = false\n"),
            format!("version = 1\n[[variant]]\nname = baseline\nbinary = a.exe\ncpu_features = avx2\nsha256 = {sha}\ndefault = true\n"),
            format!("version = 1\n[[variant]]\nname = baseline\nbinary = a.exe\ncpu_features =\nsha256 = abc\ndefault = true\n"),
            format!("version = 1\n[[variant]]\nname = baseline\nbinary = a.exe\ncpu_features = made_up\nsha256 = {sha}\ndefault = true\n"),
            format!("version = 1\n[[variant]]\nname = baseline\nbinary = a.exe\ncpu_features =\nsha256 = {sha}\ndefault = true\n[[variant]]\nname = baseline\nbinary = b.exe\ncpu_features =\nsha256 = {sha}\ndefault = false\n"),
            format!("version = 1\n[[variant]]\nname = a\nbinary = a.exe\ncpu_features =\nsha256 = {sha}\ndefault = true\n[[variant]]\nname = b\nbinary = b.exe\ncpu_features =\nsha256 = {sha}\ndefault = true\n"),
        ];
        for case in cases {
            assert!(ReleaseManifest::parse(&case).is_err(), "accepted invalid manifest:\n{case}");
        }
    }

    #[test]
    fn selection_prefers_the_best_supported_feature_variant() {
        let manifest = ReleaseManifest::parse(&manifest_text()).unwrap();
        let empty = CpuFeatureSet::empty();
        assert_eq!(manifest.select(empty, None).unwrap().name, "baseline");
        let avx2 = CpuFeatureSet::empty().with(CpuFeature::Sse42).with(CpuFeature::Avx2);
        assert_eq!(manifest.select(avx2, None).unwrap().name, "feature-tuned");
        let partial = CpuFeatureSet::empty().with(CpuFeature::Avx2);
        assert_eq!(manifest.select(partial, None).unwrap().name, "baseline");
    }

    #[test]
    fn override_selects_a_named_variant_and_rejects_unknown_names() {
        use std::ffi::OsStr;
        let manifest = ReleaseManifest::parse(&manifest_text()).unwrap();
        let selected = manifest
            .select(CpuFeatureSet::empty(), Some(OsStr::new("feature-tuned")))
            .unwrap();
        assert_eq!(selected.name, "feature-tuned");
        let selected = manifest
            .select(CpuFeatureSet::empty(), Some(OsStr::new("baseline")))
            .unwrap();
        assert_eq!(selected.name, "baseline");
        assert!(manifest.select(CpuFeatureSet::empty(), Some(OsStr::new("missing"))).is_err());
        assert_eq!(manifest.select(CpuFeatureSet::empty(), Some(OsStr::new(""))).unwrap().name, "baseline");
    }

    #[test]
    fn detected_features_are_a_valid_subset_of_the_schema() {
        let detected = CpuFeatureSet::detect();
        for feature in CpuFeature::ALL {
            if detected.contains(feature) {
                assert!(!feature.as_str().is_empty());
            }
        }
    }
}
