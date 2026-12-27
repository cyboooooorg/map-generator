//! The shortwave on RFMIP's clear-sky field against the line-by-line
//! reference: how the sunlight the air absorbs responds to CO₂ and to
//! water on 51 sunlit ERA-Interim profiles (Pincus et al. 2016), against
//! LBLRTM's fluxes. The profiles are `crates/science/data/rfmip-profiles.tsv`
//! (CC BY-SA 4.0, built by `tools/rfmip-shortwave`, provenance in
//! `crates/science/data/RFMIP.md`); the references' responses are quoted
//! below as cited values (their flux files are CC BY-NC-SA 4.0).
//!
//! The total is not compared: the reference holds ozone, O₂, CH₄ and N₂O,
//! which the column lacks (#653); a difference between two experiments
//! that change only CO₂, or only water, cancels them. Each site's column
//! is lit by the beam at its own zenith angle, as the reference's
//! (`crates/science/data/rfmip-sun.tsv`), its layers closed with PIFM's
//! two-stream (`shortwave::pifm`), under the table's Sun.
//!
//! The heating at each level is compared above 200 hPa, where ozone heats
//! the stratosphere: there the columns hold each site's ozone at every
//! level (from `crates/science/data/rfmip-longwave.tsv`), against
//! LBLRTM's global-mean heating in the same layers, quoted as cited
//! values from the published means of Pincus et al. 2020.

use crate::constants::{DAY, SOLAR_EFFECTIVE_TEMPERATURE, STANDARD_GRAVITY};
use crate::radiation::column::Levels;
use crate::radiation::gases::PartialPressures;
use crate::radiation::ozone::CM2_PER_M2;
use crate::radiation::rayleigh::rayleigh_depth_550;
use crate::radiation::shortwave::{Air, Paths};
use crate::radiation::spectrum::Level;
use crate::radiation::starlight::{SOLAR_METALLICITY, star_bands};
use crate::radiation::test_points::EARTH_AIR;

/// The field (see the module's documentation).
const TABLE: &str = include_str!("../../data/rfmip-profiles.tsv");

/// The Sun at each sunlit site of the field: its index, the cosine of
/// its zenith angle and the total solar irradiance (see
/// `crates/science/data/RFMIP.md`).
const SUN: &str = include_str!("../../data/rfmip-sun.tsv");

/// The ozone of each of the field's 100 sites (see
/// `crates/science/data/RFMIP.md`): its `L` rows hold, at each of the
/// same 61 levels, the ozone as mol per mol of dry air.
const LONGWAVE: &str = include_str!("../../data/rfmip-longwave.tsv");

/// Source: study 46 § 1 (Wiki `46-column-upper-atmosphere`): the heat
/// capacity of air, J/(kg K), with which the study and the line-by-line
/// references' heating rates are formed, `(g / c_p) ΔF_net / Δp`.
const HEATING_CP_J_KG_K: f64 = 1004.0;

/// Source: the global-mean clear-sky shortwave heating of LBLRTM 12.8 on
/// RFMIP-IRF's field at present day, K/day, in each layer whose top lies
/// above 200 hPa but the top one (above 0.2 hPa), from the top down: its
/// top and base, hPa, and its heating. Derived, as study 46 § 1 derived
/// them, from Pincus et al. 2020's published global means (*J. Geophys.
/// Res. Atmos.* 125, e2020JD033483, doi:10.1029/2020JD033483;
/// `sw-lbl-models.nc` of `RobertPincus/rfmip-benchmark-paper-figures` at
/// `76f2bff4`, realization `LBLRTM-12-8-p1-f1`, experiment `PD`, which
/// weight the 100 sites with the night sites as zero): `(g / c_p)
/// ΔF_net / Δp` between the file's levels `plev`, with `F_net = rsd −
/// rsu`, g = 9.80665 m/s² and c_p = 1004 J/(kg K), times 86 400 s; the
/// bounds to six significant digits, the heatings to four decimals. The
/// fluxes themselves are not committed (CC BY-NC-SA 4.0, see
/// `crates/science/data/RFMIP.md`). The field's 61 levels, from the
/// surface up, put the top of the first row at level 59 and the base of
/// the last at level 30.
const LBLRTM_HEATING_K_DAY: [(f64, f64, f64); 29] = [
    (0.2, 0.384253, 6.4563),
    (0.384253, 0.636478, 8.1983),
    (0.636478, 0.95637, 9.1040),
    (0.95637, 1.34483, 9.1075),
    (1.34483, 1.80584, 8.3742),
    (1.80584, 2.34779, 7.2152),
    (2.34779, 2.98496, 6.0440),
    (2.98496, 3.73972, 5.0723),
    (3.73972, 4.64618, 4.3050),
    (4.64618, 5.75651, 3.6734),
    (5.75651, 7.13218, 3.1613),
    (7.13218, 8.8366, 2.7499),
    (8.8366, 10.9483, 2.4191),
    (10.9483, 13.5647, 2.0856),
    (13.5647, 16.8064, 1.8084),
    (16.8064, 20.8227, 1.5092),
    (20.8227, 25.7989, 1.2274),
    (25.7989, 31.9642, 0.9696),
    (31.9642, 39.6029, 0.7523),
    (39.6029, 49.0671, 0.5841),
    (49.0671, 60.1802, 0.4400),
    (60.1802, 73.0663, 0.3320),
    (73.0663, 87.7253, 0.2549),
    (87.7253, 104.216, 0.2104),
    (104.216, 122.564, 0.1860),
    (122.564, 142.764, 0.1797),
    (142.764, 164.787, 0.1911),
    (164.787, 188.588, 0.2205),
    (188.588, 214.103, 0.2582),
];

/// Calibration: the bound on the mean absolute error of the column's
/// heating against LBLRTM's over the 29 layers whose top lies above 200
/// hPa (the top layer, above 0.2 hPa, where LBLRTM and RFM-DISORT differ by
/// a factor of 2.7, left out), 0.15 K/day, set against Wiki study 52's
/// measured departure, not fitted: with the field's top piece cut
/// ([`TOP_PIECE_LEVELS`]) the column measured 0.079 K/day (0.223 uncut,
/// study 52 § 4), and RFM-DISORT is 0.066 from LBLRTM (study 46 § 1).
/// The bound is about twice the measurement. Searched and not found: a
/// published bound on a band model's stratospheric shortwave heating
/// (`docs/science/radiative-transfer.md`, "Calibration of the heating's
/// bounds").
const HEATING_MAE_K_DAY: f64 = 0.15;

/// Calibration: how far above LBLRTM the heating of the layer from 0.956
/// to 1.345 hPa may be, as a share, 5 %, set against Wiki study 52's
/// measured departure, not fitted: with the field's top piece cut the
/// layer reads +0.45 % (study 52 § 4). Three known departures, of either
/// sign, each under 4 %: the field's layer holds 3.6 % more ozone than
/// RFMIP's (its layers moved to the levels and laid back), which can raise
/// the heating by at most that share; O₂'s Herzberg continuum, which
/// LBLRTM has and the column lacks (−0.4 %, study 52 § 3); and the two
/// line-by-line codes' spread (RFM-DISORT −0.5 %, study 46 § 1). The
/// bound is the user's decision of 2026-12-04
/// (`docs/science/radiative-transfer.md`, "Calibration of the heating's
/// bounds").
const STRATOPAUSE_OVER: f64 = 0.05;

/// Calibration: how far under LBLRTM the same layer may be, as a share,
/// 5 %, for the same reasons as [`STRATOPAUSE_OVER`] (Wiki study 52, § 4;
/// `docs/science/radiative-transfer.md`, "Calibration of the heating's
/// bounds").
const STRATOPAUSE_UNDER: f64 = 0.05;

/// Calibration: the levels the test adds inside the field's top piece,
/// even in `ln p` (`cut_top_piece`; 8 levels, 9 sub-pieces). Wiki study
/// 52, § 4, measured the 1 hPa layer at 9.148 K/day with 8 and 9.169
/// with 32 (LBLRTM 9.107), and the mean absolute error above 200 hPa at
/// 0.079 and 0.081 K/day: 8 is converged to 0.2 %, where the uncut piece
/// gave 8.248 and 0.223.
const TOP_PIECE_LEVELS: usize = 8;

/// Definition: the top of the layer the stratopause's heating is compared
/// on, hPa: the row of [`LBLRTM_HEATING_K_DAY`] around 1 hPa (LBLRTM
/// 9.107 K/day).
const STRATOPAUSE_LAYER_TOP_HPA: f64 = 0.95637;

/// Definition: Pascals per bar, a unit conversion.
const PA_PER_BAR: f64 = 1e5;

/// Definition: Pascals per hectopascal, a unit conversion.
const PA_PER_HPA: f64 = 100.0;

/// Definition: mole fraction per ppmv, a unit conversion.
const PER_PPMV: f64 = 1e-6;

/// Definition: the index of the present-day experiment in the RFMIP
/// files (`expt`, named by their `expt_label`).
const PRESENT_DAY: usize = 0;

/// Definition: the index of the experiment at 0.5 times present-day CO₂.
const HALF_CO2: usize = 4;

/// Definition: the index of the experiment at 8 times present-day CO₂.
const EIGHT_CO2: usize = 7;

/// Definition: the index of the experiment at pre-industrial CO₂.
const PRE_INDUSTRIAL_CO2: usize = 8;

/// Definition: the index of the experiment 4 K warmer at present-day
/// water.
const WARMER: usize = 13;

/// Definition: the index of the experiment 4 K warmer at constant
/// relative humidity.
const WARMER_MOISTER: usize = 14;

/// Source: the sunlight the air gains from pre-industrial to present-day
/// CO₂ on RFMIP-IRF's field by the line-by-line reference, W/m², 0.2008:
/// LBLRTM-12-8's clear-sky `rsd` and `rsu` of the rad-irf experiment
/// (Mlawer, E., Pernak, R. 2019, AER LBLRTM model output prepared for
/// CMIP6 RFMIP rad-irf, ESGF, doi:10.22033/ESGF/CMIP6.2528, v20190514;
/// Pincus et al. 2016, doi:10.5194/gmd-9-3447-2016), absorbed between the
/// top and the surface, weighted by `profile_weight`, experiment 0 less
/// experiment 8. `tools/rfmip-shortwave` prints it from the downloaded
/// files.
const LBL_PRESENT_CO2_W_M2: f64 = 0.2008;

/// Source: the same by RTE-RRTMGP-181204, W/m², 0.1679 (Pincus, R. 2019,
/// RTE-RRTMGP-Consortium RTE+RRTMGP (2018-12-04 full-resolution) model
/// output prepared for CMIP6 RFMIP rad-irf, ESGF,
/// doi:10.22033/ESGF/CMIP6.10173, v20191007; Pincus, Mlawer & Delamere
/// 2019, doi:10.1029/2019MS001621).
const RRTMGP_PRESENT_CO2_W_M2: f64 = 0.1679;

/// Source: the sunlight the air gains from 0.5 to 8 times present-day
/// CO₂ by LBLRTM-12-8, W/m², 2.0772: as [`LBL_PRESENT_CO2_W_M2`],
/// experiment 7 less experiment 4.
const LBL_CO2_RANGE_W_M2: f64 = 2.0772;

/// Source: the same by RTE-RRTMGP-181204, W/m², 2.1394, as
/// [`RRTMGP_PRESENT_CO2_W_M2`].
const RRTMGP_CO2_RANGE_W_M2: f64 = 2.1394;

/// Source: the sunlight the air gains from +4 K at present-day water to
/// +4 K at constant relative humidity by LBLRTM-12-8, W/m², 4.2098: as
/// [`LBL_PRESENT_CO2_W_M2`], experiment 14 less experiment 13.
const LBL_WATER_W_M2: f64 = 4.2098;

/// Source: the same by RTE-RRTMGP-181204, W/m², 4.1653, as
/// [`RRTMGP_PRESENT_CO2_W_M2`].
const RRTMGP_WATER_W_M2: f64 = 4.1653;

/// Calibration: the tolerance on the sunlight the air gains from 0.5 to 8
/// times present-day CO₂, W/m². LBLRTM gives 2.0772, RRTMGP 2.1394
/// (+0.0622; [`LBL_CO2_RANGE_W_M2`], [`RRTMGP_CO2_RANGE_W_M2`]), the
/// column 2.1951 (+0.1179) since #851, which lights each site by the beam
/// at its own zenith angle (2.1535, +0.0763, under the fixed slant, as
/// study 35 measured it on this field): worse than RRTMGP, so the user's
/// rule (no worse than RRTMGP) is not met. The tolerance was set at study
/// 35's error plus RRTMGP's, 0.14 (the rule of [`WATER_TOLERANCE_W_M2`]),
/// and kept by the user's decision for #851 (2026-12-01): it guards the
/// column against getting worse, with 0.022 of room left. Searched and not found: a published bound on a
/// CO₂ band model's shortwave error over a 16-fold range (study 35, Wiki
/// `35-stellar-spectra-audit`).
const CO2_RANGE_TOLERANCE_W_M2: f64 = 0.14;

/// Calibration: the tolerance on the sunlight the air gains from the
/// water of +4 K at constant relative humidity over +4 K at present-day
/// water, W/m². LBLRTM gives 4.2098, RRTMGP 4.1653 (−0.0445;
/// [`LBL_WATER_W_M2`], [`RRTMGP_WATER_W_M2`]), the column
/// 3.9853 (−0.2245, −5.3 %) since #851, which lights each site by the
/// beam at its own zenith angle (3.9548, −0.2550, −6.1 %, under the fixed
/// slant, as study 35 measured it on this field): worse than RRTMGP, so
/// the user's rule (no worse than RRTMGP) is not met. The tolerance was
/// set at study 35's error plus RRTMGP's, 0.30: what a
/// change of the optics may move it by before the test asks for a look,
/// at the scale of the best band model's own error. It guards the column
/// against getting worse, not its present 5 % shortfall, which is a
/// known departure (an issue of its own). Searched and not found: a
/// line-by-line reference on water alone (study 35, Wiki
/// `35-stellar-spectra-audit`).
const WATER_TOLERANCE_W_M2: f64 = 0.30;

/// One sunlit site of the field: its index in the RFMIP files, its weight
/// over the whole field, the sunlight at its top, W/m², the cosine of
/// its Sun's zenith angle and the total solar irradiance, W/m² (from
/// [`SUN`]), its surface albedo, and its levels from the
/// surface up: pressure, Pa, then temperature, K, and water, mol per mol
/// of dry air, at present day, at +4 K, and the water at +4 K at constant
/// relative humidity.
struct Site {
    index: usize,
    weight: f64,
    sunlight: f64,
    mu0: f64,
    irradiance: f64,
    albedo: f64,
    levels: Vec<[f64; 6]>,
}

/// The field: the CO₂ of each experiment, ppmv, and the sites.
struct Field {
    experiments: Vec<(usize, f64)>,
    sites: Vec<Site>,
}

fn field() -> Field {
    let mut field = Field {
        experiments: Vec::new(),
        sites: Vec::new(),
    };
    for line in TABLE.lines().filter(|l| !l.starts_with('#')) {
        let fields: Vec<&str> = line.split('\t').collect();
        let number = |i: usize| -> f64 { fields[i].parse().expect("a number") };
        match fields[0] {
            "X" => field
                .experiments
                .push((fields[1].parse().expect("an index"), number(2))),
            "S" => {
                let index: usize = fields[1].parse().expect("a site index");
                let (mu0, irradiance) = sun(index);
                field.sites.push(Site {
                    index,
                    weight: number(2),
                    sunlight: number(3),
                    mu0,
                    irradiance,
                    albedo: number(4),
                    levels: Vec::new(),
                });
            }
            "L" => {
                let site = field.sites.last_mut().expect("a site first");
                site.levels.push(std::array::from_fn(|i| number(i + 1)));
            }
            other => panic!("rfmip-profiles.tsv: {other}"),
        }
    }
    field
}

/// The cosine of the zenith angle of site `index`'s Sun and its total
/// solar irradiance, W/m², from [`SUN`].
fn sun(index: usize) -> (f64, f64) {
    SUN.lines()
        .filter(|l| !l.starts_with('#'))
        .map(|l| l.split('\t').collect::<Vec<_>>())
        .find(|f| f[0].parse::<usize>().expect("a site index") == index)
        .map(|f| {
            let number = |i: usize| -> f64 { f[i].parse().expect("a number") };
            (number(1), number(2))
        })
        .unwrap_or_else(|| panic!("rfmip-sun.tsv has no site {index}"))
}

impl Field {
    /// The CO₂ of experiment `e`, ppmv.
    fn co2(&self, e: usize) -> f64 {
        self.experiments
            .iter()
            .find(|x| x.0 == e)
            .expect("the experiment is in the table")
            .1
    }

    /// The sunlight the column absorbs over the field, W/m², with the
    /// temperatures and water of columns `t` and `x` of the levels and
    /// `co2_ppmv` of CO₂: each site's absorbed share of its sunlight,
    /// weighted as the reference weights it. The levels' temperatures are
    /// the site's own (they hold no ozone, whose cross-sections read them).
    fn absorbed(&self, t: usize, x: usize, co2_ppmv: f64) -> f64 {
        let bands = star_bands(SOLAR_EFFECTIVE_TEMPERATURE.0, SOLAR_METALLICITY).bands;
        let others = EARTH_AIR.n2 + EARTH_AIR.o2;
        self.sites
            .iter()
            .map(|site| {
                let levels: Vec<Level> = site
                    .levels
                    .iter()
                    .map(|row| {
                        let p = row[0] / PA_PER_BAR;
                        let h2o = row[x] / (1.0 + row[x]) * p;
                        let dry = p - h2o;
                        let co2 = dry * co2_ppmv * PER_PPMV;
                        let rest = dry - co2;
                        Level {
                            temperature_k: row[t],
                            ozone_bar: 0.0,
                            n2o_bar: 0.0,
                            c2h6_bar: 0.0,
                            c2h2_bar: 0.0,
                            h2_bar: 0.0,
                            haze_per_ln_p: 0.0,
                            ice_per_ln_p: 0.0,
                            gravity_m_s2: STANDARD_GRAVITY.0,
                            gases: PartialPressures {
                                n2: rest * EARTH_AIR.n2 / others,
                                o2: rest * EARTH_AIR.o2 / others,
                                co2,
                                h2o,
                                ..PartialPressures::default()
                            },
                        }
                    })
                    .collect();
                let spans = site
                    .levels
                    .windows(2)
                    .map(|w| (w[0][0] / w[1][0]).ln())
                    .collect();
                let column = Levels {
                    levels,
                    spans,
                    ozone_cm2: 0.0,
                    real_temperatures: true,
                };
                let air = Air {
                    haze: 0.0,
                    rayleigh_550: rayleigh_depth_550(&column.levels[0].gases, STANDARD_GRAVITY.0),
                    column: Some(&column),
                };
                // The light absorbed, lit as the reference lights the site:
                // by the beam at its own zenith angle.
                let budget = Paths::through_beam(&air, site.mu0, &bands).budget(site.albedo, 0.0);
                site.weight * site.sunlight * budget.air
            })
            .sum()
    }
}

/// Definition: the column of a site's levels holding the present-day
/// temperature.
const T_PRESENT: usize = 1;

/// Definition: the column holding the present-day water.
const X_PRESENT: usize = 2;

/// Definition: the column holding the temperature at +4 K.
const T_WARMER: usize = 3;

/// Definition: the column holding the water at +4 K.
const X_WARMER: usize = 4;

/// Definition: the column holding the water at +4 K at constant relative
/// humidity.
const X_WARMER_MOISTER: usize = 5;

/// The column's change from experiment `from` to `to`, which differ only
/// in CO₂, W/m².
fn co2_change(field: &Field, from: usize, to: usize) -> f64 {
    field.absorbed(T_PRESENT, X_PRESENT, field.co2(to))
        - field.absorbed(T_PRESENT, X_PRESENT, field.co2(from))
}

#[test]
fn present_day_co2_absorbs_as_line_by_line() {
    // The user's rule (2026-11-25): no worse than RRTMGP against LBLRTM.
    let column = co2_change(&field(), PRE_INDUSTRIAL_CO2, PRESENT_DAY);
    let (lbl, rrtmgp) = (LBL_PRESENT_CO2_W_M2, RRTMGP_PRESENT_CO2_W_M2);
    println!("PI to PD CO2: column {column:.4}, LBLRTM {lbl:.4}, RRTMGP {rrtmgp:.4} W/m²");
    assert!(
        (column - lbl).abs() <= (rrtmgp - lbl).abs(),
        "{column} against {lbl}"
    );
}

#[test]
fn sixteen_fold_co2_absorbs_as_line_by_line() {
    let column = co2_change(&field(), HALF_CO2, EIGHT_CO2);
    let (lbl, rrtmgp) = (LBL_CO2_RANGE_W_M2, RRTMGP_CO2_RANGE_W_M2);
    println!("0.5x to 8x CO2: column {column:.4}, LBLRTM {lbl:.4}, RRTMGP {rrtmgp:.4} W/m²");
    assert!(
        (column - lbl).abs() <= CO2_RANGE_TOLERANCE_W_M2,
        "{column} against {lbl}"
    );
}

#[test]
fn moister_air_absorbs_as_line_by_line() {
    let f = field();
    let co2 = f.co2(WARMER);
    assert_eq!(co2, f.co2(WARMER_MOISTER));
    let column = f.absorbed(T_WARMER, X_WARMER_MOISTER, co2) - f.absorbed(T_WARMER, X_WARMER, co2);
    let (lbl, rrtmgp) = (LBL_WATER_W_M2, RRTMGP_WATER_W_M2);
    println!("+4 K water: column {column:.4}, LBLRTM {lbl:.4}, RRTMGP {rrtmgp:.4} W/m²");
    assert!(
        (column - lbl).abs() <= WATER_TOLERANCE_W_M2,
        "{column} against {lbl}"
    );
}

#[test]
fn the_field_is_whole() {
    let f = field();
    for e in [
        PRESENT_DAY,
        HALF_CO2,
        EIGHT_CO2,
        PRE_INDUSTRIAL_CO2,
        WARMER,
        WARMER_MOISTER,
    ] {
        assert!(f.co2(e) > 0.0);
    }
    let levels = f.sites[0].levels.len();
    for site in &f.sites {
        assert_eq!(site.levels.len(), levels);
        assert!(site.sunlight > 0.0 && site.weight > 0.0);
        // The two files agree: the sunlight at the top is the irradiance
        // on a plane facing the Sun times the cosine, to the 4 decimals
        // rfmip-profiles.tsv keeps of it (a relative 1e-6 at the least
        // sunlight, 55.78 W/m²).
        assert!(site.mu0 > 0.0 && site.mu0 <= 1.0, "site {}", site.index);
        assert!(
            (site.irradiance * site.mu0 / site.sunlight - 1.0).abs() < 1e-5,
            "site {}: {} against {}",
            site.index,
            site.irradiance * site.mu0,
            site.sunlight
        );
        assert!(
            site.levels.windows(2).all(|w| w[0][0] > w[1][0]),
            "surface first"
        );
    }
}

/// The ozone of site `index`, mol per mol of dry air, at each of its
/// levels from the surface up, from [`LONGWAVE`].
fn ozone_of(index: usize) -> Vec<(f64, f64)> {
    let mut out = Vec::new();
    let mut here = false;
    for line in LONGWAVE.lines().filter(|l| !l.starts_with('#')) {
        let fields: Vec<&str> = line.split('\t').collect();
        let number = |i: usize| -> f64 { fields[i].parse().expect("a number") };
        match fields[0] {
            "S" => here = fields[1].parse::<usize>().expect("a site index") == index,
            "L" if here => out.push((number(1), number(4))),
            _ => {}
        }
    }
    out
}

/// The rows of a site's levels, their ozone `(pressure Pa, mol/mol)`,
/// and each level's index among the field's (`None` for a level added).
type CutField = (Vec<[f64; 6]>, Vec<(f64, f64)>, Vec<Option<usize>>);

/// The field's levels with the top piece, between its last two levels
/// (20 and 0.01 Pa, 3.3 decades), cut into [`TOP_PIECE_LEVELS`] more
/// levels even in `ln p`, each row and its ozone interpolated linearly in
/// `ln p`, and for each level its index among the field's (`None` for the
/// new ones). The shortwave lays a piece's ozone as the mean of its two
/// levels' per unit `ln p` times its span, which across that one piece is
/// 7.4 times the ozone RFMIP's top layer holds (Wiki study 52, § 4).
fn cut_top_piece(rows: &[[f64; 6]], ozone: &[(f64, f64)]) -> CutField {
    let n = rows.len();
    let (below, top) = (rows[n - 2], rows[n - 1]);
    let (lower_ln_p, upper_ln_p) = (below[0].ln(), top[0].ln());
    let mut out_rows = rows[..n - 1].to_vec();
    let mut out_ozone = ozone[..n - 1].to_vec();
    let mut original: Vec<Option<usize>> = (0..n - 1).map(Some).collect();
    for i in 1..=TOP_PIECE_LEVELS {
        let f = i as f64 / (TOP_PIECE_LEVELS + 1) as f64;
        let mut row = below;
        for (v, (a, b)) in row.iter_mut().zip(below.iter().zip(&top)) {
            *v = a + f * (b - a);
        }
        row[0] = (lower_ln_p + f * (upper_ln_p - lower_ln_p)).exp();
        let o3 = ozone[n - 2].1 + f * (ozone[n - 1].1 - ozone[n - 2].1);
        out_rows.push(row);
        out_ozone.push((row[0], o3));
        original.push(None);
    }
    out_rows.push(top);
    out_ozone.push(ozone[n - 1]);
    original.push(Some(n - 1));
    (out_rows, out_ozone, original)
}

/// The global-mean shortwave fluxes of the column on the field, W/m², at
/// each of its levels from the surface up: the net downward flux at each
/// level, each site's share of its sunlight times its sunlight, weighted
/// as the reference weights it (the night sites count as zero). Each site
/// is lit at its own zenith angle, with present-day CO₂, its water and
/// its ozone at every level (`ozone_bar`, from [`LONGWAVE`]) and its
/// ozone column the one its levels lay out, ozone's cross-sections taken
/// at the site's own temperatures, as under an upper profile. The
/// field's top piece, 20 to 0.01 Pa, is cut first ([`cut_top_piece`]);
/// the fluxes are kept at the field's own levels. The top level's flux is
/// the column's top's, whose piece holds the air above it.
fn net_fluxes(field: &Field) -> Vec<f64> {
    let bands = star_bands(SOLAR_EFFECTIVE_TEMPERATURE.0, SOLAR_METALLICITY).bands;
    let others = EARTH_AIR.n2 + EARTH_AIR.o2;
    let co2_ppmv = field.co2(PRESENT_DAY);
    let n = field.sites[0].levels.len();
    let mut net = vec![0.0; n];
    for site in &field.sites {
        let ozone = ozone_of(site.index);
        assert_eq!(ozone.len(), n, "site {}", site.index);
        let (rows, ozone, original) = cut_top_piece(&site.levels, &ozone);
        let levels: Vec<Level> = rows
            .iter()
            .zip(&ozone)
            .map(|(row, &(p_pa, o3))| {
                assert!((p_pa / row[0] - 1.0).abs() < 1e-5, "{p_pa} {}", row[0]);
                let p = row[0] / PA_PER_BAR;
                let h2o = row[X_PRESENT] / (1.0 + row[X_PRESENT]) * p;
                let dry = p - h2o;
                let co2 = dry * co2_ppmv * PER_PPMV;
                let rest = dry - co2;
                Level {
                    temperature_k: row[T_PRESENT],
                    ozone_bar: o3 * dry,
                    n2o_bar: 0.0,
                    c2h6_bar: 0.0,
                    c2h2_bar: 0.0,
                    h2_bar: 0.0,
                    haze_per_ln_p: 0.0,
                    ice_per_ln_p: 0.0,
                    gravity_m_s2: STANDARD_GRAVITY.0,
                    gases: PartialPressures {
                        n2: rest * EARTH_AIR.n2 / others,
                        o2: rest * EARTH_AIR.o2 / others,
                        co2,
                        h2o,
                        ..PartialPressures::default()
                    },
                }
            })
            .collect();
        let spans: Vec<f64> = rows.windows(2).map(|w| (w[0][0] / w[1][0]).ln()).collect();
        // The column the levels carry: the trapezoid of their ozone per
        // unit ln p, as the shortwave lays it in its pieces.
        let ozone_cm2 = levels
            .windows(2)
            .zip(&spans)
            .map(|(w, span)| {
                0.5 * (w[0].molecules_per_ln_p(w[0].ozone_bar)
                    + w[1].molecules_per_ln_p(w[1].ozone_bar))
                    * span
                    / CM2_PER_M2
            })
            .sum();
        let column = Levels {
            levels,
            spans,
            ozone_cm2,
            real_temperatures: true,
        };
        let air = Air {
            haze: 0.0,
            rayleigh_550: rayleigh_depth_550(&column.levels[0].gases, STANDARD_GRAVITY.0),
            column: Some(&column),
        };
        let f = Paths::fluxes(&air, site.mu0, &bands, site.albedo, 0.0);
        for (level, k) in column.levels.iter().zip(original) {
            let Some(k) = k else { continue };
            let p = if k + 1 == n {
                0.0
            } else {
                level.pressure_bar()
            };
            let i = f
                .pressure_bar
                .iter()
                .position(|q| *q == p)
                .expect("each level is an interface");
            net[k] += site.weight * site.sunlight * (f.down[i] - f.up[i]);
        }
    }
    net
}

/// The global-mean shortwave heating above 200 hPa follows LBLRTM's
/// within Wiki study 52 § 4's measured departures: the mean absolute error
/// over the layers of [`LBLRTM_HEATING_K_DAY`] (whose top lies above
/// 200 hPa; the top layer, above 0.2 hPa, where the line-by-line codes
/// disagree, LBLRTM 3.910 K/day and RFM-DISORT 10.597, left out), and the
/// stratopause's layer around 1 hPa, where ozone's heating peaks. The
/// column's heating is formed on the same layers' bounds, as study 46 § 1
/// formed it, `(g / c_p) ΔF_net / Δp`.
#[test]
fn the_heating_above_200_hpa_follows_line_by_line() {
    let net = net_fluxes(&field());
    let top_level = net.len() - 2;
    let mut errors = Vec::new();
    let mut stratopause = None;
    for (j, &(top_hpa, base_hpa, theirs)) in LBLRTM_HEATING_K_DAY.iter().enumerate() {
        let (top, base) = (net[top_level - j], net[top_level - j - 1]);
        let ours = STANDARD_GRAVITY.0 / HEATING_CP_J_KG_K * (top - base)
            / ((base_hpa - top_hpa) * PA_PER_HPA)
            * DAY.0;
        println!(
            "{top_hpa:9.3} to {base_hpa:9.3} hPa: LBLRTM {theirs:7.3}, column {ours:7.3} K/day"
        );
        errors.push((ours - theirs).abs());
        if top_hpa == STRATOPAUSE_LAYER_TOP_HPA {
            stratopause = Some((theirs, ours));
        }
    }
    let mae = errors.iter().sum::<f64>() / errors.len() as f64;
    println!(
        "mean absolute error over {} layers: {mae:.3} K/day",
        errors.len()
    );
    let (lbl_1hpa, ours_1hpa) = stratopause.expect("the layer around 1 hPa");
    println!(
        "1 hPa layer: LBLRTM {lbl_1hpa:.3}, column {ours_1hpa:.3} K/day ({:+.2} %)",
        100.0 * (ours_1hpa / lbl_1hpa - 1.0)
    );
    assert!(mae <= HEATING_MAE_K_DAY, "{mae}");
    assert!(
        ours_1hpa <= lbl_1hpa * (1.0 + STRATOPAUSE_OVER)
            && ours_1hpa >= lbl_1hpa * (1.0 - STRATOPAUSE_UNDER),
        "{ours_1hpa} against {lbl_1hpa}"
    );
}
