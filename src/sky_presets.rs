//! Sky / dimension presets for the GPU renderer and Studio: built-in `nether` and `end`, plus
//! user presets stored as `<data_dir>/sky_presets/<name>.json`.
//! `overworld` resolves to `None`, which keeps the legacy renderer output byte-identical.
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

pub const BUILTIN_NAMES: [&str; 3] = ["overworld", "nether", "end"];
const MAX_PRESET_BYTES: u64 = 64 * 1024;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SkySun {
    pub enabled: bool,
    pub color: [f32; 3],
    /// Angular radius in radians (0.0..0.5).
    pub size: f32,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SkyMoon {
    pub enabled: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SkyFog {
    pub color: [f32; 3],
    /// Multiplier on the renderer fog (0.0..8.0, 1.0 = normal).
    pub density: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SkyPreset {
    pub version: u32,
    pub zenith: [f32; 3],
    pub horizon: [f32; 3],
    pub ground: [f32; 3],
    pub sun: SkySun,
    pub moon: SkyMoon,
    /// Star density 0..1.
    pub stars: f32,
    /// Cloud cover 0..1.
    pub clouds: f32,
    pub fog: SkyFog,
    /// Ambient light tint applied to blocks (RGB 0..1).
    pub ambient: [f32; 3],
    /// Ambient light intensity (0.0..3.0).
    pub light_scale: f32,
    /// Reserved for the panorama sky (phase 2).
    pub image: Option<String>,
}

impl Default for SkyPreset {
    fn default() -> Self {
        Self {
            version: 1,
            zenith: [0.28, 0.56, 0.92],
            horizon: [0.76, 0.87, 0.97],
            ground: [0.30, 0.34, 0.40],
            sun: SkySun::default(),
            moon: SkyMoon::default(),
            stars: 0.0,
            clouds: 0.0,
            fog: SkyFog::default(),
            ambient: [1.0, 1.0, 1.0],
            light_scale: 1.0,
            image: None,
        }
    }
}

impl Default for SkySun {
    fn default() -> Self {
        Self {
            enabled: true,
            color: [1.0, 0.97, 0.86],
            size: 0.04,
        }
    }
}

impl Default for SkyFog {
    fn default() -> Self {
        Self {
            color: [0.76, 0.87, 0.97],
            density: 1.0,
        }
    }
}

fn clean(v: f32, lo: f32, hi: f32, fallback: f32) -> f32 {
    if v.is_finite() { v.clamp(lo, hi) } else { fallback }
}

fn clean_rgb(c: [f32; 3]) -> [f32; 3] {
    c.map(|v| clean(v, 0.0, 1.0, 0.0))
}

impl SkyPreset {
    /// Clamp every value into the range the shader expects (NaN/inf become safe defaults).
    pub fn sanitized(mut self) -> Self {
        self.version = 1;
        self.zenith = clean_rgb(self.zenith);
        self.horizon = clean_rgb(self.horizon);
        self.ground = clean_rgb(self.ground);
        self.sun.color = clean_rgb(self.sun.color);
        self.sun.size = clean(self.sun.size, 0.0, 0.5, 0.04);
        self.stars = clean(self.stars, 0.0, 1.0, 0.0);
        self.clouds = clean(self.clouds, 0.0, 1.0, 0.0);
        self.fog.color = clean_rgb(self.fog.color);
        self.fog.density = clean(self.fog.density, 0.0, 8.0, 1.0);
        self.ambient = clean_rgb(self.ambient);
        self.light_scale = clean(self.light_scale, 0.0, 3.0, 1.0);
        self
    }
}

pub fn builtin(name: &str) -> Option<SkyPreset> {
    match name {
        "nether" => Some(SkyPreset {
            zenith: [0.10, 0.01, 0.01],
            horizon: [0.62, 0.17, 0.06],
            ground: [0.30, 0.05, 0.02],
            sun: SkySun {
                enabled: false,
                ..SkySun::default()
            },
            fog: SkyFog {
                color: [0.40, 0.08, 0.04],
                density: 3.0,
            },
            ambient: [1.0, 0.58, 0.42],
            light_scale: 0.95,
            ..SkyPreset::default()
        }),
        "end" => Some(SkyPreset {
            zenith: [0.05, 0.02, 0.10],
            horizon: [0.17, 0.09, 0.25],
            ground: [0.04, 0.02, 0.07],
            sun: SkySun {
                enabled: false,
                ..SkySun::default()
            },
            stars: 0.9,
            fog: SkyFog {
                color: [0.12, 0.06, 0.18],
                density: 1.6,
            },
            ambient: [0.80, 0.70, 1.0],
            light_scale: 0.95,
            ..SkyPreset::default()
        }),
        _ => None,
    }
}

/// Names must be `[a-z0-9_-]{1,40}`: this is the trust boundary that keeps paths inside `sky_presets/`.
pub fn validate_name(name: &str) -> Result<(), String> {
    let ok = !name.is_empty()
        && name.len() <= 40
        && name
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_' || b == b'-');
    if ok {
        Ok(())
    } else {
        Err(format!(
            "invalid sky preset name {name:?}: use 1-40 characters from [a-z0-9_-]"
        ))
    }
}

/// `<data_dir>/sky_presets`, derived from the exports dir (`<data_dir>/exports`).
pub fn dir_for(exports_dir: &Path) -> PathBuf {
    exports_dir
        .parent()
        .unwrap_or(exports_dir)
        .join("sky_presets")
}

fn file_for(dir: &Path, name: &str) -> Result<PathBuf, String> {
    validate_name(name)?;
    Ok(dir.join(format!("{name}.json")))
}

pub fn load(dir: &Path, name: &str) -> Result<SkyPreset, String> {
    if let Some(p) = builtin(name) {
        return Ok(p);
    }
    let path = file_for(dir, name)?;
    let meta = fs::metadata(&path).map_err(|_| format!("sky preset {name:?} not found"))?;
    if meta.len() > MAX_PRESET_BYTES {
        return Err(format!("sky preset {name:?} is too large"));
    }
    let text = fs::read_to_string(&path).map_err(|e| format!("cannot read sky preset: {e}"))?;
    let preset: SkyPreset =
        serde_json::from_str(&text).map_err(|e| format!("corrupt sky preset {name:?}: {e}"))?;
    Ok(preset.sanitized())
}

pub fn save(dir: &Path, name: &str, preset: &SkyPreset) -> Result<(), String> {
    if BUILTIN_NAMES.contains(&name) {
        return Err(format!("{name:?} is a built-in preset and cannot be overwritten"));
    }
    let path = file_for(dir, name)?;
    fs::create_dir_all(dir).map_err(|e| format!("cannot create sky_presets dir: {e}"))?;
    let json = serde_json::to_string_pretty(&preset.clone().sanitized())
        .map_err(|e| e.to_string())?;
    fs::write(&path, json).map_err(|e| format!("cannot write sky preset: {e}"))
}

pub fn delete(dir: &Path, name: &str) -> Result<(), String> {
    if BUILTIN_NAMES.contains(&name) {
        return Err(format!("{name:?} is a built-in preset and cannot be deleted"));
    }
    let path = file_for(dir, name)?;
    fs::remove_file(&path).map_err(|_| format!("sky preset {name:?} not found"))
}

/// Built-ins first, then user presets sorted by name. `overworld` has no preset body (`None`).
pub fn list(dir: &Path) -> Vec<(String, bool, Option<SkyPreset>)> {
    let mut out: Vec<(String, bool, Option<SkyPreset>)> = BUILTIN_NAMES
        .iter()
        .map(|n| (n.to_string(), true, builtin(n)))
        .collect();
    let mut user: Vec<String> = fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let p = e.path();
            if p.extension()? != "json" {
                return None;
            }
            let stem = p.file_stem()?.to_str()?.to_string();
            (validate_name(&stem).is_ok() && !BUILTIN_NAMES.contains(&stem.as_str())).then_some(stem)
        })
        .collect();
    user.sort();
    for n in user {
        if let Ok(p) = load(dir, &n) {
            out.push((n, false, Some(p)));
        }
    }
    out
}

/// Normalise a `dimension` value; unknown values are an error, never a silent overworld.
pub fn parse_dimension(dimension: &str) -> Result<&'static str, String> {
    match dimension.trim().to_ascii_lowercase().as_str() {
        "overworld" => Ok("overworld"),
        "nether" => Ok("nether"),
        "end" => Ok("end"),
        other => Err(format!(
            "unknown dimension {other:?}: expected overworld, nether or end"
        )),
    }
}

/// `sky_preset` wins over `dimension`; both absent (or `overworld`) means the legacy sky (`None`).
pub fn resolve(
    dir: &Path,
    dimension: Option<&str>,
    sky_preset: Option<&str>,
) -> Result<Option<SkyPreset>, String> {
    let dim = dimension.map(parse_dimension).transpose()?;
    match sky_preset.map(str::trim).filter(|s| !s.is_empty()) {
        Some("overworld") => Ok(None),
        Some(name) => load(dir, name).map(Some),
        None => Ok(dim.and_then(builtin)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("ouranix_sky_{tag}_{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        d
    }

    #[test]
    fn round_trip_and_list() {
        let dir = tmp("rt");
        let mut p = SkyPreset::default();
        p.zenith = [0.1, 0.2, 0.3];
        p.stars = 0.5;
        save(&dir, "my-sky_1", &p).unwrap();
        assert_eq!(load(&dir, "my-sky_1").unwrap(), p.clone().sanitized());
        let names: Vec<String> = list(&dir).into_iter().map(|x| x.0).collect();
        assert_eq!(names, ["overworld", "nether", "end", "my-sky_1"]);
        delete(&dir, "my-sky_1").unwrap();
        assert!(load(&dir, "my-sky_1").is_err());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn rejects_bad_names_and_writes_nothing_outside() {
        let dir = tmp("names");
        let long = "a".repeat(200);
        for bad in ["", "../evil", "a/b", "Upper", "x.json", long.as_str(), "..", "a b"] {
            assert!(save(&dir, bad, &SkyPreset::default()).is_err(), "{bad:?}");
            assert!(load(&dir, bad).is_err(), "{bad:?}");
            assert!(delete(&dir, bad).is_err(), "{bad:?}");
        }
        assert!(save(&dir, "nether", &SkyPreset::default()).is_err());
        assert!(!dir.exists() || fs::read_dir(&dir).unwrap().next().is_none());
        assert!(!dir.parent().unwrap().join("evil.json").exists());
    }

    #[test]
    fn sanitizes_nan_and_out_of_range() {
        let mut p = SkyPreset::default();
        p.zenith = [f32::NAN, -3.0, 9.0];
        p.fog.density = f32::INFINITY;
        p.light_scale = f32::NEG_INFINITY;
        p.stars = 5.0;
        let s = p.sanitized();
        assert_eq!(s.zenith, [0.0, 0.0, 1.0]);
        assert_eq!(s.fog.density, 1.0);
        assert_eq!(s.light_scale, 1.0);
        assert_eq!(s.stars, 1.0);
    }

    #[test]
    fn corrupt_file_is_an_error() {
        let dir = tmp("corrupt");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("bad.json"), "{ not json").unwrap();
        assert!(load(&dir, "bad").unwrap_err().contains("corrupt"));
        // NaN is not valid JSON, so a hand-edited file with out-of-range numbers is clamped instead.
        fs::write(dir.join("big.json"), r#"{"zenith":[5,-1,0.5],"stars":9}"#).unwrap();
        let p = load(&dir, "big").unwrap();
        assert_eq!((p.zenith, p.stars), ([1.0, 0.0, 0.5], 1.0));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn resolve_dimensions() {
        let dir = tmp("resolve");
        assert_eq!(resolve(&dir, None, None).unwrap(), None);
        assert_eq!(resolve(&dir, Some("overworld"), None).unwrap(), None);
        assert_eq!(resolve(&dir, Some("Nether"), None).unwrap(), builtin("nether"));
        assert_eq!(resolve(&dir, Some("end"), None).unwrap(), builtin("end"));
        assert_eq!(resolve(&dir, Some("nether"), Some("end")).unwrap(), builtin("end"));
        assert!(resolve(&dir, Some("aether"), None).is_err());
        assert!(resolve(&dir, None, Some("../x")).is_err());
        assert!(resolve(&dir, None, Some("missing")).is_err());
    }
}
