use super::*;
use crate::constants::{MOLAR_GAS_CONSTANT, STANDARD_GRAVITY};
use crate::energy_balance::diffusion::EARTH_AIR;
use crate::energy_balance::moisture::latent_heat;
use crate::radiation::column::moist_ascent;
use crate::radiation::gases::H2O_MOLAR_MASS;
use crate::units::{Bar, Kelvin, Metre};

/// Definition: one standard atmosphere, 1.01325 bar (101 325 Pa, CGPM
/// 1954), the surface pressure of the scale heights' and the ranges'
/// tests.
const SURFACE: Bar = Bar(1.013_25);

/// Definition: metres per kilometre.
const KM: f64 = 1e3;

/// Source: study 44's table of the saturated adiabat and the saturation
/// scale height at 1 atm, as `(K, Γ_m in K/km, H_m in km)`: 5.92, 5.69,
/// 5.35, 4.82 and 3.83 K/km and 2.15, 2.70, 2.94, 3.40 and 4.71 km at
/// 273, 280, 283, 288 and 300 K (`docs/science/precipitation.md`, "What
/// the map does", item 4, and "What the engine settled").
const STUDY_SCALE_HEIGHTS: [(f64, f64, f64); 5] = [
    (273.0, 5.92, 2.15),
    (280.0, 5.69, 2.70),
    (283.0, 5.35, 2.94),
    (288.0, 4.82, 3.40),
    (300.0, 3.83, 4.71),
];

/// Definition: the study's rounding of its scale heights, 0.01 km, half a
/// unit of the last digit and the rounding of `Γ_m` it came from.
const STUDY_ROUNDING_KM: f64 = 0.01;

/// Definition: the relative precision of a formula against the same
/// formula written again (round-off).
const ROUND_OFF: f64 = 1e-12;

/// Source: the Olympics' observed lee-to-windward ratio, Sequim's 0.4 m
/// against Forks' 3.0 m a year, 0.133 (Minder et al. 2008;
/// `docs/science/precipitation.md`, "Mountains: a wet side and a dry
/// side").
const OLYMPICS_RATIO: f64 = 0.133;

/// Source: the Olympics' crest, 2.43 km (Mount Olympus;
/// `docs/science/precipitation.md`, "Calibrations", the fit of `k`), and
/// the base temperature the page fits at, 283 K, which is illustrative,
/// not measured.
const OLYMPICS: (f64, f64) = (283.0, 2430.0);

/// Source: the Southern Alps' observed bound on the lee-to-windward ratio,
/// under 0.091 (under 1 m a year on the eastern plains against 11 to 12 m
/// near the divide; Wratt et al. 2000, through Roe 2005), with the page's
/// illustrative 2.5 km crest and 283 K base (`docs/science/precipitation.md`,
/// "Calibrations", the fit table), as `(K, m, bound)`.
const SOUTHERN_ALPS: (f64, f64, f64) = (283.0, 2500.0, 0.091);

/// Definition: how far [`LEE_FACTOR`] may lie from the fit, half a unit
/// of its third decimal.
const LEE_FACTOR_ROUNDING: f64 = 5e-4;

/// Definition: the windward weight at the top of a 2.5 km rise with no
/// shadow, `1 + 0.56e-3 · 2500 = 2.40` (the page's fit table).
const WINDWARD_AT_2_5_KM: f64 = 2.40;

/// Definition: a scale height of 2 km for the identities of the two-part
/// lee, which hold whatever its value.
const ANY_SCALE: Metre = Metre(2000.0);

/// Definition: a reach of 1 km for the weights' edge cases.
const ONE_KM: Metre = Metre(1e3);

/// The saturation scale height written out again from the latent heat and
/// a saturated adiabat `gamma`, in K/m: `1 / ((α − 1/T) Γ_m)`.
fn by_hand(t: f64, gamma: f64) -> f64 {
    let r_v = MOLAR_GAS_CONSTANT / H2O_MOLAR_MASS;
    let alpha = latent_heat(Kelvin(t)) / (r_v * t * t);
    1.0 / ((alpha - 1.0 / t) * gamma)
}

/// The scale height at the crest of saturated air lifted by `rise` from
/// `base` at 1 atm on Earth's air and gravity, with the crest's
/// temperature and pressure.
fn at_crest(base: f64, rise: f64) -> (Kelvin, Bar, Metre) {
    let (t, p) = moist_ascent(
        &EARTH_AIR,
        Kelvin(base),
        SURFACE,
        STANDARD_GRAVITY,
        Metre(rise),
    );
    let h = saturation_scale_height(&EARTH_AIR, t, p, STANDARD_GRAVITY);
    (t, p, h)
}

/// Source: study 44's scale heights follow from its formula and its own
/// `Γ_m`, with the latent heat of the condensate (sublimation's at
/// 273 K): PR 1's "about 2.45 km" at 273 K took `L_v` there.
#[test]
fn study_scale_heights_follow_from_their_lapse_rates() {
    for (t, gamma, study) in STUDY_SCALE_HEIGHTS {
        let h = by_hand(t, gamma / KM) / KM;
        let engine = saturation_scale_height(&EARTH_AIR, Kelvin(t), SURFACE, STANDARD_GRAVITY);
        println!(
            "{t} K: {h:.4} km from Γ_m {gamma} K/km, the study's {study} km, the engine's {:.4} km",
            engine.0 / KM
        );
        assert!(
            (h - study).abs() <= STUDY_ROUNDING_KM,
            "{t} K: {h} km vs {study} km"
        );
    }
}

/// Source: Sequim's distance from the Olympics' crest, 58 km, read on
/// Minder et al. 2008's Figure 1a (its graticule and 40 km scale bar):
/// the Sequim COOP station at 48.08° N, 123.04° W, the map's highest
/// terrain (its maximum, 2.43 km, Mount Olympus) at 47.80° N, 123.70° W,
/// Sequim lying 57° east of north from the crest, 12° off the
/// southwesterly wind (`docs/science/precipitation.md`, "How a shadow
/// fades downwind").
const SEQUIM_FROM_CREST: f64 = 58e3;

/// Source: the far end of the Southern Alps' transect, 60 km east of the
/// average crest line, where the eastern plains' gauges lie under 1 m a
/// year (Wratt et al. 2000, Figure 1b of Roe 2005).
const SOUTHERN_ALPS_PLAINS: f64 = 60e3;

/// The lee factor of lowlands at sea level `distance` behind a crest of
/// `crest` metres, with the scale height `scale`: the far height is the
/// crest, the near one the crest faded over [`NEAR_LEE_LENGTH`].
fn lee_behind(crest: f64, distance: f64, scale: Metre) -> f64 {
    let near = crest * (-distance / NEAR_LEE_LENGTH.0).exp();
    relief_weight(Metre(0.0), Metre(near), Metre(crest), scale)
}

/// Calibration: the lee factor is fitted on the Olympics' rain shadow at
/// Sequim, 58 km behind the crest, with no windward weight:
/// `exp(−h / H_m) · exp(−h e^{−d/L_n} (1/k − 1) / H_m) = 0.133`.
#[test]
fn lee_factor_fits_the_olympics() {
    let (base, crest) = OLYMPICS;
    let (t, p, h) = at_crest(base, crest);
    let near = crest * (-SEQUIM_FROM_CREST / NEAR_LEE_LENGTH.0).exp();
    let k_fit = 1.0 / (1.0 + (h.0 * (1.0 / OLYMPICS_RATIO).ln() - crest) / near);
    println!(
        "Olympics: T_c {:.3} K, p_c {:.5} bar, H_m {:.4} km, near {near:.1} m, k_fit {k_fit:.5}",
        t.0,
        p.0,
        h.0 / KM,
    );
    assert!(
        (LEE_FACTOR - k_fit).abs() <= LEE_FACTOR_ROUNDING,
        "{LEE_FACTOR} vs {k_fit}"
    );
    let sequim = lee_behind(crest, SEQUIM_FROM_CREST, h);
    assert!(
        (sequim - OLYMPICS_RATIO).abs() < 1e-3,
        "Sequim's lee {sequim}"
    );
}

/// Source: the Southern Alps' lee bound holds with the fitted `k` at the
/// foot of the lee and at the far end of the transect, 60 km from the
/// crest line (the southern Andes' is printed: the page lists its
/// failure far from the crest as a departure).
#[test]
fn lee_factor_against_the_other_ranges() {
    let (base, crest, bound) = SOUTHERN_ALPS;
    let (t, _, h) = at_crest(base, crest);
    let windward = relief_weight(Metre(crest), Metre(0.0), Metre(0.0), h);
    for distance in [0.0, SOUTHERN_ALPS_PLAINS] {
        let alps = lee_behind(crest, distance, h) / windward;
        println!(
            "Southern Alps: T_c {:.3} K, H_m {:.4} km, {:.0} km: ratio {alps:.4} against < {bound}",
            t.0,
            h.0 / KM,
            distance / KM
        );
        assert!(alps < bound, "{distance} m: {alps} vs {bound}");
    }
}

/// Definition: just behind a crest the near and far heights are the same
/// shadow `h_r`, and the two-part lee is the one-part law
/// `exp(−h_r / (k H_m))`; with no near shadow left, it is Smith's
/// `exp(−h_r / H_m)`, one minus the drying ratio.
#[test]
fn the_two_parts_meet_the_one_part_law() {
    let scale = ANY_SCALE;
    for (rise, shadow) in [(0.0, 2430.0), (800.0, 1200.0), (0.0, 0.0)] {
        let windward = 1.0 + WINDWARD_GRADIENT * rise;
        let behind = relief_weight(Metre(rise), Metre(shadow), Metre(shadow), scale);
        let one_part = windward * (-shadow / (LEE_FACTOR * scale.0)).exp();
        assert!(
            (behind - one_part).abs() <= ROUND_OFF * one_part,
            "{behind} vs {one_part}"
        );
        let far = relief_weight(Metre(rise), Metre(0.0), Metre(shadow), scale);
        let drying = windward * (-shadow / scale.0).exp();
        assert!(
            (far - drying).abs() <= ROUND_OFF * drying,
            "{far} vs {drying}"
        );
    }
}

/// Definition: the near shadow's length is the drift `U (τ_c + τ_f)`, and
/// the near term alone fades by `e` over it.
#[test]
fn the_near_shadow_fades_over_the_drift() {
    let drift = DRIFT_WIND.0 * 2.0 * CLOUD_DELAY.0;
    assert!((NEAR_LEE_LENGTH.0 - drift).abs() < ROUND_OFF * drift);
    let scale = ANY_SCALE;
    let at = |d: f64| lee_behind(1000.0, d, scale) / (-1000.0 / scale.0).exp();
    let (crest, one, two) = (
        at(0.0).ln(),
        at(NEAR_LEE_LENGTH.0).ln(),
        at(2.0 * NEAR_LEE_LENGTH.0).ln(),
    );
    assert!(crest < one && one < two && two < 0.0);
    assert!(
        (one / crest - (-1.0_f64).exp()).abs() < 1e-9,
        "{one} {crest}"
    );
}

/// Definition: the inland decay is `exp(−d / L)` and the relief weight
/// `(1 + g h_w)` times the lee factor, a lee factor of 1 where the scale
/// height is not a positive length.
#[test]
fn decay_and_weight() {
    assert!((inland_decay(Metre(0.0)) - 1.0).abs() < ROUND_OFF);
    assert!((inland_decay(DECAY_LENGTH) - (-1.0_f64).exp()).abs() < ROUND_OFF);
    assert!(inland_decay(Metre(f64::INFINITY)).abs() < ROUND_OFF);
    let none = Metre(0.0);
    assert!((relief_weight(none, none, none, ONE_KM) - 1.0).abs() < ROUND_OFF);
    let windward = relief_weight(Metre(SOUTHERN_ALPS.1), none, none, ONE_KM);
    assert!(
        (windward - WINDWARD_AT_2_5_KM).abs() < ROUND_OFF,
        "{windward}"
    );
    for reach in [f64::INFINITY, f64::NAN, 0.0] {
        let w = relief_weight(none, ONE_KM, ONE_KM, Metre(reach));
        assert!((w - 1.0).abs() < ROUND_OFF, "reach {reach}: {w}");
    }
}
