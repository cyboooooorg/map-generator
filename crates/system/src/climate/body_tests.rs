//! Tier 1: the annual energy balance profile the body derives (its
//! longwave slope, its co-albedos, its ice extent and its thresholds) on
//! Earth's body of the climate tests, a 75° body and a dry body. The
//! plan's `thresholds_converge` is the `converged` assertion of the three
//! threshold tests, which would otherwise solve the same thresholds
//! twice.

use super::ClimateInputs;
use super::Numerics;
use super::body::{ClimateBody, Path, Turning, threshold_root};
use super::fixture::{earth, titan};
use super::settle::column_balance;
use crate::planet::InteriorError;
use science::balance::EARTH_DRY_AIR;
use science::classes::{BASIN_OCEANS, basin_capacity_oceans};
use science::energy_balance::annual::{Edge, Orientation};
use science::energy_balance::diffusion::{D_E, EARTH_SIDEREAL_DAY};
use science::habitable::OCEAN_MASS;
use science::radiation::column::Profile;
use science::radiation::gases::Weights;
use science::radiation::ozone::ozone_column;
use science::radiation::upper::UpperProfile;
use science::surface::{ICE_LINE_TEMPERATURE, Ice, Sea, ice_reach, ocean_fraction, surface_vapour};
use science::units::{
    Bar, Degree, EarthRadius, Fraction, Kelvin, Kilogram, Metre, Radian, WattPerSquareMetre,
};

/// Source: Earth's average surface temperature, 288 K (NASA Earth fact
/// sheet, nssdc.gsfc.nasa.gov/planetary/factsheet/earthfact.html).
const EARTH_SURFACE: Kelvin = Kelvin(288.0);

/// Source: the solver's longwave slope on Earth's column, 1.98 W m⁻² K⁻¹
/// (study 42, § 3; study 32), with the plan of #796's tolerance, the
/// curvature over the study's 284 to 290 K secant.
/// Not a published value: study 42 derived it in an independent run
/// of the model.
const EARTH_B: (f64, f64) = (1.98, 0.03);

/// Calibration: the solver's co-albedos on Earth at 288 K, ice-free and under
/// ice, 1 − 0.2796 and 1 − 0.5271 (study 42, § 4), rounded as the plan
/// of #796 takes them, with its tolerance; under ice 0.470 since the
/// table's ultraviolet was corrected and the clouds refitted (#877,
/// measured 0.4701, decided by the user on 2026-12-02); under ice 0.476
/// since #955 added O₂, CH₄ and ozone's lines to the shortwave (measured
/// 0.4761: the light bright ice reflects crosses the air twice, and the
/// new absorbers take part of it; re-pinned with the user's approval on
/// 2026-12-06, as #877 did); under ice 0.480 since the shortwave took
/// PIFM's closure under the hemisphere's beams (#989 and #727,
/// `CLOUD_ALBEDO` 0.325; measured 0.4805, free 0.7199: the air takes less
/// of the light bright ice sends back; re-pinned with the user's approval
/// on 2026-12-06).
/// Not a published value: study 42 derived it in an independent run
/// of the model.
const EARTH_CO_ALBEDOS: (f64, f64, f64) = (0.720, 0.480, 0.002);

/// Calibration: the band of Earth's ice share at 288 K the user approved
/// for `ICE_LINE_TEMPERATURE` (plan of #796, "The ice edge"; study 42,
/// § 5): about a tenth of the disc, Antarctica's 2.7 % and the sea ice's
/// 6.7 % (`docs/science/planet-atmospheres.md`, "Calibration of the ice
/// line").
const EARTH_ICE_BAND: (f64, f64) = (0.092, 0.112);

/// Definition: the step above `T_cov` at which the extent is read in the
/// thresholds test, 0.01 K, and the tolerance on its share, 0.01 (plan of
/// #796).
const ABOVE_COVERED: (f64, f64) = (0.01, 0.01);

/// Source: a tilt past 53.9° (derived: the pole's annual light passes the
/// equator's; Nadeau & McGehee 2017 print about 54°), where the ice forms
/// as a belt (Rose, Cronin & Bitz 2017, *ApJ* 846, 28, § 2).
const BELT_TILT: Degree = Degree(75.0);

/// Earth's body of the climate tests: the reference Earth at 1 au keeping
/// its present ocean, not run away, under Earth's dry air
/// ([`EARTH_DRY_AIR`]) and the ozone its O₂ holds under each star
/// ([`ozone_column`]), as the albedo of the Earth tests reads it.
pub(super) fn earth_inputs() -> ClimateInputs {
    let mut inputs = earth();
    inputs.sea = Sea::of(OCEAN_MASS, BASIN_OCEANS);
    inputs.runaway = false;
    inputs.air = EARTH_DRY_AIR.weights();
    for light in &mut inputs.sources {
        light.ozone = ozone_column(Bar(EARTH_DRY_AIR.o2), light.effective_temperature);
    }
    inputs
}

/// [`earth_inputs`] at a tilt of `obliquity`.
fn tilted(obliquity: Degree) -> ClimateInputs {
    ClimateInputs {
        obliquity: Radian::from(obliquity),
        ..earth_inputs()
    }
}

/// [`earth_inputs`] with no water.
fn dry() -> ClimateInputs {
    ClimateInputs {
        sea: Sea::DRY,
        ..earth_inputs()
    }
}

/// The air of `body` at `t`: its inventory with the vapour its surface
/// holds there ([`surface_vapour`] of its water column).
fn air_at(body: &mut ClimateBody, t: Kelvin) -> Weights {
    let water = body.water_column();
    Weights {
        h2o: surface_vapour(t, water).0,
        ..body.inputs.air
    }
}

#[test]
fn earth_longwave_slope() {
    let inputs = earth_inputs();
    let mut body = ClimateBody::new(&inputs, Numerics::DEFAULT);
    let air = air_at(&mut body, EARTH_SURFACE);
    let b = body.longwave_slope(EARTH_SURFACE, &air).0;
    let d = body.annual(EARTH_SURFACE, &air).d.0;
    println!("Earth's body at 288 K: B {b:.4} W m⁻² K⁻¹, D {d:.4} W m⁻² K⁻¹");
    assert!((b - EARTH_B.0).abs() <= EARTH_B.1, "{b}");
    // Its dry air is the one `D_E` holds for, so only its period scales
    // `D` (`D ∝ P²`): 1.0055 `D_E` for the fixture's one-day period, and
    // its heat capacity at 288 K against the reference's at 298.15 K.
    let period = inputs.rotation_period.0 / EARTH_SIDEREAL_DAY.0;
    let want = D_E.0 * period * period;
    let (under, within) = EARTH_CP_288_UNDER_STANDARD;
    assert!(
        (1.0 - d / want - under).abs() <= within,
        "{d} against {want}"
    );
}

/// Source: Earth's dry air holds 0.035 % less heat at 288 K than at 298.15
/// K (`docs/science/gas-heat-capacity.md`, "Check values", derived from
/// the NIST-JANAF tables, Chase 1998), with half its last digit: the
/// share by which its diffusion falls under `D_E`'s reference.
const EARTH_CP_288_UNDER_STANDARD: (f64, f64) = (3.5e-4, 5e-6);

#[test]
fn earth_co_albedos() {
    let inputs = earth_inputs();
    let mut body = ClimateBody::new(&inputs, Numerics::DEFAULT);
    let air = air_at(&mut body, EARTH_SURFACE);
    let (free, ice) = body.co_albedos(EARTH_SURFACE, &air);
    println!(
        "Earth's co-albedos at 288 K: {:.4} free, {:.4} under ice",
        free.get(),
        ice.get()
    );
    let (want_free, want_ice, tolerance) = EARTH_CO_ALBEDOS;
    assert!((free.get() - want_free).abs() <= tolerance, "{free:?}");
    assert!((ice.get() - want_ice).abs() <= tolerance, "{ice:?}");
}

#[test]
fn earth_ice_share_stays_in_its_band() {
    let inputs = earth_inputs();
    let mut body = ClimateBody::new(&inputs, Numerics::DEFAULT);
    let air = air_at(&mut body, EARTH_SURFACE);
    let extent = body.ice_extent(EARTH_SURFACE, &air).sheets;
    println!("Earth's ice at 288 K: {extent:?}");
    let share = extent.share.get();
    assert!(
        (EARTH_ICE_BAND.0..=EARTH_ICE_BAND.1).contains(&share),
        "{share}"
    );
    assert!(matches!(extent.edge, Edge::Cap(_)), "{extent:?}");
}

#[test]
fn earth_thresholds() {
    let inputs = earth_inputs();
    let mut body = ClimateBody::new(&inputs, Numerics::DEFAULT);
    let air = air_at(&mut body, EARTH_SURFACE);
    let thresholds = body.thresholds(&air).unwrap();
    println!("Earth's thresholds: {thresholds:?}");
    assert!(thresholds.converged, "{thresholds:?}");
    let (covered, free) = (thresholds.covered.0, thresholds.free.0);
    assert!(
        covered < ICE_LINE_TEMPERATURE.0 && ICE_LINE_TEMPERATURE.0 < free,
        "{thresholds:?}"
    );
    // Just above `T_cov` the edge sits at the branch's coldest end.
    let above = Kelvin(covered + ABOVE_COVERED.0);
    let extent = body.ice_extent(above, &air).sheets;
    let branch = body.annual(above, &air).branch(body.insolation());
    assert_eq!(branch.orientation, Orientation::Cap);
    let minimum = 1.0 - branch.covered.0.get();
    println!("its ice at T_cov + 0.01 K: {extent:?}, the branch's minimum {minimum:.4}");
    assert!(
        (extent.share.get() - minimum).abs() <= ABOVE_COVERED.1,
        "{extent:?} against {minimum}"
    );
}

#[test]
fn a_high_tilt_body_belts() {
    let inputs = tilted(BELT_TILT);
    let mut body = ClimateBody::new(&inputs, Numerics::DEFAULT);
    let air = air_at(&mut body, EARTH_SURFACE);
    let thresholds = body.thresholds(&air).unwrap();
    println!("the 75° body's thresholds: {thresholds:?}");
    assert!(thresholds.converged, "{thresholds:?}");
    let (covered, free) = (thresholds.covered.0, thresholds.free.0);
    assert!(
        covered < ICE_LINE_TEMPERATURE.0 && ICE_LINE_TEMPERATURE.0 < free,
        "{thresholds:?}"
    );
    let middle = Kelvin(0.5 * (covered + free));
    let extent = body.ice_extent(middle, &air).sheets;
    println!("its ice at {:.2} K: {extent:?}", middle.0);
    assert!(matches!(extent.edge, Edge::Belt(_)), "{extent:?}");
}

#[test]
fn a_dry_body_has_thresholds() {
    let inputs = dry();
    let mut body = ClimateBody::new(&inputs, Numerics::DEFAULT);
    let air = air_at(&mut body, EARTH_SURFACE);
    let (free, ice) = body.co_albedos(EARTH_SURFACE, &air);
    assert_eq!(free, ice);
    let thresholds = body.thresholds(&air).unwrap();
    println!("the dry body's thresholds: {thresholds:?}, co-albedo {free:?}");
    let (covered, warm) = (thresholds.covered.0, thresholds.free.0);
    assert!(thresholds.converged, "{thresholds:?}");
    assert!(covered.is_finite() && warm.is_finite(), "{thresholds:?}");
    assert!(covered < warm, "{thresholds:?}");
}

#[test]
fn a_body_without_water_lays_no_ice() {
    // Its ground holds no water to freeze, so every ice gives the same
    // albedo bits: the climate lays none and solves no profile for it.
    let runaway = ClimateInputs {
        runaway: true,
        ..earth_inputs()
    };
    for inputs in [dry(), runaway] {
        let mut body = ClimateBody::new(&inputs, Numerics::DEFAULT);
        let air = air_at(&mut body, EARTH_SURFACE);
        assert_eq!(body.ice(EARTH_SURFACE, &air), Ice::None);
        let extent = body.ice_extent(EARTH_SURFACE, &air).sheets;
        let mut bits = |ice| {
            body.derived_albedo(EARTH_SURFACE, &air, ice)
                .get()
                .to_bits()
        };
        let none = bits(Ice::None);
        for ice in [Ice::Full, Ice::Locked, Ice::Extent(extent)] {
            assert_eq!(bits(ice), none, "{ice:?}");
        }
    }
}

/// Definition: a cold mean, 250 K, at which Earth's balance holds ice
/// (under its `T_free`), a test input.
const COLD: Kelvin = Kelvin(250.0);

/// Definition: a shallow ocean, a tenth of Earth's, whose ice sheets of
/// `ICE_SHEET_THICKNESS` cannot cover the disc, a test input.
const SHALLOW_OCEANS: f64 = 0.1;

#[test]
fn a_dry_body_publishes_no_ice() {
    // Its balance holds ice at 250 K, but its ground has no water to
    // freeze: the albedo read none, so none is published.
    let inputs = dry();
    let mut body = ClimateBody::new(&inputs, Numerics::DEFAULT);
    let air = air_at(&mut body, COLD);
    let ice = body.ice_extent(COLD, &air);
    assert_ne!(ice.line, Edge::None, "{ice:?}");
    assert_eq!(ice.sheets.share.get(), 0.0, "{ice:?}");
    let published = body.zonal(COLD, &air).extent;
    assert_eq!(published.edge, Edge::None, "{published:?}");
    assert_eq!(published.share.get(), 0.0, "{published:?}");
    assert_eq!(published.sunlit.get(), 0.0, "{published:?}");
}

#[test]
fn the_sea_reads_the_capacity_of_its_own_basins() {
    // Titan's basins, not Earth's (#774): Cowan & Abbot 2014's R²/g makes
    // them larger, so the same water covers less.
    let titan = titan();
    let capacity = basin_capacity_oceans(EarthRadius::from(titan.radius), titan.gravity);
    let oceans = titan.sea.water().0 / OCEAN_MASS.0;
    assert!(
        oceans > 0.0 && capacity > BASIN_OCEANS,
        "{oceans} {capacity}"
    );
    let share = titan.sea.share().get();
    let expected = ocean_fraction(oceans, capacity).get();
    assert!((share - expected).abs() < 1e-12, "{share} {expected}");
    assert!(
        share < ocean_fraction(oceans, BASIN_OCEANS).get(),
        "{share}"
    );
}

#[test]
fn a_shallow_ocean_publishes_the_ice_its_water_reaches() {
    // A tenth of Earth's ocean reaches past Earth's cap: the sheets are
    // the extent, the line its edge. A hundredth does not: the sheets
    // are caps of the reach's area at the pole, pure (#1018).
    let at = |oceans: f64| {
        let inputs = ClimateInputs {
            sea: Sea::of(Kilogram(oceans * OCEAN_MASS.0), BASIN_OCEANS),
            ..earth_inputs()
        };
        let mut body = ClimateBody::new(&inputs, Numerics::DEFAULT);
        let air = air_at(&mut body, EARTH_SURFACE);
        let ice = body.ice_extent(EARTH_SURFACE, &air);
        let zonal = body.zonal(EARTH_SURFACE, &air);
        (
            ice_reach(inputs.sea.water(), inputs.radius).get(),
            ice,
            zonal,
        )
    };
    let (reach, ice, zonal) = at(SHALLOW_OCEANS);
    assert!(
        reach < 1.0 && ice.sheets.share.get() < reach,
        "{reach} {ice:?}"
    );
    assert_eq!(zonal.extent, ice.sheets);
    assert_eq!(zonal.line, ice.sheets.edge);
    let (reach, ice, zonal) = at(SHALLOW_OCEANS / 10.0);
    println!("a hundredth of an ocean: reach {reach}, {ice:?}");
    assert_eq!(zonal.extent.edge, Edge::Cap(1.0 - reach));
    assert!((zonal.extent.share.get() - reach).abs() < 1e-12);
    assert!(
        matches!(zonal.line, Edge::Cap(x) if x < 1.0 - reach),
        "{zonal:?}"
    );
}

#[test]
fn the_cache_changes_nothing() {
    let inputs = earth_inputs();
    let bits = |body: &mut ClimateBody| {
        let air = air_at(body, EARTH_SURFACE);
        let b = body.longwave_slope(EARTH_SURFACE, &air).0;
        let (free, ice) = body.co_albedos(EARTH_SURFACE, &air);
        [b.to_bits(), free.get().to_bits(), ice.get().to_bits()]
    };
    let cold = bits(&mut ClimateBody::new(&inputs, Numerics::DEFAULT));
    // Warm: other temperatures solved first, then the same one twice.
    let mut warm = ClimateBody::new(&inputs, Numerics::DEFAULT);
    for t in [250.0, 287.0, 289.0, 300.0] {
        let air = air_at(&mut warm, Kelvin(t));
        warm.annual(Kelvin(t), &air);
    }
    assert_eq!(bits(&mut warm), cold);
    assert_eq!(bits(&mut warm), cold);
    // Read through the ice first, then hit: still the same bits.
    let mut through_ice = ClimateBody::new(&inputs, Numerics::DEFAULT);
    let air = air_at(&mut through_ice, EARTH_SURFACE);
    through_ice.ice(EARTH_SURFACE, &air);
    assert_eq!(bits(&mut through_ice), cold);
    // The cached co-albedos are the uncached computation's: `1 −` the
    // Bond albedo with no ice and with full ice, asked of a fresh body.
    let mut fresh = ClimateBody::new(&inputs, Numerics::DEFAULT);
    let air = air_at(&mut fresh, EARTH_SURFACE);
    let free = 1.0 - fresh.derived_albedo(EARTH_SURFACE, &air, Ice::None).get();
    let ice = 1.0 - fresh.derived_albedo(EARTH_SURFACE, &air, Ice::Full).get();
    assert_eq!([cold[1], cold[2]], [free.to_bits(), ice.to_bits()]);
}

/// Definition: the dry air whose `T_free` the plain fixed point never
/// settled (the hot, dry Earth of `chain_tests`'s asked composition, its
/// air as the warm start's pass leaves it), weights in bar, a test input:
/// 10.67 bar of CO₂ over 0.687 of N₂, with traces of SO₂ and Ar.
const THICK_DRY_AIR: Weights = Weights {
    n2: 0.687_149_687_478_149_5,
    co2: 10.673_745_967_295_874,
    h2o: 0.0,
    ch4: 0.0,
    nh3: 0.0,
    so2: 0.001_364_635_308_578_676_2,
    o2: 0.0,
    ar: 0.000_744_170_723_611_214_8,
};

/// Definition: the orbit of that hot, dry Earth, 0.4 au (6.25 S⊕), a
/// test input.
const HOT_ORBIT_AU: f64 = 0.4;

#[test]
fn a_thick_dry_air_has_its_thresholds() {
    // The plain fixed point `T ← end(T)` swung between 318 and 777 K for
    // all its 200 steps on this air; the bracketed root settles.
    let inputs = ClimateInputs {
        air: THICK_DRY_AIR,
        sea: Sea::DRY,
        runaway: true,
        ..super::fixture::moved(&earth_inputs(), HOT_ORBIT_AU)
    };
    let mut body = ClimateBody::new(&inputs, Numerics::DEFAULT);
    let thresholds = body.thresholds(&THICK_DRY_AIR).unwrap();
    println!("the thick dry air's thresholds: {thresholds:?}");
    assert!(thresholds.converged, "{thresholds:?}");
    assert!(thresholds.covered.0 < thresholds.free.0, "{thresholds:?}");
}

/// Definition: the cap and the tolerance of the synthetic root searches,
/// the default solver's 60 probes and the 0.1 K of `ALBEDO_TOLERANCE_K`,
/// test inputs.
const SEARCH: (usize, f64) = (60, 0.1);

#[test]
fn an_unbracketed_threshold_returns_its_last_probe() {
    // A gap that never changes sign: the threshold is only a start, so
    // the search keeps its last finite probe and does not settle.
    let (cap, tolerance) = SEARCH;
    let mut probes = Vec::new();
    let found = threshold_root(
        |t| {
            probes.push(t);
            if t > 400.0 { f64::NAN } else { 1.0 }
        },
        Turning::Free,
        tolerance,
        cap,
        f64::NEG_INFINITY,
    )
    .unwrap();
    let last = probes.iter().copied().rfind(|&t| t <= 400.0).unwrap();
    assert_eq!(found, (Kelvin(last), false), "{probes:?}");
}

#[test]
fn a_threshold_with_no_finite_probe_fails() {
    let (cap, tolerance) = SEARCH;
    let found = threshold_root(
        |_| f64::NAN,
        Turning::Covered,
        tolerance,
        cap,
        f64::NEG_INFINITY,
    );
    assert!(
        matches!(
            found,
            Err(InteriorError::ThresholdUnbracketed {
                turning: "covered",
                ..
            })
        ),
        "{found:?}"
    );
}

#[test]
fn a_new_profile_clears_the_slopes_found() {
    let inputs = earth_inputs();
    let mut body = ClimateBody::new(&inputs, Numerics::DEFAULT);
    let air = air_at(&mut body, EARTH_SURFACE);
    let before = body.longwave_slope(EARTH_SURFACE, &air).0;
    let p = air.total();
    // Isothermal at 260 K, its adiabat the same: every level is its
    // tropopause or above.
    let upper = UpperProfile::new(vec![p, 1e-2, 1e-4], vec![260.0; 3], vec![260.0; 3]);
    body.set_upper(Some(upper.expect("a falling profile")));
    let after = body.longwave_slope(EARTH_SURFACE, &air).0;
    assert_ne!(before.to_bits(), after.to_bits());
}

#[test]
fn a_new_profile_clears_the_maximum_greenhouse_found() {
    // The maximum greenhouse is searched on the climate's column, which
    // reads the upper profile: one found under another profile is stale.
    let inputs = earth_inputs();
    let mut body = ClimateBody::new(&inputs, Numerics::DEFAULT);
    // Definition: any CO₂ found before, bar.
    body.greenhouse = Some(Bar(1.0));
    body.set_upper(None);
    assert_eq!(body.greenhouse, None);
}

#[test]
fn the_passes_light_weights_its_stars_by_their_flux() {
    let one = earth_inputs();
    let mut two = earth_inputs();
    let sun = two.sources[0];
    two.sources = vec![sun, sun];
    for light in &mut two.sources {
        light.flux.0 /= 2.0;
    }
    let (mut a, mut b) = (
        ClimateBody::new(&one, Numerics::DEFAULT),
        ClimateBody::new(&two, Numerics::DEFAULT),
    );
    let air = air_at(&mut a, EARTH_SURFACE);
    let p = air.total();
    let upper = UpperProfile::new(vec![p, 1e-2, 1e-4], vec![260.0; 3], vec![260.0; 3])
        .expect("a falling profile");
    let (alone, heat) = a.upper_light(EARTH_SURFACE, &air, &upper).expect("air");
    let (pair, heats) = b.upper_light(EARTH_SURFACE, &air, &upper).expect("air");
    assert!((alone.get() - pair.get()).abs() < 1e-12);
    assert_eq!(heat.pressure_bar, heats.pressure_bar);
    assert!(heat.absorbed_w_m2.iter().sum::<f64>() > 0.0);
    for (x, y) in heat.absorbed_w_m2.iter().zip(&heats.absorbed_w_m2) {
        assert!((x - y).abs() < 1e-12, "{x} {y}");
    }
}

/// Definition: study 81's base CO₂, bar (§ 1), and the distance, au, at
/// which the tests put Earth under it, so that its zero-albedo grey body
/// (about 227 K) lies under the plateau of that CO₂.
const THICK_CO2: (f64, f64) = (19.75, 1.5);

/// Source: Earth's pre-industrial CO₂, 280 ppm, 2.8e-4 bar (Myhre et al.
/// 1998, doi:10.1029/98GL01908, as `planet::settled_tests` takes it): a
/// thin CO₂ that condenses nowhere in Earth's column.
const PREINDUSTRIAL_CO2: f64 = 2.8e-4;

#[test]
fn the_grid_follows_the_climates_path() {
    // Rule H′ of #1299 (Wiki study 81 § 7): the thermostat on the
    // climate's grid; the inventory, and a collapse at its entry, on the
    // grid their air's CO₂ asks for at the zero-albedo grey body.
    let (co2, au) = THICK_CO2;
    let thick = ClimateInputs {
        air: Weights { co2, ..earth().air },
        plates: false,
        ..super::fixture::moved(&earth(), au)
    };
    let mut body = ClimateBody::new(&thick, Numerics::DEFAULT);
    assert_eq!(body.path(), Path::Inventory);
    assert_eq!(body.grid(Path::Inventory), Profile::CO2_PLATEAU);
    assert_eq!(body.profile_for(&thick.air), Profile::CO2_PLATEAU);
    let thin = ClimateInputs {
        air: Weights {
            co2: PREINDUSTRIAL_CO2,
            ..earth().air
        },
        plates: false,
        ..earth()
    };
    let mut body = ClimateBody::new(&thin, Numerics::DEFAULT);
    assert_eq!(body.grid(Path::Inventory), Profile::CLIMATE);
    let earth = earth();
    let mut body = ClimateBody::new(&earth, Numerics::DEFAULT);
    assert_eq!(body.path(), Path::Thermostat);
    assert_eq!(body.profile, Profile::CLIMATE);
    // Earth's icy starts hold hundredths of a bar: the climate's grid;
    // its whole inventory condenses at its grey body.
    assert_eq!(
        body.grid(Path::Collapse {
            co2: PREINDUSTRIAL_CO2
        }),
        Profile::CLIMATE
    );
    assert_eq!(
        body.grid(Path::Collapse { co2: earth.air.co2 }),
        Profile::CO2_PLATEAU
    );
    body.co2 = Some(Bar(co2));
    assert_eq!(body.path(), Path::Collapse { co2 });
}

#[test]
fn a_hazy_disc_gives_the_same_light_everywhere() {
    // #1402: the light the haze intercepts beyond the solid disc multiplies
    // the light of the ground's balance, of the air's heating and of the
    // zonal balance alike. The same body on a sphere so wide that its haze
    // adds nothing is the reference: on a surface too warm for ice, whose
    // reach the radius sets, it changes no other term.
    let hazy = titan();
    let mut wide = hazy.clone();
    wide.radius = Metre(hazy.radius.0 * WIDER);
    let air = hazy.air;
    let (disc, flat) = (hazy.disc(&air), wide.disc(&air));
    println!("disc {disc:.5}, wide {flat:.9}");
    assert!(disc > 1.1 && flat < 1.0 + 1e-6, "{disc} {flat}");
    let close = |a: f64, b: f64, what: &str| {
        assert!((a / b - 1.0).abs() < 1e-6, "{what}: {a} against {b}");
    };
    let mut a = ClimateBody::new(&hazy, Numerics::DEFAULT);
    let mut b = ClimateBody::new(&wide, Numerics::DEFAULT);
    let t = EARTH_SURFACE;

    // The zonal balance and the seasons' fluxes.
    close(a.annual(t, &air).q.0, disc * hazy.insolation().0, "annual");
    close(b.annual(t, &air).q.0, hazy.insolation().0, "wide annual");
    assert_eq!(a.zonal(t, &air).disc, disc);

    // The ground's balance: the wide body under `disc` times the light.
    let e = a.emissivity_at(t, &air);
    let light = a.starlight(Fraction::new(0.3).unwrap());
    let more = WattPerSquareMetre(light.0 * disc);
    let ground = column_balance(&mut a, light, &air, e, Profile::CLIMATE);
    let same = column_balance(&mut b, more, &air, e, Profile::CLIMATE);
    // Definition: twice the solver's tolerance, 0.01 K.
    assert!((ground.0 - same.0).abs() < 0.02, "{ground:?} {same:?}");

    // The air's heating, layer by layer, under the same albedo.
    let upper = UpperProfile::new(vec![0.1, 0.01], vec![t.0; 2], vec![0.5 * t.0; 2]).unwrap();
    let (albedo, heat) = a.upper_light(t, &air, &upper).expect("air");
    let (same_albedo, less) = b.upper_light(t, &air, &upper).expect("air");
    assert_eq!(albedo, same_albedo);
    for (more, less) in heat.absorbed_w_m2.iter().zip(&less.absorbed_w_m2) {
        assert!((more - disc * less).abs() <= 1e-6 * more, "{more} {less}");
    }
}

/// Definition: how much wider the reference sphere is than Titan, so
/// that a haze 172 km thick adds under 1e-6 to its disc.
const WIDER: f64 = 1e6;
