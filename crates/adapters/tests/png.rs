use adapters::{BiomeStyle, Ramp, encode_png, ramp_for};
use timeline::{Code, Designation, EngineVersion, SystemNumber, WorldEngine};
use world::climate::{
    COLDEST, KOPPEN, MEAN, PRECIPITATION_DRIEST, PRECIPITATION_MEAN, PRECIPITATION_SUMMER_DRIEST,
    PRECIPITATION_SUMMER_MEAN, PRECIPITATION_SUMMER_WETTEST, PRECIPITATION_WETTEST,
    PRECIPITATION_WINTER_DRIEST, PRECIPITATION_WINTER_WETTEST, SEA_ICE, SUMMER, WARM_SEASON,
    WARMEST,
};
use world::relief::{HEIGHT, SEA};
use world::{Field, FieldId, Grid, Raster, Storage, Values, World};

fn world() -> World {
    let body = Designation::planet(SystemNumber::new(10_001).unwrap(), 1).unwrap();
    World::new(
        Grid::new(1),
        body,
        science::units::Gyr(0.0),
        EngineVersion(1),
        WorldEngine(1),
    )
}

fn continuous(values: Vec<f32>) -> Field {
    Field {
        values: Values::F32(values),
        categorical: false,
        storage: Storage::Exact,
    }
}

fn mask(values: Vec<u8>) -> Field {
    Field {
        values: Values::U8(values),
        categorical: true,
        storage: Storage::Exact,
    }
}

/// A world with a height field and, if given, a sea mask.
fn relief_world(sea: Option<Vec<u8>>) -> World {
    let mut w = world();
    let cells = w.grid().cell_count();
    w.insert(FieldId(Code::of(HEIGHT)), continuous(vec![-100.0; cells]))
        .unwrap();
    if let Some(sea) = sea {
        w.insert(FieldId(Code::of(SEA)), mask(sea)).unwrap();
    }
    w
}

#[test]
fn grey_ramp_maps_ends_and_middle() {
    let ramp = Ramp::grey(0.0, 1.0);
    assert_eq!(ramp.colour(0.0), [0, 0, 0]);
    assert_eq!(ramp.colour(1.0), [255, 255, 255]);
    assert_eq!(ramp.colour(0.5), [128, 128, 128]);
    assert_eq!(ramp.colour(-3.0), [0, 0, 0]);
    assert_eq!(ramp.colour(7.0), [255, 255, 255]);
    assert_eq!(ramp.colour(f32::NAN), [0, 0, 0]);
}

#[test]
fn a_png_decodes_to_its_size_and_colours() {
    let raster = Raster {
        width: 4,
        height: 2,
        values: vec![0.0, 0.25, 0.5, 0.75, 1.0, 1.0, 0.0, 0.0],
    };
    let bytes = encode_png(&raster, &Ramp::grey(0.0, 1.0));
    let mut reader = png::Decoder::new(std::io::Cursor::new(bytes))
        .read_info()
        .unwrap();
    let mut buf = vec![0; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut buf).unwrap();
    assert_eq!((info.width, info.height), (4, 2));
    assert_eq!(info.color_type, png::ColorType::Rgb);
    assert_eq!(info.bit_depth, png::BitDepth::Eight);
    assert_eq!(&buf[0..3], &[0, 0, 0]);
    assert_eq!(&buf[12..15], &[255, 255, 255]);
}

#[test]
fn the_dry_ramp_has_no_blue() {
    // A display choice (see `Ramp::dry`): no stop or blend is bluish.
    for step in 0..=72 {
        let v = -8000.0 + 250.0 * step as f32;
        let [r, g, b] = Ramp::dry().colour(v);
        assert!(b <= r && b <= g, "{v} m: {:?}", [r, g, b]);
    }
}

#[test]
fn a_world_with_sea_is_drawn_with_the_sea_ramp() {
    let mut sea = vec![0; 6];
    sea[0] = 1;
    let w = relief_world(Some(sea));
    let ramp = ramp_for(&w, &FieldId(Code::of(HEIGHT)), BiomeStyle::default());
    assert_ne!(Ramp::relief().colour(-100.0), Ramp::dry().colour(-100.0));
    for v in [-100.0, 500.0] {
        assert_eq!(ramp.colour(v), Ramp::relief().colour(v));
    }
}

#[test]
fn a_world_without_a_sea_cell_is_drawn_dry() {
    // A mask of zeros, and no mask at all.
    for w in [relief_world(Some(vec![0; 6])), relief_world(None)] {
        let ramp = ramp_for(&w, &FieldId(Code::of(HEIGHT)), BiomeStyle::default());
        for v in [-100.0, 500.0] {
            assert_eq!(ramp.colour(v), Ramp::dry().colour(v));
        }
    }
}

#[test]
fn the_sea_mask_has_its_own_ramp() {
    let w = relief_world(Some(vec![1, 0, 0, 0, 0, 0]));
    let ramp = ramp_for(&w, &FieldId(Code::of(SEA)), BiomeStyle::default());
    assert_eq!(ramp.colour(0.0), [166, 128, 88]);
    assert_eq!(ramp.colour(1.0), [44, 127, 184]);
}

/// A world whose coldest field spans `cold`, warmest `warm` and mean the
/// midpoint, one value per cell from the first to the last.
fn temperature_world(cold: (f32, f32), warm: (f32, f32)) -> World {
    let mut w = world();
    let cells = w.grid().cell_count();
    let span = |(a, b): (f32, f32)| -> Vec<f32> {
        (0..cells)
            .map(|k| a + (b - a) * k as f32 / (cells - 1) as f32)
            .collect()
    };
    let mid = ((cold.0 + warm.0) / 2.0, (cold.1 + warm.1) / 2.0);
    for (code, range) in [(COLDEST, cold), (MEAN, mid), (WARMEST, warm)] {
        w.insert(FieldId(Code::of(code)), continuous(span(range)))
            .unwrap();
    }
    w
}

/// The value of each stop of the temperature ramp of `w`'s mean field.
fn temperature_stops(w: &World) -> Vec<f32> {
    let ramp = ramp_for(w, &FieldId(Code::of(MEAN)), BiomeStyle::default());
    // The three fields of a body share one scale.
    for code in [WARMEST, COLDEST] {
        let other = ramp_for(w, &FieldId(Code::of(code)), BiomeStyle::default());
        assert_eq!(other.stops(), ramp.stops());
    }
    assert_eq!(ramp.stops().len(), Ramp::temperature().stops().len());
    ramp.stops().iter().map(|&(v, _)| v).collect()
}

fn close(got: &[f32], want: &[f32]) {
    assert_eq!(got.len(), want.len());
    for (g, w) in got.iter().zip(want) {
        assert!((g - w).abs() < 1e-3, "{got:?} against {want:?}");
    }
}

#[test]
fn a_body_inside_the_fixed_scale_keeps_the_fixed_ramp() {
    let w = temperature_world((200.0, 250.0), (280.0, 320.0));
    close(
        &temperature_stops(&w),
        &[180.0, 250.0, 273.15, 290.0, 310.0, 350.0],
    );
}

#[test]
fn a_body_spanning_freezing_keeps_white_at_freezing_and_stretches_the_overflowing_side() {
    // 822 K is the dry body of W3a's reference set (#839). 150 K to 822 K: the cold side stretches from 180 to 150 K, the hot
    // side from 350 to 822 K, each about 273.15 K.
    let w = temperature_world((150.0, 260.0), (300.0, 822.0));
    let cold = (273.15 - 150.0) / (273.15 - 180.0);
    let hot = (822.0 - 273.15) / (350.0 - 273.15);
    close(
        &temperature_stops(&w),
        &[
            273.15 + (180.0 - 273.15) * cold,
            273.15 + (250.0 - 273.15) * cold,
            273.15,
            273.15 + (290.0 - 273.15) * hot,
            273.15 + (310.0 - 273.15) * hot,
            822.0,
        ],
    );
    // Only the side that overflows stretches.
    let w = temperature_world((200.0, 250.0), (300.0, 822.0));
    let stops = temperature_stops(&w);
    close(&stops[..3], &[180.0, 250.0, 273.15]);
    assert!((stops[5] - 822.0).abs() < 1e-3);
}

#[test]
fn a_body_clear_of_freezing_spreads_the_ramp_over_its_range() {
    let w = temperature_world((700.0, 760.0), (800.0, 900.0));
    let spread = |s: f32| 700.0 + (s - 180.0) / (350.0 - 180.0) * 200.0;
    close(
        &temperature_stops(&w),
        &[180.0, 250.0, 273.15, 290.0, 310.0, 350.0].map(spread),
    );
    // The colours stay those of the fixed ramp.
    let ramp = ramp_for(&w, &FieldId(Code::of(MEAN)), BiomeStyle::default());
    assert_eq!(ramp.colour(700.0), Ramp::temperature().colour(180.0));
    assert_eq!(ramp.colour(900.0), Ramp::temperature().colour(350.0));
    let cold = temperature_world((40.0, 45.0), (50.0, 60.0));
    let stops = temperature_stops(&cold);
    assert!((stops[0] - 40.0).abs() < 1e-3 && (stops[5] - 60.0).abs() < 1e-3);
}

#[test]
fn the_temperature_ramp_of_a_uniform_or_empty_field_does_not_panic() {
    let w = temperature_world((500.0, 500.0), (500.0, 500.0));
    // The fixed ramp: a hot body stays red, not the first stop's blue.
    let ramp = ramp_for(&w, &FieldId(Code::of(MEAN)), BiomeStyle::default());
    assert_eq!(ramp.stops(), Ramp::temperature().stops());
    assert_eq!(ramp.colour(500.0), Ramp::temperature().colour(350.0));
    // No finite value: the fixed ramp.
    let mut w = world();
    let cells = w.grid().cell_count();
    w.insert(FieldId(Code::of(MEAN)), continuous(vec![f32::NAN; cells]))
        .unwrap();
    let ramp = ramp_for(&w, &FieldId(Code::of(MEAN)), BiomeStyle::default());
    assert_eq!(ramp.stops(), Ramp::temperature().stops());
}

#[test]
fn the_sea_ice_has_its_own_ramp() {
    let mut w = world();
    let cells = w.grid().cell_count();
    w.insert(FieldId(Code::of(SEA_ICE)), mask(vec![0; cells]))
        .unwrap();
    let ramp = ramp_for(&w, &FieldId(Code::of(SEA_ICE)), BiomeStyle::default());
    assert_eq!(ramp.colour(0.0), Ramp::sea_ice().colour(0.0));
    assert_eq!(ramp.colour(1.0), Ramp::sea_ice().colour(1.0));
    assert_ne!(ramp.colour(0.0), ramp.colour(1.0));
}

#[test]
fn a_ramp_over_non_finite_values_does_not_panic() {
    let mut w = world();
    let cells = w.grid().cell_count();
    let id = FieldId(Code::of("test.nan"));
    w.insert(id.clone(), continuous(vec![f32::NAN; cells]))
        .unwrap();
    let ramp = ramp_for(&w, &id, BiomeStyle::default());
    assert_eq!(ramp.colour(0.0), [0, 0, 0]);
    assert_eq!(ramp.colour(1.0), [255, 255, 255]);
    let mut mixed = vec![f32::NAN; cells];
    mixed[0] = -2.0;
    mixed[1] = 5.0;
    let other = FieldId(Code::of("test.mixed"));
    w.insert(other.clone(), continuous(mixed)).unwrap();
    let ramp = ramp_for(&w, &other, BiomeStyle::default());
    assert_eq!(ramp.colour(-2.0), [0, 0, 0]);
    assert_eq!(ramp.colour(5.0), [255, 255, 255]);
}

#[test]
fn precipitation_ramp_runs_dry_to_wet() {
    const DAY: f32 = 86_400.0;
    let ramp = Ramp::precipitation();
    // Definition: the colour stops and breakpoints below are the ramp's
    // own display choices (dry tan to deep blue over 0 to 25 mm/day),
    // pinned as a regression net, not measured values.
    // Dry tan at the first stop, deep blue at the last, clamped beyond.
    assert_eq!(ramp.colour(0.0), [222, 200, 150]);
    assert_eq!(ramp.colour(25.0 / DAY), [8, 29, 88]);
    assert_eq!(ramp.colour(100.0 / DAY), [8, 29, 88]);
    assert_eq!(ramp.colour(3.0 / DAY), [96, 170, 84]);
    let mut w = world();
    let cells = w.grid().cell_count();
    for code in [
        PRECIPITATION_MEAN,
        PRECIPITATION_WETTEST,
        PRECIPITATION_DRIEST,
    ] {
        w.insert(FieldId(Code::of(code)), continuous(vec![1e-5; cells]))
            .unwrap();
        let got = ramp_for(&w, &FieldId(Code::of(code)), BiomeStyle::default());
        // A fixed scale, not the field's own range: worlds compare.
        for mm in [0.0, 0.5, 3.0, 10.0, 25.0, 40.0] {
            assert_eq!(got.colour(mm / DAY), ramp.colour(mm / DAY), "{code}");
        }
    }
}

/// Source: Beck et al. (2023), `legend.txt` of `koppen_geiger_tif.zip`:
/// 1 Af (0 0 255), 15 Cfb (100 255 80), 30 EF (102 102 102).
#[test]
fn koppen_ramp_has_beck_colours() {
    let stops = Ramp::koppen().stops().to_vec();
    assert_eq!(stops.len(), 31);
    assert!(stops.iter().enumerate().all(|(k, s)| s.0 == k as f32));
    assert_eq!(stops[0], Ramp::sea_ice().stops()[0]);
    assert_eq!(stops[1].1, [0, 0, 255]);
    assert_eq!(stops[15].1, [100, 255, 80]);
    assert_eq!(stops[30].1, [102, 102, 102]);
}

#[test]
fn the_summer_halves_are_not_drawn_as_water() {
    // `climate.summer` covers the sea too: a half drawn in the sea's
    // colour would hide the coasts.
    let sea = Ramp::sea_ice().colour(0.0);
    let summer = Ramp::summer();
    assert_ne!(summer.colour(0.0), sea);
    assert_ne!(summer.colour(1.0), sea);
    assert_ne!(summer.colour(0.0), summer.colour(1.0));
}

#[test]
fn ramp_for_maps_the_seasonal_fields() {
    let mut w = world();
    let cells = w.grid().cell_count();
    let rain = Ramp::precipitation();
    for (code, expected) in [
        (KOPPEN, Ramp::koppen()),
        (SUMMER, Ramp::summer()),
        (WARM_SEASON, Ramp::warm_season()),
        (PRECIPITATION_SUMMER_MEAN, rain.clone()),
        (PRECIPITATION_SUMMER_DRIEST, rain.clone()),
        (PRECIPITATION_SUMMER_WETTEST, rain.clone()),
        (PRECIPITATION_WINTER_DRIEST, rain.clone()),
        (PRECIPITATION_WINTER_WETTEST, rain.clone()),
    ] {
        w.insert(FieldId(Code::of(code)), continuous(vec![1.0; cells]))
            .unwrap();
        let got = ramp_for(&w, &FieldId(Code::of(code)), BiomeStyle::default());
        assert_eq!(got.stops(), expected.stops(), "{code}");
    }
}

#[test]
fn the_material_ramp_has_a_stop_per_code() {
    let stops = Ramp::material().stops().to_vec();
    assert_eq!(stops.len(), 6);
    assert!(stops.iter().enumerate().all(|(k, s)| s.0 == k as f32));
    assert_eq!(stops[0].1, Ramp::sea_ice().colour(0.0));
}

#[test]
fn a_giants_ramps_tell_its_winds_and_its_bands_apart() {
    let bands = Ramp::band().stops().to_vec();
    assert!(bands.iter().enumerate().all(|(k, s)| s.0 == k as f32));
    assert_eq!(bands.len(), 3);
    // Its own colours, for the codes it has, once it has clouds: a
    // reflectance of 0.2140 is the middle grey of sRGB, 127.5 (IEC 61966-2-1).
    let mut giant = world();
    let cells = giant.grid().cell_count();
    let band = FieldId(Code::of(world::wind::BAND));
    let codes = Field {
        values: Values::U8(vec![2; cells]),
        categorical: true,
        storage: Storage::Exact,
    };
    giant.insert(band.clone(), codes).unwrap();
    let ramp = |w: &World, style| ramp_for(w, &band, style).stops().to_vec();
    assert_eq!(ramp(&giant, BiomeStyle::Realistic), bands);
    for (code, value) in [
        (world::cloud::RED, 1.0),
        (world::cloud::GREEN, 0.2140),
        (world::cloud::BLUE, 0.0),
    ] {
        let id = FieldId(Code::of(code));
        giant.insert(id, continuous(vec![value; cells])).unwrap();
    }
    let own = ramp(&giant, BiomeStyle::Realistic);
    assert_eq!(own.len(), 1);
    assert_eq!((own[0].0, own[0].1[0], own[0].1[2]), (2.0, 255, 0));
    assert!((127..=128).contains(&own[0].1[1]));
    assert_eq!(ramp(&giant, BiomeStyle::Schematic), bands);
    let clouds = Ramp::cloud().stops().to_vec();
    assert!(clouds.iter().enumerate().all(|(k, s)| s.0 == k as f32));
    assert_eq!(clouds.len(), 7);
    // Calm air stays white when the winds of one direction are stronger.
    let mut w = world();
    let mut wind = vec![0.0; w.grid().cell_count()];
    (wind[0], wind[1]) = (-400.0, 100.0);
    let zonal = FieldId(Code::of(world::wind::ZONAL));
    w.insert(zonal.clone(), continuous(wind)).unwrap();
    let ramp = ramp_for(&w, &zonal, BiomeStyle::default());
    assert_eq!(ramp.stops(), Ramp::zonal_wind(400.0).stops());
}

#[test]
fn the_liquid_ramp_has_a_stop_per_code() {
    let stops = Ramp::liquid().stops().to_vec();
    assert_eq!(stops.len(), 5);
    assert!(stops.iter().enumerate().all(|(k, s)| s.0 == k as f32));
    assert_eq!(stops[0].1, Ramp::sea_ice().colour(adapters::LAND));
}

#[test]
fn the_biome_ramps_have_a_stop_and_a_name_per_code() {
    for style in [BiomeStyle::Realistic, BiomeStyle::Schematic] {
        let stops = Ramp::biome(style).stops().to_vec();
        assert_eq!(stops.len(), world::surface::BIOMES.len());
        assert!(stops.iter().enumerate().all(|(k, s)| s.0 == k as f32));
    }
    // The English names are the codes' words.
    for b in world::surface::BIOMES {
        assert_eq!(adapters::biome_name(b), b.name().replace('-', " "));
    }
}

#[test]
fn the_snow_and_vegetation_ramps_draw_the_sea_apart() {
    let sea = Ramp::sea_ice().colour(0.0);
    for ramp in [Ramp::snow_season(0.0), Ramp::vegetation()] {
        assert_eq!(ramp.colour(adapters::SEA_PIXEL), sea);
        assert_ne!(ramp.colour(0.0), sea);
    }
    // A world with no snow still has a ramp: at least 1 day.
    assert_eq!(Ramp::snow_season(0.0).colour(1.0), [255, 255, 255]);
    assert_eq!(Ramp::snow_season(200.0).colour(200.0), [255, 255, 255]);
}

/// The distance between two colours, Euclidean in RGB.
fn rgb_distance(a: [u8; 3], b: [u8; 3]) -> f32 {
    (0..3)
        .map(|c| (f32::from(a[c]) - f32::from(b[c])).powi(2))
        .sum::<f32>()
        .sqrt()
}

/// Salt stands apart from every other material colour and every
/// schematic biome colour (#996: salt flats were taken for ice). 80 is a
/// display choice, about a third of a channel's range.
#[test]
fn salt_reads_apart_from_ice_and_the_rest() {
    const APART: f32 = 80.0;
    let salt_code = f32::from(world::surface::material_code(
        science::surface::Material::Salt,
    ));
    let flat_code = f32::from(world::surface::biome_code(science::biome::Biome::SaltFlat));
    let salt = Ramp::material().colour(salt_code);
    let material = Ramp::material().stops().to_vec();
    let biome = Ramp::biome(BiomeStyle::Schematic).stops().to_vec();
    // Every stop but salt's own and the salt flat's, by code, so a
    // colour equal to salt's elsewhere still fails.
    let others = material
        .iter()
        .filter(|s| s.0 != salt_code)
        .chain(biome.iter().filter(|s| s.0 != flat_code));
    for (code, colour) in others {
        let d = rgb_distance(salt, *colour);
        assert!(d >= APART, "salt is {d} from code {code}");
    }
}

/// The schematic biomes are for telling apart: every two at least 80
/// apart (#1083; savanna and continental forest were 34).
#[test]
fn every_two_schematic_biomes_read_apart() {
    let stops = Ramp::biome(BiomeStyle::Schematic).stops().to_vec();
    for (i, a) in stops.iter().enumerate() {
        for b in &stops[i + 1..] {
            let d = rgb_distance(a.1, b.1);
            assert!(d >= 80.0, "biomes {} and {} are {d} apart", a.0, b.0);
        }
    }
}

/// The realistic biomes look like the ground from orbit: no plant cover
/// is bluer than it is green (the Köppen legend drew savanna and the
/// continental forest blue, #1083), and the forests are darker than the
/// open formations.
#[test]
fn the_realistic_biomes_look_like_the_ground() {
    use science::biome::Biome::*;
    let ramp = Ramp::biome(BiomeStyle::Realistic);
    let rgb = |b: science::biome::Biome| ramp.colour(f32::from(world::surface::biome_code(b)));
    let light = |c: [u8; 3]| c.iter().map(|&v| u32::from(v)).sum::<u32>();
    let plants = [
        TropicalRainforest,
        Savanna,
        Steppe,
        MediterraneanScrub,
        SubtropicalForest,
        OceanicForest,
        ContinentalForest,
        Taiga,
        Tundra,
    ];
    for b in plants {
        let [_, g, blue] = rgb(b);
        assert!(blue < g, "{b:?} is bluer than green: {:?}", rgb(b));
    }
    let darkest_open = [Savanna, Steppe, Tundra, Desert]
        .map(|b| light(rgb(b)))
        .into_iter()
        .min();
    for b in [
        TropicalRainforest,
        SubtropicalForest,
        OceanicForest,
        ContinentalForest,
        Taiga,
    ] {
        assert!(Some(light(rgb(b))) < darkest_open, "{b:?}");
    }
}

#[test]
fn the_biome_field_takes_the_asked_style_realistic_by_default() {
    assert_eq!(BiomeStyle::default(), BiomeStyle::Realistic);
    let mut w = world();
    let cells = w.grid().cell_count();
    let id = FieldId(Code::of(world::surface::BIOME));
    w.insert(id.clone(), continuous(vec![1.0; cells])).unwrap();
    for style in [BiomeStyle::Realistic, BiomeStyle::Schematic] {
        assert_eq!(ramp_for(&w, &id, style).stops(), Ramp::biome(style).stops());
    }
}

/// Even in the realistic biomes, where two may look alike, the salt flat
/// is not read as the ice sheet (#996).
#[test]
fn the_realistic_salt_flat_is_not_ice() {
    use science::biome::Biome::{IceSheet, SaltFlat};
    let ramp = Ramp::biome(BiomeStyle::Realistic);
    let rgb = |b: science::biome::Biome| ramp.colour(f32::from(world::surface::biome_code(b)));
    let d = rgb_distance(rgb(SaltFlat), rgb(IceSheet));
    assert!(d >= 80.0, "{d}");
}
