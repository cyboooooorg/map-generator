//! Tests of the surface cover and the ground albedo, ported from
//! `legacy-final`'s `planet/albedo.rs`, with the observations they hold
//! (Earth's Bond albedo and ice, Mars's caps, Triton's frost).

use super::*;
use crate::constants::{EARTH_MEAN_RADIUS, SOLAR_EFFECTIVE_TEMPERATURE, STANDARD_GRAVITY};
use crate::energy_balance::insolation::AnnualInsolation;
use crate::radiation::albedo::{ShortwaveCache, Underneath, shortwave_budget};
use crate::radiation::clouds::cloud_cover;
use crate::radiation::gases::PartialPressures;
use crate::radiation::ozone::ozone_column;
use crate::radiation::starlight::SOLAR_METALLICITY;
use crate::radiation::test_points::{
    EARTH_AIR, EARTH_SURFACE_K, TITAN_SURFACE_AIR, earth_annual, earth_ice,
};
use crate::radiation::veils::{methane_haze, sulphuric_deck};
use crate::units::{Degree, Dex, Radian};

/// Source: Earth's mean obliquity at J2000, 84 381.406 arcseconds, the
/// IAU 2006 value (Capitaine, Wallace & Chapront 2003,
/// doi:10.1051/0004-6361:20031539): 23.439 281 degrees.
const EARTH_OBLIQUITY_DEGREES: f64 = 23.439_281;

fn earth_obliquity() -> Radian {
    Radian::from(Degree(EARTH_OBLIQUITY_DEGREES))
}

/// Definition: the tolerance of an identity.
const TIGHT: f64 = 1e-12;

/// Definition: a surface air thin enough to leave a regolith almost
/// unshielded, 1e-5 bar (a tenth of `SHIELD_PRESSURE`): the shield is
/// `1 - e^-0.1`, about 9.5 %.
const THIN_AIR: Bar = Bar(1e-5);

/// Definition: the temperature of a cold airless body of the tests, K.
const COLD_BODY_K: f64 = 100.0;

/// Definition: an air without haze.
const CLEAR: Fraction = Fraction::new(0.0).unwrap();

fn no_frost() -> Weights {
    Weights::default()
}

fn dry(t: f64) -> Cover {
    cover(
        Kelvin(t),
        Sea::DRY,
        EARTH_MEAN_RADIUS,
        &no_frost(),
        Ice::Full,
    )
}

/// Earth's ice at the global mean `t` ([`earth_ice`] at Earth's
/// obliquity).
fn earth_at(t: f64) -> Ice {
    Ice::Extent(earth_ice(Kelvin(t), earth_obliquity()))
}

fn oceans(n: f64) -> Kilogram {
    Kilogram(n * OCEAN_MASS.0)
}

fn nitrogen(bar: f64) -> Weights {
    Weights {
        n2: bar,
        ..Weights::default()
    }
}

#[test]
fn earth_has_seventy_one_percent_of_ocean() {
    assert!((ocean_fraction(1.0, BASIN_OCEANS).get() - EARTH_OCEAN_COVER).abs() < TIGHT);
    assert_eq!(ocean_fraction(0.0, BASIN_OCEANS).get(), 0.0);
    // Legacy's two bounds: the cover rises with the water and a drowned
    // world is all ocean.
    assert!(ocean_fraction(0.1, BASIN_OCEANS).get() < ocean_fraction(1.0, BASIN_OCEANS).get());
    assert!(ocean_fraction(10.0, BASIN_OCEANS).get() > 0.99999);
}

#[test]
fn the_ocean_share_follows_the_basins_capacity() {
    // Cowan & Abbot 2014, § 2.4: the capacity is the water that drowns all
    // land. The fit leaves 0.29^3.7, 1 % of the disc, dry there, whatever
    // the body (#774); basins twice as large hold twice Earth's water
    // under the same share.
    let earth = ocean_fraction(BASIN_OCEANS, BASIN_OCEANS).get();
    assert!((0.98..1.0).contains(&earth), "{earth}");
    for scale in [0.5, 2.0] {
        let capacity = scale * BASIN_OCEANS;
        assert!((ocean_fraction(capacity, capacity).get() - earth).abs() < TIGHT);
        assert!((ocean_fraction(scale, capacity).get() - EARTH_OCEAN_COVER).abs() < TIGHT);
    }
}

#[test]
fn ice_cover_grows_as_the_planet_cools() {
    let (earth, ins) = (earth_annual(), AnnualInsolation::new(earth_obliquity()));
    let ice = |t: f64| {
        cover(
            Kelvin(t),
            Sea::of(oceans(1.0), BASIN_OCEANS),
            EARTH_MEAN_RADIUS,
            &no_frost(),
            Ice::Extent(earth.extent(Kelvin(t), &ins)),
        )
        .ice
        .get()
    };
    let mut last = f64::INFINITY;
    for i in 0..=100 {
        let t = 200.0 + f64::from(i);
        let now = ice(t);
        assert!(now <= last, "{t}: {now} > {last}");
        last = now;
    }
    let earth = ice(EARTH_SURFACE_K);
    println!("Earth's ice at 288 K: {earth:.4}");
    // Observation: Earth's ice and snow, about a tenth of its disc:
    // Antarctica 2.7 % (Bedmap2, Fretwell et al. 2013) and sea ice 6.7 %
    // (NSIDC), study 24, section 6. The band is the test's tolerance.
    assert!((0.06..=0.14).contains(&earth), "{earth}");
    for t in [200.0, 230.0, 240.0, 250.0] {
        assert!(ice(t) > 0.999, "{t}: {}", ice(t));
    }
    assert_eq!(ice(300.0), 0.0);
}

/// The Bond albedo of `cover` under `air`, with no cloud and no deck, in
/// the Sun's light on an Earth-gravity body.
fn bond_albedo_clear(cover: &Cover, air: &PartialPressures, t: f64) -> f64 {
    shortwave_budget(
        air,
        ozone_column(Bar(air.o2), SOLAR_EFFECTIVE_TEMPERATURE),
        Kelvin(t),
        STANDARD_GRAVITY,
        SOLAR_EFFECTIVE_TEMPERATURE,
        Dex(SOLAR_METALLICITY),
        Underneath {
            ground: ground_albedo(cover, Bar(air.total()), ICE_ALBEDO, methane_haze(air)),
            clouds: Fraction::new(0.0).unwrap(),
            deck: Fraction::new(0.0).unwrap(),
        },
        &mut ShortwaveCache::default(),
    )
    .bond_albedo
    .get()
}

#[test]
fn a_nearly_dry_planet_whitens_only_its_poles() {
    // Mars-like: a few thousandths of an ocean at 210 K make polar caps,
    // not a white disc; a snowball Earth is white all over. The cap
    // bound (`ice < 0.02`) is the test's own definition of a cap: the
    // page has no measured share for it. The Bond albedo band is centred
    // on Mars's 0.250 (NASA Mars Fact Sheet), its width the test's
    // tolerance.
    // Mars's 6 mbar of CO2, NASA Mars Fact Sheet.
    let air = PartialPressures {
        co2: 6e-3,
        ..PartialPressures::default()
    };
    // The annual balance lays the ice as far as the water reaches (#1018).
    let reach = ice_reach(oceans(0.005), EARTH_MEAN_RADIUS);
    let sheets = crate::energy_balance::annual::Annual {
        reach,
        ..earth_annual()
    }
    .extent(Kelvin(210.0), &AnnualInsolation::new(earth_obliquity()));
    assert!(matches!(
        sheets.edge,
        crate::energy_balance::annual::Edge::Cap(_)
    ));
    let caps = cover(
        Kelvin(210.0),
        Sea::of(oceans(0.005), BASIN_OCEANS),
        EARTH_MEAN_RADIUS,
        &no_frost(),
        Ice::Extent(sheets),
    );
    println!("0.005 oceans at 210 K: ice {:.5}", caps.ice.get());
    assert!(caps.ice.get() > 0.0 && caps.ice.get() < 0.02, "{caps:?}");
    let a = bond_albedo_clear(&caps, &air, 210.0);
    println!("its Bond albedo: {a:.4}");
    assert!((0.2..=0.3).contains(&a), "{a}");
    let full = cover(
        Kelvin(210.0),
        Sea::of(oceans(1.0), BASIN_OCEANS),
        EARTH_MEAN_RADIUS,
        &no_frost(),
        earth_at(210.0),
    );
    assert_eq!(full.ice.get(), 1.0);
}

#[test]
fn ice_reach_scales_with_area() {
    let ice = |radius: f64| {
        cover(
            Kelvin(200.0),
            Sea::of(oceans(0.05), BASIN_OCEANS),
            Metre(radius),
            &no_frost(),
            Ice::Full,
        )
        .ice
        .get()
    };
    let one = ice(EARTH_MEAN_RADIUS.0);
    let two = ice(2.0 * EARTH_MEAN_RADIUS.0);
    assert!(one < 1.0, "{one}");
    assert!((two / one - 0.25).abs() < TIGHT, "{}", two / one);
}

#[test]
fn bare_rock_is_all_land() {
    for t in [100.0, 250.0, 440.0, 700.0] {
        let c = dry(t);
        assert_eq!(c.land.get(), 1.0, "{t}: {c:?}");
        assert_eq!(c.ocean.get(), 0.0, "{t}: {c:?}");
        assert_eq!(c.ice.get(), 0.0, "{t}: {c:?}");
        assert_eq!(c.frost.get(), 0.0, "{t}: {c:?}");
        assert_eq!(c.so2_frost.get(), 0.0, "{t}: {c:?}");
        assert!(
            (ground_albedo(&c, Bar(0.0), ICE_ALBEDO, CLEAR).get() - REGOLITH_ALBEDO).abs() < TIGHT
        );
        assert!((ground_albedo(&c, Bar(1.0), ICE_ALBEDO, CLEAR).get() - SOIL_ALBEDO).abs() < 1e-3);
    }
}

#[test]
fn frost_brightens_a_body_in_proportion_to_its_amount() {
    let at = |frost: &Weights| cover(Kelvin(40.0), Sea::DRY, EARTH_MEAN_RADIUS, frost, Ice::Full);
    let half = at(&nitrogen(FROST_LAYER.0 / 2.0));
    assert!((half.frost.get() - 0.5).abs() < TIGHT, "{half:?}");
    assert!((half.land.get() - 0.5).abs() < TIGHT, "{half:?}");
    let thin = at(&nitrogen(FROST_LAYER.0 / 10.0));
    let air = THIN_AIR;
    assert!(
        ground_albedo(&half, air, ICE_ALBEDO, CLEAR).get()
            > ground_albedo(&thin, air, ICE_ALBEDO, CLEAR).get()
    );
    assert!(
        ground_albedo(&thin, air, ICE_ALBEDO, CLEAR).get()
            > ground_albedo(&dry(40.0), air, ICE_ALBEDO, CLEAR).get()
    );
    let full = at(&nitrogen(FROST_LAYER.0));
    let deep = at(&nitrogen(10.0));
    let a_full = ground_albedo(&full, Bar(10.0), ICE_ALBEDO, CLEAR).get();
    assert!((a_full - ground_albedo(&deep, Bar(10.0), ICE_ALBEDO, CLEAR).get()).abs() < TIGHT);
    assert!((a_full - FROST_ALBEDO).abs() < TIGHT, "{a_full}");
    let sulphur = at(&Weights {
        so2: 10.0,
        ..Weights::default()
    });
    assert_eq!(sulphur.so2_frost.get(), 1.0);
    assert!(
        (ground_albedo(&sulphur, Bar(10.0), ICE_ALBEDO, CLEAR).get() - SO2_FROST_ALBEDO).abs()
            < TIGHT
    );
    // A quarter of the layer over the ice of a frozen ocean.
    let iced = cover(
        Kelvin(40.0),
        Sea::of(oceans(1.0), BASIN_OCEANS),
        EARTH_MEAN_RADIUS,
        &nitrogen(FROST_LAYER.0 / 4.0),
        Ice::Full,
    );
    assert!((iced.ice.get() - 0.75).abs() < TIGHT, "{iced:?}");
    assert_eq!(iced.ocean.get(), 0.0);
}

/// #1550: the haze's fallout darkens the ice alone, by its strength.
#[test]
fn a_haze_darkens_the_ice_and_nothing_else() {
    let ground = |cover: &Cover, haze: f64| {
        ground_albedo(cover, Bar(1.0), ICE_ALBEDO, Fraction::new(haze).unwrap()).get()
    };
    let at = |sea: Sea, frost: &Weights, ice: Ice| {
        cover(Kelvin(COLD_BODY_K), sea, EARTH_MEAN_RADIUS, frost, ice)
    };
    let sea = Sea::of(oceans(1.0), BASIN_OCEANS);
    let iced = at(sea, &no_frost(), Ice::Pure);
    assert!((ground(&iced, 0.0) - ICE_ALBEDO.get()).abs() < TIGHT);
    assert!((ground(&iced, 1.0) - FALLOUT_ALBEDO).abs() < TIGHT);
    let half = (ICE_ALBEDO.get() + FALLOUT_ALBEDO) / 2.0;
    assert!((ground(&iced, 0.5) - half).abs() < TIGHT);
    for other in [
        dry(COLD_BODY_K),
        at(sea, &no_frost(), Ice::None),
        at(sea, &nitrogen(FROST_LAYER.0), Ice::Pure),
    ] {
        assert_eq!(ground(&other, 1.0), ground(&other, 0.0), "{other:?}");
    }
    // An aged ice darker than the fallout keeps its albedo (#560).
    let dark = Fraction::new(REGOLITH_ALBEDO).unwrap();
    assert!(
        (ground_albedo(&iced, THIN_AIR, dark, Fraction::new(1.0).unwrap()).get() - REGOLITH_ALBEDO)
            .abs()
            < TIGHT
    );
    // Titan's air holds a whole haze, Earth's none.
    assert!(methane_haze(&TITAN_SURFACE_AIR).get() > 0.99);
    assert_eq!(methane_haze(&EARTH_AIR).get(), 0.0);
}

#[test]
fn earth_keeps_its_bond_albedo() {
    // Observation: Earth's Bond albedo, 0.30 +- 0.01.
    let t = Kelvin(EARTH_SURFACE_K);
    let h2o = surface_vapour(t, Bar(1.0));
    let air = PartialPressures {
        h2o: h2o.0,
        ..EARTH_AIR
    };
    let c = cover(
        t,
        Sea::of(oceans(1.0), BASIN_OCEANS),
        EARTH_MEAN_RADIUS,
        &no_frost(),
        earth_at(EARTH_SURFACE_K),
    );
    println!(
        "Earth: ice {:.4}, sunlit ice {:.4}, ground {:.4}",
        c.ice.get(),
        c.ice_sunlit.get(),
        ground_albedo(&c, Bar(air.total()), ICE_ALBEDO, methane_haze(&air)).get()
    );
    let bond = shortwave_budget(
        &air,
        ozone_column(Bar(air.o2), SOLAR_EFFECTIVE_TEMPERATURE),
        t,
        STANDARD_GRAVITY,
        SOLAR_EFFECTIVE_TEMPERATURE,
        Dex(SOLAR_METALLICITY),
        Underneath {
            ground: ground_albedo(&c, Bar(air.total()), ICE_ALBEDO, methane_haze(&air)),
            clouds: cloud_cover(t, h2o),
            deck: sulphuric_deck(t, Bar(air.so2)),
        },
        &mut ShortwaveCache::default(),
    )
    .bond_albedo
    .get();
    println!("Earth's Bond albedo at 288 K: {bond:.4}");
    assert!((0.29..=0.31).contains(&bond), "{bond}");
}

#[test]
fn cover_shares_sum_to_one() {
    for t in [40.0, 200.0, 260.0, 288.0, 400.0] {
        for ice in [Ice::None, Ice::Full, earth_at(t), Ice::Locked] {
            for water in [0.0, 0.005, 1.0, 5.0] {
                for frost in [0.0, 0.005, 0.02, 1.0] {
                    let mix = Weights {
                        n2: frost / 2.0,
                        so2: frost / 2.0,
                        ..no_frost()
                    };
                    let c = cover(
                        Kelvin(t),
                        Sea::of(oceans(water), BASIN_OCEANS),
                        EARTH_MEAN_RADIUS,
                        &mix,
                        ice,
                    );
                    let sum = c.ocean.get() + c.land.get() + c.ice.get() + c.frost.get();
                    assert!(
                        (sum - 1.0).abs() < TIGHT,
                        "{t} K {ice:?} {water} {frost}: {c:?}"
                    );
                    assert!(c.so2_frost.get() <= c.frost.get() + TIGHT);
                }
            }
        }
    }
}

#[test]
fn no_frost_divides_nothing() {
    let c = dry(COLD_BODY_K);
    assert_eq!(c.so2_frost.get(), 0.0);
    assert_eq!(c.frost.get(), 0.0);
    let wet = cover(
        Kelvin(250.0),
        Sea::of(oceans(1.0), BASIN_OCEANS),
        EARTH_MEAN_RADIUS,
        &no_frost(),
        earth_at(250.0),
    );
    assert_eq!(wet.so2_frost.get(), 0.0);
    assert!(
        ground_albedo(&wet, Bar(1.0), ICE_ALBEDO, CLEAR)
            .get()
            .is_finite()
    );
    // A fully iced disc divides nothing either.
    let iced = cover(
        Kelvin(200.0),
        Sea::of(oceans(5.0), BASIN_OCEANS),
        EARTH_MEAN_RADIUS,
        &no_frost(),
        Ice::Full,
    );
    assert!(
        ground_albedo(&iced, Bar(1.0), ICE_ALBEDO, CLEAR)
            .get()
            .is_finite()
    );
}

#[test]
fn surface_vapour_is_capped_by_the_water() {
    let t = Kelvin(EARTH_SURFACE_K);
    let saturation = vapour_saturation_bar(EARTH_SURFACE_K);
    let got = surface_vapour(t, Bar(10.0)).0;
    assert!(
        (got - RELATIVE_HUMIDITY * saturation).abs() < TIGHT * saturation,
        "{got}"
    );
    assert_eq!(surface_vapour(t, Bar(1e-6)).0, 1e-6);
}

#[test]
fn the_ice_takes_the_light_of_its_extent() {
    let at = |water: f64, ice: Ice| {
        cover(
            Kelvin(EARTH_SURFACE_K),
            Sea::of(oceans(water), BASIN_OCEANS),
            EARTH_MEAN_RADIUS,
            &no_frost(),
            ice,
        )
    };
    // No ice: the ground of the ice-free co-albedo.
    let none = at(1.0, Ice::None);
    assert_eq!((none.ice.get(), none.ice_sunlit.get()), (0.0, 0.0));
    // Ice over the whole disc, under the light of the whole disc.
    let full = at(1.0, Ice::Full);
    assert_eq!((full.ice.get(), full.ice_sunlit.get()), (1.0, 1.0));
    // Earth's cap takes its extent's light: about 6 % on a tenth of the
    // area (study 24, section 6), less than its area share.
    let extent = earth_ice(Kelvin(EARTH_SURFACE_K), earth_obliquity());
    let earth = at(1.0, Ice::Extent(extent));
    println!("Earth's ice at 288 K: {extent:?}");
    assert_eq!(earth.ice, extent.share);
    assert_eq!(earth.ice_sunlit, extent.sunlit);
    assert!((0.05..0.07).contains(&earth.ice_sunlit.get()), "{earth:?}");
    assert!(earth.ice_sunlit.get() < earth.ice.get(), "{earth:?}");
    // An extent is laid as given: the annual balance capped it already
    // (#1018, `Annual::ice`).
    let thin = at(0.05, Ice::Extent(extent));
    assert_eq!((thin.ice, thin.ice_sunlit), (extent.share, extent.sunlit));
    // The whole disc is laid as far as the water reaches, the pure ice of
    // the co-albedo under ice over all of it.
    let reach = ice_reach(oceans(0.05), EARTH_MEAN_RADIUS);
    assert!(reach.get() < 1.0, "{reach:?}");
    let full = at(0.05, Ice::Full);
    assert_eq!((full.ice, full.ice_sunlit), (reach, reach));
    let pure = at(0.05, Ice::Pure);
    assert_eq!((pure.ice.get(), pure.ice_sunlit.get()), (1.0, 1.0));
    // A dry body has no ice, pure or not.
    let dry = at(0.0, Ice::Pure);
    assert_eq!((dry.ice.get(), dry.ice_sunlit.get()), (0.0, 0.0));
}

#[test]
fn the_ice_reach_is_the_inventory_over_a_sheet() {
    // Definition: the share `m / (rho 4 pi R^2 h)`, worked from the
    // law's own inputs, and capped at 1.
    let rho = crate::water::ice_ih_density(
        crate::water::ice_ih_melting_temperature(STANDARD_ATMOSPHERE),
        STANDARD_ATMOSPHERE,
    );
    let r = EARTH_MEAN_RADIUS.0;
    let sphere = 4.0 * std::f64::consts::PI * r * r;
    let expected = oceans(0.05).0 / (rho.0 * sphere * ICE_SHEET_THICKNESS.0);
    let reach = ice_reach(oceans(0.05), EARTH_MEAN_RADIUS).get();
    assert!(
        (reach - expected).abs() < TIGHT * expected,
        "{reach} {expected}"
    );
    assert_eq!(ice_reach(oceans(10.0), EARTH_MEAN_RADIUS).get(), 1.0);
    assert_eq!(ice_reach(Kilogram(0.0), EARTH_MEAN_RADIUS).get(), 0.0);
}

/// Source: Triton's orbit-mean solar flux, 1.508 W/m2 (NASA Neptune Fact
/// Sheet).
const TRITON_FLUX: f64 = 1.508;

/// Source: the temperature of Triton's N2 ice, 38 +- 1 K (Tryka et al.
/// 1993, *Science* 261, 751).
const TRITON_ICE_K: f64 = 38.0;

/// Source: the tolerance on Triton's ice temperature, 1 K (Tryka et al.
/// 1993).
const TRITON_ICE_SIGMA_K: f64 = 1.0;

/// Definition: the temperature of the locked-rotator test, 270 K, over
/// `ICE_COVERED_TEMPERATURE` and under `ICE_FREE_TEMPERATURE`.
const COLD_EARTH_K: f64 = 270.0;

/// Definition: the 270 K ice line of Earth, worked by hand from
/// `x^2 = 1/3 + (270 - 268.15) / 42`: `1 - sqrt(x^2) = 0.385687`.
const COLD_EARTH_ICE_LINE: f64 = 0.385_687;

/// Definition: the tolerance of the hand-worked values, 1e-5.
const HAND_WORKED: f64 = 1e-5;

#[test]
fn nitrogen_frost_radiates_less_than_a_black_body() {
    assert_eq!(frost_emissivity(&no_frost()).get(), 1.0);
    assert!((frost_emissivity(&nitrogen(FROST_LAYER.0)).get() - N2_ICE_EMISSIVITY).abs() < TIGHT);
    assert!((N2_ICE_EMISSIVITY - 0.80).abs() < TIGHT);
    // Half the layer covers half the disc: 1 - 0.2 / 2.
    assert!((frost_emissivity(&nitrogen(FROST_LAYER.0 / 2.0)).get() - 0.90).abs() < TIGHT);
    let co2 = Weights {
        co2: 10.0,
        ..Weights::default()
    };
    assert_eq!(frost_emissivity(&co2).get(), 1.0);
}

#[test]
fn triton_frost_balances_at_38_k() {
    // eps sigma T^4 = (1 - A) F / 4 for the orbit-mean flux.
    let t = ((1.0 - FROST_ALBEDO) * TRITON_FLUX
        / (4.0 * N2_ICE_EMISSIVITY * crate::constants::STEFAN_BOLTZMANN))
        .powf(0.25);
    assert!((t - TRITON_ICE_K).abs() <= TRITON_ICE_SIGMA_K, "{t}");
}

#[test]
fn a_locked_body_freezes_from_its_night_side() {
    let f = |a: f64| locked_sunlit_ice(Fraction::new(a).unwrap()).get();
    assert_eq!(f(0.0), 0.0);
    assert_eq!(f(0.5), 0.0);
    assert!((f(0.75) - 0.25).abs() < TIGHT);
    assert_eq!(f(1.0), 1.0);
    let at = |t: f64| {
        cover(
            Kelvin(t),
            Sea::of(oceans(1.0), BASIN_OCEANS),
            EARTH_MEAN_RADIUS,
            &no_frost(),
            Ice::Locked,
        )
    };
    let locked = at(COLD_EARTH_K);
    assert!(
        (locked.ice.get() - COLD_EARTH_ICE_LINE).abs() < HAND_WORKED,
        "{locked:?}"
    );
    assert_eq!(locked.ice_sunlit.get(), 0.0);
    // Under the ice-covered temperature it is white.
    let white = ICE_COVERED_TEMPERATURE.0 - 4.0;
    assert_eq!(at(white).ice_sunlit.get(), 1.0);
    // With little water the ice stops at its reach, on the night side
    // first (#1018): no light under half the disc.
    let thin = cover(
        Kelvin(COLD_EARTH_K),
        Sea::of(oceans(0.05), BASIN_OCEANS),
        EARTH_MEAN_RADIUS,
        &no_frost(),
        Ice::Locked,
    );
    let reach = ice_reach(oceans(0.05), EARTH_MEAN_RADIUS);
    assert!(reach.get() < COLD_EARTH_ICE_LINE, "{reach:?}");
    assert_eq!(thin.ice, reach);
    assert_eq!(thin.ice_sunlit, locked_sunlit_ice(reach));
}

#[test]
fn the_ice_free_temperature_is_where_the_ice_line_vanishes() {
    assert!((ICE_FREE_TEMPERATURE.0 - 296.15).abs() < TIGHT);
    assert_eq!(ice_line_share(ICE_FREE_TEMPERATURE).get(), 0.0);
}

/// A share holds a finite value within 0 to 1: none for zero or less,
/// all past 1 (#1247).
#[test]
fn a_share_holds_finite_values() {
    assert_eq!(share(0.0).get(), 0.0);
    assert_eq!(share(-0.5).get(), 0.0);
    assert_eq!(share(0.25).get(), 0.25);
    assert_eq!(share(1.5).get(), 1.0);
}

/// A NaN share panics: the laws that call it never pass one (#1247).
#[test]
#[should_panic(expected = "a share of finite inputs")]
fn a_nan_share_panics() {
    share(f64::NAN);
}

/// An infinite share panics too, rather than reading as all (#1247).
#[test]
#[should_panic(expected = "a share of finite inputs")]
fn an_infinite_share_panics() {
    share(f64::INFINITY);
}
