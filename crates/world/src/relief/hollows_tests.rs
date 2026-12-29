use super::*;
use crate::fixtures::{mars_relief_fixture, relief_body};
use science::constants::{EARTH_MEAN_RADIUS, STANDARD_GRAVITY};
use timeline::fixtures::leaf;
use timeline::{LiquidKind, TectonicRegime, Trace};

#[test]
fn a_hollow_keeps_a_quarter_of_its_depth_and_its_outline() {
    // Face 0 is the sea. On another face, a hollow of two cells, 400 m and
    // 800 m under the channel at 100 m that joins it to the sea, on a
    // plateau at 300 m.
    let grid = Grid::new(8);
    let n = grid.cell_count();
    let mut h = vec![300.0_f32; n];
    let mut sea = vec![0_u8; n];
    h[..n / 6].fill(-50.0);
    sea[..n / 6].fill(1);
    // The rim cell is the lowest way out of the hollow: a channel of
    // cells at its height joins it to the sea.
    let (upper, lower) = (grid.cell(5, 4, 4), grid.cell(5, 5, 4));
    let mut channel = vec![upper];
    let mut from = vec![usize::MAX; n];
    from[upper] = upper;
    let end = 'search: {
        let mut i = 0;
        while i < channel.len() {
            for j in grid.neighbours(channel[i]) {
                if from[j] == usize::MAX && j != lower {
                    from[j] = channel[i];
                    if sea[j] == 1 {
                        break 'search j;
                    }
                    channel.push(j);
                }
            }
            i += 1;
        }
        panic!("the sea is reached")
    };
    let mut k = from[end];
    while k != upper {
        h[k] = 100.0;
        k = from[k];
    }
    h[upper] = -300.0;
    h[lower] = -700.0;
    let before = h.clone();
    shallow(&grid, &mut h, &sea);
    // The definition of the kept depth: 100 m less a quarter of each.
    assert_eq!((h[upper], h[lower]), (0.0, -100.0));
    for k in (0..n).filter(|&k| k != upper && k != lower) {
        assert_eq!(h[k], before[k], "cell {k}");
    }
}

#[test]
fn only_a_plate_world_whose_sea_can_cover_its_thin_crust_is_calibrated() {
    // Earth's thin crust covers 0.59 of it (Cogley 1984).
    let mut trace = Trace::new();
    let mut plates = |share| {
        let state = relief_body(
            &mut trace,
            TectonicRegime::Plates,
            EARTH_MEAN_RADIUS,
            STANDARD_GRAVITY.0,
            share,
        );
        calibrated(&Forcing::read(&state).unwrap())
    };
    assert!(plates(Some(0.71)) && plates(Some(0.60)));
    assert!(!plates(Some(0.58)) && !plates(Some(0.03)) && !plates(None));
    // The bound itself: one less the thick crust's share.
    let thin = 1.0 - continental_share(Analogue::Earth).get();
    assert!(plates(Some(thin)));
    // As wet, but without plates: its crusts are Mars's.
    let stagnant = mars_relief_fixture(&mut trace, Some(0.71));
    assert!(!calibrated(&Forcing::read(&stagnant).unwrap()));
    // A sea of another liquid, on plates and as wide.
    let mut nitrogen = relief_body(
        &mut trace,
        TectonicRegime::Plates,
        EARTH_MEAN_RADIUS,
        STANDARD_GRAVITY.0,
        Some(0.71),
    );
    let liquid = nitrogen.surface.as_mut().unwrap().liquid.as_mut().unwrap();
    liquid.kind = leaf(&mut trace, "liquid.kind", LiquidKind::Nitrogen);
    assert!(!calibrated(&Forcing::read(&nitrogen).unwrap()));
}
