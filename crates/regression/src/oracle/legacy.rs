//! The `legacy-final` binary: run it, read its `raw_data/` export.
//!
//! Format: `legacy-final:crates/mapgen/src/export/raw_data.rs`.

// The oracle runs the legacy binary and reads its files, in tier 3 only.
#![allow(clippy::disallowed_methods, clippy::disallowed_types)]

use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::Value;

#[cfg(test)]
#[path = "legacy_tests.rs"]
mod tests;

/// A legacy world, rows from the north pole, pixel `i` = `y * width + x`.
pub struct LegacyWorld {
    pub width: usize,
    pub height: usize,
    /// Elevation in the legacy unit range (-1, 1).
    pub elevation: Vec<f32>,
    pub sea_level: f32,
    /// Land starts this far (elevation units) from the sea level.
    ///
    /// Source: `legacy-final:crates/mapgen/src/biome.rs:518`, the default
    /// of `look.rules.waterline` when `world.json` has none.
    pub waterline: f32,
    /// Every pixel is land (no ocean).
    ///
    /// Source: `legacy-final:crates/mapgen/src/biome.rs:519`, the default
    /// of `look.rules.dry` is false.
    pub dry: bool,
    /// Annual mean temperature, °C.
    pub temperature_c: Vec<f32>,
    /// The serde variant name of the legacy `Biome` of each pixel.
    pub biome_keys: Vec<String>,
}

/// Decode a grey PNG: 16-bit into `(width, height, samples)`, 8-bit likewise.
fn read_grey(path: &Path, bits: png::BitDepth) -> Result<(usize, usize, Vec<u16>), String> {
    let file = std::fs::File::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut reader = png::Decoder::new(std::io::BufReader::new(file))
        .read_info()
        .map_err(|e| format!("{}: {e}", path.display()))?;
    let mut buf = vec![0; reader.output_buffer_size().ok_or("png too large")?];
    let info = reader
        .next_frame(&mut buf)
        .map_err(|e| format!("{}: {e}", path.display()))?;
    if info.color_type != png::ColorType::Grayscale || info.bit_depth != bits {
        return Err(format!(
            "{}: expected {bits:?} grey, got {:?} {:?}",
            path.display(),
            info.color_type,
            info.bit_depth
        ));
    }
    let bytes = &buf[..info.buffer_size()];
    let samples = if bits == png::BitDepth::Sixteen {
        // Big-endian, as the PNG specification has it.
        bytes
            .as_chunks::<2>()
            .0
            .iter()
            .map(|b| u16::from_be_bytes(*b))
            .collect()
    } else {
        bytes.iter().map(|&b| u16::from(b)).collect()
    };
    Ok((info.width as usize, info.height as usize, samples))
}

fn layer(json: &Value, dir: &Path, name: &str) -> Result<(usize, usize, Vec<f32>), String> {
    let l = &json["layers"][name];
    let file = l["file"].as_str().ok_or(format!("layers.{name}.file"))?;
    let min = l["min"].as_f64().ok_or(format!("layers.{name}.min"))?;
    let max = l["max"].as_f64().ok_or(format!("layers.{name}.max"))?;
    let (w, h, px) = read_grey(&dir.join(file), png::BitDepth::Sixteen)?;
    let v = px
        .iter()
        .map(|&p| (min + f64::from(p) / 65535.0 * (max - min)) as f32)
        .collect();
    Ok((w, h, v))
}

/// Read the `raw_data/` directory of a legacy run (`world.json` and its PNGs).
pub fn read_raw_data(dir: &Path) -> Result<LegacyWorld, String> {
    let path = dir.join("world.json");
    let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    let json: Value = serde_json::from_str(&text).map_err(|e| format!("world.json: {e}"))?;
    let sea_level = json["sea_level"].as_f64().ok_or("world.json: sea_level")? as f32;
    let rules = &json["look"]["rules"];
    let waterline = rules["waterline"].as_f64().unwrap_or(-0.15) as f32;
    let dry = rules["dry"].as_bool().unwrap_or(false);
    let (width, height, elevation) = layer(&json, dir, "elevation")?;
    let (tw, th, temperature_c) = layer(&json, dir, "temperature")?;
    let (bw, bh, ids) = read_grey(&dir.join("biomes.png"), png::BitDepth::Eight)?;
    if (tw, th) != (width, height) || (bw, bh) != (width, height) {
        return Err("raw_data layers differ in size".into());
    }
    let keys: Vec<(u64, &str)> = json["biomes"]
        .as_array()
        .ok_or("world.json: biomes")?
        .iter()
        .filter_map(|b| Some((b["id"].as_u64()?, b["key"].as_str()?)))
        .collect();
    let biome_keys = ids
        .iter()
        .map(|&id| {
            keys.iter()
                .find(|(k, _)| *k == u64::from(id))
                .map(|(_, k)| (*k).to_owned())
                .ok_or(format!("biome id {id} not in world.json"))
        })
        .collect::<Result<_, _>>()?;
    Ok(LegacyWorld {
        width,
        height,
        elevation,
        sea_level,
        waterline,
        dry,
        temperature_c,
        biome_keys,
    })
}

/// Every `raw_data/world.json` under `dir`.
fn find_world_json(dir: &Path, found: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for e in entries.flatten() {
        let p = e.path();
        if p.is_dir() {
            find_world_json(&p, found);
        } else if p.file_name().is_some_and(|n| n == "world.json")
            && p.parent()
                .and_then(Path::file_name)
                .is_some_and(|n| n == "raw_data")
        {
            found.push(p);
        }
    }
}

/// Run the legacy binary on one planet and seed, into `out`.
///
/// `Ok(Some)`: exit 0 and the export reads. `Ok(None)`: a refusal (any
/// non-zero exit but 101). `Err`: a Rust panic (101) or an unreadable export.
pub fn run_legacy(
    bin: &Path,
    archetype: &str,
    seed: u32,
    out: &Path,
) -> Result<Option<LegacyWorld>, String> {
    let output = Command::new(bin)
        .args(["--planet", archetype, "--seed", &seed.to_string()])
        .args(["--width", "2048", "--height", "1024"])
        .args(["--no-svg", "--no-noise-maps", "--systems-dir"])
        .arg(out)
        .output()
        .map_err(|e| format!("{}: {e}", bin.display()))?;
    match output.status.code() {
        Some(0) => {}
        Some(101) => return Err(String::from_utf8_lossy(&output.stderr).into_owned()),
        _ => return Ok(None),
    }
    let mut found = Vec::new();
    find_world_json(out, &mut found);
    // Moons are exported too, at 512x256: keep the planet's 2048x1024.
    found.retain(|p| p.components().any(|c| c.as_os_str() == "2048x1024"));
    match found.as_slice() {
        [one] => read_raw_data(one.parent().ok_or("world.json has no parent")?).map(Some),
        n => Err(format!(
            "{archetype} seed {seed}: {} raw_data found",
            n.len()
        )),
    }
}
