//! A radiative–convective spectral column: the outgoing longwave
//! radiation of an atmosphere whose temperature follows its adiabats
//! (ported from `legacy-final`'s `planet/column.rs`, legacy issues #441
//! and #523).
//!
//! From the surface up, the air follows the dry adiabat of its mixture
//! until its water vapour saturates, then the moist pseudo-adiabat
//! (Pierrehumbert 2010, *Principles of Planetary Climate*, §2.7 "The
//! moist adiabat"); past water's critical point the vapour is a gas like
//! the others. Where the CO₂ of a cold column reaches its own saturation
//! (its frost below its triple point, its liquid above), it condenses and
//! the air follows CO₂'s pseudo-adiabat, its CO₂ thinning to what
//! saturation leaves (Kasting 1991, *Icarus* 94, 1,
//! doi:10.1016/0019-1035(91)90137-I, Appendix B, as Kopparapu et al. 2013,
//! *ApJ* 765, 131, doi:10.1088/0004-637X/765/2/131, §2, follow it; the
//! Appendix itself is paywalled and was not read), so that a thick CO₂
//! air's greenhouse flattens. Where its nitrogen reaches its own
//! saturation, at any height (over N₂ frost or liquid from the ground up,
//! or aloft where a cold air's adiabat meets N₂'s curve, as the sourced
//! Titan's does near 0.65 bar), the air follows N₂'s pseudo-adiabat the
//! same way (issue #741, studies 38 and 39). Methane condenses the same
//! way where it saturates, Titan's from about 1 bar up (issues #744 and
//! #750, Wiki study 91): below, each level holds the ground's methane.
//! A skin temperature floors the column (a stratosphere, where the vapour,
//! the CO₂, the N₂ and the methane keep the mixing ratio of their cold
//! trap).
//!
//! The radiation is summed bin by bin over the thermal infrared
//! ([`super::spectrum`]): in each bin the transmission to space of CO₂'s
//! and water's lines (a correlated-k table, a few g-points per bin), of
//! their continua and of the collision-induced pairs (CO₂, N₂, O₂,
//! methane and hydrogen), and the two-stream, non-scattering emission of each layer's mean
//! Planck flux with the diffusivity 1.66. Whatever no gas closes stays
//! open: water's window, the far wings of thin CO₂.
//!
//! On a moist column the levels that radiate to space sit on water's
//! saturation curve whatever the surface temperature, so the outgoing
//! radiation flattens at the Simpson–Nakajima limit (Nakajima, Hayashi &
//! Abe 1992, *J. Atmos. Sci.* 49, 2256,
//! doi:10.1175/1520-0469(1992)049<2256:ASOTGE>2.0.CO;2) until the dry
//! adiabat from a hot surface reaches them.
//!
//! Water clouds cover the share of the sky [`super::clouds`] gives them:
//! that share radiates from a cloud top ([`CLOUD_TOP_SHARE`] of the
//! surface pressure, of emissivity [`cloud_emissivity`]) instead of from
//! the clear column below it ([`radiate`]).
//!
//! Above a temperate surface the troposphere's relative humidity falls
//! with the pressure ([`relative_humidity`], Manabe & Wetherald 1967);
//! over a saturated or supercritical surface, and for the moist plateau
//! ([`Profile::PLATEAU`]), it stays saturated, the column whose maximum
//! is the moist limit a wet surface runs away past.
//!
//! The water saturation and its latent heat are IAPWS's
//! ([`crate::water`]), the CO₂, N₂ and methane ones those of
//! [`crate::volatiles`]. The memo of the columns already solved and the
//! single-precision workspace of the sum belong to the caller
//! ([`ColumnCache`]).

use super::clouds::cloud_cover_share;
use super::fast_math;
use super::gases::heat_capacity::{HeatGas, molar_heat_capacity};
use super::gases::{AR_HEAT_CAPACITY, H2O_MOLAR_MASS, PartialPressures};
use super::ozone::{OzoneProfile, molecules_per_cm2};
use super::spectrum::{
    self, BANDS, BINS, DIFFUSIVITY, FastLevel, G, LINE_GASES, LineGas, TAIL, planck_spectrum,
};
use super::upper::{RADIATIVE_MARGIN_K, UpperProfile};
use crate::constants::{MOLAR_GAS_CONSTANT, PASCALS_PER_BAR, STEFAN_BOLTZMANN};
use crate::units::{Bar, DobsonUnit, Kelvin, MetrePerSecondSquared, WattPerSquareMetre};
use crate::volatiles::{
    CO2_CRITICAL_PRESSURE_PA, CO2_CRITICAL_TEMPERATURE, CO2_TRIPLE_TEMPERATURE,
    METHANE_CRITICAL_PRESSURE_PA, METHANE_CRITICAL_TEMPERATURE, METHANE_TRIPLE_TEMPERATURE,
    NITROGEN_CRITICAL_PRESSURE, NITROGEN_CRITICAL_TEMPERATURE, NITROGEN_TRIPLE_TEMPERATURE,
    acetylene_saturation_bar, co2_condensate, co2_latent_j_mol_over, co2_saturation_bar,
    co2_saturation_bar_over, ethane_saturation_bar, methane_condensate, methane_latent_j_mol_over,
    methane_saturation_bar, methane_saturation_bar_over, nitrogen_condensate,
    nitrogen_latent_j_mol_over, nitrogen_saturation_bar, nitrogen_saturation_bar_over,
};
use crate::water::{
    CRITICAL_POINT_TEMPERATURE, Condensate, TRIPLE_POINT_TEMPERATURE, vapour_latent_j_mol_over,
    vapour_saturation_bar, vapour_saturation_bar_over,
};
use rayon::prelude::*;
use std::ops::Range;

#[path = "column_beyond.rs"]
mod beyond;

#[path = "column_sweep.rs"]
mod sweep;

pub(crate) use sweep::{LevelFluxes, Sweep, SweepWork};

#[cfg(test)]
#[path = "column_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "column_rfmip_tests.rs"]
mod rfmip_tests;

/// Argon's molar heat capacity as the column reads it,
/// [`AR_HEAT_CAPACITY`]. Outside `cfg(test)` this is the constant and
/// the only code path.
#[cfg(not(test))]
fn ar_heat_capacity() -> f64 {
    AR_HEAT_CAPACITY
}

/// Argon's molar heat capacity as the column reads it, test builds only:
/// [`AR_HEAT_CAPACITY`], unless a test on this thread set
/// [`AR_HEAT_CAPACITY_OVERRIDE`] to tell the lapse rate's part of
/// argon's warming from its broadening's.
#[cfg(test)]
fn ar_heat_capacity() -> f64 {
    AR_HEAT_CAPACITY_OVERRIDE
        .with(std::cell::Cell::get)
        .unwrap_or(AR_HEAT_CAPACITY)
}

#[cfg(test)]
thread_local! {
    /// Test builds only: a molar heat capacity, J/(mol·K), that the
    /// column takes for argon instead of [`AR_HEAT_CAPACITY`] on this
    /// thread while it is set. A test that sets it uses a fresh
    /// [`ColumnCache`] for each value and clears it after.
    pub(crate) static AR_HEAT_CAPACITY_OVERRIDE: std::cell::Cell<Option<f64>> =
        const { std::cell::Cell::new(None) };
}

/// Definition: water's critical temperature, K ([`CRITICAL_POINT_TEMPERATURE`]):
/// above it no liquid exists, and the vapour is a gas like the others.
const WATER_CRITICAL_K: f64 = CRITICAL_POINT_TEMPERATURE.0;

/// Definition: the transmission under which a band of the column is
/// opaque, `exp(−40)`: below it the levels and the surface it hides add
/// nothing to the outgoing radiation. A numerical cut-off with no source
/// (audit, Wiki study 19).
const OPAQUE: f64 = 4.248_354_255_291_589e-18;

/// Calibration: levels of the pressure grid per decade of pressure, a
/// numerical choice with no source, held by convergence (legacy task 7.4
/// of #523): against a grid two and a half times as fine, Earth's
/// outgoing radiation at 288 K moves by 0.13 to 0.21 W/m², its thermostat
/// CO₂ by 0.7 to 4.7 % (400 ppm to 1 bar), and the moist column over
/// 500-640 K by under 0.05 W/m²; ten levels move Earth's by 0.5 to
/// 0.6 W/m². No data exists for it: it is a property of the
/// discretisation (`docs/science/radiative-transfer.md`, numerical
/// choices). On a condensing-CO₂ plateau it is too coarse; the climate
/// takes [`CO2_PLATEAU_LEVELS_PER_DECADE`] there ([`co2_saturates`]).
const LEVELS_PER_DECADE: f64 = 20.0;

/// Calibration: levels per decade of the climate's column over an air
/// whose CO₂ condenses in it ([`Profile::CO2_PLATEAU`]), a numerical
/// choice with no source, held by convergence (Wiki study 81, issue
/// #1299): on the plateau of a thick condensing CO₂ air (Kasting 1991)
/// the outgoing radiation rises by about 0.013 W/m² per K, so the
/// 0.02-0.1 W/m² that [`LEVELS_PER_DECADE`] sends out too much moves the
/// balance's root 0.7 to 2 K too cold. On 13 cases (CO₂ 2 to 50 bar,
/// 0.38 to 2.5 g, hosts 3300 to 5772 K) 80 levels put every root within
/// 0.099 K of 160 levels, at 2.8 to 3.3 times the cost of an outgoing
/// radiation. Its own constant, not shared with
/// [`PLATEAU_LEVELS_PER_DECADE`], so that neither moves the other; held
/// by the test `the_co2_plateaus_grid_is_converged`
/// (`docs/science/radiative-transfer.md`, numerical choices).
pub(crate) const CO2_PLATEAU_LEVELS_PER_DECADE: f64 = 80.0;

/// Calibration: levels per decade of the column that measures the moist
/// plateau ([`Profile::PLATEAU`]), a numerical choice held by the test
/// `the_plateaus_grid_is_converged`: against twice as many, the plateau
/// moves by under 0.5 W/m², and [`LEVELS_PER_DECADE`] gives it within
/// 0.05 W/m² (`docs/science/radiative-transfer.md`, numerical choices).
pub(crate) const PLATEAU_LEVELS_PER_DECADE: f64 = 80.0;

/// Definition: most levels in a column, eight decades of pressure at
/// twice [`PLATEAU_LEVELS_PER_DECADE`] (the steam is capped at
/// [`STEAM_MAX_BAR`], so a column spans about seven).
const MAX_LEVELS: usize = 1280;

/// Calibration: top of the column as a share of the surface pressure, a
/// numerical choice with no source and no convergence test yet: it keeps
/// the emitting levels of water (near 1e-3 bar) inside a thick column.
/// Above the top the air is taken uniform at the top's temperature
/// ([`spectrum::smooth_above`]), exact in a stratosphere at the skin
/// temperature (`docs/science/radiative-transfer.md`, numerical choices);
/// the haze and the nitrile ice above it take their profile's columns
/// ([`spectrum::haze_above`]).
const TOP_SHARE: f64 = 1e-3;

/// Calibration: the column's top is never above this pressure, bar, the
/// companion of [`TOP_SHARE`], a numerical choice with no source.
pub(super) const TOP_BAR: f64 = 1e-4;

/// Source: pressure of the water clouds' tops, as a share of the surface
/// pressure: ISCCP's global annual mean cloud-top pressure, 580 mb
/// (Rossow & Schiffer 1999, *BAMS* 80, 2261,
/// doi:10.1175/1520-0477(1999)080<2261:AIUCFI>2.0.CO;2, §6a and Table 4,
/// D2 1986), over Earth's global mean surface pressure, 985.50 hPa
/// (Trenberth & Smith 2005, *J. Climate* 18, 864, doi:10.1175/JCLI-3299.1,
/// abstract); both confirmed by the audit, Wiki study 19. ISCCP measures
/// the tops over the real ground, so the share is against the mean
/// surface pressure, not the sea level's.
pub(crate) const CLOUD_TOP_SHARE: f64 = 580.0 / 985.5;

/// Calibration: the water clouds' infrared emissivity, fitted so that
/// Earth's clouds take CERES's longwave cloud effect, 25.7 W/m² (the
/// clear sky of the same air without its clouds less the all-sky
/// outgoing radiation, Loeb et al. 2020, *J. Climate* 33, 61,
/// doi:10.1175/JCLI-D-19-0381.1, Table 3), from the column of CERES's
/// years: Earth's measured air at 288 K, 389 ppm of CO₂, 1803 ppb of
/// methane, 324.2 ppb of N₂O and 300 DU of ozone, under CERES's skin,
/// with the upper atmosphere that column settles to under its own light
/// (the radiative-convective equilibrium of issue #852, the surface
/// held; issue #916, decided by the user on 2026-12-03; first fitted on
/// the column held at the skin, issue #705, 2026-11-27; refitted when
/// the ozone took Earth's global-mean shape, issue #878, decided by the
/// user on 2026-12-04). For a given profile the effect is linear in the
/// emissivity, so the fit is one ratio: 25.787 W/m² at 0.847 gives
/// 0.8441; the emissivity also weighs the cloud in the equilibrium, and
/// the fit settles at 0.8442 on the profile that ratio gives. It is
/// rounded up to 0.845 (25.726 W/m²; 25.720 since O₂, CH₄ and ozone's
/// lines entered the shortwave, issue #955, where the ratio gives 0.8443
/// and the rounding keeps 0.845; 25.720 again under PIFM's closure and
/// the hemisphere's beams, issues #989 and #727, `CLOUD_ALBEDO` 0.325:
/// the ratio 0.8443, 0.845 kept), as 0.847 and 0.848 were before, so
/// that the effect does not fall under CERES's (0.8441 gives 25.698). ISCCP's mean visible optical thickness, 3.8, over its
/// `τ_ir = τ / 2` (Rossow & Schiffer 1999, §5, §6a and Table 4) gives
/// `1 − exp(−1.66 × 1.9)` = 0.957, the emissivity of the mean optical
/// depth, which took 29.03 W/m² on the column held at the skin; 0.845
/// is that of an infrared depth of 1.12. What was searched and not
/// found: a global mean cloud emissivity for a single layer, and why
/// ISCCP's clouds in a mean column take more than CERES measures (Wiki
/// study 32; its candidate, the mean emissivity over a spread of thin
/// cirrus being under the emissivity of their mean depth, goes the way
/// of this fit). The fit reads the column's clear sky, its humidity
/// aloft (issue #680) and the light that settles its upper atmosphere:
/// refit it by the same method when any of them changes.
/// `docs/science/radiative-transfer.md`, "Clouds in the infrared".
const CLOUD_EMISSIVITY: f64 = 0.845;

/// The clouds' infrared emissivity for the column's fluxes,
/// [`CLOUD_EMISSIVITY`]. A cloud is grey in the infrared.
fn cloud_emissivity() -> f64 {
    CLOUD_EMISSIVITY
}

/// Source: pressure, bar, of the tropopause of a thick atmosphere, where
/// its air is coldest: about 0.1 bar on Earth, Titan, Jupiter, Saturn,
/// Uranus and Neptune, which Robinson & Catling 2014 (*Nature Geosci.* 7,
/// 12, doi:10.1038/ngeo2020) explain by the infrared opacity of the air
/// above it and the shortwave opacity of the air below (confirmed by the
/// audit, Wiki study 19). In a thinner air the whole column is above it.
const TROPOPAUSE_BAR: f64 = 0.1;

/// Calibration: the deepest steam, bar, the column holds: the steam under
/// it does not change the outgoing radiation. Boukrouche, Lichtenberg &
/// Pierrehumbert 2021 (*ApJ* 919, 130, doi:10.3847/1538-4357/ac1345,
/// §III.1) find the radiation of a steam atmosphere flat "between 300 and
/// 1800 K in the 260 bar case, and between 300 and 1050 K in the 10 bar
/// case", the end of the plateau reaching a constant of about 1800 K as
/// the steam thickens to 295 bar; Goldblatt 2015 (*Astrobiology* 15, 362,
/// doi:10.1089/ast.2014.1268, §3.1) puts the rise past 1500 K, through
/// the 4 µm window. The 70 bar itself is the legacy's fit (on the column
/// of legacy issue #441, which had no window) so that the plateau ends at
/// 1800 K; Boukrouche's figure of the radiation against the surface
/// temperature for 1-295 bar would source it and was not extracted
/// (audit, Wiki study 19). The cap is kept so that a runaway's steam stays
/// inside the opacity table (100 bar) and the grid; the window exists in
/// any thick steam column, so it holds for every column.
pub(crate) const STEAM_MAX_BAR: f64 = 70.0;

/// The skin temperature of a body whose effective temperature (that of
/// the light it absorbs and sends back out) is `effective`: the
/// temperature of a thin top layer of a grey atmosphere, which absorbs as
/// much of the planet's emission as it sends out up and down,
/// `T_eff / 2^(1/4)`.
///
/// Source: Pierrehumbert 2010, *Principles of Planetary Climate*, §3.6
/// "Optically thin atmospheres: the skin temperature" (the legacy's
/// `tropopause_k`, whose §4.3 the audit corrected). The column floors its
/// temperature there (its stratosphere); a negative effective temperature
/// reads as 0 K.
pub fn skin_temperature(effective: Kelvin) -> Kelvin {
    Kelvin(effective.0.max(0.0) * 0.5_f64.powf(0.25))
}

/// The methane, bar at the surface, whose mixing ratio an air of `gases`
/// (summing to `pressure_bar`) under a stratosphere at `skin_k` keeps
/// above its tropopause: methane is cold-trapped where the air is
/// coldest, at the tropopause ([`TROPOPAUSE_BAR`]) at about the skin
/// temperature, so that its mixing ratio above it is at most the
/// saturation pressure of pure methane there over the tropopause's
/// pressure ([`methane_saturation_bar`]). Without a stratosphere (`skin_k`
/// 0) all of it. The construction is the model's own: each ingredient is
/// sourced, the combination is not (audit, Wiki study 19). The
/// anti-greenhouse reads it ([`stratospheric_methane_bar`]), before any
/// column is built; the column itself keeps above its own cold trap what
/// its parcel holds there ([`built_column`], #1451).
fn radiating_methane_bar(gases: &PartialPressures, pressure_bar: f64, skin_k: f64) -> f64 {
    let ch4 = gases.ch4.max(0.0);
    if skin_k <= 0.0 || ch4 <= 0.0 {
        return ch4;
    }
    let tropopause = TROPOPAUSE_BAR.min(pressure_bar);
    let share = methane_saturation_bar(skin_k) / tropopause;
    ch4.min(share * pressure_bar)
}

/// Source: Titan's stratospheric ethane, a mole fraction of 1.0e-5:
/// 1.01 ± 0.15e-5 at 7°N in the reanalysis of Voyager 1's IRIS spectra
/// (Coustenis et al. 2013, *ApJ* 779, 177, doi:10.1088/0004-637X/779/2/177,
/// Table 2), and 1.0 ± 0.4e-5 at 88 km from Cassini CIRS, 2007 to 2017
/// (Lombardo et al. 2019, *ApJ* 881, L33, doi:10.3847/2041-8213/ab3860,
/// Table 2).
const TITAN_ETHANE: f64 = 1.0e-5;

/// Source: Titan's stratospheric acetylene, a mole fraction of 2.6e-6:
/// 2.62 ± 0.4e-6 at 7°N (Coustenis et al. 2013, Table 2, as
/// [`TITAN_ETHANE`]).
const TITAN_ACETYLENE: f64 = 2.6e-6;

/// Source: Titan's hydrogen, moles per mole of its N₂ and methane,
/// 1.01e-3: (1.01 ± 0.16)e-3 over Huygens' descent, `H₂ / (N₂ + CH₄)`
/// (Niemann et al. 2010, *J. Geophys. Res.* 115, E12006,
/// doi:10.1029/2010JE003659, eq. 4), which its § 2.3 calls a lower limit.
/// Cassini's infrared spectra give (0.88 ± 0.13)e-3 (Bézard & Vinatier 2019,
/// arXiv:1909.10458). Mixed from the ground up: nothing condenses it.
///
/// Calibration: on another hazy world, this ratio times the haze's
/// strength ([`super::veils`]'s), as its ethane and acetylene
/// ([`hydrocarbon_bar`]): the photochemistry that makes H₂ from methane
/// and its escape are not modelled (the user's decision of 2026-12-26).
///
/// Page: `docs/science/longwave-absorbers.md`.
const TITAN_HYDROGEN: f64 = 1.01e-3;

/// A hazy air's ethane or acetylene at a level at `p_bar`, bar, in a
/// column of `surface_bar` under a stratosphere at `skin_k`: Titan's mole
/// fraction `titan` times the haze's `strength` ([`super::veils`]'s, 1
/// for Titan's own) above the cold trap, the tropopause
/// ([`TROPOPAUSE_BAR`]); at and under it, at most the mixing ratio that
/// the gas's saturation `saturation` at the skin temperature leaves
/// there. McKay, Pollack & Courtin 1989 (*Icarus* 80, 23,
/// doi:10.1016/0019-1035(89)90155-3, Appendix, p. 44) lay them out so:
/// constant mixing ratios in the stratosphere, "near the cold trap the
/// mixing ratios of these gases are set by saturation and in the
/// troposphere the minimum value of the mixing ratio is extended to the
/// ground", a stratospheric source. The trap is at the skin temperature,
/// as the anti-greenhouse's methane ([`radiating_methane_bar`]), not at
/// the column's own coldest level: the layout does not move with the temperatures the
/// equilibrium iterates on, whose first guess holds the whole
/// stratosphere at the skin. Without a stratosphere (`skin_k` 0) the
/// whole amount.
///
/// Calibration (C8 of Wiki study 87): on another hazy world, Titan's
/// mole fractions times the haze's strength, the photochemistry that
/// makes both from methane not being modelled.
fn hydrocarbon_bar(
    strength: f64,
    titan: f64,
    saturation: fn(f64) -> f64,
    p_bar: f64,
    surface_bar: f64,
    skin_k: f64,
) -> f64 {
    if strength <= 0.0 {
        return 0.0;
    }
    let mixed = strength * titan * p_bar;
    let tropopause = TROPOPAUSE_BAR.min(surface_bar);
    if skin_k <= 0.0 || p_bar < tropopause {
        return mixed;
    }
    mixed.min(saturation(skin_k) / tropopause * p_bar)
}

/// The methane, bar, above the tropopause of a uniform air of `gases`
/// under a stratosphere at `skin_k`: its column there, the mixing ratio
/// the cold trap lets through ([`radiating_methane_bar`]) times the
/// tropopause's pressure ([`TROPOPAUSE_BAR`]; the whole of a thinner
/// air). The methane whose near-infrared bands take a share of the
/// starlight before it reaches the troposphere (the anti-greenhouse of
/// PR 2b-2).
pub(crate) fn stratospheric_methane_bar(gases: &PartialPressures, skin_k: f64) -> f64 {
    let pressure = gases.total();
    if pressure <= 0.0 {
        return 0.0;
    }
    radiating_methane_bar(gases, pressure, skin_k) * TROPOPAUSE_BAR.min(pressure) / pressure
}

/// The gases of a column without their water, whose molar heat capacity
/// it reads at each step's temperature ([`DryAir::cp`]).
struct DryAir {
    /// Partial pressures, bar, at the surface (no water).
    gases: PartialPressures,
    /// Their sum, bar.
    pressure: f64,
}

impl DryAir {
    /// The dry air of `gases`; a negative or NaN part is none.
    fn of(gases: &PartialPressures) -> Self {
        let g = PartialPressures {
            n2: gases.n2.max(0.0),
            co2: gases.co2.max(0.0),
            h2o: 0.0,
            ch4: gases.ch4.max(0.0),
            nh3: gases.nh3.max(0.0),
            so2: gases.so2.max(0.0),
            o2: gases.o2.max(0.0),
            ar: gases.ar.max(0.0),
        };
        let pressure = g.total();
        Self { gases: g, pressure }
    }

    /// Molar heat capacity, J/(mol·K), of the mixture at `temperature_k`
    /// ([`PartialPressures::dry_molar_heat_capacity`], argon's taken from
    /// the column's [`ar_heat_capacity`]); nitrogen's when there is no
    /// gas.
    fn cp(&self, temperature_k: f64) -> f64 {
        self.gases
            .dry_molar_heat_capacity(temperature_k, ar_heat_capacity())
    }

    /// Molar heat capacity, J/(mol·K), at `temperature_k`, of the gases
    /// other than CO₂: the air CO₂ condenses out of ([`co2_lapse`]);
    /// nitrogen's when there is none.
    fn cp_without_co2(&self, temperature_k: f64) -> f64 {
        PartialPressures {
            co2: 0.0,
            ..self.gases
        }
        .dry_molar_heat_capacity(temperature_k, ar_heat_capacity())
    }

    /// The gases that radiate at a level where the dry air has `dry_bar`,
    /// the vapour `vapour_bar` and the CO₂ `co2_bar`, and the N₂ `n2_bar`
    /// and the methane `ch4_bar` once their condensation has thinned them
    /// (`None` before), what condensation leaves there ([`with_column`]):
    /// the other gases share the rest of the dry air in their surface
    /// proportions.
    fn with_condensed(
        &self,
        dry_bar: f64,
        vapour_bar: f64,
        co2_bar: f64,
        n2_bar: Option<f64>,
        ch4_bar: Option<f64>,
    ) -> PartialPressures {
        let mut others = self.pressure - self.gases.co2;
        let mut rest = dry_bar - co2_bar;
        if let Some(n2) = n2_bar {
            others -= self.gases.n2;
            rest -= n2;
        }
        if let Some(ch4) = ch4_bar {
            others -= self.gases.ch4;
            rest -= ch4;
        }
        let share = if others > 0.0 {
            rest.max(0.0) / others
        } else {
            0.0
        };
        PartialPressures {
            n2: n2_bar.unwrap_or(self.gases.n2 * share),
            co2: co2_bar,
            h2o: vapour_bar,
            ch4: ch4_bar.unwrap_or(self.gases.ch4 * share),
            nh3: self.gases.nh3 * share,
            so2: self.gases.so2 * share,
            o2: self.gases.o2 * share,
            ar: self.gases.ar * share,
        }
    }

    /// N₂'s share of the dry air at a level whose CO₂ holds `co2_share`
    /// of it, whose methane holds `ch4_share` once condensed (`None`
    /// before), and whose N₂ has not condensed: what
    /// [`DryAir::with_condensed`] gives it.
    fn n2_share(&self, co2_share: f64, ch4_share: Option<f64>) -> f64 {
        self.uncondensed_share(
            self.gases.n2,
            co2_share,
            ch4_share.map(|s| (self.gases.ch4, s)),
        )
    }

    /// Methane's share, as [`DryAir::n2_share`] with the two swapped.
    fn ch4_share(&self, co2_share: f64, n2_share: Option<f64>) -> f64 {
        self.uncondensed_share(
            self.gases.ch4,
            co2_share,
            n2_share.map(|s| (self.gases.n2, s)),
        )
    }

    /// The share of the dry air of a gas holding `amount` bar at the
    /// ground and not condensed, at a level whose CO₂ holds `co2_share`
    /// and whose other condensed gas (its ground amount, its share), if
    /// any, has left the air.
    fn uncondensed_share(&self, amount: f64, co2_share: f64, other: Option<(f64, f64)>) -> f64 {
        let (others, rest) = match other {
            None => (self.pressure - self.gases.co2, 1.0 - co2_share),
            Some((ground, share)) => (
                self.pressure - self.gases.co2 - ground,
                (1.0 - co2_share - share).max(0.0),
            ),
        };
        if others > 0.0 {
            amount * rest / others
        } else {
            0.0
        }
    }

    /// Molar heat capacity, J/(mol·K), at `temperature_k`, of the gases
    /// other than N₂ and CO₂: the air N₂ condenses out of ([`n2_lapse`]),
    /// where CO₂ is frozen out (its frost holds 1.4e-4 bar at N₂'s
    /// critical point, [`co2_saturation_bar`]); nitrogen's when there is
    /// none.
    fn cp_without_n2(&self, temperature_k: f64) -> f64 {
        PartialPressures {
            co2: 0.0,
            n2: 0.0,
            ..self.gases
        }
        .dry_molar_heat_capacity(temperature_k, ar_heat_capacity())
    }

    /// Molar heat capacity, J/(mol·K), at `temperature_k`, of the gases
    /// other than methane: the air methane condenses out of
    /// ([`ch4_lapse`]); nitrogen's when there is none.
    fn cp_without_ch4(&self, temperature_k: f64) -> f64 {
        PartialPressures {
            ch4: 0.0,
            ..self.gases
        }
        .dry_molar_heat_capacity(temperature_k, ar_heat_capacity())
    }
}

/// `d T / d ln p`, K, at `temperature_k` and `pressure_bar` on the moist
/// pseudo-adiabat of `latent_j_mol` (the condensable's molar latent heat)
/// for a condensable of saturation pressure `saturation_bar` and molar
/// heat capacity `cp_condensable`, condensing out of a non-condensing air
/// of molar heat capacity `cp_air`.
///
/// Pierrehumbert 2010, §2.7, `d ln T / d ln p_a = (R_a/c_pa)(1 + L r /
/// (R_a T)) / (1 + (c_pv/c_pa + (L/(R_v T) − 1) L/(c_pa T)) r)` with `r`
/// the condensable's mass mixing ratio (his eq. 2.33, the number quoted
/// secondhand: audit, Wiki study 19), written per mole and multiplied
/// through by `p_a` so that it holds down to the pure condensable; then
/// `d ln p = d ln p_a (p_a + e_s L A/(R T)) / p` with `A` that slope,
/// since `p = p_a + e_s(T)`. The pure condensable follows its
/// Clausius–Clapeyron curve, `d T/d ln p = R T²/L`.
fn pseudo_adiabat(
    temperature_k: f64,
    pressure_bar: f64,
    saturation_bar: f64,
    latent_j_mol: f64,
    cp_air: f64,
    cp_condensable: f64,
) -> f64 {
    let t = temperature_k;
    let e = saturation_bar.min(pressure_bar);
    let dry = (pressure_bar - e).max(0.0);
    let l_over_r = latent_j_mol / MOLAR_GAS_CONSTANT;
    let l_t = latent_j_mol / t;
    let a = (MOLAR_GAS_CONSTANT * dry + l_t * e)
        / (cp_air * dry + (cp_condensable + (l_over_r / t - 1.0) * l_t) * e);
    a * t * pressure_bar / (dry + a * e * l_over_r / t)
}

/// `d T / d ln p`, K, at `temperature_k` and `pressure_bar` on the moist
/// pseudo-adiabat of CO₂ condensing out of `air` over `condensate`
/// ([`pseudo_adiabat`] with CO₂ the condensable, its curve and latent
/// heat over that condensate, [`co2_saturation_bar_over`] and
/// [`co2_latent_j_mol_over`], and the other gases and the little water
/// vapour so cold an air holds the non-condensing part): Kasting 1991,
/// Appendix B, which Kopparapu et al. 2013 (§2) follow "in the upper
/// troposphere when condensation was encountered" (the Appendix itself
/// not read: audit, Wiki study 19).
fn co2_lapse(air: &DryAir, temperature_k: f64, pressure_bar: f64, condensate: Condensate) -> f64 {
    let t = temperature_k;
    pseudo_adiabat(
        t,
        pressure_bar,
        co2_saturation_bar_over(t, condensate),
        co2_latent_j_mol_over(t, condensate),
        air.cp_without_co2(t),
        molar_heat_capacity(HeatGas::Co2, t),
    )
}

/// The temperature, K, a step of `h` in `ln p` up CO₂'s pseudo-adiabat
/// reaches from `temperature_k` at `pressure_bar`: a midpoint
/// (second-order Runge–Kutta) step over the condensate stable where it
/// starts ([`co2_lapse`]).
///
/// The latent heat jumps by fusion's at CO₂'s triple point (216.592 K,
/// [`CO2_TRIPLE_TEMPERATURE`], Span & Wagner 1996), so a step that
/// crosses it is split there, as water's is ([`split_step`]): liquid
/// down to where the step over liquid alone reaches the triple point
/// (`T` taken linear across the step), frost below. Without the split
/// the phase of the midpoint decides the whole step, and the column
/// above jumps colder by up to 1 K when the surface moves the midpoint
/// across 216.592 K: a cold CO₂-rich air's outgoing radiation fell by
/// 1.3 W/m² over 0.005 K of its surface, and a methane Earth's collapse
/// past its outer edge stopped on the jump (#703, 1.272 AU).
fn co2_step(air: &DryAir, temperature_k: f64, pressure_bar: f64, h: f64) -> f64 {
    let lapse = |t: f64, p: f64, condensate: Condensate| co2_lapse(air, t, p, condensate);
    split_step(
        temperature_k,
        pressure_bar,
        h,
        (CO2_TRIPLE_TEMPERATURE, co2_condensate(temperature_k)),
        lapse,
    )
}

/// `d T / d ln p`, K, at `temperature_k` and `pressure_bar` on the moist
/// pseudo-adiabat of N₂ condensing out of `air` over `condensate`
/// ([`pseudo_adiabat`] with N₂ the condensable, its curve and latent heat
/// over that condensate, [`nitrogen_saturation_bar_over`] and
/// [`nitrogen_latent_j_mol_over`], and the gases other than N₂ and CO₂
/// the non-condensing part, [`DryAir::cp_without_n2`]): the
/// pseudo-adiabat CO₂ follows ([`co2_lapse`]) with N₂'s vapour pressure,
/// as Charnay et al. 2014 (§2) condense nitrogen wherever their air falls
/// under its saturation temperature. A pure N₂ air follows its
/// saturation curve, `d T / d ln p = R T² / L` (Pierrehumbert 2010,
/// §2.7): 4.8 K per e-fold of pressure at 62 K against the dry adiabat's
/// 17.7 K (study 38, `docs/science/nitrogen-phases.md`).
fn n2_lapse(air: &DryAir, temperature_k: f64, pressure_bar: f64, condensate: Condensate) -> f64 {
    let t = temperature_k;
    pseudo_adiabat(
        t,
        pressure_bar,
        nitrogen_saturation_bar_over(t, condensate),
        nitrogen_latent_j_mol_over(t, condensate),
        air.cp_without_n2(t),
        molar_heat_capacity(HeatGas::N2, t),
    )
}

/// The temperature, K, a step of `h` in `ln p` up N₂'s pseudo-adiabat
/// reaches from `temperature_k` at `pressure_bar` ([`n2_lapse`]), split at
/// N₂'s triple point (63.14 K, [`NITROGEN_TRIPLE_TEMPERATURE`], Angus et
/// al. 1979, where [`crate::volatiles::nitrogen_saturation_pressure`]
/// switches from the liquid's curve to the frost's) as CO₂'s is
/// ([`split_step`]): a cold N₂ body sits on that point (its frost and its
/// liquid both stable under one light, study 38), so its column crosses
/// it exactly where its climate is decided.
fn n2_step(air: &DryAir, temperature_k: f64, pressure_bar: f64, h: f64) -> f64 {
    let lapse = |t: f64, p: f64, condensate: Condensate| n2_lapse(air, t, p, condensate);
    split_step(
        temperature_k,
        pressure_bar,
        h,
        (
            NITROGEN_TRIPLE_TEMPERATURE.0,
            nitrogen_condensate(temperature_k),
        ),
        lapse,
    )
}

/// `ln(co2_bar / p_sat)` at `temperature_k`, CO₂'s excess over its
/// saturation ([`co2_saturation_bar`]); from the critical point up, over
/// the critical pressure, where the liquid's curve ends (Span and Wagner
/// 1996), so that it stays finite, as N₂'s ([`n2_excess`]).
fn co2_excess(temperature_k: f64, co2_bar: f64) -> f64 {
    let saturation = if temperature_k >= CO2_CRITICAL_TEMPERATURE {
        CO2_CRITICAL_PRESSURE_PA / PASCALS_PER_BAR
    } else {
        co2_saturation_bar(temperature_k)
    };
    (co2_bar / saturation).ln()
}

/// `ln(n2_bar / p_sat)` at `temperature_k`, N₂'s excess over its
/// saturation ([`nitrogen_saturation_bar`]); from the critical point up,
/// over the critical pressure, where the liquid's curve ends (Span et al.
/// 2000), so that it stays finite.
fn n2_excess(temperature_k: f64, n2_bar: f64) -> f64 {
    let saturation = if temperature_k >= NITROGEN_CRITICAL_TEMPERATURE.0 {
        NITROGEN_CRITICAL_PRESSURE.0 / PASCALS_PER_BAR
    } else {
        nitrogen_saturation_bar(temperature_k)
    };
    (n2_bar / saturation).ln()
}

/// `d T / d ln p`, K, at `temperature_k` and `pressure_bar` on the moist
/// pseudo-adiabat of methane condensing out of `air` over `condensate`
/// ([`pseudo_adiabat`] with methane the condensable, its curve and latent
/// heat over that condensate, [`methane_saturation_bar_over`] and
/// [`methane_latent_j_mol_over`], and the other gases the non-condensing
/// part, [`DryAir::cp_without_ch4`]): the pseudo-adiabat CO₂ and N₂
/// follow ([`co2_lapse`], [`n2_lapse`]) with methane's vapour pressure.
/// Titan's moist adiabat is methane's: about 0.6 to 0.7 K/km against the
/// dry adiabat's 1.3 K/km (Mitchell et al. 2006, *PNAS* 103, 18421,
/// Discussion; Charnay et al. 2012, *Nature Geosci.*,
/// doi:10.1038/NGEO1374), the measured troposphere lying between them
/// (Wiki study 91). The condensate is pure methane: the nitrogen a real
/// Titan's drops dissolve is left out (issue #1422). Against the curve
/// the column takes (the liquid's above 90.69 K, the frost's below),
/// Titan's drops saturate about 8 % lower near the ground (7.5 % at
/// 94 K, 8.6 % at 91.2 K) and 0.6 to 5.7 % lower at 8 to 20 km (derived
/// from Thompson, Calado & Zollweg 1990, NASA NTRS 19900017458, Table
/// III, whose 8 to 18 % are against the supercooled liquid).
fn ch4_lapse(air: &DryAir, temperature_k: f64, pressure_bar: f64, condensate: Condensate) -> f64 {
    let t = temperature_k;
    pseudo_adiabat(
        t,
        pressure_bar,
        methane_saturation_bar_over(t, condensate),
        methane_latent_j_mol_over(t, condensate),
        air.cp_without_ch4(t),
        molar_heat_capacity(HeatGas::Ch4, t),
    )
}

/// The temperature, K, a step of `h` in `ln p` up methane's
/// pseudo-adiabat reaches from `temperature_k` at `pressure_bar`
/// ([`ch4_lapse`]), split at methane's triple point (90.6941 K,
/// [`METHANE_TRIPLE_TEMPERATURE`], Setzmann & Wagner 1991, where its
/// curve switches from the liquid's to the frost's) as N₂'s is
/// ([`split_step`]): an air saturated in methane over a ground warmer
/// than 90.69 K crosses it (Titan's saturates over the frost already,
/// near 87 K).
fn ch4_step(air: &DryAir, temperature_k: f64, pressure_bar: f64, h: f64) -> f64 {
    let lapse = |t: f64, p: f64, condensate: Condensate| ch4_lapse(air, t, p, condensate);
    split_step(
        temperature_k,
        pressure_bar,
        h,
        (
            METHANE_TRIPLE_TEMPERATURE,
            methane_condensate(temperature_k),
        ),
        lapse,
    )
}

/// `ln(ch4_bar / p_sat)` at `temperature_k`, methane's excess over its
/// saturation ([`methane_saturation_bar`]); from the critical point up,
/// over the critical pressure, where the liquid's curve ends (Setzmann &
/// Wagner 1991), so that it stays finite, as N₂'s ([`n2_excess`]).
fn ch4_excess(temperature_k: f64, ch4_bar: f64) -> f64 {
    let saturation = if temperature_k >= METHANE_CRITICAL_TEMPERATURE {
        METHANE_CRITICAL_PRESSURE_PA / PASCALS_PER_BAR
    } else {
        methane_saturation_bar(temperature_k)
    };
    (ch4_bar / saturation).ln()
}

/// The fraction of a step, in `(0, 1]`, at which a gas first saturates:
/// the root of its `excess` (`ln(p / p_sat)`, [`co2_excess`],
/// [`n2_excess`], [`ch4_excess`] or water's) on the step's own path, negative at the
/// step's start and not at its end, found by bisection until the bracket
/// is no wider than `f64::EPSILON` (Definition: the spacing of `f64`
/// at 1, the resolution of a fraction on `[0, 1]`: the bracket stays a
/// power of two, so exactly 52 halvings, where running on to the
/// subnormals near 0 would take some 1075).
/// Taken linear across the step, the
/// excess, curved along the path, put the onset up to 0.01 of a step off,
/// a miss that vanishes at both ends of a step: the column sawed with the
/// grid, and a thick CO₂ air's outgoing radiation fell on its plateau
/// (#999, Wiki study 79).
fn onset_fraction(excess: impl Fn(f64) -> f64) -> f64 {
    let (mut lo, mut hi) = (0.0, 1.0);
    while hi - lo > f64::EPSILON {
        let mid = 0.5 * (lo + hi);
        if excess(mid) >= 0.0 {
            hi = mid;
        } else {
            lo = mid;
        }
    }
    hi
}

/// `d T / d ln p`, K, at `temperature_k` on the dry adiabat of air
/// holding `vapour_share` of unsaturated vapour (mole fraction). A
/// saturated step takes water's moist pseudo-adiabat instead
/// ([`saturated_step`], the one place that chooses its condensate).
fn lapse(air: &DryAir, temperature_k: f64, vapour_share: f64) -> f64 {
    let t = temperature_k;
    if vapour_share <= 0.0 {
        return t * MOLAR_GAS_CONSTANT / air.cp(t);
    }
    let cp = (1.0 - vapour_share) * air.cp(t) + vapour_share * molar_heat_capacity(HeatGas::H2o, t);
    t * MOLAR_GAS_CONSTANT / cp
}

/// `d T / d ln p`, K, at `temperature_k` and `pressure_bar` on water's
/// moist pseudo-adiabat over `condensate` ([`pseudo_adiabat`] with its
/// IAPWS curve and latent heat, [`vapour_saturation_bar_over`] and
/// [`vapour_latent_j_mol_over`]).
fn water_lapse(air: &DryAir, temperature_k: f64, pressure_bar: f64, condensate: Condensate) -> f64 {
    let t = temperature_k;
    pseudo_adiabat(
        t,
        pressure_bar,
        vapour_saturation_bar_over(t, condensate),
        vapour_latent_j_mol_over(t, condensate),
        air.cp(t),
        molar_heat_capacity(HeatGas::H2o, t),
    )
}

/// The mean molar mass, kg/mol, of `air` (dry) saturated with water
/// vapour at `temperature_k` under `pressure_bar` in total: the vapour at
/// its saturation pressure over the stable condensate, the dry gases
/// sharing the rest in their proportions. It is what the column reads for
/// the height of a level ([`PartialPressures::molar_mass`], through
/// `spectrum::Level::molar_mass_kg`, with the vapour in the level).
fn saturated_molar_mass(dry: &DryAir, temperature_k: f64, pressure_bar: f64) -> f64 {
    let vapour =
        vapour_saturation_bar_over(temperature_k, Condensate::at(temperature_k)).min(pressure_bar);
    let scale = if dry.pressure > 0.0 {
        (pressure_bar - vapour) / dry.pressure
    } else {
        0.0
    };
    let g = &dry.gases;
    PartialPressures {
        n2: g.n2 * scale,
        co2: g.co2 * scale,
        h2o: vapour,
        ch4: g.ch4 * scale,
        nh3: g.nh3 * scale,
        so2: g.so2 * scale,
        o2: g.o2 * scale,
        ar: g.ar * scale,
    }
    .molar_mass()
}

/// The moist lapse rate, K/m, positive as the air cools upward: the
/// saturated pseudo-adiabat `d T / d ln p` of the column ([`water_lapse`],
/// over the condensate stable at `temperature`) turned into height by
/// hydrostatics, `d z = -(R T / (M̄ g)) d ln p`, so
/// `-d T / d z = (d T / d ln p) M̄ g / (R T)`. `air` is the dry air (its
/// water is ignored), `pressure` the total pressure; `M̄` is the moist
/// mean molar mass, the vapour at saturation, the one the column uses for
/// the height of a level ([`saturated_molar_mass`]). One code path with
/// the column's own pseudo-adiabat.
pub fn moist_lapse_rate(
    air: &PartialPressures,
    temperature: Kelvin,
    pressure: Bar,
    gravity: MetrePerSecondSquared,
) -> f64 {
    let t = temperature.0;
    height_slopes(air, t, pressure.0, gravity, Condensate::at(t)).0
}

/// Definition: the largest step of the moist ascent, 50 m (numerical; its
/// convergence is tested).
const ASCENT_STEP: crate::units::Metre = crate::units::Metre(50.0);

/// The temperature and the pressure of saturated air lifted by `rise` up
/// the pseudo-adiabat from `temperature` and `pressure`: `d T / d z =
/// -Γ_m(T, p)` ([`moist_lapse_rate`]) and hydrostatics, `d p / d z = -p M̄
/// g / (R T)` with the moist mean molar mass ([`saturated_molar_mass`]),
/// integrated by second-order Runge–Kutta (midpoint) over equal steps of
/// at most [`ASCENT_STEP`]. `air` is the dry air (its water is ignored),
/// `pressure` the total pressure. A rise of zero or less returns the
/// inputs.
///
/// The latent heat jumps by fusion's at the triple point, so a step that
/// crosses it is split there, as the column's [`split_step`] is: over
/// liquid up to where the step over liquid alone reaches 273.16 K (`T`
/// taken linear across the step), over ice above. Without the split, the
/// step across the triple point is first order and the crest depends on
/// where the steps fall (3 mK over the Olympics' 2.43 km at 50 m).
pub fn moist_ascent(
    air: &PartialPressures,
    temperature: Kelvin,
    pressure: Bar,
    gravity: MetrePerSecondSquared,
    rise: crate::units::Metre,
) -> (Kelvin, Bar) {
    moist_ascent_by(air, temperature, pressure, gravity, rise, ASCENT_STEP)
}

/// [`moist_ascent`] over equal steps of at most `step`.
fn moist_ascent_by(
    air: &PartialPressures,
    temperature: Kelvin,
    pressure: Bar,
    gravity: MetrePerSecondSquared,
    rise: crate::units::Metre,
    step: crate::units::Metre,
) -> (Kelvin, Bar) {
    if rise.0 <= 0.0 {
        return (temperature, pressure);
    }
    // `rise / step` is a small positive count: the cast is exact.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let steps = (rise.0 / step.0).ceil().max(1.0) as u32;
    let h = rise.0 / f64::from(steps);
    let midpoint = |(t, p): (f64, f64), h: f64, condensate: Condensate| {
        let (lapse, fall) = height_slopes(air, t, p, gravity, condensate);
        let half = (t - 0.5 * h * lapse, p - 0.5 * h * fall);
        let (lapse, fall) = height_slopes(air, half.0, half.1, gravity, condensate);
        (t - h * lapse, p - h * fall)
    };
    let triple = TRIPLE_POINT_TEMPERATURE.0;
    let mut state = (temperature.0, pressure.0);
    for _ in 0..steps {
        let stable = Condensate::at(state.0);
        let next = midpoint(state, h, stable);
        state = if stable == Condensate::Ice || next.0 >= triple {
            next
        } else {
            let share = ((state.0 - triple) / (state.0 - next.0)).clamp(0.0, 1.0);
            let liquid = midpoint(state, share * h, stable);
            midpoint(liquid, (1.0 - share) * h, Condensate::Ice)
        };
    }
    (Kelvin(state.0), Bar(state.1))
}

/// The slopes of saturated air in height at `temperature_k` and
/// `pressure_bar` over `condensate`: the moist lapse rate, K/m (the
/// column's `d T / d ln p`, [`water_lapse`], times `M̄ g / (R T)`), and the
/// hydrostatic fall of the pressure, bar/m (`p M̄ g / (R T)`), with `M̄`
/// the moist mean molar mass ([`saturated_molar_mass`]).
fn height_slopes(
    air: &PartialPressures,
    temperature_k: f64,
    pressure_bar: f64,
    gravity: MetrePerSecondSquared,
    condensate: Condensate,
) -> (f64, f64) {
    let t = temperature_k;
    let dry = DryAir::of(air);
    let per_ln_p =
        saturated_molar_mass(&dry, t, pressure_bar) * gravity.0 / (MOLAR_GAS_CONSTANT * t);
    (
        water_lapse(&dry, t, pressure_bar, condensate) * per_ln_p,
        pressure_bar * per_ln_p,
    )
}

/// The temperature, K, a step of `h` in `ln p` up water's moist
/// pseudo-adiabat reaches from `temperature_k` at `pressure_bar`: a
/// midpoint (second-order Runge–Kutta) step over the condensate stable
/// where it starts ([`water_lapse`]).
///
/// The latent heat jumps by fusion's at the triple point (273.16 K), so a
/// step that crosses it is split there ([`split_step`]), as the step
/// where the vapour first saturates is: liquid up to where the step over liquid alone
/// reaches 273.16 K (`T` taken linear across the step), ice above.
/// Without the split, the phase of the midpoint decides the whole step,
/// and the column above jumps colder when the surface moves the midpoint
/// across 273.16 K (study 32: a sawtooth of up to 1.2 W/m² in Earth's
/// outgoing radiation). The triple point is a `Source:`
/// ([`TRIPLE_POINT_TEMPERATURE`], IAPWS R10-06(2009), Table 1).
fn saturated_step(air: &DryAir, temperature_k: f64, pressure_bar: f64, h: f64) -> f64 {
    let lapse = |t: f64, p: f64, condensate: Condensate| water_lapse(air, t, p, condensate);
    split_step(
        temperature_k,
        pressure_bar,
        h,
        (TRIPLE_POINT_TEMPERATURE.0, Condensate::at(temperature_k)),
        lapse,
    )
}

/// The temperature, K, a step of `h` in `ln p` up a condensable's
/// pseudo-adiabat reaches from `temperature_k` at `pressure_bar`: a
/// midpoint (second-order Runge–Kutta) step of `lapse` (`d T / d ln p` at
/// a temperature and a pressure over a condensate) over `stable`, the
/// condensate stable where it starts, with `triple` the condensable's
/// triple-point temperature, K.
///
/// The latent heat jumps by fusion's at the triple point, so a step that
/// crosses it is split there: liquid down to where the step over liquid
/// alone reaches the triple point (`T` taken linear across the step),
/// frost below. Without the split, the phase of the midpoint decides the
/// whole step, and the column above jumps when the surface moves the
/// midpoint across the triple point (water's [`saturated_step`], CO₂'s
/// [`co2_step`], N₂'s [`n2_step`]).
fn split_step(
    temperature_k: f64,
    pressure_bar: f64,
    h: f64,
    (triple, stable): (f64, Condensate),
    lapse: impl Fn(f64, f64, Condensate) -> f64,
) -> f64 {
    let step = |t: f64, from: f64, h: f64, condensate: Condensate| {
        let half = t - 0.5 * h * lapse(t, from, condensate);
        t - h * lapse(half, from * (-0.5 * h).exp(), condensate)
    };
    let t = temperature_k;
    if stable == Condensate::Ice {
        return step(t, pressure_bar, h, stable);
    }
    let liquid = step(t, pressure_bar, h, stable);
    if liquid >= triple {
        return liquid;
    }
    let f = (t - triple) / (t - liquid);
    let frozen = step(t, pressure_bar, f * h, Condensate::Liquid);
    step(
        frozen,
        pressure_bar * (-f * h).exp(),
        (1.0 - f) * h,
        Condensate::Ice,
    )
}

/// The state of the air a step up the column's adiabat lifts from a
/// level ([`climb`]): its temperature, K, its water vapour's share (mole
/// fraction) and whether it is saturated, the CO₂'s share of its dry air
/// and whether it follows CO₂'s pseudo-adiabat, N₂'s and methane's
/// shares once their condensation has thinned them and whether it
/// follows N₂'s or methane's.
#[derive(Clone, Copy, Debug)]
struct Parcel {
    temperature_k: f64,
    saturated: bool,
    vapour_share: f64,
    co2_share: f64,
    co2_saturated: bool,
    n2_share: Option<f64>,
    n2_saturated: bool,
    ch4_share: Option<f64>,
    ch4_saturated: bool,
}

/// The step of a column's adiabat that cools through CO₂'s critical
/// temperature: the air it lifts, its gases, its pressure, bar, and the
/// step's height in `ln p`, as [`climb`] takes them.
#[derive(Clone, Copy)]
struct CriticalStep {
    parcel: Parcel,
    level: PartialPressures,
    p_here: f64,
    h: f64,
}

impl CriticalStep {
    /// The height, in `ln p` above the step's start, at which its air
    /// (`air` without its condensates) reaches CO₂'s critical temperature
    /// when none of its CO₂ condenses.
    fn crossing(&self, air: &DryAir) -> f64 {
        let Self {
            parcel, p_here, h, ..
        } = *self;
        // Without CO₂ in its level, a step finds no CO₂ onset.
        let level = PartialPressures {
            co2: 0.0,
            ..self.level
        };
        let cooled = |g: f64| {
            let mut lifted = parcel;
            climb(
                air,
                &mut lifted,
                &level,
                p_here,
                p_here * (-g * h).exp(),
                g * h,
            );
            CO2_CRITICAL_TEMPERATURE - lifted.temperature_k
        };
        onset_fraction(cooled) * h
    }
}

/// One step of the column's adiabat ([`built_column`]): `parcel`, at the
/// level of gases `level` and pressure `p_here`, lifted by `h` in `ln p`
/// to `p`, its temperature and its saturations moved there.
fn climb(air: &DryAir, parcel: &mut Parcel, level: &PartialPressures, p_here: f64, p: f64, h: f64) {
    let Parcel {
        vapour_share,
        co2_share,
        n2_share,
        ch4_share,
        ..
    } = *parcel;
    let start = parcel.temperature_k;
    let mut t = start;
    let (mut saturated, mut co2_saturated, mut n2_saturated, mut ch4_saturated) = (
        parcel.saturated,
        parcel.co2_saturated,
        parcel.n2_saturated,
        parcel.ch4_saturated,
    );

    // Midpoint (second-order Runge–Kutta) step up the adiabat. Where
    // CO₂ saturates (so cold an air holds next to no water), its
    // pseudo-adiabat; where methane does, methane's; where N₂ does,
    // N₂'s, which takes precedence over methane's (a declared choice:
    // no source read treats both condensing at once; methane's share
    // then only follows its saturation, `built_column`), as methane's
    // does over CO₂'s (so cold an air holds little CO₂, whose share also
    // only follows its saturation, and whose onset under methane's lapse
    // is still found at the step's top; both the user's choices of
    // 2026-12-19, Wiki study 91, and both occur in tier 1). The step in
    // which water, CO₂, methane or N₂ first saturates is split where
    // it does, the rest taken on its
    // pseudo-adiabat, so that the column moves smoothly with the
    // grid and the surface: the onset is the root of the gas's
    // excess `ln(p / p_sat)` on the step's own path, taken over a
    // share `g` of `h` as the step before the split
    // ([`onset_fraction`]; linear across the step, it sawed with
    // the grid, #999, Wiki study 79).
    let (wet, co2_wet, ch4_wet) = (saturated, co2_saturated, ch4_saturated);
    let along = |g: f64| p_here * (-g * h).exp();
    // The path before water's onset.
    let water_path = |g: f64| {
        let gh = g * h;
        if wet {
            saturated_step(air, start, p_here, gh)
        } else {
            let half = start - 0.5 * gh * lapse(air, start, vapour_share);
            start - gh * lapse(air, half, vapour_share)
        }
    };
    // The path before CO₂'s onset, with water's split `(f, crossed)`.
    let co2_path = |g: f64, water: Option<(f64, f64)>| match water {
        Some((f, crossed)) if g > f => saturated_step(air, crossed, along(f), (g - f) * h),
        _ => water_path(g),
    };
    // The path before methane's onset, with water's and CO₂'s splits.
    let ch4_path = |g: f64, water: Option<(f64, f64)>, co2: Option<(f64, f64)>| {
        if co2_wet {
            co2_step(air, start, p_here, g * h)
        } else {
            match co2 {
                Some((f, crossed)) if g > f => co2_step(air, crossed, along(f), (g - f) * h),
                _ => co2_path(g, water),
            }
        }
    };
    // The path before N₂'s onset, with water's, CO₂'s and methane's
    // splits.
    let n2_path =
        |g: f64, water: Option<(f64, f64)>, co2: Option<(f64, f64)>, ch4: Option<(f64, f64)>| {
            if ch4_wet {
                ch4_step(air, start, p_here, g * h)
            } else {
                match ch4 {
                    Some((f, crossed)) if g > f => ch4_step(air, crossed, along(f), (g - f) * h),
                    _ => ch4_path(g, water, co2),
                }
            }
        };
    let mut water_split = None;
    let mut co2_split = None;
    let mut ch4_split = None;
    if n2_saturated {
        t = n2_step(air, t, p_here, h);
    } else if ch4_saturated {
        t = ch4_step(air, t, p_here, h);
    } else if co2_saturated {
        t = co2_step(air, t, p_here, h);
    } else {
        let mut next = water_path(1.0);
        if !saturated && vapour_share > 0.0 && next < WATER_CRITICAL_K {
            let excess = |t: f64, p: f64| {
                (vapour_share * p / vapour_saturation_bar(t.min(WATER_CRITICAL_K))).ln()
            };
            let (below, above) = (excess(t, p_here), excess(next, p));
            if above >= 0.0 {
                let f = if below >= 0.0 {
                    0.0
                } else {
                    onset_fraction(|g| excess(water_path(g), along(g)))
                };
                let crossed = water_path(f);
                water_split = Some((f, crossed));
                next = saturated_step(air, crossed, along(f), (1.0 - f) * h);
                saturated = true;
            }
        }
        // Above CO₂'s critical point it does not condense: a step
        // that starts above it saturates where it cools through it at
        // the earliest, just below it, as N₂'s does below.
        let critical = CO2_CRITICAL_TEMPERATURE;
        let below = co2_excess(t, level.co2);
        let above = co2_excess(next, co2_share * p * (1.0 - vapour_share));
        if level.co2 > 0.0 && next < critical && above >= 0.0 {
            let cooled = if t >= critical {
                (t - critical) / (t - next)
            } else {
                0.0
            };
            let f = if below >= 0.0 {
                0.0
            } else {
                let co2 = |g: f64| co2_share * along(g) * (1.0 - vapour_share);
                onset_fraction(|g| co2_excess(co2_path(g, water_split), co2(g)))
            }
            .max(cooled);
            let crossed = co2_path(f, water_split).min(critical.next_down());
            co2_split = Some((f, crossed));
            t = co2_step(air, crossed, along(f), (1.0 - f) * h);
            co2_saturated = true;
        } else {
            t = next;
        }
    }
    // Methane's onset, as N₂'s below, unless N₂ already sets the
    // temperature.
    let critical = METHANE_CRITICAL_TEMPERATURE;
    if !n2_saturated && !ch4_saturated && level.ch4 > 0.0 && t < critical {
        let share = ch4_share.unwrap_or_else(|| air.ch4_share(co2_share, n2_share));
        let below = ch4_excess(start, level.ch4);
        let above = ch4_excess(t, share * p * (1.0 - vapour_share));
        if above >= 0.0 {
            let cooled = if start >= critical {
                (start - critical) / (start - t)
            } else {
                0.0
            };
            let f = if below >= 0.0 {
                0.0
            } else {
                let ch4 = |g: f64| share * along(g) * (1.0 - vapour_share);
                onset_fraction(|g| ch4_excess(ch4_path(g, water_split, co2_split), ch4(g)))
            }
            .max(cooled);
            let crossed = ch4_path(f, water_split, co2_split).min(critical.next_down());
            ch4_split = Some((f, crossed));
            t = ch4_step(air, crossed, along(f), (1.0 - f) * h);
            ch4_saturated = true;
        }
    }
    // CO₂'s onset under methane's lapse, which keeps setting the
    // temperature: the air still saturates its CO₂ where it cools to its
    // frost point ([`co2_saturates`]), taken at the step's top.
    if ch4_saturated && !co2_saturated && level.co2 > 0.0 {
        co2_saturated = co2_excess(t, co2_share * p * (1.0 - vapour_share)) >= 0.0;
    }
    // N₂'s onset, as CO₂'s. Above N₂'s critical point it does not
    // condense: a step that starts above it saturates where it cools
    // through it at the earliest, just below it (the excess, held at
    // the critical pressure above it, would put an N₂ thicker than
    // that at the start, where the pseudo-adiabat has no curve and
    // no latent heat).
    let critical = NITROGEN_CRITICAL_TEMPERATURE.0;
    if !n2_saturated && level.n2 > 0.0 && t < critical {
        // Its partial pressure at `t` and `p`: methane saturated under it
        // leaves the air along the step, so N₂'s share rises within it
        // (held at the level's, the onset came late and the air above
        // jumped where it crossed a level, #1451).
        let n2_bar = |t: f64, p: f64| {
            let dry = p * (1.0 - vapour_share);
            let share = n2_share.unwrap_or_else(|| {
                let ch4 = if ch4_saturated {
                    let held = ch4_share.unwrap_or_else(|| air.ch4_share(co2_share, None));
                    Some(held.min(methane_saturation_bar(t) / dry))
                } else {
                    ch4_share
                };
                air.n2_share(co2_share, ch4)
            });
            share * dry
        };
        let below = n2_excess(start, level.n2);
        let above = n2_excess(t, n2_bar(t, p));
        if above >= 0.0 {
            let cooled = if start >= critical {
                (start - critical) / (start - t)
            } else {
                0.0
            };
            let f = if below >= 0.0 {
                0.0
            } else {
                onset_fraction(|g| {
                    let t = n2_path(g, water_split, co2_split, ch4_split);
                    n2_excess(t, n2_bar(t, along(g)))
                })
            }
            .max(cooled);
            let crossed = n2_path(f, water_split, co2_split, ch4_split).min(critical.next_down());
            t = n2_step(air, crossed, along(f), (1.0 - f) * h);
            n2_saturated = true;
        }
    }
    *parcel = Parcel {
        temperature_k: t,
        saturated,
        co2_saturated,
        n2_saturated,
        ch4_saturated,
        ..*parcel
    };
}

/// The sky and humidity of a column.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Sky {
    /// The climate's: its water clouds radiate in its place
    /// ([`outgoing_longwave`]) and its troposphere's humidity falls with
    /// the pressure ([`relative_humidity`]).
    Cloudy,
    /// The same air under a clear sky.
    Clear,
    /// The moist plateau's: a clear sky over a troposphere saturated
    /// above where its vapour condenses, as the line-by-line plateaus of
    /// Goldblatt et al. 2013 and Kopparapu et al. 2013 (§3.1, "a fully
    /// saturated troposphere") take it.
    Plateau,
}

impl Sky {
    /// The sky as a number of the memo's key.
    fn key(self) -> f64 {
        match self {
            Sky::Cloudy => 0.0,
            Sky::Clear => 1.0,
            Sky::Plateau => 2.0,
        }
    }
}

/// Source: the floor of the troposphere's relative humidity profile, as
/// a share of the surface pressure: `RH_s (Q − 0.02) / (1 − 0.02)`,
/// Manabe & Wetherald 1967 (*J. Atmos. Sci.* 24, 241,
/// doi:10.1175/1520-0469(1967)024<0241:TEOTAW>2.0.CO;2, eq. 2, read in
/// the scan GFDL hosts, Wiki study 33). They fit the line to observed
/// hemispheric means of relative humidity (their Fig. 3) and floor the
/// stratosphere's mixing ratio at 3e-6 g/g (their eq. 3); this column
/// ends the line at its cold trap instead. Kluft et al. 2019 (*J.
/// Climate* 32, 8111, doi:10.1175/JCLI-D-18-0774.1, §2b) number the line
/// 3, which is the paper's stratospheric floor. Below 0 °C the column
/// refers the humidity to ice; climlab refers it to liquid water and
/// Kluft et al. to a mix (study 32); the 1967 paper speaks only of "the
/// saturation vapor pressure of water vapor".
const HUMIDITY_FLOOR_SHARE: f64 = 0.02;

/// Relative humidity of the troposphere at `share` of the surface
/// pressure (`Q = p / p_s` of the whole air), over a surface at `surface`
/// relative humidity: `RH_s (Q − 0.02) / (1 − 0.02)`
/// ([`HUMIDITY_FLOOR_SHARE`], Manabe & Wetherald 1967). The surface keeps
/// its own humidity; the air dries upwards, to none at 2 % of the surface
/// pressure.
fn relative_humidity(surface: f64, share: f64) -> f64 {
    surface * ((share - HUMIDITY_FLOOR_SHARE) / (1.0 - HUMIDITY_FLOOR_SHARE)).max(0.0)
}

/// How a column is built: its sky and humidity and its pressure grid,
/// `levels_per_decade` levels per decade from the surface up to
/// `top_share` of the surface pressure, never above `top_bar`. Every
/// column of the model is one of these, through one builder.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Profile {
    sky: Sky,
    levels_per_decade: f64,
    top_share: f64,
    top_bar: f64,
}

impl Profile {
    /// The climate's column: its water clouds, its falling humidity, on
    /// [`LEVELS_PER_DECADE`] up to [`TOP_SHARE`] of the surface pressure
    /// (never above [`TOP_BAR`]).
    pub const CLIMATE: Profile = Profile {
        sky: Sky::Cloudy,
        levels_per_decade: LEVELS_PER_DECADE,
        top_share: TOP_SHARE,
        top_bar: TOP_BAR,
    };

    /// [`Profile::CLIMATE`] under a clear sky.
    pub const CLEAR: Profile = Profile {
        sky: Sky::Clear,
        ..Profile::CLIMATE
    };

    /// [`Profile::CLIMATE`] under a clear sky over a troposphere saturated
    /// above where its vapour condenses: the column whose maximum outgoing
    /// radiation is the moist limit a wet surface runs away past.
    pub const SATURATED: Profile = Profile {
        sky: Sky::Plateau,
        ..Profile::CLIMATE
    };

    /// [`Profile::SATURATED`] on the finer grid of
    /// [`PLATEAU_LEVELS_PER_DECADE`], for the moist plateau: Goldblatt et
    /// al. 2013's and the other line-by-line plateaus are clear-sky and
    /// saturated.
    pub const PLATEAU: Profile = Profile {
        levels_per_decade: PLATEAU_LEVELS_PER_DECADE,
        ..Profile::SATURATED
    };

    /// [`Profile::CLIMATE`] on the finer grid of
    /// [`CO2_PLATEAU_LEVELS_PER_DECADE`], for a body whose CO₂ condenses
    /// in its column (Wiki study 81).
    pub const CO2_PLATEAU: Profile = Profile {
        levels_per_decade: CO2_PLATEAU_LEVELS_PER_DECADE,
        ..Profile::CLIMATE
    };

    /// The column the star's near infrared crosses (the shortwave of PR
    /// 2b-2, through [`levels`]): the same adiabats and the same falling
    /// humidity as the climate's, on a coarser grid
    /// ([`SHORTWAVE_LEVELS_PER_DECADE`], up to [`SHORTWAVE_TOP_SHARE`] of
    /// the surface pressure), clear.
    pub const SHORTWAVE: Profile = Profile {
        sky: Sky::Clear,
        levels_per_decade: SHORTWAVE_LEVELS_PER_DECADE,
        top_share: SHORTWAVE_TOP_SHARE,
        top_bar: f64::INFINITY,
    };

    /// This profile on `levels_per_decade` levels per decade: the grid
    /// against which a report measures what the climate's resolves
    /// (#1310).
    pub const fn on(self, levels_per_decade: f64) -> Profile {
        Profile {
            levels_per_decade,
            ..self
        }
    }

    /// This profile up to `top_share` of the surface pressure.
    #[cfg(test)]
    pub(crate) const fn up_to(self, top_share: f64) -> Profile {
        Profile { top_share, ..self }
    }
}

/// Outgoing longwave radiation of a column with surface partial pressures
/// `gases` (`gases.h2o` the vapour at the surface) and the ozone column
/// `ozone` (laid out by [`OzoneProfile`]: none in an air without it) over a surface at
/// `surface`, whose temperature never falls below `skin` (its
/// stratosphere, [`skin_temperature`]; 0 K for none), on a body of
/// surface gravity `gravity`, built as `profile` says. See the module
/// documentation.
///
/// The column runs from the surface, where the vapour is `gases.h2o`
/// capped at saturation below water's critical point (and at
/// [`STEAM_MAX_BAR`] in any column, wet or runaway), up to the profile's
/// top on a log grid. Without air the surface radiates as a black body.
/// The gravity turns the pressures into the absorbers' column masses
/// (`p / g`). A negative or NaN partial pressure counts as none.
///
/// Under the climate's sky ([`Profile::CLIMATE`]) the water clouds,
/// `f` of the sky ([`super::clouds::cloud_cover`] of the surface
/// temperature and `gases.h2o`), send out the cloudy column's radiation,
/// the rest the clear column's: `(1 − f) OLR_clear + f OLR_cloudy`.
///
/// Under an `upper` profile (the upper atmosphere of a
/// radiative-convective equilibrium, issue #852), the column takes its
/// temperatures and its cold trap instead of the skin's ([`with_column`]);
/// with `None`, the skin's, as before.
///
/// `cache` keeps the last columns solved with their outgoing radiation,
/// keyed on the exact bits of their inputs (the profile's
/// [`UpperProfile::fingerprint`] among them), and the workspace of the
/// sum: a hit returns the bits a fresh column gives.
#[expect(
    clippy::too_many_arguments,
    reason = "the inputs of one column, and the caller's cache"
)]
pub fn outgoing_longwave(
    gases: &PartialPressures,
    ozone: DobsonUnit,
    surface: Kelvin,
    skin: Kelvin,
    gravity: MetrePerSecondSquared,
    profile: Profile,
    upper: Option<&UpperProfile>,
    cache: &mut ColumnCache,
) -> WattPerSquareMetre {
    let (surface_k, skin_k) = (surface.0, skin.0);
    let inputs = [
        gases.n2,
        gases.co2,
        gases.h2o,
        gases.ch4,
        gases.nh3,
        gases.so2,
        gases.o2,
        gases.ar,
        ozone.0,
        surface_k,
        skin_k,
        gravity.0,
        profile.levels_per_decade,
        profile.top_share,
        profile.top_bar,
        profile.sky.key(),
    ]
    .map(f64::to_bits);
    let mut key: ColumnKey = [0; KEY_LENGTH];
    key[..inputs.len()].copy_from_slice(&inputs);
    key[inputs.len()] = upper.map_or(0, UpperProfile::fingerprint);
    let memory = cache.memory.get_or_insert_with(Memory::new);
    if let Some(olr) = memory.find(&key) {
        return WattPerSquareMetre(olr);
    }
    let scratch = cache.scratch.get_or_insert_with(Scratch::new);
    let column = with_column(gases, surface_k, skin_k, gravity.0, profile, upper, |c| {
        radiate(&c.with_ozone(ozone), scratch)
    });
    let olr = match column {
        Some(bands) => bands.iter().sum(),
        None => STEFAN_BOLTZMANN * surface_k.max(1.0).powi(4),
    };
    memory.keep(key, olr);
    WattPerSquareMetre(olr)
}

/// Whether the column of [`outgoing_longwave`] sends out `least` or more,
/// where its first lane of bins ([`LANES`]) settles it; `false` leaves the
/// question open, to be answered by the whole column.
///
/// Every layer and every bin only adds to what the column sends out, so
/// the sum over the first bins, stopped at the layer where it reaches
/// `least`, is a lower bound (to the rounding of the single-precision
/// sum). It answers a cold body's runaway probe for a few percent of a
/// column (issue #1437): the model's Titan absorbs under 3 W/m², which
/// the top of a 380 K saturated column sends out in its first bins alone.
/// `false` at once where a black surface sends out less than `least` in
/// those bins (a temperate body's light), without air, and under clouds,
/// whose tops are blended in only once the walk has passed them.
#[expect(
    clippy::too_many_arguments,
    reason = "the inputs of one column, the flux and the caller's cache"
)]
pub fn surely_sends_out(
    least: WattPerSquareMetre,
    gases: &PartialPressures,
    ozone: DobsonUnit,
    surface: Kelvin,
    skin: Kelvin,
    gravity: MetrePerSecondSquared,
    profile: Profile,
    cache: &mut ColumnCache,
) -> bool {
    let mut black = [0.0; BANDS];
    let first = 0..BINS.div_ceil(LANES);
    spectrum::planck_bins(surface.0, first.clone(), &mut black);
    if black[first].iter().sum::<f64>() < least.0 {
        return false;
    }
    let scratch = cache.scratch.get_or_insert_with(Scratch::new);
    let lane = &mut scratch.lanes[0];
    with_column(
        gases,
        surface.0,
        skin.0,
        gravity.0,
        profile,
        None,
        |column| {
            if column.cloud.is_some() {
                return false;
            }
            let column = &column.with_ozone(ozone);
            let rates = column.rates();
            lane.bins = 0..summed_bins(column.temperature).div_ceil(LANES);
            lane.start(column, &rates);
            loop {
                let sent: f64 = lane.out[..lane.bins.len()].iter().sum();
                if sent >= least.0 {
                    return true;
                }
                if lane.next == 0 || !lane.open {
                    return false;
                }
                lane.layer(column, &rates);
            }
        },
    )
    .unwrap_or(false)
}

/// Definition: columns a [`ColumnCache`] remembers, the legacy memo's
/// size (a numerical choice with no source: audit, Wiki study 19).
const REMEMBERED: usize = 1024;

/// Definition: the entries of a [`ColumnKey`]: the eight partial
/// pressures, the ozone column, the surface and skin temperatures, the
/// gravity, the profile's levels per decade, top and sky, and the upper
/// profile's fingerprint.
const KEY_LENGTH: usize = 17;

/// The inputs of a column, as bits: the eight partial pressures, the
/// ozone column, the surface and skin temperatures, the gravity, the
/// profile's levels per decade, top and sky, and the upper profile's
/// [`UpperProfile::fingerprint`] (0 for none).
type ColumnKey = [u64; KEY_LENGTH];

/// What [`outgoing_longwave`] keeps between calls, owned by the caller:
/// the last [`REMEMBERED`] columns and their outgoing radiation, the
/// oldest replaced first, and the single-precision workspace of the sum
/// (some 270 kB). Both are allocated on first use. A planet's solves ask
/// for the same column more than once; one cache per thread of work.
#[derive(Default)]
pub struct ColumnCache {
    memory: Option<Box<Memory>>,
    scratch: Option<Box<Scratch>>,
}

impl std::fmt::Debug for ColumnCache {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ColumnCache")
            .field("remembered", &self.memory.as_ref().map_or(0, |m| m.len))
            .field("scratch", &self.scratch.is_some())
            .finish()
    }
}

/// The last [`REMEMBERED`] columns and their outgoing radiation, the
/// oldest replaced first.
struct Memory {
    keys: [ColumnKey; REMEMBERED],
    olr: [f64; REMEMBERED],
    len: usize,
    next: usize,
}

impl Memory {
    fn new() -> Box<Self> {
        Box::new(Self {
            keys: [[0; KEY_LENGTH]; REMEMBERED],
            olr: [0.0; REMEMBERED],
            len: 0,
            next: 0,
        })
    }

    fn find(&self, key: &ColumnKey) -> Option<f64> {
        (0..self.len)
            .find(|&i| self.keys[i] == *key)
            .map(|i| self.olr[i])
    }

    fn keep(&mut self, key: ColumnKey, olr: f64) {
        self.keys[self.next] = key;
        self.olr[self.next] = olr;
        self.next = (self.next + 1) % REMEMBERED;
        self.len = (self.len + 1).min(REMEMBERED);
    }
}

/// Calibration: levels per decade of the column the star's near infrared
/// is absorbed in ([`Profile::SHORTWAVE`]), a numerical choice held by
/// convergence: against sixteen per decade, three move Earth's Bond albedo
/// by under 1e-3 and its clear-sky shortwave absorption by under 1 W/m²
/// (the legacy test `albedo::tests::the_shortwave_column_is_converged`,
/// which PR 2b-2 ports).
const SHORTWAVE_LEVELS_PER_DECADE: f64 = 3.0;

/// Calibration: top of the shortwave column, as a share of the surface
/// pressure, a numerical choice with no source and no convergence test:
/// the air above holds 1 % of the column's gases, and the bands it would
/// absorb in are the strongest, whose cores the air below closes anyway.
const SHORTWAVE_TOP_SHARE: f64 = 1e-2;

/// A column's levels, as the shortwave reads them: each level's
/// temperature, partial pressures and ozone from the surface up, the span
/// in `ln p` of each layer between two levels, and the air's whole ozone
/// column, part of which lies above the top level.
pub(crate) struct Levels {
    pub(crate) levels: Vec<spectrum::Level>,
    pub(crate) spans: Vec<f64>,
    /// The air's ozone column from the surface to space, molecules per
    /// cm² ([`super::ozone::molecules_per_cm2`]; none in an air without
    /// it), which the levels' `ozone_bar` lay out
    /// ([`OzoneProfile`]).
    pub(crate) ozone_cm2: f64,
    /// Whether the levels' temperatures are the atmosphere's own (an
    /// upper profile's, [`levels_under`]) rather than the adiabat's with
    /// no stratosphere ([`levels`]).
    pub(crate) real_temperatures: bool,
}

/// The levels of the column of `gases` over a surface at `surface_k` on a
/// body of surface gravity `gravity_m_s2`, built as `profile` says, with
/// no stratosphere ([`Profile::SHORTWAVE`]: the albedo is solved before
/// the skin it sets, and the air above the tropopause absorbs next to
/// none of the near infrared that its gases' lines take), and the ozone
/// column `ozone` laid out in it ([`OzoneProfile`], as the infrared column
/// lays it out). `None` without air.
pub(crate) fn levels(
    gases: &PartialPressures,
    surface_k: f64,
    gravity_m_s2: f64,
    ozone: DobsonUnit,
    profile: Profile,
) -> Option<Levels> {
    column_levels(gases, surface_k, gravity_m_s2, ozone, profile, None)
}

/// [`levels`] under the `upper` profile ([`with_column`]): the levels of a
/// column whose temperatures are the upper atmosphere's from its
/// tropopause up, and its adiabat plus the profile's excess under it.
/// `None` without air.
pub(crate) fn levels_under(
    gases: &PartialPressures,
    surface_k: f64,
    gravity_m_s2: f64,
    ozone: DobsonUnit,
    profile: Profile,
    upper: &UpperProfile,
) -> Option<Levels> {
    column_levels(gases, surface_k, gravity_m_s2, ozone, profile, Some(upper))
}

/// The levels of [`levels`] and [`levels_under`].
fn column_levels(
    gases: &PartialPressures,
    surface_k: f64,
    gravity_m_s2: f64,
    ozone: DobsonUnit,
    profile: Profile,
    upper: Option<&UpperProfile>,
) -> Option<Levels> {
    with_column(gases, surface_k, 0.0, gravity_m_s2, profile, upper, |c| {
        let c = c.with_ozone(ozone);
        Levels {
            levels: (0..=c.top()).map(|i| c.level(i)).collect(),
            spans: (0..c.top()).map(|i| c.span(i)).collect(),
            ozone_cm2: if c.ozone.holds() {
                molecules_per_cm2(ozone)
            } else {
                0.0
            },
            real_temperatures: upper.is_some(),
        }
    })
}

/// The upper profile of today's column (Wiki study 46 § 3, the first
/// pass of issue #852's equilibrium): the column of `gases` over
/// `surface` under a stratosphere at `skin`, on `gravity`, built as
/// `profile` says, against its adiabat (the same column with no skin
/// hold), through [`UpperProfile::new`]. Where the column reaches the
/// skin it holds it, warmer than the adiabat above, so the tropopause
/// falls there. `None` without air, or where the column never reaches
/// the skin.
pub fn skin_profile(
    gases: &PartialPressures,
    surface: Kelvin,
    skin: Kelvin,
    gravity: MetrePerSecondSquared,
    profile: Profile,
) -> Option<UpperProfile> {
    let column = |skin_k: f64| column_temperatures(gases, surface.0, skin_k, gravity.0, profile);
    let (pressure, temperature) = column(skin.0)?;
    let (_, adiabat) = column(0.0)?;
    let reaches = matches!(
        (temperature.last(), adiabat.last()),
        (Some(&t), Some(&a)) if t > a + RADIATIVE_MARGIN_K
    );
    if !reaches {
        return None;
    }
    UpperProfile::new(pressure, temperature, adiabat)
}

/// The pressures, bar, and temperatures, K, of the levels of the column
/// of `gases` over a surface at `surface_k` under a stratosphere at
/// `skin_k` (0 K for none: the adiabat continued), on a body of surface
/// gravity `gravity_m_s2`, built as `profile` says, from the ground up.
/// `None` without air.
pub(crate) fn column_temperatures(
    gases: &PartialPressures,
    surface_k: f64,
    skin_k: f64,
    gravity_m_s2: f64,
    profile: Profile,
) -> Option<(Vec<f64>, Vec<f64>)> {
    with_column(gases, surface_k, skin_k, gravity_m_s2, profile, None, |c| {
        let pressure: Vec<f64> = c.levels.iter().map(PartialPressures::total).collect();
        (pressure, c.temperature.to_vec())
    })
}

/// The CO₂ partial pressure a surface at `surface` keeps in an air of
/// `gases` on `gravity`, its column built as `profile` says (Wiki study
/// 85):
///
/// - under CO₂'s critical temperature, its saturation there
///   ([`co2_saturation_bar`]), the excess condensing on the ground (von
///   Paris et al. 2013, A&A 549, A94, doi:10.1051/0004-6361/201219684,
///   §2.2 eq. 5, `p_CO2(T_surf) = min(p_vap(T_surf), p_CO2)`);
/// - from it up, the surface CO₂ whose partial pressure would be CO₂'s
///   critical pressure where the column's adiabat (no skin) cools through
///   the critical temperature: the surface's CO₂ scaled by the critical
///   pressure over the CO₂ the column holds there. That is the CO₂ of
///   the last level that condenses none (the one under the crossing),
///   thinned in step with the pressure up to the crossing, itself read on
///   that level's air lifted along the column's own step with no CO₂
///   condensing ([`CriticalStep::crossing`]). Nothing is read from the
///   level above the crossing (the colder one): the column has already
///   condensed its CO₂ to its saturation there (read there, the kept CO₂
///   jumped by about 30 % each time the crossing changed level, #1421)
///   and warmed it by the latent heat (the crossing interpolated towards
///   its temperature, the kept CO₂ folded once per level, #1447, Wiki
///   study 93 § 6). A column that cools through
///   the critical temperature above the critical pressure would meet
///   CO₂'s coexistence curve inside a dense fluid, which no source
///   read models as an atmosphere: von Paris et al. (§2.2) do not model
///   it. This bound is the model's domain, not a law (study 85, § 4); it
///   leaves Venus's 92 bar at 737 K in the air, whose adiabat reaches the
///   critical temperature far under the critical pressure. Infinite where
///   the surface's CO₂ is at most the critical pressure (the CO₂ only
///   thins upward) or where the adiabat never cools through it.
///
/// `None` where its column cannot be built ([`with_column`]).
pub fn co2_kept(
    gases: &PartialPressures,
    surface: Kelvin,
    gravity: MetrePerSecondSquared,
    profile: Profile,
) -> Option<Bar> {
    if surface.0 < CO2_CRITICAL_TEMPERATURE {
        return Some(Bar(co2_saturation_bar(surface.0)));
    }
    let critical = CO2_CRITICAL_PRESSURE_PA / PASCALS_PER_BAR;
    if gases.co2 <= critical {
        return Some(Bar(f64::INFINITY));
    }
    built_column(
        gases,
        surface.0,
        0.0,
        gravity.0,
        profile,
        None,
        &[],
        |c, _, _, critical_step| {
            Bar(critical_step.map_or(f64::INFINITY, |step| {
                let up = step.crossing(&DryAir::of(gases));
                c.levels[0].co2 * critical / (step.level.co2 * (-up).exp())
            }))
        },
    )
}

/// The adiabat of [`column_temperatures`] (no skin) continued from each
/// level of its column held at `temperature_k`, from the ground up: the
/// temperature, K, at which the air of level `i`, lifted from
/// `temperature_k[i]`, reaches level `i + 1`, by the step the column
/// takes up its own adiabat ([`climb`]). The air lifted is the column's at
/// level `i` (its water, CO₂, N₂ and methane shares). No warmer than the adiabat
/// there, it condenses what the adiabat condenses (cooling only condenses
/// more), and the step's own onsets add what starts to; warmer, whether
/// its water, CO₂, N₂ or methane condenses is decided afresh at `temperature_k[i]`
/// by those onsets, so that it rises dry until it saturates. From a level
/// of the adiabat itself it gives the adiabat's next level. The
/// criterion of Manabe & Strickler's (1964, § 2b) convective layers,
/// read in Wiki study 83 § 2: level `i + 1` belongs to level `i`'s
/// region when it is not warmer than this. No solver reads it since the
/// free surface's ground block reaches the highest level on the adiabat
/// (Wiki study 83 § 17); a boundary placed between levels (#1365) would.
/// `None` without air, or unless `temperature_k` holds one temperature
/// per level of the column.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "its tests read it; #1365's detector would")
)]
pub(crate) fn continued_adiabat(
    gases: &PartialPressures,
    surface_k: f64,
    gravity_m_s2: f64,
    profile: Profile,
    temperature_k: &[f64],
) -> Option<Vec<f64>> {
    built_column(
        gases,
        surface_k,
        0.0,
        gravity_m_s2,
        profile,
        None,
        temperature_k,
        |c, _, continued, _| {
            (c.temperature.len() == temperature_k.len()).then(|| continued.to_vec())
        },
    )
    .flatten()
}

/// The infrared [`Sweep`] of the column [`outgoing_longwave`] radiates
/// (under the `upper` profile, its temperatures and its water, or held at
/// the skin without one), with the ozone column `ozone` laid out in it,
/// and its levels' pressures, bar, and temperatures, K: the start of the
/// radiative-convective equilibrium ([`super::rce::Equilibrium::start`]). `None`
/// without air.
pub(crate) fn column_sweep(
    gases: &PartialPressures,
    ozone: DobsonUnit,
    surface_k: f64,
    skin_k: f64,
    gravity_m_s2: f64,
    profile: Profile,
    upper: Option<&UpperProfile>,
) -> Option<(Sweep, Vec<f64>, Vec<f64>)> {
    with_column(
        gases,
        surface_k,
        skin_k,
        gravity_m_s2,
        profile,
        upper,
        |c| {
            let pressure: Vec<f64> = c.levels.iter().map(PartialPressures::total).collect();
            (
                Sweep::new(&c.with_ozone(ozone)),
                pressure,
                c.temperature.to_vec(),
            )
        },
    )
}

/// Source: the least water of the stratosphere, 3e-6 g per g of air
/// (Manabe & Wetherald 1967, *J. Atmos. Sci.* 24, 241,
/// doi:10.1175/1520-0469(1967)024<0241:TEOTAW>2.0.CO;2, eq. 3: "the
/// minimum value of mixing ratio r_min"), which the column under an
/// upper profile keeps at its cold trap where the ice can hold it (Wiki
/// study 46 § 5).
const R_MIN_MASS_SHARE: f64 = 3e-6;

/// Builds the column of [`outgoing_longwave`] under a stratosphere at
/// `skin_k` as `profile` says and hands it to `use_column` (the fast sum
/// [`radiate`], the shortwave's [`levels`], or the tests' reference sum);
/// `None` without air.
///
/// Under an `upper` profile (rule C, Wiki study 46 § 9) the skin is not
/// held: each level takes the
/// adiabat's temperature plus the profile's excess, read in σ
/// ([`UpperProfile::excess_in_sigma`], Wiki study 49 § 4), its water read
/// there by the rule above the switch (so continuous across it, study 49
/// § 1), while the adiabat itself climbs untouched, until the switch, the first level at
/// or above the tropopause where the adiabat plus the excess is no warmer
/// than the profile; from there the profile's temperatures
/// ([`UpperProfile::at`]). "At or above the tropopause" is read in
/// `σ = p / p_s`, against the ground the profile was solved over
/// ([`UpperProfile::reaches_tropopause`]): where the vapour lifts the
/// surface pressure, a level would otherwise slide under the tropopause's
/// pressure and take the adiabat, a step in the outgoing flux. The
/// profile's own temperatures are still read in pressure. The switch rises with a
/// warmer surface, the temperature continuous there; with a colder one it
/// is the tropopause.
/// From the ground the water is `min(saturation, max(humidity law,
/// r_min))` ([`R_MIN_MASS_SHARE`] as a share of the air through the dry
/// air's molar mass), the least kept up to the profile's cold point (which
/// counts as a level of its own) from the switch and held above it
/// (study 46 § 5); CO₂ and N₂ keep the least share their saturation
/// leaves, as under the skin, and methane the least its saturation at each
/// level's own temperature leaves, by one rule on both sides of the switch
/// too (#1496).
fn with_column<R>(
    gases: &PartialPressures,
    surface_k: f64,
    skin_k: f64,
    gravity_m_s2: f64,
    profile: Profile,
    upper: Option<&UpperProfile>,
    use_column: impl FnOnce(&Column) -> R,
) -> Option<R> {
    built_column(
        gases,
        surface_k,
        skin_k,
        gravity_m_s2,
        profile,
        upper,
        &[],
        |c, _, _, _| use_column(c),
    )
}

/// Whether CO₂ reaches its saturation somewhere in the column of `gases`
/// over `surface` under a stratosphere at `skin`, on `gravity`, built as
/// `profile` says, so that the air above follows CO₂'s pseudo-adiabat:
/// [`with_column`]'s own onset, met at the surface or on the way up,
/// below the skin (where the air reaches the skin first, its CO₂ only
/// keeps the share of its cold trap, and this is `false`). The test that
/// sends the climate to [`Profile::CO2_PLATEAU`] (Wiki study 81 § 7).
/// `false` without air.
pub fn co2_saturates(
    gases: &PartialPressures,
    surface: Kelvin,
    skin: Kelvin,
    gravity: MetrePerSecondSquared,
    profile: Profile,
) -> bool {
    built_column(
        gases,
        surface.0,
        skin.0,
        gravity.0,
        profile,
        None,
        &[],
        |_, co2, _, _| co2,
    )
    .unwrap_or(false)
}

/// [`with_column`], `use_column` also told whether the column's CO₂
/// saturated anywhere, for each level `i` under the top that `from`
/// holds a temperature for (none when it is empty), the temperature its
/// adiabat continued from there reaches at level `i + 1`
/// ([`continued_adiabat`]), and the first step that cools through CO₂'s
/// critical temperature, if any does ([`co2_kept`]).
#[expect(
    clippy::too_many_arguments,
    reason = "the inputs of one column, the levels to continue and its use"
)]
fn built_column<R>(
    gases: &PartialPressures,
    surface_k: f64,
    skin_k: f64,
    gravity_m_s2: f64,
    profile: Profile,
    upper: Option<&UpperProfile>,
    from: &[f64],
    use_column: impl FnOnce(&Column, bool, &[f64], Option<&CriticalStep>) -> R,
) -> Option<R> {
    let Profile {
        sky,
        levels_per_decade,
        top_share,
        top_bar,
    } = profile;
    let surface_k = surface_k.max(1.0);
    let air = DryAir::of(gases);
    let haze = super::veils::haze(gases);
    let steam = if gases.h2o > 0.0 {
        gases.h2o.min(STEAM_MAX_BAR)
    } else {
        0.0
    };
    let supercritical = surface_k >= WATER_CRITICAL_K;
    let vapour = if supercritical {
        steam
    } else {
        steam.min(vapour_saturation_bar(surface_k))
    };
    let surface_bar = air.pressure + vapour;
    if surface_bar <= 0.0 {
        return None;
    }
    let top_bar = (surface_bar * top_share).min(top_bar);
    let span = (surface_bar / top_bar).ln();
    // Fixed steps in ln p from the surface, the last one shorter, so that
    // the outgoing radiation does not jump as the surface pressure moves.
    let step = (std::f64::consts::LN_10 / levels_per_decade).max(span / MAX_LEVELS as f64);
    let n = ((span / step).ceil() as usize).clamp(1, MAX_LEVELS);
    let last = span - (n - 1) as f64 * step;

    // Temperature and gases of each level, from the surface up.
    let mut temperature = [0.0; MAX_LEVELS + 1];
    let mut continued = Vec::new();
    let mut critical_step = None;
    let mut levels = [PartialPressures::default(); MAX_LEVELS + 1];
    let mut saturated = !supercritical && steam >= vapour_saturation_bar(surface_k);
    let mut frozen = false;
    let mut vapour_share = vapour / surface_bar;
    let mut t = surface_k;
    let mut p = surface_bar;
    let (ratio, last_ratio) = ((-step).exp(), (-last).exp());
    // CO₂'s share of the dry air: where the air reaches its saturation it
    // condenses, the air follows its pseudo-adiabat ([`co2_lapse`]) and
    // the share falls to what saturation leaves; above the skin it keeps
    // the share of its cold trap.
    let mut co2_share = if air.pressure > 0.0 {
        air.gases.co2 / air.pressure
    } else {
        0.0
    };
    let mut co2_saturated = false;
    // N₂'s share of the dry air once its condensation has thinned it (as
    // the CO₂'s, but kept apart until then so that a column whose N₂ never
    // condenses keeps its gases' bits), and whether the air follows N₂'s
    // pseudo-adiabat ([`n2_lapse`]): from where its N₂ reaches its
    // saturation, the air's main gas, it does whatever the vapour and the
    // CO₂ (frozen out so cold) do.
    let mut n2_share: Option<f64> = None;
    let mut n2_saturated = false;
    // Methane's share of the dry air once its condensation has thinned it,
    // and whether the air follows methane's pseudo-adiabat ([`ch4_lapse`]),
    // as N₂'s: the ground's methane up to where it saturates (Niemann et
    // al. 2010, §4.1: Titan's mixing ratio is uniform up to about 7 km,
    // where the air reaches saturation), then what saturation leaves, then
    // above the cold trap the share the parcel has there, as the CO₂ and
    // the N₂ (#1451). Without an upper profile this is the methane that
    // radiates at each level (issue #744): no supersaturation (Firanescu
    // et al. 2011: 100 ± 6 % up to about 20 km), and a pure methane
    // condensate (issue #1422).
    let mut ch4_share: Option<f64> = None;
    let mut ch4_saturated = false;
    // The methane that radiates under an upper profile, once thinned: the
    // least share the saturation at each level's own temperature leaves on
    // the way up, on both sides of the switch. The parcel's, saturated on
    // the adiabat under the switch and on the profile above it, jumped
    // where the tropopause moved, and the outgoing flux with it (#1496).
    let mut ch4_radiating: Option<f64> = None;
    // The vapour that radiates: in the climate's columns the troposphere's
    // relative humidity falls with the pressure from the surface's
    // ([`relative_humidity`]), the temperature still following the
    // adiabats above; above the cold trap, the mixing ratio it leaves.
    // A supercritical level holds its vapour as a gas. Over a saturated
    // or supercritical surface (a boiling ocean, a runaway's steam,
    // where the vapour is the air rather than a trace in it) the column
    // stays saturated, as Kopparapu et al. 2013 (§2, §3.1) take their
    // moist and runaway atmospheres.
    let falling = sky != Sky::Plateau && !supercritical && !saturated;
    let surface_humidity = if falling {
        (vapour / vapour_saturation_bar(surface_k)).min(1.0)
    } else {
        1.0
    };
    let mut trapped_share: Option<f64> = None;
    // Under an upper profile: whether the column has switched to its
    // temperatures, the water's floor as a share of the air, and the
    // profile's cold point (bar, K).
    let mut switched = false;
    let floor_share = R_MIN_MASS_SHARE * air.gases.molar_mass() / H2O_MOLAR_MASS;
    let cold = upper.map(|u| {
        let (p, t) = u.cold_point();
        (p.0, t.0)
    });
    // The water under an upper profile at `p` and `t`, on both sides of
    // the switch: the humidity law, at least the floor, at most the
    // saturation.
    let trap_share = |p: f64, t: f64| {
        let saturation = vapour_saturation_bar(t).min(p) / p;
        let law = relative_humidity(surface_humidity, p / surface_bar) * saturation;
        saturation.min(law.max(floor_share))
    };
    for i in 0..=n {
        // Under an upper profile, below the switch: the profile's excess
        // over its adiabat added to this adiabat, the humidity read there.
        let t_level = match upper {
            Some(upper) if !switched => t + upper.excess_in_sigma(p, surface_bar),
            _ => t,
        };
        let mut v = vapour_share * p;
        if falling {
            if let Some(share) = trapped_share {
                v = v.min(share * p);
            } else if t < WATER_CRITICAL_K {
                if upper.is_some() {
                    // The switch's rule below it too, so that the water does
                    // not jump where the tropopause moves (Wiki study 49 § 1).
                    v = v.min(p * trap_share(p, t_level));
                } else {
                    let profile = relative_humidity(surface_humidity, p / surface_bar);
                    v = v.min(profile * vapour_saturation_bar(t_level));
                }
            }
        }
        let dry_here = p - v;
        let level = air.with_condensed(
            dry_here,
            v,
            co2_share * dry_here,
            n2_share.map(|n2| n2 * dry_here),
            ch4_share.map(|ch4| ch4 * dry_here),
        );
        temperature[i] = t_level;
        levels[i] = level;
        if upper.is_some() && air.gases.ch4 > 0.0 && dry_here > 0.0 {
            if t_level < METHANE_CRITICAL_TEMPERATURE {
                let share = ch4_radiating.unwrap_or_else(|| air.ch4_share(co2_share, n2_share));
                let most = methane_saturation_bar(t_level) / dry_here;
                if most < share {
                    ch4_radiating = Some(most);
                }
            }
            levels[i] = air.with_condensed(
                dry_here,
                v,
                co2_share * dry_here,
                n2_share.map(|n2| n2 * dry_here),
                // At most what the CO₂ and the condensed N₂, whose share is
                // read over the parcel's methane, leave of the dry air.
                ch4_radiating.map(|ch4| {
                    ch4.min((1.0 - co2_share - n2_share.unwrap_or(0.0)).max(0.0)) * dry_here
                }),
            );
        }
        if i == n {
            break;
        }
        let (h, r) = if i + 1 == n {
            (last, last_ratio)
        } else {
            (step, ratio)
        };
        let p_here = p;
        p *= r;
        // The adiabat continued from this level's temperature in `from`:
        // its air, whose saturations hold where it is no warmer than the
        // adiabat here (cooling only condenses more), decided afresh by
        // the step's own onsets where it is warmer.
        if let Some(&from_k) = from.get(i) {
            let colder = from_k <= t;
            let mut parcel = Parcel {
                temperature_k: from_k,
                saturated: saturated && colder,
                vapour_share,
                co2_share,
                co2_saturated: co2_saturated && colder,
                n2_share,
                n2_saturated: n2_saturated && colder,
                ch4_share,
                ch4_saturated: ch4_saturated && colder,
            };
            climb(&air, &mut parcel, &level, p_here, p, h);
            continued.push(parcel.temperature_k);
        }
        if frozen {
            continue;
        }
        let start = t;
        if let Some(upper) = upper.filter(|_| switched) {
            t = upper.at(p);
        } else {
            let mut parcel = Parcel {
                temperature_k: t,
                saturated,
                vapour_share,
                co2_share,
                co2_saturated,
                n2_share,
                n2_saturated,
                ch4_share,
                ch4_saturated,
            };
            let lifted = parcel;
            climb(&air, &mut parcel, &level, p_here, p, h);
            if critical_step.is_none()
                && level.co2 > 0.0
                && t >= CO2_CRITICAL_TEMPERATURE
                && parcel.temperature_k < CO2_CRITICAL_TEMPERATURE
            {
                critical_step = Some(CriticalStep {
                    parcel: lifted,
                    level,
                    p_here,
                    h,
                });
            }
            (t, saturated, co2_saturated, n2_saturated, ch4_saturated) = (
                parcel.temperature_k,
                parcel.saturated,
                parcel.co2_saturated,
                parcel.n2_saturated,
                parcel.ch4_saturated,
            );
            // The switch to the upper profile's temperatures, at or above
            // its tropopause in σ.
            if let Some(upper) = upper
                && upper.reaches_tropopause(p, surface_bar)
                && t + upper.excess_in_sigma(p, surface_bar) <= upper.at(p)
            {
                t = upper.at(p);
                switched = true;
            }
        }
        // The cold trap: where the air reaches the skin, its vapour, its
        // CO₂, its N₂ and its methane keep the mixing ratio saturation
        // leaves there, at
        // the pressure where it does (`t` taken linear across the step), so
        // that it moves smoothly with the grid and the surface. Under an
        // upper profile, the least water of the levels above the switch up
        // to its cold point, the cold point itself counted where a step
        // crosses it.
        let mut trap = p;
        let share_below = vapour_share;
        if let Some((cold_bar, cold_k)) = cold {
            if switched && falling {
                let mut least = trapped_share.unwrap_or(f64::INFINITY);
                if trapped_share.is_none() || p >= cold_bar {
                    least = least.min(trap_share(p, t));
                }
                if p < cold_bar && cold_bar < p_here {
                    least = least.min(trap_share(cold_bar, cold_k));
                }
                trapped_share = Some(least);
            }
        } else if t <= skin_k {
            if start > skin_k {
                trap = p_here * (-h * (start - skin_k) / (start - t)).exp();
            }
            t = skin_k;
            frozen = true;
            if falling && trapped_share.is_none() {
                let profile = relative_humidity(surface_humidity, trap / surface_bar);
                trapped_share = Some(profile * vapour_saturation_bar(t).min(trap) / trap);
            }
        }
        if saturated || t < WATER_CRITICAL_K {
            let e = vapour_saturation_bar(t);
            if saturated || vapour_share * trap >= e {
                saturated = true;
                vapour_share = e.min(trap) / trap;
            }
        }
        if switched {
            vapour_share = vapour_share.min(share_below);
        }
        let dry = trap * (1.0 - vapour_share);
        if dry > 0.0 {
            co2_share = co2_share.min(co2_saturation_bar(t) / dry);
            if t < NITROGEN_CRITICAL_TEMPERATURE.0 {
                let share = n2_share.unwrap_or_else(|| air.n2_share(co2_share, ch4_share));
                let most = nitrogen_saturation_bar(t) / dry;
                if most < share {
                    n2_share = Some(most);
                }
            }
            if t < METHANE_CRITICAL_TEMPERATURE {
                let share = ch4_share.unwrap_or_else(|| air.ch4_share(co2_share, n2_share));
                let most = methane_saturation_bar(t) / dry;
                if most < share {
                    ch4_share = Some(most);
                }
            }
        }
    }

    // The cloud top, `CLOUD_TOP_SHARE` of the surface pressure: in the
    // layer above level `i`, `x` of its span up.
    let cover = match sky {
        Sky::Cloudy => cloud_cover_share(surface_k, gases.h2o),
        Sky::Clear | Sky::Plateau => 0.0,
    };
    let cloud = (cover > 0.0).then(|| {
        let up = -CLOUD_TOP_SHARE.ln();
        let i = ((up / step).floor() as usize).min(n - 1);
        let x = ((up - i as f64 * step) / column_span(i, n, step, last)).clamp(0.0, 1.0);
        Cloud {
            layer: i,
            up: x,
            weight: cover * cloud_emissivity(),
        }
    });
    let column = Column {
        temperature: &temperature[..=n],
        levels: &levels[..=n],
        step,
        last,
        gravity_m_s2,
        has_lines: [
            gases.co2 > 0.0,
            vapour > 0.0,
            air.gases.ch4 > 0.0,
            false,
            false,
            haze > 0.0,
            haze > 0.0,
        ],
        ozone: OzoneProfile::NONE,
        n2o: 0.0,
        haze,
        skin_k,
        cloud,
        #[cfg(test)]
        ground: None,
    };
    Some(use_column(
        &column,
        co2_saturated,
        &continued,
        critical_step.as_ref(),
    ))
}

/// Span in `ln p` of the layer above level `i` of a column of `n`
/// layers, `step` each but the last (top) one's `last`.
fn column_span(i: usize, n: usize, step: f64, last: f64) -> f64 {
    if i + 1 == n { last } else { step }
}

/// A column's water clouds: their top sits `up` (0 to 1) of the way up
/// the layer above level `layer`, in `ln p`, and `weight` is their cover
/// times their emissivity ([`radiate`]).
#[derive(Clone, Copy)]
struct Cloud {
    layer: usize,
    up: f64,
    weight: f64,
}

/// A grey ground under a column, for the tests that compare the column
/// with line-by-line codes on measured profiles: its temperature, K, and
/// its infrared emissivity. The climate's ground is black, at the
/// temperature of the column's lowest level ([`Column::ground`] `None`).
///
/// It sends up `ε B(T_g) + (1 − ε) D` in each band, `D` the air's
/// radiation down to it, which the column does not sum. `D` is taken as
/// that of an air at the ground's temperature, `(1 − t) B(T_g)` with `t`
/// the band's transmission through the whole column: what reaches space
/// from the ground is then `B(T_g) t (1 − (1 − ε) t)`. An air colder than
/// the ground sends down less, so the term is an upper bound of the
/// reflected light (Definition: Kirchhoff's law for a grey surface with
/// the downward radiation of an isothermal air; the bound's width is
/// measured in `docs/science/radiative-transfer.md`, "The radiation on
/// RFMIP's field").
#[cfg(test)]
#[derive(Clone, Copy, Debug)]
struct Ground {
    temperature_k: f64,
    emissivity: f64,
}

#[cfg(test)]
impl Ground {
    /// What reaches space of the ground's Planck flux `planck` in a band
    /// of transmission `seen` to space.
    fn sent(self, planck: f64, seen: f64) -> f64 {
        planck * seen * (1.0 - (1.0 - self.emissivity) * seen)
    }
}

/// The levels of a column, from the surface up, as its radiation reads
/// them.
#[derive(Clone, Copy)]
struct Column<'a> {
    /// Temperature of each level, K.
    temperature: &'a [f64],
    /// Partial pressures of each level, bar.
    levels: &'a [PartialPressures],
    /// Step in `ln p` between levels, and the last (top) one.
    step: f64,
    last: f64,
    /// Surface gravity, m/s².
    gravity_m_s2: f64,
    /// Whether the column holds each gas with lines ([`LineGas::ALL`]).
    has_lines: [bool; LINE_GASES],
    /// Its ozone ([`OzoneProfile::NONE`] unless [`Column::with_ozone`]).
    ozone: OzoneProfile,
    /// Its N₂O, a mole fraction of the dry air at every level: none in
    /// any air of the model until N₂O's law (issue #737); the tests set
    /// it ([`Column::with_n2o`]) to compare with line-by-line codes whose
    /// air holds it.
    n2o: f64,
    /// Its organic haze's strength ([`super::veils`]'s, from its
    /// surface air's gases): its haze's infrared absorption
    /// ([`super::haze::infrared_per_ln_p`]) and its ethane and acetylene
    /// ([`hydrocarbon_bar`]); 0 in a hazeless air, which then has none.
    haze: f64,
    /// The skin temperature its stratosphere was laid out under, K (0
    /// without one): the cold trap of its ethane and acetylene
    /// ([`hydrocarbon_bar`]).
    skin_k: f64,
    /// Its water clouds, if any.
    cloud: Option<Cloud>,
    /// A grey ground of its own ([`Ground`]), for tests only; `None`, and
    /// always outside tests, the climate's: a black ground at the lowest
    /// level's temperature.
    #[cfg(test)]
    ground: Option<Ground>,
}

impl Column<'_> {
    /// Index of the top level.
    fn top(&self) -> usize {
        self.levels.len() - 1
    }

    /// Span in `ln p` of the layer above level `i`.
    fn span(&self, i: usize) -> f64 {
        column_span(i, self.top(), self.step, self.last)
    }

    fn level(&self, i: usize) -> spectrum::Level {
        let (p, t) = (self.levels[i].total(), self.temperature[i]);
        let surface = self.levels[0].total();
        let hydrocarbon = |titan, saturation| {
            hydrocarbon_bar(self.haze, titan, saturation, p, surface, self.skin_k)
        };
        spectrum::Level {
            temperature_k: t,
            gases: self.levels[i],
            ozone_bar: self.ozone.bar_at(p),
            n2o_bar: self.n2o * (p - self.levels[i].h2o.max(0.0)),
            c2h6_bar: hydrocarbon(TITAN_ETHANE, ethane_saturation_bar),
            c2h2_bar: hydrocarbon(TITAN_ACETYLENE, acetylene_saturation_bar),
            h2_bar: self.haze * TITAN_HYDROGEN * (self.levels[i].n2 + self.levels[i].ch4),
            haze_per_ln_p: super::haze::infrared_per_ln_p(self.haze, p),
            ice_per_ln_p: super::haze::ice_per_ln_p(self.haze, p),
            gravity_m_s2: self.gravity_m_s2,
        }
    }

    /// Each level's smooth rates, on the calling thread: the tests' hooks
    /// are thread-locals.
    fn rates(&self) -> Vec<spectrum::LevelRates> {
        (0..=self.top())
            .map(|i| spectrum::LevelRates::of(&self.level(i)))
            .collect()
    }

    /// This column with `column` of ozone laid out in it
    /// ([`OzoneProfile::of`], from its surface pressure and its dry air's
    /// molar mass).
    fn with_ozone(&self, column: DobsonUnit) -> Column<'_> {
        let surface = self.levels[0];
        let dry = spectrum::Level {
            temperature_k: self.temperature[0],
            gases: PartialPressures {
                h2o: 0.0,
                ..surface
            },
            ozone_bar: 0.0,
            n2o_bar: 0.0,
            c2h6_bar: 0.0,
            c2h2_bar: 0.0,
            h2_bar: 0.0,
            haze_per_ln_p: 0.0,
            ice_per_ln_p: 0.0,
            gravity_m_s2: self.gravity_m_s2,
        };
        let ozone = OzoneProfile::of(
            column,
            surface.total(),
            dry.molar_mass_kg(),
            self.gravity_m_s2,
        );
        let mut has_lines = self.has_lines;
        has_lines[LineGas::O3 as usize] = ozone.holds();
        Column {
            has_lines,
            ozone,
            ..*self
        }
    }

    /// This column with `fraction` of N₂O in its dry air at every level
    /// (a well-mixed gas), for the tests that compare with line-by-line
    /// codes.
    #[cfg(test)]
    fn with_n2o(&self, fraction: f64) -> Column<'_> {
        let mut has_lines = self.has_lines;
        has_lines[LineGas::N2o as usize] = fraction > 0.0;
        Column {
            has_lines,
            n2o: fraction.max(0.0),
            ..*self
        }
    }

    /// This column over `ground` instead of a black ground at its lowest
    /// level's temperature, for the tests that compare with line-by-line
    /// codes.
    #[cfg(test)]
    fn with_ground(&self, ground: Ground) -> Column<'_> {
        Column {
            ground: Some(ground),
            ..*self
        }
    }

    /// The temperature of its ground, K: its lowest level's, but for a
    /// test's grey ground.
    fn ground_k(&self) -> f64 {
        #[cfg(test)]
        if let Some(g) = self.ground {
            return g.temperature_k;
        }
        self.temperature[0]
    }

    /// The Planck flux of its ground in the bands `bands`, the tail's
    /// too when they reach it, into `out` from index 0.
    fn ground_planck(&self, bands: Range<usize>, out: &mut [f64]) {
        let t = self.ground_k();
        let bins = bands.start.min(BINS)..bands.end.min(BINS);
        spectrum::planck_bins(t, bins.clone(), out);
        if bands.end > BINS {
            out[bins.len()] = spectrum::planck_beyond(t);
        }
    }

    /// What reaches space of the ground's Planck flux `planck` in a band
    /// of transmission `seen` (`Ground::sent` for a test's grey ground; all of it, black).
    fn ground_sent(&self, planck: f64, seen: f64) -> f64 {
        #[cfg(test)]
        if let Some(g) = self.ground {
            return g.sent(planck, seen);
        }
        planck * seen
    }
}

/// Workspace of [`radiate`]: one [`Lane`] per share of the bins. Kept in
/// the caller's [`ColumnCache`].
struct Scratch {
    lanes: Vec<Lane>,
    /// The sum past the longwave table's ([`beyond::beyond`]).
    beyond: beyond::Workspace,
}

impl Scratch {
    fn new() -> Box<Self> {
        Self::with_lanes(LANES)
    }

    /// `count` lanes, each sized for its share of every bin.
    fn with_lanes(count: usize) -> Box<Self> {
        let share = BINS.div_ceil(count);
        Box::new(Self {
            lanes: (0..count).map(|_| Lane::new(share)).collect(),
            beyond: beyond::Workspace::new(),
        })
    }
}

/// Definition: number of lanes [`radiate`] splits the bins into (and
/// the shortwave's walk its bands, `super::shortwave`), fixed rather than
/// taken from the core count so that the bits never depend on the
/// machine: each bin's sum is the same in any lane (#1073).
pub(super) const LANES: usize = 16;

/// One share of the bins of [`radiate`]'s sum, walked from the top down
/// on a thread of its own: the absorption at a layer's two levels, the
/// slant optical depth to space of each g-point of each gas with lines
/// and of the smooth part, their transmissions, and the bins' running
/// sums. Each array holds its `bins` from the first, index 0.
struct Lane {
    bins: Range<usize>,
    top: FastLevel,
    bottom: FastLevel,
    lines: [Depths; LINE_GASES],
    smooth: Vec<f32>,
    out: Vec<f64>,
    seen: Vec<f64>,
    planck: Vec<f64>,
    planck_below: Vec<f64>,
    above: Vec<f64>,
    seen_above: Vec<f64>,
    /// What the cloud top sends out, once the walk has passed it.
    cloud_top: Vec<f64>,
    passed_cloud: bool,
    weights: [f32; G],
    /// The layers left to walk (the next is `next - 1`), and whether one
    /// of its bins was open under the last one.
    next: usize,
    open: bool,
}

/// A gas's slant optical depth to space at each bin and g-point, and its
/// transmission.
struct Depths {
    depth: Vec<f32>,
    through: Vec<f32>,
}

impl Depths {
    /// Room for `points` g-points.
    fn new(points: usize) -> Self {
        Self {
            depth: vec![0.0; points],
            through: vec![0.0; points],
        }
    }

    /// The depths of the first `rate.len()` g-points (over the bins) in
    /// the uniform air above the top, from its opacities `rate`: half its
    /// rate per `ln p` (see `spectrum::reference::depth_above`), slanted.
    fn above(&mut self, rate: &[f32]) {
        let m = rate.len();
        let half = 0.5 * DIFFUSIVITY as f32;
        for (d, r) in self.depth[..m].iter_mut().zip(rate) {
            *d = half * r;
        }
        transmissions(&self.depth[..m], &mut self.through[..m]);
    }

    /// One layer of `slant` (its span in `ln p` times [`DIFFUSIVITY`])
    /// over the first `top.0.len()` g-points: each one's depth gains the
    /// log mean of its opacities at the layer's top and bottom (each the
    /// opacity and its logarithm).
    fn deepen(&mut self, top: (&[f32], &[f32]), bottom: (&[f32], &[f32]), slant: f32) {
        let m = top.0.len();
        deepen(&mut self.depth[..m], top, bottom, slant);
        transmissions(&self.depth[..m], &mut self.through[..m]);
    }

    /// The gas's transmission in bin `b`, summed over its g-points.
    fn bin(&self, weights: &[f32; G], b: usize) -> f32 {
        let through = &self.through[b * G..(b + 1) * G];
        weights.iter().zip(through).map(|(w, t)| w * t).sum()
    }
}

/// Definition: share of `σT⁴` at a column's warmest level under which the
/// bins past it are left out of the sum ([`radiate`]), about the
/// precision of a single-precision sum (`f32` epsilon 1.2e-7; audit, Wiki
/// study 19).
const NEGLIGIBLE: f64 = 1e-7;

/// The bins a column of `temperature` (K, each level's) sums: all of them
/// but the last ones whose black-body flux at the warmest level, with the
/// tail's, is under [`NEGLIGIBLE`] of the total. A column under 300 K
/// stops short of 5000 cm⁻¹, one under 100 K short of 1800 cm⁻¹.
fn summed_bins(temperature: &[f64]) -> usize {
    let warmest = temperature.iter().copied().fold(0.0, f64::max);
    let mut planck = [0.0; BANDS];
    planck_spectrum(warmest, &mut planck);
    let floor = NEGLIGIBLE * planck.iter().sum::<f64>();
    let mut rest = planck[TAIL];
    let mut bins = BINS;
    while bins > 1 && rest + planck[bins - 1] <= floor {
        rest += planck[bins - 1];
        bins -= 1;
    }
    bins
}

/// Two-stream radiation to space in each band of `column`, summed from the
/// top down: the layer-mean Planck flux of the band times what the layer
/// takes of the transmission to space. Within a bin each g-point of each
/// gas with lines keeps its own transmission; the bin's is the product of
/// the gases' weighted sums and the smooth part's (random overlap, see
/// [`super::spectrum`]). The tail band, past the longwave table, is
/// summed on its own ([`beyond::beyond`]). A layer's depth is the logarithmic
/// mean of the opacities at its two levels times its span. Above the top
/// the air is uniform ([`spectrum::smooth_above`]), the haze and the
/// nitrile ice taking their profile's columns ([`spectrum::haze_above`]).
/// The sum stops where
/// every bin is opaque ([`OPAQUE`]); the bins a cold column cannot send
/// out ([`summed_bins`]) are taken as clear, the surface's.
///
/// Water clouds ([`Cloud`]) cover `f` of the sky with a grey layer of
/// emissivity `ε` at their top. Under it the clear column's radiation
/// from below reaches the top through `1 − ε` of it, and the cloud adds
/// `ε B(T_c)` times the transmission to space from its top, so that
/// each band's `(1 − f) OLR_clear + f OLR_cloudy` is
/// `OLR_clear − f ε (OLR_clear − above_c − seen_c B_c)`, with `above_c`
/// the radiation of the air above the top, `seen_c` its transmission to
/// space and `B_c` its Planck flux, each taken linear in `ln p` across
/// the layer it sits in. The cloudy column costs no second sum. Bins a
/// cold column leaves out stay clear; a column opaque above the cloud
/// sends out the same either way.
///
/// In single precision with [`spectrum::fast_level`] and [`fast_math`]
/// (the test `the_fast_radiation_is_the_reference` holds it to the
/// double-precision sum of `spectrum`), in the caller's `scratch`. The
/// bins are walked in [`LANES`] lanes on rayon's threads and gathered in
/// bin order, so that the result does not depend on the thread count.
fn radiate(column: &Column, scratch: &mut Scratch) -> [f64; BANDS] {
    let Scratch { lanes, beyond } = scratch;
    let n = column.top();
    let bins = summed_bins(column.temperature);
    let mut out = [0.0; BANDS];
    if bins < BINS {
        let mut ground = [0.0; BANDS];
        column.ground_planck(bins..BANDS, &mut ground[bins..]);
        for b in bins..BANDS {
            out[b] = column.ground_sent(ground[b], 1.0);
        }
    }
    let rates = &column.rates()[..];
    let share = bins.div_ceil(lanes.len());
    for (j, lane) in lanes.iter_mut().enumerate() {
        lane.bins = (j * share).min(bins)..((j + 1) * share).min(bins);
    }
    lanes
        .par_iter_mut()
        .for_each(|lane| lane.start(column, rates));
    // The sum stops under the first layer where every bin is opaque: each
    // lane walks down until its own bins are, then all walk to the deepest
    // of those layers and look whether every bin is opaque there.
    let mut frontier = n;
    let closed = loop {
        if frontier == 0 {
            break false;
        }
        let deepest = lanes
            .par_iter_mut()
            .filter(|lane| !lane.bins.is_empty())
            .map(|lane| {
                while lane.next > 0 {
                    lane.layer(column, rates);
                    if !lane.open {
                        break;
                    }
                }
                lane.next
            })
            .min()
            .unwrap_or(0);
        lanes
            .par_iter_mut()
            .filter(|lane| !lane.bins.is_empty())
            .for_each(|lane| {
                while lane.next > deepest {
                    lane.layer(column, rates);
                }
            });
        frontier = deepest;
        if lanes.iter().all(|lane| !lane.open) {
            break true;
        }
    };
    let mut cloud_top: Option<[f64; BANDS]> = None;
    for lane in lanes.iter_mut() {
        if !closed {
            lane.ground(column);
        }
        let len = lane.bins.len();
        out[lane.bins.clone()].copy_from_slice(&lane.out[..len]);
        if lane.passed_cloud {
            let all = cloud_top.get_or_insert([0.0; BANDS]);
            all[lane.bins.clone()].copy_from_slice(&lane.cloud_top[..len]);
        }
    }
    with_tail(
        under_clouds(out, column.cloud, cloud_top, bins),
        column,
        bins == BINS,
        beyond,
    )
}

impl Lane {
    /// Room for `share` bins.
    fn new(share: usize) -> Self {
        Self {
            bins: 0..0,
            top: FastLevel::new(share),
            bottom: FastLevel::new(share),
            lines: std::array::from_fn(|_| Depths::new(share * G)),
            smooth: vec![0.0; share],
            out: vec![0.0; share],
            seen: vec![0.0; share],
            planck: vec![0.0; share],
            planck_below: vec![0.0; share],
            above: vec![0.0; share],
            seen_above: vec![0.0; share],
            cloud_top: vec![0.0; share],
            passed_cloud: false,
            weights: spectrum::weights().map(|w| w as f32),
            next: 0,
            open: true,
        }
    }

    /// Its bins at the top of `column`: the depths above the top level
    /// and the radiation of the air above it.
    fn start(&mut self, column: &Column, rates: &[spectrum::LevelRates]) {
        let n = column.top();
        let len = self.bins.len();
        let level = column.level(n);
        spectrum::fast_level_bins(&level, &rates[n], self.bins.clone(), &mut self.top);
        spectrum::planck_bins(column.temperature[n], self.bins.clone(), &mut self.planck);
        for (k, gas) in self.lines.iter_mut().enumerate() {
            if column.has_lines[k] {
                gas.above(&self.top.lines[k][..len * G]);
            }
        }
        let haze = spectrum::haze_above(&level, column.haze);
        let smooth = self.smooth.iter_mut().zip(&self.top.smooth).take(len);
        for (bin, (depth, rate)) in self.bins.clone().zip(smooth) {
            *depth = (DIFFUSIVITY * spectrum::smooth_above_bin(f64::from(*rate), bin, haze)) as f32;
        }
        for b in 0..len {
            self.seen[b] = self.through(column, b);
            self.out[b] = self.planck[b] * (1.0 - self.seen[b]);
        }
        self.passed_cloud = false;
        self.next = n;
        // A lane without bins has none open.
        self.open = len > 0;
    }

    /// The transmission to space in its bin `b`.
    fn through(&self, column: &Column, b: usize) -> f64 {
        let mut through = fast_math::exp(-self.smooth[b]);
        for (gas, has) in self.lines.iter().zip(column.has_lines) {
            if has {
                through *= gas.bin(&self.weights, b);
            }
        }
        f64::from(through)
    }

    /// The next layer down, `next - 1`.
    fn layer(&mut self, column: &Column, rates: &[spectrum::LevelRates]) {
        let i = self.next - 1;
        let len = self.bins.len();
        let m = len * G;
        let at_cloud = column.cloud.filter(|c| c.layer == i);
        if at_cloud.is_some() {
            self.above.copy_from_slice(&self.out);
            self.seen_above.copy_from_slice(&self.seen);
        }
        let level = column.level(i);
        spectrum::fast_level_bins(&level, &rates[i], self.bins.clone(), &mut self.bottom);
        spectrum::planck_bins(
            column.temperature[i],
            self.bins.clone(),
            &mut self.planck_below,
        );
        let slant = (DIFFUSIVITY * column.span(i)) as f32;
        let (top, bottom) = (&self.top, &self.bottom);
        deepen(
            &mut self.smooth[..len],
            (&top.smooth[..len], &top.smooth_ln[..len]),
            (&bottom.smooth[..len], &bottom.smooth_ln[..len]),
            slant,
        );
        for (k, gas) in self.lines.iter_mut().enumerate() {
            if column.has_lines[k] {
                gas.deepen(
                    (&top.lines[k][..m], &top.lines_ln[k][..m]),
                    (&bottom.lines[k][..m], &bottom.lines_ln[k][..m]),
                    slant,
                );
            }
        }
        let mut open = false;
        for b in 0..len {
            let below = self.through(column, b);
            self.out[b] += 0.5 * (self.planck[b] + self.planck_below[b]) * (self.seen[b] - below);
            self.seen[b] = below;
            open |= below > OPAQUE;
        }
        if let Some(cloud) = at_cloud {
            let x = cloud.up;
            let mid = |below: f64, above: f64| below + x * (above - below);
            for b in 0..len {
                let seen_c = mid(self.seen[b], self.seen_above[b]);
                self.cloud_top[b] = mid(self.out[b], self.above[b])
                    + seen_c * mid(self.planck_below[b], self.planck[b]);
            }
            self.passed_cloud = true;
        }
        std::mem::swap(&mut self.top, &mut self.bottom);
        std::mem::swap(&mut self.planck, &mut self.planck_below);
        self.next = i;
        self.open = open;
    }

    /// The ground's radiation through its bins, under the last layer.
    fn ground(&mut self, column: &Column) {
        column.ground_planck(self.bins.clone(), &mut self.planck);
        for b in 0..self.bins.len() {
            self.out[b] += column.ground_sent(self.planck[b], self.seen[b]);
        }
    }
}

/// `out` with its tail band summed past the longwave table
/// ([`beyond::beyond`], in the workspace `ws`) when `tail` (every bin
/// summed); otherwise its tail stays the clear ground's that [`radiate`]
/// set.
fn with_tail(
    mut out: [f64; BANDS],
    column: &Column,
    tail: bool,
    ws: &mut beyond::Workspace,
) -> [f64; BANDS] {
    if tail {
        out[TAIL] = beyond::beyond(column, ws);
    }
    out
}

/// The clear column's radiation `out` per band, with `cloud`'s share of
/// the sky sending out what its top does (`sent`, once the sum has
/// passed it; see [`radiate`]) over the first `bins` bins.
fn under_clouds(
    mut out: [f64; BANDS],
    cloud: Option<Cloud>,
    sent: Option<[f64; BANDS]>,
    bins: usize,
) -> [f64; BANDS] {
    if let (Some(cloud), Some(sent)) = (cloud, sent) {
        let blend = |clear: f64, sent: f64| clear - cloud.weight * (clear - sent);
        for b in 0..bins {
            out[b] = blend(out[b], sent[b]);
        }
    }
    out
}

/// `depth` gains `slant` times the log mean of the opacities at a layer's
/// top and bottom (each the opacity and its logarithm), in a function of
/// its own so that it takes vector instructions.
#[inline(never)]
fn deepen(depth: &mut [f32], top: (&[f32], &[f32]), bottom: (&[f32], &[f32]), slant: f32) {
    let layers = top.0.iter().zip(top.1).zip(bottom.0.iter().zip(bottom.1));
    for (d, ((a, ln_a), (b, ln_b))) in depth.iter_mut().zip(layers) {
        *d += slant * log_mean_f32(*a, *ln_a, *b, *ln_b);
    }
}

/// `e^(−depth)` of every depth, into `out`.
#[inline(never)]
fn transmissions(depth: &[f32], out: &mut [f32]) {
    for (o, d) in out.iter_mut().zip(depth) {
        *o = fast_math::exp(-d);
    }
}

/// Definition: the distance `|ln(b/a)|` under which [`log_mean_f32`]
/// takes its series: there the series' remainder is under 1e-10, the
/// exact form's cancellation larger.
const LOG_MEAN_SERIES_BELOW: f32 = 1e-2;

/// The logarithmic mean (`spectrum::reference::log_mean`) of `a` and `b`
/// given their logarithms, branch-free: within 1 % of each other, its
/// series `a (1 + d/2 + d²/6 + d³/24)` in `d = ln (b/a)`, and the
/// arithmetic mean if either is zero.
#[inline(always)]
fn log_mean_f32(a: f32, ln_a: f32, b: f32, ln_b: f32) -> f32 {
    let d = ln_b - ln_a;
    // Definition: the 1/3! and 1/4! of e^d's cubic and quartic Taylor terms.
    let series = a * (1.0 + d * (0.5 + d * (1.0 / 6.0 + d * (1.0 / 24.0))));
    let exact = (b - a) / d;
    let mean = if d.abs() < LOG_MEAN_SERIES_BELOW {
        series
    } else {
        exact
    };
    if a > 0.0 && b > 0.0 {
        mean
    } else {
        0.5 * (a + b)
    }
}

/// The double-precision sum that [`radiate`] stands for, band by band
/// with `spectrum::reference::absorption_spectrum`, over every bin and
/// level; the tail is [`radiate`]'s own ([`beyond::beyond`], in double
/// precision already).
#[cfg(test)]
fn radiate_reference(column: &Column) -> [f64; BANDS] {
    use spectrum::reference::{Spectrum, absorption_spectrum, depth_above, log_mean};
    let n = column.top();
    let has = column.has_lines;
    let w = spectrum::weights();
    let mut rate = Spectrum::default();
    let mut rate_below = Spectrum::default();
    let mut through_g = Spectrum::default();
    let Spectrum { lines, smooth } = &mut through_g;
    let (mut planck, mut planck_below) = ([0.0; BANDS], [0.0; BANDS]);
    let mut seen = [0.0; BANDS];
    absorption_spectrum(&column.level(n), &mut rate);
    depth_above(&column.level(n), column.haze, &rate, &mut rate_below);
    planck_spectrum(column.temperature[n], &mut planck);
    let mut out = [0.0; BANDS];
    for k in 0..BANDS {
        let mut through = (-DIFFUSIVITY * rate_below.smooth[k]).exp();
        smooth[k] = through;
        for (g, gas) in lines.iter_mut().enumerate() {
            if has[g] {
                gas[k] = rate_below.lines[g][k].map(|d| (-DIFFUSIVITY * d).exp());
                through *= dot(w, &gas[k]);
            }
        }
        seen[k] = through;
        out[k] = planck[k] * (1.0 - through);
    }
    let mut cloud_top = None;
    for i in (0..n).rev() {
        let (above, seen_above) = (out, seen);
        absorption_spectrum(&column.level(i), &mut rate_below);
        planck_spectrum(column.temperature[i], &mut planck_below);
        let h = column.span(i);
        for k in 0..BANDS {
            smooth[k] *= (-DIFFUSIVITY * log_mean(rate.smooth[k], rate_below.smooth[k]) * h).exp();
            let mut below = smooth[k];
            for (g, gas) in lines.iter_mut().enumerate() {
                if has[g] {
                    let (top, bottom) = (&rate.lines[g][k], &rate_below.lines[g][k]);
                    below *= layer(w, &mut gas[k], top, bottom, h);
                }
            }
            out[k] += 0.5 * (planck[k] + planck_below[k]) * (seen[k] - below);
            seen[k] = below;
        }
        if let Some(cloud) = column.cloud.filter(|c| c.layer == i) {
            let mid = |below: f64, above: f64| below + cloud.up * (above - below);
            let mut sent = [0.0; BANDS];
            for k in 0..BANDS {
                sent[k] = mid(out[k], above[k])
                    + mid(seen[k], seen_above[k]) * mid(planck_below[k], planck[k]);
            }
            cloud_top = Some(sent);
        }
        std::mem::swap(&mut rate, &mut rate_below);
        std::mem::swap(&mut planck, &mut planck_below);
    }
    if column.ground.is_some() {
        column.ground_planck(0..BINS, &mut planck);
    }
    for k in 0..BINS {
        out[k] += column.ground_sent(planck[k], seen[k]);
    }
    with_tail(
        under_clouds(out, column.cloud, cloud_top, BINS),
        column,
        true,
        &mut beyond::Workspace::new(),
    )
}

/// One gas through one layer of `span` in `ln p`: each g-point's
/// transmission `seen` loses the layer's depth, the log mean of its rates
/// at the layer's top and bottom; returns the gas's weighted transmission.
#[cfg(test)]
fn layer(w: &[f64; G], seen: &mut [f64; G], top: &[f64; G], bottom: &[f64; G], span: f64) -> f64 {
    let mut sum = 0.0;
    for g in 0..G {
        seen[g] *= (-DIFFUSIVITY * spectrum::reference::log_mean(top[g], bottom[g]) * span).exp();
        sum += w[g] * seen[g];
    }
    sum
}

/// `Σ a b`.
#[cfg(test)]
fn dot(a: &[f64; G], b: &[f64; G]) -> f64 {
    a.iter().zip(b).map(|(a, b)| a * b).sum()
}

/// The air's radiation down to the ground of `column` in each band,
/// W/m², and each band's transmission through the whole column: the
/// double-precision sum of [`radiate_reference`] (the same depths, the
/// same random overlap) taken from the ground up, the air above the top
/// at the top's temperature. The column's sum to space does not hold it;
/// the test that measures how far [`Ground::sent`]'s bound is from the
/// light the air sends down reads it.
#[cfg(test)]
fn ground_downward(column: &Column) -> ([f64; BANDS], [f64; BANDS]) {
    use spectrum::reference::{Spectrum, absorption_spectrum, depth_above, log_mean};
    let n = column.top();
    let has = column.has_lines;
    let w = spectrum::weights();
    let rates: Vec<Box<Spectrum>> = (0..=n)
        .map(|i| {
            let mut rate = Box::<Spectrum>::default();
            absorption_spectrum(&column.level(i), &mut rate);
            rate
        })
        .collect();
    // The depth from the ground up, per band, gas and g-point.
    let mut depth = Box::<Spectrum>::default();
    let through = |depth: &Spectrum, k: usize| {
        let mut t = (-DIFFUSIVITY * depth.smooth[k]).exp();
        for (g, gas) in depth.lines.iter().enumerate() {
            if has[g] {
                t *= dot(w, &gas[k].map(|d| (-DIFFUSIVITY * d).exp()));
            }
        }
        t
    };
    let (mut planck, mut planck_above) = ([0.0; BANDS], [0.0; BANDS]);
    planck_spectrum(column.temperature[0], &mut planck);
    let mut below = [1.0; BANDS];
    let mut down = [0.0; BANDS];
    for i in 0..n {
        let h = column.span(i);
        let (lower, upper) = (&rates[i], &rates[i + 1]);
        for k in 0..BANDS {
            depth.smooth[k] += log_mean(lower.smooth[k], upper.smooth[k]) * h;
            for g in 0..LINE_GASES {
                for j in 0..G {
                    depth.lines[g][k][j] +=
                        log_mean(lower.lines[g][k][j], upper.lines[g][k][j]) * h;
                }
            }
        }
        planck_spectrum(column.temperature[i + 1], &mut planck_above);
        for k in 0..BANDS {
            let t = through(&depth, k);
            down[k] += 0.5 * (planck[k] + planck_above[k]) * (below[k] - t);
            below[k] = t;
        }
        std::mem::swap(&mut planck, &mut planck_above);
    }
    let mut above = Box::<Spectrum>::default();
    depth_above(&column.level(n), column.haze, &rates[n], &mut above);
    for k in 0..BANDS {
        depth.smooth[k] += above.smooth[k];
        for g in 0..LINE_GASES {
            for j in 0..G {
                depth.lines[g][k][j] += above.lines[g][k][j];
            }
        }
    }
    let mut total = [0.0; BANDS];
    for k in 0..BANDS {
        total[k] = through(&depth, k);
        down[k] += planck[k] * (below[k] - total[k]);
    }
    (down, total)
}
