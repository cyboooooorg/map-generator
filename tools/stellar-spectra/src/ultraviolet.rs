//! The table's ultraviolet below 320 nm, corrected to measured stars
//! (Wiki study 47, `47-stellar-ultraviolet`, issue #877).
//!
//! PHOENIX gives the Sun 1.32 times TSIS-1's 200-320 nm light (per
//! 320-1000 nm light), and nearby G and K dwarfs observed by HST/STIS
//! (LOWLIB, Pal et al. 2023, ApJS 266, 41) 1.25 to 1.7 times theirs, less
//! for metal-poor and hotter stars. Over bands 0-34 (200-320 nm) each row
//! of 4500-7500 K is corrected to
//!
//! ```text
//! corrected(b) = model(b) × (1 − w + w × p(b) × D / p̄_row)
//! D(T, Z)      = min(1, A(T, Z) / A(5772 K, 0) × p̄)
//! A(T, Z)      = level(T) × exp(SLOPE × Z)
//! ```
//!
//! then renormalised: `p` is TSIS-1 over the table's Sun band by band (each
//! per its 320-1000 nm light), the shape every row takes; `p̄` its mean
//! weighted by the table's Sun's light, `p̄_row` by the row's own light, so
//! that the row's ultraviolet over the model's is exactly `1 − w + w D`;
//! `w` the ramps' weight. LOWLIB gives the variation with the star, TSIS-1
//! the absolute level: the table's Sun becomes TSIS-1 below 320 nm.

use crate::{BANDS, Row};

/// Definition: the bands below 320 nm (edge 35 is 319.8 nm), the
/// ultraviolet the correction changes.
pub const UV: usize = 35;

/// Definition: bands 35 to 119, 319.8 to 1000 nm (edge 120 is 1 µm), the
/// light the ultraviolet is measured against: the measured spectra stop at
/// 1 µm.
pub const VISIBLE: (usize, usize) = (35, 120);

/// Definition: the Sun's effective temperature, K (IAU 2015 Resolution
/// B3), where the correction is anchored on TSIS-1.
const SUN_K: f64 = 5772.0;

/// Definition: the table's rows the Sun is interpolated between, K, at
/// [M/H] 0, linearly as `science::radiation::starlight::star_bands` does.
const SUN_ROWS_K: (f64, f64) = (5700.0, 5800.0);

/// Definition: the centres of study 47's temperature classes, K
/// (4750-5250, 5250-5500, 5500-5750, 5750-6000, 6000-6250, 6250-6500 and
/// 6500-7250 K).
const CLASS_K: [f64; 7] = [5000.0, 5375.0, 5625.0, 5875.0, 6125.0, 6375.0, 6875.0];

/// Calibration: each class's measured 200-320 nm light over the table's,
/// per 320-1000 nm light, at [Fe/H] 0: the fit of study 47 § 4 on LOWLIB's
/// 112 dwarfs within 100 pc and the table's metallicities (Pal et al.
/// 2023; flux corrected for scattered light and the slit, not for dust),
/// a level per class plus a slope in [Fe/H], bootstrap errors 0.010 to
/// 0.032. No published departure of model atmospheres' ultraviolet by
/// temperature was found (study 47, "Searched and not found").
const LEVEL: [f64; 7] = [0.584, 0.671, 0.776, 0.807, 0.827, 0.849, 0.937];

/// Calibration: d ln(level)/d[Fe/H], per dex, the same fit (study 47 § 4,
/// −0.143 ± 0.026): metal-poor stars depart less.
const SLOPE: f64 = -0.143;

/// Calibration: the ramps, K, where the measure stops (study 47, "The
/// correction proposed"): the weight is 0 at the first of each pair and
/// 1 at the second. 4750 K is the coolest class's edge (4750-5000 K reads
/// 0.59 on nine stars, 4500-4750 K 0.84 on two); 6875 K the hottest class's
/// centre (7000-7500 K reads 1.00 on five).
const RAMP_K: [(f64, f64); 2] = [(4500.0, 4750.0), (7500.0, 6875.0)];

/// The Sun's measured shape below 320 nm against the table's.
pub struct SunProfile {
    /// TSIS-1's band over its 320-1000 nm light, divided by the table's
    /// Sun's same, bands 0-34.
    pub p: [f64; UV],
    /// `p` weighted by the table's Sun's light over bands 0-34.
    pub mean: f64,
}

/// The light of `shares` in `bands`.
fn light(shares: &[f64], bands: (usize, usize)) -> f64 {
    shares[bands.0..bands.1].iter().sum()
}

/// The profile of the measured Sun `tsis` (240 shares) against the table's
/// Sun, interpolated between the uncorrected `rows` at [`SUN_ROWS_K`] and
/// [M/H] 0. An error when a row or a band is missing.
pub fn sun_profile(rows: &[Row], tsis: &[f64]) -> Result<SunProfile, String> {
    if tsis.len() != BANDS {
        return Err(format!("TSIS-1 has {} bands", tsis.len()));
    }
    let row = |t: f64| {
        rows.iter()
            .find(|r| r.metallicity == 0.0 && r.teff == t)
            .ok_or_else(|| format!("no row at {t} K, [M/H] 0"))
    };
    let (low, high) = (row(SUN_ROWS_K.0)?, row(SUN_ROWS_K.1)?);
    let f = (SUN_K - SUN_ROWS_K.0) / (SUN_ROWS_K.1 - SUN_ROWS_K.0);
    let sun: Vec<f64> = low
        .shares
        .iter()
        .zip(&high.shares)
        .map(|(a, b)| (1.0 - f) * a + f * b)
        .collect();
    let (sun_visible, tsis_visible) = (light(&sun, VISIBLE), light(tsis, VISIBLE));
    let mut p = [0.0; UV];
    for (b, p) in p.iter_mut().enumerate() {
        *p = (tsis[b] / tsis_visible) / (sun[b] / sun_visible);
    }
    let mean = (0..UV).map(|b| sun[b] * p[b]).sum::<f64>() / light(&sun, (0, UV));
    Ok(SunProfile { p, mean })
}

/// The measured level at `teff`, K: linear between [`CLASS_K`], held at
/// the end values beyond.
pub fn level(teff: f64) -> f64 {
    let t = teff.clamp(CLASS_K[0], CLASS_K[CLASS_K.len() - 1]);
    let i = CLASS_K[1..]
        .partition_point(|c| *c < t)
        .min(CLASS_K.len() - 2);
    let f = (t - CLASS_K[i]) / (CLASS_K[i + 1] - CLASS_K[i]);
    LEVEL[i] + f * (LEVEL[i + 1] - LEVEL[i])
}

/// The ramps' weight at `teff`, K: 1 over 4750-6875 K, linear to 0 at
/// 4500 and 7500 K ([`RAMP_K`]), 0 beyond.
pub fn weight(teff: f64) -> f64 {
    let ramp = |(zero, one): (f64, f64)| ((teff - zero) / (one - zero)).clamp(0.0, 1.0);
    ramp(RAMP_K[0]).min(ramp(RAMP_K[1]))
}

/// The row's target departure `D` at `teff` (K) and `metallicity` (dex):
/// its level relative to the Sun's, times the Sun's measured departure
/// `mean`, capped at 1 (Definition: the correction removes the models'
/// excess, never adds light).
pub fn departure(teff: f64, metallicity: f64, mean: f64) -> f64 {
    (level(teff) * (SLOPE * metallicity).exp() / level(SUN_K) * mean).min(1.0)
}

/// Corrects `row` below 320 nm to the measured stars, then renormalises
/// it; a row where the weight is 0 is left as it is.
pub fn correct(row: &mut Row, sun: &SunProfile) {
    let w = weight(row.teff);
    if w == 0.0 {
        return;
    }
    let own = (0..UV).map(|b| row.shares[b] * sun.p[b]).sum::<f64>() / light(&row.shares, (0, UV));
    let d = departure(row.teff, row.metallicity, sun.mean);
    for (b, share) in row.shares[..UV].iter_mut().enumerate() {
        *share *= 1.0 - w + w * sun.p[b] * d / own;
    }
    let total: f64 = row.shares.iter().sum();
    for share in &mut row.shares {
        *share /= total;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{BANDS, Row};

    /// A row of 240 equal shares.
    fn flat_row(teff: f64, metallicity: f64) -> Row {
        Row {
            metallicity,
            teff,
            gravity: 4.5,
            source: String::new(),
            shares: vec![1.0 / BANDS as f64; BANDS],
            balmer: 0.0,
            total: 1.0,
        }
    }

    /// A measured Sun whose bands 0-34 are `factor(b)` of the flat rows'.
    fn sun_from(factor: impl Fn(usize) -> f64) -> SunProfile {
        let rows = [flat_row(5700.0, 0.0), flat_row(5800.0, 0.0)];
        let tsis: Vec<f64> = (0..BANDS)
            .map(|b| if b < UV { factor(b) } else { 1.0 })
            .collect();
        sun_profile(&rows, &tsis).unwrap()
    }

    fn profile() -> SunProfile {
        sun_from(|_| 0.75)
    }

    /// From 0.95 at band 0 down to 0.65 at band 34.
    fn tilted_profile() -> SunProfile {
        sun_from(|b| 0.95 - 0.30 * b as f64 / (UV - 1) as f64)
    }

    fn uv_over_visible(shares: &[f64]) -> f64 {
        shares[..UV].iter().sum::<f64>() / shares[VISIBLE.0..VISIBLE.1].iter().sum::<f64>()
    }

    #[test]
    fn a_row_outside_the_measure_is_unchanged() {
        for t in [4400.0, 4500.0, 7500.0, 7600.0, 13_000.0] {
            let mut row = flat_row(t, 0.0);
            let before = row.shares.clone();
            correct(&mut row, &tilted_profile());
            assert_eq!(row.shares, before, "{t} K");
        }
    }

    #[test]
    fn the_suns_row_becomes_tsis() {
        // At 5772 K and [M/H] 0 the row's ultraviolet over visible is
        // TSIS-1's, bands 0-34 each taking the profile.
        let sun = profile();
        let mut row = flat_row(5772.0, 0.0);
        correct(&mut row, &sun);
        let r = uv_over_visible(&row.shares) / uv_over_visible(&flat_row(5772.0, 0.0).shares);
        assert!((r - sun.mean).abs() < 1e-12, "{r}");
    }

    #[test]
    fn the_cap_never_adds_light() {
        let sun = tilted_profile();
        for z in [-1.0, -0.5, 0.0, 0.5] {
            for t in (4500..=7500).step_by(25) {
                let t = f64::from(t);
                assert!(departure(t, z, sun.mean) <= 1.0, "{t} K, {z}");
                let mut row = flat_row(t, z);
                correct(&mut row, &sun);
                let before = uv_over_visible(&flat_row(t, z).shares);
                assert!(uv_over_visible(&row.shares) <= before + 1e-12, "{t} K, {z}");
            }
        }
    }

    #[test]
    fn a_rows_departure_is_its_target() {
        // On the tilted profile, a row whose ultraviolet is shaped unlike
        // the Sun's still gets 200-320 nm light over the model's of
        // 1 - w + w min(d, 1): each row is normalised by its own light.
        let sun = tilted_profile();
        for t in [4600.0, 5300.0, 6200.0, 7300.0] {
            let mut before = flat_row(t, 0.0);
            for (b, share) in before.shares[..UV].iter_mut().enumerate() {
                *share *= 0.2 + 2.0 * b as f64 / (UV - 1) as f64;
            }
            let mut row = before.clone();
            correct(&mut row, &sun);
            let got = uv_over_visible(&row.shares) / uv_over_visible(&before.shares);
            let w = weight(t);
            let want = 1.0 - w + w * departure(t, 0.0, sun.mean);
            assert!((got - want).abs() < 1e-12, "{t} K: {got} against {want}");
        }
    }

    #[test]
    fn the_level_passes_through_the_classes() {
        for (t, l) in [
            (5000.0, 0.584),
            (5375.0, 0.671),
            (5625.0, 0.776),
            (5875.0, 0.807),
            (6125.0, 0.827),
            (6375.0, 0.849),
            (6875.0, 0.937),
        ] {
            assert!((level(t) - l).abs() < 1e-12, "{t}");
        }
        assert_eq!(level(4000.0), 0.584);
        assert_eq!(level(8000.0), 0.937);
    }

    #[test]
    fn the_ramps_halve_at_their_middle() {
        assert_eq!(weight(4625.0), 0.5);
        assert_eq!(weight(7187.5), 0.5);
        assert_eq!(weight(4750.0), 1.0);
        assert_eq!(weight(6875.0), 1.0);
        assert_eq!(weight(4500.0), 0.0);
        assert_eq!(weight(7500.0), 0.0);
    }
}
