//! The SVG cross-section of a body's layers, on hand-built profiles
//! and in temporary directories only.

use std::fs;

use adapters::{CrossSectionError, CrossSectionStyle, cross_section_svg, write_cross_section};
use catalogue::SystemId;
use science::units::Gyr;
use science::units::{Kilogram, Metre};
use tempfile::TempDir;
use timeline::fixtures::leaf;
use timeline::{
    Designation, InteriorProfile, Layer, LayerPhase, Material, MatterState, RadialSamples,
    SystemNumber, Trace, Transport,
};

/// The drawn radius of the outermost layer, in px (the canvas is fixed).
const DRAWN: f64 = 240.0;
/// The centre of the cut, in px.
const CENTRE: (f64, f64) = (40.0, 310.0);
/// The system of the written files.
fn system() -> SystemId {
    "0123456789abcdef".parse().unwrap()
}

/// The style of the tests that hold in every style.
const STYLE: CrossSectionStyle = CrossSectionStyle::Textured;
const STYLES: [CrossSectionStyle; 2] = [CrossSectionStyle::Textured, CrossSectionStyle::Schematic];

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

/// An icy body cut by phase, centre out: a liquid iron core, the lower
/// and upper mantle, then ices VII, VI, V, III and Ih in thin outer rings.
fn icy_rocky() -> InteriorProfile {
    let mut profile = profile(&[
        (2425.0, Material::Iron, MatterState::Liquid, None),
        (2626.0, Material::Rock, MatterState::Solid, None),
        (3034.0, Material::Rock, MatterState::Solid, None),
        (4682.0, Material::Ice, MatterState::Solid, None),
        (4969.0, Material::Ice, MatterState::Solid, None),
        (5026.0, Material::Ice, MatterState::Solid, None),
        (5057.0, Material::Ice, MatterState::Solid, None),
        (5117.0, Material::Ice, MatterState::Solid, None),
    ]);
    let phases = [
        LayerPhase::BridgmanitePericlase,
        LayerPhase::OlivinePyroxene,
        LayerPhase::IceVii,
        LayerPhase::IceVi,
        LayerPhase::IceV,
        LayerPhase::IceIii,
        LayerPhase::IceIh,
    ];
    let mut trace = Trace::new();
    for (layer, phase) in profile.layers[1..].iter_mut().zip(phases) {
        layer.phase = Some(leaf(&mut trace, "test.phase", phase));
    }
    profile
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

/// The number after `key` in `text` (`cx="` gives the circle's x).
fn number_after(text: &str, key: &str) -> f64 {
    let rest = &text[text
        .find(key)
        .unwrap_or_else(|| panic!("{key:?} in {text}"))
        + key.len()..];
    let end = rest
        .find(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-'))
        .unwrap_or(rest.len());
    rest[..end].parse().unwrap()
}

/// Each leader as (dot x, dot y, end x, end y), in drawing order.
fn leaders(svg: &str) -> Vec<(f64, f64, f64, f64)> {
    svg.lines()
        .filter(|line| line.contains(r#"class="leader""#))
        .map(|line| {
            let end = line.rsplit(" L ").next().unwrap();
            let mut xy = end.split(['"', ' ']).filter(|t| !t.is_empty());
            let ex = xy.next().unwrap().parse().unwrap();
            let ey = xy.next().unwrap().parse().unwrap();
            (
                number_after(line, r#"cx=""#),
                number_after(line, r#"cy=""#),
                ex,
                ey,
            )
        })
        .collect()
}

/// The top of each legend swatch, outermost first.
fn swatch_tops(svg: &str) -> Vec<f64> {
    svg.lines()
        .filter(|line| line.contains(r#"class="row""#))
        .map(|line| number_after(&line[line.find("<rect").unwrap()..], r#"y=""#))
        .collect()
}

fn distance_to_centre(x: f64, y: f64) -> f64 {
    (x - CENTRE.0).hypot(y - CENTRE.1)
}

fn position(svg: &str, needle: &str) -> usize {
    svg.find(needle)
        .unwrap_or_else(|| panic!("{needle:?} missing"))
}

#[test]
fn one_half_disc_per_layer_outermost_first_at_full_radius() {
    let svg = cross_section_svg(&planet(), &earth_like(), STYLE).unwrap();
    assert!(svg.starts_with("<svg "), "{svg}");
    assert!(svg.trim_end().ends_with("</svg>"));
    let radii = drawn_radii(&svg);
    assert_eq!(radii.len(), 4);
    assert_eq!(radii[0], DRAWN);
    assert!(radii.windows(2).all(|w| w[0] > w[1]), "{radii:?}");
}

#[test]
fn thick_layers_are_drawn_to_scale() {
    let svg = cross_section_svg(&planet(), &earth_like(), STYLE).unwrap();
    let radii = drawn_radii(&svg);
    // Outer core: 3480 / 6371 of the drawn radius.
    assert!(
        (radii[2] - DRAWN * 3480.0 / 6371.0).abs() < 0.01,
        "{radii:?}"
    );
}

#[test]
fn a_thin_layer_is_widened_to_two_pixels_with_a_note() {
    let svg = cross_section_svg(&planet(), &earth_like(), STYLE).unwrap();
    let radii = drawn_radii(&svg);
    assert!((radii[0] - radii[1] - 2.0).abs() < 1e-9, "{radii:?}");
    assert!(svg.contains("drawn 2 px thick where there is room"));
}

#[test]
fn nothing_widened_means_no_note() {
    let svg = cross_section_svg(&star(), &sun_like(), STYLE).unwrap();
    assert!(!svg.contains("drawn 2 px thick"));
}

#[test]
fn thin_layers_in_a_row_never_cross_the_centre() {
    let specs: Vec<Spec> = (1..=200)
        .map(|k| (f64::from(k), Material::Ice, MatterState::Solid, None))
        .chain([(100_000.0, Material::Water, MatterState::Liquid, None)])
        .collect();
    let svg = cross_section_svg(&planet(), &profile(&specs), STYLE).unwrap();
    let radii = drawn_radii(&svg);
    assert_eq!(radii[0], DRAWN);
    assert!(radii.iter().all(|&r| r >= 0.0), "{radii:?}");
}

#[test]
fn the_legend_lists_layers_outermost_first_with_their_numbers() {
    let svg = cross_section_svg(&planet(), &earth_like(), STYLE).unwrap();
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
    let svg = cross_section_svg(&planet(), &earth_like(), STYLE).unwrap();
    assert!(svg.contains("MGS 12345 b"), "{svg}");
    assert!(svg.contains("outer radius 6,371 km"));
}

#[test]
fn large_radii_are_grouped_by_thousands() {
    let svg = cross_section_svg(&star(), &sun_like(), STYLE).unwrap();
    assert!(svg.contains(">494,000–696,000 km<"), "{svg}");
    assert!(svg.contains("outer radius 696,000 km"));
}

#[test]
fn star_zones_are_named_by_transport() {
    let svg = cross_section_svg(&star(), &sun_like(), STYLE).unwrap();
    assert!(svg.contains(">Plasma, radiative zone<"), "{svg}");
    assert!(svg.contains(">Plasma, convective zone<"));
    assert!(svg.contains("MGS 12345 A"));
}

#[test]
fn an_empty_profile_fails() {
    let error = cross_section_svg(&planet(), &profile(&[]), STYLE).unwrap_err();
    assert_eq!(error.to_string(), "adapters.cross-section.empty");
}

#[test]
fn radii_out_of_order_fail_with_the_contract_code() {
    let specs = [
        (3000.0, Material::Iron, MatterState::Solid, None),
        (2000.0, Material::Rock, MatterState::Solid, None),
    ];
    let error = cross_section_svg(&planet(), &profile(&specs), STYLE).unwrap_err();
    assert!(matches!(error, CrossSectionError::Invalid(_)), "{error}");
    assert_eq!(error.to_string(), "contract.layers-not-ordered");
}

#[test]
fn a_radius_not_above_the_centre_fails() {
    // A radius that is not a number is refused by the trace already.
    for km in [0.0, -1.0] {
        let specs = [(km, Material::Rock, MatterState::Solid, None)];
        let error = cross_section_svg(&planet(), &profile(&specs), STYLE).unwrap_err();
        assert!(matches!(error, CrossSectionError::Radius), "{km}: {error}");
        assert_eq!(error.to_string(), "adapters.cross-section.radius");
    }
}

#[test]
fn the_same_profile_gives_the_same_bytes() {
    for style in STYLES {
        let first = cross_section_svg(&planet(), &earth_like(), style).unwrap();
        let second = cross_section_svg(&planet(), &earth_like(), style).unwrap();
        assert_eq!(first, second, "{style:?}");
    }
}

#[test]
fn one_leader_per_layer_from_its_ring_to_its_swatch() {
    for style in STYLES {
        let svg = cross_section_svg(&planet(), &earth_like(), style).unwrap();
        let leaders = leaders(&svg);
        let radii = drawn_radii(&svg);
        let tops = swatch_tops(&svg);
        assert_eq!(leaders.len(), radii.len(), "{style:?}");
        for (i, &(x, y, ex, ey)) in leaders.iter().enumerate() {
            let r = distance_to_centre(x, y);
            let inner = radii.get(i + 1).copied().unwrap_or(0.0);
            assert!(
                r > inner && r < radii[i],
                "{style:?} layer {i}: {r} not in {inner}..{}",
                radii[i]
            );
            assert_eq!(ex, 314.0);
            assert_eq!(ey, tops[i] + 8.0);
        }
    }
}

#[test]
fn a_single_layer_has_one_leader_from_half_its_radius() {
    let one = profile(&[(
        696_000.0,
        Material::Plasma,
        MatterState::Plasma,
        Some(Transport::Convective),
    )]);
    let svg = cross_section_svg(&star(), &one, CrossSectionStyle::Schematic).unwrap();
    let leaders = leaders(&svg);
    assert_eq!(leaders.len(), 1);
    let (x, y, ..) = leaders[0];
    assert!(
        (distance_to_centre(x, y) - DRAWN / 2.0).abs() < 0.01,
        "{leaders:?}"
    );
}

#[test]
fn leaders_never_cross() {
    let specs: Vec<Spec> = (0..12)
        .map(|k| {
            (
                5000.0 + 100.0 * f64::from(k),
                Material::Rock,
                MatterState::Solid,
                None,
            )
        })
        .collect();
    let svg = cross_section_svg(&planet(), &profile(&specs), STYLE).unwrap();
    let leaders = leaders(&svg);
    assert_eq!(leaders.len(), 12);
    assert!(leaders.iter().any(|&(.., ey)| ey > CENTRE.1), "{leaders:?}");
    let cross = |a: (f64, f64), b: (f64, f64), c: (f64, f64)| {
        (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0)
    };
    for (i, &(ax, ay, bx, by)) in leaders.iter().enumerate() {
        for &(cx, cy, dx, dy) in &leaders[i + 1..] {
            let (a, b, c, d) = ((ax, ay), (bx, by), (cx, cy), (dx, dy));
            let straddle = |p: f64, q: f64| p * q < 0.0;
            assert!(
                !(straddle(cross(a, b, c), cross(a, b, d))
                    && straddle(cross(c, d, a), cross(c, d, b))),
                "{a:?}-{b:?} crosses {c:?}-{d:?}"
            );
        }
    }
}

#[test]
fn the_schematic_style_has_no_defs_and_the_current_fills() {
    let svg = cross_section_svg(&planet(), &earth_like(), CrossSectionStyle::Schematic).unwrap();
    assert!(!svg.contains("<defs>"), "{svg}");
    assert!(
        svg.contains(r##"fill="#c8643c""##),
        "liquid iron, unchanged"
    );
}

#[test]
fn the_file_is_named_after_the_body_under_a_created_directory() {
    let dir = TempDir::new().unwrap();
    let out = dir.path().join("cuts").join("deep");
    let path = write_cross_section(&out, system(), &planet(), &earth_like(), STYLE, None).unwrap();
    assert_eq!(path, out.join("MGS-12345-b-01234567-interior.svg"));
    let written = fs::read_to_string(&path).unwrap();
    assert_eq!(
        written,
        cross_section_svg(&planet(), &earth_like(), STYLE).unwrap()
    );
    assert_eq!(
        fs::read_dir(&out).unwrap().count(),
        1,
        "no staging file left"
    );
    // A dated cut keeps the present's file.
    let dated = write_cross_section(
        &out,
        system(),
        &planet(),
        &earth_like(),
        STYLE,
        Some(Gyr(2.5)),
    )
    .unwrap();
    assert_eq!(
        dated,
        out.join(format!(
            "MGS-12345-b-01234567-interior-{:016x}.svg",
            2.5_f64.to_bits()
        ))
    );
    assert!(path.exists());
}

#[test]
fn an_unwritable_directory_fails_with_the_io_code() {
    let dir = TempDir::new().unwrap();
    let file = dir.path().join("a-file");
    fs::write(&file, b"x").unwrap();
    let error =
        write_cross_section(&file, system(), &planet(), &earth_like(), STYLE, None).unwrap_err();
    assert!(
        error.to_string().starts_with("adapters.cross-section.io: "),
        "{error}"
    );
}

#[test]
fn a_failing_profile_writes_nothing() {
    let dir = TempDir::new().unwrap();
    let out = dir.path().join("cuts");
    write_cross_section(&out, system(), &planet(), &profile(&[]), STYLE, None).unwrap_err();
    assert!(!out.exists());
}

#[test]
fn every_turbulence_has_a_fixed_seed() {
    let svg = cross_section_svg(&planet(), &icy_rocky(), CrossSectionStyle::Textured).unwrap();
    let turbulences: Vec<&str> = svg.split("<feTurbulence").skip(1).collect();
    assert!(turbulences.len() >= 3, "{svg}");
    for turbulence in turbulences {
        let element = &turbulence[..turbulence.find("/>").unwrap()];
        assert!(element.contains(r#" seed=""#), "{element}");
    }
}

#[test]
fn the_textured_legend_carries_the_texture() {
    let svg = cross_section_svg(&planet(), &icy_rocky(), CrossSectionStyle::Textured).unwrap();
    let row = svg
        .lines()
        .find(|line| line.contains(r#"class="row""#) && line.contains("bridgmanite"))
        .unwrap();
    assert!(row.contains("url(#grain-fine)"), "{row}");
    let row = svg
        .lines()
        .find(|line| line.contains(r#"class="row""#) && line.contains("Ice Ih"))
        .unwrap();
    assert!(row.contains("url(#lat-ih)"), "{row}");
}

#[test]
fn only_the_defs_in_use_are_written() {
    let rocky = cross_section_svg(&planet(), &earth_like(), CrossSectionStyle::Textured).unwrap();
    assert!(rocky.contains(r#"id="grain-coarse""#), "{rocky}");
    assert!(!rocky.contains(r#"id="lat-ih""#));
    assert!(!rocky.contains(r#"id="cells""#));
    let icy = cross_section_svg(&planet(), &icy_rocky(), CrossSectionStyle::Textured).unwrap();
    for lattice in ["lat-ih", "lat-iii", "lat-v", "lat-vi", "lat-vii"] {
        assert!(icy.contains(&format!(r#"id="{lattice}""#)), "{lattice}");
    }
}

#[test]
fn the_icy_body_keeps_the_layout_in_both_styles() {
    for style in STYLES {
        let svg = cross_section_svg(&planet(), &icy_rocky(), style).unwrap();
        assert_eq!(drawn_radii(&svg).len(), 8, "{style:?}");
        assert_eq!(swatch_tops(&svg).len(), 8, "{style:?}");
        assert_eq!(leaders(&svg).len(), 8, "{style:?}");
        assert!(svg.contains(">Ice VII, solid<"), "{style:?}");
    }
}
