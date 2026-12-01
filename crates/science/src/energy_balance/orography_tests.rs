use super::*;
use crate::constants::{MOLAR_GAS_CONSTANT, STANDARD_GRAVITY};
use crate::energy_balance::diffusion::EARTH_AIR;
use crate::energy_balance::moisture::latent_heat;
use crate::radiation::column::{moist_ascent, moist_lapse_rate};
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
/// the map will do", item 4, and "What the engine settled").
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

/// Source: the southern Andes' observed bound on the lee-to-windward ratio,
/// under 0.050 (under 300 mm in Argentina against 6000 mm on the Chilean
/// coast; Smith & Evans), with the measured 2.0 km crest and the page's
/// illustrative 280 K base (`docs/science/precipitation.md`,
/// "Calibrations", the fit table), as `(K, m, bound)`.
const SOUTHERN_ANDES: (f64, f64, f64) = (280.0, 2000.0, 0.050);

/// Definition: how far [`LEE_FACTOR`] may lie from the fit, half a unit
/// of its third decimal.
const LEE_FACTOR_ROUNDING: f64 = 5e-4;

/// Definition: the windward weight at the top of a 2.5 km rise with no
/// shadow, `1 + 0.56e-3 · 2500 = 2.40` (the page's fit table).
const WINDWARD_AT_2_5_KM: f64 = 2.40;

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

/// Definition: the scale height is `1 / ((α − 1/T) Γ_m)` with the
/// engine's own latent heat and saturated adiabat.
#[test]
fn scale_height_follows_its_formula() {
    for (t, _, study) in STUDY_SCALE_HEIGHTS {
        let gamma = moist_lapse_rate(&EARTH_AIR, Kelvin(t), SURFACE, STANDARD_GRAVITY);
        let h = saturation_scale_height(&EARTH_AIR, Kelvin(t), SURFACE, STANDARD_GRAVITY);
        let expected = by_hand(t, gamma);
        println!(
            "{t} K: H_m = {:.3} km (Γ_m {:.3} K/km), the study's {study} km",
            h.0 / KM,
            gamma * KM
        );
        assert!(
            (h.0 / expected - 1.0).abs() < ROUND_OFF,
            "{t} K: {} m vs {expected} m",
            h.0
        );
    }
}

/// Source: study 44's scale heights follow from its formula and its own
/// `Γ_m`, with the latent heat of the condensate (sublimation's at
/// 273 K): PR 1's "about 2.45 km" at 273 K took `L_v` there.
#[test]
fn study_scale_heights_follow_from_their_lapse_rates() {
    for (t, gamma, study) in STUDY_SCALE_HEIGHTS {
        let h = by_hand(t, gamma / KM) / KM;
        println!("{t} K: {h:.4} km from Γ_m {gamma} K/km, the study's {study} km");
        assert!(
            (h - study).abs() <= STUDY_ROUNDING_KM,
            "{t} K: {h} km vs {study} km"
        );
    }
}

/// Calibration: the lee factor is fitted on the Olympics' rain shadow,
/// `exp(−h / (k H_m(T_c))) = 0.133` with no windward weight.
#[test]
fn lee_factor_fits_the_olympics() {
    let (base, crest) = OLYMPICS;
    let (t, p, h) = at_crest(base, crest);
    let k_fit = crest / (h.0 * (1.0 / OLYMPICS_RATIO).ln());
    println!(
        "Olympics: T_c {:.3} K, p_c {:.5} bar, H_m {:.4} km, k_fit {k_fit:.5}, k H_m {:.4} km",
        t.0,
        p.0,
        h.0 / KM,
        k_fit * h.0 / KM
    );
    assert!(
        (LEE_FACTOR - k_fit).abs() <= LEE_FACTOR_ROUNDING,
        "{LEE_FACTOR} vs {k_fit}"
    );
}

/// Source: the Southern Alps' lee bound holds with the fitted `k` (the
/// southern Andes' is printed: the page lists its failure as a
/// departure).
#[test]
fn lee_factor_against_the_other_ranges() {
    let (base, crest, bound) = SOUTHERN_ALPS;
    let (t, _, h) = at_crest(base, crest);
    let reach = Metre(LEE_FACTOR * h.0);
    let alps = relief_weight(Metre(0.0), Metre(crest), reach)
        / relief_weight(Metre(crest), Metre(0.0), reach);
    println!(
        "Southern Alps: T_c {:.3} K, H_m {:.4} km, ratio {alps:.4} against < {bound}",
        t.0,
        h.0 / KM
    );
    let (base, crest, andes_bound) = SOUTHERN_ANDES;
    let (t, _, h) = at_crest(base, crest);
    let andes = relief_weight(Metre(0.0), Metre(crest), Metre(LEE_FACTOR * h.0));
    println!(
        "Southern Andes: T_c {:.3} K, H_m {:.4} km, ratio {andes:.4} against < {andes_bound}",
        t.0,
        h.0 / KM
    );
    assert!(alps < bound, "{alps} vs {bound}");
}

/// Definition: the inland decay is `exp(−d / L)` and the relief weight
/// `(1 + g h_w) exp(−h_r / reach)`, a lee factor of 1 where the reach is
/// not a positive length.
#[test]
fn decay_and_weight() {
    assert!((inland_decay(Metre(0.0)) - 1.0).abs() < ROUND_OFF);
    assert!((inland_decay(DECAY_LENGTH) - (-1.0_f64).exp()).abs() < ROUND_OFF);
    assert!(inland_decay(Metre(f64::INFINITY)).abs() < ROUND_OFF);
    assert!((relief_weight(Metre(0.0), Metre(0.0), ONE_KM) - 1.0).abs() < ROUND_OFF);
    let windward = relief_weight(Metre(SOUTHERN_ALPS.1), Metre(0.0), ONE_KM);
    assert!(
        (windward - WINDWARD_AT_2_5_KM).abs() < ROUND_OFF,
        "{windward}"
    );
    for reach in [f64::INFINITY, f64::NAN, 0.0] {
        let w = relief_weight(Metre(0.0), ONE_KM, Metre(reach));
        assert!((w - 1.0).abs() < ROUND_OFF, "reach {reach}: {w}");
    }
}
