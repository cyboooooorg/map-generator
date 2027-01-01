// Expected values: Ganymede's terrains, from Pappalardo et al. 2004 and
// Collins et al. 2013 (Wiki study 122).

use super::*;
use crate::relief::generate;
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

#[test]
fn every_renewal_has_its_code() {
    let codes = TERRAINS.map(terrain_code);
    assert_eq!(codes, [1, 2, 3, 4, 5, 6, 7, 8]);
}
