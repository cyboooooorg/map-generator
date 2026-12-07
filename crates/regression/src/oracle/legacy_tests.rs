use super::*;
use std::fs;

fn write_png(path: &Path, depth: png::BitDepth, data: &[u8]) {
    let file = fs::File::create(path).unwrap();
    let mut enc = png::Encoder::new(file, 2, 1);
    enc.set_color(png::ColorType::Grayscale);
    enc.set_depth(depth);
    enc.write_header().unwrap().write_image_data(data).unwrap();
}

#[test]
fn reads_a_raw_data_directory() {
    let dir = tempfile::tempdir().unwrap();
    let d = dir.path();
    fs::write(
        d.join("world.json"),
        r#"{"sea_level":0.1,
            "layers":{
              "elevation":{"file":"elevation.png","encoding":"u16","min":-1.0,"max":1.0},
              "temperature":{"file":"temperature.png","encoding":"u16","min":-200.0,"max":600.0},
              "biomes":{"file":"biomes.png"}},
            "biomes":[{"id":0,"key":"DeepOcean"},{"id":5,"key":"Tundra"}]}"#,
    )
    .unwrap();
    let grey16 = [0, 0, 255, 255];
    write_png(&d.join("elevation.png"), png::BitDepth::Sixteen, &grey16);
    write_png(&d.join("temperature.png"), png::BitDepth::Sixteen, &grey16);
    write_png(&d.join("biomes.png"), png::BitDepth::Eight, &[0, 5]);

    let w = read_raw_data(d).unwrap();
    assert_eq!((w.width, w.height), (2, 1));
    assert_eq!(w.elevation, [-1.0, 1.0]);
    assert_eq!(w.temperature_c, [-200.0, 600.0]);
    assert_eq!(w.biome_ids, [0, 5]);
    assert_eq!(
        (w.biome_keys[0].as_str(), w.biome_keys[5].as_str()),
        ("DeepOcean", "Tundra")
    );
    assert_eq!(w.sea_level, 0.1);
    assert_eq!(w.temperature_range, (-200.0, 600.0));
    // -0.15: legacy-final crates/mapgen/src/biome.rs:518, the waterline default.
    assert_eq!((w.waterline, w.dry), (-0.15, false));
}

#[test]
fn reads_the_look_rules() {
    let dir = tempfile::tempdir().unwrap();
    let d = dir.path();
    fs::write(
        d.join("world.json"),
        r#"{"sea_level":0.0,"look":{"rules":{"waterline":-0.5,"dry":true}},
            "layers":{
              "elevation":{"file":"e.png","min":-1.0,"max":1.0},
              "temperature":{"file":"e.png","min":0.0,"max":1.0},
              "biomes":{"file":"biomes.png"}},
            "biomes":[{"id":0,"key":"Tundra"}]}"#,
    )
    .unwrap();
    write_png(&d.join("e.png"), png::BitDepth::Sixteen, &[0, 0, 0, 0]);
    write_png(&d.join("biomes.png"), png::BitDepth::Eight, &[0, 0]);
    let w = read_raw_data(d).unwrap();
    assert_eq!((w.waterline, w.dry), (-0.5, true));
}

#[test]
fn an_unreadable_directory_is_an_error() {
    let dir = tempfile::tempdir().unwrap();
    assert!(read_raw_data(dir.path()).is_err());
}

#[test]
fn the_focus_body_is_read_not_the_moon() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("mgs-1-1");
    for body in ["e", "moon"] {
        fs::create_dir_all(root.join(format!("bodies/{body}/sizes/2048x1024/raw_data"))).unwrap();
    }
    fs::write(
        root.join("system.json"),
        r#"{"focus":"e","bodies":["moon","e"]}"#,
    )
    .unwrap();
    let got = focus_raw_data(&root.join("system.json")).unwrap();
    assert_eq!(got, root.join("bodies/e/sizes/2048x1024/raw_data"));
}
