//! The upper atmosphere's temperature profile the climate's column takes
//! (issue #852, Wiki study 46 §§ 5 and 9): the temperatures of a
//! radiative-convective equilibrium from its tropopause up, and under it
//! the equilibrium's excess over its own adiabat.
//!
//! Rule C (study 46 § 9, decided with the user on 2026-12-01): the
//! tropopause is the base of the topmost unbroken radiative region, the
//! levels warmer than the adiabat. Under it, the stable pockets the
//! cloud screen makes (Manabe & Wetherald 1967, requirement 4: a layer
//! radiation makes stable stays radiative) are kept as an excess over
//! the adiabat, zero where convective, so that the troposphere still
//! follows the surface ([`super::column::outgoing_longwave`] adds it to
//! its current adiabat). Since Wiki study 83 the ground's block reaches
//! the highest level on the adiabat, so an equilibrium leaves no such
//! pocket. The cold point, the first local minimum from the
//! tropopause up (the probe's, study 46 § 2's numerical settings; § 5
//! says "the profile's cold point"), is where the column traps its water
//! (study 46 § 5).

use std::hash::{DefaultHasher, Hasher};

use crate::units::{Bar, Kelvin};

#[cfg(test)]
#[path = "upper_tests.rs"]
mod tests;

/// Calibration: how much warmer than its adiabat, K, a level must be to
/// count as radiative, the numerical margin of "on the adiabat", 1e-6: a
/// numerical choice of the probe, Wiki study 46 § 2 ("numerical
/// settings"; the equilibrium holds its convective levels on the adiabat
/// exactly). The free surface's fit ([`super::rce_free`]) takes it as its
/// margin on the virtual surface temperatures, a level no more than it
/// over the block under it joining it (Wiki study 83 § 12), as the
/// margin by which a level counts as on the adiabat when the ground's
/// block reaches the highest such level (`floored_top`, study 83 § 17),
/// and as how close to the adiabat that block must be before a held
/// solve may stop.
///
/// Page: `docs/science/radiative-transfer.md`, "Calibrations of the equilibrium".
pub(crate) const RADIATIVE_MARGIN_K: f64 = 1e-6;

/// Calibration: the share by which a level's `σ = p / p_s` may exceed the
/// tropopause's and still count as at it ([`UpperProfile::reaches_tropopause`]),
/// the rounding of `σ`: a column's levels are products of at most
/// 1280 steps from its surface (the column's `MAX_LEVELS`), each rounded
/// within 2⁻⁵³, so one level of two columns over different surfaces
/// differs in `σ` by under 3e-13; the margin is far over that and far
/// under a level's step (the climate's twentieth of a decade, 11 %).
///
/// Page: `docs/science/radiative-transfer.md`, "Calibrations of the equilibrium".
const SIGMA_ROUNDING: f64 = 1e-9;

/// An upper atmosphere's temperature profile (see the module
/// documentation): above the tropopause its levels' temperatures, under
/// it the excess over the adiabat, and its cold point.
#[derive(Clone, Debug, PartialEq)]
pub struct UpperProfile {
    /// The pressures, bar, of the levels from the tropopause up.
    pressure_bar: Vec<f64>,
    /// Their temperatures, K.
    temperature_k: Vec<f64>,
    /// The pressures, bar, of the levels under the tropopause, from the
    /// ground up.
    under_bar: Vec<f64>,
    /// Their excess over the adiabat, K, zero where convective.
    excess_k: Vec<f64>,
    /// Their adiabat, K, over the ground the profile was solved on.
    adiabat_k: Vec<f64>,
    /// The cold point: its pressure, bar, and temperature, K.
    cold: (f64, f64),
}

impl UpperProfile {
    /// The profile of levels at `pressure_bar`, from the ground up, whose
    /// temperatures are `temperature_k` and whose adiabat is `adiabat_k`.
    /// The first level must be the ground: the switch reads σ against it
    /// ([`UpperProfile::reaches_tropopause`]), so a profile cut above its
    /// ground moves the switch.
    ///
    /// The tropopause is the lowest level from which every level up is
    /// warmer than the adiabat by more than [`RADIATIVE_MARGIN_K`]; with
    /// no radiative level, the top. Under it the excess is
    /// `max(T − adiabat, 0)`. The cold point is the first local minimum
    /// walking up from the tropopause: the last level of the run over
    /// which the temperature keeps falling (the tropopause itself when the
    /// level above is no colder), as the probe of Wiki study 46 § 2 takes
    /// it; a column that cools again above its stratopause (its mesosphere,
    /// or its top level, which holds all the air above it) keeps the lower
    /// minimum.
    ///
    /// `None` unless the pressures are finite, positive and strictly
    /// falling, the three lengths agree and are not zero, and every
    /// temperature is finite and positive.
    pub fn new(
        pressure_bar: Vec<f64>,
        temperature_k: Vec<f64>,
        adiabat_k: Vec<f64>,
    ) -> Option<UpperProfile> {
        let n = pressure_bar.len();
        let valid = n > 0
            && temperature_k.len() == n
            && adiabat_k.len() == n
            && pressure_bar.iter().all(|p| p.is_finite() && *p > 0.0)
            && pressure_bar.windows(2).all(|w| w[1] < w[0])
            && temperature_k
                .iter()
                .chain(&adiabat_k)
                .all(|t| t.is_finite() && *t > 0.0);
        if !valid {
            return None;
        }
        let radiative = |i: usize| temperature_k[i] > adiabat_k[i] + RADIATIVE_MARGIN_K;
        let mut first = n - 1;
        while first > 0 && radiative(first - 1) {
            first -= 1;
        }
        let mut cold = first;
        while cold + 1 < n && temperature_k[cold + 1] < temperature_k[cold] {
            cold += 1;
        }
        Some(UpperProfile {
            under_bar: pressure_bar[..first].to_vec(),
            excess_k: (0..first)
                .map(|i| (temperature_k[i] - adiabat_k[i]).max(0.0))
                .collect(),
            adiabat_k: adiabat_k[..first].to_vec(),
            cold: (pressure_bar[cold], temperature_k[cold]),
            pressure_bar: pressure_bar[first..].to_vec(),
            temperature_k: temperature_k[first..].to_vec(),
        })
    }

    /// The temperature, K, at `p_bar` above the tropopause: linear in
    /// `ln p` between the levels, held at the ends.
    pub fn at(&self, p_bar: f64) -> f64 {
        let (p, t) = (&self.pressure_bar, &self.temperature_k);
        let n = p.len();
        if p_bar >= p[0] {
            return t[0];
        }
        if p_bar <= p[n - 1] {
            return t[n - 1];
        }
        let i = p.partition_point(|&q| q > p_bar) - 1;
        t[i] + share(p[i], p[i + 1], p_bar) * (t[i + 1] - t[i])
    }

    /// The temperature, K, the profile holds at `p_bar` on either side of
    /// its tropopause: linear in `ln p` between the levels, held at the
    /// ends.
    fn held(&self, p_bar: f64) -> f64 {
        let p = &self.under_bar;
        if p.is_empty() || p_bar <= self.pressure_bar[0] {
            return self.at(p_bar);
        }
        let i = p.partition_point(|&q| q > p_bar);
        let t = |i: usize| self.adiabat_k[i] + self.excess_k[i];
        if i == 0 {
            return t(0);
        }
        let (above, t_above) = if i < p.len() {
            (p[i], t(i))
        } else {
            (self.pressure_bar[0], self.temperature_k[0])
        };
        t(i - 1) + share(p[i - 1], above, p_bar) * (t_above - t(i - 1))
    }

    /// The excess over the adiabat, K, at `p_bar` under the tropopause:
    /// linear in `ln p` between the levels, zero outside them.
    pub fn excess_at(&self, p_bar: f64) -> f64 {
        let (p, e) = (&self.under_bar, &self.excess_k);
        let n = p.len();
        if n < 2 || p_bar > p[0] || p_bar < p[n - 1] {
            return 0.0;
        }
        let i = p
            .partition_point(|&q| q > p_bar)
            .saturating_sub(1)
            .min(n - 2);
        e[i] + share(p[i], p[i + 1], p_bar) * (e[i + 1] - e[i])
    }

    /// [`UpperProfile::excess_at`] for a level at `p_bar` of a column over
    /// a ground at `surface_bar` (both bar), read in `σ = p / p_s` against
    /// the profile's own ground, as [`UpperProfile::reaches_tropopause`]:
    /// a column whose surface pressure moves keeps reading the same level
    /// of the profile (Wiki study 49 § 4).
    pub fn excess_in_sigma(&self, p_bar: f64, surface_bar: f64) -> f64 {
        self.excess_at(p_bar / surface_bar * self.surface().0)
    }

    /// The pressure of the ground the profile was solved over, its first
    /// level's.
    pub fn surface(&self) -> Bar {
        Bar(self
            .under_bar
            .first()
            .copied()
            .unwrap_or(self.pressure_bar[0]))
    }

    /// Whether a level at `p_bar` of a column over a ground at
    /// `surface_bar` (both bar) lies at or above the tropopause, in
    /// `σ = p / p_s`: its `σ` at most the tropopause's over the profile's
    /// own ground ([`UpperProfile::surface`]), within [`SIGMA_ROUNDING`].
    /// A column on the profile's grid keeps each level on the same side
    /// as its surface pressure moves (the climate's levels are fixed steps
    /// in `ln p` from the surface), where one in pressure would cross the
    /// tropopause as the vapour lifts the surface.
    pub fn reaches_tropopause(&self, p_bar: f64, surface_bar: f64) -> bool {
        let tropopause = self.pressure_bar[0] / self.surface().0;
        p_bar / surface_bar <= tropopause * (1.0 + SIGMA_ROUNDING)
    }

    /// The tropopause: its pressure and temperature.
    pub fn tropopause(&self) -> (Bar, Kelvin) {
        (Bar(self.pressure_bar[0]), Kelvin(self.temperature_k[0]))
    }

    /// The cold point: its pressure and temperature.
    pub fn cold_point(&self) -> (Bar, Kelvin) {
        (Bar(self.cold.0), Kelvin(self.cold.1))
    }

    /// The move, K, of each of `self`'s levels from `previous`, from the
    /// ground up (the excess under the tropopause, then the temperatures
    /// above it), `previous` read at the same `σ = p / p_s` of its own
    /// ground. A level that the previous profile holds on the other side
    /// of its tropopause moves by its temperature against the one the
    /// previous profile holds at that very level ([`UpperProfile::held`],
    /// #1496), as an excess cannot be read against a temperature. A level
    /// above the previous profile's top counts as not moved.
    pub fn moves(&self, previous: &UpperProfile) -> Vec<f64> {
        let top = *previous.pressure_bar.last().expect("two levels at least");
        let (own_ground, ground) = (self.surface().0, previous.surface().0);
        // The pressure at the same σ on the previous profile, if it holds it.
        let on_previous = |p: f64| {
            let at = p / own_ground * ground;
            (at >= top * (1.0 - SIGMA_ROUNDING)).then_some(at)
        };
        let under = self
            .under_bar
            .iter()
            .zip(self.adiabat_k.iter().zip(&self.excess_k))
            .map(|(&p, (adiabat, excess))| {
                on_previous(p).map_or(0.0, |at| {
                    if previous.reaches_tropopause(p, own_ground) {
                        (adiabat + excess - previous.held(at)).abs()
                    } else {
                        (excess - previous.excess_at(at)).abs()
                    }
                })
            });
        let upper = self
            .pressure_bar
            .iter()
            .zip(&self.temperature_k)
            .map(|(&p, t)| on_previous(p).map_or(0.0, |at| (t - previous.held(at)).abs()));
        under.chain(upper).collect()
    }

    /// A hash of the bits of every level the column reads, for its cache
    /// key: the same profile always gives the same number (no random keys).
    /// The adiabat under the tropopause is left out: the column reads the
    /// excess there.
    pub fn fingerprint(&self) -> u64 {
        let mut hasher = DefaultHasher::new();
        for part in [
            &self.pressure_bar,
            &self.temperature_k,
            &self.under_bar,
            &self.excess_k,
        ] {
            hasher.write_usize(part.len());
            for value in part {
                hasher.write_u64(value.to_bits());
            }
        }
        hasher.write_u64(self.cold.0.to_bits());
        hasher.write_u64(self.cold.1.to_bits());
        hasher.finish()
    }
}

/// How far `p` lies from `below` to `above` (bar), in `ln p`.
fn share(below: f64, above: f64, p: f64) -> f64 {
    (p / below).ln() / (above / below).ln()
}
