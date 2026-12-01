//! The SVG cross-section of a body's layers, on hand-built profiles
//! and in temporary directories only.

use std::fs;

use adapters::{CrossSectionError, cross_section_svg, write_cross_section};
use science::units::{Kilogram, Metre};
use tempfile::TempDir;
use timeline::fixtures::leaf;
use timeline::{
    Designation, InteriorProfile, Layer, Material, MatterState, RadialSamples, SystemNumber, Trace,
    Transport,
};

/// The drawn radius of the outermost layer, in px (the canvas is fixed).
const DRAWN: f64 = 240.0;

type Spec = (f64, Material, MatterState, Option<Transport>);

fn profile(layers: &[Spec]) -> InteriorProfile {
    let mut trace = Trace::new();
    let layers = layers
        .iter()
        .map(|&(km, material, state, transport)| Layer {
            outer_radius: leaf(&mut trace, "test.radius", Metre(km * 1000.0)),
            mass: leaf(&mut trace, "test.mass", Kilogram(1.0e23)),
            material: leaf(&mut trace, "test.material", material),
            state: leaf(&mut trace, "test.state", state),
            transport: transport.map(|t| leaf(&mut trace, "test.transport", t)),
            phase: None,
        })
        .collect();
    InteriorProfile {
        layers,
        samples: leaf(&mut trace, "test.samples", RadialSamples(Vec::new())),
    }
}

/// An Earth-like body with a 1 km steam layer on top.
fn earth_like() -> InteriorProfile {
    profile(&[
        (1221.0, Material::Iron, MatterState::Solid, None),
        (3480.0, Material::Iron, MatterState::Liquid, None),
        (6370.0, Material::Rock, MatterState::Solid, None),
        (6371.0, Material::Steam, MatterState::Gas, None),
    ])
}

fn sun_like() -> InteriorProfile {
    let radiative = Some(Transport::Radiative);
    let convective = Some(Transport::Convective);
    profile(&[
        (494_000.0, Material::Plasma, MatterState::Plasma, radiative),
        (696_000.0, Material::Plasma, MatterState::Plasma, convective),
    ])
}

fn planet() -> Designation {
    Designation::planet(SystemNumber::new(12_345).unwrap(), 0).unwrap()
}

fn star() -> Designation {
    Designation::star(SystemNumber::new(12_345).unwrap())
}

/// The radii of the layer half discs, in drawing order.
fn drawn_radii(svg: &str) -> Vec<f64> {
    svg.lines()
        .filter(|line| line.contains(r#"class="layer""#))
        .map(|line| {
            let arc = line.split(" A ").nth(1).expect("an arc");
            arc.split(' ').next().unwrap().parse().unwrap()
        })
        .collect()
}

fn position(svg: &str, needle: &str) -> usize {
    svg.find(needle)
        .unwrap_or_else(|| panic!("{needle:?} missing"))
}

#[test]
fn one_half_disc_per_layer_outermost_first_at_full_radius() {
    let svg = cross_section_svg(&planet(), &earth_like()).unwrap();
    assert!(svg.starts_with("<svg "), "{svg}");
    assert!(svg.trim_end().ends_with("</svg>"));
    let radii = drawn_radii(&svg);
    assert_eq!(radii.len(), 4);
    assert_eq!(radii[0], DRAWN);
    assert!(radii.windows(2).all(|w| w[0] > w[1]), "{radii:?}");
}

#[test]
fn thick_layers_are_drawn_to_scale() {
    let svg = cross_section_svg(&planet(), &earth_like()).unwrap();
    let radii = drawn_radii(&svg);
    // Outer core: 3480 / 6371 of the drawn radius.
    assert!(
        (radii[2] - DRAWN * 3480.0 / 6371.0).abs() < 0.01,
        "{radii:?}"
    );
}

#[test]
fn a_thin_layer_is_widened_to_two_pixels_with_a_note() {
    let svg = cross_section_svg(&planet(), &earth_like()).unwrap();
    let radii = drawn_radii(&svg);
    assert!((radii[0] - radii[1] - 2.0).abs() < 1e-9, "{radii:?}");
    assert!(svg.contains("drawn 2 px thick where there is room"));
}

#[test]
fn nothing_widened_means_no_note() {
    let svg = cross_section_svg(&star(), &sun_like()).unwrap();
    assert!(!svg.contains("drawn 2 px thick"));
}

#[test]
fn thin_layers_in_a_row_never_cross_the_centre() {
    let specs: Vec<Spec> = (1..=200)
        .map(|k| (f64::from(k), Material::Ice, MatterState::Solid, None))
        .chain([(100_000.0, Material::Water, MatterState::Liquid, None)])
        .collect();
    let svg = cross_section_svg(&planet(), &profile(&specs)).unwrap();
    let radii = drawn_radii(&svg);
    assert_eq!(radii[0], DRAWN);
    assert!(radii.iter().all(|&r| r >= 0.0), "{radii:?}");
}

#[test]
fn the_legend_lists_layers_outermost_first_with_their_numbers() {
    let svg = cross_section_svg(&planet(), &earth_like()).unwrap();
    let steam = position(&svg, ">Steam, gas<");
    let rock = position(&svg, ">Rock, solid<");
    let outer = position(&svg, ">Iron, liquid<");
    let inner = position(&svg, ">Iron, solid<");
    assert!(steam < rock && rock < outer && outer < inner);
    // The outer core: radii, thickness, share of the radius.
    assert!(svg.contains(">1,221–3,480 km<"), "{svg}");
    assert!(svg.contains(">2,259 km<"));
    assert!(svg.contains(">35.5 %<"));
    // The steam layer: 1 km, a share under a tenth of a percent.
    assert!(svg.contains(">1.0 km<"));
    assert!(svg.contains(">&lt; 0.1 %<"));
}

#[test]
fn the_title_names_the_body_and_its_radius() {
    let svg = cross_section_svg(&planet(), &earth_like()).unwrap();
    assert!(svg.contains("MGS 12345 b"), "{svg}");
    assert!(svg.contains("outer radius 6,371 km"));
}

#[test]
fn large_radii_are_grouped_by_thousands() {
    let svg = cross_section_svg(&star(), &sun_like()).unwrap();
    assert!(svg.contains(">494,000–696,000 km<"), "{svg}");
    assert!(svg.contains("outer radius 696,000 km"));
}

#[test]
fn star_zones_are_named_by_transport() {
    let svg = cross_section_svg(&star(), &sun_like()).unwrap();
    assert!(svg.contains(">Plasma, radiative zone<"), "{svg}");
    assert!(svg.contains(">Plasma, convective zone<"));
    assert!(svg.contains("MGS 12345 A"));
}

#[test]
fn an_empty_profile_fails() {
    let error = cross_section_svg(&planet(), &profile(&[])).unwrap_err();
    assert_eq!(error.to_string(), "adapters.cross-section.empty");
}

#[test]
fn radii_out_of_order_fail_with_the_contract_code() {
    let specs = [
        (3000.0, Material::Iron, MatterState::Solid, None),
        (2000.0, Material::Rock, MatterState::Solid, None),
    ];
    let error = cross_section_svg(&planet(), &profile(&specs)).unwrap_err();
    assert!(matches!(error, CrossSectionError::Invalid(_)), "{error}");
    assert_eq!(error.to_string(), "contract.layers-not-ordered");
}

#[test]
fn a_radius_not_above_the_centre_fails() {
    // A radius that is not a number is refused by the trace already.
    for km in [0.0, -1.0] {
        let specs = [(km, Material::Rock, MatterState::Solid, None)];
        let error = cross_section_svg(&planet(), &profile(&specs)).unwrap_err();
        assert!(matches!(error, CrossSectionError::Radius), "{km}: {error}");
        assert_eq!(error.to_string(), "adapters.cross-section.radius");
    }
}

#[test]
fn the_same_profile_gives_the_same_bytes() {
    let first = cross_section_svg(&planet(), &earth_like()).unwrap();
    let second = cross_section_svg(&planet(), &earth_like()).unwrap();
    assert_eq!(first, second);
}

#[test]
fn the_file_is_named_after_the_body_under_a_created_directory() {
    let dir = TempDir::new().unwrap();
    let out = dir.path().join("cuts").join("deep");
    let path = write_cross_section(&out, &planet(), &earth_like()).unwrap();
    assert_eq!(path, out.join("MGS-12345-b-interior.svg"));
    let written = fs::read_to_string(&path).unwrap();
    assert_eq!(
        written,
        cross_section_svg(&planet(), &earth_like()).unwrap()
    );
    assert_eq!(
        fs::read_dir(&out).unwrap().count(),
        1,
        "no staging file left"
    );
}

#[test]
fn an_unwritable_directory_fails_with_the_io_code() {
    let dir = TempDir::new().unwrap();
    let file = dir.path().join("a-file");
    fs::write(&file, b"x").unwrap();
    let error = write_cross_section(&file, &planet(), &earth_like()).unwrap_err();
    assert!(
        error.to_string().starts_with("adapters.cross-section.io: "),
        "{error}"
    );
}

#[test]
fn a_failing_profile_writes_nothing() {
    let dir = TempDir::new().unwrap();
    let out = dir.path().join("cuts");
    write_cross_section(&out, &planet(), &profile(&[])).unwrap_err();
    assert!(!out.exists());
}
