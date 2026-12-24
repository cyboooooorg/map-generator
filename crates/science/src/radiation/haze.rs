//! Titan's organic haze laid out by height (issue #750, Wiki study 87,
//! `docs/science/radiative-transfer.md`, "The haze by height"): the
//! optical depth, single scattering albedo and asymmetry factor of the
//! haze Huygens's Descent Imager/Spectral Radiometer (DISR) measured,
//! in each piece of a column and each band of the shortwave.
//!
//! The haze is laid in absolute pressure, on Titan's profile of pressure
//! against altitude (Huygens HASI), on every hazy world, times the
//! strength [`super::veils`] gives its methane. Its scattering is
//! delta-scaled alone, before it is mixed with the gases (ecRad's
//! default, [`delta_scaled`]), so that the shortwave adds three numbers
//! per piece and band: what it absorbs, what it scatters once scaled,
//! and that times its scaled asymmetry factor.

use std::sync::LazyLock;

use super::starlight::{FROM_M, REFERENCE_M, TO_M};
use crate::numeric::{bracket_clamped, lerp};

#[cfg(test)]
#[path = "haze_tests.rs"]
mod tests;

/// Source: the haze's vertical optical depth above 80 km as a power law
/// of the wavelength in nm, `1.012e7 λ^-2.339` (Tomasko et al. 2008a,
/// *Planet. Space Sci.* 56, 669, doi:10.1016/j.pss.2007.11.019, Table 3,
/// as reproduced in Tomasko & West 2009, "Aerosols in Titan's
/// Atmosphere", in *Titan from Cassini-Huygens*, ch. 12,
/// doi:10.1007/978-1-4020-9215-2_12, Fig. 12.4, p. 300): the factor and
/// the exponent.
const ABOVE_80_KM: (f64, f64) = (1.012e7, 2.339);

/// Source: the haze's optical depth between 30 and 80 km, `2.029e4
/// λ^-1.409`, λ in nm (Tomasko et al. 2008a, Table 3, as
/// [`ABOVE_80_KM`]).
const FROM_30_TO_80_KM: (f64, f64) = (2.029e4, 1.409);

/// Source: the haze's optical depth under 30 km, `627.0 λ^-0.9706`, λ in
/// nm (Tomasko et al. 2008a, Table 3, as [`ABOVE_80_KM`]).
const UNDER_30_KM: (f64, f64) = (627.0, 0.9706);

/// Source: the altitudes, km, that bound the three power laws, 30 and
/// 80 km (Tomasko et al. 2008a, Table 3, as [`ABOVE_80_KM`]). Within
/// each band under 80 km the cumulative extinction optical depth is
/// linear in altitude (Tomasko & West 2009, § 12.3, pp. 304-305).
const LAW_BOUNDS_KM: (f64, f64) = (30.0, 80.0);

/// Source: the scale height of the haze's optical depth above 80 km,
/// km, about 65 (Tomasko & West 2009, § 12.3, p. 304).
pub(super) const SCALE_HEIGHT_KM: f64 = 65.0;

/// Source: the haze's scale height above 350 km: 65 km up to 350 km,
/// falling linearly to 48 km at 400 km (Bézard, Vinatier & Achterberg
/// 2018, *Icarus* 302, 437, doi:10.1016/j.icarus.2017.11.034, § 3.1,
/// after Vinatier et al.'s limb profiles), held at 48 km above: the
/// altitudes where it starts and ends falling, km, and the scale height
/// it falls to, km.
const SCALE_HEIGHT_FALL: (f64, f64, f64) = (350.0, 400.0, 48.0);

/// Source: the altitude, km, above which the haze's single scattering
/// albedo is fixed; from it down to 80 km it varies linearly with
/// altitude, and under 80 km it takes one value (Tomasko & West 2009,
/// § 12.4, p. 306, the model of Fig. 12.19).
const ALBEDO_FIXED_ABOVE_KM: f64 = 144.0;

/// Source: Titan's pressure against altitude, (km, hPa), measured by
/// Huygens's HASI (Fulchignoni et al. 2005, *Nature* 438, 785,
/// doi:10.1038/nature04314; NASA PDS data set
/// HP-SSA-HASI-2-3-4-MISSION-V1.1, `HASI_L4_ATMO_PROFILE_DESCEN.TAB` to
/// 140 km and `HASI_L4_ATMO_PROFILE_ENTRY.TAB` above), each pressure
/// interpolated in `ln p` between the two rows of the table around its
/// altitude, rounded to four digits; the lowest row, 3 m up, at 0 km.
/// Between two points `ln p` is taken linear in altitude, which holds
/// the tables within 1.4 % (the 6 points of 0, 40, 80, 120, 200 and
/// 300 km alone erred by 21 % at 60 km).
const HASI_KM_HPA: [(f64, f64); 23] = [
    (0.0, 1466.45),
    (10.0, 875.1),
    (20.0, 497.4),
    (30.0, 272.1),
    (40.0, 145.3),
    (50.0, 77.42),
    (60.0, 42.12),
    (70.0, 25.72),
    (80.0, 17.79),
    (90.0, 12.86),
    (100.0, 9.511),
    (110.0, 7.114),
    (120.0, 5.403),
    (130.0, 4.155),
    (140.0, 3.222),
    (160.0, 1.940),
    (200.0, 0.7836),
    (250.0, 0.2731),
    (300.0, 0.09979),
    (350.0, 0.03710),
    (400.0, 0.01371),
    (500.0, 1.734e-3),
    (600.0, 2.808e-4),
];

/// Source: the haze's single scattering albedo, (µm, above 144 km,
/// under 80 km): to 1.59 µm digitized (within 0.004) from Tomasko &
/// West 2009, Fig. 12.19, p. 306 (Tomasko et al. 2008a's data; at
/// 0.94 µm the mean of the two values the figure shows above 144 km,
/// 0.970 and 0.955); one value for every altitude past it, digitized
/// (within 0.01) from the adopted curve of Hirtzig et al. 2013,
/// *Icarus* 226, 470, doi:10.1016/j.icarus.2013.05.033, Fig. 3, middle
/// panel (open copy HAL hal-00997595). Linear in the wavelength between
/// two points. That under 80 km holds from 0 to 80 km (Barnes et al.
/// 2018, *AJ* 156, 247, § 2.2).
const ALBEDO: [(f64, f64, f64); 34] = [
    (0.43, 0.820, 0.925),
    (0.49, 0.870, 0.945),
    (0.53, 0.900, 0.960),
    (0.55, 0.910, 0.968),
    (0.60, 0.919, 0.981),
    (0.63, 0.925, 0.989),
    (0.67, 0.932, 0.990),
    (0.75, 0.945, 0.993),
    (0.83, 0.960, 1.000),
    (0.94, 0.9625, 0.995),
    (1.08, 0.950, 0.990),
    (1.29, 0.940, 0.980),
    (1.59, 0.920, 0.960),
    (1.6, 0.92, 0.92),
    (1.7, 0.88, 0.88),
    (1.8, 0.85, 0.85),
    (1.9, 0.81, 0.81),
    (2.0, 0.78, 0.78),
    (2.2, 0.74, 0.74),
    (2.4, 0.70, 0.70),
    (2.6, 0.70, 0.70),
    (2.7, 0.50, 0.50),
    (2.8, 0.46, 0.46),
    (3.0, 0.45, 0.45),
    (3.2, 0.47, 0.47),
    (3.4, 0.50, 0.50),
    (3.6, 0.55, 0.55),
    (3.8, 0.59, 0.59),
    (4.0, 0.61, 0.61),
    (4.2, 0.61, 0.61),
    (4.4, 0.55, 0.55),
    (4.6, 0.41, 0.41),
    (4.8, 0.47, 0.47),
    (5.0, 0.50, 0.50),
];

/// Source: the haze's asymmetry factor, (µm, above 80 km, under 80 km),
/// computed from the phase functions of Tomasko & West 2009, Figs.
/// 12.20 (above 80 km) and 12.21 (under 80 km), p. 307, digitized
/// (within 0.03 above, 0.04 under). Linear in the wavelength between two
/// points; the switch is at 80 km.
const ASYMMETRY: [(f64, f64, f64); 8] = [
    (0.491, 0.745, 0.78),
    (0.600, 0.78, 0.81),
    (0.713, 0.79, 0.79),
    (0.822, 0.795, 0.79),
    (0.935, 0.805, 0.80),
    (1.078, 0.80, 0.79),
    (1.288, 0.795, 0.78),
    (1.583, 0.77, 0.745),
];

/// Definition: the step, km, of the grid the haze's shape above 80 km is
/// summed on (the trapezoid's error on an exponential of scale height
/// `H` is `(step / H)² / 12`, under 1.4e-6 here).
const STEP_KM: f64 = 0.25;

/// Definition: the top of that grid, km: the haze above it is under
/// 1e-8 of the column above 80 km (`e^-(270/65 + 0.89 + 800/48)`).
pub(super) const GRID_TOP_KM: f64 = 1200.0;

/// Definition: hectopascals in a bar.
const HPA_PER_BAR: f64 = 1000.0;

/// Definition: nanometres in a metre.
const NM_PER_M: f64 = 1e9;

/// Definition: micrometres in a metre.
const UM_PER_M: f64 = 1e6;

/// The haze's optics in one piece of a column and one band, delta-scaled
/// ([`delta_scaled`]): the optical depth it absorbs, the optical depth
/// it scatters, and that times its asymmetry factor.
pub(crate) type HazeOptics = [f32; 3];

/// The haze's optics of the pieces bounded by `bounds_bar` (the pressure
/// of each interface, bar, from the top down: 0 at the top, then the
/// base of each piece) in each of `bands` (as the shortwave takes them,
/// each band's `(550 nm / λ)⁴` first), times `strength`
/// ([`super::veils`]'s haze): band `i`'s piece `k` at `i * pieces + k`.
///
/// Calibration (C4 of Wiki study 87): on a world whose ground lies higher
/// in Titan's profile (a surface pressure under part of it) the haze
/// under the ground is cut; the haze ends at Titan's surface pressure,
/// so a thicker air holds none deeper. Calibration (C5): the haze above
/// the column's top lies in its top piece, as the air above it does.
pub(crate) fn haze_pieces(
    strength: f64,
    bands: &[(f64, f64)],
    bounds_bar: &[f64],
) -> Vec<HazeOptics> {
    let pieces = bounds_bar.len().saturating_sub(1);
    let shapes: Vec<Shape> = bounds_bar.iter().map(|&p| Shape::above(p)).collect();
    let mut out = Vec::with_capacity(bands.len() * pieces);
    for &(scale, _) in bands {
        let band = Band::at(lambda_m(scale));
        let mut top = band.above(&shapes[0]);
        for shape in &shapes[1..] {
            let base = band.above(shape);
            out.push(std::array::from_fn(|q| {
                (strength * (base[q] - top[q])).max(0.0) as f32
            }));
            top = base;
        }
    }
    out
}

/// Source: the ratio of the haze's volume extinction coefficient at
/// 1.583 µm, the longest wavelength DISR measured, to its absorption
/// coefficient at 160 cm⁻¹ (62.5 µm), about 70 (Anderson & Samuelson
/// 2011, *Icarus* 212, 762, doi:10.1016/j.icarus.2010.12.020, abstract
/// and § 6, Fig. 22: their CIRS profile at 15°S times 70 on DISR's at
/// 10°S, read in the NASA NTRS copy). The haze's infrared absorption at
/// 160 cm⁻¹ above 80 km is its extinction there at 1.583 µm
/// ([`INFRARED_REFERENCE_M`]) over this; under 80 km Anderson &
/// Samuelson's absorption at 77.5 km anchors it instead
/// ([`FAR_INFRARED_KM`]): the ratio there is about 220 (Wiki study 87
/// § 8).
const INFRARED_RATIO: f64 = 70.0;

/// Source: the altitude, km, of Anderson & Samuelson 2011's absorption
/// of Fig. 11 ([`FAR_INFRARED`]), 77.5 km at 15°S (§ 4 and the caption
/// of Fig. 11, read in the NASA NTRS copy). Under 80 km the haze's
/// absorption at 160 cm⁻¹ is that curve's there, 0.572 × 10⁻⁹ cm⁻¹,
/// across DISR's 30 to 80 km law, which spreads its extinction evenly
/// over those heights.
///
/// Calibration (C7 of Wiki study 87): under 30 km the absorption takes
/// DISR's extinction there times the ratio of the absorption to the
/// extinction at 77.5 km; no source measures it there.
const FAR_INFRARED_KM: f64 = 77.5;

/// Source: Titan's haze absorption at 1090 cm⁻¹ and 200 km, cm⁻¹,
/// 4.1 × 10⁻¹⁰ (Vinatier et al. 2015, *Icarus* 250, 95,
/// doi:10.1016/j.icarus.2014.11.019, Cassini CIRS at 30°S to 20°N in
/// 2010-2012, not opened; read in
/// Bézard, Vinatier & Achterberg 2018, *Icarus* 302, 437,
/// doi:10.1016/j.icarus.2017.11.034, § 3.2, HAL hal-01671603): the
/// anchor of the haze's shape past [`FAR_INFRARED`] ([`infrared_share`]).
const VINATIER_ABSORPTION: (f64, f64, f64) = (1090.0, 200.0, 4.1e-10);

/// Definition: km⁻¹ in 10⁻⁹ cm⁻¹ (10⁵ cm in a km).
const NANO_PER_CM_IN_PER_KM: f64 = 1e-4;

/// Definition: cm in a km.
const CM_PER_KM: f64 = 1e5;

/// Source: the wavelength, m, of the extinction [`INFRARED_RATIO`] is
/// to, DISR's 1.583 µm (Anderson & Samuelson 2011, § 6).
const INFRARED_REFERENCE_M: f64 = 1.583e-6;

/// Source: the wavenumber, cm⁻¹, of the absorption [`INFRARED_RATIO`] is
/// to, 160 (62.5 µm; Anderson & Samuelson 2011, § 6).
pub(super) const INFRARED_REFERENCE_CM: f64 = 160.0;

/// Source: the haze's volume absorption coefficient at 77.5 km and
/// 15°S, 10⁻⁹ cm⁻¹, against the wavenumber, cm⁻¹ (Anderson & Samuelson
/// 2011, Fig. 11, black curve; its shape holds at every height and
/// latitude they measured, § 4), digitized every 10 cm⁻¹ from the NTRS
/// copy's page 8 rendered at 4× (one pixel 0.73 cm⁻¹ and 0.0016; the read
/// is within 0.01 where the curve stands alone and 0.02 where the ice's
/// or the tholin's curve crosses it, against 1σ error bars of 0.05 to
/// 0.08). Under 30 cm⁻¹ the curve is at 0. Linear between two points;
/// only its shape is read ([`infrared_share`]).
const FAR_INFRARED: [(f64, f64); 55] = [
    (20.0, 0.0),
    (30.0, 0.01),
    (40.0, 0.075),
    (50.0, 0.21),
    (60.0, 0.335),
    (70.0, 0.457),
    (80.0, 0.487),
    (90.0, 0.506),
    (100.0, 0.541),
    (110.0, 0.553),
    (120.0, 0.579),
    (130.0, 0.612),
    (140.0, 0.632),
    (150.0, 0.606),
    (160.0, 0.572),
    (170.0, 0.529),
    (180.0, 0.482),
    (190.0, 0.425),
    (200.0, 0.426),
    (210.0, 0.423),
    (220.0, 0.445),
    (230.0, 0.418),
    (240.0, 0.397),
    (250.0, 0.386),
    (260.0, 0.385),
    (270.0, 0.381),
    (280.0, 0.381),
    (290.0, 0.384),
    (300.0, 0.389),
    (310.0, 0.41),
    (320.0, 0.44),
    (330.0, 0.482),
    (340.0, 0.451),
    (350.0, 0.444),
    (360.0, 0.422),
    (370.0, 0.419),
    (380.0, 0.387),
    (390.0, 0.416),
    (400.0, 0.436),
    (410.0, 0.436),
    (420.0, 0.45),
    (430.0, 0.458),
    (440.0, 0.516),
    (450.0, 0.511),
    (460.0, 0.52),
    (470.0, 0.54),
    (480.0, 0.554),
    (490.0, 0.558),
    (500.0, 0.55),
    (510.0, 0.67),
    (520.0, 0.736),
    (530.0, 0.69),
    (540.0, 0.707),
    (550.0, 0.685),
    (560.0, 0.725),
];

/// Source: Khare et al. 1984's optical constants of Titan tholin,
/// (µm, n, k), from 1.802 to 172.2 µm (*Icarus* 60, 127,
/// doi:10.1016/0019-1035(84)90142-8, Table I, in the digital copy
/// distributed with optool's additional data, file
/// `Khare1984-tholins/tholins-Khare1984.lnk`, read 2026-12-18), `n` and
/// `k` linear in `ln λ` between two rows.
const THOLIN: [(f64, f64, f64); 51] = [
    (1.802, 1.64, 0.0004),
    (1.813, 1.64, 0.0004),
    (1.823, 1.64, 0.0004),
    (1.873, 1.63, 0.0005),
    (2.019, 1.63, 0.0007),
    (2.214, 1.63, 0.0009),
    (2.393, 1.62, 0.0008),
    (2.403, 1.62, 0.0009),
    (2.422, 1.62, 0.0012),
    (2.695, 1.6, 0.0041),
    (2.743, 1.59, 0.011),
    (2.818, 1.58, 0.024),
    (2.938, 1.59, 0.06),
    (3.009, 1.61, 0.075),
    (3.246, 1.65, 0.056),
    (3.463, 1.65, 0.035),
    (3.668, 1.65, 0.021),
    (3.948, 1.64, 0.013),
    (4.217, 1.63, 0.01),
    (4.428, 1.61, 0.011),
    (4.492, 1.61, 0.014),
    (4.592, 1.61, 0.028),
    (4.626, 1.62, 0.027),
    (4.881, 1.61, 0.01),
    (5.166, 1.58, 0.0076),
    (5.253, 1.58, 0.0087),
    (5.438, 1.55, 0.011),
    (5.74, 1.48, 0.029),
    (5.848, 1.44, 0.07),
    (5.961, 1.43, 0.15),
    (6.326, 1.58, 0.28),
    (6.457, 1.64, 0.26),
    (6.666, 1.69, 0.22),
    (7.044, 1.69, 0.17),
    (7.653, 1.72, 0.13),
    (8.731, 1.71, 0.092),
    (10.51, 1.67, 0.075),
    (11.07, 1.66, 0.079),
    (11.7, 1.64, 0.097),
    (12.91, 1.67, 0.14),
    (14.42, 1.67, 0.17),
    (17.71, 1.74, 0.21),
    (18.23, 1.76, 0.21),
    (22.14, 1.8, 0.18),
    (31.0, 1.81, 0.14),
    (36.46, 1.81, 0.15),
    (56.35, 1.86, 0.19),
    (81.57, 1.93, 0.21),
    (121.5, 2.02, 0.19),
    (140.9, 2.03, 0.16),
    (172.2, 2.04, 0.16),
];

/// Source: the scale of Anderson & Samuelson 2011's tholin curve (Fig.
/// 11, dashed), 10⁻⁹ cm⁻¹: the small-particle absorption of Khare et
/// al.'s tholin ([`tholin`]) over its value at [`THOLIN_SCALE_CM`],
/// times this. Measured on the digitized figure: the dashed curve over
/// that ratio, its median in six spans from 50 to 600 cm⁻¹, 0.786 to
/// 0.800.
const THOLIN_SCALE: f64 = 0.793;

/// Definition: the wavenumber, cm⁻¹, of [`THOLIN_SCALE`]'s ratio, the
/// right edge of Anderson & Samuelson 2011's Fig. 11.
const THOLIN_SCALE_CM: f64 = 600.0;

/// The haze's infrared absorption at `nu_cm`, cm⁻¹, over its absorption
/// at 160 cm⁻¹ at the same height. The shape is Anderson & Samuelson
/// 2011's ([`FAR_INFRARED`]) up to its last point, 560 cm⁻¹, and Khare
/// et al.'s tholin in the small-particle limit past it ([`tholin`]),
/// which they show agrees with it from 400 to 600 cm⁻¹ (§ 4). Pure
/// absorption: no source gives the haze's single scattering albedo
/// there.
///
/// Calibration (C6 of Wiki study 87): past 560 cm⁻¹ the tholin's shape
/// is scaled by a factor linear in the wavenumber from Anderson &
/// Samuelson's ([`THOLIN_SCALE`]) at 560 cm⁻¹ to the one that gives
/// Vinatier et al.'s absorption at 1090 cm⁻¹ and 200 km
/// ([`VINATIER_ABSORPTION`]), held past it. The scale is continuous at
/// 560 cm⁻¹, the shape is not: the tholin there, scaled at 600 cm⁻¹,
/// lies 5.8 % above Anderson & Samuelson's last point (1.341 against
/// 1.267 of the value at 160 cm⁻¹), inside their Fig. 11's error bars;
/// past 5549 cm⁻¹ (1.802 µm) the tholin holds its first row.
/// Titan's haze has no measured shape from 600 to 1500 cm⁻¹ in the
/// sources read (Vinatier et al. 2012's was not reached).
pub(crate) fn infrared_share(nu_cm: f64) -> f64 {
    let last = FAR_INFRARED[FAR_INFRARED.len() - 1].0;
    let at_160 = far_infrared(INFRARED_REFERENCE_CM);
    if nu_cm <= last {
        return far_infrared(nu_cm) / at_160;
    }
    let (anchor_cm, anchor_km, anchor) = VINATIER_ABSORPTION;
    let from = THOLIN_SCALE / tholin(THOLIN_SCALE_CM);
    let to = anchor / (at_km(anchor_km) / CM_PER_KM) * at_160 / tholin(anchor_cm);
    let share = ((nu_cm - last) / (anchor_cm - last)).min(1.0);
    (from + share * (to - from)) * tholin(nu_cm) / at_160
}

/// [`FAR_INFRARED`] at `nu_cm`, linear between two points, its end
/// points held past them.
fn far_infrared(nu_cm: f64) -> f64 {
    // Not `numeric::bracket_clamped`: on a node (50 cm⁻¹, a bin's centre)
    // it takes the node's value where this takes the segment below at
    // weight 1, one rounding apart, and the engines are pinned on this one.
    let (first, last) = (FAR_INFRARED[0], FAR_INFRARED[FAR_INFRARED.len() - 1]);
    if nu_cm <= first.0 {
        return first.1;
    }
    if nu_cm >= last.0 {
        return last.1;
    }
    let at = FAR_INFRARED
        .windows(2)
        .position(|w| nu_cm <= w[1].0)
        .unwrap_or(0);
    let (a, b) = (FAR_INFRARED[at], FAR_INFRARED[at + 1]);
    a.1 + (nu_cm - a.0) / (b.0 - a.0) * (b.1 - a.1)
}

/// The small-particle absorption of Khare et al.'s tholin at `nu_cm`, up
/// to a constant: `ν Im((m² − 1)/(m² + 2))`, `6 n k ν / ((n² − k² + 2)² +
/// 4 n² k²)` with `m = n + i k` ([`THOLIN`], held at its ends), the
/// Rayleigh limit of Mie theory (Bohren & Huffman 1983, *Absorption and
/// Scattering of Light by Small Particles*, ch. 5), the curve Anderson &
/// Samuelson 2011 draw (its shape checked against their dashed curve,
/// [`THOLIN_SCALE`]).
fn tholin(nu_cm: f64) -> f64 {
    let um = 1e4 / nu_cm; // Definition: µm from cm⁻¹, 10⁴ µm in a cm.
    let at = bracket_clamped(THOLIN.len(), |i| THOLIN[i].0, um, |x| x);
    let (a, b) = (THOLIN[at.lo], THOLIN[at.hi]);
    // Linear in `ln um`, written `ln(um / a) / ln(b / a)` rather than as
    // `numeric::bracket_log`'s difference of logarithms: the rounding the
    // engines are pinned on.
    let f = if at.lo == at.hi {
        0.0
    } else {
        (um / a.0).ln() / (b.0 / a.0).ln()
    };
    let (n, k) = (lerp(a.1, b.1, f), lerp(a.2, b.2, f));
    let real = n * n - k * k + 2.0;
    let imaginary = 2.0 * n * k;
    3.0 * imaginary * nu_cm / (real * real + imaginary * imaginary)
}

/// The haze's absorption at 160 cm⁻¹ per unit `ln p` at `p_bar`, times
/// `strength` ([`super::veils`]'s haze): its absorption per km of
/// altitude ([`at_km`]) times the km per unit `ln p` of Titan's profile
/// there ([`HASI_KM_HPA`]). None at or under Titan's surface pressure
/// (C4 of Wiki study 87). [`infrared_share`] spreads it on the
/// wavenumbers.
pub(crate) fn infrared_per_ln_p(strength: f64, p_bar: f64) -> f64 {
    if strength <= 0.0 || p_bar <= 0.0 || p_bar * HPA_PER_BAR >= HASI_KM_HPA[0].1 {
        return 0.0;
    }
    let ln_p = (p_bar * HPA_PER_BAR).ln();
    let at = segment(ln_p);
    let ((z0, p0), (z1, p1)) = (HASI_KM_HPA[at], HASI_KM_HPA[at + 1]);
    let km_per_ln_p = (z1 - z0) / (p0 / p1).ln();
    strength * at_km(altitude_km(p_bar)) * km_per_ln_p
}

/// Source: the nitrile ice cloud's mass extinction coefficient, a
/// Gaussian in altitude peaking at 87.5 km with a full width at half
/// maximum of 18.8 km, (km, km): Anderson & Samuelson 2011's at 15°S
/// (a cloud "centered at an altitude of about 90 km", their Eq. 5), as
/// Bézard, Vinatier & Achterberg 2018 (*Icarus* 302, 437,
/// doi:10.1016/j.icarus.2017.11.034, § 3.2) take it. Heights are Titan's
/// ([`HASI_KM_HPA`]), as the aerosol's.
const ICE_CLOUD_KM: (f64, f64) = (87.5, 18.8);

/// Calibration: C10 of Wiki study 87, the ice cloud's normal optical
/// depth at 160 cm⁻¹ for a haze of strength 1, 0.0054: Anderson &
/// Samuelson 2011's at 15°S, as Bézard et al. 2018 (§ 3.2) take it. It
/// stands for Titan's global mean, which no source gives (the cloud is
/// about three times thicker at 62°N, Anderson & Samuelson's abstract).
const ICE_DEPTH: f64 = 0.0054;

/// Source: the nitrile ice cloud's volume absorption coefficient at 15°S,
/// 10⁻⁹ cm⁻¹, against the wavenumber, cm⁻¹ (Anderson & Samuelson 2011,
/// Fig. 11, the ice's curve; Fig. 15 sets it against HCN and HC₃N ices),
/// digitized by eye on a 2× crop of the NTRS copy (within 0.02). Linear
/// between two points; only its shape is read ([`ice_share`]).
///
/// Calibration (C9 of Wiki study 87): the curve stops at its minimum,
/// 323 cm⁻¹, nothing past it: Bézard et al. 2018 (§ 3.2) find the ice
/// "significant in the range 90-290 cm⁻¹"; the figure's 0.1 from 330 to
/// 560 cm⁻¹ lies inside its error bars.
const ICE_SHAPE: [(f64, f64); 16] = [
    (72.0, 0.0),
    (84.4, 0.147),
    (95.2, 0.211),
    (113.3, 0.304),
    (124.2, 0.410),
    (135.0, 0.495),
    (157.0, 0.530),
    (171.2, 0.491),
    (185.7, 0.418),
    (200.2, 0.329),
    (223.7, 0.199),
    (243.7, 0.167),
    (265.4, 0.126),
    (287.1, 0.122),
    (308.8, 0.098),
    (323.3, 0.062),
];

/// The nitrile ice's infrared absorption at `nu_cm`, cm⁻¹, over its
/// absorption at 160 cm⁻¹ ([`ICE_SHAPE`]); none outside the curve.
pub(crate) fn ice_share(nu_cm: f64) -> f64 {
    let curve = |nu: f64| {
        let Some(at) = ICE_SHAPE
            .windows(2)
            .position(|w| nu >= w[0].0 && nu <= w[1].0)
        else {
            return 0.0;
        };
        let (a, b) = (ICE_SHAPE[at], ICE_SHAPE[at + 1]);
        a.1 + (nu - a.0) / (b.0 - a.0) * (b.1 - a.1)
    };
    curve(nu_cm) / curve(INFRARED_REFERENCE_CM)
}

/// The nitrile ice cloud's absorption at 160 cm⁻¹ per unit `ln p` at
/// `p_bar`, times `strength` ([`super::veils`]'s haze): the mass
/// extinction of [`ICE_CLOUD_KM`] at Titan's heights times the pressure
/// (the mass above a level is `p / g`), scaled to sum to [`ICE_DEPTH`]
/// over Titan's profile. None at or under Titan's surface pressure, as the
/// aerosol's ([`infrared_per_ln_p`]).
///
/// Calibration (C11 of Wiki study 87): linear in the haze's strength, as
/// the aerosol; no source ties the nitrile ice to the methane.
pub(crate) fn ice_per_ln_p(strength: f64, p_bar: f64) -> f64 {
    if strength <= 0.0 || p_bar <= 0.0 || p_bar * HPA_PER_BAR >= HASI_KM_HPA[0].1 {
        return 0.0;
    }
    let whole = *ICE_ABOVE.1.last().expect("a node");
    strength * ICE_DEPTH * ice_kernel(p_bar) / whole
}

/// The ice's mass extinction at `p_bar` (a Gaussian of Titan's height,
/// 1 at its peak) times the pressure, bar.
fn ice_kernel(p_bar: f64) -> f64 {
    let (peak, width) = ICE_CLOUD_KM;
    // Definition: a Gaussian's full width at half maximum is 2 √(2 ln 2) σ.
    let sigma = width / (2.0 * (2.0 * std::f64::consts::LN_2).sqrt());
    let x = (altitude_km(p_bar) - peak) / sigma;
    (-x * x / 2.0).exp() * p_bar
}

/// The haze's absorption at 160 cm⁻¹ above `p_bar`, times `strength`: the
/// column of [`infrared_per_ln_p`] over every level higher in Titan's
/// profile, `∫ at_km dz` from the level's height up (the whole of it at
/// and under Titan's surface pressure). Each law of [`at_km`] summed
/// over the heights above: above 80 km the share of the column above
/// 80 km ([`SHAPE`]) that lies higher, under it the even spread of each
/// law under 80 km.
pub(crate) fn infrared_above(strength: f64, p_bar: f64) -> f64 {
    if strength <= 0.0 {
        return 0.0;
    }
    let [under_30, from_30, above_80] = Band::at(INFRARED_REFERENCE_M).depth;
    let (low, high) = LAW_BOUNDS_KM;
    let shape = Shape::above(p_bar);
    let anchor = far_infrared(INFRARED_REFERENCE_CM) * NANO_PER_CM_IN_PER_KM;
    let per_extinction = anchor * (high - low) / from_30;
    strength
        * (above_80 * shape.above_80 / INFRARED_RATIO
            + per_extinction * (from_30 * shape.from_30 + under_30 * shape.under_30))
}

/// The nitrile ice's absorption at 160 cm⁻¹ above `p_bar`, times
/// `strength`: the column of [`ice_per_ln_p`] over every level higher in
/// Titan's profile, read linearly in `ln p` from [`ICE_ABOVE`] (the whole
/// of it at and under Titan's surface pressure).
pub(crate) fn ice_above(strength: f64, p_bar: f64) -> f64 {
    if strength <= 0.0 || p_bar <= 0.0 {
        return 0.0;
    }
    let (step, above) = &*ICE_ABOVE;
    let top = HASI_KM_HPA[HASI_KM_HPA.len() - 1].1;
    let x = (p_bar * HPA_PER_BAR / top).ln() / step;
    let last = above.len() - 1;
    let sum = if x <= 0.0 {
        0.0
    } else if x >= last as f64 {
        above[last]
    } else {
        let j = x.floor() as usize;
        above[j] + (x - j as f64) * (above[j + 1] - above[j])
    };
    strength * ICE_DEPTH * sum / above[last]
}

/// Definition: `∫ ice_kernel d ln p` from the top of Titan's profile
/// ([`HASI_KM_HPA`]) down to each node of a grid of
/// `GRID_TOP_KM / STEP_KM` steps even in `ln p` down to its surface, the
/// midpoint sum of its steps from the top, with the step in `ln p`; its
/// last value is the whole profile's.
static ICE_ABOVE: LazyLock<(f64, Vec<f64>)> = LazyLock::new(|| {
    let (bottom, top) = (HASI_KM_HPA[0].1, HASI_KM_HPA[HASI_KM_HPA.len() - 1].1);
    let steps = (GRID_TOP_KM / STEP_KM) as usize;
    let h = (bottom / top).ln() / steps as f64;
    let mut above = Vec::with_capacity(steps + 1);
    let mut sum = 0.0;
    above.push(sum);
    for i in 0..steps {
        sum += ice_kernel(top / HPA_PER_BAR * ((i as f64 + 0.5) * h).exp()) * h;
        above.push(sum);
    }
    (h, above)
});

/// The haze's absorption at 160 cm⁻¹ per km at `z` km: above 80 km
/// DISR's extinction at 1.583 µm there (the law above 80 km by its scale
/// heights) over [`INFRARED_RATIO`]; under it, Anderson & Samuelson's
/// at [`FAR_INFRARED_KM`] times DISR's extinction there over that at
/// 77.5 km (each law under 80 km spread evenly over its heights).
fn at_km(z: f64) -> f64 {
    let [under_30, from_30, above_80] = Band::at(INFRARED_REFERENCE_M).depth;
    let (low, high) = LAW_BOUNDS_KM;
    if z >= high {
        return above_80 * (-heights_above_80(z)).exp() / SHAPE.0 / INFRARED_RATIO;
    }
    let anchor = far_infrared(INFRARED_REFERENCE_CM) * NANO_PER_CM_IN_PER_KM;
    let at_anchor = from_30 / (high - low);
    debug_assert!(FAR_INFRARED_KM > low && FAR_INFRARED_KM < high);
    let extinction = if z < low { under_30 / low } else { at_anchor };
    anchor * extinction / at_anchor
}

/// The haze's vertical extinction optical depth at `lambda_m`, m, above
/// the altitude `z_km` of Titan's profile, for a haze of strength 1.
pub(super) fn depth_above(lambda_m: f64, z_km: f64) -> f64 {
    let [under_30, from_30, above_80] = Band::at(lambda_m).depth;
    let shape = Shape::at_km(z_km);
    under_30 * shape.under_30 + from_30 * shape.from_30 + above_80 * shape.above_80
}

/// The wavelength, m, of a band whose Rayleigh scale is `scale`, the
/// inverse of `starlight::rayleigh_scale`.
fn lambda_m(scale: f64) -> f64 {
    REFERENCE_M / scale.powf(0.25)
}

/// The altitude, km, of a pressure in Titan's profile ([`HASI_KM_HPA`]),
/// `ln p` linear in altitude between two points and past the last two;
/// 0 at and over the surface pressure, infinite at none.
pub(super) fn altitude_km(p_bar: f64) -> f64 {
    if p_bar <= 0.0 {
        return f64::INFINITY;
    }
    let ln_p = (p_bar * HPA_PER_BAR).ln();
    let (first_km, first_hpa) = HASI_KM_HPA[0];
    if ln_p >= first_hpa.ln() {
        return first_km;
    }
    let at = segment(ln_p);
    let ((z0, p0), (z1, p1)) = (HASI_KM_HPA[at], HASI_KM_HPA[at + 1]);
    z0 + (z1 - z0) * (ln_p - p0.ln()) / (p1.ln() - p0.ln())
}

/// The index of the first of the two points of [`HASI_KM_HPA`] around
/// `ln_p` (`ln` of hPa), the last two past the top.
fn segment(ln_p: f64) -> usize {
    HASI_KM_HPA
        .windows(2)
        .position(|w| ln_p >= w[1].1.ln())
        .unwrap_or(HASI_KM_HPA.len() - 2)
}

/// `∫ dz / H` from 80 km to `z` km (`z` ≥ 80): the haze's optical depth
/// per km at `z` is `e` to minus it, times its value at 80 km.
fn heights_above_80(z: f64) -> f64 {
    let (fall_from, fall_to, top_h) = SCALE_HEIGHT_FALL;
    let base = LAW_BOUNDS_KM.1;
    if z <= fall_from {
        return (z - base) / SCALE_HEIGHT_KM;
    }
    let slope = (top_h - SCALE_HEIGHT_KM) / (fall_to - fall_from);
    let falling = |z: f64| {
        (fall_from - base) / SCALE_HEIGHT_KM
            + ((SCALE_HEIGHT_KM + slope * (z - fall_from)) / SCALE_HEIGHT_KM).ln() / slope
    };
    if z <= fall_to {
        falling(z)
    } else {
        falling(fall_to) + (z - fall_to) / top_h
    }
}

/// The share of the column above 80 km's albedo gradient at `z` km: 0 at
/// 80 km and under, 1 at [`ALBEDO_FIXED_ABOVE_KM`] and over.
fn gradient(z: f64) -> f64 {
    ((z - LAW_BOUNDS_KM.1) / (ALBEDO_FIXED_ABOVE_KM - LAW_BOUNDS_KM.1)).clamp(0.0, 1.0)
}

/// Definition: the haze's shape above 80 km on the grid of [`STEP_KM`]
/// from 80 km up: `∫ e^(−∫dz/H) dz` from 80 km up, km, and at each node the share of
/// the column above 80 km that lies above it, and the same weighted by
/// [`gradient`].
static SHAPE: LazyLock<(f64, Vec<[f64; 2]>)> = LazyLock::new(|| {
    let base = LAW_BOUNDS_KM.1;
    let nodes = ((GRID_TOP_KM - base) / STEP_KM).round() as usize + 1;
    let z = |j: usize| base + j as f64 * STEP_KM;
    let rate = |j: usize| (-heights_above_80(z(j))).exp();
    let mut above = vec![[0.0; 2]; nodes];
    for j in (0..nodes - 1).rev() {
        let (a, b) = (rate(j), rate(j + 1));
        let half = 0.5 * STEP_KM;
        above[j] = [
            above[j + 1][0] + half * (a + b),
            above[j + 1][1] + half * (a * gradient(z(j)) + b * gradient(z(j + 1))),
        ];
    }
    let whole = above[0][0];
    (
        whole,
        above.iter().map(|[a, b]| [a / whole, b / whole]).collect(),
    )
});

/// Where a pressure lies in the haze: the shares of the two bands under
/// 80 km above it, the share of the column above 80 km above it, and
/// that weighted by the albedo's [`gradient`].
#[derive(Clone, Copy, Debug, PartialEq)]
struct Shape {
    under_30: f64,
    from_30: f64,
    above_80: f64,
    gradient: f64,
}

impl Shape {
    /// The shape of the haze above `p_bar` (see [`Shape`]).
    fn above(p_bar: f64) -> Shape {
        Shape::at_km(altitude_km(p_bar))
    }

    /// The shape of the haze above the altitude `z` km.
    fn at_km(z: f64) -> Shape {
        let (low, high) = LAW_BOUNDS_KM;
        let shape = &SHAPE.1;
        let x = ((z - high) / STEP_KM).max(0.0);
        let [above_80, gradient] = if x >= (shape.len() - 1) as f64 {
            [0.0; 2]
        } else {
            let j = x.floor() as usize;
            let f = x - j as f64;
            let (a, b) = (shape[j], shape[j + 1]);
            [a[0] + f * (b[0] - a[0]), a[1] + f * (b[1] - a[1])]
        };
        Shape {
            under_30: ((low - z) / low).clamp(0.0, 1.0),
            from_30: ((high - z) / (high - low)).clamp(0.0, 1.0),
            above_80,
            gradient,
        }
    }
}

/// The haze in one band: the optical depths of its three laws (under
/// 30 km, 30 to 80 km, above 80 km), its single scattering albedo above
/// [`ALBEDO_FIXED_ABOVE_KM`] and under 80 km, and its asymmetry factor
/// above and under 80 km.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Band {
    depth: [f64; 3],
    albedo: (f64, f64),
    asymmetry: (f64, f64),
}

impl Band {
    /// The haze at the wavelength `lambda_m`, m.
    ///
    /// Calibration (C3 of Wiki study 87): the three power laws are taken
    /// over the band model's whole range, 0.2 to 5 µm, past the
    /// wavelengths DISR measured (355 nm to 1.58 µm in Tomasko & West
    /// 2009, Figs. 12.15 to 12.18).
    fn at(lambda_m: f64) -> Band {
        let nm = lambda_m.clamp(FROM_M, TO_M) * NM_PER_M;
        let law = |(a, b): (f64, f64)| a * nm.powf(-b);
        let um = lambda_m * UM_PER_M;
        Band {
            depth: [law(UNDER_30_KM), law(FROM_30_TO_80_KM), law(ABOVE_80_KM)],
            albedo: table(&ALBEDO, um),
            asymmetry: table(&ASYMMETRY, um),
        }
    }

    /// The haze above a pressure of shape `shape`, delta-scaled
    /// ([`delta_scaled`]): `[absorbed, scattered, scattered × g]`.
    fn above(&self, shape: &Shape) -> [f64; 3] {
        let [under_30, from_30, above_80] = self.depth;
        let (albedo_high, albedo_low) = self.albedo;
        let (g_high, g_low) = self.asymmetry;
        let low = delta_scaled(albedo_low, g_low);
        let (base, top) = (
            delta_scaled(albedo_low, g_high),
            delta_scaled(albedo_high, g_high),
        );
        let low_depth = under_30 * shape.under_30 + from_30 * shape.from_30;
        std::array::from_fn(|q| {
            low[q] * low_depth
                + above_80 * (base[q] * shape.above_80 + (top[q] - base[q]) * shape.gradient)
        })
    }
}

/// The linear interpolation in `um` of a table of (µm, above, under),
/// increasing in µm.
///
/// Calibration (C1 and C2 of Wiki study 87): outside the table each value
/// keeps its end's: the single scattering albedo under 0.43 µm its value
/// at 0.43 µm, the asymmetry factor under 0.491 µm its value at
/// 0.491 µm and past 1.583 µm its value at 1.583 µm.
fn table(rows: &[(f64, f64, f64)], um: f64) -> (f64, f64) {
    let at = bracket_clamped(rows.len(), |i| rows[i].0, um, |x| x);
    let (a, b) = (rows[at.lo], rows[at.hi]);
    (lerp(a.1, b.1, at.weight), lerp(a.2, b.2, at.weight))
}

/// Per unit of optical depth of a haze of single scattering albedo
/// `omega` and asymmetry factor `g`, delta-scaled: `[1 − ω, ω (1 − g²),
/// ω g (1 − g)]`, what it absorbs, what it scatters and that times its
/// scaled asymmetry factor `g / (1 + g)`. The delta-Eddington scaling of
/// Joseph, Wiscombe & Weinman 1976 (*J. Atmos. Sci.* 33, 2452,
/// doi:10.1175/1520-0469(1976)033<2452:TDEAFR>2.0.CO;2): `f = g²`, the
/// forward peak, is taken as not scattered; written in ecRad's extensive
/// form (`delta_eddington_extensive`, `radiation_delta_eddington.h`,
/// read 2026-12-18), applied to the aerosol alone before it is mixed with
/// the gases (`add_aerosol_optics`, `radiation_aerosol_optics.F90`,
/// ecRad's default `do_sw_delta_scaling_with_gases = .false.`: the
/// Rayleigh phase function has no forward peak). The absorption is
/// unchanged by it. All three are linear in `ω`, so that a mean over
/// heights is the mean of each.
fn delta_scaled(omega: f64, g: f64) -> [f64; 3] {
    [1.0 - omega, omega * (1.0 - g * g), omega * g * (1.0 - g)]
}
