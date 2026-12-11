//! Numeric helpers shared by the laws: reading a table between its grid
//! points, the smooth step, and the halving of a bracket.
//!
//! Two lookups stay where they are, on purpose: `escape`'s `segment` takes
//! the segment on the left of a grid point and returns its index only, and
//! `energy_balance::insolation`'s `locate` computes the node on a regular
//! grid without a search. The root finders stay apart too: `balance`'s
//! `regula_falsi` (Illinois, never fails, returns the upper end of its
//! last bracket) and `structure`'s `brent` (fallible, returns its best
//! point) differ in contract and stopping rule, and their callers depend
//! on their exact iterates (#1186).
//!
//! The halvings of a bracket are [`bisect`], [`bisect_bracket`] and
//! [`try_bisect`]: a fixed number of midpoints, the comparison the
//! caller's. Four look-alikes stay apart: `energy_balance::moisture`'s
//! `monotone_root` stops on the width of the bracket (no step count),
//! `eos`'s `invert` and `energy_balance::insolation`'s Kepler solver
//! take Newton steps and fall back on a bisection only when a step
//! leaves the bracket, and `system`'s `thaw_search` halves the
//! geometric midpoint, not the arithmetic one.

use std::convert::Infallible;

/// Two neighbouring grid points around a value and the weight of the upper
/// one, in `[0, 1]`. `lo == hi` when the value falls on a grid point.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Bracket {
    pub lo: usize,
    pub hi: usize,
    pub weight: f64,
}

impl Bracket {
    /// The grid indices with a non-zero weight and their weights, which sum
    /// to 1.
    pub fn terms(self) -> impl Iterator<Item = (usize, f64)> {
        let pairs = if self.lo == self.hi {
            [(self.lo, 1.0), (self.hi, 0.0)]
        } else {
            [(self.lo, 1.0 - self.weight), (self.hi, self.weight)]
        };
        pairs.into_iter().filter(|&(_, weight)| weight > 0.0)
    }
}

/// The bracket of `x` in the increasing `grid`, the weight linear in `x`;
/// `None` outside the grid (or for NaN, or an empty grid).
pub(crate) fn bracket(grid: &[f64], x: f64) -> Option<Bracket> {
    bracket_by(grid.len(), |i| grid[i], x, |v| v)
}

/// As [`bracket`], the weight linear in `ln x` (all values positive).
pub(crate) fn bracket_log(grid: &[f64], x: f64) -> Option<Bracket> {
    bracket_by(grid.len(), |i| grid[i], x, f64::ln)
}

/// The bracket of `x` among `len` (at least one) increasing keys `key(i)`,
/// the weight linear in `scale(x)`; outside the keys, the first or the last
/// key alone (the value is held).
pub(crate) fn bracket_clamped(
    len: usize,
    key: impl Fn(usize) -> f64,
    x: f64,
    scale: impl Fn(f64) -> f64,
) -> Bracket {
    let at = |i| Bracket {
        lo: i,
        hi: i,
        weight: 0.0,
    };
    if x <= key(0) {
        return at(0);
    }
    bracket_by(len, key, x, scale).unwrap_or(at(len - 1))
}

fn bracket_by(
    len: usize,
    key: impl Fn(usize) -> f64,
    x: f64,
    scale: impl Fn(f64) -> f64,
) -> Option<Bracket> {
    if len == 0 || !(x >= key(0) && x <= key(len - 1)) {
        return None;
    }
    // The last key at or below `x`, by bisection: key(lo) <= x < key(hi).
    let (mut lo, mut hi) = (0, len);
    while hi - lo > 1 {
        let mid = lo + (hi - lo) / 2;
        if key(mid) <= x { lo = mid } else { hi = mid }
    }
    if key(lo) == x || lo == len - 1 {
        return Some(Bracket {
            lo,
            hi: lo,
            weight: 0.0,
        });
    }
    let hi = lo + 1;
    let (a, b) = (scale(key(lo)), scale(key(hi)));
    Some(Bracket {
        lo,
        hi,
        weight: (scale(x) - a) / (b - a),
    })
}

/// The bracket `[lo, hi]` after `steps` halvings: each midpoint goes to
/// `lo` when `go_up(mid)` holds and to `hi` otherwise, so `lo` is the end
/// where `go_up` is true and `hi` the end where it is false.
pub(crate) fn bisect_bracket(
    lo: f64,
    hi: f64,
    steps: usize,
    mut go_up: impl FnMut(f64) -> bool,
) -> (f64, f64) {
    match try_bisect_bracket(lo, hi, steps, |mid| Ok::<_, Infallible>(go_up(mid))) {
        Ok(bracket) => bracket,
        Err(never) => match never {},
    }
}

/// The middle of the bracket [`bisect_bracket`] leaves.
pub(crate) fn bisect(lo: f64, hi: f64, steps: usize, go_up: impl FnMut(f64) -> bool) -> f64 {
    let (lo, hi) = bisect_bracket(lo, hi, steps, go_up);
    0.5 * (lo + hi)
}

/// As [`bisect`], with a `go_up` that can fail: the first error is
/// returned.
pub(crate) fn try_bisect<E>(
    lo: f64,
    hi: f64,
    steps: usize,
    go_up: impl FnMut(f64) -> Result<bool, E>,
) -> Result<f64, E> {
    let (lo, hi) = try_bisect_bracket(lo, hi, steps, go_up)?;
    Ok(0.5 * (lo + hi))
}

/// The one loop of the bisections ([`bisect_bracket`]), with a `go_up`
/// that can fail.
fn try_bisect_bracket<E>(
    mut lo: f64,
    mut hi: f64,
    steps: usize,
    mut go_up: impl FnMut(f64) -> Result<bool, E>,
) -> Result<(f64, f64), E> {
    for _ in 0..steps {
        let mid = 0.5 * (lo + hi);
        if go_up(mid)? {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    Ok((lo, hi))
}

/// `x` clamped to the first and last values of the increasing `grid`. An
/// infinity lands on its end; a NaN would land on the first value, which
/// debug builds refuse (#1185).
pub(crate) fn clamp_to(grid: &[f64], x: f64) -> f64 {
    debug_assert!(!x.is_nan(), "clamp_to of NaN");
    x.max(grid[0]).min(grid[grid.len() - 1])
}

/// `a` at weight 0, `b` at weight 1.
pub(crate) fn lerp(a: f64, b: f64, weight: f64) -> f64 {
    a + (b - a) * weight
}

/// Definition: the smooth step (cubic Hermite), `3t² − 2t³` of
/// `t = (x − lo) / (hi − lo)` clamped to `[0, 1]`: 0 at `lo`, 1 at `hi`,
/// flat at both ends.
pub fn smoothstep(lo: f64, hi: f64, x: f64) -> f64 {
    let t = ((x - lo) / (hi - lo)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Definition: a test grid.
    const GRID: [f64; 3] = [1.0, 2.0, 4.0];

    #[test]
    #[cfg(debug_assertions)]
    #[should_panic(expected = "clamp_to of NaN")]
    fn clamp_to_refuses_nan_in_debug_builds() {
        let _ = clamp_to(&GRID, f64::NAN);
    }

    #[test]
    fn a_bracket_weighs_the_upper_point() {
        let b = bracket(&GRID, 3.0).unwrap();
        assert_eq!((b.lo, b.hi, b.weight), (1, 2, 0.5));
        let log = bracket_log(&GRID, 2.0_f64.powf(1.5)).unwrap();
        assert!((log.weight - 0.5).abs() < 1e-12);
    }

    #[test]
    fn a_grid_point_is_used_alone() {
        for (i, x) in GRID.iter().enumerate() {
            let terms: Vec<_> = bracket(&GRID, *x).unwrap().terms().collect();
            assert_eq!(terms, vec![(i, 1.0)]);
        }
    }

    #[test]
    fn outside_the_grid_there_is_no_bracket() {
        assert_eq!(bracket(&GRID, 0.5), None);
        assert_eq!(bracket(&GRID, f64::NAN), None);
        let held = bracket_clamped(GRID.len(), |i| GRID[i], 9.0, |v| v);
        assert_eq!(held.terms().collect::<Vec<_>>(), vec![(2, 1.0)]);
    }

    #[test]
    fn the_bisection_finds_the_last_key_at_or_below() {
        // Definition: the bracket's lower point is the last key at or
        // below `x`, which a linear scan finds too.
        let grid: Vec<f64> = (0..13).map(|i| f64::from(i * i)).collect();
        let xs = (0..=1440).map(|i| f64::from(i) / 10.0);
        for x in xs {
            let b = bracket(&grid, x).unwrap();
            let lo = grid.iter().rposition(|&g| g <= x).unwrap();
            assert_eq!(b.lo, lo, "{x}");
            assert_eq!(b.hi, if grid[lo] == x { lo } else { lo + 1 }, "{x}");
        }
        assert_eq!(bracket(&[3.0], 3.0).map(|b| (b.lo, b.hi)), Some((0, 0)));
        assert_eq!(bracket(&[3.0, 5.0], 4.0).map(|b| b.lo), Some(0));
        let below = bracket_clamped(grid.len(), |i| grid[i], -1.0, |v| v);
        assert_eq!((below.lo, below.hi), (0, 0));
    }

    #[test]
    fn a_bisection_finds_the_square_root_of_two() {
        let root = bisect(0.0, 2.0, 60, |x| x * x < 2.0);
        assert!((root - 2.0_f64.sqrt()).abs() < 1e-15);
        let (lo, hi) = bisect_bracket(0.0, 2.0, 3, |x| x * x < 2.0);
        // 1, then 1.5 (too high), then 1.25 (below): [1.25, 1.5].
        assert_eq!((lo, hi), (1.25, 1.5));
    }

    #[test]
    fn a_failing_bisection_returns_the_error() {
        let fails = try_bisect(0.0, 2.0, 60, |x| {
            if x >= 1.0 {
                Err("high")
            } else {
                Ok(x * x < 2.0)
            }
        });
        assert_eq!(fails, Err("high"));
        let ok: Result<f64, ()> = try_bisect(0.0, 2.0, 60, |x| Ok(x * x < 2.0));
        assert_eq!(ok, Ok(bisect(0.0, 2.0, 60, |x| x * x < 2.0)));
    }

    #[test]
    fn the_smooth_step_is_flat_at_both_ends() {
        assert!(smoothstep(0.0, 1.0, 0.01) < 0.01 && smoothstep(0.0, 1.0, 0.99) > 0.99);
        assert_eq!(smoothstep(1.0, 2.0, 0.5), 0.0);
        assert_eq!(smoothstep(1.0, 2.0, 1.5), 0.5);
        assert_eq!(smoothstep(1.0, 2.0, 3.0), 1.0);
    }
}
