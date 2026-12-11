//! The molar heat capacity of each gas of the air at a temperature: its
//! ideal-gas `Cp` column in the NIST-JANAF Thermochemical Tables (Chase
//! 1998), linear in temperature between the printed rows, held at the
//! 100 K row below the tables and at the 6000 K row above them (study 45,
//! § 2, the user's choice; `docs/science/gas-heat-capacity.md`, "In the
//! app"). Argon, whose column is 20.786 J mol⁻¹ K⁻¹ on every row, keeps
//! its constant ([`super::AR_HEAT_CAPACITY`]).

use crate::units::Kelvin;

/// Definition: the standard reference temperature of the JANAF tables,
/// 298.15 K (Chase 1998), a row of every table: where each gas's heat
/// capacity was held before issue #828, and where Earth's reference air
/// of the energy balance's diffusion still reads it.
pub const STANDARD_TEMPERATURE: Kelvin = Kelvin(298.15);

/// A gas of the air whose heat capacity moves with temperature: every gas
/// of [`super::PartialPressures`] but argon.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HeatGas {
    /// Nitrogen, N₂ (JANAF N-023).
    N2,
    /// Carbon dioxide, CO₂ (JANAF C-095).
    Co2,
    /// Methane, CH₄ (JANAF C-067).
    Ch4,
    /// Ammonia, NH₃ (JANAF H-083).
    Nh3,
    /// Sulphur dioxide, SO₂ (JANAF O-034).
    So2,
    /// Oxygen, O₂ (JANAF O-029).
    O2,
    /// Water vapour, H₂O (JANAF H-064).
    H2o,
}

impl HeatGas {
    /// The gas's rows, `(T, Cp)` in K and J mol⁻¹ K⁻¹, rising in `T`.
    fn rows(self) -> &'static [(f64, f64)] {
        match self {
            Self::N2 => &N2_ROWS,
            Self::Co2 => &CO2_ROWS,
            Self::Ch4 => &CH4_ROWS,
            Self::Nh3 => &NH3_ROWS,
            Self::So2 => &SO2_ROWS,
            Self::O2 => &O2_ROWS,
            Self::H2o => &H2O_ROWS,
        }
    }
}

/// Molar heat capacity of `gas` at `temperature_k`, J/(mol·K): its JANAF
/// `Cp` column, linear in temperature between the two rows around it.
/// A temperature on a row returns the row as printed. Under the tables'
/// first row (100 K), a NaN included, the 100 K row is held; over their
/// last (6000 K), the 6000 K row (study 45, § 2; the departures this
/// makes are in `docs/science/gas-heat-capacity.md`, "Where it departs
/// from the science").
pub fn molar_heat_capacity(gas: HeatGas, temperature_k: f64) -> f64 {
    let rows = gas.rows();
    let (bottom, low) = rows[0];
    let (top, high) = rows[rows.len() - 1];
    if temperature_k.is_nan() || temperature_k <= bottom {
        return low;
    }
    if temperature_k >= top {
        return high;
    }
    // The first row at or over `t`: past the first, before the last's end.
    let i = rows.partition_point(|&(t, _)| t < temperature_k);
    let (t1, c1) = rows[i];
    if t1 <= temperature_k {
        return c1;
    }
    let (t0, c0) = rows[i - 1];
    c0 + (c1 - c0) * (temperature_k - t0) / (t1 - t0)
}

/// Source: the ideal-gas heat capacity of nitrogen, N₂, `(T, Cp)` in K and
/// J mol⁻¹ K⁻¹, every row of the `Cp` column from 100 to 6000 K as
/// printed (Chase 1998, *NIST-JANAF Thermochemical Tables*, 4th ed., J.
/// Phys. Chem. Ref. Data Monograph 9, table N-023,
/// <https://janaf.nist.gov/tables/N-023.txt>, read 2026-11-30).
const N2_ROWS: [(f64, f64); 64] = [
    (100.0, 29.104),
    (200.0, 29.107),
    (250.0, 29.111),
    (298.15, 29.124),
    (300.0, 29.125),
    (350.0, 29.165),
    (400.0, 29.249),
    (450.0, 29.387),
    (500.0, 29.580),
    (600.0, 30.110),
    (700.0, 30.754),
    (800.0, 31.433),
    (900.0, 32.090),
    (1000.0, 32.697),
    (1100.0, 33.241),
    (1200.0, 33.723),
    (1300.0, 34.147),
    (1400.0, 34.518),
    (1500.0, 34.843),
    (1600.0, 35.128),
    (1700.0, 35.378),
    (1800.0, 35.600),
    (1900.0, 35.796),
    (2000.0, 35.971),
    (2100.0, 36.126),
    (2200.0, 36.268),
    (2300.0, 36.395),
    (2400.0, 36.511),
    (2500.0, 36.616),
    (2600.0, 36.713),
    (2700.0, 36.801),
    (2800.0, 36.883),
    (2900.0, 36.959),
    (3000.0, 37.030),
    (3100.0, 37.096),
    (3200.0, 37.158),
    (3300.0, 37.216),
    (3400.0, 37.271),
    (3500.0, 37.323),
    (3600.0, 37.373),
    (3700.0, 37.420),
    (3800.0, 37.465),
    (3900.0, 37.508),
    (4000.0, 37.550),
    (4100.0, 37.590),
    (4200.0, 37.629),
    (4300.0, 37.666),
    (4400.0, 37.702),
    (4500.0, 37.738),
    (4600.0, 37.773),
    (4700.0, 37.808),
    (4800.0, 37.843),
    (4900.0, 37.878),
    (5000.0, 37.912),
    (5100.0, 37.947),
    (5200.0, 37.981),
    (5300.0, 38.013),
    (5400.0, 38.046),
    (5500.0, 38.080),
    (5600.0, 38.116),
    (5700.0, 38.154),
    (5800.0, 38.193),
    (5900.0, 38.234),
    (6000.0, 38.276),
];

/// Source: the ideal-gas heat capacity of carbon dioxide, CO₂, `(T, Cp)` in K and
/// J mol⁻¹ K⁻¹, every row of the `Cp` column from 100 to 6000 K as
/// printed (Chase 1998, *NIST-JANAF Thermochemical Tables*, 4th ed., J.
/// Phys. Chem. Ref. Data Monograph 9, table C-095,
/// <https://janaf.nist.gov/tables/C-095.txt>, read 2026-11-30).
const CO2_ROWS: [(f64, f64); 61] = [
    (100.0, 29.208),
    (200.0, 32.359),
    (298.15, 37.129),
    (300.0, 37.221),
    (400.0, 41.325),
    (500.0, 44.627),
    (600.0, 47.321),
    (700.0, 49.564),
    (800.0, 51.434),
    (900.0, 52.999),
    (1000.0, 54.308),
    (1100.0, 55.409),
    (1200.0, 56.342),
    (1300.0, 57.137),
    (1400.0, 57.802),
    (1500.0, 58.379),
    (1600.0, 58.886),
    (1700.0, 59.317),
    (1800.0, 59.701),
    (1900.0, 60.049),
    (2000.0, 60.350),
    (2100.0, 60.622),
    (2200.0, 60.865),
    (2300.0, 61.086),
    (2400.0, 61.287),
    (2500.0, 61.471),
    (2600.0, 61.647),
    (2700.0, 61.802),
    (2800.0, 61.952),
    (2900.0, 62.095),
    (3000.0, 62.229),
    (3100.0, 62.347),
    (3200.0, 62.462),
    (3300.0, 62.573),
    (3400.0, 62.681),
    (3500.0, 62.785),
    (3600.0, 62.884),
    (3700.0, 62.980),
    (3800.0, 63.074),
    (3900.0, 63.166),
    (4000.0, 63.254),
    (4100.0, 63.341),
    (4200.0, 63.426),
    (4300.0, 63.509),
    (4400.0, 63.588),
    (4500.0, 63.667),
    (4600.0, 63.745),
    (4700.0, 63.823),
    (4800.0, 63.893),
    (4900.0, 63.968),
    (5000.0, 64.046),
    (5100.0, 64.128),
    (5200.0, 64.220),
    (5300.0, 64.312),
    (5400.0, 64.404),
    (5500.0, 64.496),
    (5600.0, 64.588),
    (5700.0, 64.680),
    (5800.0, 64.772),
    (5900.0, 64.865),
    (6000.0, 64.957),
];

/// Source: the ideal-gas heat capacity of methane, CH₄, `(T, Cp)` in K and
/// J mol⁻¹ K⁻¹, every row of the `Cp` column from 100 to 6000 K as
/// printed (Chase 1998, *NIST-JANAF Thermochemical Tables*, 4th ed., J.
/// Phys. Chem. Ref. Data Monograph 9, table C-067,
/// <https://janaf.nist.gov/tables/C-067.txt>, read 2026-11-30).
const CH4_ROWS: [(f64, f64); 64] = [
    (100.0, 33.258),
    (200.0, 33.473),
    (250.0, 34.216),
    (298.15, 35.639),
    (300.0, 35.708),
    (350.0, 37.874),
    (400.0, 40.500),
    (450.0, 43.374),
    (500.0, 46.342),
    (600.0, 52.227),
    (700.0, 57.794),
    (800.0, 62.932),
    (900.0, 67.601),
    (1000.0, 71.795),
    (1100.0, 75.529),
    (1200.0, 78.833),
    (1300.0, 81.744),
    (1400.0, 84.305),
    (1500.0, 86.556),
    (1600.0, 88.537),
    (1700.0, 90.283),
    (1800.0, 91.824),
    (1900.0, 93.188),
    (2000.0, 94.399),
    (2100.0, 95.477),
    (2200.0, 96.439),
    (2300.0, 97.301),
    (2400.0, 98.075),
    (2500.0, 98.772),
    (2600.0, 99.401),
    (2700.0, 99.971),
    (2800.0, 100.489),
    (2900.0, 100.960),
    (3000.0, 101.389),
    (3100.0, 101.782),
    (3200.0, 102.143),
    (3300.0, 102.474),
    (3400.0, 102.778),
    (3500.0, 103.060),
    (3600.0, 103.319),
    (3700.0, 103.560),
    (3800.0, 103.783),
    (3900.0, 103.990),
    (4000.0, 104.183),
    (4100.0, 104.363),
    (4200.0, 104.531),
    (4300.0, 104.688),
    (4400.0, 104.834),
    (4500.0, 104.972),
    (4600.0, 105.101),
    (4700.0, 105.223),
    (4800.0, 105.337),
    (4900.0, 105.445),
    (5000.0, 105.546),
    (5100.0, 105.642),
    (5200.0, 105.733),
    (5300.0, 105.818),
    (5400.0, 105.899),
    (5500.0, 105.976),
    (5600.0, 106.049),
    (5700.0, 106.118),
    (5800.0, 106.184),
    (5900.0, 106.247),
    (6000.0, 106.306),
];

/// Source: the ideal-gas heat capacity of ammonia, NH₃, `(T, Cp)` in K and
/// J mol⁻¹ K⁻¹, every row of the `Cp` column from 100 to 6000 K as
/// printed (Chase 1998, *NIST-JANAF Thermochemical Tables*, 4th ed., J.
/// Phys. Chem. Ref. Data Monograph 9, table H-083,
/// <https://janaf.nist.gov/tables/H-083.txt>, read 2026-11-30).
const NH3_ROWS: [(f64, f64); 61] = [
    (100.0, 33.284),
    (200.0, 33.757),
    (298.15, 35.652),
    (300.0, 35.701),
    (400.0, 38.716),
    (500.0, 42.048),
    (600.0, 45.293),
    (700.0, 48.354),
    (800.0, 51.235),
    (900.0, 53.948),
    (1000.0, 56.491),
    (1100.0, 58.859),
    (1200.0, 61.048),
    (1300.0, 63.057),
    (1400.0, 64.893),
    (1500.0, 66.564),
    (1600.0, 68.079),
    (1700.0, 69.452),
    (1800.0, 70.695),
    (1900.0, 71.818),
    (2000.0, 72.833),
    (2100.0, 73.751),
    (2200.0, 74.581),
    (2300.0, 75.330),
    (2400.0, 76.009),
    (2500.0, 76.626),
    (2600.0, 77.174),
    (2700.0, 77.672),
    (2800.0, 78.132),
    (2900.0, 78.529),
    (3000.0, 78.902),
    (3100.0, 79.228),
    (3200.0, 79.521),
    (3300.0, 79.785),
    (3400.0, 80.011),
    (3500.0, 80.216),
    (3600.0, 80.400),
    (3700.0, 80.550),
    (3800.0, 80.684),
    (3900.0, 80.793),
    (4000.0, 80.881),
    (4100.0, 80.956),
    (4200.0, 81.006),
    (4300.0, 81.048),
    (4400.0, 81.065),
    (4500.0, 81.073),
    (4600.0, 81.057),
    (4700.0, 81.032),
    (4800.0, 80.990),
    (4900.0, 80.931),
    (5000.0, 80.856),
    (5100.0, 80.751),
    (5200.0, 80.751),
    (5300.0, 80.751),
    (5400.0, 80.751),
    (5500.0, 80.751),
    (5600.0, 80.751),
    (5700.0, 80.751),
    (5800.0, 80.751),
    (5900.0, 80.751),
    (6000.0, 80.751),
];

/// Source: the ideal-gas heat capacity of sulphur dioxide, SO₂, `(T, Cp)` in K and
/// J mol⁻¹ K⁻¹, every row of the `Cp` column from 100 to 6000 K as
/// printed (Chase 1998, *NIST-JANAF Thermochemical Tables*, 4th ed., J.
/// Phys. Chem. Ref. Data Monograph 9, table O-034,
/// <https://janaf.nist.gov/tables/O-034.txt>, read 2026-11-30).
const SO2_ROWS: [(f64, f64); 61] = [
    (100.0, 33.526),
    (200.0, 36.372),
    (298.15, 39.878),
    (300.0, 39.945),
    (400.0, 43.493),
    (500.0, 46.576),
    (600.0, 49.049),
    (700.0, 50.961),
    (800.0, 52.434),
    (900.0, 53.580),
    (1000.0, 54.484),
    (1100.0, 55.204),
    (1200.0, 55.794),
    (1300.0, 56.279),
    (1400.0, 56.689),
    (1500.0, 57.036),
    (1600.0, 57.338),
    (1700.0, 57.601),
    (1800.0, 57.831),
    (1900.0, 58.040),
    (2000.0, 58.229),
    (2100.0, 58.400),
    (2200.0, 58.555),
    (2300.0, 58.702),
    (2400.0, 58.840),
    (2500.0, 58.965),
    (2600.0, 59.086),
    (2700.0, 59.199),
    (2800.0, 59.308),
    (2900.0, 59.413),
    (3000.0, 59.513),
    (3100.0, 59.609),
    (3200.0, 59.706),
    (3300.0, 59.794),
    (3400.0, 59.881),
    (3500.0, 59.969),
    (3600.0, 60.053),
    (3700.0, 60.137),
    (3800.0, 60.216),
    (3900.0, 60.296),
    (4000.0, 60.375),
    (4100.0, 60.450),
    (4200.0, 60.530),
    (4300.0, 60.605),
    (4400.0, 60.676),
    (4500.0, 60.752),
    (4600.0, 60.823),
    (4700.0, 60.894),
    (4800.0, 60.969),
    (4900.0, 61.036),
    (5000.0, 61.107),
    (5100.0, 61.178),
    (5200.0, 61.250),
    (5300.0, 61.317),
    (5400.0, 61.388),
    (5500.0, 61.455),
    (5600.0, 61.522),
    (5700.0, 61.588),
    (5800.0, 61.655),
    (5900.0, 61.727),
    (6000.0, 61.793),
];

/// Source: the ideal-gas heat capacity of oxygen, O₂, `(T, Cp)` in K and
/// J mol⁻¹ K⁻¹, every row of the `Cp` column from 100 to 6000 K as
/// printed (Chase 1998, *NIST-JANAF Thermochemical Tables*, 4th ed., J.
/// Phys. Chem. Ref. Data Monograph 9, table O-029,
/// <https://janaf.nist.gov/tables/O-029.txt>, read 2026-11-30).
const O2_ROWS: [(f64, f64); 64] = [
    (100.0, 29.106),
    (200.0, 29.126),
    (250.0, 29.201),
    (298.15, 29.376),
    (300.0, 29.385),
    (350.0, 29.694),
    (400.0, 30.106),
    (450.0, 30.584),
    (500.0, 31.091),
    (600.0, 32.090),
    (700.0, 32.981),
    (800.0, 33.733),
    (900.0, 34.355),
    (1000.0, 34.870),
    (1100.0, 35.300),
    (1200.0, 35.667),
    (1300.0, 35.988),
    (1400.0, 36.277),
    (1500.0, 36.544),
    (1600.0, 36.796),
    (1700.0, 37.040),
    (1800.0, 37.277),
    (1900.0, 37.510),
    (2000.0, 37.741),
    (2100.0, 37.969),
    (2200.0, 38.195),
    (2300.0, 38.419),
    (2400.0, 38.639),
    (2500.0, 38.856),
    (2600.0, 39.068),
    (2700.0, 39.276),
    (2800.0, 39.478),
    (2900.0, 39.674),
    (3000.0, 39.864),
    (3100.0, 40.048),
    (3200.0, 40.225),
    (3300.0, 40.395),
    (3400.0, 40.559),
    (3500.0, 40.716),
    (3600.0, 40.868),
    (3700.0, 41.013),
    (3800.0, 41.154),
    (3900.0, 41.289),
    (4000.0, 41.421),
    (4100.0, 41.549),
    (4200.0, 41.674),
    (4300.0, 41.798),
    (4400.0, 41.920),
    (4500.0, 42.042),
    (4600.0, 42.164),
    (4700.0, 42.287),
    (4800.0, 42.413),
    (4900.0, 42.542),
    (5000.0, 42.675),
    (5100.0, 42.813),
    (5200.0, 42.956),
    (5300.0, 43.105),
    (5400.0, 43.262),
    (5500.0, 43.426),
    (5600.0, 43.599),
    (5700.0, 43.781),
    (5800.0, 43.973),
    (5900.0, 44.175),
    (6000.0, 44.387),
];

/// Source: the ideal-gas heat capacity of water vapour, H₂O, `(T, Cp)` in K and
/// J mol⁻¹ K⁻¹, every row of the `Cp` column from 100 to 6000 K as
/// printed (Chase 1998, *NIST-JANAF Thermochemical Tables*, 4th ed., J.
/// Phys. Chem. Ref. Data Monograph 9, table H-064,
/// <https://janaf.nist.gov/tables/H-064.txt>, read 2026-11-30).
const H2O_ROWS: [(f64, f64); 61] = [
    (100.0, 33.299),
    (200.0, 33.349),
    (298.15, 33.590),
    (300.0, 33.596),
    (400.0, 34.262),
    (500.0, 35.226),
    (600.0, 36.325),
    (700.0, 37.495),
    (800.0, 38.721),
    (900.0, 39.987),
    (1000.0, 41.268),
    (1100.0, 42.536),
    (1200.0, 43.768),
    (1300.0, 44.945),
    (1400.0, 46.054),
    (1500.0, 47.090),
    (1600.0, 48.050),
    (1700.0, 48.935),
    (1800.0, 49.749),
    (1900.0, 50.496),
    (2000.0, 51.180),
    (2100.0, 51.823),
    (2200.0, 52.408),
    (2300.0, 52.947),
    (2400.0, 53.444),
    (2500.0, 53.904),
    (2600.0, 54.329),
    (2700.0, 54.723),
    (2800.0, 55.089),
    (2900.0, 55.430),
    (3000.0, 55.748),
    (3100.0, 56.044),
    (3200.0, 56.323),
    (3300.0, 56.583),
    (3400.0, 56.828),
    (3500.0, 57.058),
    (3600.0, 57.276),
    (3700.0, 57.480),
    (3800.0, 57.675),
    (3900.0, 57.859),
    (4000.0, 58.033),
    (4100.0, 58.199),
    (4200.0, 58.357),
    (4300.0, 58.507),
    (4400.0, 58.650),
    (4500.0, 58.787),
    (4600.0, 58.918),
    (4700.0, 59.044),
    (4800.0, 59.164),
    (4900.0, 59.275),
    (5000.0, 59.390),
    (5100.0, 59.509),
    (5200.0, 59.628),
    (5300.0, 59.746),
    (5400.0, 59.864),
    (5500.0, 59.982),
    (5600.0, 60.100),
    (5700.0, 60.218),
    (5800.0, 60.335),
    (5900.0, 60.453),
    (6000.0, 60.571),
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::balance::EARTH_DRY_AIR;
    use crate::constants::MARS_SURFACE_GRAVITY;
    use crate::radiation::gases::{AR_HEAT_CAPACITY, PartialPressures};
    use crate::radiation::test_points::{TITAN_GRAVITY, VENUS_GRAVITY};
    use crate::units::Kelvin;

    /// Source: the temperatures, K, of the columns of the table of
    /// `docs/science/gas-heat-capacity.md` ("The tables").
    const PAGE_TEMPERATURES: [f64; 6] = [100.0, 200.0, 298.15, 500.0, 1000.0, 2000.0];

    /// Source: the table of `docs/science/gas-heat-capacity.md` ("The
    /// tables"), J mol⁻¹ K⁻¹ at [`PAGE_TEMPERATURES`], each gas's row as
    /// printed there (Chase 1998, NIST-JANAF tables C-095, N-023, O-029,
    /// C-067, H-083, O-034 and H-064).
    const PAGE_TABLE: [(HeatGas, [f64; 6]); 7] = [
        (
            HeatGas::Co2,
            [29.208, 32.359, 37.129, 44.627, 54.308, 60.350],
        ),
        (
            HeatGas::N2,
            [29.104, 29.107, 29.124, 29.580, 32.697, 35.971],
        ),
        (
            HeatGas::O2,
            [29.106, 29.126, 29.376, 31.091, 34.870, 37.741],
        ),
        (
            HeatGas::Ch4,
            [33.258, 33.473, 35.639, 46.342, 71.795, 94.399],
        ),
        (
            HeatGas::Nh3,
            [33.284, 33.757, 35.652, 42.048, 56.491, 72.833],
        ),
        (
            HeatGas::So2,
            [33.526, 36.372, 39.878, 46.576, 54.484, 58.229],
        ),
        (
            HeatGas::H2o,
            [33.299, 33.349, 33.590, 35.226, 41.268, 51.180],
        ),
    ];

    /// Source: argon's row of the same table, 20.786 J mol⁻¹ K⁻¹ at every
    /// temperature (Chase 1998, NIST-JANAF table Ar-001).
    const PAGE_ARGON: f64 = 20.786;

    #[test]
    fn rows_are_returned_as_printed() {
        for (gas, row) in PAGE_TABLE {
            for (t, expected) in PAGE_TEMPERATURES.into_iter().zip(row) {
                assert_eq!(molar_heat_capacity(gas, t), expected, "{gas:?} at {t} K");
            }
        }
        assert_eq!(AR_HEAT_CAPACITY, PAGE_ARGON);
    }

    /// Source: rows of the JANAF tables off the page's columns, J mol⁻¹
    /// K⁻¹: N₂ at 250 K, 29.111 (N-023), O₂ at 300 K, 29.385 (O-029),
    /// CO₂ at 300 K, 37.221 (C-095), CH₄ at 450 K, 43.374 (C-067)
    /// (Chase 1998, read 2026-11-30).
    const OFF_PAGE_ROWS: [(HeatGas, f64, f64); 4] = [
        (HeatGas::N2, 250.0, 29.111),
        (HeatGas::O2, 300.0, 29.385),
        (HeatGas::Co2, 300.0, 37.221),
        (HeatGas::Ch4, 450.0, 43.374),
    ];

    /// Source: CO₂'s rows at 100, 200, 298.15 and 300 K, `(T, Cp)` in K
    /// and J mol⁻¹ K⁻¹ (Chase 1998, NIST-JANAF table C-095, read
    /// 2026-11-30).
    const CO2_LOW_ROWS: [(f64, f64); 4] = [
        (100.0, 29.208),
        (200.0, 32.359),
        (298.15, 37.129),
        (300.0, 37.221),
    ];

    /// A temperature on a row returns the row, not a blend with its
    /// neighbour; between two rows the value is linear in temperature
    /// (CO₂ at 150 K, midway between C-095's 100 and 200 K rows); and the
    /// two rows 1.85 K apart, 298.15 and 300 K, bound a finite value
    /// between them (Review Focus 1 and 3 of the plan).
    #[test]
    fn a_row_is_its_value_and_close_rows_blend() {
        for (gas, t, expected) in OFF_PAGE_ROWS {
            assert_eq!(molar_heat_capacity(gas, t), expected, "{gas:?} at {t} K");
        }
        let [(t100, c100), (t200, c200), (_, c298), (_, c300)] = CO2_LOW_ROWS;
        let mid = molar_heat_capacity(HeatGas::Co2, (t100 + t200) / 2.0);
        assert!((mid - (c100 + c200) / 2.0).abs() < 1e-12, "{mid}");
        let between = molar_heat_capacity(HeatGas::Co2, 299.0);
        assert!(between > c298 && between < c300, "{between}");
    }

    /// Every table starts at 100 K, ends at 6000 K and rises strictly in
    /// temperature: no interval of zero width to divide by.
    #[test]
    fn every_table_rises_from_100_to_6000_k() {
        for (gas, _) in PAGE_TABLE {
            let rows = gas.rows();
            assert_eq!(rows[0].0, TABLE_BOTTOM_K, "{gas:?}");
            assert_eq!(rows[rows.len() - 1].0, TABLE_TOP_K, "{gas:?}");
            assert!(rows.windows(2).all(|w| w[0].0 < w[1].0), "{gas:?}");
        }
    }

    /// Definition: the bottom and top of the JANAF tables as the app reads
    /// them, K.
    const TABLE_BOTTOM_K: f64 = 100.0;
    /// Definition: see [`TABLE_BOTTOM_K`].
    const TABLE_TOP_K: f64 = 6000.0;

    /// Source: each gas's 6000 K row, J mol⁻¹ K⁻¹ (Chase 1998, NIST-JANAF
    /// tables N-023, C-095, C-067, H-083, O-034, O-029 and H-064, read
    /// 2026-11-30).
    const TOP_ROWS: [(HeatGas, f64); 7] = [
        (HeatGas::N2, 38.276),
        (HeatGas::Co2, 64.957),
        (HeatGas::Ch4, 106.306),
        (HeatGas::Nh3, 80.751),
        (HeatGas::So2, 61.793),
        (HeatGas::O2, 44.387),
        (HeatGas::H2o, 60.571),
    ];

    /// Definition: temperatures under the tables, K, a NaN among them: each
    /// takes the 100 K row (Review Focus 2 of the plan).
    const UNDER: [f64; 4] = [50.0, 0.0, -1.0, f64::NAN];

    /// Definition: temperatures over the tables, K: each takes the 6000 K
    /// row.
    const OVER: [f64; 2] = [7000.0, f64::INFINITY];

    #[test]
    fn outside_the_table_holds_the_end_rows() {
        for (gas, row) in PAGE_TABLE {
            for t in UNDER {
                assert_eq!(molar_heat_capacity(gas, t), row[0], "{gas:?} at {t} K");
            }
        }
        for (gas, top) in TOP_ROWS {
            for t in OVER {
                assert_eq!(molar_heat_capacity(gas, t), top, "{gas:?} at {t} K");
            }
        }
    }

    use crate::constants::METRES_PER_KILOMETRE;

    /// Pure CO₂ at 200 K: 735.3 J kg⁻¹ K⁻¹ and, with Mars's mean surface
    /// gravity, 3.73 m s⁻² ([`MARS_SURFACE_GRAVITY`], NASA Mars Fact
    /// Sheet), a dry lapse of 5.07 K/km (`docs/science/
    /// gas-heat-capacity.md`, "Check values", derived), where Forget et al.
    /// 2013 take 735.9 and 5.05.
    #[test]
    fn mars_dry_lapse_matches_forget_2013() {
        /// Source: the page's derived check values, `c_p` J kg⁻¹ K⁻¹ and
        /// lapse K/km, each with half its last printed digit.
        const PAGE: ((f64, f64), (f64, f64)) = ((735.3, 0.05), (5.07, 0.005));
        /// Source: Forget et al. 2013 (Icarus 222, 81), `c_p` = 735.9 J
        /// kg⁻¹ K⁻¹ for CO₂, within 0.1 % (their temperature unstated).
        const FORGET: (f64, f64) = (735.9, 1e-3);
        /// Source: the page's Mars temperature for the check, K.
        const MARS_K: f64 = 200.0;
        let co2 = PartialPressures {
            co2: 1.0,
            ..PartialPressures::default()
        };
        let cp = co2.dry_heat_capacity(Kelvin(MARS_K));
        let lapse = MARS_SURFACE_GRAVITY.0 / cp * METRES_PER_KILOMETRE;
        println!("Mars: c_p {cp:.2} J/(kg K), {lapse:.3} K/km");
        let ((page_cp, cp_within), (page_lapse, lapse_within)) = PAGE;
        assert!((cp - page_cp).abs() <= cp_within, "{cp}");
        assert!((lapse - page_lapse).abs() <= lapse_within, "{lapse}");
        assert!((cp / FORGET.0 - 1.0).abs() <= FORGET.1, "{cp}");
    }

    /// Pure N₂ at Titan's 94 K, held at its 100 K row, with Titan's 1.354
    /// m s⁻² ([`TITAN_GRAVITY`], NASA Saturnian Satellite Fact Sheet):
    /// 1.30 K/km (the page, derived), against Voyager 1's 1.31 (Charnay &
    /// Lebonnois 2012).
    #[test]
    fn titan_dry_lapse_matches_voyager() {
        /// Source: the page's derived lapse, K/km, with half its last digit.
        const PAGE: (f64, f64) = (1.30, 0.005);
        /// Source: Voyager 1's radio occultation, "close to the dry
        /// adiabatic value (−1.31 K km⁻¹) below 3.5 km" (Charnay &
        /// Lebonnois 2012), within its last digit.
        const VOYAGER: (f64, f64) = (1.31, 0.01);
        /// Source: Titan's surface temperature, 93.65 K, measured by the
        /// Huygens probe (Fulchignoni et al. 2005, Nature 438, 785;
        /// `docs/science/atmospheres.md`): under the tables' 100 K.
        const TITAN_K: f64 = 93.65;
        let n2 = PartialPressures {
            n2: 1.0,
            ..PartialPressures::default()
        };
        let lapse = TITAN_GRAVITY.0 / n2.dry_heat_capacity(Kelvin(TITAN_K)) * METRES_PER_KILOMETRE;
        println!("Titan: {lapse:.4} K/km");
        assert!((lapse - PAGE.0).abs() <= PAGE.1, "{lapse}");
        assert!((lapse - VOYAGER.0).abs() <= VOYAGER.1, "{lapse}");
    }

    /// Pure CO₂ at Venus's 737 K: 1142 J kg⁻¹ K⁻¹, 3 % under VIRA's 1181,
    /// and with Venus's 8.87 m s⁻² ([`VENUS_GRAVITY`], NASA Venus Fact
    /// Sheet) 7.8 K/km (the page, derived).
    #[test]
    fn venus_near_surface_lapse() {
        /// Source: the page's derived `c_p`, J kg⁻¹ K⁻¹, and lapse, K/km,
        /// each with half its last printed digit.
        const PAGE: ((f64, f64), (f64, f64)) = ((1142.0, 0.5), (7.8, 0.05));
        /// Source: VIRA's near-surface heat capacity, 1181 J kg⁻¹ K⁻¹
        /// (Seiff et al. 1985 through Lebonnois et al. 2010, § 2), which
        /// the page puts 3 % over the ideal gas's, to half its last digit.
        const VIRA: (f64, f64, f64) = (1181.0, 0.03, 0.005);
        /// Source: Venus's mean surface temperature, 737 K (NASA Venus Fact
        /// Sheet), as the page's check reads it.
        const VENUS_K: f64 = 737.0;
        let co2 = PartialPressures {
            co2: 1.0,
            ..PartialPressures::default()
        };
        let cp = co2.dry_heat_capacity(Kelvin(VENUS_K));
        let lapse = VENUS_GRAVITY.0 / cp * METRES_PER_KILOMETRE;
        println!("Venus: c_p {cp:.2} J/(kg K), {lapse:.3} K/km");
        let ((page_cp, cp_within), (page_lapse, lapse_within)) = PAGE;
        assert!((cp - page_cp).abs() <= cp_within, "{cp}");
        assert!((lapse - page_lapse).abs() <= lapse_within, "{lapse}");
        let (vira, under, within) = VIRA;
        assert!((1.0 - cp / vira - under).abs() <= within, "{cp}");
    }

    /// Source: a Venus-like air, 96.5 % CO₂ and 3.5 % N₂ by volume (NASA
    /// Venus Fact Sheet), at 737 K, J kg⁻¹ K⁻¹, worked by hand from the
    /// JANAF rows, with a tolerance of 0.01:
    ///
    /// ```text
    /// CO₂ (C-095): 49.564 + 0.37 (51.434 − 49.564) = 50.25590 J/(mol K)
    /// N₂ (N-023):  30.754 + 0.37 (31.433 − 30.754) = 31.00523
    /// mixture:     0.965 × 50.25590 + 0.035 × 31.00523 = 49.58213
    /// molar mass:  0.965 × 44.009 + 0.035 × 28.014 = 43.44918 g/mol
    /// c_p:         49.58213 / 43.44918e-3 = 1141.152 J/(kg K)
    /// ```
    ///
    /// (0.37 = (737 − 700) / (800 − 700), between the 700 and 800 K rows.)
    const VENUS_MIX_CP: (f64, f64) = (1141.152, 0.01);

    /// Source: the Venus-like air of [`VENUS_MIX_CP`], bar by volume, and
    /// its temperature, K.
    const VENUS_MIX: (f64, f64, f64) = (0.965, 0.035, 737.0);

    #[test]
    fn a_co2_and_n2_mixture_at_737_k_is_worked_by_hand() {
        let (co2, n2, t) = VENUS_MIX;
        let air = PartialPressures {
            co2,
            n2,
            ..PartialPressures::default()
        };
        let cp = air.dry_heat_capacity(Kelvin(t));
        let (expected, within) = VENUS_MIX_CP;
        assert!((cp - expected).abs() <= within, "{cp}");
    }

    /// Source: the three-gas air of Lemmon et al. 2000, Table 3: mole
    /// fractions 0.7812 of N₂, 0.2096 of O₂ and 0.0092 of argon, taken as
    /// partial pressures of a 1 bar air (*J. Phys. Chem. Ref. Data* 29,
    /// 331, doi:10.1063/1.1285884).
    const LEMMON_AIR: PartialPressures = PartialPressures {
        n2: 0.7812,
        co2: 0.0,
        h2o: 0.0,
        ch4: 0.0,
        nh3: 0.0,
        so2: 0.0,
        o2: 0.2096,
        ar: 0.0092,
    };

    /// Source: the ideal-gas heat capacity of that air, J kg⁻¹ K⁻¹, at
    /// the JANAF rows of 298.15 and 300 K: Lemmon et al. 2000's eq. 18
    /// with the coefficients of Table 12 (p. 345), times their R, 8.314 510
    /// J mol⁻¹ K⁻¹, over their molar mass of air, 28.9586 g/mol (fixed points of air, p. 334),
    /// evaluated to 0.001.
    const LEMMON_CP: [(f64, f64); 2] = [(298.15, 1004.925), (300.0, 1005.014)];

    /// Definition: how far the model's capacity may sit from Lemmon's,
    /// J kg⁻¹ K⁻¹: one unit of the JANAF tables' last digit, 0.001 J mol⁻¹
    /// K⁻¹, over 28.9586 g/mol (0.035), plus the abridged atomic weights'
    /// half digit on the air's molar mass, 0.001 038 g/mol, times 1005 over
    /// 28.9586 (0.036), plus half the last digit of [`LEMMON_CP`], 0.0005.
    const LEMMON_TOLERANCE: f64 = 0.072;

    /// The model mixes the JANAF capacities of N₂, O₂ and argon by mass as
    /// Lemmon et al. 2000 mix theirs (eq. 14): on their air, at the rows
    /// where JANAF needs no interpolation, it gives their eq. 18.
    #[test]
    fn earth_air_mixes_as_lemmon() {
        for (t, page) in LEMMON_CP {
            let cp = LEMMON_AIR.dry_heat_capacity(Kelvin(t));
            println!("Lemmon's air at {t} K: {cp:.4} against {page}");
            assert!((cp - page).abs() <= LEMMON_TOLERANCE, "{cp} at {t} K");
        }
    }

    /// The model's Earth dry air ([`EARTH_DRY_AIR`]) moves by 0.035 %
    /// between 288 and 298.15 K (the page, "Check values", derived). Its
    /// 1004.35 and 1004.70 J kg⁻¹ K⁻¹ there are printed, not asserted: they
    /// are the code's own output, and every gas's capacity is held against
    /// the JANAF tables above.
    #[test]
    fn earth_air_barely_moves() {
        /// Source: the page's derived change, 0.035 %, with half its last
        /// digit.
        const PAGE_CHANGE: (f64, f64) = (3.5e-4, 5e-6);
        /// Source: Earth's mean surface temperature of the page's check,
        /// 288 K, and the tables' standard temperature, 298.15 K.
        const TEMPERATURES: (f64, f64) = (288.0, 298.15);
        let (mean, standard) = TEMPERATURES;
        let at_mean = EARTH_DRY_AIR.dry_heat_capacity(Kelvin(mean));
        let at_standard = EARTH_DRY_AIR.dry_heat_capacity(Kelvin(standard));
        let change = 1.0 - at_mean / at_standard;
        println!("Earth: {at_mean:.3} and {at_standard:.3} J/(kg K), {change:.6}");
        assert!((change - PAGE_CHANGE.0).abs() <= PAGE_CHANGE.1, "{change}");
    }
}
