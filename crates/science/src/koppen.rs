//! The Köppen-Geiger climate classes of Beck et al. (2023), Table 1, and
//! the rules that read them on a year that is not Earth's: the twelve
//! months are the twelve season steps of a planet's orbit, precipitation
//! is counted at Earth's rates, and the warm season is a duration.
//!
//! Reference: `docs/science/climate-classes.md`, "The classification"
//! and "In the app" (study
//! [48](https://github.com/cyboooooorg/map-generator/wiki/48-koppen-off-earth)).

use crate::constants::JULIAN_YEAR_DAYS;
use crate::units::Day;

/// Definition: the months of Köppen's year, twelve.
const MONTHS_PER_YEAR: f64 = 12.0;

/// Definition: Earth's mean month, a twelfth of the Julian year,
/// 365.25 / 12 = 30.4375 days.
pub const MONTH_DAYS: f64 = JULIAN_YEAR_DAYS / MONTHS_PER_YEAR;

/// Source: `docs/science/climate-classes.md`, "The growing season as a
/// duration": the four months above 10 °C of b in Beck et al. (2023),
/// Table 1, as a duration, 4 × 30.4375 = 121.75 days.
pub const WARM_SEASON_DAYS: f64 = 4.0 * MONTH_DAYS;

/// Source: Beck et al. (2023), Table 1, Tmon10: a month counts as warm
/// above 10 °C.
pub const WARM_STEP: f64 = 10.0;

/// Source: Beck et al. (2023), Table 1: arid when MAP < 10 × Pthreshold.
const ARID_FACTOR: f64 = 10.0;

/// Source: Beck et al. (2023), Table 1: desert (BW) when
/// MAP < 5 × Pthreshold.
const DESERT_FACTOR: f64 = 5.0;

/// Source: Beck et al. (2023), Table 1: Pthreshold starts at 2 × MAT.
const THRESHOLD_PER_MAT: f64 = 2.0;

/// Source: Beck et al. (2023), Table 1: a half-year holding more than
/// 70 % of the precipitation sets Pthreshold.
const SEASONAL_SHARE: f64 = 0.7;

/// Source: Beck et al. (2023), Table 1: Pthreshold adds 28 mm when more
/// than 70 % of the precipitation falls in summer.
const SUMMER_RAIN_ADD: f64 = 28.0;

/// Source: Beck et al. (2023), Table 1: Pthreshold adds 14 mm when
/// neither half-year holds more than 70 % of the precipitation.
const EVEN_RAIN_ADD: f64 = 14.0;

/// Source: Beck et al. (2023), Table 1: hot arid (h) when MAT ≥ 18 °C.
const HOT_ARID_MAT: f64 = 18.0;

/// Source: Beck et al. (2023), Table 1: tropical (A) when Tcold ≥ 18 °C.
const TROPICAL_COLD: f64 = 18.0;

/// Source: Beck et al. (2023), Table 1: polar (E) when Thot ≤ 10 °C.
const POLAR_HOT: f64 = 10.0;

/// Source: Beck et al. (2023), Table 1: tundra (ET) when Thot > 0 °C,
/// frost (EF) otherwise.
const FROST_HOT: f64 = 0.0;

/// Source: Beck et al. (2023), Table 1: temperate (C) when Tcold > 0 °C,
/// cold (D) otherwise.
const TEMPERATE_COLD: f64 = 0.0;

/// Source: Beck et al. (2023), Table 1: rainforest (Af) when
/// Pdry ≥ 60 mm.
const RAINFOREST_DRY: f64 = 60.0;

/// Source: Beck et al. (2023), Table 1: monsoon (Am) when
/// Pdry ≥ 100 − MAP/25 mm.
const MONSOON_INTERCEPT: f64 = 100.0;

/// Source: Beck et al. (2023), Table 1: the 25 of Am's 100 − MAP/25.
const MONSOON_MAP_DIVISOR: f64 = 25.0;

/// Source: Beck et al. (2023), Table 1: dry summer (s) needs
/// Psdry < 40 mm.
const DRY_SUMMER_MAX: f64 = 40.0;

/// Source: Beck et al. (2023), Table 1: dry summer (s) needs
/// Psdry < Pwwet / 3.
const DRY_SUMMER_DIVISOR: f64 = 3.0;

/// Source: Beck et al. (2023), Table 1: dry winter (w) when
/// Pwdry < Pswet / 10.
const DRY_WINTER_DIVISOR: f64 = 10.0;

/// Source: Beck et al. (2023), Table 1: hot summer (a) when Thot ≥ 22 °C.
const HOT_SUMMER: f64 = 22.0;

/// Source: Beck et al. (2023), Table 1: very cold winter (d) when
/// Tcold < −38 °C.
const VERY_COLD_WINTER: f64 = -38.0;

/// A Köppen-Geiger class, coded 1 to 30 in the order of Beck et al.
/// (2023)'s legend.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Class {
    Af = 1,
    Am,
    Aw,
    BWh,
    BWk,
    BSh,
    BSk,
    Csa,
    Csb,
    Csc,
    Cwa,
    Cwb,
    Cwc,
    Cfa,
    Cfb,
    Cfc,
    Dsa,
    Dsb,
    Dsc,
    Dsd,
    Dwa,
    Dwb,
    Dwc,
    Dwd,
    Dfa,
    Dfb,
    Dfc,
    Dfd,
    ET,
    EF,
}

impl Class {
    /// Every class, in the order of their codes.
    pub const ALL: [Class; 30] = {
        use Class::*;
        [
            Af, Am, Aw, BWh, BWk, BSh, BSk, Csa, Csb, Csc, Cwa, Cwb, Cwc, Cfa, Cfb, Cfc, Dsa, Dsb,
            Dsc, Dsd, Dwa, Dwb, Dwc, Dwd, Dfa, Dfb, Dfc, Dfd, ET, EF,
        ]
    };

    /// The class's code, 1 to 30.
    pub fn code(self) -> u8 {
        self as u8
    }

    /// The class's symbol, such as `"Af"`.
    pub fn symbol(self) -> &'static str {
        use Class::*;
        match self {
            Af => "Af",
            Am => "Am",
            Aw => "Aw",
            BWh => "BWh",
            BWk => "BWk",
            BSh => "BSh",
            BSk => "BSk",
            Csa => "Csa",
            Csb => "Csb",
            Csc => "Csc",
            Cwa => "Cwa",
            Cwb => "Cwb",
            Cwc => "Cwc",
            Cfa => "Cfa",
            Cfb => "Cfb",
            Cfc => "Cfc",
            Dsa => "Dsa",
            Dsb => "Dsb",
            Dsc => "Dsc",
            Dsd => "Dsd",
            Dwa => "Dwa",
            Dwb => "Dwb",
            Dwc => "Dwc",
            Dwd => "Dwd",
            Dfa => "Dfa",
            Dfb => "Dfb",
            Dfc => "Dfc",
            Dfd => "Dfd",
            ET => "ET",
            EF => "EF",
        }
    }

    /// The class of a code, `None` outside 1 to 30.
    pub fn from_code(code: u8) -> Option<Class> {
        Class::ALL.get(usize::from(code).checked_sub(1)?).copied()
    }
}

/// What a cell's climate gives the classification. Temperatures in °C;
/// `map` (the year's precipitation) and `summer` (the summer half's) in
/// mm; the monthly extremes in mm per Earth month ([`MONTH_DAYS`]);
/// `warm_days` the time above [`WARM_STEP`] from [`warm_days`], in days.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cell {
    /// MAT, the mean annual temperature.
    pub mat: f64,
    /// Thot, the warmest month's temperature.
    pub hot: f64,
    /// Tcold, the coldest month's temperature.
    pub cold: f64,
    /// MAP, the mean annual precipitation.
    pub map: f64,
    /// The precipitation of the summer half-year.
    pub summer: f64,
    /// Pdry, the driest month's precipitation.
    pub dry: f64,
    /// Psdry, the driest summer month's precipitation.
    pub summer_dry: f64,
    /// Pswet, the wettest summer month's precipitation.
    pub summer_wet: f64,
    /// Pwdry, the driest winter month's precipitation.
    pub winter_dry: f64,
    /// Pwwet, the wettest winter month's precipitation.
    pub winter_wet: f64,
    /// The warm time, in days.
    pub warm_days: f64,
}

/// The warm time of a cell with `warm_steps` of its twelve steps above
/// [`WARM_STEP`], on an orbit of `period`: each step lasts a twelfth of
/// the year, or of Earth's year when the planet's is shorter.
pub fn warm_days(warm_steps: usize, period: Day) -> f64 {
    warm_steps as f64 * period.0.max(JULIAN_YEAR_DAYS) / MONTHS_PER_YEAR
}

/// The Köppen-Geiger class of a cell: arid first, then tropical, polar,
/// temperate and cold (Beck et al. 2023, Table 1).
pub fn classify(cell: &Cell) -> Class {
    use Class::*;
    let winter = cell.map - cell.summer;
    let threshold = THRESHOLD_PER_MAT * cell.mat
        + if cell.summer > SEASONAL_SHARE * cell.map {
            SUMMER_RAIN_ADD
        } else if winter > SEASONAL_SHARE * cell.map {
            0.0
        } else {
            EVEN_RAIN_ADD
        };
    if cell.map < ARID_FACTOR * threshold {
        let hot = cell.mat >= HOT_ARID_MAT;
        return match (cell.map < DESERT_FACTOR * threshold, hot) {
            (true, true) => BWh,
            (true, false) => BWk,
            (false, true) => BSh,
            (false, false) => BSk,
        };
    }
    if cell.cold >= TROPICAL_COLD {
        return if cell.dry >= RAINFOREST_DRY {
            Af
        } else if cell.dry >= MONSOON_INTERCEPT - cell.map / MONSOON_MAP_DIVISOR {
            Am
        } else {
            Aw
        };
    }
    if cell.hot <= POLAR_HOT {
        return if cell.hot > FROST_HOT { ET } else { EF };
    }
    let s =
        cell.summer_dry < DRY_SUMMER_MAX && cell.summer_dry < cell.winter_wet / DRY_SUMMER_DIVISOR;
    let w = cell.winter_dry < cell.summer_wet / DRY_WINTER_DIVISOR;
    // Both: the wetter half-year decides, s at a tie (Peel et al. 2007).
    let season = match (s, w) {
        (true, true) if cell.summer > winter => 1,
        (true, _) => 0,
        (false, true) => 1,
        (false, false) => 2,
    };
    // 0 a, 1 b, 2 c, 3 d.
    let summer = if cell.hot >= HOT_SUMMER {
        0
    } else if cell.warm_days >= WARM_SEASON_DAYS {
        1
    } else if cell.cold > TEMPERATE_COLD || cell.cold >= VERY_COLD_WINTER {
        2
    } else {
        3
    };
    if cell.cold > TEMPERATE_COLD {
        [[Csa, Csb, Csc], [Cwa, Cwb, Cwc], [Cfa, Cfb, Cfc]][season][summer]
    } else {
        [
            [Dsa, Dsb, Dsc, Dsd],
            [Dwa, Dwb, Dwc, Dwd],
            [Dfa, Dfb, Dfc, Dfd],
        ][season][summer]
    }
}

#[cfg(test)]
#[path = "koppen_tests.rs"]
mod tests;
