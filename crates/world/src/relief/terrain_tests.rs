// Expected values: Ganymede's terrains. The bright share and the lower bright
// terrain are Pappalardo et al. 2004's, the 0 to 500 m Schenk et al. 2021's,
// Galileo Regio's size NASA's (Wiki study 122).

use super::*;
use crate::relief::{craters, generate};
use crate::stats::connected_sets;
use timeline::fixtures::{earth_like_fixture, frac, leaf};
use timeline::{TectonicRegime, TerrainUnit, Trace};

/// An Earth-sized body whose ground is a lid `dark` Gyr old, 65 % of it
/// renewed `bright` Gyr ago.
fn two_terrains(dark: f64, bright: f64) -> PlanetState {
    let mut trace = Trace::new();
    let mut state = earth_like_fixture(&mut trace, 4.57);
    let mut unit = |age, share, renewal| TerrainUnit {
        age: leaf(&mut trace, "terrain.age", science::units::Gyr(age)),
        share: leaf(&mut trace, "terrain.share", frac(share)),
        renewal: leaf(&mut trace, "terrain.renewal", renewal),
    };
    let units = vec![
        unit(bright, 0.65, Renewal::TidalEpisode),
        unit(dark, 0.35, Renewal::IceLid),
    ];
    let surface = state.surface.as_mut().unwrap();
    surface.terrain.units = units;
    surface.regime = leaf(&mut trace, "regime", TectonicRegime::Stagnant);
    surface.liquid = None;
    state
}

#[test]
fn lanes_cover_their_share_and_leave_large_dark_blocks() {
    let grid = Grid::new(48);
    let mut largest = Vec::new();
    for seed in 1..=8 {
        let lanes = Lanes::of(&two_terrains(4.2, 2.0), Seed::new(seed)).unwrap();
        let lit: Vec<bool> = (0..grid.cell_count())
            .map(|k| lanes.covers(grid.point(k)))
            .collect();
        let area = |cells: &[usize]| cells.iter().map(|&k| grid.area(k)).sum::<f64>();
        let all = area(&(0..lit.len()).collect::<Vec<_>>());
        let bright = area(&(0..lit.len()).filter(|&k| lit[k]).collect::<Vec<_>>()) / all;
        // Half the largest lane, 900 km by 8 000 km, 8 % of Ganymede.
        assert!((bright - 0.65).abs() < 0.04, "seed {seed}: {bright}");
        let block = connected_sets(&grid, |k| !lit[k]).map(|set| area(&set) / all);
        largest.push(block.fold(0.0, f64::max));
    }
    largest.sort_by(f64::total_cmp);
    // Galileo Regio, the largest dark block: 8.9 % of the globe.
    assert!(largest[0] < 0.089 && largest[7] > 0.089, "{largest:?}");
}

#[test]
fn a_body_without_an_episode_has_no_lanes() {
    let mut trace = Trace::new();
    let state = earth_like_fixture(&mut trace, 4.57);
    assert!(Lanes::of(&state, Seed::new(1)).is_none());
}

/// The bright terrain lies 0 to 500 m under the dark one, and the field
/// names both renewals. Without an age, no crater is dug.
#[test]
fn the_bright_terrain_lies_lower() {
    let state = two_terrains(0.0, 0.0);
    let grid = Grid::new(24);
    let mut height = vec![0.0; grid.cell_count()];
    let field = Lanes::of(&state, Seed::new(3))
        .unwrap()
        .lay(&grid, &state, &mut height);
    let Values::U8(codes) = &field.values else {
        panic!("codes")
    };
    for (h, &code) in height.iter().zip(codes) {
        if code == terrain_code(Renewal::TidalEpisode) {
            assert!((-500.0..0.0).contains(h));
        } else {
            assert_eq!((code, *h), (terrain_code(Renewal::IceLid), 0.0));
        }
    }
    let relief = generate(&state, Seed::new(3), &grid).unwrap();
    assert!(relief.terrain.is_some_and(|t| t.categorical));
}

/// A small moon's episode renews as little as 1 %: it has its lanes too.
#[test]
fn a_small_share_has_its_lanes() {
    let grid = Grid::new(96);
    for seed in 1..=8 {
        let lanes = Lanes::with(0.01, Seed::new(seed));
        let lit = (0..grid.cell_count()).filter(|&k| lanes.covers(grid.point(k)));
        let bright = lit.map(|k| grid.area(k)).sum::<f64>()
            / (0..grid.cell_count()).map(|k| grid.area(k)).sum::<f64>();
        // The last lane brings them nearer: under twice the share.
        assert!(bright > 0.0 && bright < 0.02, "seed {seed}: {bright}");
    }
}

/// The lanes cut the craters older than them: with no crater of their own,
/// their ground is as [`Lanes::lay`] leaves it, and the dark one is not.
/// Those younger than the lanes mark them. The episode comes second here, as
/// where it covers less than the lid.
#[test]
fn only_young_craters_mark_the_lanes() {
    assert_eq!(marked(0.0), (false, true));
    assert_eq!(marked(4.1), (true, true));
}

/// Whether craters mark the lanes, `bright` Gyr old, and the dark terrain.
fn marked(bright: f64) -> (bool, bool) {
    let mut state = two_terrains(4.2, bright);
    state.surface.as_mut().unwrap().terrain.units.reverse();
    let grid = Grid::new(96);
    let seed = Seed::new(3);
    let lanes = Lanes::of(&state, seed).unwrap();
    let mut height = vec![0.0; grid.cell_count()];
    lanes.lay(&grid, &state, &mut height);
    let fresh = height.clone();
    let drawn = craters::craters(&grid, seed, &state, &mut height, None, None, Some(&lanes));
    assert!(drawn > 0);
    let dug = |k: usize| height[k] != fresh[k];
    let (lit, dark): (Vec<usize>, Vec<usize>) =
        (0..grid.cell_count()).partition(|&k| lanes.covers(grid.point(k)));
    (lit.into_iter().any(dug), dark.into_iter().any(dug))
}

/// The codes the documentation publishes.
#[test]
fn a_renewal_has_its_code() {
    assert_eq!(terrain_code(Renewal::IceLid), 5);
    assert_eq!(terrain_code(Renewal::TidalEpisode), 8);
}
