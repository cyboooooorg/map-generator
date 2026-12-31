// Expected values are the rules of docs/superpowers/specs/2026-12-03-w4b-surface-layers-design.md, "Material, in this order"; the inputs are hand-built.

use super::*;
use crate::Note;
use crate::climate::{Rain, Steps};
use crate::surface::material_code;
use science::energy_balance::moisture::latent_heat;
use science::radiation::gases::Weights;
use science::surface::runoff_mm;
use science::units::{
    Bar, Fraction, Kelvin, KilogramPerSquareMetreSecond, MetrePerSecondSquared, Radian,
};
use timeline::{IceEdge, SeasonalProfile, ZONAL_BANDS, ZonalWater};

const RADIUS: Metre = Metre(6.0e6);

fn forcing(plants: bool, young: f64) -> Forcing {
    Forcing {
        liquid: Some(LiquidKind::Water),
        plants,
        young_lava: Fraction::new(young).unwrap(),
        ice_crust: false,
        year: Day(365.25),
        can_be_liquid: true,
    }
}

/// The available energy of every band and step, W m⁻².
const AVAILABLE: f64 = 100.0;

/// An Earth-like air at 1 bar over 288 K bands, with a water cycle whose
/// available energy is [`AVAILABLE`] everywhere.
fn climate(ice_edge: IceEdge) -> climate::Forcing {
    let rows = || {
        (0..ZONAL_BANDS)
            .map(|_| std::array::from_fn(|_| Kelvin(288.0)))
            .collect::<Vec<_>>()
    };
    let flux = || vec![[KilogramPerSquareMetreSecond(3e-5); SEASON_STEPS]; ZONAL_BANDS];
    let water = ZonalWater::new(
        flux(),
        vec![[KilogramPerSquareMetreSecond(0.0); SEASON_STEPS]; ZONAL_BANDS],
        vec![[WattPerSquareMetre(AVAILABLE); SEASON_STEPS]; ZONAL_BANDS],
        Radian(0.5),
    )
    .unwrap();
    climate::Forcing {
        profile: SeasonalProfile::new(rows(), rows()).unwrap(),
        ice_edge,
        ice_sheet_edge: ice_edge,
        lapse: 0.0,
        water: Some(water),
        air: Weights {
            n2: 0.78,
            o2: 0.21,
            ar: 0.01,
            ..Weights::default()
        },
        pressure: Bar(1.0),
        gravity: MetrePerSecondSquared(9.81),
        // No turn, no wet and dry side of the land (`land_wave`).
        rotation: science::units::Day(f64::INFINITY),
        other_sea: false,
    }
}

/// Sea where the sine of the latitude is below -0.8; land elsewhere,
/// above the waterline,
/// at 288 K and 3e-5 kg m^-2 s^-1 (about 950 mm a year) except on the
/// cells `cold` picks, at 250 K.
struct World {
    grid: Grid,
    height: Vec<f32>,
    sea: Vec<u8>,
    cold: Vec<bool>,
}

fn world() -> World {
    let grid = Grid::new(8);
    let n = grid.cell_count();
    let sea: Vec<u8> = (0..n).map(|k| u8::from(grid.point(k)[2] < -0.8)).collect();
    // The land above the waterline, rising to the north.
    let height = (0..n)
        .map(|k| {
            if sea[k] == 1 {
                -1.0
            } else {
                grid.point(k)[2] as f32 + 1.0
            }
        })
        .collect();
    let cold = (0..n).map(|k| grid.point(k)[2] > 0.8).collect();
    World {
        grid,
        height,
        sea,
        cold,
    }
}

fn run(w: &World, f: &Forcing, ice_edge: IceEdge, wet: bool, cones: &[f32]) -> Layers {
    try_run(w, f, &climate(ice_edge), wet, cones, |_, _| None).unwrap()
}

/// [`run`] on the climate `c`, the step temperature of `(step, cell)`
/// replaced by `kelvin`'s where it gives one.
fn try_run(
    w: &World,
    f: &Forcing,
    c: &climate::Forcing,
    wet: bool,
    cones: &[f32],
    kelvin: impl Fn(usize, usize) -> Option<f32>,
) -> Result<Layers, SurfaceError> {
    let n = w.grid.cell_count();
    let steps = Steps::from_fn(n, |s, k| {
        kelvin(s, k).unwrap_or(if w.cold[k] { 250.0 } else { 288.0 })
    });
    let rain = Rain::from_fn(n, |_, _| 3e-5);
    layers(
        f,
        c,
        &w.grid,
        RADIUS,
        &steps,
        wet.then_some(&rain),
        &w.height,
        &w.sea,
        cones,
    )
}

fn get<'a>(l: &'a Layers, code: &'static str) -> Option<&'a Field> {
    l.fields
        .iter()
        .find(|(id, _)| id.0 == Code::of(code))
        .map(|(_, f)| f)
}

fn material(l: &Layers) -> Vec<u8> {
    match &get(l, MATERIAL).unwrap().values {
        Values::U8(v) => v.clone(),
        _ => panic!("material is U8"),
    }
}

fn floats(l: &Layers, code: &'static str) -> Vec<f32> {
    match &get(l, code).unwrap().values {
        Values::F32(v) => v.clone(),
        _ => panic!("F32 field"),
    }
}

#[test]
fn a_dry_world_has_no_snow_or_plants() {
    let w = world();
    let l = run(
        &w,
        &forcing(true, 0.2),
        IceEdge::None,
        false,
        &vec![0.0; w.sea.len()],
    );
    assert!(get(&l, SNOW_SEASON).is_none() && get(&l, VEGETATION).is_none());
    assert!(material(&l).iter().all(|m| [0, 2, 3].contains(m)));
}

#[test]
fn without_a_water_balance_a_pit_off_the_sea_is_dry() {
    // Wiki study 95 (#773): the sea alone covers the ocean share, so a
    // pit whose water has no balance adds none.
    let mut w = world();
    let pit = (0..w.sea.len())
        .find(|&k| w.grid.point(k)[2].abs() < 0.1)
        .unwrap();
    w.height[pit] = -5.0;
    let no_heat = vec![0.0; w.sea.len()];
    let frozen = Forcing {
        can_be_liquid: false,
        ..forcing(true, 0.0)
    };
    for (f, rain) in [(&forcing(true, 0.0), false), (&frozen, true)] {
        let l = run(&w, f, IceEdge::None, rain, &no_heat);
        let Values::U8(liquid) = &get(&l, LIQUID).unwrap().values else {
            panic!("liquid is U8")
        };
        assert_eq!(liquid, &w.sea, "rain {rain}");
    }
}

#[test]
fn ice_wins_over_rock() {
    let w = world();
    let n = w.sea.len();
    let l = run(
        &w,
        &forcing(true, 1.0),
        IceEdge::Cap { x: 0.8 },
        false,
        &vec![0.0; n],
    );
    let m = material(&l);
    assert!((0..n).filter(|&k| w.cold[k]).all(|k| m[k] == 1));
    assert!(
        (0..n)
            .filter(|&k| w.sea[k] == 0 && !w.cold[k])
            .all(|k| m[k] == 3)
    );
}

#[test]
fn without_a_water_cycle_the_land_ice_is_the_sheets() {
    // #1018: a profile cold everywhere (a global ice line) over a water
    // that reaches the caps only; the land ice is the sheets, not the
    // line.
    let w = world();
    let n = w.sea.len();
    let mut c = climate(IceEdge::Global);
    c.ice_sheet_edge = IceEdge::Cap { x: 0.8 };
    let l = try_run(&w, &forcing(true, 1.0), &c, false, &vec![0.0; n], |_, _| {
        None
    })
    .unwrap();
    let m = material(&l);
    assert!((0..n).filter(|&k| w.cold[k]).all(|k| m[k] == 1));
    assert!(
        (0..n)
            .filter(|&k| w.sea[k] == 0 && !w.cold[k])
            .all(|k| m[k] == 3)
    );
}

/// #1604 (Wiki study 115): where the crust is ice, bare land is ice
/// beyond the climate's sheets and snow too, with a water cycle or not.
#[test]
fn an_ice_crust_is_bare_ice() {
    let w = world();
    let n = w.sea.len();
    let rocky = forcing(false, 1.0);
    let icy = Forcing {
        ice_crust: true,
        ..rocky.clone()
    };
    for wet in [false, true] {
        let without = material(&run(&w, &rocky, IceEdge::None, wet, &vec![0.0; n]));
        assert!(
            without.contains(&material_code(Material::Rock)),
            "wet {wet}"
        );
        let l = run(&w, &icy, IceEdge::None, wet, &vec![0.0; n]);
        let m = material(&l);
        let lake = get(&l, LIQUID).unwrap();
        let Values::U8(liquid) = &lake.values else {
            panic!("the liquid is codes");
        };
        assert!(
            (0..n)
                .filter(|&k| liquid[k] == 0)
                .all(|k| m[k] == material_code(Material::Ice)),
            "wet {wet}"
        );
    }
}

#[test]
fn plants_need_modern_life() {
    let w = world();
    let cones = vec![0.0; w.sea.len()];
    let l = run(&w, &forcing(false, 0.0), IceEdge::None, true, &cones);
    assert!(get(&l, VEGETATION).is_none());
    assert!(get(&l, SNOW_SEASON).is_some());
    assert!(l.notes.contains(&Note::NoPlants));
}

#[test]
fn vegetation_is_zero_on_ice_and_salt() {
    let w = world();
    let cones = vec![0.0; w.sea.len()];
    let l = run(&w, &forcing(true, 0.0), IceEdge::None, true, &cones);
    let (m, v) = (material(&l), floats(&l, VEGETATION));
    assert!(m.contains(&1), "the cold cells hold ice");
    assert!(
        (0..m.len())
            .filter(|&k| [0, 1, 5].contains(&m[k]))
            .all(|k| v[k] == 0.0)
    );
    assert!((0..m.len()).any(|k| m[k] == 4 && v[k] > 0.0));
}

/// #992 (study 50 § 3.4): under a water cycle, land whose every step
/// is below 0 °C is regolith, land with one step above it is soil. The
/// cold cells and the once-thawed one get no precipitation, so no pack
/// makes them ice.
#[test]
fn land_that_never_thaws_is_regolith() {
    let w = world();
    let n = w.sea.len();
    let once = warm_land(&w);
    let steps = Steps::from_fn(n, |s, k| match () {
        () if w.cold[k] => 250.0,
        () if k == once => {
            if s == 0 {
                280.0
            } else {
                250.0
            }
        }
        () => 288.0,
    });
    let rain = Rain::from_fn(n, |_, k| if w.cold[k] || k == once { 0.0 } else { 3e-5 });
    let l = layers(
        &forcing(false, 0.0),
        &climate(IceEdge::None),
        &w.grid,
        RADIUS,
        &steps,
        Some(&rain),
        &w.height,
        &w.sea,
        &vec![0.0; n],
    )
    .unwrap();
    let m = material(&l);
    let land = |k: usize| w.sea[k] == 0;
    assert!((0..n).any(|k| land(k) && w.cold[k]));
    assert!(
        (0..n)
            .filter(|&k| land(k) && w.cold[k])
            .all(|k| m[k] == material_code(Material::Regolith))
    );
    assert_eq!(m[once], material_code(Material::Soil));
    assert!(
        (0..n)
            .filter(|&k| land(k) && !w.cold[k])
            .all(|k| m[k] == material_code(Material::Soil))
    );
}

/// #1011 (study 50 § 3.7): where liquid water cannot stand at the
/// surface (below water's triple point), the map lays no soil and no
/// salt: the ground is regolith. A dry bowl (about 500 mm a year under a
/// warm air, below its evaporation) holds salt and soil when liquid water
/// can stand.
#[test]
fn no_soil_or_salt_where_water_cannot_be_liquid() {
    let grid = Grid::new(16);
    let c = grid.point(grid.cell(0, 8, 8));
    let n = grid.cell_count();
    let theta: Vec<f64> = (0..n)
        .map(|k| {
            let p = grid.point(k);
            (0..3)
                .map(|a| p[a] * c[a])
                .sum::<f64>()
                .clamp(-1.0, 1.0)
                .acos()
        })
        .collect();
    let sea: Vec<u8> = theta.iter().map(|&t| u8::from(t > 2.5)).collect();
    let height: Vec<f32> = theta
        .iter()
        .map(|&t| {
            if t > 2.5 {
                -4.0
            } else {
                (t.min(4.0 - t) + 0.1) as f32
            }
        })
        .collect();
    let steps = Steps::from_fn(n, |_, _| 288.0);
    let rain = Rain::from_fn(n, |_, _| 1.6e-5);
    let lay = |f: &Forcing| {
        material(
            &layers(
                f,
                &climate(IceEdge::None),
                &grid,
                RADIUS,
                &steps,
                Some(&rain),
                &height,
                &sea,
                &vec![0.0; n],
            )
            .unwrap(),
        )
    };
    let wet = lay(&forcing(false, 0.0));
    assert!(
        wet.contains(&material_code(Material::Soil)),
        "the land is soil"
    );
    assert!(
        wet.contains(&material_code(Material::Salt)),
        "the bowl holds salt"
    );
    let dry = lay(&Forcing {
        can_be_liquid: false,
        ..forcing(false, 0.0)
    });
    for k in (0..n).filter(|&k| sea[k] == 0) {
        let expected =
            if [material_code(Material::Soil), material_code(Material::Salt)].contains(&wet[k]) {
                material_code(Material::Regolith)
            } else {
                wet[k]
            };
        assert_eq!(dry[k], expected, "cell {k}, {} with liquid water", wet[k]);
    }
}

/// The first land cell that is not cold.
fn warm_land(w: &World) -> usize {
    (0..w.sea.len())
        .find(|&k| w.sea[k] == 0 && !w.cold[k])
        .unwrap()
}

/// The PET of a step at 288 K under the test air at 1 bar with `A`
/// available, mm.
fn step_pet(available: f64, seconds: f64) -> f64 {
    let air = climate(IceEdge::None).air.partial_pressures();
    let edge = Edge::at(Pascal(1e5), &air).unwrap();
    potential_mm(
        Kelvin(288.0),
        Pascal(1e5),
        &air,
        WattPerSquareMetre(available),
        seconds,
        edge,
    )
}

/// A wiring test: the vegetation reads [`potential_mm`] (its values are
/// the evaporation tests' in `science`).
#[test]
fn vegetation_is_wired_to_potential_mm() {
    let w = world();
    let cones = vec![0.0; w.sea.len()];
    let l = run(&w, &forcing(true, 0.0), IceEdge::None, true, &cones);
    let (m, v) = (material(&l), floats(&l, VEGETATION));
    let k = (0..m.len()).find(|&k| m[k] == 4 && !w.cold[k]).unwrap();
    // By hand: twelve steps of η(288 K, 1 bar)·A/L(288 K) over a twelfth
    // of the year, A being the same in every band.
    let seconds = Second::from(Day(365.25 / 12.0)).0;
    let pet = 12.0 * step_pet(AVAILABLE, seconds);
    let precipitation = 12.0 * 3e-5 * seconds;
    let swi = summer_warmth(&[288.0 - ZERO_CELSIUS; 12], Day(365.25));
    let expected = vegetation_cover(precipitation / pet, swi);
    assert!(
        (f64::from(v[k]) - expected).abs() < 1e-6,
        "{} against {expected}",
        v[k]
    );
}

#[test]
fn a_non_finite_step_temperature_is_an_error() {
    let w = world();
    let cones = vec![0.0; w.sea.len()];
    let k = warm_land(&w);
    let error = try_run(
        &w,
        &forcing(true, 0.0),
        &climate(IceEdge::None),
        true,
        &cones,
        |s, c| (s == 3 && c == k).then_some(f32::NAN),
    )
    .unwrap_err();
    assert_eq!(error, SurfaceError::NotFinite { cell: k, step: 3 });
    assert_eq!(
        error.to_string(),
        format!("world.surface.not-finite: cell={k}, step=3")
    );
}

/// `A` is read by latitude: with no energy in the southern bands and
/// [`AVAILABLE`] in the northern ones, a southern land cell has no PET
/// (its aridity index is infinite) and a northern one the PET of the
/// uniform case, so the southern cell is greener.
#[test]
fn vegetation_reads_the_available_energy_of_its_band() {
    let w = world();
    let cones = vec![0.0; w.sea.len()];
    let mut c = climate(IceEdge::None);
    let flux = || vec![[KilogramPerSquareMetreSecond(3e-5); SEASON_STEPS]; ZONAL_BANDS];
    let available = (0..ZONAL_BANDS)
        .map(|b| {
            let a = if b < ZONAL_BANDS / 2 { 0.0 } else { AVAILABLE };
            [WattPerSquareMetre(a); SEASON_STEPS]
        })
        .collect();
    c.water = Some(
        ZonalWater::new(
            flux(),
            vec![[KilogramPerSquareMetreSecond(0.0); SEASON_STEPS]; ZONAL_BANDS],
            available,
            Radian(0.5),
        )
        .unwrap(),
    );
    let l = try_run(&w, &forcing(true, 0.0), &c, true, &cones, |_, _| None).unwrap();
    let (m, v) = (material(&l), floats(&l, VEGETATION));
    // Away from the equator, where the bands' values are interpolated.
    let at = |south: bool| {
        (0..m.len())
            .find(|&k| {
                let x = w.grid.point(k)[2];
                m[k] == 4 && !w.cold[k] && if south { x < -0.2 } else { x > 0.2 }
            })
            .unwrap()
    };
    let seconds = Second::from(Day(365.25 / 12.0)).0;
    let swi = summer_warmth(&[288.0 - ZERO_CELSIUS; 12], Day(365.25));
    let precipitation = 12.0 * 3e-5 * seconds;
    let north = vegetation_cover(precipitation / (12.0 * step_pet(AVAILABLE, seconds)), swi);
    let south = vegetation_cover(f64::INFINITY, swi);
    let (ks, kn) = (at(true), at(false));
    assert!(
        (f64::from(v[ks]) - south).abs() < 1e-6,
        "{} against {south}",
        v[ks]
    );
    assert!(
        (f64::from(v[kn]) - north).abs() < 1e-6,
        "{} against {north}",
        v[kn]
    );
    assert!(v[ks] > v[kn]);
}

/// A thin air over a frozen sea (6 hPa, under water's triple point):
/// 288 K is past `e_s = p_s`, `η` and the bulk limit hold their edge
/// values at the frost point, and the layers are laid. The limit binds
/// there (`E_e` under `η_e A / L`), so the PET of a step is `E_e` × its
/// seconds.
#[test]
fn a_thin_air_holds_eta_at_the_frost_point() {
    let w = world();
    let cones = vec![0.0; w.sea.len()];
    let mut thin = climate(IceEdge::None);
    thin.pressure = Bar(0.006);
    let l = try_run(&w, &forcing(true, 0.0), &thin, true, &cones, |_, _| None).unwrap();
    let (m, v) = (material(&l), floats(&l, VEGETATION));
    let k = (0..m.len()).find(|&k| m[k] == 4 && !w.cold[k]).unwrap();
    let edge = Edge::at(Pascal::from(thin.pressure), &thin.air.partial_pressures()).unwrap();
    let seconds = Second::from(Day(365.25 / 12.0)).0;
    let pet = 12.0 * edge.limit.0 * seconds;
    let uncapped = edge.efficiency * AVAILABLE / latent_heat(Kelvin(288.0));
    assert!(edge.limit.0 < uncapped, "the limit binds");
    let precipitation = 12.0 * 3e-5 * seconds;
    let swi = summer_warmth(&[288.0 - ZERO_CELSIUS; 12], Day(365.25));
    let expected = vegetation_cover(precipitation / pet, swi);
    assert!(
        (f64::from(v[k]) - expected).abs() < 1e-6,
        "{} against {expected}",
        v[k]
    );
}

#[test]
fn polar_extrapolation_of_the_available_energy_is_held_at_zero() {
    let mut available = vec![[0.0; ZONAL_BANDS]; SEASON_STEPS];
    available[0][1] = 10.0;
    let c = climate(IceEdge::None);
    let air = c.air.partial_pressures();
    let evaporation = Evaporation {
        pressure: Pascal(1e5),
        air,
        sublimation: Sublimation::new(Pascal(1e5), &air, c.gravity),
        available,
        edge: Edge::at(Pascal(1e5), &air).unwrap(),
    };
    // Expected: the spec's rule, `A` "read between band centres by
    // `band_value` and held at 0 or more"
    // (docs/superpowers/specs/2026-12-03-w4b-surface-layers-design.md,
    // The rules). Poleward of the first band centre the line through 0
    // and 10 W m⁻² dips below 0.
    assert!(band_value(&evaporation.available[0], -0.999) < 0.0);
    assert_eq!(evaporation.step(0, -0.999, 288.0, 1.0), 0.0);
}

/// #1073: the per-cell pass runs on rayon's threads; the layers, and the
/// error of an input with two bad cells (the first in index order), do not
/// depend on the thread count.
#[test]
fn the_layers_do_not_depend_on_the_thread_count() {
    let w = world();
    let f = forcing(true, 1.0);
    let c = climate(IceEdge::None);
    let n = w.grid.cell_count();
    let bad = |s: usize, k: usize| (s == 3 && (k == n / 3 || k == n - 5)).then_some(f32::NAN);
    let on = |threads: usize| {
        rayon::ThreadPoolBuilder::new()
            .num_threads(threads)
            .build()
            .unwrap()
            .install(|| {
                (
                    try_run(&w, &f, &c, true, &vec![0.0; n], |_, _| None),
                    try_run(&w, &f, &c, true, &vec![0.0; n], bad),
                )
            })
    };
    let (one, one_err) = on(1);
    let (four, four_err) = on(4);
    assert_eq!(one.unwrap(), four.unwrap());
    let err = one_err.unwrap_err();
    assert!(matches!(err, SurfaceError::NotFinite { cell, .. } if cell == n / 3));
    assert_eq!(err, four_err.unwrap_err());
}

#[test]
fn material_codes_follow_the_table() {
    for (i, m) in Material::ALL.iter().enumerate() {
        assert_eq!(usize::from(material_code(*m)), i + 1);
        assert_eq!(material_from_code(material_code(*m)), Some(*m));
    }
    assert_eq!(material_from_code(SEA_CODE), None);
    assert_eq!(material_from_code(7), None);
}

/// The runoff of a warm land cell of [`world`], m³ s⁻¹ over its area: Fu's
/// runoff of its annual rain and PET (as in
/// [`vegetation_is_wired_to_potential_mm`]) over the year.
fn own_discharge(w: &World, k: usize) -> f64 {
    let seconds = Second::from(Day(365.25 / 12.0)).0;
    let pet = 12.0 * step_pet(AVAILABLE, seconds);
    let precipitation = 12.0 * 3e-5 * seconds;
    let year = Second::from(Day(365.25)).0;
    runoff_mm(precipitation, pet) / 1000.0 * w.grid.area(k) * RADIUS.0 * RADIUS.0 / year
}

/// The discharge is the runoff of the land carried down the drainage: a
/// cell nothing drains into holds its own runoff, the sea holds none, and
/// what reaches the sea is all the land's runoff (no closed basin here).
#[test]
fn discharge_carries_the_runoff_to_the_sea() {
    let w = world();
    let n = w.grid.cell_count();
    // Warm everywhere, so every land cell has the same rain and PET.
    let w = World {
        cold: vec![false; n],
        ..w
    };
    let l = run(&w, &forcing(false, 0.0), IceEdge::None, true, &vec![0.0; n]);
    let q = floats(&l, DISCHARGE);
    let drainage = Drainage::new(&w.grid, &w.height, &w.sea).unwrap();
    let mut shares = Vec::new();
    let mut into_sea = 0.0;
    let mut runoff = 0.0;
    for (k, &qk) in q.iter().enumerate() {
        if w.sea[k] != 0 {
            assert_eq!(qk, 0.0);
            continue;
        }
        runoff += own_discharge(&w, k);
        drainage.shares(k, &mut shares);
        into_sea += shares
            .iter()
            .filter(|s| w.sea[s.0] != 0)
            .map(|s| s.1 * f64::from(qk))
            .sum::<f64>();
    }
    assert!(runoff > 0.0);
    assert!(
        (into_sea / runoff - 1.0).abs() < 1e-5,
        "{into_sea} of {runoff}"
    );
    // The highest cell receives nothing.
    let top = (0..n)
        .max_by(|&a, &b| w.height[a].total_cmp(&w.height[b]))
        .unwrap();
    assert!((f64::from(q[top]) / own_discharge(&w, top) - 1.0).abs() < 1e-5);
}

/// No discharge without a water cycle or where liquid water cannot
/// stand.
#[test]
fn discharge_needs_liquid_water() {
    let w = world();
    let n = w.grid.cell_count();
    let f = forcing(false, 0.0);
    assert!(get(&run(&w, &f, IceEdge::None, true, &vec![0.0; n]), DISCHARGE).is_some());
    assert!(get(&run(&w, &f, IceEdge::None, false, &vec![0.0; n]), DISCHARGE).is_none());
    let frozen = Forcing {
        can_be_liquid: false,
        ..f
    };
    assert!(
        get(
            &run(&w, &frozen, IceEdge::None, true, &vec![0.0; n]),
            DISCHARGE
        )
        .is_none()
    );
}

/// A dry bowl keeps its water: its floor's cells are in a closed
/// catchment, the slopes outside its rim are not, and nothing of the
/// bowl's runoff reaches the sea.
#[test]
fn a_closed_basin_keeps_its_discharge() {
    let grid = Grid::new(16);
    let c = grid.point(grid.cell(0, 8, 8));
    let n = grid.cell_count();
    let theta: Vec<f64> = (0..n)
        .map(|k| {
            let p = grid.point(k);
            (0..3)
                .map(|a| p[a] * c[a])
                .sum::<f64>()
                .clamp(-1.0, 1.0)
                .acos()
        })
        .collect();
    let sea: Vec<u8> = theta.iter().map(|&t| u8::from(t > 2.5)).collect();
    // A bowl inside a rim at 2 rad, an outer slope down to the sea.
    let height: Vec<f32> = theta
        .iter()
        .map(|&t| if t > 2.5 { -4.0 } else { t.min(4.0 - t) as f32 })
        .collect();
    let steps = Steps::from_fn(n, |_, _| 288.0);
    // About 50 mm a year under a warm air: drier than its rain.
    let rain = Rain::from_fn(n, |_, _| 1.6e-6);
    let l = layers(
        &forcing(false, 0.0),
        &climate(IceEdge::None),
        &grid,
        RADIUS,
        &steps,
        Some(&rain),
        &height,
        &sea,
        &vec![0.0; n],
    )
    .unwrap();
    let centre = grid.cell(0, 8, 8);
    assert!(l.closed_catchment[centre]);
    for k in (0..n).filter(|&k| theta[k] > 2.1) {
        assert!(!l.closed_catchment[k], "cell {k}");
    }
    // The hollow is part of what drains to it, and smaller.
    assert!(l.closed_hollow[centre]);
    assert!((0..n).all(|k| !l.closed_hollow[k] || l.closed_catchment[k]));
    assert!(l.closed_hollow != l.closed_catchment);
    let q = floats(&l, DISCHARGE);
    assert!(q[centre] > 0.0);
    // What reaches the sea is the runoff of each land cell times the
    // share of its water that does not end in the bowl.
    let drainage = Drainage::new(&grid, &height, &sea).unwrap();
    let kept = drainage.ending(|k| drainage.depression(k).map(|_| 1.0));
    let seconds = Second::from(Day(365.25 / 12.0)).0;
    let own = runoff_mm(12.0 * 1.6e-6 * seconds, 12.0 * step_pet(AVAILABLE, seconds)) / 1000.0
        * RADIUS.0
        * RADIUS.0
        / Second::from(Day(365.25)).0;
    let mut shares = Vec::new();
    let (mut into_sea, mut expected) = (0.0, 0.0);
    for k in (0..n).filter(|&k| sea[k] == 0) {
        expected += own * grid.area(k) * (1.0 - kept[k]);
        if drainage.depression(k).is_some() {
            continue;
        }
        drainage.shares(k, &mut shares);
        into_sea += shares
            .iter()
            .filter(|s| sea[s.0] != 0)
            .map(|s| s.1 * f64::from(q[k]))
            .sum::<f64>();
    }
    assert!(expected > 0.0);
    assert!(
        (into_sea / expected - 1.0).abs() < 1e-5,
        "{into_sea} of {expected}"
    );
}

/// #1317 (Wiki study 101 § 6): the lowest cell of a bowl too dry for a
/// lake is a playa: salt, with no liquid and no vegetation.
#[test]
fn a_playa_is_dry_bare_salt() {
    let grid = Grid::new(16);
    let centre = grid.cell(0, 8, 8);
    let c = grid.point(centre);
    let n = grid.cell_count();
    let theta: Vec<f64> = (0..n)
        .map(|k| {
            let p = grid.point(k);
            let cos: f64 = (0..3).map(|a| p[a] * c[a]).sum();
            cos.clamp(-1.0, 1.0).acos()
        })
        .collect();
    let sea: Vec<u8> = theta.iter().map(|&t| u8::from(t > 2.5)).collect();
    let height: Vec<f32> = theta
        .iter()
        .map(|&t| if t > 2.5 { -4.0 } else { t.min(4.0 - t) as f32 })
        .collect();
    // About 10 mm a year.
    let run = |young: f64, cones: &[f32]| {
        layers(
            &forcing(true, young),
            &climate(IceEdge::None),
            &grid,
            RADIUS,
            &Steps::from_fn(n, |_, _| 288.0),
            Some(&Rain::from_fn(n, |_, _| 3e-7)),
            &height,
            &sea,
            cones,
        )
        .unwrap()
    };
    let l = run(0.0, &vec![0.0; n]);
    let Values::U8(liquid) = &get(&l, LIQUID).unwrap().values else {
        panic!("liquid is U8")
    };
    let (m, v) = (material(&l), floats(&l, VEGETATION));
    let salt: Vec<usize> = (0..n)
        .filter(|&k| m[k] == material_code(Material::Salt))
        .collect();
    assert_eq!(salt, [centre]);
    assert_eq!((liquid[centre], v[centre]), (0, 0.0));
    let beside = grid.neighbours(centre).next().unwrap();
    assert!(v[beside] > 0.0, "the soil beside it keeps its plants");
    // Rock takes its share of the land salt leaves (W4b design, material
    // 4): a cone on the playa takes no cell from it.
    let mut cones = vec![0.0; n];
    cones[centre] = 1.0;
    let m = material(&run(0.5, &cones));
    let count = |code: u8| m.iter().filter(|&&x| x == code).count();
    let left = sea.iter().filter(|&&s| s == 0).count() - 1;
    assert_eq!(m[centre], material_code(Material::Salt));
    assert_eq!(
        count(material_code(Material::Rock)),
        (0.5 * left as f64).round() as usize
    );
}

/// A pit that overflows into a dry basin: the pit's cells send their
/// water on to the basin below, so they are in its closed catchment.
#[test]
fn an_overflowing_pit_is_in_the_catchment_below() {
    let grid = Grid::new(16);
    let centre = grid.cell(0, 8, 8);
    let c = grid.point(centre);
    let n = grid.cell_count();
    let theta: Vec<f64> = (0..n)
        .map(|k| {
            let p = grid.point(k);
            (0..3)
                .map(|a| p[a] * c[a])
                .sum::<f64>()
                .clamp(-1.0, 1.0)
                .acos()
        })
        .collect();
    let sea: Vec<u8> = theta.iter().map(|&t| u8::from(t > 2.5)).collect();
    let height = super::super::basins::tests::cascade(&theta);
    let steps = Steps::from_fn(n, |_, _| 288.0);
    // About 3 m a year over the pit, above its evaporation; 50 mm
    // elsewhere.
    let rain = Rain::from_fn(n, |_, k| if theta[k] < 0.4 { 1e-4 } else { 1.6e-6 });
    let l = layers(
        &forcing(false, 0.0),
        &climate(IceEdge::None),
        &grid,
        RADIUS,
        &steps,
        Some(&rain),
        &height,
        &sea,
        &vec![0.0; n],
    )
    .unwrap();
    let drainage = Drainage::new(&grid, &height, &sea).unwrap();
    assert_eq!(drainage.floors().len(), 2);
    let bottom = (0..n).find(|&k| (theta[k] - 0.8).abs() < 0.05).unwrap();
    assert!(l.closed_catchment[bottom]);
    assert!(l.closed_catchment[centre]);
    // #1298: the pit overflows, so its whole floor is a fresh lake (the
    // liquid, no material); the dry basin's lake is its salt, the
    // liquid over it; the slopes stay land.
    let Values::U8(liquid) = &get(&l, LIQUID).unwrap().values else {
        panic!("liquid is U8")
    };
    let m = material(&l);
    let pit = drainage.depression(centre).unwrap();
    for &k in &drainage.floors()[pit] {
        assert_eq!((liquid[k], m[k]), (1, SEA_CODE), "pit cell {k}");
    }
    assert_eq!(m[bottom], material_code(Material::Salt));
    assert_eq!(liquid[bottom], 1);
    for k in (0..n).filter(|&k| sea[k] == 0 && drainage.depression(k).is_none()) {
        assert_eq!(liquid[k], 0, "slope cell {k}");
    }
}
