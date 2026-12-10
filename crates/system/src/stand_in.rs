//! A provisional classifier for the draw's own tests (compiled for tests
//! only); the CLI and the regression tests classify with
//! [`crate::planet::Chain`].

use science::constants::EARTH_DENSITY;
use science::units::{EarthRadius, KilogramPerCubicMetre};
use timeline::{PlanetClass, Trace};

use crate::{Formation, SystemError, Trial, TrialOutcome};

/// A stand-in for the planet model, for the draw's tests: below 2 M⊕
/// rocky, below 10 a super-Earth, below 30 a mini-Neptune, else a gas
/// giant (a hot Jupiter inside 0.1 au); small planets of radius M^0.27,
/// giants of density 1 300 kg/m³.
///
/// # Errors
///
/// Never: the signature is the one a `Classify` closure takes.
pub fn classify(trial: &Trial, _: &Trace) -> Result<TrialOutcome, SystemError> {
    let mass = trial.mass.value().0;
    let a = trial.orbit.semi_major_axis.value().0;
    let class = match mass {
        m if m < 2.0 => PlanetClass::Rocky,
        m if m < 10.0 => PlanetClass::SuperEarth,
        m if m < 30.0 => PlanetClass::MiniNeptune,
        _ if a < 0.1 => PlanetClass::HotJupiter,
        _ => PlanetClass::GasGiant,
    };
    let (radius, density) = if mass < 30.0 {
        (mass.powf(0.27), 5500.0)
    } else {
        ((mass * EARTH_DENSITY.0 / 1300.0).cbrt(), 1300.0)
    };
    Ok(TrialOutcome {
        class,
        radius: EarthRadius(radius),
        mean_density: KilogramPerCubicMetre(density),
        formation: Formation {
            mean_density: KilogramPerCubicMetre(density),
            giant: mass >= 30.0,
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::families::tests::placed;

    #[test]
    fn stand_in_classes_follow_the_mass_steps() {
        let class_of = |mass: f64, au: f64| {
            let mut trace = Trace::new();
            let trial = placed(&mut trace, mass, au, 0.0, false).trial;
            classify(&trial, &trace).unwrap().class
        };
        assert_eq!(class_of(1.0, 1.0), PlanetClass::Rocky);
        assert_eq!(class_of(5.0, 1.0), PlanetClass::SuperEarth);
        assert_eq!(class_of(20.0, 1.0), PlanetClass::MiniNeptune);
        assert_eq!(class_of(29.9, 1.0), PlanetClass::MiniNeptune);
        assert_eq!(class_of(30.0, 1.0), PlanetClass::GasGiant);
        assert_eq!(class_of(100.0, 1.0), PlanetClass::GasGiant);
        assert_eq!(class_of(100.0, 0.05), PlanetClass::HotJupiter);
    }
}
