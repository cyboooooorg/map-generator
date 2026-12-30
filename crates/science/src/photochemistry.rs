//! What a star's ultraviolet does to a planet's air: the photolysis of
//! methane by every star a planet sees.
//!
//! The destruction is photon-limited: any column worth counting absorbs
//! all the Lyman α a star sends, so the rate is set by the light, not by
//! the methane. A planet outgasses its methane at a steady rate over its
//! age, plus a young pulse over its last 470 Myr; while the summed
//! destruction outruns that supply nothing builds up, and from the age at
//! which the falling destruction meets the rising supply methane gathers.
//! Ported from the tag `legacy-final` (`planet/atmosphere.rs`,
//! `methane_photolysis`), which had one star; the law, its calibration and
//! its departures are on the page `docs/science/planet-atmospheres.md`,
//! *Methane photolysis*.
//!
//! It also holds what the photochemistry does to the air once the gases
//! are known: whether methane survives the OH of water vapour (a
//! temperature test), and the N₂ that photolysed NH₃ leaves. See the
//! page's *Photochemistry*. And whether the organics the destroyed methane
//! left cover the ground ([`fallout_covers`]).

use crate::constants::{AVOGADRO, PASCALS_PER_BAR, PLANCK, SPEED_OF_LIGHT};
use crate::numeric::bisect;
use crate::radiation::gases::{CH4_MOLAR_MASS, N2_MOLAR_MASS, NH3_MOLAR_MASS};
use crate::surface_age::ERODING_PRESSURE;
use crate::units::{
    Bar, Gyr, Kelvin, Kilogram, Metre, MetrePerSecondSquared, Pascal, Second, WattPerSquareMetre,
    Year,
};
use crate::xuv::{History, LYMAN_ALPHA};

/// Calibration: methane molecules destroyed for each Lyman α photon a star
/// sends a body, averaged over its sphere, fitted on Titan's present loss.
/// Yung, Allen & Pinto 1984 (ApJS 55, 465, doi:10.1086/190963, Table 5B;
/// full text read) give a net loss of 1.5e10 molecules cm⁻² s⁻¹; the
/// rewrite's Sun (1 M☉, [Fe/H] 0, 4.6 Gyr, [`crate::xuv::history`]) sends
/// 1.066e9 Lyman α photons cm⁻² s⁻¹ over the sphere of a body at Saturn's
/// 9.57 AU, hence 14.07, 14.1 to the two digits of the rate
/// (`legacy-final` had 13.9 from the abstract's 1.48e10). Over one
/// because Lyman α stands for all the light that destroys methane: Lyman
/// α's own photolysis is 2.9e9 of the 1.5e10, and most of the rest
/// is the dissociation photosensitised by acetylene and diacetylene at
/// 1600 to 2300 Å (their Table 2A, § VI e). That light comes from the
/// photosphere and fades far less with age than Lyman α, so the law
/// overstates the destruction round a young star. No yield for any other
/// body or spectrum was found: see the calibration of `Y` on the page
/// `docs/science/planet-atmospheres.md` and study 23 of the Wiki.
pub const CH4_PER_LYMAN_ALPHA_PHOTON: f64 = 14.1;

/// Source: vacuum wavelength of the H I Lyman α multiplet, 1215.6701 Å
/// (NIST Atomic Spectra Database, H I lines; read).
pub const LYMAN_ALPHA_WAVELENGTH: Metre = Metre(1215.6701e-10);

/// Definition: energy of a Lyman α photon, J: `h c / λ` (1.634e-18 J).
pub const LYMAN_ALPHA_PHOTON_ENERGY: f64 = PLANCK * SPEED_OF_LIGHT / LYMAN_ALPHA_WAVELENGTH.0;

/// Definition: mass of a methane molecule, its molar mass over the
/// Avogadro constant (2.664e-26 kg).
pub const CH4_MOLECULE_MASS: Kilogram = Kilogram(CH4_MOLAR_MASS / AVOGADRO);

/// Calibration: equilibrium temperature under which methane survives, 150 K.
/// Above it water vapour reaches the upper air, where its photolysis makes
/// the OH that oxidises methane; below it the water is frozen out (ice
/// sublimes at 6.1e-11 bar at 150 K, Feistel & Wagner 2007 via Lisse et al.
/// 2021 supplement). No published threshold was found: it is set inside the
/// window Titan (about 82 K, keeps its methane) to Mars (about 207 K, does
/// not). See the calibration of `METHANE_SURVIVES` on the page
/// `docs/science/planet-atmospheres.md`, *Photochemistry*.
pub const METHANE_SURVIVES: Kelvin = Kelvin(150.0);

/// Definition: mass of N₂ per mass of NH₃ photolysed, `2 NH₃ → N₂ + 3 H₂`:
/// `M(N₂) / (2 M(NH₃))` (0.8224), the weight pressures being proportional
/// to the masses. The process is Titan's N₂ from NH₃ (Atreya, Donahue &
/// Kuhn 1978, Science 201, 611, doi:10.1126/science.201.4356.611).
pub const N2_PER_NH3: f64 = N2_MOLAR_MASS / (2.0 * NH3_MOLAR_MASS);

/// Definition: bisection steps that place the onset of the build-up, each
/// halving the bracket `[0, age]`: 60 reach the f64 resolution (as
/// [`crate::xuv`]'s corona boundary).
const ONSET_BISECTION_STEPS: usize = 60;

/// One star a planet sees in Lyman α: its present bolometric flux at the
/// planet and its high-energy history.
#[derive(Clone, Copy, Debug)]
pub struct LymanSource<'a> {
    /// The star's present bolometric flux at the planet.
    pub flux: WattPerSquareMetre,
    /// The star's history, which gives its Lyman α share at every age.
    pub history: &'a History,
}

/// Methane destroyed per Gyr, bar, on a body of surface `gravity` under a
/// present bolometric flux `flux`, per unit of the Lyman α share of the
/// star's present light: `Y · F / 4 / E_γ` photons per m² and second over
/// the sphere, times the mass of a molecule, times `g` over the pascals
/// in a bar.
fn bar_per_share_gyr(gravity: MetrePerSecondSquared, flux: WattPerSquareMetre) -> f64 {
    let photons = flux.0.max(0.0) / 4.0 / LYMAN_ALPHA_PHOTON_ENERGY;
    let kg_m2_s = CH4_PER_LYMAN_ALPHA_PHOTON * photons * CH4_MOLECULE_MASS.0;
    kg_m2_s * gravity.0 / PASCALS_PER_BAR * Second::from(Year::from(Gyr(1.0))).0
}

/// The summed destruction rate of the `sources` at `age`, bar per Gyr.
fn destruction_rate(gravity: MetrePerSecondSquared, sources: &[LymanSource], age: Gyr) -> f64 {
    sources
        .iter()
        .map(|s| bar_per_share_gyr(gravity, s.flux) * s.history.ratio_at(LYMAN_ALPHA, age))
        .sum()
}

/// The methane the `sources`' Lyman α destroys between ages `from` and
/// `to` on a body of surface `gravity`, bar (as a weight, `m g`),
/// photon-limited: whatever methane there is, each photon destroys
/// [`CH4_PER_LYMAN_ALPHA_PHOTON`] molecules. Each source counts its flux
/// averaged over the sphere (`/ 4`) and its Lyman α history
/// ([`History::integrated_between`]); the sources add up.
pub fn methane_destroyed(
    gravity: MetrePerSecondSquared,
    sources: &[LymanSource],
    from: Gyr,
    to: Gyr,
) -> Bar {
    Bar(sources
        .iter()
        .map(|s| {
            bar_per_share_gyr(gravity, s.flux)
                * s.history.integrated_between(LYMAN_ALPHA, from, to).0
        })
        .sum())
}

/// Source: the window of the young methane pulse, 470 Myr: Titan's
/// methane is at most that old, from its 12C/13C (Mandt et al. 2012, ApJ
/// 749, 160, doi:10.1088/0004-637X/749/2/160, Abstract; study 89 § 10).
pub const METHANE_PULSE_WINDOW: Gyr = Gyr(0.47);

/// Calibration: share `f` of a body's outgassed methane released as a
/// young pulse, evenly over the last [`METHANE_PULSE_WINDOW`] of its age,
/// the rest supplied evenly over the whole age (design E1, study 89
/// § 10, #1070). Fitted on Titan's methane seen, air plus seas, 0.0567
/// bar as a weight, on the reference Titan of the `titan-like`
/// archetype's sourced composition: of its 7.656 bar of methane past
/// the shoreline over 4.567 Gyr, the Sun destroys 0.834 bar over the
/// window, where the stock starts to gather, so
/// `f = (0.0567 − 7.656 τ/age + 0.834) / (7.656 (1 − τ/age)) = 0.0150`,
/// kept to two digits (0.0569 bar). The stock moves by 6.9 bar per unit
/// of `f`: see the calibration on the page
/// `docs/science/planet-atmospheres.md` (*Titan's methane stock*).
pub const METHANE_PULSE_SHARE: f64 = 0.015;

/// The methane left, bar, once the `sources`' ultraviolet has worked on
/// the methane a body of surface `gravity` `outgassed` over its `age`.
///
/// The supply is `(1 − pulse) · outgassed / age` over the whole age, plus
/// `pulse · outgassed / τ` over the last `τ` of it, `τ` the
/// [`METHANE_PULSE_WINDOW`] or the age if the body is younger. The
/// summed destruction ([`methane_destroyed`]) is constant while the
/// stars are saturated and only falls after, and the supply only rises,
/// so the supply overtakes it once, at an onset found by bisection on
/// `[0, age]` (the age itself if it never does). Before the onset nothing
/// gathers; after it the stock is the supply over `[onset, age]` less
/// what the stars destroy over that span, at least 0. Destroyed methane
/// is gone: its hydrogen escapes and its carbon ends in heavier
/// hydrocarbons on the ground. Returns `outgassed` unchanged when it or
/// `age` is 0.
pub fn methane_left(
    outgassed: Bar,
    pulse: f64,
    gravity: MetrePerSecondSquared,
    sources: &[LymanSource],
    age: Gyr,
) -> Bar {
    if outgassed.0 <= 0.0 || age.0 <= 0.0 {
        return outgassed;
    }
    let steady = (1.0 - pulse) * outgassed.0 / age.0;
    let window = METHANE_PULSE_WINDOW.0.min(age.0);
    let start = age.0 - window;
    let burst = pulse * outgassed.0 / window;
    let supply = |t: f64| steady + if t >= start { burst } else { 0.0 };
    let onset = if destruction_rate(gravity, sources, age) > supply(age.0) {
        age.0
    } else {
        bisect(0.0, age.0, ONSET_BISECTION_STEPS, |mid| {
            destruction_rate(gravity, sources, Gyr(mid)) > supply(mid)
        })
    };
    let supplied = steady * (age.0 - onset) + burst * (age.0 - onset.max(start));
    let destroyed = methane_destroyed(gravity, sources, Gyr(onset), age).0;
    Bar((supplied - destroyed).max(0.0))
}

/// The methane past the shoreline, bar, that [`methane_left`] leaves as
/// `left` on a body of surface `gravity` under the `sources` over its
/// `age`: the inverse of [`methane_left`] in its first argument, at the
/// same `pulse`, never over `most`, which leaves less than `left` when it
/// is returned for want of supply.
///
/// The stock is non-decreasing in the supply: the supply is linear in it
/// and the destruction does not depend on it, so a larger supply
/// overtakes the destruction earlier and gathers more. So `[0, most]` is
/// bisected ([`ONSET_BISECTION_STEPS`] halvings).
pub fn methane_supply_for(
    left: Bar,
    most: Bar,
    pulse: f64,
    gravity: MetrePerSecondSquared,
    sources: &[LymanSource],
    age: Gyr,
) -> Bar {
    let short = |supply: f64| methane_left(Bar(supply), pulse, gravity, sources, age).0 < left.0;
    if short(most.0) {
        return most;
    }
    Bar(bisect(0.0, most.0, ONSET_BISECTION_STEPS, short))
}

/// Whether methane survives the OH of water vapour on a body of this
/// `equilibrium` temperature: it does under [`METHANE_SURVIVES`].
pub fn methane_survives(equilibrium: Kelvin) -> bool {
    equilibrium < METHANE_SURVIVES
}

/// Calibration: the methane a square metre must have lost to the light for
/// its organic fallout to hide the ground, 0.1 kg/m² (the user's choice,
/// 2026-12-29, #1565). A "few-micron-thick layer" of Titan's aerosols
/// "could obscure" what lies under it (Neish et al. 2015,
/// doi:10.1002/2015GL063824); 3 µm of them at 1000 kg/m³ take 0.04 to 0.24
/// kg/m² of methane at the 1.2 to 8 % of it that ends as haze on Titan
/// (3.2e-14 g cm⁻² s⁻¹ of haze in Wilson & Atreya 2003,
/// doi:10.1016/j.pss.2003.06.003, who quote 0.5 to 2e-14 from McKay et al.
/// 2001, for the 1.5e10 molecules cm⁻² s⁻¹ destroyed, Yung et al. 1984). See *Ice under an old fallout* on the
/// page `docs/science/planet-atmospheres.md`.
pub const FALLOUT_METHANE: f64 = 0.1;

/// Whether the organics left by the `destroyed` methane (a weight under
/// `gravity`) cover the ground of a body of this `equilibrium` temperature
/// under an air of `air`: [`FALLOUT_METHANE`] of it or more, where the
/// methane ends in organics and not in CO₂ ([`methane_survives`]), under an
/// air of [`ERODING_PRESSURE`] or more (a thinner one leaves the ice to its
/// age, #560). Takes a positive gravity.
pub fn fallout_covers(
    destroyed: Bar,
    gravity: MetrePerSecondSquared,
    equilibrium: Kelvin,
    air: Bar,
) -> bool {
    Pascal::from(destroyed).0 / gravity.0 >= FALLOUT_METHANE
        && methane_survives(equilibrium)
        && air >= ERODING_PRESSURE
}

/// The N₂ that `ammonia` (as a weight) leaves once photolysed,
/// `2 NH₃ → N₂ + 3 H₂`, the hydrogen escaping: [`N2_PER_NH3`] of it.
pub fn nitrogen_from_ammonia(ammonia: Bar) -> Bar {
    Bar(ammonia.0 * N2_PER_NH3)
}

#[cfg(test)]
#[path = "photochemistry_tests.rs"]
mod tests;
