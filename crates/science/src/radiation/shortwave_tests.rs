//! Tests of the shortwave, ported from `legacy-final`'s
//! `planet/shortwave.rs` with their tolerances, and the check of the
//! light's paths over a changing ground.

use super::*;
use crate::constants::{SOLAR_EFFECTIVE_TEMPERATURE, STANDARD_GRAVITY};
use crate::radiation::albedo::CLOUD_ALBEDO;
use crate::radiation::clouds::cloud_cover;
use crate::radiation::column::{Profile, levels};
use crate::radiation::gases::PartialPressures;
use crate::radiation::ozone::{EARTH_OZONE_COLUMN, OZONE_LAYER_K, molecules_per_cm2};
use crate::radiation::rayleigh::rayleigh_depth_550;
use crate::radiation::starlight::{BANDS, SOLAR_METALLICITY, star_bands};
use crate::radiation::test_points::{EARTH_AIR, EARTH_GROUND_ALBEDO, EARTH_SURFACE_K};
use crate::surface::RELATIVE_HUMIDITY;
use crate::units::{Bar, DobsonUnit, Kelvin};
use crate::water::vapour_saturation_bar;

/// Definition: no Rayleigh scattering, so that the paths' check reads the
/// gases' absorption and the ground alone.
const NO_RAYLEIGH: f64 = 0.0;

/// Source: `crates/science/data/OPACITY.md`, Shortwave table: the table
/// runs from the star's band that holds 0.6 µm to 5 µm (2000 cm⁻¹).
const TABLE_FROM_M: f64 = 0.6e-6;

/// Source: `crates/science/data/OPACITY.md`, "Shortwave table": nine
/// g-points per bin.
const SHORTWAVE_G_POINTS: usize = 9;

/// Source: `crates/science/data/OPACITY.md`, "Shortwave table": the grid's
/// 15 pressures and 13 temperatures.
const SHORTWAVE_NODES: usize = 15 * 13;

/// Definition: a haze strength of the tests ([`Air::haze`]), a tenth of
/// Titan's: some 0.86 of optical depth at 531 nm over Titan's surface
/// pressure.
const TEST_HAZE: f64 = 0.1;

/// Definition: the asymmetry factors the layer tests take: Rayleigh's
/// none and a forward-peaked haze's once delta-scaled, `g / (1 + g)` of
/// about Titan's 0.8 (Tomasko & West 2009, Figs. 12.20 and 12.21), the
/// largest a layer of the shortwave meets ([`super::super::haze`]).
/// Unscaled, PIFM's `γ₃ = 1/2 − ¾ g μ₀` is negative past `g μ₀ = 2/3`.
const ASYMMETRIES: [f64; 2] = [0.0, 0.8 / 1.8];

#[test]
fn the_table_is_on_the_albedo_bands() {
    let table = &*SHORTWAVE;
    // The star's bands run from 0.2 µm (edge 0) to 5 µm (edge `BANDS`).
    let first = (0..BANDS)
        .find(|&b| band_edge_m(b + 1) > TABLE_FROM_M)
        .expect("a band holds 0.6 µm");
    assert_eq!(table.bins, BANDS - first);
    assert!((table.edges_cm[0] - 1e-2 / band_edge_m(BANDS)).abs() < 1e-6);
    assert!((table.edges_cm[table.bins] - 1e-2 / band_edge_m(first)).abs() < 1e-6);
    assert!(table.edges_cm[table.bins] > 1e-2 / TABLE_FROM_M);
    assert_eq!(table.sets, crate::radiation::ktable::SHORTWAVE_SETS);
    assert_eq!(table.pairs.len(), 2 * table.bins * table.pair_t_k.len());
    assert_eq!(table.g(), SHORTWAVE_G_POINTS);
    assert_eq!(
        table.ln_k.len(),
        table.sets * table.bins * SHORTWAVE_G_POINTS * SHORTWAVE_NODES
    );
    assert!((table.weights.iter().sum::<f64>() - 1.0).abs() < 1e-12);
}

/// The limits of PIFM's two-stream (the reference page, "The shortwave
/// half", "In words"; `γ₁ = 2 − ω (1.25 + 0.75 g)`, `γ₂ = ω (0.75 −
/// 0.75 g)`, ecRad's `calc_two_stream_gammas_sw`): a pure absorber
/// transmits `e^{-2 tau}` and reflects nothing, whatever `g`; a pure
/// scatterer (`omega` = 1, `γ₁ = γ₂ = 0.75 (1 − g)`, `lambda` = 0 in
/// Meador & Weaver 1980, eqs. 25 and 26) reflects `γ₂ tau / (1 + γ₂
/// tau)` and loses nothing, less the more forward it scatters. With
/// both, some of the light is lost, the solution is continuous as the
/// absorption vanishes, and a thick layer neither overflows nor
/// transmits.
#[test]
fn a_layer_absorbs_or_scatters_as_the_two_stream_limits_say() {
    for g in ASYMMETRIES {
        // Pure absorption: e^{-2 tau}, nothing reflected.
        let (r, t) = layer(0.7, 0.0, g);
        assert!(r.abs() < 1e-15, "{r}");
        assert!((t - (-2.0 * 0.7_f64).exp()).abs() < 1e-12, "{t}");
        // Pure scattering: γ₂ tau / (1 + γ₂ tau), and nothing lost.
        for tau in [1e-6, 0.1, 3.0, 300.0] {
            let (r, t) = layer(0.0, tau, g);
            let a = 0.75 * (1.0 - g) * tau;
            assert!((r - a / (1.0 + a)).abs() < 1e-12, "{g} {tau}: {r}");
            assert!((r + t - 1.0).abs() < 1e-12, "{g} {tau}: {r} {t}");
        }
        // Both: some of each lost, continuous as the absorption vanishes,
        // and a thick layer neither overflows nor transmits.
        let (r, t) = layer(0.05, 1.0, g);
        assert!(r + t < 1.0 && r > 0.0 && t > 0.0, "{r} {t}");
        let (r0, t0) = layer(1e-13, 1.0, g);
        let (r1, t1) = layer(0.0, 1.0, g);
        assert!((r0 - r1).abs() < 1e-9 && (t0 - t1).abs() < 1e-9);
        let (r, t) = layer(1e3, 1e3, g);
        assert!(r.is_finite() && t < 1e-300 && r < 1.0, "{r} {t}");
    }
    // A forward-peaked scatterer reflects less than Rayleigh's.
    assert!(layer(0.05, 1.0, ASYMMETRIES[1]).0 < layer(0.05, 1.0, 0.0).0);
}

/// Rayleigh's phase function (`g` = 0) gives PIFM's coefficients of
/// before the asymmetry factor came in, bit for bit, so that a hazeless
/// air's shortwave is unchanged by it (issue #750).
#[test]
fn rayleigh_keeps_the_coefficients_bit_for_bit() {
    for omega in [0.0, 1e-9, 0.3, 0.999, 1.0] {
        let (g1, g2) = pifm(omega, 0.0);
        assert_eq!(
            g1.to_bits(),
            (2.0 - PIFM_GAMMA1_SCATTERING * omega).to_bits()
        );
        assert_eq!(g2.to_bits(), (PIFM_GAMMA2 * omega).to_bits());
    }
}

/// [`layer_fast`] is [`layer`] in single precision, within 1e-6 of it
/// over the depths the shortwave paths meet.
#[test]
fn the_fast_layer_is_the_layer() {
    for g in ASYMMETRIES {
        for a in [0.0, 1e-7, 1e-4, 3e-3, 0.02, 0.5, 4.0, 80.0] {
            for sc in [0.0, 1e-6, 1e-3, 0.05, 1.0, 20.0] {
                let (r, t) = layer(a, sc, g);
                let (rf, tf) = layer_fast(a as f32, sc as f32, g as f32);
                assert!((f64::from(rf) - r).abs() < 1e-6, "{g} {a} {sc}: {rf} {r}");
                assert!((f64::from(tf) - t).abs() < 1e-6, "{g} {a} {sc}: {tf} {t}");
            }
        }
    }
}

/// The two-stream solution of a homogeneous layer is the adding of
/// its halves (the adding method of the two-stream, Meador & Weaver
/// 1980 eqs. 25 and 26 applied to each half and stacked).
#[test]
fn stacking_two_halves_gives_the_whole_layer() {
    for g in ASYMMETRIES {
        for (a, s) in [(0.0, 0.8), (0.3, 0.0), (0.2, 0.5), (2.0, 0.1)] {
            let (r, t) = layer(a, s, g);
            let (rh, th) = layer(0.5 * a, 0.5 * s, g);
            let stack = Stack::EMPTY.over(rh, th).over(rh, th);
            assert!((stack.down - r).abs() < 1e-12, "{g} {a} {s}");
            assert!((stack.up - r).abs() < 1e-12, "{g} {a} {s}");
            assert!((stack.through - t).abs() < 1e-12, "{g} {a} {s}");
        }
    }
}

/// The same for the beam: the adding of a layer's two halves under the
/// beam ([`Stack::over_beam`], then [`Stack::then`]) is the whole layer's
/// collimated solution, its diffuse pair and its three beam fractions
/// (the adding method carries the beam exactly, `adding_ica_sw` of
/// ecRad; `docs/science/radiative-transfer.md`, "The direct beam").
#[test]
fn stacking_two_halves_gives_the_whole_beam_layer() {
    for (g, mu0) in ASYMMETRIES
        .into_iter()
        .flat_map(|g| [INSOLATION_WEIGHTED_COS, 0.2, 1.0].map(|mu0| (g, mu0)))
    {
        for (a, s) in [(0.0, 0.8), (0.3, 0.0), (0.2, 0.5), (2.0, 0.1)] {
            let whole = beam_layer(a, s, g, mu0);
            let half = beam_layer(0.5 * a, 0.5 * s, g, mu0);
            let one = Stack::EMPTY.over_beam(half);
            for stack in [one.over_beam(half), one.then(one)] {
                let at = format!("{g} {mu0} {a} {s}: {stack:?} {whole:?}");
                assert!((stack.down - whole.ref_diff).abs() < 1e-9, "{at}");
                assert!((stack.up - whole.ref_diff).abs() < 1e-9, "{at}");
                assert!((stack.through - whole.trans_diff).abs() < 1e-9, "{at}");
                assert!((stack.ref_dir - whole.ref_dir).abs() < 1e-9, "{at}");
                assert!(
                    (stack.trans_dir_dir - whole.trans_dir_dir).abs() < 1e-9,
                    "{at}"
                );
                assert!(
                    (stack.trans_dir_diff - whole.trans_dir_diff).abs() < 1e-9,
                    "{at}"
                );
            }
        }
    }
}

/// Review Focus 3 of the plan: over a white ground, an air that absorbs
/// nothing (Rayleigh that only scatters, clouds up to a white deck that
/// lets nothing through; a haze, which lies in a column, has none to lie
/// in) sends all the light back: the albedo is 1 and the air absorbs
/// nothing, with no NaN where the bounces' denominators `1 − R·R_below`
/// reach zero.
#[test]
fn a_white_ground_under_a_conservative_air_reflects_everything() {
    let bands = [(1.0, 0.5), (0.3, 0.5)];
    for haze in [0.0, TEST_HAZE] {
        let paths = Paths::through(
            &Air {
                haze,
                rayleigh_550: 0.5,
                column: None,
            },
            &bands,
        );
        for cloud in [0.0, 0.5, 1.0] {
            let budget = paths.budget(1.0, cloud);
            assert!(
                (budget.albedo - 1.0).abs() < 1e-9,
                "{haze:?} {cloud}: {budget:?}"
            );
            assert!(budget.air.abs() < 1e-9, "{haze:?} {cloud}: {budget:?}");
        }
    }
}

/// The albedo is lit by the sunlit hemisphere's beams, whose mean is a
/// Bond albedo's diffuse light from every direction
/// (`docs/science/radiative-transfer.md`, "The direct beam", the light at
/// the top; Wiki study 59): over a black ground, a layer that only
/// scatters reflects the weighted mean of its beam reflectances `R_dir`
/// at [`HEMISPHERE_BEAMS`]' cosines, and, under one beam
/// ([`Paths::through_beam`]), that beam's `R_dir`.
#[test]
fn the_albedo_is_lit_by_the_hemispheres_beams() {
    for tau in [0.1, 1.0] {
        let air = Air {
            haze: 0.0,
            rayleigh_550: tau,
            column: None,
        };
        let hemisphere = Paths::through(&air, &[(1.0, 1.0)]).budget(0.0, 0.0);
        let mean: f64 = HEMISPHERE_BEAMS
            .iter()
            .map(|&(mu0, w)| w * beam_layer(0.0, tau, 0.0, mu0).ref_dir)
            .sum();
        assert!((hemisphere.albedo - mean).abs() < 1e-12, "{hemisphere:?}");
        // A layer that only scatters is solved at ecRad's floor `k` =
        // 1e-6 (`K_SQUARED_FLOOR`), not at `k` = 0: its beam fractions
        // lose 2.7e-12 at tau = 0.1 and 2.8e-11 at tau = 1 (the user's
        // choice of 1e-10, 2026-12-06).
        assert!(hemisphere.air.abs() < 1e-10, "{hemisphere:?}");
        let beam =
            Paths::through_beam(&air, INSOLATION_WEIGHTED_COS, &[(1.0, 1.0)]).budget(0.0, 0.0);
        let layer = beam_layer(0.0, tau, 0.0, INSOLATION_WEIGHTED_COS);
        assert!((beam.albedo - layer.ref_dir).abs() < 1e-12, "{beam:?}");
    }
}

/// The haze and the clouds are one reflectance and transmission pair
/// each, which says nothing of angles: the pair reflects the beam into
/// the diffuse stream at its `r` and passes it on as a beam at its `t`,
/// with nothing scattered into the downward diffuse stream
/// (`docs/science/radiative-transfer.md`, "The direct beam", the pairs
/// with no angle).
#[test]
fn a_pair_passes_the_beam_at_its_transmission() {
    let stack = Stack::EMPTY.over(0.3, 0.6);
    assert!((stack.ref_dir - 0.3).abs() < 1e-15, "{stack:?}");
    assert!((stack.trans_dir_dir - 0.6).abs() < 1e-15, "{stack:?}");
    assert_eq!(stack.trans_dir_diff, 0.0, "{stack:?}");
}

/// The pair is continuous as it vanishes: Earth's budget under a cloud
/// layer of reflectance 1e-9 is its clear sky's, so that the climate's
/// root finders meet no step as the cloud cover leaves zero.
#[test]
fn the_albedo_is_continuous_as_the_clouds_leave_zero() {
    let air = PartialPressures {
        h2o: RELATIVE_HUMIDITY * vapour_saturation_bar(EARTH_SURFACE_K),
        ..EARTH_AIR
    };
    let column = levels(
        &air,
        EARTH_SURFACE_K,
        STANDARD_GRAVITY.0,
        EARTH_OZONE_COLUMN,
        Profile::SHORTWAVE,
    )
    .expect("Earth's air makes a column");
    let paths = Paths::through(
        &Air {
            haze: 0.0,
            rayleigh_550: rayleigh_depth_550(&air, STANDARD_GRAVITY.0),
            column: Some(&column),
        },
        &star_bands(SOLAR_EFFECTIVE_TEMPERATURE.0, SOLAR_METALLICITY).bands,
    );
    let (clear, faint) = (
        paths.budget(EARTH_GROUND_ALBEDO, 0.0),
        paths.budget(EARTH_GROUND_ALBEDO, 1e-9),
    );
    assert!(
        (faint.albedo - clear.albedo).abs() < 1e-6,
        "{clear:?} {faint:?}"
    );
    assert!((faint.air - clear.air).abs() < 1e-6, "{clear:?} {faint:?}");
}

/// The ozone the pieces hold is the air's whole column (Earth's 300 DU,
/// [`EARTH_OZONE_COLUMN`]): each piece holds the mean of its two levels'
/// ozone per unit `ln p` times its span, and the top piece the rest, the
/// ozone above the top level (as it holds the air's mass above it).
#[test]
fn the_ozone_in_the_layers_is_the_column() {
    let air = PartialPressures {
        h2o: RELATIVE_HUMIDITY * vapour_saturation_bar(EARTH_SURFACE_K),
        ..EARTH_AIR
    };
    let ozone = EARTH_OZONE_COLUMN;
    let column = levels(
        &air,
        EARTH_SURFACE_K,
        STANDARD_GRAVITY.0,
        ozone,
        Profile::SHORTWAVE,
    )
    .expect("Earth's air makes a column");
    let (pieces, _) = pieces(&column);
    let columns = ozone_columns(&column, &pieces).pieces;
    assert!(columns.iter().all(|c| *c >= 0.0), "{columns:?}");
    let whole = molecules_per_cm2(ozone);
    let sum: f64 = columns.iter().sum();
    assert!((sum / whole - 1.0).abs() < 1e-6, "{sum} against {whole}");
}

/// Definition: a cross-section, cm² per molecule, the same at every
/// level, for [`ozone_lines_take_the_ozone_above_the_top`]: a test value,
/// not data (any positive value gives the same shares).
const TEST_CROSS_SECTION_CM2: f64 = 1e-21;

/// Ozone's lines, integrated between the levels ([`piece_depth_fast`]),
/// take the column the cross-sections take ([`OzoneColumns::hold`]): the
/// top piece gains the ozone above the top level times the top level's
/// cross-section (on Earth's shortwave column, which stops at 1 % of the
/// surface pressure, the ozone above holds a large share of the column),
/// and the pieces then hold the whole column at the levels' cross-section.
#[test]
fn ozone_lines_take_the_ozone_above_the_top() {
    let air = PartialPressures {
        h2o: RELATIVE_HUMIDITY * vapour_saturation_bar(EARTH_SURFACE_K),
        ..EARTH_AIR
    };
    let column = levels(
        &air,
        EARTH_SURFACE_K,
        STANDARD_GRAVITY.0,
        EARTH_OZONE_COLUMN,
        Profile::SHORTWAVE,
    )
    .expect("Earth's air makes a column");
    let (pieces, _) = pieces(&column);
    let ozone = ozone_columns(&column, &pieces);
    let sigma = TEST_CROSS_SECTION_CM2;
    let rate: Vec<f32> = column
        .levels
        .iter()
        .map(|level| (level.molecules_per_ln_p(level.ozone_bar) / CM2_PER_M2 * sigma) as f32)
        .collect();
    let mut depths: Vec<f64> = pieces
        .iter()
        .map(|p| piece_depth_fast(p, rate[p.lower], rate[p.lower + 1]))
        .collect();
    let between: f64 = depths.iter().sum();
    ozone.hold(&mut depths, *rate.last().expect("a top level"));
    let held: f64 = depths.iter().sum();
    let whole = molecules_per_cm2(EARTH_OZONE_COLUMN);
    let laid: f64 = pieces
        .iter()
        .map(|p| 0.5 * f64::from(rate[p.lower] + rate[p.lower + 1]) * p.span)
        .sum::<f64>()
        / sigma;
    let above = whole - laid;
    assert!(above > 0.1 * whole, "{above} of {whole}");
    assert!(
        ((held - between) / (sigma * above) - 1.0).abs() < 1e-5,
        "{held} - {between} against {}",
        sigma * above
    );
    assert!((held / (sigma * whole) - 1.0).abs() < 0.05, "{held}");
}

/// When the air's column ([`Levels::ozone_cm2`]) is less than what its
/// levels lay in the pieces (the trapezoid's error, or a caller's own
/// column), every piece is scaled down by the same share rather than the
/// top piece emptied: the pieces still hold the whole column, laid out
/// as the levels lay it.
#[test]
fn a_thinner_column_scales_the_pieces_down() {
    let air = PartialPressures {
        h2o: RELATIVE_HUMIDITY * vapour_saturation_bar(EARTH_SURFACE_K),
        ..EARTH_AIR
    };
    let mut column = levels(
        &air,
        EARTH_SURFACE_K,
        STANDARD_GRAVITY.0,
        EARTH_OZONE_COLUMN,
        Profile::SHORTWAVE,
    )
    .expect("Earth's air makes a column");
    let (pieces, _) = pieces(&column);
    // What the levels lay in each piece: the mean of its two levels'
    // ozone per unit ln p times its span.
    let per_ln_p: Vec<f64> = column
        .levels
        .iter()
        .map(|level| level.molecules_per_ln_p(level.ozone_bar) / CM2_PER_M2)
        .collect();
    let laid: Vec<f64> = pieces
        .iter()
        .map(|p| 0.5 * (per_ln_p[p.lower] + per_ln_p[p.lower + 1]) * p.span)
        .collect();
    let in_levels: f64 = laid.iter().sum();
    for share in [0.5, 0.0] {
        column.ozone_cm2 = share * in_levels;
        let columns = ozone_columns(&column, &pieces).pieces;
        for (c, l) in columns.iter().zip(&laid) {
            assert!(
                (c - share * l).abs() <= 1e-12 * l,
                "{share}: {c} against {l}"
            );
        }
    }
}

/// [`piece_depth_fast`] is [`piece_depth`] in single precision, within
/// 1e-5 of it (the legacy tolerance), over whole and cut pieces and over
/// rates that grow, stay, start at zero or fall by nine decades.
#[test]
fn the_fast_depth_is_the_depth() {
    for (from, to) in [(0.0, 1.0), (0.0, 0.4), (0.4, 1.0)] {
        let piece = Piece {
            lower: 0,
            from,
            to,
            span: 0.7 * (to - from),
            mass: 0.0,
        };
        for (a, b) in [(1.0, 0.3), (2e-3, 2e-3), (0.0, 0.5), (5.0, 1e-9)] {
            let exact = piece_depth(&piece, a, b);
            let fast = piece_depth_fast(&piece, a as f32, b as f32);
            assert!(
                (fast - exact).abs() <= 1e-5 * exact + 1e-12,
                "{a} {b}: {fast} {exact}"
            );
        }
    }
}

/// The paths of an air do not depend on the ground or the clouds under
/// it: one [`Paths`] of Earth's air at 77 % humidity gives every budget.
/// Over a white ground the ground absorbs nothing, so the light is either
/// reflected or absorbed by the air (`albedo + air = 1`, an identity of
/// the adding method); the albedo grows with the ground's and with the
/// clouds' reflectance, and the air absorbs a share of the light, with
/// or without Rayleigh scattering, with or without its ozone.
#[test]
fn paths_do_not_depend_on_the_ground() {
    let air = PartialPressures {
        h2o: RELATIVE_HUMIDITY * vapour_saturation_bar(EARTH_SURFACE_K),
        ..EARTH_AIR
    };
    let column = |ozone| {
        levels(
            &air,
            EARTH_SURFACE_K,
            STANDARD_GRAVITY.0,
            ozone,
            Profile::SHORTWAVE,
        )
        .expect("Earth's air makes a column")
    };
    let bands = star_bands(SOLAR_EFFECTIVE_TEMPERATURE.0, SOLAR_METALLICITY).bands;
    let none = DobsonUnit(0.0);
    let cases = [
        (NO_RAYLEIGH, none),
        (rayleigh_depth_550(&air, STANDARD_GRAVITY.0), none),
        (
            rayleigh_depth_550(&air, STANDARD_GRAVITY.0),
            EARTH_OZONE_COLUMN,
        ),
    ];
    for (rayleigh_550, ozone) in cases {
        let column = column(ozone);
        let paths = Paths::through(
            &Air {
                haze: 0.0,
                rayleigh_550,
                column: Some(&column),
            },
            &bands,
        );
        for cloud in [0.0, 0.5] {
            let mut last = f64::NEG_INFINITY;
            for ground in [0.0, EARTH_GROUND_ALBEDO, 1.0] {
                let budget = paths.budget(ground, cloud);
                assert!(
                    budget.albedo > last,
                    "{rayleigh_550} {cloud} {ground}: {budget:?}"
                );
                assert!(
                    budget.air > 0.0 && budget.air < 1.0,
                    "{rayleigh_550} {cloud} {ground}: {budget:?}"
                );
                last = budget.albedo;
            }
            let white = paths.budget(1.0, cloud);
            assert!(
                (white.albedo + white.air - 1.0).abs() < 1e-12,
                "{rayleigh_550} {cloud}: {white:?}"
            );
        }
        for ground in [0.0, EARTH_GROUND_ALBEDO, 1.0] {
            let (clear, cloudy) = (paths.budget(ground, 0.0), paths.budget(ground, 0.5));
            assert!(
                cloudy.albedo > clear.albedo,
                "{rayleigh_550} {ground}: {clear:?} {cloudy:?}"
            );
        }
    }
}

/// The vertical scattering depth that, with `absorption` = `tau` − it,
/// gives the beam layer `k μ₀ = target` at `μ₀` = 2/3. Under PIFM's
/// closure ([`pifm`]) `k² = 2 (1 − ω)(γ₁ + γ₂) = (1 − ω)(4 − ω)`
/// (Meador & Weaver 1980, eq. 18), so `ω = (5 − √(9 + 4k²)) / 2`.
fn depths_at_k_mu0(tau: f64, target: f64) -> (f64, f64) {
    let k = target / INSOLATION_WEIGHTED_COS;
    let omega = (5.0 - (9.0 + 4.0 * k * k).sqrt()) / 2.0;
    let absorption = tau * (1.0 - omega);
    (absorption, tau - absorption)
}

/// Under a beam, the diffuse reflectance and transmission of a layer are
/// still [`layer`]'s (Meador & Weaver 1980, eqs. 25 and 26: they do not
/// depend on the beam).
#[test]
fn the_beam_layer_keeps_the_diffuse_layer() {
    for g in ASYMMETRIES {
        for (a, s) in [(0.01, 0.1), (1.0, 1.0), (5.0, 0.2)] {
            let beam = beam_layer(a, s, g, INSOLATION_WEIGHTED_COS);
            let (r, t) = layer(a, s, g);
            assert!((beam.ref_diff - r).abs() < 1e-12, "{g} {a} {s}: {beam:?}");
            assert!((beam.trans_diff - t).abs() < 1e-12, "{g} {a} {s}: {beam:?}");
        }
    }
}

/// A pure absorber (`ω` = 0) scatters none of the beam and transmits it
/// as Beer's law says, `e^{−τ/μ₀}` (the reference page, "The direct
/// beam", its limits).
#[test]
fn a_pure_absorber_transmits_the_beam_as_beer_says() {
    for (tau, mu0) in [(0.01, 2.0 / 3.0), (0.7, 2.0 / 3.0), (3.0, 0.3), (0.5, 1.0)] {
        let beam = beam_layer(tau, 0.0, ASYMMETRIES[1], mu0);
        assert!(
            (beam.trans_dir_dir - (-tau / mu0).exp()).abs() < 1e-12,
            "{tau} {mu0}: {beam:?}"
        );
        assert_eq!(beam.ref_dir, 0.0, "{tau} {mu0}: {beam:?}");
        assert_eq!(beam.trans_dir_diff, 0.0, "{tau} {mu0}: {beam:?}");
    }
}

/// A layer that only scatters (`ω` = 1) loses none of the beam, whatever
/// its asymmetry factor:
/// `R_dir + T_dir,diff + e^{−τ/μ₀} = 1` (the reference page, "The direct
/// beam", its limits).
#[test]
fn a_conservative_layer_loses_no_beam() {
    for scattering in [0.01, 1.0, 30.0] {
        for mu0 in [INSOLATION_WEIGHTED_COS, 0.2, 1.0] {
            for g in ASYMMETRIES {
                let beam = beam_layer(0.0, scattering, g, mu0);
                let sum = beam.ref_dir + beam.trans_dir_dir + beam.trans_dir_diff;
                assert!((sum - 1.0).abs() < 1e-9, "{scattering} {mu0} {g}: {beam:?}");
            }
        }
    }
}

/// Both fractions of the beam are 0/0 where `k μ₀ = 1` (the reference
/// page, "The direct beam", its singularity): on either side of it the
/// layer is finite and continuous.
#[test]
fn the_beam_layer_is_continuous_at_its_singularity() {
    let mu0 = INSOLATION_WEIGHTED_COS;
    for tau in [0.05, 1.0, 20.0] {
        let (a_lo, s_lo) = depths_at_k_mu0(tau, 1.0 - 1e-6);
        let (a_hi, s_hi) = depths_at_k_mu0(tau, 1.0 + 1e-6);
        // The depths reach the singularity under the closure the layer takes.
        for (a, s, target) in [(a_lo, s_lo, 1.0 - 1e-6), (a_hi, s_hi, 1.0 + 1e-6)] {
            let omega = s / (a + s);
            let (g1, g2) = pifm(omega, 0.0);
            let k = (2.0 * (1.0 - omega) * (g1 + g2)).sqrt();
            assert!((k * mu0 - target).abs() < 1e-9, "{tau}: {k}");
        }
        let lo = beam_layer(a_lo, s_lo, 0.0, mu0);
        let hi = beam_layer(a_hi, s_hi, 0.0, mu0);
        for (x, y) in [
            (lo.ref_diff, hi.ref_diff),
            (lo.trans_diff, hi.trans_diff),
            (lo.ref_dir, hi.ref_dir),
            (lo.trans_dir_dir, hi.trans_dir_dir),
            (lo.trans_dir_diff, hi.trans_dir_diff),
        ] {
            assert!(x.is_finite() && y.is_finite(), "{tau}: {lo:?} {hi:?}");
            assert!((x - y).abs() < 1e-6, "{tau}: {lo:?} {hi:?}");
        }
    }
}

/// A thick layer (`τ` = 1e4) neither overflows nor leaves the range of a
/// fraction, whatever its single scattering albedo.
#[test]
fn a_thick_layer_stays_finite() {
    for (omega, g) in [0.0, 0.5, 1.0]
        .into_iter()
        .flat_map(|w| ASYMMETRIES.map(|g| (w, g)))
    {
        let beam = beam_layer(1e4 * (1.0 - omega), 1e4 * omega, g, INSOLATION_WEIGHTED_COS);
        for x in [
            beam.ref_diff,
            beam.trans_diff,
            beam.ref_dir,
            beam.trans_dir_dir,
            beam.trans_dir_diff,
        ] {
            assert!(
                x.is_finite() && (0.0..=1.0).contains(&x),
                "{omega}: {beam:?}"
            );
        }
    }
}

/// [`beam_layer_fast`] is [`beam_layer`] in single precision, within 1e-5
/// of it over the depths of [`the_fast_layer_is_the_layer`].
#[test]
fn the_fast_beam_layer_is_the_beam_layer() {
    let mu0 = INSOLATION_WEIGHTED_COS;
    for a in [0.0, 1e-7, 1e-4, 3e-3, 0.02, 0.5, 4.0, 80.0] {
        for sc in [0.0, 1e-6, 1e-3, 0.05, 1.0, 20.0] {
            for g in ASYMMETRIES {
                let exact = beam_layer(a, sc, g, mu0);
                let (a32, sc32, g32) = (a as f32, sc as f32, g as f32);
                let fast = beam_layer_fast(a32, sc32, g32, layer_fast(a32, sc32, g32), mu0 as f32);
                for (x, y) in [
                    (fast.ref_diff, exact.ref_diff),
                    (fast.trans_diff, exact.trans_diff),
                    (fast.ref_dir, exact.ref_dir),
                    (fast.trans_dir_dir, exact.trans_dir_dir),
                    (fast.trans_dir_diff, exact.trans_dir_diff),
                ] {
                    assert!((x - y).abs() < 1e-5, "{a} {sc}: {fast:?} {exact:?}");
                }
            }
        }
    }
}

/// [`Paths::fluxes`] closes on [`Paths::through_beam`]'s budget, an identity
/// of the adding method (the same paths, the same layers, the same beam
/// at the top): the light going up at the top is the albedo under the
/// beam, and the net flux at the top less that at the ground is the light
/// the air absorbs. On Earth's air, under a clear
/// sky, under its clouds (the cover the climate's law gives times
/// [`CLOUD_ALBEDO`], as the budget lays them) and under a haze.
#[test]
fn the_fluxes_close_on_the_budget() {
    let gases = PartialPressures {
        h2o: RELATIVE_HUMIDITY * vapour_saturation_bar(EARTH_SURFACE_K),
        ..EARTH_AIR
    };
    let column = levels(
        &gases,
        EARTH_SURFACE_K,
        STANDARD_GRAVITY.0,
        EARTH_OZONE_COLUMN,
        Profile::SHORTWAVE,
    )
    .expect("Earth's air makes a column");
    let bands = star_bands(SOLAR_EFFECTIVE_TEMPERATURE.0, SOLAR_METALLICITY).bands;
    let clouds = cloud_cover(Kelvin(EARTH_SURFACE_K), Bar(gases.h2o)).get() * CLOUD_ALBEDO;
    for haze in [0.0, TEST_HAZE] {
        let air = Air {
            haze,
            rayleigh_550: rayleigh_depth_550(&gases, STANDARD_GRAVITY.0),
            column: Some(&column),
        };
        let paths = Paths::through_beam(&air, INSOLATION_WEIGHTED_COS, &bands);
        for cloud in [0.0, clouds] {
            let budget = paths.budget(EARTH_GROUND_ALBEDO, cloud);
            let f = Paths::fluxes(
                &air,
                INSOLATION_WEIGHTED_COS,
                &bands,
                EARTH_GROUND_ALBEDO,
                cloud,
            );
            let top = f.pressure_bar.len() - 1;
            assert_eq!(f.pressure_bar[top], 0.0);
            assert_eq!(f.pressure_bar[0], column.levels[0].pressure_bar());
            assert!(f.pressure_bar.windows(2).all(|w| w[0] > w[1]), "{f:?}");
            assert!((f.down[top] - 1.0).abs() < 1e-12, "{haze:?} {cloud}: {f:?}");
            let net = |i: usize| f.down[i] - f.up[i];
            let (albedo, air_share) = (f.up[top], net(top) - net(0));
            assert!(
                (albedo - budget.albedo).abs() < 1e-6,
                "{haze:?} {cloud}: {albedo} against {budget:?}"
            );
            assert!(
                (air_share - budget.air).abs() < 1e-6,
                "{haze:?} {cloud}: {air_share} against {budget:?}"
            );
        }
    }
}

/// The hemisphere's beams' fluxes, weighted, close on [`Paths::budget`]
/// (the albedo is the light going up at the top, the air's share the
/// difference of the net fluxes): the albedo and the heating are lit the
/// same way.
#[test]
fn the_hemispheres_fluxes_close_on_the_budget() {
    let gases = PartialPressures {
        h2o: RELATIVE_HUMIDITY * vapour_saturation_bar(EARTH_SURFACE_K),
        ..EARTH_AIR
    };
    let column = levels(
        &gases,
        EARTH_SURFACE_K,
        STANDARD_GRAVITY.0,
        EARTH_OZONE_COLUMN,
        Profile::SHORTWAVE,
    )
    .expect("Earth's air makes a column");
    let bands = star_bands(SOLAR_EFFECTIVE_TEMPERATURE.0, SOLAR_METALLICITY).bands;
    let clouds = cloud_cover(Kelvin(EARTH_SURFACE_K), Bar(gases.h2o)).get() * CLOUD_ALBEDO;
    for haze in [0.0, TEST_HAZE] {
        let air = Air {
            haze,
            rayleigh_550: rayleigh_depth_550(&gases, STANDARD_GRAVITY.0),
            column: Some(&column),
        };
        let paths = Paths::through(&air, &bands);
        for cloud in [0.0, clouds] {
            let budget = paths.budget(EARTH_GROUND_ALBEDO, cloud);
            let (mut albedo, mut air_share) = (0.0, 0.0);
            for &(mu0, w) in &HEMISPHERE_BEAMS {
                let f = Paths::fluxes(&air, mu0, &bands, EARTH_GROUND_ALBEDO, cloud);
                let top = f.pressure_bar.len() - 1;
                assert!((f.down[top] - 1.0).abs() < 1e-12, "{mu0}: {f:?}");
                let net = |i: usize| f.down[i] - f.up[i];
                albedo += w * f.up[top];
                air_share += w * (net(top) - net(0));
            }
            assert!(
                (albedo - budget.albedo).abs() < 1e-6,
                "{haze:?} {cloud}: {albedo} against {budget:?}"
            );
            assert!(
                (air_share - budget.air).abs() < 1e-6,
                "{haze:?} {cloud}: {air_share} against {budget:?}"
            );
        }
    }
}

/// Without air, the fluxes have two interfaces, the ground and the top,
/// and the light going up at the top is the albedo under the beam.
#[test]
fn an_airless_body_has_two_interfaces() {
    let bands = star_bands(SOLAR_EFFECTIVE_TEMPERATURE.0, SOLAR_METALLICITY).bands;
    let air = Air {
        haze: 0.0,
        rayleigh_550: 0.0,
        column: None,
    };
    for cloud in [0.0, 0.3] {
        let budget = Paths::through_beam(&air, INSOLATION_WEIGHTED_COS, &bands)
            .budget(EARTH_GROUND_ALBEDO, cloud);
        let f = Paths::fluxes(
            &air,
            INSOLATION_WEIGHTED_COS,
            &bands,
            EARTH_GROUND_ALBEDO,
            cloud,
        );
        assert_eq!(f.pressure_bar.len(), 2, "{f:?}");
        assert_eq!((f.down.len(), f.up.len()), (2, 2), "{f:?}");
        assert!((f.up[1] - budget.albedo).abs() < 1e-12, "{f:?} {budget:?}");
        assert!((f.down[1] - 1.0).abs() < 1e-12, "{f:?}");
    }
}

/// Definition: the pieces the ozone test lays its columns on.
const OZONE_TEST_PIECES: usize = 5;

/// Definition: ozone molecules per cm² in each piece of the test column,
/// graded so that no piece repeats another's depth.
const OZONE_TEST_COLUMNS: [f64; OZONE_TEST_PIECES] = [3e17, 1e18, 4e18, 2e18, 5e17];

#[test]
fn ozone_at_223_k_everywhere_is_todays_ozone() {
    let temperatures = [OZONE_LAYER_K; OZONE_TEST_PIECES];
    let mut fixed = Points::new(OZONE_TEST_PIECES, super::ozone::G);
    let mut own = Points::new(OZONE_TEST_PIECES, super::ozone::G);
    for band in 0..BANDS {
        fixed.ozone(band, &OZONE_TEST_COLUMNS, None);
        own.ozone(band, &OZONE_TEST_COLUMNS, Some(&temperatures));
        let bits = |p: &Points| -> Vec<(u64, Vec<u64>)> {
            p.points()
                .map(|(w, d)| (w.to_bits(), d.iter().map(|x| x.to_bits()).collect()))
                .collect()
        };
        assert_eq!(bits(&fixed), bits(&own), "band {band}");
    }
}

/// Definition: the highest power `n` of `μ` for which the four-point rule
/// integrates `2 μ · μⁿ` exactly over `[0, 1]`: a Gauss rule of four points
/// is exact for polynomials up to degree 7 (Abramowitz & Stegun 1964,
/// § 25.4.29), and `2 μ · μ⁶` is of degree 7.
const HEMISPHERE_EXACT_POWER: i32 = 6;

/// Definition: the rounding the rule's sums may carry, far under any
/// misprinted digit of [`HEMISPHERE_BEAMS`].
const HEMISPHERE_ROUNDING: f64 = 1e-12;

/// [`HEMISPHERE_BEAMS`] is the Gauss-Legendre rule it says: its weights
/// sum to 1 and it integrates `2 ∫₀¹ μ · μⁿ dμ = 2 / (n + 2)` exactly.
#[test]
fn the_hemispheres_beams_are_the_gauss_legendre_rule() {
    for n in 0..=HEMISPHERE_EXACT_POWER {
        let sum: f64 = HEMISPHERE_BEAMS.iter().map(|(mu, w)| w * mu.powi(n)).sum();
        let exact = 2.0 / f64::from(n + 2);
        assert!(
            (sum - exact).abs() < HEMISPHERE_ROUNDING,
            "μ^{n}: {sum} against {exact}"
        );
    }
}

/// Source: CKDMIP's median profile (Hogan & Matricardi 2020, *Geosci.
/// Model Dev.* 13, 6501, doi:10.5194/gmd-13-6501-2020; the dataset's
/// `ckdmip_mmm_concentrations.nc`, column 0, free to use for any
/// purpose citing that article), its half levels from the top down to
/// 103.2 hPa: pressure, Pa; temperature, K; methane's mole fraction in
/// dry air. The direct beam heats a layer from what lies above it only.
const CKDMIP_MEDIAN: [(f64, f64, f64); 35] = [
    (0.01, 191.05884, 3.137266e-07),
    (1.0, 191.05884, 3.137266e-07),
    (2.0, 198.27174, 3.137266e-07),
    (3.359967, 205.5402, 3.137266e-07),
    (5.437085, 215.06627, 3.137266e-07),
    (8.51759, 226.03882, 3.1381742e-07),
    (12.9707365, 235.66177, 3.167429e-07),
    (19.265081, 243.22675, 3.2227626e-07),
    (27.986637, 248.43886, 3.297618e-07),
    (39.85896, 252.75264, 3.4463147e-07),
    (55.765266, 256.42615, 3.6755458e-07),
    (76.77266, 259.73972, 3.9976413e-07),
    (104.15853, 261.44708, 4.4093485e-07),
    (139.43918, 261.4161, 4.8880156e-07),
    (184.40079, 259.64554, 5.4035775e-07),
    (241.13286, 255.77667, 5.967905e-07),
    (312.0639, 250.84325, 6.6107174e-07),
    (400.0, 245.42522, 7.330126e-07),
    (509.51035, 240.29462, 8.116325e-07),
    (643.5238, 236.14055, 8.940736e-07),
    (806.3879, 232.68939, 9.782177e-07),
    (1003.03467, 229.72714, 1.06148e-06),
    (1239.0355, 227.09871, 1.1418931e-06),
    (1520.66, 224.68146, 1.2188082e-06),
    (1854.9366, 222.28444, 1.2914843e-06),
    (2249.7183, 219.93062, 1.3572807e-06),
    (2713.7502, 217.6526, 1.421928e-06),
    (3256.7412, 215.41058, 1.4829463e-06),
    (3889.4395, 213.09628, 1.5425185e-06),
    (4623.71, 210.7118, 1.6018943e-06),
    (5472.618, 208.09099, 1.6603707e-06),
    (6450.5146, 205.39311, 1.7168672e-06),
    (7573.1255, 203.04002, 1.7681351e-06),
    (8857.645, 202.00723, 1.8107029e-06),
    (10322.833, 202.53157, 1.8427136e-06),
];

/// Source: `ckdmip_mmm_concentrations.nc` (as [`CKDMIP_MEDIAN`]): O₂'s
/// mole fraction, the same at every level, and N₂'s.
const CKDMIP_O2: f64 = 0.20946;
/// Source: see [`CKDMIP_O2`].
const CKDMIP_N2: f64 = 0.78102;

/// Source: LBLRTM's gravity, m/s², with which CKDMIP's optical depths
/// were computed (Hogan's erratum to the CKDMIP dataset, 2026-11-30, § 3;
/// Wiki study 57 § 1).
const LBLRTM_GRAVITY: f64 = 9.78079;

/// Source: the heat capacity of CKDMIP's heating rates, J/(kg K), as
/// study 57 § 4 took it (Hogan & Matricardi 2020).
const CKDMIP_CP: f64 = 1004.0;

/// Definition: seconds per day.
const DAY_S: f64 = 86_400.0;

/// Definition: the hemisphere's 24 midpoints in the cosine of the
/// zenith angle, as study 57 § 4 lit the line-by-line spectra.
const MIDPOINTS: usize = 24;

/// Calibration: the user's tolerance of the new gases' heating per band
/// against line by line, 2026-12-05, on the yardstick of study 57 § 4b
/// (the column's water, CO₂ and ozone hold their bands within 7 % in the
/// same set-up).
const NEW_GAS_TOLERANCE: f64 = 0.10;

/// Source: the light of the Sun of CKDMIP (NRL2's mean spectrum,
/// `mean-ssi_nrl2.nc`, Coddington et al. 2016, *Bull. Amer. Meteor.
/// Soc.* 97, 1265, doi:10.1175/BAMS-D-14-00265.1; Apache 2.0)
/// integrated over each CKDMIP band (Hogan & Matricardi 2020's edges,
/// cm⁻¹), W/m²: the band's edges and light.
const CKDMIP_BANDS: [(f64, f64, f64); 5] = [
    (2600.0, 3250.0, 11.994),
    (4000.0, 4650.0, 23.741),
    (5150.0, 6150.0, 56.336),
    (6150.0, 8050.0, 128.84),
    (12_850.0, 16_000.0, 216.05),
];

/// A gas alone on CKDMIP's median profile.
#[derive(Clone, Copy, Debug)]
enum Alone {
    O2,
    Ch4,
}

/// Source: LBLRTM's direct-beam heating, K/day, of one gas alone on
/// CKDMIP's median profile (`ckdmip_mmm_sw_spectra_o2_constant.h5`,
/// `ckdmip_mmm_sw_spectra_ch4_present.h5`, Hogan & Matricardi 2020)
/// under NRL2's Sun, the hemisphere's mean by [`MIDPOINTS`], no Rayleigh
/// scattering, no ground (Wiki study 57 § 4): the gas, the layer's
/// half levels (indices in [`CKDMIP_MEDIAN`], 8.064-10.03 and
/// 88.58-103.2 hPa), the band in [`CKDMIP_BANDS`], the heating.
const LINE_BY_LINE: [(Alone, (usize, usize), usize, f64); 10] = [
    (Alone::O2, (20, 21), 3, 0.006_59),
    (Alone::O2, (20, 21), 4, 0.045_8),
    (Alone::O2, (33, 34), 3, 0.005_21),
    (Alone::O2, (33, 34), 4, 0.036_91),
    (Alone::Ch4, (20, 21), 0, 0.013_04),
    (Alone::Ch4, (20, 21), 1, 0.005_55),
    (Alone::Ch4, (20, 21), 2, 0.001_55),
    (Alone::Ch4, (33, 34), 0, 0.009_3),
    (Alone::Ch4, (33, 34), 1, 0.007_76),
    (Alone::Ch4, (33, 34), 2, 0.002_48),
];

/// The column of [`CKDMIP_MEDIAN`] holding `gas` alone among the
/// absorbers (the rest nitrogen and argon), on LBLRTM's gravity.
fn ckdmip_alone(gas: Alone) -> Levels {
    let levels: Vec<Level> = CKDMIP_MEDIAN
        .iter()
        .rev()
        .map(|&(p_pa, t, ch4)| {
            let p = p_pa * 1e-5;
            let n2 = CKDMIP_N2 * p;
            let (o2, ch4) = match gas {
                Alone::O2 => (CKDMIP_O2 * p, 0.0),
                Alone::Ch4 => (0.0, ch4 * p),
            };
            Level {
                temperature_k: t,
                ozone_bar: 0.0,
                n2o_bar: 0.0,
                c2h6_bar: 0.0,
                c2h2_bar: 0.0,
                h2_bar: 0.0,
                haze_per_ln_p: 0.0,
                ice_per_ln_p: 0.0,
                gravity_m_s2: LBLRTM_GRAVITY,
                gases: PartialPressures {
                    n2,
                    o2,
                    ch4,
                    ar: p - n2 - o2 - ch4,
                    ..PartialPressures::default()
                },
            }
        })
        .collect();
    let spans = levels
        .windows(2)
        .map(|w| (w[0].pressure_bar() / w[1].pressure_bar()).ln())
        .collect();
    Levels {
        levels,
        spans,
        ozone_cm2: 0.0,
        real_temperatures: true,
    }
}

/// The column's direct-beam heating, K/day, of the layer between the
/// half levels `layer` of [`CKDMIP_MEDIAN`] in CKDMIP band `band`: its
/// bands whose centres fall in it lit alone (the others weighted zero),
/// per unit of its own light there times CKDMIP's, the hemisphere's
/// mean over [`MIDPOINTS`] beams, no Rayleigh, a black ground.
fn ckdmip_heating(column: &Levels, layer: (usize, usize), band: usize) -> f64 {
    let (lo, hi, light) = CKDMIP_BANDS[band];
    let sun = star_bands(SOLAR_EFFECTIVE_TEMPERATURE.0, SOLAR_METALLICITY).bands;
    let lit: Vec<(f64, f64)> = sun
        .iter()
        .enumerate()
        .map(|(i, &(scale, w))| {
            let centre = 1e-2 / (band_edge_m(i) * band_edge_m(i + 1)).sqrt();
            (scale, if (lo..hi).contains(&centre) { w } else { 0.0 })
        })
        .collect();
    let own: f64 = lit.iter().map(|b| b.1).sum();
    let p_bar = |i: usize| CKDMIP_MEDIAN[i].0 * 1e-5;
    let (upper, lower) = (p_bar(layer.0), p_bar(layer.1));
    let mut absorbed = 0.0;
    for k in 0..MIDPOINTS {
        let mu0 = (k as f64 + 0.5) / MIDPOINTS as f64;
        let air = Air {
            haze: 0.0,
            rayleigh_550: NO_RAYLEIGH,
            column: Some(column),
        };
        let f = Paths::fluxes(&air, mu0, &lit, 0.0, 0.0);
        let net = |p: f64| {
            let i = f
                .pressure_bar
                .iter()
                .position(|q| (q / p - 1.0).abs() < 1e-12)
                .expect("an interface at the half level");
            f.down[i] - f.up[i]
        };
        // The beam's flux on a horizontal plane, mu0 S, over the sunlit
        // hemisphere: weight 2 mu0 / 24, times S / 2.
        absorbed += 2.0 * mu0 / MIDPOINTS as f64 * (net(upper) - net(lower));
    }
    let flux = 0.5 * light * absorbed / own;
    STANDARD_GRAVITY.0 / CKDMIP_CP * flux / ((lower - upper) * 1e5) * DAY_S
}

/// Each case of [`LINE_BY_LINE`] for `gas` against the column, within
/// [`NEW_GAS_TOLERANCE`].
fn alone_holds_its_bands(gas: Alone) {
    let column = ckdmip_alone(gas);
    for (g, layer, band, reference) in LINE_BY_LINE {
        if std::mem::discriminant(&g) != std::mem::discriminant(&gas) {
            continue;
        }
        let heating = ckdmip_heating(&column, layer, band);
        let gap = heating / reference - 1.0;
        println!(
            "{gas:?}, layer {layer:?}, {:.0}-{:.0} cm-1: {heating:.5} K/day against {reference} ({:+.1} %)",
            CKDMIP_BANDS[band].0,
            CKDMIP_BANDS[band].1,
            100.0 * gap
        );
        assert!(
            gap.abs() <= NEW_GAS_TOLERANCE,
            "{gas:?} {layer:?} band {band}: {heating} against {reference}"
        );
    }
}

/// O₂'s A, B, γ and 1.27 µm bands and its pairs heat the stratosphere as
/// LBLRTM does (issue #955, study 57 § 4).
#[test]
fn o2_alone_heats_as_line_by_line() {
    alone_holds_its_bands(Alone::O2);
}

/// Methane's 3.3, 2.3 and 1.66 µm bands heat the stratosphere as LBLRTM
/// does (issue #955, study 57 § 4).
#[test]
fn methane_alone_heats_as_line_by_line() {
    alone_holds_its_bands(Alone::Ch4);
}

/// The walk's lanes on rayon's threads give the bits of one lane walked
/// alone, whatever the thread count (#1073): the paths ([`Folding`]) and
/// the fluxes summed over them ([`Summing`]), both under the hemisphere's
/// beams, through Earth's air with its ozone and its clouds (its pieces'
/// ozone at the standard temperature, then at their own, as under an
/// upper profile) and through no air; in [`LANES`] lanes on pools of 1,
/// 3, 4 and [`LANES`] threads, and in 7 lanes, which do not divide the
/// bands, the last one shorter.
#[test]
fn the_walks_lanes_are_one_walk() {
    let gases = PartialPressures {
        h2o: RELATIVE_HUMIDITY * vapour_saturation_bar(EARTH_SURFACE_K),
        ..EARTH_AIR
    };
    let column = || {
        levels(
            &gases,
            EARTH_SURFACE_K,
            STANDARD_GRAVITY.0,
            EARTH_OZONE_COLUMN,
            Profile::SHORTWAVE,
        )
        .expect("Earth's air makes a column")
    };
    let standard = column();
    let real = Levels {
        real_temperatures: true,
        ..column()
    };
    let rayleigh_550 = rayleigh_depth_550(&gases, STANDARD_GRAVITY.0);
    let bands = star_bands(SOLAR_EFFECTIVE_TEMPERATURE.0, SOLAR_METALLICITY).bands;
    assert!(bands.len() > LANES && !bands.len().is_multiple_of(7));
    for column in [Some(&standard), Some(&real), None] {
        let air = Air {
            haze: TEST_HAZE,
            rayleigh_550,
            column,
        };
        let run = |lanes: usize| {
            let paths = Paths::lit(&air, &bands, &HEMISPHERE_BEAMS, lanes);
            let fluxes = Paths::fluxes_in_lanes(
                &air,
                &bands,
                &HEMISPHERE_BEAMS,
                EARTH_GROUND_ALBEDO,
                0.5,
                lanes,
            );
            (paths, fluxes)
        };
        let (paths, fluxes) = run(1);
        assert!(paths.paths.len() >= bands.len() * HEMISPHERE_BEAMS.len());
        assert!(fluxes.down.iter().all(|&d| d > 0.0), "{fluxes:?}");
        // The bits, as Debug prints every f64.
        let alone = format!("{paths:?} {fluxes:?}");
        for (lanes, threads) in [(LANES, 1), (LANES, 3), (LANES, 4), (LANES, LANES), (7, 3)] {
            let split = rayon::ThreadPoolBuilder::new()
                .num_threads(threads)
                .build()
                .unwrap()
                .install(|| {
                    let (paths, fluxes) = run(lanes);
                    format!("{paths:?} {fluxes:?}")
                });
            assert!(
                split == alone,
                "{lanes} lanes on {threads} threads, {}",
                column.is_some()
            );
        }
    }
}
