// Expected values are the rules of docs/superpowers/specs/2026-12-03-w4b-surface-layers-design.md, "Material, in this order", rock"; the inputs are hand-built.

use super::*;

fn setup() -> (Grid, Metre, usize) {
    let grid = Grid::new(16);
    let n = grid.cell_count();
    (grid, Metre(6.0e6), n)
}

fn share(v: f64) -> Fraction {
    Fraction::new(v).unwrap()
}

fn picked(r: &[bool]) -> Vec<usize> {
    (0..r.len()).filter(|&k| r[k]).collect()
}

#[test]
fn zero_share_no_rock() {
    let (grid, radius, n) = setup();
    let r = rock(
        &grid,
        radius,
        &vec![0.0; n],
        &vec![0.0; n],
        &vec![true; n],
        share(0.0),
    );
    assert!(r.iter().all(|&x| !x));
}

#[test]
fn cones_come_first() {
    let (grid, radius, n) = setup();
    let (a, b) = (grid.cell(0, 3, 3), grid.cell(3, 5, 5));
    let mut cones = vec![0.0; n];
    cones[a] = 1.0;
    cones[b] = 2.0;
    let mut cand = vec![false; n];
    cand[a] = true;
    cand[b] = true;
    cand[grid.cell(0, 4, 4)] = true;
    cand[grid.cell(0, 8, 8)] = true;
    let r = rock(&grid, radius, &cones, &vec![0.0; n], &cand, share(0.25));
    assert_eq!(picked(&r), vec![b]);
}

#[test]
fn then_the_nearest_to_a_cone() {
    let (grid, radius, n) = setup();
    let cone = grid.cell(0, 8, 8);
    let near = grid.neighbours(cone).next().unwrap();
    let far = grid.cell(3, 2, 2);
    let mut cones = vec![0.0; n];
    cones[cone] = 1.0;
    let mut cand = vec![false; n];
    cand[near] = true;
    cand[far] = true;
    // Height favours the far cell: the distance must win.
    let mut height = vec![0.0; n];
    height[far] = 9.0;
    let r = rock(&grid, radius, &cones, &height, &cand, share(0.5));
    assert_eq!(picked(&r), vec![near]);
}

#[test]
fn without_cones_rock_follows_height() {
    let (grid, radius, n) = setup();
    let height: Vec<f32> = (0..n).map(|k| k as f32).collect();
    let cand: Vec<bool> = (0..n).map(|k| k < 10).collect();
    let r = rock(&grid, radius, &vec![0.0; n], &height, &cand, share(0.2));
    assert_eq!(picked(&r), vec![8, 9]);
}

#[test]
fn the_count_is_the_rounded_share() {
    let (grid, radius, n) = setup();
    let cand: Vec<bool> = (0..n).map(|k| k < 40).collect();
    let r = rock(
        &grid,
        radius,
        &vec![0.0; n],
        &vec![0.0; n],
        &cand,
        share(0.25),
    );
    assert_eq!(picked(&r).len(), 10);
}
