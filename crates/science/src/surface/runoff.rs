//! The runoff a year's rain leaves after evaporation: Fu's (1981) form of
//! Budyko's curve, from the annual precipitation and potential
//! evaporation of a place.
//!
//! Reference: `docs/science/rivers-and-lakes.md`, "Runoff". The curve is
//! fitted on long-term catchment means; the map applies it to each cell
//! (a departure the page states). The law knows no grid.

/// Source: the parameter of Fu's curve that reproduces Budyko's (1974)
/// original curve, 2.6 (Greve et al. 2016, HESS 20, 2195, eq. 1 and
/// text, quoting Zhang et al. 2004, WRR 40, W02502). Zhang et al.'s 470
/// catchments fitted Budyko's curve, not this value.
pub const FU_OMEGA: f64 = 2.6;

/// The annual runoff `Q = P - E`, in the unit of `precipitation` and
/// `pet` (the annual precipitation and potential evaporation), with Fu's
/// `E/P = 1 + φ - (1 + φ^ω)^(1/ω)`, `φ = PET/P`, `ω` [`FU_OMEGA`]
/// (Moussa & Lhomme 2016, HESS 20, 4867, Table 1).
///
/// `Q/P = (1 + φ^ω)^(1/ω) - φ`, written for `φ > 1` as
/// `φ ((1 + φ^-ω)^(1/ω) - 1)` so that a dry place keeps its small runoff
/// instead of a difference of two large numbers. Between 0 and `P`; 0
/// without rain, `P` without demand.
#[must_use]
pub fn runoff_mm(precipitation: f64, pet: f64) -> f64 {
    if precipitation <= 0.0 {
        return 0.0;
    }
    let phi = pet.max(0.0) / precipitation;
    let share = if phi > 1.0 {
        phi * (phi.powf(-FU_OMEGA).ln_1p() / FU_OMEGA).exp_m1()
    } else {
        (1.0 + phi.powf(FU_OMEGA)).powf(1.0 / FU_OMEGA) - phi
    };
    (share * precipitation).clamp(0.0, precipitation)
}

#[cfg(test)]
#[path = "runoff_tests.rs"]
mod tests;
