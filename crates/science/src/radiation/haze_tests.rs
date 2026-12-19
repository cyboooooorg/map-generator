//! Tests of Titan's haze laid out by height against its sources (Wiki
//! study 87).

use super::*;
use crate::radiation::starlight::FROM_M;

/// Source: Huygens HASI rows between the points of [`HASI_KM_HPA`], (km,
/// hPa): `HASI_L4_ATMO_PROFILE_DESCEN.TAB` under 140 km,
/// `HASI_L4_ATMO_PROFILE_ENTRY.TAB` above (NASA PDS data set
/// HP-SSA-HASI-2-3-4-MISSION-V1.1).
const HASI_ROWS: [(f64, f64); 11] = [
    (5.0, 1141.24),
    (25.005, 369.32),
    (54.977, 56.88),
    (75.088, 21.14),
    (105.121, 8.18),
    (134.971, 3.65),
    (180.1236, 1.21608),
    (224.8273, 0.459404),
    (324.6629, 0.0611322),
    (450.537, 0.00488616),
    (549.6478, 0.000689324),
];

/// Calibration: how far, km, the profile may put a HASI row it was not
/// built on, 1.5 km: the `ln p` interpolation between points 10 to
/// 100 km apart (measured: 0.5 km at 225 km, 1.0 km at 550 km), under a
/// fortieth of the haze's 65 km scale height.
const ROW_TOLERANCE_KM: f64 = 1.5;

/// Source: the haze's total optical depth at 0.55 and 1.08 µm, 8 and 2.7
/// (Barnes et al. 2018, *AJ* 156, 247, doi:10.3847/1538-3881/aae519,
/// § 1, from Tomasko et al. 2008a; a secondary source): (m, depth).
const BARNES_DEPTHS: [(f64, f64); 2] = [(0.55e-6, 8.0), (1.08e-6, 2.7)];

/// Calibration: how far the laws' total may lie from [`BARNES_DEPTHS`],
/// a share, 5 %: Barnes et al. quote one or two digits (8 holds 7.5 to
/// 8.5, 6 %), and the laws fit Tomasko et al. 2008a's points with a
/// scatter of that order (Tomasko & West 2009, Fig. 12.4).
const BARNES_SHARE: f64 = 0.05;

/// Definition: Titan's surface pressure in Titan's profile, bar
/// ([`HASI_KM_HPA`]'s lowest row).
const SURFACE_BAR: f64 = 1.46645;

/// Definition: the pressures, bar, of 30 and 80 km in Titan's profile
/// ([`HASI_KM_HPA`]).
const AT_30_80_KM_BAR: (f64, f64) = (0.2721, 0.01779);

/// Source: the haze under 80 km at 0.6 µm, a wavelength of both tables:
/// its single scattering albedo there, 0.981 (Tomasko & West 2009, Fig.
/// 12.19), and its asymmetry factor, 0.81 (Figs. 12.20 and 12.21), as
/// [`ALBEDO`] and [`ASYMMETRY`] digitize them.
const AT_600_NM: (f64, f64, f64) = (0.6e-6, 0.981, 0.81);

/// Definition: the relative tolerance of single-precision optics.
const SINGLE: f64 = 1e-5;

/// The Rayleigh scale of a band at `lambda_m` (`starlight::rayleigh_scale`).
fn scale(lambda_m: f64) -> f64 {
    (REFERENCE_M / lambda_m).powi(4)
}

/// The haze's extinction, not scaled, above `p_bar` at `lambda_m`.
fn extinction_above(lambda_m: f64, p_bar: f64) -> f64 {
    let band = Band::at(lambda_m);
    let shape = Shape::above(p_bar);
    band.depth[0] * shape.under_30 + band.depth[1] * shape.from_30 + band.depth[2] * shape.above_80
}

#[test]
fn the_profile_puts_hasis_rows_at_their_altitudes() {
    for (km, hpa) in HASI_ROWS {
        let z = altitude_km(hpa / HPA_PER_BAR);
        assert!(
            (z - km).abs() < ROW_TOLERANCE_KM,
            "{hpa} hPa: {z} km against {km}"
        );
    }
    // Over Titan's surface pressure, 0 km; at no pressure, the top.
    assert_eq!(altitude_km(2.0 * SURFACE_BAR), 0.0);
    assert_eq!(altitude_km(0.0), f64::INFINITY);
}

/// The laws' total over Titan's surface is Barnes et al.'s, and each law
/// lies in its own span of heights.
#[test]
fn the_column_holds_the_disr_laws() {
    for (lambda_m, depth) in BARNES_DEPTHS {
        let total = extinction_above(lambda_m, SURFACE_BAR);
        assert!(
            (total / depth - 1.0).abs() < BARNES_SHARE,
            "{lambda_m}: {total} against {depth}"
        );
    }
    let lambda_m = AT_600_NM.0;
    let nm = lambda_m * NM_PER_M;
    let law = |(a, b): (f64, f64)| a * nm.powf(-b);
    let (at_30, at_80) = AT_30_80_KM_BAR;
    let above_80 = extinction_above(lambda_m, at_80);
    let above_30 = extinction_above(lambda_m, at_30);
    assert!(
        (above_80 / law(ABOVE_80_KM) - 1.0).abs() < 1e-6,
        "{above_80}"
    );
    let from_30 = above_30 - above_80;
    assert!(
        (from_30 / law(FROM_30_TO_80_KM) - 1.0).abs() < 1e-3,
        "{from_30}"
    );
    // Halfway up a span under 80 km, half of its law (linear in height).
    let at_55 = HASI_ROWS[2];
    let half = extinction_above(lambda_m, at_55.1 / HPA_PER_BAR) - above_80;
    let share = half / law(FROM_30_TO_80_KM);
    let expected = (80.0 - at_55.0) / 50.0;
    assert!(
        (share - expected).abs() < ROW_TOLERANCE_KM / 50.0,
        "{share} against {expected}"
    );
}

/// Above 80 km the haze's optical depth per km falls as `e^{−z/H}`,
/// `H` = 65 km up to 350 km, 48 km above 400 km.
#[test]
fn the_haze_above_80_km_falls_with_its_scale_heights() {
    let between = |a: f64, b: f64| Shape::at_km(a).above_80 - Shape::at_km(b).above_80;
    let low = between(100.0, 110.0) / between(200.0, 210.0);
    let expected = (100.0 / SCALE_HEIGHT_KM).exp();
    assert!(
        (low / expected - 1.0).abs() < 1e-5,
        "{low} against {expected}"
    );
    let top_h = SCALE_HEIGHT_FALL.2;
    let high = between(450.0, 460.0) / between(550.0, 560.0);
    let expected = (100.0 / top_h).exp();
    assert!(
        (high / expected - 1.0).abs() < 1e-5,
        "{high} against {expected}"
    );
    // All of it above 80 km, none past the grid.
    assert_eq!(Shape::at_km(80.0).above_80, 1.0);
    assert_eq!(Shape::at_km(GRID_TOP_KM + 1.0).above_80, 0.0);
}

/// The haze under 80 km at 0.6 µm, delta-scaled: each piece's absorption
/// `(1 − ω) τ`, scattering `ω (1 − g²) τ` and its `g / (1 + g)` times it,
/// `τ` each span's law.
#[test]
fn the_pieces_under_80_km_take_disrs_optics() {
    let (lambda_m, omega, g) = AT_600_NM;
    let nm = lambda_m * NM_PER_M;
    let law = |(a, b): (f64, f64)| a * nm.powf(-b);
    let (at_30, at_80) = AT_30_80_KM_BAR;
    let pieces = haze_pieces(
        1.0,
        &[(scale(lambda_m), 1.0)],
        &[0.0, at_80, at_30, SURFACE_BAR],
    );
    for (piece, tau) in [
        (pieces[1], law(FROM_30_TO_80_KM)),
        (pieces[2], law(UNDER_30_KM)),
    ] {
        let expected = [
            (1.0 - omega) * tau,
            omega * (1.0 - g * g) * tau,
            omega * (1.0 - g * g) * tau * g / (1.0 + g),
        ];
        for (x, y) in piece.iter().zip(expected) {
            assert!(
                (f64::from(*x) / y - 1.0).abs() < 1e-3,
                "{piece:?} against {expected:?}"
            );
        }
    }
    // Over 144 km the albedo is fixed: the absorption of two spans is in
    // the ratio of their optical depths (H = 65 km under 350 km).
    let pieces = haze_pieces(
        1.0,
        &[(scale(lambda_m), 1.0)],
        &[0.0, 0.2731e-3, 0.7836e-3, 1.940e-3],
    );
    let ratio = f64::from(pieces[2][0]) / f64::from(pieces[1][0]);
    let e = |km: f64| (-km / SCALE_HEIGHT_KM).exp();
    let expected = (e(160.0) - e(200.0)) / (e(200.0) - e(250.0));
    assert!(
        (ratio / expected - 1.0).abs() < 1e-4,
        "{ratio} against {expected}"
    );
}

/// The scaling of Joseph, Wiscombe & Weinman 1976: `τ' = (1 − ω g²) τ`,
/// `g' = g / (1 + g)`, the absorption kept; Rayleigh's `g` = 0 is not
/// scaled.
#[test]
fn the_delta_scaling_is_joseph_wiscombe_and_weinmans() {
    for (omega, g) in [(0.9, 0.0), (0.95, 0.8), (0.5, 0.7)] {
        let [absorbed, scattered, scattered_g] = delta_scaled(omega, g);
        assert!((absorbed - (1.0 - omega)).abs() < 1e-15);
        assert!((absorbed + scattered - (1.0 - omega * g * g)).abs() < 1e-15);
        if g > 0.0 {
            assert!((scattered_g / scattered - g / (1.0 + g)).abs() < 1e-15);
        } else {
            assert_eq!([scattered, scattered_g], [omega, 0.0]);
        }
    }
}

/// The holds of calibrations C1 and C2, and Hirtzig et al. 2013's checks
/// (§ 4.1): the stratosphere's albedo 0.94 at 1.28 µm, 0.92 at 1.58 µm,
/// and 0.5 ± 0.1 past 3 µm.
#[test]
fn the_tables_hold_their_ends_and_meet_hirtzig() {
    assert_eq!(
        table(&ALBEDO, FROM_M * UM_PER_M),
        (ALBEDO[0].1, ALBEDO[0].2)
    );
    assert_eq!(
        table(&ASYMMETRY, FROM_M * UM_PER_M),
        (ASYMMETRY[0].1, ASYMMETRY[0].2)
    );
    let last = ASYMMETRY[ASYMMETRY.len() - 1];
    assert_eq!(table(&ASYMMETRY, 4.0), (last.1, last.2));
    for (um, omega) in [(1.28, 0.94), (1.58, 0.92)] {
        let above = table(&ALBEDO, um).0;
        assert!((above - omega).abs() < 0.01, "{um}: {above}");
    }
    let past_3: Vec<f64> = ALBEDO.iter().filter(|r| r.0 > 3.0).map(|r| r.1).collect();
    let mean = past_3.iter().sum::<f64>() / past_3.len() as f64;
    assert!((mean - 0.5).abs() < 0.1, "{mean}");
}

/// Calibrations C4 and C5: a column whose ground lies higher holds the
/// haze above its ground only, an air thicker than Titan's none under
/// Titan's surface pressure, and the haze above the top lies in the top
/// piece.
#[test]
fn the_haze_is_cut_at_the_ground_and_lumped_at_the_top() {
    let band = [(scale(AT_600_NM.0), 1.0)];
    let titan = haze_pieces(1.0, &band, &[0.0, 0.1, 0.5, SURFACE_BAR]);
    let higher = haze_pieces(1.0, &band, &[0.0, 0.1, 0.5]);
    assert_eq!(&titan[..2], &higher[..]);
    let thicker = haze_pieces(1.0, &band, &[0.0, SURFACE_BAR, 2.0 * SURFACE_BAR]);
    assert_eq!(thicker[1], [0.0; 3]);
    let lumped = haze_pieces(1.0, &band, &[0.0, 0.5]);
    for q in 0..3 {
        let sum = f64::from(titan[0][q]) + f64::from(titan[1][q]);
        assert!((f64::from(lumped[0][q]) / sum - 1.0).abs() < SINGLE, "{q}");
    }
    // A haze of no strength lays nothing.
    assert!(
        haze_pieces(0.0, &band, &[0.0, 0.5])
            .iter()
            .all(|p| *p == [0.0; 3])
    );
}

/// Definition: the steps in `ln p` of the infrared haze's sum over the
/// haze above 80 km, 1.8e-4 each from 80 km to [`INFRARED_TOP_BAR`].
const INFRARED_STEPS: usize = 140_000;

/// Definition: the relative tolerance of that midpoint sum: the rate
/// jumps at 30 and 80 km, an error of a step's share there.
const INFRARED_SUM: f64 = 1e-3;

/// Definition: the top, bar, of the infrared haze's sum (the steps of
/// [`INFRARED_STEPS`] reach it).
const INFRARED_TOP_BAR: f64 = 1e-12;

/// Definition: a pressure, bar, inside Titan's haze.
const INSIDE_BAR: f64 = 0.1;

/// Source: Anderson & Samuelson 2011's haze absorption at 160 cm⁻¹ and
/// 77.5 km, cm⁻¹, 0.572 × 10⁻⁹ (their Fig. 11, as `FAR_INFRARED` reads
/// it).
const ANDERSON_AT_77_KM: f64 = 0.572e-9;

#[test]
fn the_infrared_haze_takes_its_anchors() {
    // Summed over `ln p` above 80 km, the infrared haze at 160 cm⁻¹ is
    // DISR's extinction at 1.583 µm over Anderson & Samuelson's 70.
    let (_, at_80) = AT_30_80_KM_BAR;
    let span = (at_80 / INFRARED_TOP_BAR).ln();
    let h = span / INFRARED_STEPS as f64;
    let sum: f64 = (0..INFRARED_STEPS)
        .map(|i| at_80 * (-(i as f64 + 0.5) * h).exp())
        .map(|p| infrared_per_ln_p(1.0, p) * h)
        .sum();
    let expected = extinction_above(INFRARED_REFERENCE_M, at_80) / INFRARED_RATIO;
    assert!(
        (sum / expected - 1.0).abs() < INFRARED_SUM,
        "{sum} against {expected}"
    );
    // Between 30 and 80 km it is their absorption at 77.5 km, the law
    // there spreading its extinction evenly.
    for z in [40.0, 70.0, 77.5] {
        let per_cm = at_km(z) / CM_PER_KM;
        assert!(
            (per_cm / ANDERSON_AT_77_KM - 1.0).abs() < 1e-3,
            "{z} km: {per_cm}"
        );
    }
    // At 1090 cm⁻¹ and 200 km, Vinatier et al.'s.
    let (nu, z, vinatier) = VINATIER_ABSORPTION;
    let model = at_km(z) / CM_PER_KM * infrared_share(nu);
    assert!(
        (model / vinatier - 1.0).abs() < 1e-9,
        "{model} against {vinatier}"
    );
    // The strength scales it; none under Titan's surface or in a
    // hazeless air.
    let at = INSIDE_BAR;
    let half = infrared_per_ln_p(0.5, at) / infrared_per_ln_p(1.0, at);
    assert!((half - 0.5).abs() < 1e-12, "{half}");
    assert_eq!(infrared_per_ln_p(1.0, 2.0 * SURFACE_BAR), 0.0);
    assert_eq!(infrared_per_ln_p(0.0, at), 0.0);
}

/// Source: Anderson & Samuelson 2011's tholin curve (Fig. 11, dashed),
/// (cm⁻¹, 10⁻⁹ cm⁻¹), digitized where it stands alone, as
/// [`FAR_INFRARED`].
const THOLIN_CURVE: [(f64, f64); 7] = [
    (101.0, 0.110),
    (150.0, 0.173),
    (200.0, 0.212),
    (251.0, 0.243),
    (298.0, 0.267),
    (348.0, 0.321),
    (580.0, 0.790),
];

/// Source: the read of [`THOLIN_CURVE`], 0.01 (as [`FAR_INFRARED`]'s
/// where curves cross).
const THOLIN_READ: f64 = 0.01;

/// Source: the centre of the haze's broad far-infrared feature, cm⁻¹,
/// about 140 (Anderson & Samuelson 2011, § 4).
const FEATURE_CM: f64 = 140.0;

#[test]
fn the_infrared_shape_is_anderson_and_samuelsons() {
    // The shape is 1 at 160 cm⁻¹.
    let at_160 = infrared_share(INFRARED_REFERENCE_CM);
    assert!((at_160 - 1.0).abs() < 1e-12, "{at_160}");
    // The far-infrared feature peaks near 140 cm⁻¹.
    let far_peak = (2..=40)
        .map(|i| 10.0 * i as f64)
        .max_by(|a, b| infrared_share(*a).total_cmp(&infrared_share(*b)))
        .expect("points");
    assert_eq!(far_peak, FEATURE_CM);
    // Khare et al.'s tholin in the small-particle limit is their dashed
    // curve.
    for (nu, curve) in THOLIN_CURVE {
        let model = THOLIN_SCALE * tholin(nu) / tholin(THOLIN_SCALE_CM);
        assert!(
            (model - curve).abs() < THOLIN_READ,
            "{nu}: {model} against {curve}"
        );
    }
    // Past Fig. 11, the tholin curve, joined within the figure's error
    // bars (0.05 to 0.08) at 560 cm⁻¹.
    let last = FAR_INFRARED[FAR_INFRARED.len() - 1];
    let joined = THOLIN_SCALE * tholin(last.0) / tholin(THOLIN_SCALE_CM);
    // Source: the figure's smallest 1σ error bar, 0.05.
    assert!((joined - last.1).abs() < 0.05 + THOLIN_READ, "{joined}");
    // The shape continues across 560 cm⁻¹ (C6).
    let step = infrared_share(last.0 + 1e-6) / infrared_share(last.0);
    let joined_share = joined / last.1;
    assert!(
        (step - joined_share).abs() < 1e-6,
        "{step} against {joined_share}"
    );
}

/// Source: the nitrile ice cloud's normal optical depth at 160 cm⁻¹,
/// 0.0054, Anderson & Samuelson 2011's at 15°S as Bézard, Vinatier &
/// Achterberg 2018 (*Icarus* 302, 437, § 3.2) take it.
const BEZARD_ICE_DEPTH: f64 = 0.0054;

/// Definition: the steps in `ln p` of the ice's sum over Titan's
/// profile, from its surface to [`INFRARED_TOP_BAR`].
const ICE_STEPS: usize = 20_000;

/// Definition: a pressure, bar, below the ice cloud (about 10 km up).
const UNDER_ICE_BAR: f64 = 0.875;

/// The pressure, bar, at the ice cloud's peak, from Titan's profile
/// ([`HASI_KM_HPA`], `ln p` linear in altitude between two points).
fn ice_peak_bar() -> f64 {
    let (peak_km, _) = ICE_CLOUD_KM;
    let at = HASI_KM_HPA
        .windows(2)
        .position(|w| peak_km <= w[1].0)
        .expect("inside the profile");
    let ((z0, p0), (z1, p1)) = (HASI_KM_HPA[at], HASI_KM_HPA[at + 1]);
    let f = (peak_km - z0) / (z1 - z0);
    (p0.ln() + f * (p1 / p0).ln()).exp() / HPA_PER_BAR
}

/// Definition: pressures, bar, at which the columns above are checked:
/// the climate's column top on Titan (`column`'s `TOP_BAR`, under 1e-3
/// of its surface), near the ice's peak, inside the haze, and deep down.
const ABOVE_CHECKS_BAR: [f64; 4] = [super::super::column::TOP_BAR, 0.014, INSIDE_BAR, 1.0];

#[test]
fn the_columns_above_are_the_profiles() {
    // The haze's and the ice's absorption above a pressure are the
    // midpoint sums of their rates per `ln p` over every level higher in
    // Titan's profile, read at the sum's own nodes.
    let deepest = ABOVE_CHECKS_BAR[ABOVE_CHECKS_BAR.len() - 1];
    let h = (deepest / INFRARED_TOP_BAR).ln() / INFRARED_STEPS as f64;
    let nodes = ABOVE_CHECKS_BAR.map(|p| ((p / INFRARED_TOP_BAR).ln() / h).round() as usize);
    let (mut haze, mut ice, mut next) = (0.0, 0.0, 0);
    for i in 0..INFRARED_STEPS {
        let p = INFRARED_TOP_BAR * ((i as f64 + 0.5) * h).exp();
        haze += infrared_per_ln_p(1.0, p) * h;
        ice += ice_per_ln_p(1.0, p) * h;
        if next < nodes.len() && i + 1 == nodes[next] {
            let at = INFRARED_TOP_BAR * (nodes[next] as f64 * h).exp();
            let (h_above, i_above) = (infrared_above(1.0, at), ice_above(1.0, at));
            assert!(
                (h_above / haze - 1.0).abs() < INFRARED_SUM,
                "{at} bar: {h_above} against {haze}"
            );
            assert!(
                (i_above - ice).abs() < INFRARED_SUM * BEZARD_ICE_DEPTH,
                "{at} bar: {i_above} against {ice}"
            );
            next += 1;
        }
    }
    assert_eq!(next, nodes.len());
    // No haze, none above; the whole column above the surface.
    assert_eq!(infrared_above(0.0, INSIDE_BAR), 0.0);
    assert_eq!(ice_above(0.0, INSIDE_BAR), 0.0);
    let whole = ice_above(1.0, 2.0 * SURFACE_BAR);
    assert!(
        (whole / BEZARD_ICE_DEPTH - 1.0).abs() < INFRARED_SUM,
        "{whole}"
    );
}

/// Calibration: how far, as a share, a pressure written by hand may lie
/// from the ice's peak in Titan's profile, a tolerance with no source:
/// 0.014 bar was rounded from 13.95 hPa.
const ICE_PEAK_SHARE: f64 = 0.02;

#[test]
fn the_spectrums_ice_peak_is_the_ices() {
    // `spectrum_tests.rs` tests the fast spectrum against its reference at
    // a pressure it writes by hand: it is the ice's peak, within 2 %.
    let written = super::super::spectrum::tests::ICE_PEAK_BAR;
    let peak = ice_peak_bar();
    assert!(
        (written / peak - 1.0).abs() < ICE_PEAK_SHARE,
        "{written} against {peak}"
    );
}

#[test]
fn the_nitrile_ice_takes_bezards_depth() {
    // Summed over `ln p`, Titan's ice is Bézard et al.'s 0.0054 at 160 cm⁻¹.
    let span = (SURFACE_BAR / INFRARED_TOP_BAR).ln();
    let h = span / ICE_STEPS as f64;
    let sum: f64 = (0..ICE_STEPS)
        .map(|i| SURFACE_BAR * (-(i as f64 + 0.5) * h).exp())
        .map(|p| ice_per_ln_p(1.0, p) * h)
        .sum();
    assert!(
        (sum / BEZARD_ICE_DEPTH - 1.0).abs() < 1e-3,
        "{sum} against {BEZARD_ICE_DEPTH}"
    );
    // It peaks at 87.5 km and is nothing far under it, at Titan's surface
    // or in a hazeless air; the strength scales it.
    let (peak_km, _) = ICE_CLOUD_KM;
    assert!((altitude_km(ice_peak_bar()) - peak_km).abs() < 1e-6);
    assert!(ice_per_ln_p(1.0, UNDER_ICE_BAR) < 1e-12);
    assert_eq!(ice_per_ln_p(1.0, 2.0 * SURFACE_BAR), 0.0);
    assert_eq!(ice_per_ln_p(0.0, INSIDE_BAR), 0.0);
    let half = ice_per_ln_p(0.5, ice_peak_bar()) / ice_per_ln_p(1.0, ice_peak_bar());
    assert!((half - 0.5).abs() < 1e-12, "{half}");
    // Its shape is 1 at 160 cm⁻¹, and nothing outside 72 to 323 cm⁻¹ (C9).
    assert!((ice_share(INFRARED_REFERENCE_CM) - 1.0).abs() < 1e-12);
    let (first, last) = (ICE_SHAPE[0].0, ICE_SHAPE[ICE_SHAPE.len() - 1].0);
    assert_eq!(ice_share(first), 0.0);
    assert!(ice_share(last) > 0.0);
    assert_eq!(ice_share(last + 1.0), 0.0);
}
