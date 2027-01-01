//! Impact craters: how many a surface of a given age holds (the lunar
//! chronology and the size–frequency distribution, capped at
//! saturation), the diameter at which they turn complex, their depth
//! and rim, the onset of peak rings, the share of their relief basins
//! keep on heavier airless bodies, and the smallest crater an atmosphere
//! lets through. See `docs/science/impact-craters.md`.
//!
//! Ported from the tag `legacy-final` (`craters.rs`, and
//! `generation.rs` for the crust and the basins' relief), with the
//! changes decided for #634: the saturation, the complex rim and the
//! basins' relief follow the constants study (`impact-craters.md`,
//! Where it departs from the science).
//!
//! Diameters are in km and densities in craters per km², the units the
//! chronology and Pike's fits are published in.

use crate::constants::{MOON_SURFACE_GRAVITY, STANDARD_GRAVITY};
use crate::numeric::{bisect, smoothstep};
use crate::units::{Bar, Gyr, Kilometre, Metre, MetrePerSecondSquared};

/// Source: Neukum, Ivanov & Hartmann 2001, "Cratering records in the
/// inner Solar System in relation to the lunar reference system", *Space
/// Sci. Rev.* 96, 55, doi:10.1023/A:1011989004263, eq. 5: the cumulative
/// density of lunar craters of 1 km or more on a surface `T` Ga old,
/// `N(≥1 km) = a (e^{bT} − 1) + c T` per km². The three coefficients.
pub const NEUKUM_CHRONOLOGY: (f64, f64, f64) = (5.44e-14, 6.93, 8.38e-4);

/// Source: the breaks of the lunar crater size–frequency distribution,
/// km, and the slope of `N(>D)` below, between and above them: −3.82
/// below 1.4 km, −1.80 from 1.4 to 64 km, −2.2 above (Hartmann 2005,
/// "Martian cratering 8: Isochron refinement and the chronology of
/// Mars", *Icarus* 174, 294, doi:10.1016/j.icarus.2004.11.023, as given
/// on his PSI isochron page).
pub const SIZE_BREAKS_KM: (f64, f64) = (1.4, 64.0);
/// Source: see [`SIZE_BREAKS_KM`].
pub const SIZE_SLOPES: (f64, f64, f64) = (3.82, 1.80, 2.2);

/// Source: the empirical equilibrium of the lunar highlands, Hartmann
/// 1984 (*Icarus* 60, 56), `n = 0.0064 r^-1.83` per m², as quoted by
/// Minton et al. 2019 (*Icarus* 326, 63, arXiv:1902.07746, § 1.1):
/// 0.148 as `c` of `N(>D) = c D⁻²` at 60 km, the smallest crater
/// drawn on 15 km cells (0.16 at 100 km; 0.106 at the 9 km of an
/// Enceladus-like moon's, where it is not followed, #1655). About a tenth of Gault's
/// geometric saturation, 1.54 D⁻² (Gault 1970, via Minton et al.), within
/// his 1 to 10 %. Hartmann 1984 itself was not read. Legacy's 0.115,
/// "a tenth of 1.15", took a single-size packing count for Gault's.
pub const SATURATION: f64 = 0.15;

/// Source: the Moon's simple-to-complex transition, 15 km (Pike 1980,
/// USGS Prof. Paper 1046-C, the mean of three transition centres;
/// Melosh & Ivanov 1999, *Annu. Rev. Earth Planet. Sci.* 27, 385,
/// doi:10.1146/annurev.earth.27.1.385).
pub const MOON_TRANSITION_KM: Kilometre = Kilometre(15.0);

/// Source: Pike 1980 (USGS Prof. Paper 1046-C, eqs. 1 and 3): fresh
/// simple lunar craters are `0.196 D^1.010`, about 0.2 D, deep from rim
/// crest to floor, with a rim `0.036 D` high.
pub const SIMPLE_DEPTH: f64 = 0.2;
/// Source: see [`SIMPLE_DEPTH`].
pub const SIMPLE_RIM: f64 = 0.036;

/// Source: complex lunar craters are `d = 1.044 D^0.301` km deep (Pike
/// 1977, as quoted by Feoktistova & Ipatov 2021, doi:10.1007/s11038-021-
/// 09538-y; the exponent read in Pike 1980's regression table), 4.2 km
/// at 100 km: `(1.044, 0.301)`.
pub const PIKE_COMPLEX_DEPTH: (f64, f64) = (1.044, 0.301);

/// Source: complex lunar craters have a rim `0.236 D^0.399` km high
/// (Pike 1980, USGS Prof. Paper 1046-C, eq. 4 and its regression
/// table): `(0.236, 0.399)`. It meets [`SIMPLE_RIM`]'s line at 22.8 km
/// (Pike: "about 21 km"), 1.52 lunar transitions, where [`rim`] joins
/// the two. Legacy joined them at the transition, 20 to 25 % low.
pub const PIKE_COMPLEX_RIM: (f64, f64) = (0.236, 0.399);

/// Source: the onset of peak rings on the Moon, km: protobasins (a ring
/// and a peak) from 137 km, peak-ring basins from 207 km (Baker et al.
/// 2011, *Icarus* 214, 377, doi:10.1016/j.icarus.2011.05.030), scaled
/// with the transition, which also goes as `1/g` (Melosh & Ivanov 1999).
pub const RING_ONSET_KM: (f64, f64) = (137.0, 207.0);

/// Source: the coefficient of O'Keefe & Ahrens 1993 (*JGR* 98, 17011,
/// doi:10.1029/93JE01330, abstract): "the diameter for this transition
/// to occur is given by D_t = 9.0 Y/ρg" for a crust of effective
/// strength `Y` and density `ρ`. Not verified in the paper: its 1992
/// preprint writes 8.6.
pub const STRENGTH_TRANSITION: f64 = 9.0;

/// Definition: the density of a rock crust, kg/m³: 2.8 g/cm³, the
/// typical crust of `docs/science/mountains-and-gravity.md` (Isostasy).
/// Only `Y / ρ` sets the transition, so [`ROCK_STRENGTH`] absorbs it.
pub const ROCK_DENSITY: f64 = 2800.0;

/// Calibration: the effective strength of a dry rock crust, Pa, in
/// [`STRENGTH_TRANSITION`]'s law. No published strength matches it
/// (Melosh & Ivanov 1999 give an effective "few bars"): it is the
/// strength that puts Earth's 9.8 m/s² at its central 3 km (2 to 4 km,
/// Dence 1972; about 3 km, Osinski et al. 2022). It puts Mars's
/// 3.71 m/s² at 8.0 km (8.0 ± 0.5 km, Garvin & Frawley 1998, *GRL* 25,
/// 4405, secondary), Mercury's 3.70 m/s² at 8.0 km ("near 8 km", Talpe
/// 2012, MIT thesis, abstract) and the Moon's 1.62 m/s² at 18.3 km
/// (10 to 20 km, mean 17.5 km, Pike 1980, USGS Prof. Paper 1046-C).
/// Barnouin et al. 2012's 10.9 km on Mercury (*Icarus* 219, 414) would
/// take 12.5 MPa; faster impacts on Mercury move it up (Silber et al.
/// 2017, *JGR Planets* 122, 800). Wiki study 68, #1147.
pub const ROCK_STRENGTH: f64 = 9.2e6;

/// Source: the density of ice Ih at 0 °C, 917 kg/m³ (CRC Handbook of
/// Chemistry and Physics, 61st edition, 1981, F-1).
pub const ICE_DENSITY: f64 = 917.0;

/// Calibration: the effective strength of an ice crust, Pa, so that a
/// body of Ganymede's gravity (1.43 m/s²) turns complex at 2.5 km,
/// within the 2 to 3 km secondary sources give it (Schenk 1991 not
/// read; Barnouin et al. 2012 give the icy satellites' "small values of
/// Dt" only in a figure).
pub const ICE_STRENGTH: f64 = 0.37e6;

/// Source: Ganymede's surface gravity, 1.43 m/s² (NASA Jovian satellite
/// fact sheet): the body [`ICE_COMPLEX_DEPTHS`] were measured on.
pub const GANYMEDE_GRAVITY: MetrePerSecondSquared = MetrePerSecondSquared(1.43);

/// Source: the depth of Ganymede's complex craters, rim crest to floor,
/// `d = k D^e` km as `(k, e)`, the shallowest of three trends:
///
/// - craters of 2.2 to 40 km: 1.365 km at 40 km and 2.006 km at 100 km on
///   their trend carried on (Schurmeier et al. 2024, *Planet. Sci. J.* 5,
///   211, doi:10.3847/PSJ/ad7018, Table 1), the power law through both;
/// - fresh craters of 40 to 100 km: `1.63 D^-0.102` (the same, eq. 3, after
///   Schenk 2002, *Nature* 417, 419);
/// - the largest: 1.07 km at 177 km and 0.55 km at 395 km (Schenk et al.
///   2004, *Jupiter*, ch. 18, Fig. 18.2, read off the figure), the power
///   law through both.
///
/// Wiki study 124, #507.
pub const ICE_COMPLEX_DEPTHS: [(f64, f64); 3] = [(0.29, 0.42), (1.63, -0.102), (78.6, -0.83)];

/// Calibration: the rim height of an icy crust's complex craters, as a
/// share of their depth: the 30 % of Schurmeier et al. 2024 (see
/// [`ICE_COMPLEX_DEPTHS`]), a choice of their model. It gives 0.34 km at
/// 40 km on Ganymede, where Bray et al. 2012 (*Icarus* 217, 115, as
/// quoted there) measure 0.46, and 0.31 km at 100 km, the low end of their
/// 0.31 to 1.19 km past 51 km. Their rim law itself could not be read.
pub const ICE_RIM_SHARE: f64 = 0.3;

/// Source: Williams & Zuber 1998 (*Icarus* 131, 107,
/// doi:10.1006/icar.1997.5856, abstract read; the full text was not
/// reachable): the depths of 29 lunar craters and basins from Clementine
/// altimetry fit `log d = 0.41 (log D)^0.57`, km, "a slope lower than
/// that of the complex craters". Read as km; the fit's range and its
/// depth's definition are not read.
pub const WILLIAMS_ZUBER_BASIN_DEPTH: (f64, f64) = (0.41, 0.57);

/// Source: Baker et al. 2012 (LPSC 43, abstract 1238, "(1) Depth (d)
/// versus diameter (Dr)"): the depths of Mercury's peak-ring basins
/// from MLA and stereo topography (their Fig. 2),
/// `d = (0.039 ± 0.040) Dr^(0.83 ± 0.19)`, km, R² = 0.88.
pub const BAKER_MERCURY_BASIN_DEPTH: (f64, f64) = (0.039, 0.83);

/// Source: Baker et al. 2012 (see [`BAKER_MERCURY_BASIN_DEPTH`]): the
/// depths of the Moon's peak-ring basins from LOLA,
/// `d = (0.35 ± 1.0) Dr^(0.44 ± 0.48)`, km, R² = 0.37.
pub const BAKER_MOON_BASIN_DEPTH: (f64, f64) = (0.35, 0.44);

/// Source: Mercury's surface gravity, 3.70 m/s² (NASA Mercury fact
/// sheet): the gravity at which [`basin_relief`] takes Baker et al.'s
/// Mercury fit; heavier bodies keep Mercury's share.
pub const MERCURY_GRAVITY: MetrePerSecondSquared = MetrePerSecondSquared(3.70);

/// Definition: below this surface pressure a body is airless, and with
/// a stagnant or episodic lid impact-shaped, for [`with_basins`]
/// (legacy's `AIRLESS_BAR`, "no sky, no clouds").
pub const AIRLESS: Bar = Bar(1e-4);

/// Calibration: the smallest crater Earth's air lets through, km;
/// [`air_screen`] scales it with the air's column. Fitted on Venus: it
/// gives 3.2 km under Venus's column, against the 2 to 3 km where its
/// craters stop, and fades out by 32 km, against the 25 to 32 km where
/// its crater curve turns down (Herrick & Phillips 1994; Bland &
/// Artemieva 2006, *Meteorit. Planet. Sci.* 41, 607,
/// doi:10.1111/j.1945-5100.2006.tb00485.x). It underestimates Titan's
/// deficit about 3.5 times (Wood et al. 2010).
pub const AIR_FILTER_KM: Kilometre = Kilometre(0.1);

/// Calibration: the exponent of the air column in [`air_screen`],
/// fitted on Venus with [`AIR_FILTER_KM`]; the physics (the air swept
/// against the impactor's mass) gives 0.5 to 1.
pub const AIR_FILTER_EXPONENT: f64 = 0.75;

/// Calibration: how far past [`air_screen`] the air still thins
/// craters: none below it, all from this many times it, a smoothstep
/// between. Venus and Titan both put the fade's end about ten times its
/// start.
pub const AIR_FADE: f64 = 10.0;

/// What a crust is made of, as its craters feel it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Crust {
    /// Dry rock, or crust recycled by plates (Mercury, Venus, Earth).
    DryRock,
    /// Rock rich in volatiles under a stagnant lid, weaker (Mars).
    WetRock,
    /// An ice shell (Ganymede).
    Ice,
}

/// Calibration: the Earth oceans of water ([`crate::habitable::OCEAN_MASS`])
/// over which a body without plates and without a runaway has a crust
/// rich in volatiles ([`Crust::WetRock`]). No source: Mars's polar
/// deposits and ground ice, about 0.004 oceans (Carr & Head 2015), lie
/// above it, Mercury's none below it.
pub const WET_CRUST_MIN_OCEANS: f64 = 1e-3;

/// The crust of a body: ice under an ice lid, wet rock without plates
/// and without a runaway with more than [`WET_CRUST_MIN_OCEANS`] of
/// water, dry rock otherwise.
pub fn crust(ice_lid: bool, plates: bool, runaway: bool, oceans: f64) -> Crust {
    if ice_lid {
        Crust::Ice
    } else if !plates && !runaway && oceans > WET_CRUST_MIN_OCEANS {
        Crust::WetRock
    } else {
        Crust::DryRock
    }
}

/// The cumulative density of craters of 1 km or more on a lunar surface
/// `age` old, per km² ([`NEUKUM_CHRONOLOGY`]): 0.063 at 4 Ga.
pub fn crater_density(age: Gyr) -> f64 {
    let (a, b, c) = NEUKUM_CHRONOLOGY;
    a * ((b * age.0).exp() - 1.0) + c * age.0
}

/// Definition: the halvings of `[0, age]` in [`age_at`]: the bracket ends
/// 2⁻⁴⁰ of the surface's age apart, about 1.5 days for a 4.5 Gyr surface.
const AGE_BISECTIONS: usize = 40;

/// The age at which a surface `surface` old had formed `1 − fraction`
/// of its craters: the crater at `fraction` of the count, counting from
/// the youngest. The inverse of [`crater_density`], by bisection.
pub fn age_at(fraction: f64, surface: Gyr) -> Gyr {
    let target = fraction * crater_density(surface);
    Gyr(bisect(0.0, surface.0, AGE_BISECTIONS, |mid| {
        crater_density(Gyr(mid)) < target
    }))
}

/// `N(>D) / N(>1 km)` for a diameter `d` km: [`SIZE_SLOPES`]'s piecewise
/// power law, continuous at its breaks.
pub fn size_share(d: Kilometre) -> f64 {
    let d = d.0;
    let (small, large) = SIZE_BREAKS_KM;
    let (s0, s1, s2) = SIZE_SLOPES;
    if d < small {
        d.powf(-s0)
    } else if d < large {
        small.powf(-s0) * (d / small).powf(-s1)
    } else {
        small.powf(-s0) * (large / small).powf(-s1) * (d / large).powf(-s2)
    }
}

/// The most craters of `[d, 2d)` km a surface keeps, per km²: the octave
/// of [`SATURATION`]'s `c D⁻²`, `c (d⁻² − (2d)⁻²) = 0.75 c / d²`.
pub fn saturated_octave(d: Kilometre) -> f64 {
    let d = d.0;
    // Definition: the octave sum 1 - 1/4 of the `c D⁻²` saturation density.
    0.75 * SATURATION / (d * d)
}

/// The simple-to-complex transition diameter, km, of a crust `crust`
/// under gravity `gravity`: `9.0 Y / (ρ g)` ([`STRENGTH_TRANSITION`]).
pub fn transition_km(crust: Crust, gravity: MetrePerSecondSquared) -> Kilometre {
    let (strength, density) = match crust {
        // A crust rich in volatiles is no weaker: with Mercury at Talpe's
        // 8 km, Mars at 8.0 km asks the same strength (Wiki study 68, #1147).
        Crust::DryRock | Crust::WetRock => (ROCK_STRENGTH, ROCK_DENSITY),
        Crust::Ice => (ICE_STRENGTH, ICE_DENSITY),
    };
    Kilometre::from(Metre(
        STRENGTH_TRANSITION * strength / (density * gravity.0),
    ))
}

/// Depth from rim crest to floor of a fresh crater `d` km wide, km, over
/// a transition of `transition` km: Pike's simple `0.2 D` below it, the
/// crust's complex law above. On rock, his own written in transitions,
/// `1.044 × 15^0.301 / 15 × D_t × (D / D_t)^0.301` (so that other
/// gravities scale it with the transition); on ice, [`ice_depth_km`]. The
/// fits do not meet at the transition (3.0 and 2.4 km at 15 km on the
/// Moon): the depth passes from one to the other between 1 and 1.5
/// transitions.
pub fn depth_km(d: Kilometre, transition: Kilometre, crust: Crust) -> Kilometre {
    let complexity = complexity(d, transition);
    let simple = SIMPLE_DEPTH * d.0;
    let complex = if crust == Crust::Ice {
        ice_depth_km(d, transition).0
    } else {
        let (k, e) = PIKE_COMPLEX_DEPTH;
        let moon = MOON_TRANSITION_KM.0;
        let per_transition = k * moon.powf(e) / moon;
        per_transition * transition.0 * (d.0 / transition.0).powf(e)
    };
    Kilometre(simple + complexity * (complex - simple))
}

/// The size of a crater in ice over a transition of `transition` km against
/// Ganymede's.
fn ice_scale(transition: Kilometre) -> f64 {
    transition.0 / transition_km(Crust::Ice, GANYMEDE_GRAVITY).0
}

/// The depth of the deepest crater up to `d` km wide, km: the widest on
/// rock; on ice, where the depth falls past the crossing of the first two
/// [`ICE_COMPLEX_DEPTHS`] (27 km on Ganymede), the one at the crossing.
pub fn deepest_km(d: Kilometre, transition: Kilometre, crust: Crust) -> Kilometre {
    if crust != Crust::Ice {
        return depth_km(d, transition, crust);
    }
    let [(k0, e0), (k1, e1), _] = ICE_COMPLEX_DEPTHS;
    let peak = ice_scale(transition) * (k1 / k0).powf(1.0 / (e0 - e1));
    depth_km(Kilometre(d.0.min(peak)), transition, crust)
}

/// Depth of a complex crater `d` km wide in ice, km, over a transition of
/// `transition` km: Ganymede's curve ([`ICE_COMPLEX_DEPTHS`]), its
/// diameters and depths scaled with the transition. The scaling is a
/// modelling choice: the craters of Pluto and Charon are 20 and 27 %
/// shallower than it in the median, and Europa's turn shallow at a third of
/// the diameter it gives (Wiki study 124). No crater was compared under
/// Rhea's gravity, 0.26 m/s².
fn ice_depth_km(d: Kilometre, transition: Kilometre) -> Kilometre {
    let scale = ice_scale(transition);
    let ganymede = d.0 / scale;
    let depth = ICE_COMPLEX_DEPTHS
        .iter()
        .map(|(k, e)| k * ganymede.powf(*e))
        .fold(f64::INFINITY, f64::min);
    Kilometre(scale * depth)
}

/// Calibration: the span, in transition diameters, over which a fresh
/// crater passes from Pike's simple bowl to his complex law: Pike's two
/// depth fits do not meet at the transition (3.0 and 2.4 km at 15 km on
/// the Moon), and no source gives the width of the passage (Pike 1980
/// spreads the Moon's changes of shape over 10 to 20 km, 0.67 to 1.33
/// transitions, a spread of shapes, not of depths): legacy's half a
/// transition past it is kept (`docs/science/impact-craters.md`,
/// "Calibrations with no source").
pub const COMPLEX_RAMP: (f64, f64) = (1.0, 1.5);

/// How far a crater `d` km wide, over a transition of `transition` km, has
/// turned complex: 0 up to the transition, 1 from the end of
/// [`COMPLEX_RAMP`], a smooth step between.
pub fn complexity(d: Kilometre, transition: Kilometre) -> f64 {
    smoothstep(COMPLEX_RAMP.0, COMPLEX_RAMP.1, d.0 / transition.0)
}

/// Where Pike's two rim fits meet, in lunar transitions: `(0.236 /
/// 0.036)^(1 / (1 − 0.399)) / 15`, 1.52.
pub fn rim_onset() -> f64 {
    let (k, e) = PIKE_COMPLEX_RIM;
    (k / SIMPLE_RIM).powf(1.0 / (1.0 - e)) / MOON_TRANSITION_KM.0
}

/// Rim height of a fresh crater `d` km wide, km, over a transition of
/// `transition` km. On rock, `0.036 D` up to [`rim_onset`] transitions,
/// Pike's complex `D^0.399` beyond, joined there: Pike's own fits on the
/// Moon. On ice, `0.036 D` on simple craters, [`ICE_RIM_SHARE`] of the
/// depth on complex ones, joined as [`depth_km`] is.
pub fn rim_km(d: Kilometre, transition: Kilometre, crust: Crust) -> Kilometre {
    if crust == Crust::Ice {
        let simple = SIMPLE_RIM * d.0;
        let complex = ICE_RIM_SHARE * ice_depth_km(d, transition).0;
        return Kilometre(simple + complexity(d, transition) * (complex - simple));
    }
    let (d, transition) = (d.0, transition.0);
    let onset = rim_onset() * transition;
    Kilometre(if d < onset {
        SIMPLE_RIM * d
    } else {
        SIMPLE_RIM * onset * (d / onset).powf(PIKE_COMPLEX_RIM.1)
    })
}

/// How far a crater `d` km wide is into the peak-ring basins, over a
/// transition of `transition` km: 0 below the protobasins, 1 from the
/// peak-ring basins, a smoothstep between ([`RING_ONSET_KM`]).
pub fn ring_share(d: Kilometre, transition: Kilometre) -> f64 {
    let scale = transition.0 / MOON_TRANSITION_KM.0;
    smoothstep(RING_ONSET_KM.0 * scale, RING_ONSET_KM.1 * scale, d.0)
}

/// The share of their relief rock basins `d` km wide keep on an
/// impact-shaped body under gravity `gravity`, against the Moon's: the
/// ratio of Baker et al.'s Mercury fit to their Moon fit at `d`
/// ([`BAKER_MERCURY_BASIN_DEPTH`], [`BAKER_MOON_BASIN_DEPTH`]), at most
/// 1 (the fits cross near 280 km), raised to `ln(g_moon / g) /
/// ln(g_moon / g_mercury)`: 1 at the Moon's gravity and below, Baker's
/// ratio at Mercury's, log-interpolated between, held above. The
/// interpolation in `ln g`, and reading the whole ratio as gravity's, are
/// a modelling choice no source checks: Baker et al. name thermal
/// evolution and the target too.
pub fn basin_relief(d: Kilometre, gravity: MetrePerSecondSquared) -> f64 {
    let d = d.0;
    let (mercury, moon) = (BAKER_MERCURY_BASIN_DEPTH, BAKER_MOON_BASIN_DEPTH);
    let ratio = (mercury.0 * d.powf(mercury.1) / (moon.0 * d.powf(moon.1))).min(1.0);
    let g = gravity.0.clamp(MOON_SURFACE_GRAVITY.0, MERCURY_GRAVITY.0);
    let span = (MOON_SURFACE_GRAVITY.0 / MERCURY_GRAVITY.0).ln();
    ratio.powf((MOON_SURFACE_GRAVITY.0 / g).ln() / span)
}

/// The share of Pike's complex relief (depth, rim, peak and rings) a
/// basin `d` km wide keeps over a transition of `transition` km: the
/// ratio of [`WILLIAMS_ZUBER_BASIN_DEPTH`]'s depth to
/// [`PIKE_COMPLEX_DEPTH`]'s. Both laws are lunar and written in
/// transitions, as [`depth_km`] is. Pike's law, extrapolated past 300 km,
/// digs a 2 000 km basin 10 km deep where Williams & Zuber's gives 6.5 km
/// (#984).
pub fn basin_share(d: Kilometre, transition: Kilometre) -> f64 {
    let lunar = d.0 * MOON_TRANSITION_KM.0 / transition.0;
    let (k, e) = WILLIAMS_ZUBER_BASIN_DEPTH;
    let basin = 10f64.powf(k * lunar.log10().powf(e));
    let (pk, pe) = PIKE_COMPLEX_DEPTH;
    basin / (pk * lunar.powf(pe))
}

/// A relief of a crater `d` km wide, km, given as Pike's `pike(t)` over
/// a transition `t` ([`depth_km`], [`rim_km`]), carried into the basins:
/// the complex crater over the body's `transition` below the
/// protobasins, the basin ([`basin_share`] of it) from the peak-ring
/// basins on, faded by [`ring_share`] over the body's transition.
///
/// A rock crust on an impact-shaped body anchors its basins on the
/// Moon's: the Moon's measured transition ([`MOON_TRANSITION_KM`])
/// scaled by gravity alone, `max(1, g_moon / g)` (the `1/g` of the
/// transition law, [`STRENGTH_TRANSITION`], extrapolated below the
/// Moon's gravity), then [`basin_relief`] of them above it. Baker et
/// al.'s ratio compares Mercury's and the Moon's basins at one diameter,
/// so gravity counts once. The anchoring is a modelling choice no source
/// checks. A body with air, plates or a heat pipe scales its basins with
/// its own transition. An icy crust takes `pike` as it is: its depths are
/// measured into the basins ([`ICE_COMPLEX_DEPTHS`]).
pub fn with_basins(
    d: Kilometre,
    transition: Kilometre,
    gravity: MetrePerSecondSquared,
    crust: Crust,
    impact_shaped: bool,
    pike: impl Fn(Kilometre) -> Kilometre,
) -> Kilometre {
    let complex = pike(transition);
    let ring = ring_share(d, transition);
    if ring == 0.0 || crust == Crust::Ice {
        return complex;
    }
    let (t, share) = if impact_shaped {
        let moon = MOON_TRANSITION_KM.0 * (MOON_SURFACE_GRAVITY.0 / gravity.0).max(1.0);
        (Kilometre(moon), basin_relief(d, gravity))
    } else {
        (transition, 1.0)
    };
    let basin = pike(t).0 * basin_share(d, t) * share;
    Kilometre(complex.0 + ring * (basin - complex.0))
}

/// The smallest crater an atmosphere of surface pressure `pressure`
/// under gravity `gravity` lets through, km: [`AIR_FILTER_KM`] times its
/// column `P / g` against Earth's (1 bar under standard gravity) to the
/// power [`AIR_FILTER_EXPONENT`]. The column, not the pressure, stops an
/// impactor: the air it sweeps outweighs it.
pub fn air_screen(pressure: Bar, gravity: MetrePerSecondSquared) -> Kilometre {
    // Definition: floor on the gravity ratio, against a division by zero at no gravity.
    let column = pressure.0.max(0.0) / (gravity.0 / STANDARD_GRAVITY.0).max(1e-3);
    AIR_FILTER_KM * column.powf(AIR_FILTER_EXPONENT)
}

/// The share of craters `d` km wide that survive the air of screen
/// `screen` km ([`air_screen`]): none below it, all from [`AIR_FADE`]
/// times it.
pub fn air_survival(d: Kilometre, screen: Kilometre) -> f64 {
    if screen.0 <= 0.0 {
        return 1.0;
    }
    smoothstep(screen.0, AIR_FADE * screen.0, d.0)
}

#[cfg(test)]
#[path = "craters_tests.rs"]
mod tests;
