//! Tier 1: the energy-limited escape of an envelope, ported from
//! `legacy-final:crates/mapgen/src/planet/escape.rs` (its tests) on the
//! fixtures of `planet/tests.rs`.

use super::codes;
use super::draws::Drawn;
use super::enveloped::Body;
use super::escape::{Escaped, escaped};
use super::interior::interior;
use super::tests::{
    EARTH_CORE_MASS_FRACTION, EARTH_WATER_FRACTION, JUPITER, cites_combined, derived_from,
    jupiter_at, leaf, trial, with_fluence,
};
use crate::Trial;
use science::escape::{MIN_ENVELOPE, RUNAWAY_DENSITY};
use science::giants::GAS_GIANT_MIN_MASS;
use science::units::{EarthMass, Gyr, Kilogram};
use timeline::{Code, Trace};

/// Source: the mini-Neptune of the legacy tests, 5 M_E with 1 % of its
/// mass in hydrogen and helium, the smallest envelope of Owen & Wu 2017's
/// sample (`X_min = 0.01`, section 3.3).
const MINI_NEPTUNE: (f64, f64) = (5.0, 0.01);

/// Definition: the close orbit of the legacy tests, 0.05 au, 400 times
/// Earth's flux and XUV fluence around the trial's Sun-like source.
const CLOSE_AU: f64 = 0.05;

/// Definition: the temperate orbit of the legacy tests, 0.5 au.
const TEMPERATE_AU: f64 = 0.5;

/// Source: the radius valley of Fulton et al. 2017 (AJ 154, 109), centred
/// near 1.75 R_E: a stripped core lies below it, the legacy test's 1.8 R_E.
const VALLEY_RADIUS: f64 = 1.8;

/// Definition: a numerical tolerance on a mass computed two ways, relative.
const ROUNDING: f64 = 1e-12;

/// A dry planet of `mass` M_E at `au` with the envelope fraction
/// `envelope` (with Earth's core and water fractions), and its formed body.
fn formed(trace: &mut Trace, mass: f64, au: f64, envelope: f64) -> (Trial, Drawn, Body) {
    let t = trial(trace, 1, mass, au, 0.0);
    let drawn = Drawn::fixed(
        &t,
        trace,
        EARTH_CORE_MASS_FRACTION,
        EARTH_WATER_FRACTION,
        0.0,
        None,
        envelope,
        None,
        None,
    );
    let body = interior(&t, &drawn, trace).unwrap();
    (t, drawn, body)
}

/// The envelope mass of an escaped planet over the one it formed with.
fn kept_share(before: (&Trial, &Drawn), after: &Escaped) -> f64 {
    let formed = before.0.mass.value().0 * before.1.envelope_fraction.value().get();
    after.trial.mass.value().0 * after.drawn.envelope_fraction.value().get() / formed
}

#[test]
fn a_close_mini_neptune_is_stripped_to_its_core() {
    let mut trace = Trace::new();
    let (mass, envelope) = MINI_NEPTUNE;
    let (t, drawn, body) = formed(&mut trace, mass, CLOSE_AU, envelope);
    let left = escaped(&t, &drawn, body, &mut trace).unwrap();
    assert_eq!(left.drawn.envelope_fraction.value().get(), 0.0);
    let radius = left.body.bulk().radius.value().0;
    assert!(radius < VALLEY_RADIUS, "{radius}");
}

// Review Focus 1: the stripped planet is a rocky body of `M - f M`, its
// bulk water kept, and the trace says the loss stripped it.
#[test]
fn a_stripped_mini_neptune_is_rebuilt_rocky() {
    let mut trace = Trace::new();
    let (mass, envelope) = MINI_NEPTUNE;
    let (t, drawn, body) = formed(&mut trace, mass, CLOSE_AU, envelope);
    let enveloped_radius = body.bulk().radius.node();
    let left = escaped(&t, &drawn, body, &mut trace).unwrap();
    assert!(matches!(left.body, Body::Rocky(_)), "{:?}", left.body);
    // The radius with the envelope and the kept one have their own codes
    // (#1049), so `--explain` tells them apart.
    assert_eq!(
        trace.node(enveloped_radius).unwrap().code,
        Code::of(codes::RADIUS_WITH_ENVELOPE)
    );
    assert_eq!(
        trace.node(left.body.bulk().radius.node()).unwrap().code,
        Code::of(codes::RADIUS)
    );
    let core = mass * (1.0 - envelope);
    let kept = left.trial.mass.value().0;
    assert!(
        (kept / core - 1.0).abs() < ROUNDING,
        "{kept} against {core}"
    );
    assert_eq!(left.body.bulk().mass, left.trial.mass);
    assert_eq!(left.drawn.water_fraction, drawn.water_fraction);
    let lost = left.lost.expect("an envelope was lost");
    let fraction = left.drawn.envelope_fraction.node();
    assert_eq!(
        trace.node(fraction).unwrap().code,
        Code::of(codes::ENVELOPE_KEPT_FRACTION)
    );
    assert!(derived_from(&trace, fraction).contains(&lost.node()));
    let mass_node = left.trial.mass.node();
    assert_eq!(
        trace.node(mass_node).unwrap().code,
        Code::of(codes::MASS_KEPT)
    );
    let from = derived_from(&trace, mass_node);
    assert!(from.contains(&t.mass.node()) && from.contains(&lost.node()));
    assert_eq!(
        trace.node(lost.node()).unwrap().code,
        Code::of(codes::ENVELOPE_LOST)
    );
    let from = derived_from(&trace, lost.node());
    assert!(cites_combined(
        &trace,
        &from,
        codes::XUV_FLUENCE,
        t.sources.primary().xuv.fluence.node(),
    ));
}

// Review Focus 4: a giant's envelope is a deep well; its kept fraction is
// `1 - Mz / M'`, from the drawn heavy mass.
#[test]
fn a_close_giant_keeps_its_envelope() {
    let mut trace = Trace::new();
    let (t, drawn) = jupiter_at(&mut trace, CLOSE_AU);
    let body = interior(&t, &drawn, &mut trace).unwrap();
    let left = escaped(&t, &drawn, body, &mut trace).unwrap();
    let kept = kept_share((&t, &drawn), &left);
    assert!(kept >= 0.99, "{kept}");
    assert!(matches!(left.body, Body::Giant(_)), "{:?}", left.body);
    let heavy = drawn.heavy_mass.unwrap();
    let fraction = left.drawn.envelope_fraction;
    let expected = 1.0 - heavy.value().0 / left.trial.mass.value().0;
    assert!((fraction.value().get() / expected - 1.0).abs() < ROUNDING);
    let from = derived_from(&trace, fraction.node());
    assert!(from.contains(&heavy.node()) && from.contains(&left.trial.mass.node()));
}

#[test]
fn a_temperate_mini_neptune_keeps_half() {
    let mut trace = Trace::new();
    let (mass, envelope) = MINI_NEPTUNE;
    let (t, drawn, body) = formed(&mut trace, mass, TEMPERATE_AU, envelope);
    let left = escaped(&t, &drawn, body, &mut trace).unwrap();
    let kept = kept_share((&t, &drawn), &left);
    assert!(kept >= 0.5, "{kept}");
}

/// The loss of a mini-Neptune that keeps part of its envelope is Owen &
/// Wu 2017's eq. 19 divided by Erkaev et al. 2007's eq. 11, `K = (ξ −
/// 1)² (2ξ + 1) / (2ξ³)` at `ξ = a (M / 3 M⋆)^(1/3) / R` (their eq. 5),
/// worked here from the trial; `K` is recorded and derives from the
/// semi-major axis and the host star's mass.
#[test]
fn the_loss_is_divided_by_the_roche_factor() {
    use science::constants::GRAVITATIONAL_CONSTANT;
    use science::escape::EFFICIENCY;
    use science::units::{JoulePerSquareMetre, Metre};
    let mut trace = Trace::new();
    let (mass, envelope) = MINI_NEPTUNE;
    let (t, drawn, body) = formed(&mut trace, mass, TEMPERATE_AU, envelope);
    let radius = Metre::from(*body.bulk().radius.value()).0;
    let left = escaped(&t, &drawn, body, &mut trace).unwrap();
    let lost = left.lost.expect("an envelope was lost");
    let m = Kilogram::from(*t.mass.value()).0;
    let a = Metre::from(*t.orbit.semi_major_axis.value()).0;
    let host = Kilogram::from(*t.sources.primary().mass.value()).0;
    let xi = a * (m / (3.0 * host)).cbrt() / radius;
    let k = (xi - 1.0).powi(2) * (2.0 * xi + 1.0) / (2.0 * xi.powi(3));
    let JoulePerSquareMetre(fluence) = *t.sources.primary().xuv.fluence.value();
    let by_hand = EFFICIENCY * std::f64::consts::PI * radius.powi(3) * fluence
        / (GRAVITATIONAL_CONSTANT * m * k);
    assert!(by_hand < envelope * m, "the envelope caps {by_hand}");
    assert!(
        (lost.value().0 / by_hand - 1.0).abs() < ROUNDING,
        "{:?} against {by_hand}",
        lost.value()
    );
    let factor = derived_from(&trace, lost.node())
        .into_iter()
        .find(|&n| trace.node(n).unwrap().code == Code::of(codes::ENVELOPE_ROCHE_FACTOR))
        .expect("the loss derives from the Roche factor");
    let from = derived_from(&trace, factor);
    assert!(from.contains(&t.orbit.semi_major_axis.node()));
    assert!(from.contains(&t.sources.primary().mass.node()));
}

/// Erkaev et al. 2007, § 1: above its Roche lobe a planet's gas "is not
/// bound to its planet by gravitational forces and can freely escape". A
/// mini-Neptune at 0.005 au round a Sun fills its lobe (`ξ < 1`) and
/// loses its whole envelope under a millionth of Earth's XUV fluence,
/// which far out would take next to nothing.
#[test]
fn a_planet_filling_its_roche_lobe_loses_its_envelope() {
    let mut trace = Trace::new();
    let (mass, envelope) = MINI_NEPTUNE;
    let faint = 1.0e-6 * science::xuv::EARTH_XUV_FLUENCE.0;
    for (au, stripped) in [(0.005, true), (TEMPERATE_AU, false)] {
        let (t, drawn, body) = formed(&mut trace, mass, au, envelope);
        let t = with_fluence(&mut trace, &t, faint);
        let left = escaped(&t, &drawn, body, &mut trace).unwrap();
        let fraction = left.drawn.envelope_fraction.value().get();
        assert_eq!(fraction == 0.0, stripped, "{au} au: {fraction}");
    }
}

#[test]
fn a_rocky_planet_is_untouched() {
    let mut trace = Trace::new();
    // Earth at 1 au, and at 0.05 au: 400 times the fluence.
    for au in [1.0, CLOSE_AU] {
        let (t, drawn, body) = formed(&mut trace, 1.0, au, 0.0);
        let nodes = trace.len();
        let left = escaped(&t, &drawn, body.clone(), &mut trace).unwrap();
        assert_eq!(left.body, body);
        assert_eq!(left.trial, t);
        assert_eq!(left.drawn, drawn);
        assert_eq!(left.lost, None);
        assert_eq!(trace.len(), nodes, "{au} au");
    }
}

#[test]
fn the_loss_never_exceeds_the_envelope() {
    let mut trace = Trace::new();
    // Legacy's cases: a thin, the reference, a thick envelope and a giant;
    // the fluence from none to 1e6 times Earth's at 0.05 au.
    for (mass, envelope) in [(2.0, 0.005), (5.0, 0.01), (10.0, 0.2), (300.0, 0.9)] {
        let t = trial(&mut trace, 1, mass, CLOSE_AU, 0.0);
        let heavy = (mass >= GAS_GIANT_MIN_MASS.0).then_some(EarthMass(mass * (1.0 - envelope)));
        let drawn = Drawn::fixed(
            &t,
            &mut trace,
            EARTH_CORE_MASS_FRACTION,
            EARTH_WATER_FRACTION,
            0.0,
            None,
            envelope,
            heavy,
            None,
        );
        let body = interior(&t, &drawn, &mut trace).unwrap();
        let earth = science::xuv::EARTH_XUV_FLUENCE.0;
        let core = mass * (1.0 - envelope);
        for times in [0.0, 1.0, 1.0e2, 1.0e4, 1.0e6] {
            let exposed = with_fluence(&mut trace, &t, times * earth);
            let left = escaped(&exposed, &drawn, body.clone(), &mut trace).unwrap();
            let fraction = left.drawn.envelope_fraction.value().get();
            assert!(
                (0.0..=envelope).contains(&fraction),
                "{mass} {times}: {fraction}"
            );
            let kept = left.trial.mass.value().0;
            assert!(kept >= core * (1.0 - ROUNDING), "{mass} {times}: {kept}");
            assert!(kept <= mass * (1.0 + ROUNDING), "{mass} {times}: {kept}");
            assert!(fraction == 0.0 || fraction >= MIN_ENVELOPE, "{fraction}");
            assert_eq!(left.lost.is_none(), times == 0.0, "{mass} {times}");
        }
    }
}

/// Definition: an envelope of 0.05 % of the mass, half of `MIN_ENVELOPE`
/// (a test choice).
const WISP: f64 = 5e-4;

// Legacy `envelope_after_escape` applies the floor whatever the loss: a
// drawn envelope under `MIN_ENVELOPE` is gone even without XUV light, and
// the floor, not the escape, is its cause.
#[test]
fn a_wisp_of_envelope_is_dropped_without_xuv() {
    let mut trace = Trace::new();
    let (mass, _) = MINI_NEPTUNE;
    let (t, drawn, body) = formed(&mut trace, mass, TEMPERATE_AU, WISP);
    let dark = with_fluence(&mut trace, &t, 0.0);
    let left = escaped(&dark, &drawn, body, &mut trace).unwrap();
    assert!(matches!(left.body, Body::Rocky(_)), "{:?}", left.body);
    assert_eq!(left.lost, None);
    let fraction = left.drawn.envelope_fraction;
    assert_eq!(fraction.value().get(), 0.0);
    assert_eq!(
        trace.node(fraction.node()).unwrap().code,
        Code::of(codes::ENVELOPE_KEPT_FRACTION)
    );
    assert!(derived_from(&trace, fraction.node()).contains(&drawn.envelope_fraction.node()));
    let kept = left.trial.mass.value().0;
    let core = mass * (1.0 - WISP);
    assert!(
        (kept / core - 1.0).abs() < ROUNDING,
        "{kept} against {core}"
    );
    let from = derived_from(&trace, left.trial.mass.node());
    assert!(from.contains(&dark.mass.node()) && from.contains(&drawn.envelope_fraction.node()));
}

/// Source: issue #1045, the giant of seed 11's asked hot Neptune system
/// once escaped (traced on main 2face021),
/// 18.33 M⊕ with 8.59 M⊕ of heavy elements, its envelope `1 - Mz/M`.
const ESCAPED_GIANT: (f64, f64) = (18.33, 8.59);

/// Source: issue #1045, seed 7's asked hot Neptune as drawn (traced on
/// main 2face021),
/// 22.03 M⊕ with 6.22 M⊕ of heavy elements.
pub(super) const PUFFY_GIANT: (f64, f64) = (22.03, 6.22);

/// Definition: an orbit of 0.026 au, `1 / 0.026²` ≈ 1 480 times Earth's
/// flux, near the 1 472 F⊕ seed 7's hot Neptune receives (issue #1045).
const HOT_NEPTUNE_AU: f64 = 0.026;

/// Definition: an orbit of 0.07 au, about 200 times Earth's flux, inside
/// the orbits of Thorngren et al. 2023 (0.03 to 0.1 au).
pub(super) const RUNAWAY_AU: f64 = 0.07;

/// Definition: an orbit of 0.2 au, 25 times Earth's flux, beyond the
/// orbits of Thorngren et al. 2023 (`science::escape::RUNAWAY_MIN_FLUX`).
const BEYOND_RUNAWAY_AU: f64 = 0.2;

/// Definition: a young age, 0.5 Gyr, at which [`PUFFY_GIANT`] is read in
/// the Fortney et al. 2007 tables well under 0.1 g/cm³ (about 0.07), while
/// the escape alone leaves it most of its envelope.
pub(super) const YOUNG_GYR: f64 = 0.5;

/// A giant of `(mass, heavy)` M⊕ at `au`, aged `age` Gyr.
pub(super) fn giant_at(
    trace: &mut Trace,
    (mass, heavy): (f64, f64),
    au: f64,
    age: f64,
) -> (Trial, Drawn) {
    let mut t = trial(trace, 1, mass, au, 0.0);
    t.age = leaf(trace, "test.age", Gyr(age));
    let drawn = Drawn::fixed(
        &t,
        trace,
        EARTH_CORE_MASS_FRACTION,
        EARTH_WATER_FRACTION,
        0.0,
        None,
        1.0 - heavy / mass,
        Some(EarthMass(heavy)),
        None,
    );
    (t, drawn)
}

// Issue #1045: a giant that the escape brings under 30 M⊕ keeps its
// structure, read in the giant tables, not the mini-Neptune's.
#[test]
fn a_giant_under_the_giant_mass_stays_a_giant() {
    let mut trace = Trace::new();
    let (_, _, age, _) = JUPITER;
    let (t, drawn) = giant_at(&mut trace, ESCAPED_GIANT, HOT_NEPTUNE_AU, age);
    assert!(t.mass.value().0 < GAS_GIANT_MIN_MASS.0);
    let body = interior(&t, &drawn, &mut trace).unwrap();
    assert!(matches!(body, Body::Giant(_)), "{body:?}");
}

// Issue #1045: a close giant puffier than 0.1 g/cm³ once escaped runs
// away to its core (Thorngren et al. 2023), though the escape alone would
// leave it most of its envelope.
#[test]
fn a_puffy_close_giant_runs_away_to_its_core() {
    let mut trace = Trace::new();
    let (t, drawn) = giant_at(&mut trace, PUFFY_GIANT, RUNAWAY_AU, YOUNG_GYR);
    let body = interior(&t, &drawn, &mut trace).unwrap();
    // The fixture: puffier than the edge before any loss, and the escape
    // alone takes under half the envelope.
    assert!(body.bulk().mean_density.value().0 < RUNAWAY_DENSITY.0);
    let left = escaped(&t, &drawn, body, &mut trace).unwrap();
    let envelope = Kilogram::from(*t.mass.value()).0 * drawn.envelope_fraction.value().get();
    assert!(left.lost.unwrap().value().0 < 0.5 * envelope);
    assert_eq!(left.drawn.envelope_fraction.value().get(), 0.0);
    let heavy = drawn.heavy_mass.unwrap().value().0;
    assert!((left.trial.mass.value().0 / heavy - 1.0).abs() < ROUNDING);
    assert!(!matches!(left.body, Body::Giant(_)), "{:?}", left.body);
    let from = derived_from(&trace, left.trial.mass.node());
    assert!(
        from.iter()
            .any(|&n| trace.node(n).unwrap().code == Code::of(codes::ENVELOPE_RUNAWAY))
    );
}

#[test]
fn a_puffy_giant_beyond_the_papers_orbits_keeps_its_envelope() {
    let mut trace = Trace::new();
    let (t, drawn) = giant_at(&mut trace, PUFFY_GIANT, BEYOND_RUNAWAY_AU, YOUNG_GYR);
    let body = interior(&t, &drawn, &mut trace).unwrap();
    let left = escaped(&t, &drawn, body, &mut trace).unwrap();
    assert!(matches!(left.body, Body::Giant(_)), "{:?}", left.body);
}

/// Definition: a Balmer fluence for the test below, J/m², Earth's XUV
/// fluence: small enough that a mini-Neptune keeps its envelope.
const BALMER_FLUENCE: f64 = science::xuv::EARTH_XUV_FLUENCE.0;

/// Round a host without a corona the envelope loses the Balmer loss
/// (#701): with no XUV light, the loss is `balmer_loss` and cites the
/// Balmer fluence.
#[test]
fn the_balmer_light_alone_takes_its_loss() {
    let mut trace = Trace::new();
    let (mass, envelope) = MINI_NEPTUNE;
    let (t, drawn, body) = formed(&mut trace, mass, TEMPERATE_AU, envelope);
    let dark = with_fluence(&mut trace, &t, 0.0);
    let mut source = dark.sources.primary().clone();
    source.balmer.fluence = leaf(
        &mut trace,
        "test.balmer-fluence",
        science::units::JoulePerSquareMetre(BALMER_FLUENCE),
    );
    let lit_sources = timeline::StellarSources::new(vec![source]).unwrap();
    let lit = Trial {
        received: crate::planet::Received::of(&lit_sources, &mut trace).unwrap(),
        sources: lit_sources,
        ..dark
    };
    let radius = science::units::Metre::from(*body.bulk().radius.value());
    let total = Kilogram::from(*lit.mass.value());
    let (k, _) = super::escape::roche(&lit, radius, total).unwrap();
    let expected = science::escape::balmer_loss(
        radius,
        total,
        science::units::JoulePerSquareMetre(BALMER_FLUENCE),
        k,
    );
    let left = escaped(&lit, &drawn, body, &mut trace).unwrap();
    let lost = left.lost.expect("the Balmer light takes some envelope");
    assert!(
        (lost.value().0 / expected.0 - 1.0).abs() < ROUNDING,
        "{lost:?} against {expected:?}"
    );
    assert!(left.drawn.envelope_fraction.value().get() > 0.0);
    let from = derived_from(&trace, lost.node());
    assert!(cites_combined(
        &trace,
        &from,
        codes::BALMER_FLUENCE,
        lit.sources.primary().balmer.fluence.node(),
    ));
}
