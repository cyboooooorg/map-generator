//! Tests of the infrared sweep ([`Sweep`]): its outgoing flux against
//! [`radiate`]'s, clear and under the climate's cloud screen, the screen
//! both ways, its key gases against every gas expanded, an isothermal
//! column, and a moved temperature against a rebuilt sweep.

use super::super::tests::{CERES_N2O_PPB, EARTH, ceres_air, earth_skin};
use super::super::{Profile, Scratch, radiate, with_column};
use super::*;
use crate::constants::STEFAN_BOLTZMANN;
use crate::radiation::ozone::EARTH_OZONE_COLUMN;
use crate::radiation::test_points::EARTH_SURFACE_K;

/// Calibration: how far, W/m², the clear sweep may stray from [`radiate`]
/// and three key gases from every gas expanded, 4e-4: Wiki study 46 § 2
/// measured 3.4e-4 (261.2301 against `radiate`'s 261.2304 W/m² on the
/// CERES column, then rounded to "0.0003"; measured again here, 3.41e-4
/// out and 3.26e-4 on the worst level's net flux), raised from the study's
/// 3e-4 by the user on 2026-12-01.
///
/// Page: `docs/science/radiative-transfer.md`, "Calibrations of the equilibrium".
const SWEEP_TOLERANCE_W_M2: f64 = 4e-4;

/// Calibration: how far, W/m², the cloudy sweep may stray from
/// [`radiate`], 3e-4: Wiki study 46 § 2's bound, which the screen placed
/// as `radiate` places it keeps (2.5e-4 measured).
///
/// Page: `docs/science/radiative-transfer.md`, "Calibrations of the equilibrium".
const CLOUDY_TOLERANCE_W_M2: f64 = 3e-4;

/// Definition: the temperature, K, of the isothermal test column.
const ISOTHERMAL_K: f64 = 250.0;

/// Definition: the share of `σT⁴` within which the isothermal column's
/// fluxes must hold (rounding of a sum over the bins).
const ISOTHERMAL_SHARE: f64 = 1e-9;

/// Definition: a level the rebuilding test moves, inside Earth's
/// troposphere and away from its cloud screen's layer (the test also
/// moves the screen layer's two bounds).
const MOVED_LEVEL: usize = 10;

/// Definition: how far, K, the rebuilding test moves its levels.
const MOVED_K: f64 = 5.0;

/// `f` on the CERES test's column (`column_tests.rs`'s `earth_clear`:
/// Earth's air at 288 K and 280 ppm with CERES's methane and N₂O, 300 DU,
/// under CERES's skin, on Earth's gravity) as `profile` builds it.
fn on_earth<R>(profile: Profile, f: impl FnOnce(&Column) -> R) -> R {
    with_column(
        &ceres_air(),
        EARTH_SURFACE_K,
        earth_skin().0,
        EARTH.0,
        profile,
        None,
        |c| {
            let ozone = c.with_ozone(EARTH_OZONE_COLUMN);
            f(&ozone.with_n2o(CERES_N2O_PPB * 1e-9))
        },
    )
    .expect("Earth's column")
}

/// The fluxes of `sweep`.
fn fluxes_of(sweep: &Sweep) -> LevelFluxes {
    let mut out = LevelFluxes::default();
    sweep.fluxes(&mut SweepWork::new(), &mut out);
    out
}

/// The sweep's outgoing flux and [`radiate`]'s sum on `column`, W/m².
fn both_out(column: &Column) -> (f64, f64) {
    let swept = fluxes_of(&Sweep::new(column)).outgoing;
    let radiated = radiate(column, &mut Scratch::new()).iter().sum();
    (swept, radiated)
}

#[test]
fn the_sweep_sends_out_what_radiate_does() {
    let (swept, radiated) = on_earth(Profile::CLEAR, both_out);
    println!(
        "clear: sweep {swept:.5} W/m², radiate {radiated:.5}, {:.2e}",
        swept - radiated
    );
    assert!(
        (swept - radiated).abs() < SWEEP_TOLERANCE_W_M2,
        "{swept} against {radiated}"
    );
}

#[test]
fn the_cloudy_sweep_sends_out_what_radiate_does() {
    let (swept, radiated, weight) = on_earth(Profile::CLIMATE, |c| {
        let (swept, radiated) = both_out(c);
        (swept, radiated, c.cloud.expect("Earth's clouds").weight)
    });
    println!(
        "cloudy (weight {weight:.3}): sweep {swept:.5} W/m², radiate {radiated:.5}, {:.2e}",
        swept - radiated
    );
    assert!(
        (swept - radiated).abs() < CLOUDY_TOLERANCE_W_M2,
        "{swept} against {radiated}"
    );
}

#[test]
fn the_cloud_screen_takes_what_it_absorbs() {
    // Definition: a thin screen changes only the light leaving it, so
    // under it the upward light and over it the downward light are the
    // clear sky's.
    let (cloudy, clear, layer) = on_earth(Profile::CLIMATE, |c| {
        let clear = Column { cloud: None, ..*c };
        let layer = c.cloud.expect("Earth's clouds").layer;
        (
            fluxes_of(&Sweep::new(c)),
            fluxes_of(&Sweep::new(&clear)),
            layer,
        )
    });
    let n = cloudy.up.len() - 1;
    for i in 0..=layer {
        assert_eq!(cloudy.up[i], clear.up[i], "up at level {i}");
    }
    for i in layer + 1..=n {
        assert_eq!(cloudy.down[i], clear.down[i], "down at level {i}");
    }
    assert!(cloudy.up[n] < clear.up[n], "the screen sends out less");
    assert!(cloudy.down[0] > clear.down[0], "the screen sends down more");
}

#[test]
fn three_key_gases_match_every_gas_expanded() {
    let (three, every) = on_earth(Profile::CLEAR, |c| {
        let mut sweep = Sweep::new(c);
        let three = fluxes_of(&sweep);
        sweep.key_gases = LINE_GASES;
        (three, fluxes_of(&sweep))
    });
    for i in 0..three.up.len() {
        let a = three.up[i] - three.down[i];
        let b = every.up[i] - every.down[i];
        assert!(
            (a - b).abs() < SWEEP_TOLERANCE_W_M2,
            "level {i}: {a} against {b}"
        );
    }
}

#[test]
fn an_isothermal_column_over_its_own_ground_sends_up_its_black_body() {
    // Definition: an isothermal column over a black ground at its own
    // temperature carries the black body upward.
    let fluxes = on_earth(Profile::CLEAR, |c| {
        let temperature = vec![ISOTHERMAL_K; c.temperature.len()];
        let column = Column {
            temperature: &temperature,
            ..*c
        };
        fluxes_of(&Sweep::new(&column))
    });
    let black = STEFAN_BOLTZMANN * ISOTHERMAL_K.powi(4);
    for (i, up) in fluxes.up.iter().enumerate() {
        assert!(
            (up - black).abs() < ISOTHERMAL_SHARE * black,
            "level {i}: up {up} against {black} W/m²"
        );
    }
    let out = fluxes.outgoing;
    assert!(
        (out - black).abs() < ISOTHERMAL_SHARE * black,
        "outgoing {out} against {black} W/m²"
    );
}

#[test]
fn setting_a_temperature_is_rebuilding() {
    let (moved, rebuilt) = on_earth(Profile::CLIMATE, |c| {
        let layer = c.cloud.expect("Earth's clouds").layer;
        let levels = [MOVED_LEVEL, layer, layer + 1];
        assert!(
            MOVED_LEVEL > layer + 1,
            "the level is apart from the screen"
        );
        let mut sweep = Sweep::new(c);
        let mut temperature = c.temperature.to_vec();
        for i in levels {
            temperature[i] += MOVED_K;
            sweep.set_temperature(i, temperature[i]);
        }
        let column = Column {
            temperature: &temperature,
            ..*c
        };
        (fluxes_of(&sweep), fluxes_of(&Sweep::new(&column)))
    });
    assert_eq!(moved.up, rebuilt.up);
    assert_eq!(moved.down, rebuilt.down);
    assert_eq!(moved.middle, rebuilt.middle);
    assert_eq!(moved.lambda, rebuilt.lambda);
    assert_eq!(moved.outgoing.to_bits(), rebuilt.outgoing.to_bits());
}

/// Definition: the surface temperatures, K, of the tail-band
/// measurement on hot wet columns (issue #910), 320, 335 and 350 K: the
/// range past Earth's where the vapour's far wing carries the outgoing
/// flux.
const HOT_SURFACES_K: [f64; 3] = [320.0, 335.0, 350.0];

/// Definition: the water the hot columns may hold, bar, 1e9: more than
/// any surface at [`HOT_SURFACES_K`] saturates, so the vapour is the
/// climate's saturated surface air ([`crate::surface::surface_vapour`]).
const UNLIMITED_WATER_BAR: f64 = 1e9;

/// Definition: the share of the tail's flux within which its sweep at
/// every level must give [`beyond::beyond`]'s at the top and the black
/// ground's at the ground (rounding of a sum over the streams).
const TAIL_SHARE: f64 = 1e-9;

#[test]
fn the_tail_at_every_level_is_beyond_s() {
    // Definitions: what leaves the top is `beyond`'s (one value, one
    // path), and the ground sends up its black body's tail (at 335 K the
    // scattering part is left out, the ground's).
    let (top, beyond_top, ground, black) = on_hot_wet(HOT_SURFACES_K[1], |c| {
        let n = c.top();
        let mut out = LevelFluxes {
            up: vec![0.0; n + 1],
            down: vec![0.0; n + 1],
            middle: vec![0.0; n],
            ..LevelFluxes::default()
        };
        let mut work = SweepWork::new();
        let mut ws = beyond::Workspace::new();
        let top = beyond::level_fluxes(
            c,
            1.0,
            &mut ws,
            &mut work.streams,
            &mut work.layers,
            &mut out,
        );
        let mut all = [0.0; BANDS];
        spectrum::planck_spectrum(c.temperature[0], &mut all);
        (top, beyond::beyond(c, &mut ws), out.up[0], all[BANDS - 1])
    });
    assert!(
        (top - beyond_top).abs() <= TAIL_SHARE * beyond_top,
        "top {top} against beyond's {beyond_top} W/m²"
    );
    assert!(
        (ground - black).abs() <= TAIL_SHARE * black,
        "ground {ground} against its black body's {black} W/m²"
    );
}

/// `f` on a hot wet column at `surface_k`: CERES's air with the
/// climate's saturated surface vapour, under Earth's skin and clouds, on
/// Earth's gravity.
fn on_hot_wet<R>(surface_k: f64, f: impl FnOnce(&Column) -> R) -> R {
    let gases = crate::radiation::gases::PartialPressures {
        h2o: crate::surface::surface_vapour(
            crate::units::Kelvin(surface_k),
            crate::units::Bar(UNLIMITED_WATER_BAR),
        )
        .0,
        ..ceres_air()
    };
    with_column(
        &gases,
        surface_k,
        earth_skin().0,
        EARTH.0,
        Profile::CLIMATE,
        None,
        |c| f(&c.with_ozone(EARTH_OZONE_COLUMN)),
    )
    .expect("a hot wet column")
}

/// The sweep's outgoing flux and [`radiate`]'s, W/m², on [`on_hot_wet`]'s
/// column.
fn hot_wet(surface_k: f64) -> (f64, f64) {
    on_hot_wet(surface_k, both_out)
}

#[test]
fn a_hot_columns_sweep_sends_out_what_radiate_does() {
    // The coolest of the hot columns whose tail band, left clear, strayed
    // past the threshold (issue #910: 4.77e-4 W/m²).
    let (swept, radiated) = hot_wet(HOT_SURFACES_K[1]);
    assert!(
        (swept - radiated).abs() <= SWEEP_TOLERANCE_W_M2,
        "{swept} against {radiated}"
    );
}

#[test]
#[ignore = "heavy: tail band on a hot column"]
fn the_sweep_on_a_hot_wet_column_against_radiate() {
    for t in HOT_SURFACES_K {
        let (swept, radiated) = hot_wet(t);
        println!(
            "tail band {t} K: sweep {swept:.5} W/m2, radiate {radiated:.5}, |diff| {:.2e} W/m2 (against {SWEEP_TOLERANCE_W_M2:.0e})",
            (swept - radiated).abs()
        );
    }
}

/// Definition: the share of the ground's upward flux within which a grey
/// ground's must give Kirchhoff's law (rounding of a sum over the
/// streams).
const GREY_SHARE: f64 = 1e-12;

/// The fluxes of the sweep of `column` over a black ground and over a
/// grey one of `emissivity`.
fn black_and_grey(column: &Column, emissivity: f64) -> (LevelFluxes, LevelFluxes) {
    let mut sweep = Sweep::new(column);
    let black = fluxes_of(&sweep);
    sweep.set_emissivity(emissivity);
    (black, fluxes_of(&sweep))
}

/// Checks Kirchhoff's law at the ground of `black` and `grey`, the same
/// column over a black ground and over a grey one of `emissivity`: the
/// air sends down the same light at every level, and the grey ground
/// sends up `ε B + (1 − ε) F↓` (Wiki study 86), `B` the black ground's
/// upward flux.
fn assert_kirchhoff(name: &str, black: &LevelFluxes, grey: &LevelFluxes, emissivity: f64) {
    for (i, (b, g)) in black.down.iter().zip(&grey.down).enumerate() {
        assert_eq!(b.to_bits(), g.to_bits(), "{name}: down at level {i}");
    }
    let expected = emissivity * black.up[0] + (1.0 - emissivity) * black.down[0];
    println!(
        "{name}: ground up {:.6} W/m² (black {:.6}, down {:.6}), out {:.6} (black {:.6})",
        grey.up[0], black.up[0], black.down[0], grey.outgoing, black.outgoing
    );
    assert!(
        (grey.up[0] - expected).abs() <= GREY_SHARE * expected,
        "{name}: ground up {} against {expected} W/m²",
        grey.up[0]
    );
    assert!(
        grey.outgoing < black.outgoing,
        "{name}: a grey ground sends out less"
    );
}

#[test]
fn a_grey_ground_reflects_what_comes_down() {
    let e = crate::surface::N2_ICE_EMISSIVITY;
    // Earth at 288 K leaves its last bins out (the ground's, clear) and
    // holds its cloud screen.
    let (black, grey) = on_earth(Profile::CLIMATE, |c| black_and_grey(c, e));
    assert_kirchhoff("Earth", &black, &grey, e);
    let (black, grey) = on_earth(Profile::CLIMATE, |c| {
        black_and_grey(&Column { cloud: None, ..*c }, e)
    });
    assert_kirchhoff("Earth, clear", &black, &grey, e);
    // A hot wet column sums every bin and sends its tail through the near
    // infrared ([`beyond::level_fluxes`]).
    let (black, grey) = on_hot_wet(HOT_SURFACES_K[1], |c| black_and_grey(c, e));
    assert_kirchhoff("hot wet", &black, &grey, e);
}

/// Definition: the transmissions of the four layers of the screen's test
/// column, one stream.
const SCREENED_LAYERS: [f64; 4] = [0.3, 0.5, 0.6, 0.8];

/// Definition: its levels' Planck fluxes, W/m², falling upward.
const SCREENED_PLANCK: [f64; 5] = [400.0, 330.0, 260.0, 200.0, 150.0];

/// Definition: the transmission of the air above it.
const SCREENED_ABOVE: f64 = 0.9;

/// Definition: the layer that holds its screen.
const SCREEN_LAYER: usize = 1;

/// The fluxes of one stream through `layers`, its levels at `planck`, over
/// a black ground, under the screen `cloud`.
fn swept(layers: &[f64], planck: &[f64], above: f64, cloud: Option<Cloud>) -> LevelFluxes {
    let n = layers.len();
    let mut out = LevelFluxes {
        up: vec![0.0; n + 1],
        down: vec![0.0; n + 1],
        middle: vec![0.0; n],
        ..LevelFluxes::default()
    };
    sweep_streams(
        &Streams {
            weight: &[1.0],
            layers,
            above: &[above],
            planck: &|i| planck[i],
            cloud,
            emissivity: 1.0,
        },
        &mut StreamWork::new(1),
        &mut out,
    );
    out
}

/// A full, opaque screen (a black body at its own temperature) at the foot
/// of its layer is a black ground there for the middles over it, and one at
/// the head of its layer a black sky there for the middles under it: the
/// net flux in its own layer's middle too, on either side of it (#1505).
#[test]
fn a_full_screen_is_a_black_ground_and_a_black_sky() {
    let screen = |up: f64| {
        let cloud = Cloud {
            layer: SCREEN_LAYER,
            up,
            weight: 1.0,
        };
        swept(
            &SCREENED_LAYERS,
            &SCREENED_PLANCK,
            SCREENED_ABOVE,
            Some(cloud),
        )
        .middle
    };
    let close = |a: &[f64], b: &[f64]| {
        assert_eq!(a.len(), b.len());
        for (a, b) in a.iter().zip(b) {
            assert!(
                (a - b).abs() < TAIL_SHARE * SCREENED_PLANCK[0],
                "{a} against {b}"
            );
        }
    };
    let over = swept(
        &SCREENED_LAYERS[SCREEN_LAYER..],
        &SCREENED_PLANCK[SCREEN_LAYER..],
        SCREENED_ABOVE,
        None,
    );
    close(&screen(0.0)[SCREEN_LAYER..], &over.middle);
    let under = swept(
        &SCREENED_LAYERS[..=SCREEN_LAYER],
        &SCREENED_PLANCK[..=SCREEN_LAYER + 1],
        0.0,
        None,
    );
    close(&screen(1.0)[..=SCREEN_LAYER], &under.middle);
}

/// Under a full screen, an isothermal air exchanges nothing: no net flux
/// passes the middle of a layer under it, and those over it see the space
/// a clear sky's do. In its own layer, which one its middle is follows from
/// the side the screen lies on (#1505).
#[test]
fn an_isothermal_air_under_a_full_screen_exchanges_nothing() {
    let planck = [SCREENED_PLANCK[0]; SCREENED_PLANCK.len()];
    let clear = swept(&SCREENED_LAYERS, &planck, SCREENED_ABOVE, None).middle;
    for (up, first_over) in [(0.2, SCREEN_LAYER), (0.8, SCREEN_LAYER + 1)] {
        let cloud = Cloud {
            layer: SCREEN_LAYER,
            up,
            weight: 1.0,
        };
        let middle = swept(&SCREENED_LAYERS, &planck, SCREENED_ABOVE, Some(cloud)).middle;
        for (j, (&m, &c)) in middle.iter().zip(&clear).enumerate() {
            let expected = if j < first_over { 0.0 } else { c };
            assert!(
                (m - expected).abs() < TAIL_SHARE * planck[0],
                "screen at {up}, layer {j}: {m} against {expected} W/m²"
            );
        }
        assert!(clear[SCREEN_LAYER] > 1.0, "{clear:?}");
    }
}
