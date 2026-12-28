//! The carbon cycle of a body with plates: the carbonate thermostat
//! that holds its surface at [`THERMOSTAT_K`] where it can, and the
//! maximum greenhouse that caps the CO₂ that warms it. Ported from
//! `legacy-final:crates/mapgen/src/planet/climate.rs` (`thermostat`,
//! l.2274-2350, and `maximum_greenhouse`, l.2352-2423).

use super::body::{ClimateBody, Path};
use super::settle::column_balance;
use super::wet::{collapsed_climate, kept_co2, wet_climate};
use science::balance::{LEAST_EMISSIVITY, Point, absorbed, regula_falsi, skin};
use science::radiation::column::outgoing_longwave;
use science::radiation::gases::Weights;
use science::surface::surface_vapour;
use science::units::{Bar, Fraction, Kelvin, WattPerSquareMetre};

/// Calibration: the temperature at which the carbonate thermostat holds a
/// planet with plates and liquid water, 288 K: weathering draws CO₂ down
/// faster when warm and volcanoes give it back (Walker, Hays & Kasting
/// 1981, doi:10.1029/JC086iC10p09776). Fitted on Earth's "Average
/// temperature: 288 K" (NASA Earth Fact Sheet,
/// nssdc.gsfc.nasa.gov/planetary/factsheet/earthfact.html, read for study
/// 25). Searched and not found: a law for the temperature at which
/// weathering regulates another planet (study 25, "The runaway branch").
pub(crate) const THERMOSTAT_K: Kelvin = Kelvin(288.0);

/// Definition: the least CO₂ the thermostat searches from, a share of the
/// most, 2⁻⁶⁰ (legacy `thermostat`, l.2318): the resolution of the
/// 60-step bisection its root search replaced. It bounds the search
/// range, not the root.
pub(crate) const TRACE_CO2_SHARE: f64 = 1.0 / (1u64 << 60) as f64;

/// The air, temperature and regulation of `body` under `starlight` (W/m²,
/// after its albedo), its surface radiating with `emissivity`, its air
/// `air` (its inventory, or what a colder surface leaves of it once its
/// nitrogen and methane condense), when its carbonate thermostat (Walker, Hays & Kasting 1981,
/// doi:10.1029/JC086iC10p09776) sets its CO₂ so that its surface is at
/// `target`, the vapour taken at that temperature
/// ([`surface_vapour`] of its [`ClimateBody::water_column`]). The climate
/// passes [`THERMOSTAT_K`]; the upper atmosphere's loop retargets it to
/// step toward the CO₂ at which its equilibrium's surface is at
/// [`THERMOSTAT_K`] (`super::rce_loop`).
///
/// The CO₂ ranges up to its maximum greenhouse
/// ([`ClimateBody::greenhouse_co2`] of `air`: the one searched on the
/// inventory air whatever `air`, #593 lever 2, unless the numerics say
/// `greenhouse_once` is off, when it is searched again on `air` as
/// legacy did), and never past what a surface at [`THERMOSTAT_K`] keeps
/// ([`kept_co2`]: CO₂'s saturation there, the rest a liquid; von Paris
/// et al. 2013, A&A 549, A94, §2.2 eq. 5; Wiki study 85, #1368):
///
/// - if even that leaves the surface colder than `target`, the
///   planet takes it, and on a surface too cold to keep it the CO₂ frosts
///   out ([`collapsed_climate`]): not regulated;
/// - if no CO₂ at all is still too warm, the planet is hotter
///   ([`wet_climate`] without CO₂): not regulated;
/// - otherwise the CO₂ at which a surface at `target` sends out
///   what it absorbs, found by [`regula_falsi`] in `ln CO₂` from
///   [`TRACE_CO2_SHARE`] of the most within the numerics'
///   `thermostat_tolerance`, and the temperature [`surface_temperature`](science::balance::surface_temperature)
///   gives that air: regulated.
///
/// Each CO₂ tried, the two ends included, is weighed on its own air: what
/// that air's surface [`absorbed`] (the methane anti-greenhouse takes a
/// share of the light that more CO₂ dilutes) against what its column
/// sends out, the same function [`surface_temperature`](science::balance::surface_temperature) reads. Legacy
/// took the light absorbed once, on `air` (the air's CO₂ before the
/// thermostat, 52 bar for the reference Earth): under methane its
/// regulated surface then fell to the dew point of its vapour, not
/// [`THERMOSTAT_K`] (#681).
pub(crate) fn thermostat(
    body: &mut ClimateBody,
    starlight: WattPerSquareMetre,
    air: &Weights,
    emissivity: Fraction,
    target: Kelvin,
) -> (Weights, Kelvin, bool) {
    body.thermostat_path = Path::Thermostat;
    let water = body.water_column();
    let i = body.inputs;
    let numerics = body.numerics;
    let air = *air;
    let at_target = Weights {
        h2o: surface_vapour(target, water).0,
        ..air
    };
    let most = most_co2(body, &air);
    let e = emissivity.get().clamp(LEAST_EMISSIVITY, 1.0);
    let ozone = i.longwave_ozone();
    let profile = body.grid(Path::Thermostat);
    let columns = &mut body.columns;
    // What a surface at `target` under `co2` absorbs less what it
    // sends out, both on that air: its methane's stratosphere takes a
    // share of the light that the CO₂ dilutes (#681), and
    // `surface_temperature` reads the same air.
    let mut gain_at = |co2: f64| {
        let air = Weights { co2, ..at_target };
        let gases = air.partial_pressures();
        let light = WattPerSquareMetre(starlight.0 * i.disc(&air));
        absorbed(light, &gases, i.heat_flux).0
            - e * outgoing_longwave(
                &gases,
                ozone,
                target,
                skin(light),
                i.gravity,
                profile,
                None,
                columns,
            )
            .0
    };
    let all = gain_at(most);
    if all <= 0.0 {
        body.thermostat_path = Path::Collapse { co2: most };
        let c = collapsed_climate(body, starlight, &Weights { co2: most, ..air }, emissivity);
        return (c.air, c.temperature, false);
    }
    if gain_at(0.0) > 0.0 {
        let (g, t) = wet_climate(body, starlight, &Weights { co2: 0.0, ..air }, emissivity);
        return (g, t, false);
    }
    let floor = most * TRACE_CO2_SHARE;
    let mut deficit = |ln_co2: f64| gain_at(ln_co2.exp());
    let low = Point {
        x: floor.ln(),
        f: deficit(floor.ln()),
    };
    let co2 = if low.f >= 0.0 {
        floor
    } else {
        let top = Point {
            x: most.ln(),
            f: all,
        };
        regula_falsi(
            deficit,
            low,
            top,
            numerics.thermostat_tolerance,
            numerics.solver.iterations,
        )
        .x
        .exp()
    };
    let regulated = Weights { co2, ..at_target };
    let t = column_balance(body, starlight, &regulated, emissivity, profile);
    (regulated, t, true)
}

/// The most CO₂ the thermostat of `body` takes under `air`, bar (a
/// weight): its maximum greenhouse ([`ClimateBody::greenhouse_co2`]), and
/// no more than a surface at [`THERMOSTAT_K`] keeps (#1368).
pub(super) fn most_co2(body: &mut ClimateBody, air: &Weights) -> f64 {
    let water = body.water_column();
    let at_target = Weights {
        h2o: surface_vapour(THERMOSTAT_K, water).0,
        ..*air
    };
    body.greenhouse_co2(air)
        .0
        .min(kept_co2(body, &at_target, THERMOSTAT_K))
}

/// The CO₂ of the warmest climate of `body` under `air` within the most
/// its air can hold, its carbon inventory and never less than its
/// inventory air holds (Kasting
/// et al. 1993, doi:10.1006/icar.1993.1010, the maximum greenhouse): the
/// amount at which a surface at [`THERMOSTAT_K`] gains most, the light
/// it absorbs under the albedo that CO₂ derives
/// ([`ClimateBody::derived_albedo`], its Rayleigh scattering) against what
/// its column sends out under the [`skin`] of that light. A golden-section
/// search in `ln CO₂` over the numerics' `greenhouse_decades` under the
/// most, `greenhouse_steps` steps; the end of the range when the gain
/// still grows there. Its other gases are `air`'s, the vapour taken at
/// [`THERMOSTAT_K`] (legacy searched it on the air of the body it was
/// given, a condensed one included, `climate.rs` l.1975-1983). Where CO₂ condenses in the column its greenhouse flattens
/// and its scattering wins: the maximum Kopparapu et al. 2013
/// (doi:10.1088/0004-637X/765/2/131) find near 8 bar.
pub(crate) fn maximum_greenhouse(body: &mut ClimateBody, air: &Weights) -> Bar {
    let i = body.inputs;
    let most = i.carbon.0.max(i.air.co2).max(0.0);
    if most <= 0.0 {
        return Bar(0.0);
    }
    let numerics = body.numerics;
    let water = body.water_column();
    let ozone = i.longwave_ozone();
    let at_target = Weights {
        h2o: surface_vapour(THERMOSTAT_K, water).0,
        ..*air
    };
    let mut gain = |ln_co2: f64| {
        let gases = Weights {
            co2: ln_co2.exp(),
            ..at_target
        };
        let ice = body.ice(THERMOSTAT_K, &gases);
        let albedo = body.derived_albedo(THERMOSTAT_K, &gases, ice);
        let partial = gases.partial_pressures();
        let light = body.starlight(albedo);
        let light = body.intercepted(light, &gases);
        absorbed(light, &partial, WattPerSquareMetre(0.0)).0
            - outgoing_longwave(
                &partial,
                ozone,
                THERMOSTAT_K,
                skin(light),
                i.gravity,
                body.grid(Path::Thermostat),
                None,
                &mut body.columns,
            )
            .0
    };
    // Definition: the golden section's ratio, (√5 − 1) / 2.
    let ratio = (5f64.sqrt() - 1.0) / 2.0;
    let (mut a, mut b) = (
        most.ln() - numerics.greenhouse_decades * 10f64.ln(),
        most.ln(),
    );
    let (mut c, mut d) = (b - ratio * (b - a), a + ratio * (b - a));
    let (mut fc, mut fd) = (gain(c), gain(d));
    for _ in 0..numerics.greenhouse_steps {
        if fc < fd {
            a = c;
            (c, fc) = (d, fd);
            d = a + ratio * (b - a);
            fd = gain(d);
        } else {
            b = d;
            (d, fd) = (c, fc);
            c = b - ratio * (b - a);
            fc = gain(c);
        }
    }
    let best = if gain(most.ln()) >= fc.max(fd) {
        most.ln()
    } else {
        (a + b) / 2.0
    };
    Bar(best.exp().min(most))
}

/// One point of [`root_within`]: where the function was evaluated, its
/// value, whether it meets the caller's stop, and what the caller keeps
/// of that evaluation.
#[derive(Clone, Debug)]
pub(crate) struct Probe<S> {
    /// The argument.
    pub x: f64,
    /// The function's value there.
    pub f: f64,
    /// Whether the value meets the stop (within what that evaluation
    /// resolves of the root).
    pub done: bool,
    /// What the caller keeps of the evaluation.
    pub state: S,
}

/// The point of a function rising with `x` on `[range.0, range.1]` at
/// which it meets its stop, each evaluation (`eval`) saying whether its
/// own value does: the first point `x0`, no other when it meets the stop;
/// then `second(x0's point)` clamped to the range; while the last two
/// points do not bracket the root, the secant through them, clamped to
/// the range; once they do, regula falsi with the Illinois rule (Dowell &
/// Jarratt 1971, *BIT* 11, 168, doi:10.1007/BF01934364), as
/// [`regula_falsi`] steps but stopping on the value rather than on the
/// bracket's width. It returns the first point that meets the stop and
/// the evaluations made; otherwise the bound a secant reached without
/// bracketing the root (the root lies past it), or after `cap`
/// evaluations the last point (the upper end once bracketed). A flat
/// secant steps to the bound on the side the value points to; a chord
/// outside the bracket bisects.
///
/// # Errors
///
/// The first evaluation that fails; no other is made after it.
pub(crate) fn root_within<S, E>(
    mut eval: impl FnMut(f64) -> Result<Probe<S>, E>,
    x0: f64,
    second: impl FnOnce(&Probe<S>) -> f64,
    range: (f64, f64),
    cap: usize,
) -> Result<(Probe<S>, usize), E> {
    let (low_bound, high_bound) = range;
    let mut a = eval(x0)?;
    let mut evaluations = 1;
    if a.done || evaluations >= cap {
        return Ok((a, evaluations));
    }
    let mut b = eval(second(&a).clamp(low_bound, high_bound))?;
    evaluations += 1;
    // Extend by the secant until the last two points bracket the root.
    while a.f * b.f > 0.0 {
        if b.done || evaluations >= cap {
            return Ok((b, evaluations));
        }
        let secant = b.x - b.f * (b.x - a.x) / (b.f - a.f);
        let x = if secant.is_finite() {
            secant.clamp(low_bound, high_bound)
        } else if b.f > 0.0 {
            low_bound
        } else {
            high_bound
        };
        if x == b.x {
            // At a bound that still does not bracket the root.
            return Ok((b, evaluations));
        }
        a = b;
        b = eval(x)?;
        evaluations += 1;
    }
    if b.done {
        return Ok((b, evaluations));
    }
    let (mut low, mut high) = if a.f < 0.0 { (a, b) } else { (b, a) };
    let mut side = 0;
    loop {
        if evaluations >= cap {
            return Ok((high, evaluations));
        }
        let mut x = (low.x * high.f - high.x * low.f) / (high.f - low.f);
        let (left, right) = (low.x.min(high.x), low.x.max(high.x));
        if !(x > left && x < right) {
            x = 0.5 * (low.x + high.x);
        }
        let c = eval(x)?;
        evaluations += 1;
        if c.done {
            return Ok((c, evaluations));
        }
        if c.f < 0.0 {
            low = c;
            if side == -1 {
                high.f *= 0.5;
            }
            side = -1;
        } else {
            high = c;
            if side == 1 {
                low.f *= 0.5;
            }
            side = 1;
        }
    }
}
