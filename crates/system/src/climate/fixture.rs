//! The climate inputs of the reference bodies, for the climate's tests.

use super::{ClimateInputs, Rotation};
use crate::planet::testing::{EARTH, MARS, ReferenceBody, TITAN, bare_with, reference_trial};
use science::units::{Bar, Day, Degree, EarthFlux, Kelvin};
use timeline::{Code, Provenance, Trace};

/// Source: Earth's obliquity to its orbit, 23.44° (NASA Earth fact sheet,
/// nssdc.gsfc.nasa.gov/planetary/factsheet/earthfact.html).
pub(crate) const EARTH_OBLIQUITY: Degree = Degree(23.44);

/// Source: Mars's obliquity to its orbit, 25.19° (NASA Mars fact sheet,
/// nssdc.gsfc.nasa.gov/planetary/factsheet/marsfact.html).
pub(crate) const MARS_OBLIQUITY: Degree = Degree(25.19);

/// Source: Saturn's obliquity to its orbit, 26.73° (NASA Saturn fact
/// sheet, nssdc.gsfc.nasa.gov/planetary/factsheet/saturnfact.html), the
/// tilt of Titan's equator to the Sun: Titan orbits in Saturn's
/// equatorial plane, locked to Saturn and not to the Sun.
pub(crate) const TITAN_OBLIQUITY: Degree = Degree(26.73);

/// A rotation of `obliquity`, `locked` or not, as input leaves of
/// `trace`.
pub(crate) fn rotation(trace: &mut Trace, obliquity: Degree, locked: bool) -> Rotation {
    Rotation {
        // Definition: one day, 86 400 s, a test value. The climate reads
        // the period in the diffusion (`D ∝ P²`), so the fixtures' Earth
        // has `D = (86 400 / 86 164.10)² D_E = 1.0055 D_E`, which the
        // engine's Earth numbers carry
        // (`docs/science/energy-balance-climate.md`, "What the engine
        // does").
        period: trace
            .leaf(Code::of("test.period"), Day(1.0), Provenance::Input)
            .unwrap(),
        obliquity: trace
            .leaf(Code::of("test.obliquity"), obliquity, Provenance::Input)
            .unwrap(),
        locked: trace
            .leaf(Code::of("test.locked"), locked, Provenance::Input)
            .unwrap(),
    }
}

/// The climate inputs of the reference Earth at 1 au
/// ([`bare_with`] of [`EARTH`]), at Earth's obliquity, not locked, with
/// no SO₂ frost.
pub(crate) fn earth() -> ClimateInputs {
    reference(&EARTH, EARTH_OBLIQUITY)
}

/// The climate inputs of the reference Mars ([`bare_with`] of [`MARS`]),
/// at Mars's obliquity, not locked, with no SO₂ frost: its bare air, not
/// the imposed one of its temperature test.
pub(crate) fn mars() -> ClimateInputs {
    reference(&MARS, MARS_OBLIQUITY)
}

/// The climate inputs of the reference Titan ([`bare_with`] of
/// [`TITAN`]), at [`TITAN_OBLIQUITY`], not locked to the Sun, with no
/// SO₂ frost.
pub(crate) fn titan() -> ClimateInputs {
    reference(&TITAN, TITAN_OBLIQUITY)
}

/// The climate inputs of `body` ([`bare_with`] of its
/// [`reference_trial`]) at `obliquity`, not locked, with no SO₂ frost.
fn reference(body: &ReferenceBody, obliquity: Degree) -> ClimateInputs {
    let mut trace = Trace::new();
    let (t, d) = reference_trial(&mut trace, body);
    let bare = bare_with(&t, &d, &mut trace).unwrap();
    let spin = rotation(&mut trace, obliquity, false);
    ClimateInputs::of(&bare, &spin, Bar(0.0))
        .unwrap()
        .expect("the body has a surface")
}

/// `inputs` of a body lit by one star, its flux replaced by `flux` and
/// its equilibrium temperature scaled as `flux^¼` (a `Definition:`, the
/// trial's own scaling).
pub(crate) fn lit(inputs: &ClimateInputs, flux: f64) -> ClimateInputs {
    assert_eq!(inputs.sources.len(), 1);
    let mut lit = inputs.clone();
    let source = &mut lit.sources[0];
    let ratio = flux / source.flux.0;
    source.flux = EarthFlux(flux);
    source.equilibrium = Kelvin(source.equilibrium.0 * ratio.powf(0.25));
    lit
}

/// `inputs` of a body at 1 au moved to `au`: each star's flux falls as
/// the inverse square of the distance and its equilibrium temperature as
/// the inverse square root (a `Definition:`, the trial's own scaling).
/// The rest of the body is kept as it was at 1 au.
pub(crate) fn moved(inputs: &ClimateInputs, au: f64) -> ClimateInputs {
    let mut moved = inputs.clone();
    for light in &mut moved.sources {
        light.flux = EarthFlux(light.flux.0 / (au * au));
        light.equilibrium = Kelvin(light.equilibrium.0 / au.sqrt());
    }
    moved
}
