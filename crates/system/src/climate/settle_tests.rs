//! Tier 1: the settle of the albedo and emissivity, and the condensation
//! fixed point inside it, on Mars, a dry Earth, a hot rock, a
//! Triton-like body and Titan; the convergence of their numerical
//! constants, except Titan's. Tier 3: the cold methane world of #443
//! (about 13 s at opt-level 0) and the convergence of Titan's constants
//! (five settles of about 2 s each, #1153).

use super::body::{ClimateBody, Turning};
use super::fixture::{earth, mars, moved, titan};
use super::settle::{
    AlbedoMap, Bracket, End, Next, Settle, albedo_fixed_point, albedo_for, attracting,
    bracket_settles, checked_temperature, climate_of, co2_kept_by, finite, frozen_start, settle,
    under_light, warm_start,
};
use super::{
    ALBEDO_BRACKET, ALBEDO_ITERATIONS, ALBEDO_TOLERANCE_K, CONDENSE_ITERATIONS, CONDENSE_TOLERANCE,
    ClimateInputs, Light, Numerics, TOLERANCE,
};
use crate::planet::InteriorError;
use science::balance::{Point, Root, regula_falsi};
use science::constants::STEFAN_BOLTZMANN;
use science::energy_balance::annual::Edge;
use science::radiation::gases::{PartialPressures, Weights};
use science::radiation::ozone::ozone_column;
use science::radiation::upper::UpperProfile;
use science::surface::{Ice, Liquid, Sea};
use science::units::{Bar, Dex, EarthFlux, Fraction, Kelvin, Kilogram, WattPerSquareMetre};

/// Source: Mars's air, 6.36 mbar of 95.1 % CO₂, 2.59 % N₂ and 0.16 % O₂
/// (NASA Mars fact sheet, nssdc.gsfc.nasa.gov/planetary/factsheet/
/// marsfact.html): 6.05 mbar of CO₂, 0.165 mbar of N₂ and 0.010 mbar of
/// O₂, imposed (study 25, "Test air and Solar System bounds"), and its
/// 1.93 % of argon-40, 0.123 mbar (Mahaffy et al. 2013, Science 341, 263,
/// abstract, as study 29 reads it). These are partial pressures, shares
/// by volume of the surface pressure; the climate reads their weights
/// ([`PartialPressures::weights`], issue #749).
const MARS_AIR: PartialPressures = PartialPressures {
    n2: 0.165e-3,
    co2: 6.05e-3,
    h2o: 0.0,
    ch4: 0.0,
    nh3: 0.0,
    so2: 0.0,
    o2: 0.010e-3,
    ar: 0.123e-3,
};

/// Source: Mars's average surface temperature, ~214 K (NASA Mars fact
/// sheet).
pub(super) const MARS_SURFACE: Kelvin = Kelvin(214.0);

/// Source: the window on Mars's temperature, 5 K (study 25, "Test air
/// and Solar System bounds": 214 ± 5 K, decided with the user on
/// 2026-11-24, over the fact sheet's "~").
pub(super) const MARS_WINDOW: Kelvin = Kelvin(5.0);

/// Source: Mars's Bond albedo, 0.250 (NASA Mars fact sheet).
const MARS_BOND: f64 = 0.250;

/// Definition: a test tolerance, the test's own window on Mars's Bond
/// albedo, 0.05, for a model whose ground is one regolith; not a
/// measured uncertainty.
const MARS_BOND_WINDOW: f64 = 0.05;

/// Definition: a test tolerance, the test's own window on the relative
/// agreement of one sun and two half suns, 1e-9: a few roundings
/// through the fixed point (Review Focus 2).
const SAME_LIGHT: f64 = 1e-9;

/// Definition: the census case of issue #443 (seed 182's planet d,
/// legacy `cold_methane_world`, `climate.rs` l.2776-2808): its F star's
/// effective temperature, K, a test input.
const COLD_STAR: Kelvin = Kelvin(6710.0);

/// Definition: the census case of #443: its flux, S⊕, at 10.5 au, a test
/// input.
const COLD_FLUX: EarthFlux = EarthFlux(0.0401);

/// Definition: the census case of #443: its equilibrium temperature at
/// the reference albedo, K, a test input.
const COLD_EQUILIBRIUM: Kelvin = Kelvin(114.07);

/// Definition: the census case of #443: its air, 4.379 bar of N₂,
/// 26.26 bar of CH₄, 1.14e-5 bar of CO₂ and 2.4e-4 bar of SO₂, a test
/// input, weights: legacy's census drew them with its chain (seed 182,
/// `planet_census`, legacy `census_182_d`), whose gases were column
/// pressures, `m g / 4πR²`, typed as partial pressures (#749). Its census
/// bound of 4 to 5 bar was on that chain's N₂, the 4.379 bar here.
const COLD_AIR: Weights = Weights {
    n2: 4.379,
    co2: 1.14e-5,
    h2o: 0.0,
    ch4: 26.26,
    nh3: 0.0,
    so2: 2.4e-4,
    o2: 0.0,
    ar: 0.0,
};

/// Definition: the census case of #443: the water it keeps, kg, a test
/// input.
const COLD_WATER: Kilogram = Kilogram(1.29e23);

/// Definition: the census case of #443: its internal heat, W/m², a test
/// input.
const COLD_HEAT: WattPerSquareMetre = WattPerSquareMetre(0.0283);

/// Definition: the bound of legacy's `a_methane_greenhouse_cannot_warm_a_
/// cold_world` (`climate.rs` l.2810), 150 K: a methane greenhouse
/// saturates, so a world of 114 K stays far under it.
const COLD_BOUND: Kelvin = Kelvin(150.0);

/// Definition: the orbit of the hot rock, 0.035 au, a test input where a
/// bare Earth under a regolith's albedo sits near 1445 K, under
/// `LAVA_TEMPERATURE` (1673 K), and its substellar point, √2 hotter,
/// over it.
const HOT_ORBIT: f64 = 0.035;

/// Definition: a bare rock's temperature at [`HOT_ORBIT`], 1445 K,
/// worked by hand from `(S₀ (1 − 0.11) / (4 · 0.035²) / σ)^¼` with
/// `REGOLITH_ALBEDO` 0.11.
const HOT_ROCK: Kelvin = Kelvin(1445.0);

/// Definition: the window on [`HOT_ROCK`], 5 K: Earth's orbit-mean flux
/// and internal heat move it by under 1 K.
const HOT_WINDOW: Kelvin = Kelvin(5.0);

/// Source: Triton's orbit-mean solar flux, 1.508 W/m² (NASA Neptune fact
/// sheet, nssdc.gsfc.nasa.gov/planetary/factsheet/neptunefact.html), as
/// `science::surface`'s cover tests take it.
const TRITON_FLUX: WattPerSquareMetre = WattPerSquareMetre(1.508);

/// Definition: a Triton-like inventory of nitrogen, 10 bar, far more than
/// its frost keeps in the air (as `science::surface`'s condensation
/// tests).
const TRITON_N2: Bar = Bar(10.0);

/// Source: Triton's surface temperature, 37 to 39 K (38 ± 1 K, Tryka et
/// al. 1993, *Science* 261, 751, and 1994, *Icarus* 112, 513).
pub(super) const TRITON_RANGE: (Kelvin, Kelvin) = (Kelvin(37.0), Kelvin(39.0));

/// Definition: the finer tolerances of the convergence tests, a tenth of
/// [`TOLERANCE`] and of [`CONDENSE_TOLERANCE`], and [`ALBEDO_TOLERANCE_K`]
/// at 0.01 K (study 25, "Solver constants"), and a tenth of the
/// collapse's balance tolerance (#1023).
pub(super) const TENTH: f64 = 0.1;

/// Definition: the finer albedo tolerance, 0.01 K (study 25, "Solver
/// constants").
const FINER_ALBEDO: Kelvin = Kelvin(0.01);

/// The climate of `inputs` settled from its warm start with `numerics`.
pub(super) fn settled(inputs: &ClimateInputs, numerics: Numerics) -> Settle {
    let mut body = ClimateBody::new(inputs, numerics);
    let start = warm_start(&mut body).unwrap();
    settle(&mut body, start).expect("a finite climate")
}

/// Mars's inputs under the imposed air of [`MARS_AIR`].
pub(super) fn imposed_mars() -> ClimateInputs {
    ClimateInputs {
        air: MARS_AIR.weights(),
        ..mars()
    }
}

/// A Triton-like body: Earth's inputs under [`TRITON_FLUX`] from one Sun,
/// its equilibrium temperature scaled as `flux^¼` (a `Definition:`), dry,
/// with an air of [`TRITON_N2`] of N₂ alone, no carbon and no internal
/// heat (Triton's, a few mW/m², would not move a frost balanced on
/// 0.1 W/m² of light; none keeps the case on its light alone).
pub(super) fn triton_like() -> ClimateInputs {
    let earth = earth();
    let sun = earth.sources[0];
    let flux = EarthFlux::from(TRITON_FLUX);
    ClimateInputs {
        sources: vec![Light {
            flux,
            equilibrium: Kelvin(sun.equilibrium.0 * (flux.0 / sun.flux.0).powf(0.25)),
            ..sun
        }],
        air: Weights {
            n2: TRITON_N2.0,
            ..Weights::default()
        },
        sea: Sea::of(Kilogram(0.0)),
        heat_flux: WattPerSquareMetre(0.0),
        carbon: Bar(0.0),
        frozen_co2: Bar(0.0),
        ..earth
    }
}

/// Whether `a` and `b` agree within `relative` of `a`.
fn close(a: f64, b: f64, relative: f64) -> bool {
    (a - b).abs() <= relative * a.abs()
}

#[test]
fn mars_sits_at_its_measured_temperature() {
    let c = settled(&imposed_mars(), Numerics::DEFAULT);
    assert!(c.converged, "{c:?}");
    assert!(
        (c.temperature.0 - MARS_SURFACE.0).abs() <= MARS_WINDOW.0,
        "{c:?}"
    );
    assert_eq!(c.liquid, None, "{c:?}");
    assert!(
        (c.bond_albedo.get() - MARS_BOND).abs() <= MARS_BOND_WINDOW,
        "{c:?}"
    );
    assert!(!c.regulated, "{c:?}");
}

#[test]
fn two_half_suns_are_one_sun() {
    let one = imposed_mars();
    let sun = one.sources[0];
    let half = Light {
        flux: EarthFlux(sun.flux.0 / 2.0),
        // Definition: half the flux, `2^-¼` of the equilibrium
        // temperature.
        equilibrium: Kelvin(sun.equilibrium.0 * 0.5f64.powf(0.25)),
        ..sun
    };
    let two = ClimateInputs {
        sources: vec![half, half],
        ..one.clone()
    };
    let (a, b) = (
        settled(&one, Numerics::DEFAULT),
        settled(&two, Numerics::DEFAULT),
    );
    assert!(
        close(a.temperature.0, b.temperature.0, SAME_LIGHT),
        "{a:?} {b:?}"
    );
    assert!(
        close(a.equilibrium.0, b.equilibrium.0, SAME_LIGHT),
        "{a:?} {b:?}"
    );
    assert!(
        close(a.bond_albedo.get(), b.bond_albedo.get(), SAME_LIGHT),
        "{a:?} {b:?}"
    );
}

#[test]
fn no_water_no_ocean() {
    let dry = ClimateInputs {
        sea: Sea::of(Kilogram(0.0)),
        ..earth()
    };
    let c = settled(&dry, Numerics::DEFAULT);
    assert_ne!(c.liquid, Some(Liquid::Water), "{c:?}");
    assert!(!c.regulated, "{c:?}");
}

/// Definition: the metallicity of the census case's F star, dex: the
/// legacy case carries none, so the Sun's ([M/H] = 0).
const COLD_METALLICITY: Dex = Dex(0.0);

/// The census case of #443 (legacy `cold_methane_world`): a cold, wet
/// body round an F star, under a thick nitrogen and methane air.
pub(super) fn cold_methane_world() -> ClimateInputs {
    ClimateInputs {
        sources: vec![Light {
            flux: COLD_FLUX,
            effective_temperature: COLD_STAR,
            metallicity: COLD_METALLICITY,
            equilibrium: COLD_EQUILIBRIUM,
            ozone: ozone_column(Bar(COLD_AIR.o2), COLD_STAR),
        }],
        air: COLD_AIR,
        sea: Sea::of(COLD_WATER),
        runaway: false,
        plates: false,
        heat_flux: COLD_HEAT,
        frozen_co2: Bar(0.0),
        ..earth()
    }
}

#[test]
#[ignore = "heavy: the cold methane world of #443 settled, about 13 s at opt-level 0"]
fn a_methane_greenhouse_cannot_warm_a_cold_world() {
    let cold = cold_methane_world();
    let c = settled(&cold, Numerics::DEFAULT);
    assert!(c.temperature.0 < COLD_BOUND.0, "{c:?}");
    assert_ne!(c.liquid, Some(Liquid::Water), "{c:?}");
    // Most of its methane condenses on the ground.
    assert!(c.air.ch4 < 0.5 * COLD_AIR.ch4, "{c:?}");
    assert!(c.condensate.ch4 > 0.0, "{c:?}");
}

#[test]
fn a_hot_locked_earth_has_lava() {
    let bare = ClimateInputs {
        air: Weights::default(),
        sea: Sea::of(Kilogram(0.0)),
        ..moved(&earth(), HOT_ORBIT)
    };
    let spinning = settled(&bare, Numerics::DEFAULT);
    assert_eq!(spinning.liquid, None, "{spinning:?}");
    assert!(
        (spinning.temperature.0 - HOT_ROCK.0).abs() <= HOT_WINDOW.0,
        "{spinning:?}"
    );
    let locked = ClimateInputs {
        locked: true,
        ..bare
    };
    let c = settled(&locked, Numerics::DEFAULT);
    assert_eq!(c.liquid, Some(Liquid::Lava), "{c:?}");
}

#[test]
fn a_triton_like_body_settles() {
    let c = settled(&triton_like(), Numerics::DEFAULT);
    assert!(c.converged, "{c:?}");
    let (low, high) = TRITON_RANGE;
    assert!(
        c.temperature.0 >= low.0 && c.temperature.0 <= high.0,
        "{c:?}"
    );
    assert!(c.condensate.n2 > 0.0, "{c:?}");
    assert!(c.emissivity.get() < 1.0, "{c:?}");
}

/// The moves of `inputs`'s temperature under the finer tolerances of
/// study 25 ("Solver constants"), and the check that doubling the caps
/// changes nothing; the climate settled with the solver's constants.
fn assert_converged(inputs: &ClimateInputs) -> Settle {
    let base = settled(inputs, Numerics::DEFAULT);
    assert!(base.converged && !base.cycles, "{base:?}");
    let d = Numerics::DEFAULT;
    let finer = Numerics {
        solver: science::balance::Solver {
            tolerance: Kelvin(TOLERANCE.0 * TENTH),
            ..d.solver
        },
        ..d
    };
    let t = settled(inputs, finer).temperature;
    assert!(
        (t.0 - base.temperature.0).abs() < TOLERANCE.0,
        "{t:?} {base:?}"
    );
    let albedo = Numerics {
        albedo_tolerance: FINER_ALBEDO,
        ..d
    };
    let t = settled(inputs, albedo).temperature;
    assert!(
        (t.0 - base.temperature.0).abs() < ALBEDO_TOLERANCE_K.0,
        "{t:?} {base:?}"
    );
    // The condensation's search at a tenth of its tolerance (#793).
    let condense = Numerics {
        condense_tolerance: Kelvin(CONDENSE_TOLERANCE.0 * TENTH),
        ..d
    };
    let t = settled(inputs, condense).temperature;
    assert!(
        (t.0 - base.temperature.0).abs() < TOLERANCE.0,
        "{t:?} {base:?}"
    );
    let doubled = Numerics {
        albedo_iterations: 2 * ALBEDO_ITERATIONS,
        condense_iterations: 2 * CONDENSE_ITERATIONS,
        ..d
    };
    assert_eq!(settled(inputs, doubled), base);
    base
}

#[test]
fn the_fixed_points_are_converged() {
    assert_converged(&imposed_mars());
    // The condensation loop of a Triton-like body runs and stops by its
    // tolerance, under its cap (study 25, "Solver constants").
    let triton = assert_converged(&triton_like());
    assert!(
        triton.iterations > 0 && triton.iterations < CONDENSE_ITERATIONS,
        "{triton:?}"
    );
}

/// Titan's fixed point settles by its tolerances, its condensation loop
/// running and stopping under its cap (study 25, "Solver constants").
/// One settle of Titan costs about 2 s at opt-level 0 since its column
/// condenses methane (#1434): the convergence of its constants, five
/// settles, is `titans_fixed_point_is_converged` in tier 3 (#1153).
#[test]
fn titans_fixed_point_settles() {
    let titan = settled(&titan(), Numerics::DEFAULT);
    assert!(titan.converged && !titan.cycles, "{titan:?}");
    assert!(
        titan.iterations > 0 && titan.iterations < CONDENSE_ITERATIONS,
        "{titan:?}"
    );
}

#[test]
#[ignore = "heavy: five settles of Titan, whose column condenses methane; about 10 s of CPU locally, past 20 s on CI's runners (#1153)"]
fn titans_fixed_point_is_converged() {
    // Titan's condensation search brackets its temperature (a methane
    // sea that freezes as the surface cools), so it holds
    // `CONDENSE_TOLERANCE` too (#793).
    let titan = assert_converged(&titan());
    assert!(titan.iterations < CONDENSE_ITERATIONS, "{titan:?}");
}

/// Source: the argon a Triton made into its air, 1.8 Pa, the upper end
/// of study 29b's 1.3 to 1.8 Pa ("Checks on the cold bodies"), in bar.
const TRITON_ARGON: Bar = Bar(1.8e-5);

/// Definition: the test's margin on the share of a Triton-like air its
/// argon may hold, 5 %, twice the 2.5 % that study 29b's check finds the
/// two frost fits allow at activity 1 (the margin study 29b proposed).
const TRITON_ARGON_SHARE: f64 = 0.05;

/// A Triton-like body keeps its argon as frost: the air holds argon's
/// frost pressure at the settled temperature (activity 1), a small share
/// of the N₂ air, and the rest lies on the ground (study 29b).
#[test]
fn a_triton_like_body_keeps_its_argon_as_frost() {
    let bare = triton_like();
    let inputs = ClimateInputs {
        air: Weights {
            ar: TRITON_ARGON.0,
            ..bare.air
        },
        ..bare
    };
    let c = settled(&inputs, Numerics::DEFAULT);
    assert!(c.converged, "{c:?}");
    let frost = science::volatiles::argon_frost_pressure(c.temperature)
        .expect("under argon's triple point")
        .0
        / science::constants::PASCALS_PER_BAR;
    let held = c.air.partial_pressures();
    assert!((held.ar / frost - 1.0).abs() < 1e-9, "{c:?} {frost:e}");
    assert!(c.condensate.ar > 0.0, "{c:?}");
    let share = held.ar / held.total();
    println!(
        "Triton-like: {:.3} K, {:.3e} bar of Ar by weight, {:.3e} bar of partial \
         pressure, {share:.4} of the moles",
        c.temperature.0, c.air.ar, held.ar
    );
    assert!(share < TRITON_ARGON_SHARE, "{share}");
}

/// The end at `albedo` of a synthetic climate: emissivity 1, its radiative
/// equilibrium falling as its albedo rises (`used`, any decreasing map),
/// its `push` and `temperature`.
fn synthetic_end(
    albedo: f64,
    push: &impl Fn(f64) -> f64,
    temperature: &impl Fn(f64) -> f64,
) -> End<()> {
    End {
        albedo,
        emissivity: 1.0,
        used: -albedo,
        push: push(albedo),
        temperature: temperature(albedo),
        climate: (),
    }
}

/// Drives a [`Bracket`] over a synthetic `push` of the albedo (a positive
/// push asks for a warmer, so darker, climate) from the ends at `a` and
/// `b`, as `settle` does once its push turned back: each step takes the
/// albedo it gives, until its push is under `settled` or the bracket
/// closes. The albedo reached, whether it closed, the temperature of its
/// end, and the steps.
fn drive(
    push: impl Fn(f64) -> f64,
    temperature: impl Fn(f64) -> f64,
    a: f64,
    b: f64,
    settled: f64,
) -> (f64, bool, f64, usize) {
    let mut bracket = Bracket::default();
    bracket.take(synthetic_end(a, &push, &temperature));
    bracket.take(synthetic_end(b, &push, &temperature));
    assert!(bracket.attracts(), "the ends push towards each other");
    for steps in 1..=ALBEDO_ITERATIONS {
        match bracket.next(ALBEDO_BRACKET).expect("both ends are known") {
            Next::Closed(cold) => return (cold.albedo, true, cold.temperature, steps),
            Next::Step { albedo, .. } => {
                let here = synthetic_end(albedo, &push, &temperature);
                if here.push.abs() < settled {
                    return (albedo, false, here.temperature, steps);
                }
                bracket.take(here);
            }
        }
    }
    panic!("the bracket neither settled nor closed");
}

#[test]
fn a_bracketed_push_with_a_root_settles_on_it() {
    // A smooth push with its zero at 0.29, darker below it and brighter
    // above, curved so that the line between the ends misses it and the
    // Illinois rule has to halve a weight.
    let root = 0.29;
    let push = |a: f64| (a - root) * (1.0 + 40.0 * (a - root).powi(2)) + 0.5 * (a - root).powi(2);
    // Settled under a push of 1e-4 (in albedo here): `settle`'s 0.1 K over
    // a push of about 100 K per unit of albedo, a hundred times the
    // bracket's width, so a smooth root settles before the bracket closes.
    let (albedo, closed, _, steps) = drive(push, |_| 280.0, 0.279, 0.296, 1e-4);
    assert!(
        !closed && (albedo - root).abs() < 1e-4,
        "{albedo} after {steps}"
    );
    assert!(steps < 20, "{steps} steps");
}

#[test]
fn a_bracketed_jump_closes_on_its_cold_side() {
    // #729's cycle: under 0.29 the climate is warm and derives a brighter
    // albedo (its push is negative), above it the CO₂ collapses and it
    // derives a darker one. No push is ever under the tolerance: the
    // bracket closes on the jump, at the collapsed (colder) end, in about
    // as many steps as a bisection.
    let jump = 0.29;
    let push = |a: f64| if a < jump { -0.02 } else { 0.01 };
    let temperature = |a: f64| if a < jump { 277.0 } else { 188.0 };
    let (albedo, closed, t, steps) = drive(push, temperature, 0.279, 0.296, 1e-12);
    assert!(closed, "{albedo} after {steps}");
    assert_eq!(t, 188.0);
    assert!(albedo >= jump && albedo - jump < ALBEDO_BRACKET, "{albedo}");
    assert!(steps <= 40, "{steps} steps");
}

#[test]
fn a_bracket_whose_ends_push_apart_is_not_kept() {
    // A bistable body's unstable state: darker than 0.29 it warms
    // further, brighter it cools further. Its ends push apart, so
    // `settle` drops the bracket and the plain step leaves the root.
    let push = |a: f64| 0.29 - a;
    let mut bracket = Bracket::default();
    bracket.take(synthetic_end(0.279, &push, &|_| 280.0));
    bracket.take(synthetic_end(0.296, &push, &|_| 280.0));
    assert!(bracket.closed_in() && !bracket.attracts());
}

/// Definition: a synthetic S curve, the push of a bistable body against
/// the radiative equilibrium it is solved under (K): stable roots at 50
/// and 70 K (the push falls through them), an unstable one at 60 K (it
/// rises through it), the shape study 38 measured on a nitrogen world
/// (`docs/science/nitrogen-phases.md`).
fn s_curve(x: f64) -> f64 {
    -(x - 50.0) * (x - 60.0) * (x - 70.0) / 100.0
}

#[test]
fn only_the_branches_of_an_s_curve_attract() {
    let d = ALBEDO_TOLERANCE_K.0;
    let at = |x: f64| Point { x, f: s_curve(x) };
    // `probe_root`'s verdict: the push one tolerance colder against the
    // push at the root.
    let verdict = |root: f64| attracting(at(root - d), at(root));
    assert!(verdict(50.0) && verdict(70.0));
    assert!(!verdict(60.0));
    // Off the root by less than the tolerance, the verdict holds: the
    // probe reads the slope, not the sign of the push.
    assert!(verdict(50.0 + 0.5 * d) && !verdict(60.0 + 0.5 * d));
    assert!(verdict(70.0 - 0.5 * d) && !verdict(60.0 - 0.5 * d));
    // A bracket over the whole curve attracts, so the Illinois rule may
    // stop on any of its three roots, the unstable one included: the
    // ends' condition does not see what lies between them.
    let mut bracket = Bracket::default();
    for x in [45.0, 75.0] {
        bracket.take(End {
            albedo: 0.0,
            emissivity: 1.0,
            used: x,
            push: s_curve(x),
            temperature: x,
            climate: (),
        });
    }
    assert!(bracket.attracts());
    // The colder probe of the unstable root pushes colder, towards the
    // stable branch on the cold side.
    assert!(s_curve(60.0 - d) < 0.0);
}

/// A constructed nitrogen world on the [`s_curve`] at emissivity 1, whose
/// temperature stays at 60 K whatever its albedo, as the melting frost
/// pins it (#534). Colder than 45 K it derives the pair that puts it on
/// the unstable root, 60 K, at emissivity 1: from a start at emissivity
/// 0.8, one full plain step moves the emissivity too and lands there
/// with the push falling from its last step.
struct MeltingFrost;

impl AlbedoMap for MeltingFrost {
    type Climate = Constructed;
    fn solve(&mut self, albedo: f64, emissivity: f64) -> Result<Constructed, InteriorError> {
        Ok(Constructed {
            x: radiative(albedo, emissivity),
            temperature: 60.0,
        })
    }
    fn temperature(climate: &Constructed) -> f64 {
        climate.temperature
    }
    fn regulated(_: &Constructed) -> bool {
        false
    }
    fn derived(&mut self, climate: &Constructed) -> (f64, f64) {
        let target = if climate.x < 45.0 {
            60.0
        } else {
            climate.x + s_curve(climate.x)
        };
        (1.0 - (target / CONSTRUCTED_LIGHT).powi(4), 1.0)
    }
    fn radiative(&mut self, albedo: f64, emissivity: f64) -> f64 {
        radiative(albedo, emissivity)
    }
}

#[test]
fn a_step_that_moves_the_emissivity_probes_its_root() {
    // #534: a plain step that moved the emissivity lands on the unstable
    // root with the push falling, the slope of two points on two
    // emissivity lines. The root is probed and the fixed point goes on
    // to the stable branch on the cold side, 50 K, not kept at 60 K.
    let start_emissivity = 0.8;
    let start = (
        1.0 - start_emissivity * (40.0 / CONSTRUCTED_LIGHT).powi(4),
        start_emissivity,
    );
    let full_step = Numerics {
        albedo_damping: 1.0,
        ..Numerics::DEFAULT
    };
    let fixed = albedo_fixed_point(&mut MeltingFrost, start, &full_step).expect("a finite climate");
    assert!(fixed.settled && !fixed.cycles, "{fixed:?}");
    assert!(
        (fixed.climate.x - 50.0).abs() < ALBEDO_TOLERANCE_K.0,
        "{fixed:?}"
    );
}

#[test]
fn the_probe_albedo_puts_the_radiative_equilibrium_where_asked() {
    // T ∝ (1 − A)^¼ at one emissivity.
    let (albedo, used) = (0.75, 55.0);
    for target in [54.9, 55.1] {
        let moved = albedo_for(albedo, used, target);
        let ratio = ((1.0 - moved) / (1.0 - albedo)).powf(0.25);
        assert!((used * ratio - target).abs() < 1e-12, "{moved}");
    }
}

/// Definition: the light of a constructed climate, the radiative
/// equilibrium of a black, unit-emissivity body, 300 K: its radiative
/// equilibrium under albedo `A` and emissivity `ε` is `300 (1 − A)^¼
/// ε^-¼`, as `settle` reads a body's.
const CONSTRUCTED_LIGHT: f64 = 300.0;

/// Definition: where a constructed climate jumps, K of radiative
/// equilibrium: 274.4, between the radiative equilibria of the two
/// albedos its branches derive (273.42 under 0.31, 275.38 under 0.29).
const JUMP_AT: f64 = 274.4;

/// Definition: the albedo the warm branch of a constructed climate
/// derives, 0.31, brighter than [`COLD_DERIVES`] by a swing of 0.02, as
/// on a methane Earth past its edge (#729: a warm climate at its maximum
/// greenhouse derives a Rayleigh albedo that collapses its CO₂).
const WARM_DERIVES: f64 = 0.31;

/// Definition: the albedo the collapsed branch of a constructed climate
/// derives, 0.29, darker than [`WARM_DERIVES`] by the swing of 0.02.
const COLD_DERIVES: f64 = 0.29;

/// Definition: the most albedo steps a climate with no fixed point takes
/// to stop, 40: from the swing of 0.02 to [`ALBEDO_BRACKET`] is about 15
/// halvings, and the Illinois rule may take two steps for one; a test
/// bound, the one the methane Earth's cycling test held before #749.
const CYCLING_STEPS: usize = 40;

/// A constructed climate: its radiative equilibrium `x` under the albedo
/// and emissivity it was solved under, and its surface temperature.
#[derive(Clone, Copy, Debug)]
struct Constructed {
    x: f64,
    temperature: f64,
}

/// A climate that jumps at [`JUMP_AT`]: above it warm (30 K of
/// greenhouse) and deriving [`WARM_DERIVES`], under it collapsed (60 K
/// colder than its radiative equilibrium) and deriving [`COLD_DERIVES`].
/// Each derives an albedo that puts it on the other side: it has no fixed
/// point.
struct Jump;

/// A smooth climate (30 K of greenhouse) whose derived albedo rises with
/// its temperature, 0.004 per K of radiative equilibrium about 0.30 at
/// [`JUMP_AT`]: a stable root.
struct Smooth;

fn radiative(albedo: f64, emissivity: f64) -> f64 {
    CONSTRUCTED_LIGHT * (1.0 - albedo).powf(0.25) / emissivity.powf(0.25)
}

impl AlbedoMap for Jump {
    type Climate = Constructed;
    fn solve(&mut self, albedo: f64, emissivity: f64) -> Result<Constructed, InteriorError> {
        let x = radiative(albedo, emissivity);
        let temperature = if x >= JUMP_AT { x + 30.0 } else { x - 60.0 };
        Ok(Constructed { x, temperature })
    }
    fn temperature(climate: &Constructed) -> f64 {
        climate.temperature
    }
    fn regulated(_: &Constructed) -> bool {
        false
    }
    fn derived(&mut self, climate: &Constructed) -> (f64, f64) {
        let albedo = if climate.x >= JUMP_AT {
            WARM_DERIVES
        } else {
            COLD_DERIVES
        };
        (albedo, 1.0)
    }
    fn radiative(&mut self, albedo: f64, emissivity: f64) -> f64 {
        radiative(albedo, emissivity)
    }
}

impl AlbedoMap for Smooth {
    type Climate = Constructed;
    fn solve(&mut self, albedo: f64, emissivity: f64) -> Result<Constructed, InteriorError> {
        let x = radiative(albedo, emissivity);
        Ok(Constructed {
            x,
            temperature: x + 30.0,
        })
    }
    fn temperature(climate: &Constructed) -> f64 {
        climate.temperature
    }
    fn regulated(_: &Constructed) -> bool {
        false
    }
    fn derived(&mut self, climate: &Constructed) -> (f64, f64) {
        (0.30 + 0.004 * (climate.x - JUMP_AT), 1.0)
    }
    fn radiative(&mut self, albedo: f64, emissivity: f64) -> f64 {
        radiative(albedo, emissivity)
    }
}

#[test]
fn a_climate_with_no_fixed_point_stops_on_its_cold_side() {
    // #729, rebuilt on a constructed climate (#767): started warm, the
    // climate derives a brighter albedo that collapses it, and the
    // collapsed one a darker albedo that warms it back. The plain step
    // swings across the jump, the bracket narrows on it, and the fixed
    // point stops there with the colder end, not converged.
    let fixed = albedo_fixed_point(&mut Jump, (COLD_DERIVES, 1.0), &Numerics::DEFAULT)
        .expect("a finite climate");
    println!(
        "albedo {:.8}, {:.3} K, {} steps",
        fixed.albedo, fixed.climate.temperature, fixed.steps
    );
    assert!(fixed.cycles && !fixed.settled, "{fixed:?}");
    assert!(fixed.climate.x < JUMP_AT, "the colder side: {fixed:?}");
    assert!(
        JUMP_AT - fixed.climate.x < 1e-3,
        "on the jump within the bracket: {fixed:?}"
    );
    assert!(fixed.steps <= CYCLING_STEPS, "{} steps", fixed.steps);
}

#[test]
fn a_climate_with_a_stable_root_settles_on_it() {
    // The same loop on a smooth climate: it settles, and its albedo is
    // the one it derives within the tolerance.
    let fixed = albedo_fixed_point(&mut Smooth, (COLD_DERIVES, 1.0), &Numerics::DEFAULT)
        .expect("a finite climate");
    assert!(fixed.settled && !fixed.cycles, "{fixed:?}");
    let derived = Smooth.derived(&fixed.climate).0;
    let off = radiative(derived, 1.0) - fixed.climate.x;
    assert!(off.abs() < ALBEDO_TOLERANCE_K.0, "{off} K: {fixed:?}");
}

/// A constructed climate whose derived albedo jumps up as its albedo
/// rises, as the ice share jumps up as a planet cools through a turning
/// point of its branch of edges (the plan of #796, "The fixed point at a
/// turning point"): the derived albedo is `warm + k (A − warm)` on the
/// warm side of the jump and `cold + k (A − cold)` on its cold side, one
/// slope `k` under 1, so that each side holds a stable root (`warm` and
/// `cold`). `below` and `above` are the derived albedos either side of the
/// jump, which set `k` and where it sits. 30 K of greenhouse, emissivity
/// 1, the light of [`CONSTRUCTED_LIGHT`].
#[derive(Clone, Copy, Debug)]
struct UpwardJump {
    warm: f64,
    cold: f64,
    below: f64,
    above: f64,
}

impl UpwardJump {
    /// The slope `k` of the derived albedo on each side.
    fn slope(&self) -> f64 {
        1.0 - (self.above - self.below) / (self.cold - self.warm)
    }

    /// The albedo at which the derived albedo jumps.
    fn at(&self) -> f64 {
        self.warm + (self.below - self.warm) / self.slope()
    }

    /// The albedo derived under `albedo`.
    fn derives(&self, albedo: f64) -> f64 {
        let root = if albedo < self.at() {
            self.warm
        } else {
            self.cold
        };
        root + self.slope() * (albedo - root)
    }

    /// The fixed point from `start`, settled, with no cycle, on the side
    /// of the jump it started on, at that side's root within the solver's
    /// tolerance: the albedo it derives puts the radiative equilibrium
    /// within [`ALBEDO_TOLERANCE_K`] of the one used. On the cusp's
    /// shallow side (`k` near 1) that tolerance spans some 0.008 of
    /// albedo about the root.
    fn assert_settles_on_its_side(&mut self, start: f64) {
        let fixed =
            albedo_fixed_point(self, (start, 1.0), &Numerics::DEFAULT).expect("a finite climate");
        println!(
            "{self:?} from {start}: albedo {:.5}, {} steps",
            fixed.albedo, fixed.steps
        );
        assert!(fixed.settled && !fixed.cycles, "{fixed:?}");
        let side = if start < self.at() {
            fixed.albedo < self.at()
        } else {
            fixed.albedo >= self.at()
        };
        assert!(side, "left its side of the jump: {fixed:?}");
        let off = radiative(self.derives(fixed.albedo), 1.0) - fixed.climate.x;
        assert!(off.abs() < ALBEDO_TOLERANCE_K.0, "{off} K: {fixed:?}");
    }

    /// The fixed point from each side, far from the jump and half-way to
    /// it.
    fn assert_both_sides(&mut self) {
        let at = self.at();
        for start in [
            self.warm - 0.1,
            0.5 * (self.warm + at),
            0.5 * (at + self.cold),
            self.cold + 0.1,
        ] {
            self.assert_settles_on_its_side(start);
        }
    }
}

impl AlbedoMap for UpwardJump {
    type Climate = Constructed;
    fn solve(&mut self, albedo: f64, emissivity: f64) -> Result<Constructed, InteriorError> {
        let x = radiative(albedo, emissivity);
        Ok(Constructed {
            x,
            temperature: x + 30.0,
        })
    }
    fn temperature(climate: &Constructed) -> f64 {
        climate.temperature
    }
    fn regulated(_: &Constructed) -> bool {
        false
    }
    fn derived(&mut self, climate: &Constructed) -> (f64, f64) {
        // The albedo used, from its radiative equilibrium at emissivity 1.
        let albedo = 1.0 - (climate.x / CONSTRUCTED_LIGHT).powi(4);
        (self.derives(albedo), 1.0)
    }
    fn radiative(&mut self, albedo: f64, emissivity: f64) -> f64 {
        radiative(albedo, emissivity)
    }
}

/// Definition: the large upward jump of the derived albedo, from 0.45 to
/// 0.62, with its roots at 0.40 (warm) and 0.64 (cold): the jump of the
/// ice share at the branch's minimum, from about 81 % to 100 % (the plan
/// of #796), a test input.
const MINIMUM_JUMP: UpwardJump = UpwardJump {
    warm: 0.40,
    cold: 0.64,
    below: 0.45,
    above: 0.62,
};

/// Definition: the small upward jump at the branch's maximum, about 1 %
/// of the ice share (the plan of #796, the cusp of the step albedo), as
/// an albedo: 1 % of the gap between Earth's co-albedos free of ice and
/// under ice, 0.720 − 0.473 (study 42, § 4), from 0.300; its roots at
/// 0.29 (warm) and 0.31 (cold), a test input.
const CUSP_JUMP: UpwardJump = UpwardJump {
    warm: 0.29,
    cold: 0.31,
    below: 0.300,
    above: 0.300 + 0.01 * (0.720 - 0.473),
};

#[test]
fn an_upward_jump_is_left_on_the_starting_side() {
    let mut map = MINIMUM_JUMP;
    assert!(map.slope() > 0.0 && map.slope() < 1.0, "{map:?}");
    map.assert_both_sides();
}

#[test]
fn the_cusp_jump_is_left_on_the_starting_side() {
    let mut map = CUSP_JUMP;
    assert!(map.slope() > 0.0 && map.slope() < 1.0, "{map:?}");
    map.assert_both_sides();
}

/// Definition: the fluxes of the sweep of Earth's body near its snowball
/// threshold, 0.86 to 0.92 S⊕ in steps of 0.005 (the plan of #796), as
/// thousandths, a test input.
const SNOWBALL_SWEEP: (u32, u32, u32) = (860, 920, 5);

/// Earth's body swept in flux across its snowball threshold. The
/// saddle-node it prints (the lowest flux that keeps a partial cap, its
/// mean and its share) is a printed record of the engine, with no source
/// to hold it to, so it is not asserted. What is asserted is physical:
/// every solve settles without cycling, and the planet is white at the
/// sweep's first flux and wears a cap by its last.
#[test]
#[ignore = "heavy: flux sweep, 13 solves of Earth's body, about 100 s at opt-level 0"]
fn earth_near_its_snowball_threshold() {
    // Earth's body of the profile's tests, its air held (no thermostat),
    // its flux scaled from the warm start: every solve settles, none
    // cycles. The saddle-node is printed, not asserted: the lowest flux
    // that keeps a partial cap, its mean and its share (0.870 S⊕,
    // 267.85 K and 44.0 % when the test was written, white at 0.865 S⊕).
    // The sweep holds it: white at its first flux, a cap at its last.
    let inputs = ClimateInputs {
        plates: false,
        ..super::body_tests::earth_inputs()
    };
    let (from, to, step) = SNOWBALL_SWEEP;
    let mut saddle = None;
    for thousandths in (from..=to).step_by(step as usize) {
        let flux = f64::from(thousandths) / 1000.0;
        let scaled = moved(&inputs, flux.powf(-0.5));
        let mut body = ClimateBody::new(&scaled, Numerics::DEFAULT);
        let start = warm_start(&mut body).unwrap();
        let c = settle(&mut body, start).expect("a finite climate");
        let extent = body.ice_extent(c.temperature, &c.air).sheets;
        println!(
            "{flux:.3} S⊕: {:.3} K, ice {:.4} {:?}, converged {}, cycles {}, {} steps",
            c.temperature.0,
            extent.share.get(),
            extent.edge,
            c.converged,
            c.cycles,
            c.steps
        );
        assert!(c.converged && !c.cycles, "{flux}: {c:?}");
        if saddle.is_none() && !matches!(extent.edge, Edge::Global) {
            saddle = Some((flux, c.temperature, extent.share));
        }
    }
    println!("the saddle-node: {saddle:?}");
    let (flux, _, _) = saddle.expect("a cap at the sweep's last flux");
    assert!(flux > f64::from(from) / 1000.0, "white at its first flux");
}

/// Definition: the CO₂ swapped into the frozen branch's air in the test
/// of its start, 1 bar, a test input (the plan of #796, Review Focus 5).
const SWAPPED_CO2: Bar = Bar(1.0);

#[test]
fn frozen_at_uses_the_swapped_air() {
    // The icy start reads the threshold of the air with the frozen
    // branch's CO₂ in it, not of the inventory air, under global ice, and
    // gives the body its own CO₂ back.
    let inputs = super::body_tests::earth_inputs();
    let mut body = ClimateBody::new(&inputs, Numerics::DEFAULT);
    let (start, (albedo, _)) = frozen_start(&mut body, SWAPPED_CO2).unwrap();
    assert_eq!(body.co2, None);
    let swapped = Weights {
        co2: SWAPPED_CO2.0,
        ..inputs.air
    };
    // A snowball is ice everywhere: the start's albedo is the one under
    // global ice, not the cap the branch's coldest end holds.
    assert_eq!(albedo, body.derived_albedo(start, &swapped, Ice::Full));
    // Its threshold read on the frozen branch, whose collapse sets the
    // slope's grid (#1299).
    body.co2 = Some(SWAPPED_CO2);
    let (own, settled) = body.threshold(&swapped, Turning::Covered).unwrap();
    body.co2 = None;
    let (inventory, _) = body.threshold(&inputs.air, Turning::Covered).unwrap();
    println!(
        "the icy start: {:.3} K; T_cov {:.3} K with 1 bar of CO₂, {:.3} K on the inventory air",
        start.0, own.0, inventory.0
    );
    assert!(settled);
    assert_eq!(start, own);
    assert!(
        (own.0 - inventory.0).abs() > ALBEDO_TOLERANCE_K.0,
        "{own:?} {inventory:?}"
    );
}

/// Definition: a runaway's air for the second law's wiring test, 10 bar
/// of steam and 10 of CO₂ in weights, a thin test input whose one
/// balance costs a fraction of a second.
const STEAM_AIR: Weights = Weights {
    n2: 0.0,
    co2: 10.0,
    h2o: 10.0,
    ch4: 0.0,
    nh3: 0.0,
    so2: 0.0,
    o2: 0.0,
    ar: 0.0,
};

/// Definition: the equilibrium temperature, K, of the light
/// [`STEAM_AIR`] absorbs in the wiring test: its column balances above
/// [`COOL_STAR`] under a Sun-like star (at 3834 K) while its grey body
/// stays under it (a test input).
const SCORCHING_LIGHT_K: f64 = 2300.0;

/// Definition: a cool star's effective temperature, K, a test input.
const COOL_STAR: Kelvin = Kelvin(3000.0);

// The grey body of the light lies under the ceiling: the cap, not a
// lower bound, sets the surface of the wiring test.
const _: () = assert!(SCORCHING_LIGHT_K < COOL_STAR.0);

#[test]
fn a_runaway_is_never_hotter_than_its_star() {
    // The wiring of the second law (`science::balance::second_law_ceiling`,
    // study 41): the star's effective temperature reaches the balance of
    // a dry runaway through `ClimateInputs::ceiling`. One balance under a
    // fixed light, no fixed point of the albedo: from a 3000 K star the
    // surface stops exactly at 3000 K, which no root found by the search
    // lands on (under a Sun-like star the same balance settles at
    // 3834 K, measured when the test was written; it is not solved here
    // to keep the test cheap).
    let mut inputs = ClimateInputs {
        air: STEAM_AIR,
        runaway: true,
        sea: Sea::of(Kilogram(0.0)),
        ..earth()
    };
    for light in &mut inputs.sources {
        light.effective_temperature = COOL_STAR;
    }
    let light = WattPerSquareMetre(STEFAN_BOLTZMANN * SCORCHING_LIGHT_K.powi(4));
    let black = Fraction::new(1.0).expect("one is a fraction");
    let mut body = ClimateBody::new(&inputs, Numerics::DEFAULT);
    let (_, capped, _) = climate_of(&mut body, light, &STEAM_AIR, black);
    assert_eq!(capped, COOL_STAR);
}

/// A condensing pass's bracketed solve converges when its bracket has
/// closed within the numerics' `condense_tolerance`, as `under_light`
/// documents, even where the excess at the end `regula_falsi` returns
/// lies just over the solver's tolerance: the excess `x − T(x)` of a
/// nitrogen world near its frost rises about 1.8 times as fast as `x`
/// (a constructed bracket in the shape #989's probe found on Titan's
/// sweep, −0.01287 to +0.01014 over 58.55707 to 58.56994 K: its upper
/// excess just over the solver's 0.01 K).
#[test]
fn a_closed_bracket_converges_whatever_its_upper_excess() {
    let solver = Numerics::DEFAULT.solver;
    let tolerance = Numerics::DEFAULT.condense_tolerance.0;
    let (low, high) = (
        Point {
            x: 58.55707,
            f: -0.01287,
        },
        Point {
            x: 58.56994,
            f: 0.01014,
        },
    );
    let slope = (high.f - low.f) / (high.x - low.x);
    let excess = |x: f64| low.f + slope * (x - low.x);
    let root = regula_falsi(excess, low, high, tolerance, solver.iterations);
    let over = excess(root.x);
    assert!(over > solver.tolerance.0, "{root:?}: {over}");
    assert!(bracket_settles(
        root,
        solver.iterations,
        over,
        solver.tolerance.0
    ));
    // A search that ran out of evaluations, its excess over the
    // tolerance, did not settle.
    let capped = Root {
        x: high.x,
        iterations: solver.iterations,
    };
    assert!(!bracket_settles(
        capped,
        solver.iterations,
        high.f,
        solver.tolerance.0
    ));
}

/// `science`'s `iterations_is_converged` checks the step cap on its own
/// copy of the solver's settings (it cannot read `system`'s): this holds
/// the two equal, so a change here fails until that test is moved too.
#[test]
fn the_solver_is_the_one_science_checks() {
    assert_eq!(
        super::SOLVER,
        science::balance::Solver {
            tolerance: science::units::Kelvin(0.01),
            iterations: 60,
        }
    );
}

/// A surface temperature that is not finite, or not above 0 K, stops the
/// solver with its code; one above 0 K passes (#1247).
#[test]
fn a_temperature_not_finite_or_not_above_zero_is_refused() {
    for t in [f64::NAN, f64::INFINITY, 0.0, -5.0] {
        let error = checked_temperature(Kelvin(t)).unwrap_err();
        assert_eq!(
            error.to_string(),
            format!("system.climate.out-of-range: quantity=surface-temperature, value={t}")
        );
    }
    assert_eq!(checked_temperature(Kelvin(288.0)), Ok(Kelvin(288.0)));
}

/// A vapour, a plateau or a coefficient that is not finite is refused
/// under its own name; any finite one, zero or negative, passes (#1247).
#[test]
fn a_value_not_finite_is_refused_under_its_name() {
    for value in [f64::NAN, f64::NEG_INFINITY] {
        assert_eq!(
            finite("vapour", value).unwrap_err().to_string(),
            format!("system.climate.out-of-range: quantity=vapour, value={value}")
        );
    }
    assert_eq!(finite("vapour", 0.0), Ok(0.0));
    assert_eq!(finite("plateau", -1.0), Ok(-1.0));
}

/// A pass under an infinite light ends with the solver's error rather
/// than an infinite climate (#1247). A NaN light reads as none in the
/// balance (`surface_temperature`), so it gives a finite pass.
#[test]
fn a_pass_under_an_infinite_light_is_refused() {
    let inputs = mars();
    let mut body = ClimateBody::new(&inputs, Numerics::DEFAULT);
    let error = under_light(
        &mut body,
        WattPerSquareMetre(f64::INFINITY),
        Fraction::new(1.0).unwrap(),
    )
    .unwrap_err();
    assert!(
        matches!(error, InteriorError::ClimateOutOfRange { .. }),
        "{error}"
    );
}

/// A NaN diffusion (a NaN rotation period) leaves the profile's band
/// temperatures NaN: the settled state refuses its annual balance rather
/// than hand them to the timeline (#1247, measured on #1185).
#[test]
fn a_nan_annual_balance_is_refused() {
    let mut inputs = earth();
    inputs.rotation_period = science::units::Second(f64::NAN);
    let mut body = ClimateBody::new(&inputs, Numerics::DEFAULT);
    // From a fixed start: the warm start's own threshold search refuses
    // the NaN gap first (`threshold_root`).
    let start = (Fraction::new(0.3).unwrap(), Fraction::new(1.0).unwrap());
    let error = settle(&mut body, start).unwrap_err();
    assert!(
        error
            .to_string()
            .starts_with("system.climate.out-of-range: quantity=annual-balance"),
        "{error}"
    );
}

/// A map whose solve fails stops the albedo's fixed point with that
/// error.
#[test]
fn the_fixed_point_returns_the_error_of_a_solve() {
    struct Failing;
    impl AlbedoMap for Failing {
        type Climate = Constructed;
        fn solve(&mut self, _: f64, _: f64) -> Result<Constructed, InteriorError> {
            Err(InteriorError::ClimateOutOfRange {
                quantity: "surface-temperature",
                value: -1.0,
            })
        }
        fn temperature(climate: &Constructed) -> f64 {
            climate.temperature
        }
        fn regulated(_: &Constructed) -> bool {
            false
        }
        fn derived(&mut self, _: &Constructed) -> (f64, f64) {
            (COLD_DERIVES, 1.0)
        }
        fn radiative(&mut self, albedo: f64, emissivity: f64) -> f64 {
            radiative(albedo, emissivity)
        }
    }
    let error =
        albedo_fixed_point(&mut Failing, (COLD_DERIVES, 1.0), &Numerics::DEFAULT).unwrap_err();
    assert_eq!(
        error,
        InteriorError::ClimateOutOfRange {
            quantity: "surface-temperature",
            value: -1.0
        }
    );
}

/// A runaway whose moist plateau is NaN is refused under its name before
/// the runaway albedo reads it (#1247). No input found makes the plateau
/// NaN (its column absorbs a NaN air): it is set on the body.
#[test]
fn a_nan_plateau_is_refused() {
    let mut inputs = earth();
    inputs.runaway = true;
    inputs.air.h2o = 1.0;
    let mut body = ClimateBody::new(&inputs, Numerics::DEFAULT);
    body.plateau = Some(WattPerSquareMetre(f64::NAN));
    let error = body
        .runaway_albedo(Fraction::new(0.3).unwrap())
        .unwrap_err();
    assert_eq!(
        error.to_string(),
        "system.climate.out-of-range: quantity=plateau, value=NaN"
    );
}

/// Under a stratosphere far hotter than any surface its light can hold,
/// the column sends out more than the surface absorbs at the grey body:
/// the grey body is no balance, and the pass is not converged rather
/// than settled on it (#850, Wiki study 82). Mars takes
/// the dry balance, Earth the wet one; with no upper profile both
/// converge.
#[test]
fn a_pass_under_a_hotter_stratosphere_than_its_ground_is_not_converged() {
    for (name, inputs, light) in [("Mars", mars(), 100.0), ("Earth", earth(), 240.0)] {
        let black = Fraction::new(1.0).unwrap();
        let mut body = ClimateBody::new(&inputs, Numerics::DEFAULT);
        let free = under_light(&mut body, WattPerSquareMetre(light), black).unwrap();
        assert!(free.converged, "{name}: {free:?}");
        let ground = inputs.air.total();
        let hot = UpperProfile::new(
            vec![ground, ground / 10.0, ground / 100.0],
            vec![free.temperature.0, 1000.0, 1000.0],
            vec![free.temperature.0; 3],
        );
        body.set_upper(Some(hot.expect("a falling profile")));
        let pass = under_light(&mut body, WattPerSquareMetre(light), black).unwrap();
        assert!(!pass.converged, "{name}: {pass:?}");
        assert!(body.unbalanced, "{name}");
        // The verdict is the last climate's: under the skin again, the
        // pass converges.
        body.set_upper(None);
        let again = under_light(&mut body, WattPerSquareMetre(light), black).unwrap();
        assert!(again.converged && !body.unbalanced, "{name}: {again:?}");
    }
}

/// Definition: a test input, 0.01 bar of CO₂ in a Titan's air, far above
/// CO₂'s frost pressure at Titan's surface (some 94 K).
const TITAN_CO2_BAR: f64 = 0.01;

/// Definition: a test input, the light a black body at 94 K emits, about
/// Titan's surface temperature, so that the balance is a cold one.
const TITAN_LIGHT_K: f64 = 94.0;

/// A dry body whose inventory CO₂ its surface cannot keep frosts the
/// excess out to its saturation (von Paris et al. 2013, A&A 549, A94,
/// §2.2 eq. 5; Wiki study 85, #1368). One balance under a fixed light,
/// no fixed point of the albedo, to keep the test cheap.
#[test]
fn a_dry_body_frosts_out_the_co2_its_surface_cannot_keep() {
    let mut inputs = titan();
    inputs.air = super::wet_tests::with_partial(
        inputs.air,
        |w, v| w.co2 = v,
        science::radiation::gases::CO2_MOLAR_MASS,
        TITAN_CO2_BAR,
    );
    let light = WattPerSquareMetre(STEFAN_BOLTZMANN * TITAN_LIGHT_K.powi(4));
    let black = Fraction::new(1.0).expect("one is a fraction");
    let mut body = ClimateBody::new(&inputs, Numerics::DEFAULT);
    let (air, t, _) = climate_of(&mut body, light, &inputs.air, black);
    let held = air.partial_pressures().co2;
    let saturation =
        science::volatiles::co2_saturation_pressure(t).0 / science::constants::PASCALS_PER_BAR;
    assert!(
        held < TITAN_CO2_BAR && held <= saturation * (1.0 + super::COLLAPSE_TOLERANCE),
        "{held} bar against {saturation} bar at {t:?}"
    );
}

/// The check of each pass refuses an air holding more CO₂ than its
/// surface keeps (von Paris et al. 2013's rule; Wiki study 85, #1368):
/// Titan's air with [`TITAN_CO2_BAR`] at [`TITAN_LIGHT_K`], far above
/// CO₂'s frost pressure there, is refused, unless its climate is
/// regulated (judged at the thermostat's 288 K, where a surface keeps
/// some 50 bar) or its collapse ran out of steps.
#[test]
fn an_air_over_what_its_surface_keeps_is_refused() {
    let mut inputs = titan();
    inputs.air = super::wet_tests::with_partial(
        inputs.air,
        |w, v| w.co2 = v,
        science::radiation::gases::CO2_MOLAR_MASS,
        TITAN_CO2_BAR,
    );
    let mut body = ClimateBody::new(&inputs, Numerics::DEFAULT);
    let cold = (inputs.air, Kelvin(TITAN_LIGHT_K), false);
    let error = co2_kept_by(&body, &cold, None).unwrap_err();
    assert!(
        error
            .to_string()
            .starts_with("system.climate.out-of-range: quantity=co2-saturation"),
        "{error}"
    );
    assert!(co2_kept_by(&body, &(cold.0, cold.1, true), None).is_ok());
    body.collapse_capped = true;
    assert!(co2_kept_by(&body, &cold, None).is_ok());
}
