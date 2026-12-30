//! The sulphuric acid deck and the methane haze: the veils that hide a
//! body's surface from starlight (ported from `legacy-final`'s
//! `planet/albedo.rs`, `sulphuric_deck` and `haze`, with their
//! constants). Their consumer is the shortwave budget of PR 2b-2. The
//! haze's strength scales Titan's haze laid by height
//! ([`super::haze`], issue #750), which replaced the legacy's single
//! slab of fitted reflectance and absorption.

use super::gases::PartialPressures;
use crate::units::{Bar, Fraction, Kelvin};

/// Source: the Bond albedo of Venus's sulphuric acid deck, 0.76 (Haus et
/// al. 2016, *Icarus* 272, 178-205, doi:10.1016/j.icarus.2016.02.048,
/// value confirmed by the audit, Wiki study 19; the legacy's DOI was
/// wrong; Pioneer Venus gave 0.80 +- 0.02, NASA's fact sheet 0.77). Its
/// only body: the deck hides all below it.
pub(crate) const DECK_ALBEDO: f64 = 0.76;

/// Calibration: least SO₂, bar, that makes a sulphuric deck. Venus holds
/// 1.4e-2 bar near its surface (150 ppm of 92 bar), ten times more. What
/// was searched and not found: an observed threshold; the sourced route
/// is the H₂SO₄-H₂O condensation (Zeleznik 1991, Dai et al. 2022), not
/// done (`docs/science/radiative-transfer.md`, "The cloud's water, the
/// deck and the haze").
const DECK_SO2_BAR: f64 = 1.0e-3;

/// Calibration: least surface temperature, K, at which a deck forms, the
/// melting point of ice. What was searched and not found: a physical
/// onset for an acid cloud from the surface temperature (Venus's cloud
/// base sits near 350 K; the sourced route is the H₂SO₄-H₂O saturation
/// curve, as for [`DECK_SO2_BAR`]).
const DECK_MIN_K: f64 = 273.15;

/// Calibration: warming, K, over which a deck grows from none at
/// [`DECK_MIN_K`] to whole. A numerical width, not physics, so no data
/// exists for it: a deck that appeared whole at one temperature would
/// leave the albedo's fixed point no balance between a warm clear sky and
/// a cold decked one; spread over 40 K the deck moves the temperature it
/// derives by less than the step it takes, so that the damped fixed point
/// converges. Venus's 737 K is far past it.
const DECK_ONSET_K: f64 = 40.0;

/// Calibration: methane, bar, at which a haze reaches `1 - 1/e` of its
/// strength. Titan's 1.5 to 5.65 % of 1.467 bar (0.02 to 0.08 bar; Niemann
/// et al. 2010, doi:10.1029/2010JE003659) make a thick haze, an Earth's
/// trace none. What was searched and not found: the haze's optical depth
/// as a function of the methane in any source (Tomasko et al. 2008a give
/// Titan's haze by altitude, [`super::haze`], at Titan's methane only).
const HAZE_CH4_BAR: f64 = 0.01;

/// Source: the ratio of methane to CO₂ under which an air holds no haze,
/// 0.1: in Arney et al. 2016's photochemical-climate model of the Archean
/// Earth (*Astrobiology* 16, 873, doi:10.1089/ast.2015.1422,
/// arXiv:1610.04515, § 3, p. 26 of the preprint), "the insignificant haze
/// present in the CH4/CO2 = 0.1 atmosphere is spectrally
/// indistinguishable from an atmosphere with no haze".
pub(super) const HAZE_ONSET_CH4_PER_CO2: f64 = 0.1;

/// Source: the ratio of methane to CO₂ at which the haze is thick, 0.2:
/// "a 'thick' haze refers to the haze at a CH4/CO2 ratio ~ 0.2" (Arney et
/// al. 2016, § 3, p. 27); past it "the haze thickness … stabilizes
/// because UV self-shielding inhibits methane photolysis", "a maximum
/// haze optical thickness" (§ 3.1, pp. 27-28). Trainer et al. 2006's
/// laboratory production agrees in kind (*PNAS* 103, 18035,
/// doi:10.1073/pnas.0608561103): at a C/O of 0.6 (this ratio, C/O =
/// (1 + r) / 2) it is "a factor of 0.1, as compared with CH4-only
/// production" (p. 18041), 1.5 times it at a C/O of 1 (Fig. 6).
///
/// Calibration (Wiki study 87 § 1): Arney et al.'s thick haze is taken as
/// the haze's whole strength, and the haze grows linearly in the ratio
/// from [`HAZE_ONSET_CH4_PER_CO2`] to this; they give no table between
/// (their Fig. 4 shows a steep rise). Searched: Trainer et al. 2004 and
/// 2006, Arney et al. 2016.
pub(super) const HAZE_THICK_CH4_PER_CO2: f64 = 0.2;

/// Share of the disc under a sulphuric acid deck, 0 to 1, over a surface
/// at `t_k` whose air holds `so2_bar` of SO₂ after the washing out. None
/// under [`DECK_SO2_BAR`] or [`DECK_MIN_K`]; past them it grows linearly
/// over [`DECK_ONSET_K`].
pub(crate) fn deck_share(t_k: f64, so2_bar: f64) -> f64 {
    if so2_bar < DECK_SO2_BAR {
        return 0.0;
    }
    ((t_k - DECK_MIN_K) / DECK_ONSET_K).clamp(0.0, 1.0)
}

/// Share of the disc under a sulphuric acid deck over a surface at
/// `surface` whose air holds `so2` of SO₂. See [`deck_share`].
pub fn sulphuric_deck(surface: Kelvin, so2: Bar) -> Fraction {
    Fraction::new(deck_share(surface.0, so2.0)).unwrap_or_else(|| {
        // A NaN temperature reads as no deck.
        Fraction::new(0.0).expect("zero is a fraction")
    })
}

/// Strength of the methane haze of an air of `gases`, for the ground its
/// organics fall on. See [`haze`].
pub fn methane_haze(gases: &PartialPressures) -> Fraction {
    Fraction::new(haze(gases)).expect("the strength is a share")
}

/// Strength of a methane haze in `gases`, 0 to 1: its methane's
/// `1 − e^(−CH₄ / HAZE_CH4_BAR)` ([`HAZE_CH4_BAR`]) times its ratio of
/// methane to CO₂, none under [`HAZE_ONSET_CH4_PER_CO2`], whole from
/// [`HAZE_THICK_CH4_PER_CO2`], linear between (an air without CO₂ is
/// whole). The factor on Titan's haze laid by height
/// ([`super::haze`]), 1 for Titan's own (0.99975 on its sourced air,
/// 0.083 bar of methane).
pub(crate) fn haze(gases: &PartialPressures) -> f64 {
    let ch4 = gases.ch4.max(0.0);
    if ch4 <= 0.0 || ch4.is_nan() {
        return 0.0;
    }
    let ratio = if gases.co2 > 0.0 {
        let (onset, thick) = (HAZE_ONSET_CH4_PER_CO2, HAZE_THICK_CH4_PER_CO2);
        ((ch4 / gases.co2 - onset) / (thick - onset)).clamp(0.0, 1.0)
    } else {
        1.0
    };
    (1.0 - (-ch4 / HAZE_CH4_BAR).exp()) * ratio
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::radiation::test_points::{
        EARTH_AIR, EARTH_METHANE_MIXING_RATIO, TITAN_SURFACE_AIR, TITAN_SURFACE_K, VENUS_SO2_BAR,
        VENUS_SURFACE_K,
    };

    #[test]
    fn venus_is_under_its_deck() {
        let share = sulphuric_deck(Kelvin(VENUS_SURFACE_K), Bar(VENUS_SO2_BAR));
        assert_eq!(share.get(), 1.0);
        // Titan's cold surface under Venus's sulphur has none.
        assert_eq!(
            sulphuric_deck(Kelvin(TITAN_SURFACE_K), Bar(VENUS_SO2_BAR)).get(),
            0.0
        );
    }

    #[test]
    fn a_cold_or_sulphur_poor_air_has_no_deck() {
        assert_eq!(deck_share(272.0, VENUS_SO2_BAR), 0.0);
        assert_eq!(deck_share(VENUS_SURFACE_K, DECK_SO2_BAR * 0.99), 0.0);
        assert_eq!(deck_share(VENUS_SURFACE_K, 0.0), 0.0);
        // It grows over its onset.
        let half = deck_share(DECK_MIN_K + 0.5 * DECK_ONSET_K, DECK_SO2_BAR);
        assert!((half - 0.5).abs() < 1e-12, "{half}");
    }

    #[test]
    fn titan_is_hazy_earth_is_not() {
        let titan = haze(&TITAN_SURFACE_AIR);
        assert!(titan > 0.9, "{titan}");
        let earth = PartialPressures {
            ch4: EARTH_METHANE_MIXING_RATIO * EARTH_AIR.total(),
            ..EARTH_AIR
        };
        // Earth's trace of methane, far under a tenth of its CO₂, makes
        // none.
        assert_eq!(haze(&earth), 0.0);
        assert_eq!(haze(&EARTH_AIR), 0.0);
    }

    /// Definition: the methane, bar, of the haze tests' air (a thick haze:
    /// five times [`HAZE_CH4_BAR`]).
    const TEST_CH4_BAR: f64 = 0.05;

    /// Source: Earth's methane, 1936 ppb, and CO₂, 420 ppm, as mole
    /// fractions of a 1 bar air (the test air of Wiki study 87 § 8).
    const EARTH_TRACE: (f64, f64) = (1.936e-6, 4.2e-4);

    #[test]
    fn co2_ramps_the_haze() {
        let ch4 = TEST_CH4_BAR;
        let bare = haze(&PartialPressures {
            ch4,
            n2: 1.0,
            ..PartialPressures::default()
        });
        let with = |ratio: f64| {
            haze(&PartialPressures {
                ch4,
                n2: 1.0,
                co2: ch4 / ratio,
                ..PartialPressures::default()
            })
        };
        // None at and under Arney et al.'s 0.1, whole at and past their
        // thick haze's 0.2, half way at 0.15 (the linear calibration).
        for r in [0.01, 0.05, HAZE_ONSET_CH4_PER_CO2] {
            assert_eq!(with(r), 0.0, "{r}");
        }
        for r in [HAZE_THICK_CH4_PER_CO2, 0.5, 1.0] {
            assert_eq!(with(r), bare, "{r}");
        }
        let half = with(0.5 * (HAZE_ONSET_CH4_PER_CO2 + HAZE_THICK_CH4_PER_CO2));
        // Definition: `f64` rounding of the ramp's arithmetic.
        assert!((half / bare - 0.5).abs() < 1e-12, "{half}");
        // Continuous across both bounds.
        for bound in [HAZE_ONSET_CH4_PER_CO2, HAZE_THICK_CH4_PER_CO2] {
            // Definition: a relative step of 1e-9 either side of the bound.
            let (under, over) = (with(bound * (1.0 - 1e-9)), with(bound * (1.0 + 1e-9)));
            // Definition: the ramp's slope, 10 per unit of ratio, times
            // that step, with room: 1e-7 of the whole haze.
            assert!(
                (over - under).abs() < 1e-7 * bare,
                "{bound}: {under} {over}"
            );
        }
        // Earth's trace of methane, a ratio of 0.005, makes none.
        let (ch4, co2) = EARTH_TRACE;
        let earth = PartialPressures {
            ch4,
            co2,
            n2: 1.0 - ch4 - co2,
            ..PartialPressures::default()
        };
        assert_eq!(haze(&earth), 0.0);
    }
}
