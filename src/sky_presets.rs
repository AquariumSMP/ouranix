//! Sky / dimension presets for the GPU renderer and Studio: built-in `nether` and `end`, plus
//! user presets stored as `<data_dir>/sky_presets/<name>.json`.
//! `overworld` resolves to `None`, which keeps the legacy renderer output byte-identical.
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

pub const BUILTIN_NAMES: [&str; 3] = ["overworld", "nether", "end"];
const MAX_PRESET_BYTES: u64 = 64 * 1024;
/// Panorama limits: upload at most 4096x2048 / 16 MiB, stored and rendered at most 2048x1024.
const IMG_MAX_UPLOAD_BYTES: usize = 16 * 1024 * 1024;
const IMG_MAX_UPLOAD_W: u32 = 4096;
const IMG_MAX_UPLOAD_H: u32 = 2048;
const IMG_MAX_W: u32 = 2048;
const IMG_MAX_H: u32 = 1024;
const IMG_MIN_W: u32 = 64;
const IMG_MIN_H: u32 = 32;

/// Decoded equirectangular panorama, RGBA8 packed little-endian like the texture atlas.
#[derive(PartialEq)]
pub struct SkyImage {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u32>,
}

impl std::fmt::Debug for SkyImage {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "SkyImage({}x{})", self.width, self.height)
    }
}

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
    /// Additional exponential haze in the preset's fog colour (0.0..1.0, 0 = none). Omitted from JSON when 0.
    #[serde(skip_serializing_if = "is_zero")]
    pub extra: f32,
}

fn is_zero(v: &f32) -> bool {
    *v == 0.0
}

/// Extra-fog slider (0..1) to an exp2 fog density in 1/blocks: transmittance = exp(-(k*d)^2), the same
/// formula as three.js `FogExp2`, so the Studio viewport and the raytracer share one constant.
/// 1.0 -> k = 0.04 (5% visibility at about 43 blocks), 0.3 -> 0.0036 (a light haze: ~10% fog at 100 blocks,
/// ~50% at 220). Calibrated once against doom_hub renders and the three.js viewport.
pub fn extra_fog_k(extra: f32) -> f32 {
    let e = clean(extra, 0.0, 1.0, 0.0);
    0.04 * e * e
}

/// Sanitise an `extra_fog` request value (NaN/inf -> 0, clamped to 0..1).
pub fn clean_extra_fog(v: f32) -> f32 {
    clean(v, 0.0, 1.0, 0.0)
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
    /// Panorama file name (`<preset>.png`) inside `sky_presets/img/`; replaces the gradient when set.
    pub image: Option<String>,
    /// Decoded `image`, filled by `resolve` for the renderer; never serialized.
    #[serde(skip)]
    pub image_data: Option<Arc<SkyImage>>,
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
            image_data: None,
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
            extra: 0.0,
        }
    }
}

/// Clamp into `lo..=hi` and round to 4 decimals (no `0.550000011920929` noise in saved presets).
fn clean(v: f32, lo: f32, hi: f32, fallback: f32) -> f32 {
    if v.is_finite() { (v.clamp(lo, hi) * 1e4).round() / 1e4 } else { fallback }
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
        self.fog.extra = clean_extra_fog(self.fog.extra);
        self.ambient = clean_rgb(self.ambient);
        self.light_scale = clean(self.light_scale, 0.0, 3.0, 1.0);
        if self.image.as_deref().is_some_and(|f| image_stem(f).is_none()) {
            self.image = None;
        }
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
                ..SkyFog::default()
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
                ..SkyFog::default()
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

/// Round every fractional number in a JSON tree to 4 decimals.
pub fn round_json(v: &mut serde_json::Value) {
    match v {
        serde_json::Value::Number(n) if !n.is_i64() && !n.is_u64() => {
            if let Some(f) = n.as_f64().filter(|f| f.is_finite()) {
                *v = serde_json::json!((f * 1e4).round() / 1e4);
            }
        }
        serde_json::Value::Array(a) => a.iter_mut().for_each(round_json),
        serde_json::Value::Object(o) => o.values_mut().for_each(round_json),
        _ => {}
    }
}

/// Sanitised preset as JSON with 4-decimal floats; used for the saved file and the REST list.
pub fn to_json(preset: &SkyPreset) -> serde_json::Value {
    let mut v = serde_json::to_value(preset.clone().sanitized()).unwrap_or_default();
    round_json(&mut v);
    v
}

pub fn save(dir: &Path, name: &str, preset: &SkyPreset) -> Result<(), String> {
    if BUILTIN_NAMES.contains(&name) {
        return Err(format!("{name:?} is a built-in preset and cannot be overwritten"));
    }
    let path = file_for(dir, name)?;
    fs::create_dir_all(dir).map_err(|e| format!("cannot create sky_presets dir: {e}"))?;
    let json = serde_json::to_string_pretty(&to_json(preset)).map_err(|e| e.to_string())?;
    fs::write(&path, json).map_err(|e| format!("cannot write sky preset: {e}"))
}

pub fn delete(dir: &Path, name: &str) -> Result<(), String> {
    if BUILTIN_NAMES.contains(&name) {
        return Err(format!("{name:?} is a built-in preset and cannot be deleted"));
    }
    let path = file_for(dir, name)?;
    fs::remove_file(&path).map_err(|_| format!("sky preset {name:?} not found"))?;
    let _ = fs::remove_file(dir.join("img").join(format!("{name}.png")));
    Ok(())
}

/// `Some(stem)` only for `<valid-name>.png`: the trust boundary for the stored panorama file name.
pub fn image_stem(file: &str) -> Option<&str> {
    let stem = file.strip_suffix(".png")?;
    validate_name(stem).ok()?;
    Some(stem)
}

/// Validate and store an uploaded panorama as `<dir>/img/<name>.png`; returns the stored file name.
/// Extension, size, magic bytes and dimensions are checked before any pixel allocation.
pub fn store_image(dir: &Path, name: &str, filename: &str, bytes: &[u8]) -> Result<String, String> {
    validate_name(name)?;
    if BUILTIN_NAMES.contains(&name) {
        return Err(format!("{name:?} is a built-in preset and cannot have an image"));
    }
    let ext = Path::new(filename)
        .extension()
        .and_then(|e| e.to_str())
        .map(str::to_ascii_lowercase)
        .unwrap_or_default();
    let magic_ok = match ext.as_str() {
        "png" => bytes.starts_with(&[0x89, b'P', b'N', b'G']),
        "jpg" | "jpeg" => bytes.starts_with(&[0xFF, 0xD8, 0xFF]),
        _ => return Err("sky image must be a .png, .jpg or .jpeg file".to_string()),
    };
    if bytes.len() > IMG_MAX_UPLOAD_BYTES {
        return Err(format!("sky image is larger than {} MiB", IMG_MAX_UPLOAD_BYTES >> 20));
    }
    if !magic_ok {
        return Err(format!("file content is not a valid .{ext} image"));
    }
    let img = crate::io_guard::decode_image_bounded(
        bytes,
        IMG_MAX_UPLOAD_W,
        IMG_MAX_UPLOAD_H,
        64 * 1024 * 1024,
    )?;
    if img.width() < IMG_MIN_W || img.height() < IMG_MIN_H {
        return Err(format!("sky image is too small (min {IMG_MIN_W}x{IMG_MIN_H}, equirectangular 2:1)"));
    }
    let img = if img.width() > IMG_MAX_W || img.height() > IMG_MAX_H {
        img.resize(IMG_MAX_W, IMG_MAX_H, image::imageops::FilterType::Triangle)
    } else {
        img
    };
    let out_dir = dir.join("img");
    fs::create_dir_all(&out_dir).map_err(|e| format!("cannot create sky image dir: {e}"))?;
    let file = format!("{name}.png");
    img.to_rgba8()
        .save(out_dir.join(&file))
        .map_err(|e| format!("cannot write sky image: {e}"))?;
    Ok(file)
}

/// Path of a stored panorama (for the Studio viewport), `None` for an invalid name or missing file.
pub fn image_path(dir: &Path, file: &str) -> Option<PathBuf> {
    image_stem(file)?;
    let p = dir.join("img").join(file);
    p.is_file().then_some(p)
}

/// Read a stored panorama and pack it for the GPU.
pub fn load_image(dir: &Path, file: &str) -> Result<SkyImage, String> {
    let path = image_path(dir, file).ok_or_else(|| format!("sky image {file:?} not found"))?;
    let bytes = fs::read(&path).map_err(|e| format!("cannot read sky image: {e}"))?;
    if bytes.len() > IMG_MAX_UPLOAD_BYTES {
        return Err(format!("sky image {file:?} is too large"));
    }
    let img = crate::io_guard::decode_image_bounded(&bytes, IMG_MAX_W, IMG_MAX_H, 32 * 1024 * 1024)?
        .to_rgba8();
    let pixels = img
        .pixels()
        .map(|p| u32::from_le_bytes(p.0))
        .collect();
    Ok(SkyImage { width: img.width(), height: img.height(), pixels })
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
        Some(name) => attach_image(dir, load(dir, name)?).map(Some),
        None => Ok(dim.and_then(builtin)),
    }
}

/// Decode the preset's panorama (if any) so the renderer can use it.
fn attach_image(dir: &Path, mut p: SkyPreset) -> Result<SkyPreset, String> {
    if let Some(f) = &p.image {
        p.image_data = Some(Arc::new(load_image(dir, f)?));
    }
    Ok(p)
}

/// Unsaved preset sent by the Studio panel: sanitised like a loaded one, panorama read from disk.
pub fn resolve_custom(dir: &Path, preset: SkyPreset) -> Result<SkyPreset, String> {
    attach_image(dir, preset.sanitized())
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

    fn png(w: u32, h: u32) -> Vec<u8> {
        let img = image::RgbaImage::from_pixel(w, h, image::Rgba([10, 200, 30, 255]));
        let mut out = std::io::Cursor::new(Vec::new());
        img.write_to(&mut out, image::ImageFormat::Png).unwrap();
        out.into_inner()
    }

    #[test]
    fn store_image_rejects_bad_uploads() {
        let dir = tmp("img_bad");
        let ok = png(128, 64);
        assert!(store_image(&dir, "sky", "pano.txt", &ok).is_err());
        assert!(store_image(&dir, "sky", "pano", &ok).is_err());
        // fake extension: text or a PNG renamed to .jpg is rejected before decoding
        assert!(store_image(&dir, "sky", "pano.png", b"just some text, not an image").is_err());
        assert!(store_image(&dir, "sky", "pano.jpg", &ok).is_err());
        // oversize file (size checked before decoding) and oversize dimensions
        let mut huge = vec![0u8; IMG_MAX_UPLOAD_BYTES + 1];
        huge[..4].copy_from_slice(&[0x89, b'P', b'N', b'G']);
        assert!(store_image(&dir, "sky", "pano.png", &huge).unwrap_err().contains("larger"));
        assert!(store_image(&dir, "sky", "pano.png", &png(5000, 64)).is_err());
        assert!(store_image(&dir, "sky", "pano.png", &png(16, 8)).unwrap_err().contains("too small"));
        // bad / built-in preset names
        assert!(store_image(&dir, "../evil", "pano.png", &ok).is_err());
        assert!(store_image(&dir, "nether", "pano.png", &ok).is_err());
        assert!(!dir.join("img").exists());
    }

    #[test]
    fn store_image_downscales_and_loads() {
        let dir = tmp("img_ok");
        assert_eq!(store_image(&dir, "sky", "Pano.PNG", &png(4096, 2048)).unwrap(), "sky.png");
        let img = load_image(&dir, "sky.png").unwrap();
        assert_eq!((img.width, img.height), (2048, 1024));
        assert_eq!(img.pixels.len(), 2048 * 1024);
        assert_eq!(img.pixels[0], u32::from_le_bytes([10, 200, 30, 255]));
        assert!(load_image(&dir, "../sky.png").is_err());
        assert!(load_image(&dir, "sky.jpg").is_err());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn preset_with_image_serializes_and_resolves() {
        let dir = tmp("img_preset");
        let file = store_image(&dir, "pano", "x.png", &png(128, 64)).unwrap();
        let mut p = SkyPreset::default();
        p.image = Some(file.clone());
        let json = serde_json::to_value(&p).unwrap();
        assert_eq!(json["image"], "pano.png");
        assert!(json.get("image_data").is_none());
        save(&dir, "pano", &p).unwrap();
        assert_eq!(load(&dir, "pano").unwrap().image.as_deref(), Some("pano.png"));
        let r = resolve(&dir, None, Some("pano")).unwrap().unwrap();
        let d = r.image_data.expect("resolve attaches decoded pixels");
        assert_eq!((d.width, d.height), (128, 64));
        // an image name that is not <valid-name>.png is dropped, never used as a path
        let mut bad = SkyPreset::default();
        bad.image = Some("../../etc/passwd".to_string());
        assert_eq!(bad.sanitized().image, None);
        // a preset whose image file vanished is a clean error
        fs::remove_file(dir.join("img").join("pano.png")).unwrap();
        assert!(resolve(&dir, None, Some("pano")).is_err());
        delete(&dir, "pano").unwrap();
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn extra_fog_is_optional_clamped_and_serialised_without_float_noise() {
        // Default: no `extra` key at all, so old preset files and new default presets are identical.
        assert!(to_json(&SkyPreset::default())["fog"].get("extra").is_none());
        let old: SkyPreset = serde_json::from_str(r#"{"fog":{"density":2.0}}"#).unwrap();
        assert_eq!(old.fog.extra, 0.0);
        // Out-of-range / non-finite values are clamped or zeroed.
        for (raw, want) in [(0.3, 0.3), (-1.0, 0.0), (9.0, 1.0), (f32::NAN, 0.0)] {
            assert_eq!(clean_extra_fog(raw), want);
        }
        assert_eq!((extra_fog_k(0.0), extra_fog_k(1.0), extra_fog_k(7.0)), (0.0, 0.04, 0.04));
        assert!(extra_fog_k(0.3) > 0.0035 && extra_fog_k(0.3) < 0.0037);
        // 4-decimal floats in JSON: no `0.550000011920929` noise, and the round trip is stable.
        let mut p = SkyPreset::default();
        p.zenith = [0.123456789, 0.55, 0.5];
        p.fog.extra = 0.3333333;
        let text = serde_json::to_string(&to_json(&p)).unwrap();
        assert!(text.contains("[0.1235,0.55,0.5]") && text.contains("\"extra\":0.3333"), "{text}");
        let dir = tmp("extra");
        save(&dir, "hazy", &p).unwrap();
        let file = fs::read_to_string(dir.join("hazy.json")).unwrap();
        assert!(!file.contains("0.55000") && !file.contains("0.12345"), "{file}");
        assert_eq!(load(&dir, "hazy").unwrap(), p.clone().sanitized());
        assert_eq!(load(&dir, "hazy").unwrap().fog.extra, 0.3333);
        let _ = fs::remove_dir_all(&dir);
    }
}
