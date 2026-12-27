// Expected values are the rules of Wiki study 88 (#1313): Barnes,
// Callaghan & Wickert 2020 and 2021 for the hierarchy and its fill, the
// steady balance of each lake (Huybers, Rupper & Roe 2015; study 80
// § 8.4) and of a chain of lakes (Gauvain et al. 2026, Appendix B,
// Eq. 11); the inputs are hand-built.

use science::surface::runoff_mm;

use super::*;
use crate::surface::{lake_cells, lakes};

/// The grid, a pit A at a face's centre and a pit B 1 rad from it, and
/// each cell's angle from A and from B.
fn setup() -> (Grid, usize, usize, Vec<f64>, Vec<f64>) {
    let grid = Grid::new(16);
    let a = grid.cell(0, 8, 8);
    let angle = |p: [f64; 3], q: [f64; 3]| {
        (0..3)
            .map(|i| p[i] * q[i])
            .sum::<f64>()
            .clamp(-1.0, 1.0)
            .acos()
    };
    let b = (0..grid.cell_count())
        .min_by(|&i, &j| {
            let off = |k: usize| (angle(grid.point(k), grid.point(a)) - 1.0).abs();
            off(i).total_cmp(&off(j)).then(i.cmp(&j))
        })
        .unwrap();
    let from = |c: usize| -> Vec<f64> {
        (0..grid.cell_count())
            .map(|k| angle(grid.point(k), grid.point(c)))
            .collect()
    };
    let (ta, tb) = (from(a), from(b));
    (grid, a, b, ta, tb)
}

/// Two hollows in one bowl: A, the deeper, and B, 0.1 higher, meet at an
/// inner saddle about 0.55 high; the bowl's rim, at 2 rad from A and
/// 2 high, spills to a sea below every land height beyond 2.5 rad.
fn twins(ta: &[f64], tb: &[f64]) -> (Vec<f32>, Vec<u8>) {
    let height = ta
        .iter()
        .zip(tb)
        .map(|(&a, &b)| {
            if a > 2.5 {
                -4.0
            } else {
                a.min(b + 0.1).min(4.0 - a) as f32
            }
        })
        .collect();
    let sea = ta.iter().map(|&a| u8::from(a > 2.5)).collect();
    (height, sea)
}

/// The saddle between A and B: the cell on their great circle where the
/// two hollows' heights meet.
fn saddle(ta: &[f64], tb: &[f64]) -> usize {
    (0..ta.len())
        .filter(|&k| ta[k] < 1.0 && tb[k] < 1.0)
        .min_by(|&i, &j| {
            let gap = |k: usize| (ta[k] - (tb[k] + 0.1)).abs() + (ta[k] + tb[k] - 1.0).abs();
            gap(i).total_cmp(&gap(j)).then(i.cmp(&j))
        })
        .unwrap()
}

/// The steady balance of a floor's lakes against the water reaching it
/// (Gauvain et al. 2026, Eq. 11, per cell): what is left of the inflow
/// once every lake's net evaporation is paid, and the largest share one
/// cell of lake can take of it.
fn left_over(
    grid: &Grid,
    floor: &[usize],
    through: &[f64],
    lake: &[usize],
    p: &[f32],
    pet: &[f32],
) -> (f64, f64) {
    let inflow: f64 = floor.iter().map(|&k| through[k]).sum();
    let cost = |k: usize| {
        let (pk, ek) = (f64::from(p[k]), f64::from(pet[k]));
        (runoff_mm(pk, ek) + ek - pk) * grid.area(k)
    };
    let paid: f64 = lake.iter().map(|&k| cost(k)).sum();
    let largest = floor.iter().map(|&k| cost(k)).fold(0.0, f64::max);
    (inflow - paid, largest)
}

#[test]
fn a_floor_with_two_hollows_has_two_leaves_under_one_parent() {
    let (grid, a, b, ta, tb) = setup();
    let (height, sea) = twins(&ta, &tb);
    let drainage = Drainage::new(&grid, &height, &sea).unwrap();
    assert_eq!(drainage.floors().len(), 1, "one depression");
    let runoff = vec![[0.0]; grid.cell_count()];
    let rain = vec![0.0_f32; grid.cell_count()];
    let cells = Cells {
        runoff: &runoff,
        precipitation_mm: &rain,
        pet_mm: &rain,
    };
    let mut place = vec![u32::MAX; grid.cell_count()];
    let floor = Floor::new(&grid, &drainage, &height, &cells, 0, &mut place);
    let leaves: Vec<usize> = (0..floor.nodes.len())
        .filter(|&x| floor.nodes[x].children.is_empty())
        .collect();
    assert_eq!(leaves.len(), 2, "A and B");
    let top = floor.nodes.len() - 1;
    assert_eq!(floor.nodes[top].children.len(), 2);
    // Barnes et al. 2020 § 3.3: the outlet is the higher cell where the
    // two meet, above both pits and about at the saddle.
    let outlet = floor.nodes[top].cells[0];
    let s = height[saddle(&ta, &tb)];
    assert!(height[outlet] > height[a] && height[outlet] > height[b]);
    assert!(
        (height[outlet] - s).abs() < 0.1,
        "{} against {s}",
        height[outlet]
    );
}

#[test]
fn a_hollow_behind_a_saddle_holds_its_own_lake() {
    // Barnes, Callaghan & Wickert 2021 § 2.1: each sub-depression fills
    // from its own water; a dry climate leaves two closed lakes, the
    // saddle dry between them.
    let (grid, a, b, ta, tb) = setup();
    let (height, sea) = twins(&ta, &tb);
    let drainage = Drainage::new(&grid, &height, &sea).unwrap();
    let n = grid.cell_count();
    let (p, pet) = (vec![400.0_f32; n], vec![1000.0_f32; n]);
    let (found, through) = lakes(&grid, &drainage, &height, &p, &pet);
    let held = found[0].as_ref().expect("a closed floor");
    assert!(held.open.is_empty());
    assert!(held.closed.contains(&a) && held.closed.contains(&b));
    assert!(
        !held.closed.contains(&saddle(&ta, &tb)),
        "the saddle stays dry"
    );
    // Each lake stops within one cell of its balance: two lakes, two cells.
    let (left, largest) = left_over(
        &grid,
        &drainage.floors()[0],
        &through,
        &held.closed,
        &p,
        &pet,
    );
    assert!(
        (0.0..2.0 * largest).contains(&left),
        "{left} against {largest}"
    );
}

#[test]
fn a_hollow_too_dry_for_a_lake_holds_a_playa_beside_its_siblings_lake() {
    // Wiki study 101 § 6 (#1317): the rain falls on A's side; B receives
    // water for less than a cell of lake.
    let (grid, a, b, ta, tb) = setup();
    let (height, sea) = twins(&ta, &tb);
    let drainage = Drainage::new(&grid, &height, &sea).unwrap();
    let n = grid.cell_count();
    let dry = |k: usize| tb[k] + 0.1 < ta[k];
    let p: Vec<f32> = (0..n).map(|k| if dry(k) { 20.0 } else { 400.0 }).collect();
    let pet: Vec<f32> = (0..n)
        .map(|k| if dry(k) { 2000.0 } else { 1000.0 })
        .collect();
    let (found, _) = lakes(&grid, &drainage, &height, &p, &pet);
    let held = found[0].as_ref().expect("a closed floor");
    assert_eq!(held.playas, [b]);
    assert!(held.closed.contains(&a) && !held.closed.contains(&b));
}

#[test]
fn a_full_hollow_spills_into_its_sibling_as_an_open_lake() {
    // Wet over B's bottom (E < P), inside its basin: B fills to its
    // outlet and spills into A, which holds a closed lake (Barnes et
    // al. 2021 § 3.2; Gauvain et al. 2026, Eq. 11: the open lake at its
    // largest area, the closed one taking the rest).
    let (grid, a, b, ta, tb) = setup();
    let (height, sea) = twins(&ta, &tb);
    let drainage = Drainage::new(&grid, &height, &sea).unwrap();
    let n = grid.cell_count();
    let wet = |k: usize| tb[k] < 0.3;
    let p: Vec<f32> = (0..n)
        .map(|k| if wet(k) { 1000.0 } else { 400.0 })
        .collect();
    let pet: Vec<f32> = (0..n)
        .map(|k| if wet(k) { 800.0 } else { 1000.0 })
        .collect();
    let (found, through) = lakes(&grid, &drainage, &height, &p, &pet);
    let held = found[0].as_ref().expect("a closed floor");
    assert!(held.open.contains(&b), "B stands at its outlet");
    assert!(held.closed.contains(&a) && !held.closed.contains(&b));
    // No salt in the open lake: lake_cells marks only the closed one.
    let (salty, open) = lake_cells(&grid, &drainage, &found);
    assert!(open[b] && !salty[b] && salty[a]);
    let lake: Vec<usize> = held.closed.iter().chain(&held.open).copied().collect();
    let (left, largest) = left_over(&grid, &drainage.floors()[0], &through, &lake, &p, &pet);
    assert!((0.0..largest).contains(&left), "{left} against {largest}");
}

#[test]
fn two_full_hollows_merge_into_one_lake() {
    // Barnes et al. 2021 § 2.1: once both are full, their parent floods
    // on: one closed lake over A, B and the saddle.
    let (grid, a, b, ta, tb) = setup();
    let (height, sea) = twins(&ta, &tb);
    let drainage = Drainage::new(&grid, &height, &sea).unwrap();
    let n = grid.cell_count();
    let (p, pet) = (vec![700.0_f32; n], vec![1000.0_f32; n]);
    let (found, through) = lakes(&grid, &drainage, &height, &p, &pet);
    let held = found[0].as_ref().expect("a closed floor");
    assert!(held.open.is_empty());
    for k in [a, b, saddle(&ta, &tb)] {
        assert!(held.closed.contains(&k), "{k}");
    }
    let (left, largest) = left_over(
        &grid,
        &drainage.floors()[0],
        &through,
        &held.closed,
        &p,
        &pet,
    );
    assert!((0.0..largest).contains(&left), "{left} against {largest}");
}

/// Three hollows: A, B 1 rad from A, and C 1.5 rad from A beyond B, 0.15
/// higher than A. B and C meet first, at a saddle about 0.375 high; their
/// pair meets A about 0.55 high, under the bowl's rim.
fn triplet(grid: &Grid, ta: &[f64], tb: &[f64]) -> (Vec<f32>, Vec<u8>, usize) {
    let c = (0..ta.len())
        .min_by(|&i, &j| {
            let off = |k: usize| (ta[k] - 1.5).abs() + (tb[k] - 0.5).abs();
            off(i).total_cmp(&off(j)).then(i.cmp(&j))
        })
        .unwrap();
    let tc: Vec<f64> = (0..ta.len())
        .map(|k| {
            let (p, q) = (grid.point(k), grid.point(c));
            (0..3)
                .map(|i| p[i] * q[i])
                .sum::<f64>()
                .clamp(-1.0, 1.0)
                .acos()
        })
        .collect();
    let height = (0..ta.len())
        .map(|k| {
            if ta[k] > 2.5 {
                -4.0
            } else {
                ta[k].min(tb[k] + 0.1).min(tc[k] + 0.15).min(4.0 - ta[k]) as f32
            }
        })
        .collect();
    let sea = ta.iter().map(|&a| u8::from(a > 2.5)).collect();
    (height, sea, c)
}

#[test]
fn a_full_hollow_spills_into_a_pair_not_yet_merged() {
    // Barnes et al. 2021 § 3.2: A, full, spills into its sibling's
    // subtree, B and C, which have not merged; the water runs down one
    // steepest path to a pit there, whose lake takes it (Gauvain et
    // al. 2026, Eq. 11).
    let (grid, a, b, ta, tb) = setup();
    let (height, sea, c) = triplet(&grid, &ta, &tb);
    let drainage = Drainage::new(&grid, &height, &sea).unwrap();
    assert_eq!(drainage.floors().len(), 1, "one depression");
    let n = grid.cell_count();
    let runoff = vec![[0.0]; n];
    let rain = vec![0.0_f32; n];
    let cells = Cells {
        runoff: &runoff,
        precipitation_mm: &rain,
        pet_mm: &rain,
    };
    let mut place = vec![u32::MAX; n];
    let floor = Floor::new(&grid, &drainage, &height, &cells, 0, &mut place);
    let top = floor.nodes.len() - 1;
    let pair = floor.nodes[top]
        .children
        .iter()
        .copied()
        .find(|&x| !floor.nodes[x].children.is_empty())
        .expect("B and C under one parent");
    assert_eq!(floor.nodes[pair].children.len(), 2);
    // Wet over A's basin (E < P), very dry elsewhere: A fills and
    // spills less than B's and C's basins need to fill.
    let wet = |k: usize| ta[k] < 0.5;
    let p: Vec<f32> = (0..n)
        .map(|k| if wet(k) { 1000.0 } else { 200.0 })
        .collect();
    let pet: Vec<f32> = (0..n)
        .map(|k| if wet(k) { 800.0 } else { 1200.0 })
        .collect();
    let (found, through) = lakes(&grid, &drainage, &height, &p, &pet);
    let held = found[0].as_ref().expect("a closed floor");
    assert!(held.open.contains(&a), "A stands at its outlet");
    assert!(
        held.closed.contains(&b) && held.closed.contains(&c),
        "B and C hold their own lakes, not yet merged"
    );
    assert!(!held.closed.contains(&saddle(&ta, &tb)));
    // At most two closed lakes, B's and C's: each within a cell.
    let lake: Vec<usize> = held.closed.iter().chain(&held.open).copied().collect();
    let (left, largest) = left_over(&grid, &drainage.floors()[0], &through, &lake, &p, &pet);
    assert!(
        (0.0..2.0 * largest).contains(&left),
        "{left} against {largest}"
    );
}

/// A fork: A's hollow opens down a channel along the A–B line (its walls
/// rise with the distance `off` from the line) onto a ridge on that line,
/// between hollows Y and Z set symmetrically about it. The pass into Y
/// and Z's parent is on the line, so the descent from it splits.
fn fork(grid: &Grid, a: usize, b: usize, ta: &[f64]) -> (Vec<f32>, Vec<u8>) {
    let (pa, pb) = (grid.point(a), grid.point(b));
    let mut normal = [
        pa[1] * pb[2] - pa[2] * pb[1],
        pa[2] * pb[0] - pa[0] * pb[2],
        pa[0] * pb[1] - pa[1] * pb[0],
    ];
    let norm = normal.iter().map(|x| x * x).sum::<f64>().sqrt();
    normal.iter_mut().for_each(|x| *x /= norm);
    let dot = |p: [f64; 3], q: [f64; 3]| (0..3).map(|i| p[i] * q[i]).sum::<f64>();
    let angle = |p: [f64; 3], q: [f64; 3]| dot(p, q).clamp(-1.0, 1.0).acos();
    let n = grid.cell_count();
    let off: Vec<f64> = (0..n).map(|k| dot(grid.point(k), normal).asin()).collect();
    let foot = |side: f64| {
        (0..n)
            .min_by(|&i, &j| {
                let miss = |k: usize| (ta[k] - 1.3).abs() + (off[k] - side * 0.3).abs();
                miss(i).total_cmp(&miss(j)).then(i.cmp(&j))
            })
            .unwrap()
    };
    let (y, z) = (grid.point(foot(1.0)), grid.point(foot(-1.0)));
    let height = (0..n)
        .map(|k| {
            let p = grid.point(k);
            let pit = angle(p, y).min(angle(p, z)) + 0.1;
            if ta[k] > 2.5 {
                -4.0
            } else {
                (ta[k] + 2.0 * off[k].abs()).min(pit).min(4.0 - ta[k]) as f32
            }
        })
        .collect();
    let sea = ta.iter().map(|&t| u8::from(t > 2.5)).collect();
    (height, sea)
}

#[test]
fn a_spill_runs_down_one_steepest_path_in_each_child() {
    // Barnes et al. 2021 § 2.1: a spill goes to one leaf of the sibling
    // (its geolink), where Freeman's partition from the same outlet
    // reaches both of the pair's pits (Wiki study 88 § 7).
    let (grid, a, b, ta, _) = setup();
    let (height, sea) = fork(&grid, a, b, &ta);
    let drainage = Drainage::new(&grid, &height, &sea).unwrap();
    let n = grid.cell_count();
    let runoff = vec![[0.0]; n];
    let rain = vec![0.0_f32; n];
    // Definition: dry ground, so a small spill fills no hollow.
    let pet = vec![1000.0_f32; n];
    let cells = Cells {
        runoff: &runoff,
        precipitation_mm: &rain,
        pet_mm: &pet,
    };
    let mut place = vec![u32::MAX; n];
    let mut floor = Floor::new(&grid, &drainage, &height, &cells, 0, &mut place);
    let top = floor.nodes.len() - 1;
    let pair = floor.nodes[top]
        .children
        .iter()
        .copied()
        .find(|&x| !floor.nodes[x].children.is_empty())
        .expect("B and C under one parent");
    let in_pair = |f: &Floor, leaf: usize| f.child_of(top, leaf) == pair;
    let outlet = floor.nodes[top].cells[0];
    let mut poured = vec![0.0; drainage.floors()[0].len()];
    poured[floor.place[outlet] as usize] = 1.0;
    let freeman = floor.descend(poured);
    let reached = (0..freeman.len())
        .filter(|&l| freeman[l] > 0.0 && in_pair(&floor, l))
        .count();
    let amount = grid.area(outlet);
    floor.spill(top, &[pair], amount);
    let fed: Vec<usize> = (0..floor.nodes.len())
        .filter(|&x| floor.lakes[x].supply > 0.0 && in_pair(&floor, x))
        .collect();
    assert_eq!(fed.len(), 1, "one pit takes the spill: {fed:?}");
    assert!(reached > 1, "Freeman would reach {reached} pits");
}
