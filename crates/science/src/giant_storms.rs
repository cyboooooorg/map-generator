//! The storms of the giant planets: Jupiter's great spot at a date, the
//! return of Saturn's Great White Spots, and the ring of cyclones round a
//! pole.
//!
//! No published law says which planet has a great spot: a gas giant takes
//! after Jupiter or Saturn.
//!
//! Reference: `docs/science/gas-giant-bands.md`, "The storms of the
//! rewrite" (study
//! [121](https://github.com/cyboooooorg/map-generator/wiki/121-storms-and-poles-of-the-giants)).

use crate::numeric::bisect;
use crate::units::{Degree, Metre, MetrePerSecond, Second, Year};
use std::f64::consts::{FRAC_PI_6, TAU};

/// Source: the great spot's length in degrees of longitude, `a + b Y` with
/// `Y` the year, fitted from 1979 to 2017 (Simon et al. 2018, AJ 155, 151,
/// doi:10.3847/1538-3881/aaae01, § 3.1).
const LENGTH_FIT: (f64, f64) = (405.0, -0.1939);

/// Source: its width in degrees of latitude, the same fit.
const WIDTH_FIT: (f64, f64) = (107.2, -0.0483);

/// Source: the year the present spot was first seen (Sánchez-Lavega et al.
/// 2024, GRL 51, arXiv:2406.13222).
const SPOT_BIRTH: f64 = 1831.0;

/// Calibration: the years without a spot between two spots, the only gap on
/// record, from the last sight of the Permanent Spot in 1713 to 1831
/// (Sánchez-Lavega et al. 2024; study 121 § 2).
const SPOT_GAP: f64 = SPOT_BIRTH - 1713.0;

/// Calibration: how long a spot lives: until its fitted length falls to its
/// width, in 2045. The papers expect a stable, rounder spot or its end, and
/// no law says when (study 121 § 2 and choice 2; the user's of 2026-12-31).
const GREAT_SPOT_LIFE: Year =
    Year((LENGTH_FIT.0 - WIDTH_FIT.0) / (WIDTH_FIT.1 - LENGTH_FIT.1) - SPOT_BIRTH);

/// Calibration: from the birth of a great spot to the next one's
/// (`GREAT_SPOT_LIFE`, then the one gap on record).
pub const GREAT_SPOT_CYCLE: Year = Year(GREAT_SPOT_LIFE.0 + SPOT_GAP);

/// Definition: the year 2026, the present of an asked Jupiter or Saturn, as
/// the age of Jupiter's spot.
pub const JUPITER_SPOT_AGE: Year = Year(2026.0 - SPOT_BIRTH);

/// Source: the mean time between two Great White Spots of Saturn, six from
/// 1876.9 to 2010.9 (Sánchez-Lavega et al. 2018, arXiv:1611.07669, Table
/// 13.1).
pub const WHITE_SPOT_CYCLE: Year = Year((2010.9 - 1876.9) / 5.0);

/// Source: how long one is active: the 7 months of the 2010 storm's head,
/// the only duration given (Sánchez-Lavega et al. 2018).
const WHITE_SPOT_LIFE: Year = Year(7.0 / 12.0);

/// Definition: the time from Saturn's last Great White Spot, 2010.9
/// ([`WHITE_SPOT_CYCLE`]), to the year 2026.
pub const SATURN_SPOT_AGE: Year = Year(2026.0 - 2010.9);

/// Source: the smallest distance between the centres of two neighbours in a
/// ring, in radii of their fastest wind (Gavriel & Kaspi 2021, Nat. Geosci.
/// 14, 559, arXiv:2110.09422, Methods, eq. 18).
const RING_SPACING: f64 = 5.87;

/// Source: the latitudes, in the hemisphere of the storms, between which each
/// of the six Great White Spots spread, in degrees (Sánchez-Lavega et al.
/// 2018, Table 13.1).
pub const WHITE_SPOT_BANDS: [(f64, f64); 6] = [
    (0.0, 20.0),
    (30.0, 45.0),
    (-5.0, 20.0),
    (48.0, 60.0),
    (-15.0, 25.0),
    (25.0, 48.0),
];

/// Calibration: the width of the zone of Jupiter's great spot by
/// [`crate::giant_winds::GiantWinds::zone`], in degrees. Jets hold the large
/// ovals, so a storm of Jupiter is as many times wider on another planet as
/// this zone is (study 121 § 8).
const JUPITER_ZONE: f64 = 3.996;

/// Source: Oval BA, in 2007 (Choi, Showman & Vasavada 2010, Icarus 207, 359,
/// arXiv:1301.6126).
pub const OVAL_BA: Oval = Oval {
    length: Degree(11.0),
    width: Degree(6.8),
};

/// Source: Jupiter's north tropical oval, 10,500 by 5,800 km at 19° N
/// (Barrado-Izagirre et al. 2021, Icarus 361, 114394, arXiv:2103.13168), in
/// degrees of its parallel, on Jupiter's equatorial radius.
pub const NORTH_OVAL: Oval = Oval {
    length: Degree(8.9),
    width: Degree(4.6),
};

/// Source: one oval of Jupiter's chain at 40.5° S, about 3.6° long (derived from
/// Rogers et al. 2006, Icarus 185, 244; study 121 § 3), drawn round.
pub const CHAIN_OVAL: Oval = Oval {
    length: Degree(3.6),
    width: Degree(2.7),
};

/// Source: how many ovals the chain has had from 2015 to 2023 (Rogers &
/// Hansen 2024, EPSC2024-378, abstract).
pub const CHAIN_COUNT: (u32, u32) = (6, 9);

/// Source: the latitude of the corners of Saturn's hexagon, planetocentric
/// (Sánchez-Lavega et al. 2014, GRL 41, 1425, arXiv:2402.06371).
///
/// Calibration: the same on every planet: no law was found.
pub const HEXAGON_CORNERS: Degree = Degree(74.7);

/// Source: a new dark spot of Neptune every 4 to 6 years (Hsu, Wong & Simon
/// 2019, AJ 157, 152, doi:10.3847/1538-3881/ab0747), the middle taken.
pub const DARK_SPOT_INTERVAL: Year = Year(5.0);

/// Source: a dark spot lasts at least 1 to 2 years and at most 6 (Hsu, Wong &
/// Simon 2019).
///
/// Calibration: drawn even in the logarithm between them, so that one is
/// seen about half of the time (study 121 choice 7).
pub const DARK_SPOT_LIFE: (Year, Year) = (Year(1.0), Year(6.0));

/// Source: the latitude, the length and the width of Neptune's six dark
/// spots, in degrees (Wong et al. 2018, AJ 155, 117, Table 1; the last one:
/// Wong et al. 2022, Icarus 387, 115123, and Simon et al. 2019, GRL 46,
/// 3108).
pub const DARK_SPOTS: [(f64, f64, f64); 6] = [
    (-20.0, 38.0, 15.0),
    (-55.0, 39.0, 6.0),
    (32.0, 35.0, 10.0),
    (15.0, 22.0, 12.0),
    (-49.0, 15.0, 5.0),
    (20.0, 27.0, 12.0),
];

/// The size of a storm on the map.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Oval {
    /// Its length, in degrees of longitude.
    pub length: Degree,
    /// Its width, in degrees of latitude.
    pub width: Degree,
}

impl Oval {
    /// This oval of Jupiter on a giant whose first zone past its equatorial
    /// jet lies between the latitudes `zone`.
    ///
    /// Calibration: never larger than on Jupiter. No larger one was seen on
    /// a gas giant, and the zones of a light slow one, up to five times
    /// wider, would give a newborn great spot most of the globe (study 121
    /// § 9).
    pub fn on(self, zone: (Degree, Degree)) -> Oval {
        let scale = ((zone.1.0 - zone.0.0) / JUPITER_ZONE).min(1.0);
        Oval {
            length: self.length * scale,
            width: self.width * scale,
        }
    }
}

/// Jupiter's great spot `since` its birth, `None` once it has ended. Spots
/// follow one another every [`GREAT_SPOT_CYCLE`], before the birth too.
pub fn great_spot(since: Year) -> Option<Oval> {
    let age = since.0.rem_euclid(GREAT_SPOT_CYCLE.0);
    let at = |(start, slope): (f64, f64)| Degree(start + slope * (SPOT_BIRTH + age));
    (age < GREAT_SPOT_LIFE.0).then(|| Oval {
        length: at(LENGTH_FIT),
        width: at(WIDTH_FIT),
    })
}

/// The Great White Spot active `since` the outbreak of one, as its rank from
/// it: they follow one another every [`WHITE_SPOT_CYCLE`]. `None` between two.
pub fn white_spot(since: Year) -> Option<i64> {
    let active = since.0.rem_euclid(WHITE_SPOT_CYCLE.0) < WHITE_SPOT_LIFE.0;
    active.then(|| since.0.div_euclid(WHITE_SPOT_CYCLE.0) as i64)
}

/// The cyclone at a pole.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PolarCyclone {
    /// Its fastest wind.
    pub wind: MetrePerSecond,
    /// The distance from its centre to that wind.
    pub radius: Metre,
    /// The same distance in the cyclones of its ring.
    pub ring_radius: Metre,
}

/// Source: Jupiter's polar cyclones, the north one then the south one
/// (Gavriel & Kaspi 2021, Methods; the south ring's cyclones are 1/0.75
/// times the polar one's radius).
pub const JUPITER_CYCLONES: [PolarCyclone; 2] = [
    PolarCyclone {
        wind: MetrePerSecond(80.0),
        radius: Metre(900e3),
        ring_radius: Metre(900e3),
    },
    PolarCyclone {
        wind: MetrePerSecond(85.0),
        radius: Metre(1100e3),
        ring_radius: Metre(1100e3 / 0.75), // Source: as above.
    },
];

/// Source: Saturn's polar cyclones, the north one then the south one
/// (Gavriel & Kaspi 2021, Methods).
///
/// Calibration: the cyclones of a ring as large as the polar one, as at
/// Jupiter's north pole: Saturn has no ring to measure.
pub const SATURN_CYCLONES: [PolarCyclone; 2] = [
    PolarCyclone {
        wind: MetrePerSecond(136.0),
        radius: Metre(1728e3),
        ring_radius: Metre(1728e3),
    },
    PolarCyclone {
        wind: MetrePerSecond(174.0),
        radius: Metre(2541e3),
        ring_radius: Metre(2541e3),
    },
];

/// A ring of cyclones round a pole.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ring {
    /// The distance of the cyclones' centres to the pole, in latitude.
    pub colatitude: Degree,
    /// How many cyclones fit in it, a number and its fraction.
    pub capacity: f64,
}

/// The ring of cyclones round `cyclone` on a planet of `radius` turning in
/// `rotation`: where the push of the planet's rotation, towards the pole,
/// balances that of the polar cyclone, away from it (Gavriel & Kaspi 2021,
/// eqs. 1, 8 and 10). `None` when the rotation wins everywhere, or nowhere
/// within 30° of the pole, where a ring is no longer round it.
pub fn cyclone_ring(cyclone: &PolarCyclone, radius: Metre, rotation: Second) -> Option<Ring> {
    let (wind, core) = (cyclone.wind.0, cyclone.radius.0);
    let spin = TAU / rotation.0.abs();
    // The gradient of the vorticity of the polar cyclone and of the planet,
    // for a wind `V exp(-(r - R) / 2R)` past the fastest one.
    let outward = |r: f64| {
        let x = r / core;
        let cyclone =
            wind / core.powi(2) * (-(x - 1.0) / 2.0).exp() * (0.25 - 0.5 / x - 1.0 / x.powi(2));
        cyclone - 2.0 * spin / radius.0 * (r / radius.0).sin() > 0.0
    };
    // Definition: a search by hundredths of the cyclone's radius, down to
    // 60° of latitude; the outermost balance is the stable one.
    let last = (radius.0 * FRAC_PI_6 / core * 100.0) as u32;
    if outward(core * f64::from(last) / 100.0) {
        return None;
    }
    let edge = (100..last)
        .map(|i| core * f64::from(i) / 100.0)
        .rfind(|r| outward(*r))?;
    // Definition: 40 halvings, to under a millimetre.
    let distance = bisect(edge, edge + core / 100.0, 40, outward);
    Some(Ring {
        colatitude: Degree((distance / radius.0).to_degrees()),
        capacity: TAU * distance / (RING_SPACING * cyclone.ring_radius.0),
    })
}

#[cfg(test)]
#[path = "giant_storms_tests.rs"]
mod tests;
