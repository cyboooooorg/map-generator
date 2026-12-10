//! The band means laid on `x = sin φ`.

use timeline::ZONAL_BANDS;

use super::band_segment;

/// The value at `x = sin φ` of the band means `rows`, each taken as the
/// value at its band's centre `x_i = −1 + (i + ½) h`: linear between the
/// two centres around `x`, and extrapolated linearly from the two
/// outermost centres poleward of them (`|x| > 1 − h/2`).
pub fn band_value(rows: &[f64; ZONAL_BANDS], x: f64) -> f64 {
    let (i, u) = band_segment(x);
    rows[i] + (rows[i + 1] - rows[i]) * u
}
