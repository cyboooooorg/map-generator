//! Tests of the column past the longwave table ([`beyond`]): how it
//! splits the black body, its scattering-only visible, and a hot steam
//! column's window, closed past 1600 K (Goldblatt et al. 2013).

use super::super::{Profile, Scratch, radiate, with_column};
use super::*;
use crate::constants::{STANDARD_GRAVITY, STEFAN_BOLTZMANN};
use crate::radiation::gases::PartialPressures;
use crate::radiation::spectrum::reference::planck_between;
use crate::radiation::spectrum::{BANDS, TAIL};

/// Source: the black body's share at wavelengths under `λ`, `F(0→λT)`,
/// at `λT` = 2000, 3000, 4000 and 6000 µm·K (Incropera, DeWitt, Bergman
/// & Lavine 2007, *Fundamentals of Heat and Mass Transfer*, 6th ed.,
/// Table 12.1): with `λ` = 2 µm, the share past 5000 cm⁻¹ of a black body
/// at 1000, 1500, 2000 and 3000 K.
const SHARES_PAST_2_UM: [(f64, f64); 4] = [
    (1000.0, 0.066_728),
    (1500.0, 0.273_232),
    (2000.0, 0.480_877),
    (3000.0, 0.737_818),
];

/// Definition: the tolerance on [`SHARES_PAST_2_UM`], 5e-5: the table
/// strays from Planck's law with CODATA 2018's second radiation constant
/// (`constants`) by up to 2.9e-5 (at 6000 µm·K, where the series of
/// Planck's integral gives 0.737 789; derived), and [`TRANSPARENT_AIR`]
/// scatters back up to [`TOTAL_TOLERANCE`].
const SHARE_TOLERANCE: f64 = 5e-5;

/// Definition: how far from `σT⁴` the whole column of
/// [`TRANSPARENT_AIR`] may send out, a share, 1e-5: its 1 mbar of
/// nitrogen, a Rayleigh depth of 1e-4 at 550 nm, scatters back under
/// 1e-5 of the light past 0.6 µm (4 % of the black body at 3000 K), and
/// absorbs less of the longwave bins.
const TOTAL_TOLERANCE: f64 = 1e-5;

/// Definition: an air that hardly absorbs nor scatters, 1 mbar of
/// nitrogen (no line of the shortwave table, its pairs negligible).
const TRANSPARENT_AIR: PartialPressures = PartialPressures {
    n2: 1e-3,
    co2: 0.0,
    h2o: 0.0,
    ch4: 0.0,
    nh3: 0.0,
    so2: 0.0,
    o2: 0.0,
    ar: 0.0,
};

/// Each band of `gases`'s column over a black ground at `surface_k`,
/// clear, on Earth's gravity, from [`radiate`].
fn bands(gases: &PartialPressures, surface_k: f64) -> [f64; BANDS] {
    let mut scratch = Scratch::new();
    with_column(
        gases,
        surface_k,
        0.0,
        STANDARD_GRAVITY.0,
        Profile::CLEAR,
        None,
        |c| radiate(c, &mut scratch),
    )
    .expect("an air")
}

#[test]
fn a_transparent_air_sends_the_black_bodys_share_past_2_um() {
    for (t, share) in SHARES_PAST_2_UM {
        let out = bands(&TRANSPARENT_AIR, t);
        let black = STEFAN_BOLTZMANN * t.powi(4);
        let tail = out[TAIL] / black;
        let total = out.iter().sum::<f64>() / black;
        println!("{t} K: past 2 µm {tail:.7} (Incropera {share}), all {total:.7}");
        assert!((tail - share).abs() < SHARE_TOLERANCE, "{t} K: {tail}");
        // Nothing counted twice nor left out: the whole black body.
        assert!((total - 1.0).abs() < TOTAL_TOLERANCE, "{t} K: {total}");
    }
}

/// Definition: the nitrogen of a column that only scatters past 2 µm,
/// 10 bar (no line of the shortwave table; a Rayleigh depth of about 1
/// at 550 nm).
const SCATTERING_AIR: PartialPressures = PartialPressures {
    n2: 10.0,
    ..TRANSPARENT_AIR
};

/// Definition: the surface of [`SCATTERING_AIR`]'s column, K, at which
/// 4 % of the black body lies past 0.6 µm (derived from Planck's law).
const SCATTERING_SURFACE_K: f64 = 3000.0;

#[test]
fn past_0_6_um_the_air_only_scatters() {
    // Nitrogen absorbs nothing past 2 µm: the near infrared is the
    // ground's, and past 0.6 µm each band of the star's lets it out
    // through a conservative two-stream layer of its Rayleigh depth,
    // `1 / (1 + (D/2) τ)` (Meador & Weaver 1980).
    let t = SCATTERING_SURFACE_K;
    let tau = rayleigh_depth_550(&SCATTERING_AIR, STANDARD_GRAVITY.0);
    let table = &*SHORTWAVE;
    let top = *table.edges_cm.last().expect("edges");
    let mut expected = planck_between(SPECTRUM_TOP_CM, top, t);
    let visible = starlight::BANDS - table.bins;
    for band in 0..visible {
        let (lo, hi) = (
            wavenumber_cm(band_edge_m(band + 1)),
            wavenumber_cm(band_edge_m(band)),
        );
        let through = 1.0 / (1.0 + 0.5 * DIFFUSIVITY * tau * rayleigh_scale(band));
        expected += planck_between(lo, hi, t) * through;
    }
    let past = wavenumber_cm(band_edge_m(0));
    let rest = STEFAN_BOLTZMANN * t.powi(4) - planck_between(0.0, past, t);
    expected += rest / (1.0 + 0.5 * DIFFUSIVITY * tau * rayleigh_scale(0));
    let tail = bands(&SCATTERING_AIR, t)[TAIL];
    let clear = STEFAN_BOLTZMANN * t.powi(4) - planck_between(0.0, SPECTRUM_TOP_CM, t);
    println!("τ_R {tau:.4}: past 2 µm {tail:.2} W/m², expected {expected:.2}, clear {clear:.2}");
    // The parts left out of the sum, under NEGLIGIBLE of σT⁴, are clear.
    let floor = NEGLIGIBLE * STEFAN_BOLTZMANN * t.powi(4);
    assert!((tail - expected).abs() < floor, "{tail} vs {expected}");
    assert!(
        tail < clear - 1e3 * floor,
        "the air scatters: {tail} vs {clear}"
    );
}

/// Source: the steam column of Lichtenberg et al. 2021's and Boukrouche,
/// Lichtenberg & Pierrehumbert 2021's runaways, 260 bar of water on 1 g
/// (Boukrouche et al. 2021, *ApJ* 919, 130, doi:10.3847/1538-4357/ac1345,
/// § 4.2); the column caps it at 70 bar (`STEAM_MAX_BAR`).
const RUNAWAY_STEAM_BAR: f64 = 260.0;

/// Source: the two magma-ocean grounds of Boukrouche et al. 2021's
/// § 4.2 (2300 and 3000 K), past Goldblatt et al. 2013's 1600 K.
const HOT_GROUNDS_K: [f64; 2] = [2300.0, 3000.0];

/// Calibration: the share of the ground's black-body light past 2 µm
/// that may reach space through the steam column, 1 %: a loose ceiling
/// that guards against the window reopening (it catches the old open
/// window, 1.9 % at 3000 K, though not its 0.67 % at 2300 K). The
/// literature lets out far less: Goldblatt et al. 2013 (*Nature Geosci.*
/// 6, 661, doi:10.1038/ngeo1892; line by line, HITEMP2010 to
/// 30 000 cm⁻¹): past a surface of about 1600 K "No surface radiation
/// escapes directly to space"; Lichtenberg et al. 2021 (*JGR Planets*
/// 126, e2020JE006711, SOCRATES, 260 bar) send out 282.5 W/m² in all at
/// 2000 K, about 0.065 % of this test's denominator (the black body
/// below 2 µm, `F(0 → 4000 µm K) = 0.4809` of `σ (2000 K)⁴`). The column
/// lets out more than the literature (0.13 % at 2300 K, 1.22e3 W/m², and
/// 0.54 % at 3000 K on #955's table, 0.6 µm, 9 g-points), because the
/// table lacks water's hot lines and its lines below 0.6 µm (#781):
/// tighten the bound when #781 lands. No published transmission of a
/// 70 bar column exists. Wiki study 41, correction of 2026-12-06, which
/// also says why Boukrouche et al.'s `SCFF` (one grey band tuned to
/// SOCRATES' outgoing flux) is no floor.
const STEAM_WINDOW_SHARE: f64 = 0.01;

#[test]
fn a_hot_steam_column_keeps_its_surface_light_in_past_2_um() {
    // The ground's light past 2 µm that reaches space through the clear
    // sky ([`Sent::ground`]: the near infrared's transmission from the
    // ground, and past 0.6 µm the Rayleigh transmission), not the air's
    // emission, against the ground's black body past 2 µm.
    let steam = PartialPressures {
        h2o: RUNAWAY_STEAM_BAR,
        n2: 0.0,
        ..TRANSPARENT_AIR
    };
    let mut ws = Workspace::new();
    for t in HOT_GROUNDS_K {
        let sent = with_column(
            &steam,
            t,
            0.0,
            STANDARD_GRAVITY.0,
            Profile::CLEAR,
            None,
            |c| sent(c, &mut ws),
        )
        .expect("an air");
        let black = STEFAN_BOLTZMANN * t.powi(4) - planck_between(0.0, SPECTRUM_TOP_CM, t);
        println!(
            "{t} K: the ground's light past 2 µm {:.4e} W/m² (all {:.4e}), {:.2e} of its black body",
            sent.ground,
            sent.total,
            sent.ground / black
        );
        assert!(sent.ground <= STEAM_WINDOW_SHARE * black, "{t} K: {sent:?}");
        assert!(sent.ground <= sent.total, "{t} K: {sent:?}");
    }
}
