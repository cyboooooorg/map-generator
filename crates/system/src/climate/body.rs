//! The body the climate settles: its inputs, its numerics, and what it
//! derives at a surface temperature (its albedo, its emissivity, its
//! frost, the annual energy balance profile its ice reads), with the
//! caches of its columns, of its light's paths and of its profile's
//! slope and co-albedos.
//! Ported from `legacy-final:crates/mapgen/src/planet/climate.rs`
//! (`Body`, l.1605-1785, and `derived_albedo_over`, l.2102-2128).

use super::carbon::maximum_greenhouse;
use super::settle::{equilibrium, finite};
use super::wet::with_vapour;
use super::{ClimateInputs, Numerics};
use crate::planet::InteriorError;
use science::balance::PLATEAU_SURFACES;
use science::balance::{
    EARTH_MOIST_PLATEAU, earth_moist_plateau_under, moist_plateau_above, runaway_albedo,
    steam_share,
};
use science::balance::{LEAST_EMISSIVITY, absorbed, skin};
use science::balance::{Point, regula_falsi_over};
use science::constants::STEFAN_BOLTZMANN;
use science::energy_balance::annual::{Annual, AnnualIce, Edge, IceExtent};
use science::energy_balance::diffusion::diffusion;
use science::energy_balance::insolation::AnnualInsolation;
use science::energy_balance::seasonal::Columns;
use science::outgassing::column_pressure;
use science::radiation::albedo::{
    ShortwaveBudget, ShortwaveCache, Underneath, shortwave_budget, upper_shortwave,
};
use science::radiation::clouds::cloud_cover;
use science::radiation::column::{ColumnCache, Profile, co2_saturates, outgoing_longwave};
use science::radiation::gases::{PartialPressures, Weights};
use science::radiation::rce::Heating;
use science::radiation::upper::UpperProfile;
use science::radiation::veils::{methane_haze, sulphuric_deck};
use science::surface::{
    ICE_COVERED_TEMPERATURE, ICE_FREE_TEMPERATURE, ICE_LINE_TEMPERATURE, Ice, Sea, condensables,
    condense, cover, frost, frost_emissivity, ground_albedo, ice_reach,
};
use science::units::{Bar, Fraction, Kelvin, Radian, WattPerSquareMetre, WattPerSquareMetreKelvin};
use std::cell::OnceCell;
use std::collections::BTreeMap;

/// Definition: the half-step of the centred difference that gives the
/// longwave slope `B`, 1 K (the plan of #796, "The ice edge": study 42's
/// 1.98 W m⁻² K⁻¹ is a secant over 284 to 290 K, whose curvature the
/// test's ±0.03 spans).
const SLOPE_STEP: Kelvin = Kelvin(1.0);

/// Definition: the most times the bracket's step is doubled, 30: the
/// probes reach `2³⁰` steps from the ice line and no further, which keeps
/// the `u32` shift from overflowing over the solver's 60 probes (the
/// gap turns non-finite, or changes sign, long before).
const MOST_DOUBLINGS: usize = 30;

/// The planet's own ice thresholds ([`ClimateBody::thresholds`]): the
/// lowest mean with partial ice, under which it is white (as far as its
/// water reaches), and the
/// highest mean with ice, over which it keeps none, each the turning
/// point of the branch of edges taken with the slope and the co-albedos
/// at that turning point; whether both root searches settled. The tests
/// read both at once; the solve reads each on its own
/// ([`ClimateBody::threshold`]).
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the solve reads each threshold on its own")
)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Thresholds {
    /// The branch's coldest end, `T_cov`.
    pub covered: Kelvin,
    /// The branch's warmest end, `T_free`.
    pub free: Kelvin,
    /// Whether both root searches settled within the numerics'
    /// `albedo_tolerance` under the solver's `iterations` cap.
    pub converged: bool,
}

/// One ice threshold of [`ClimateBody::threshold`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Turning {
    /// `T_cov`, the branch's coldest end: the frozen branch starts there.
    Covered,
    /// `T_free`, the branch's warmest end: the warm start is at least as
    /// warm.
    Free,
}

impl Turning {
    /// Its name in an error code: `covered` or `free`.
    fn code(self) -> &'static str {
        match self {
            Turning::Covered => "covered",
            Turning::Free => "free",
        }
    }
}

/// What the climate publishes of its annual energy balance profile at its
/// settled mean ([`ClimateBody::zonal`]): the balance it took there and
/// the ice extent its albedo used, plain values (Task 8 of #796 records
/// them).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct ZonalInputs {
    /// The annual energy balance: `Q`, `B`, `D` and the co-albedos.
    pub annual: Annual,
    /// The ice its albedo read at the mean: none on a body that lays no
    /// ice, its sheets otherwise, the extent on its branch as far as its
    /// water reaches at the coldest end ([`Annual::ice`]). The seasonal
    /// profile is solved under it.
    pub extent: IceExtent,
    /// The profile's ice line ([`Annual::ice`]): the sea ice's edge, where
    /// the ocean's transport stops; the sheets' edge when the water
    /// reaches as far as the extent.
    pub line: Edge,
    /// The heat capacities of its land and sea columns under the air.
    pub columns: Columns,
    /// The global mean the balance and the ice were taken at.
    pub mean: Kelvin,
    /// The dry air the columns were taken under (no vapour is kept in
    /// `columns`' air, the vapour is the water cycle's own).
    pub air: PartialPressures,
    /// The factor on the starlight for what its haze intercepts beyond
    /// its solid disc ([`ClimateInputs::disc`]), in `annual`'s insolation
    /// and for the seasons' fluxes.
    pub disc: f64,
    /// The light the ground takes at the mean under that ice
    /// ([`ClimateBody::surface_light`]).
    pub surface_light: Fraction,
}

/// What the annual energy balance takes of the body's own solve at a
/// temperature and an air: the longwave slope `B`, W m⁻² K⁻¹, and the
/// co-albedos free of ice and under ice.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Linear {
    slope: f64,
    free: f64,
    ice: f64,
}

/// The key of [`Linear`]: the exact bits of the temperature and of each
/// gas of the air, and whether the slope was taken on
/// [`Profile::CO2_PLATEAU`].
type LinearKey = [u64; 10];

fn linear_key(t: Kelvin, air: &Weights, profile: Profile) -> LinearKey {
    [
        u64::from(profile == Profile::CO2_PLATEAU),
        t.0.to_bits(),
        air.n2.to_bits(),
        air.co2.to_bits(),
        air.h2o.to_bits(),
        air.ch4.to_bits(),
        air.nh3.to_bits(),
        air.so2.to_bits(),
        air.o2.to_bits(),
        air.ar.to_bits(),
    ]
}

/// A body whose climate is being solved (legacy `Body`): its inputs, the
/// numerics of the solve, the CO₂ its frozen branch holds (`None`: the
/// thermostat's, or the air's), what it searched once (its maximum
/// greenhouse and its moist plateau), and the caches of its columns and
/// of its light's paths, owned by the solve.
#[derive(Debug)]
pub(crate) struct ClimateBody<'a> {
    pub inputs: &'a ClimateInputs,
    pub numerics: Numerics,
    /// The CO₂ of the frozen branch, bar; `None` elsewhere.
    pub co2: Option<Bar>,
    /// The CO₂ of the maximum greenhouse, once found
    /// ([`ClimateBody::greenhouse_co2`]).
    pub greenhouse: Option<Bar>,
    /// The moist plateau, once found ([`ClimateBody::plateau`]).
    pub plateau: Option<WattPerSquareMetre>,
    /// Whether a collapse stopped at the numerics' `collapse_iterations`
    /// before settling, since the pass solving it (`under_light`) cleared
    /// it: the pass it belongs to is then not converged.
    pub collapse_capped: bool,
    /// The last balance the wet balance found on the climate's column,
    /// which seeds the next one ([`super::wet::first_balance`], #793);
    /// cleared at the start of each fixed point ([`super::settle::settle`]).
    pub last_balance: Option<Kelvin>,
    pub columns: ColumnCache,
    pub shortwave: ShortwaveCache,
    /// The exact annual insolation of its obliquity, built on first use
    /// ([`ClimateBody::insolation`]).
    insolation: OnceCell<AnnualInsolation>,
    /// The slope and co-albedos found, by the exact bits of the
    /// temperature and the air ([`ClimateBody::longwave_slope`],
    /// [`ClimateBody::co_albedos`]): a repeat returns the same bits.
    linear: BTreeMap<LinearKey, Linear>,
    /// The upper atmosphere's temperatures the slope of its outgoing flux
    /// reads ([`ClimateBody::longwave_slope`]), once a loop has found them
    /// ([`ClimateBody::set_upper`]); `None`: the column's own. No balance
    /// reads them: the loop's equilibrium sets the surface.
    upper: Option<UpperProfile>,
    /// The grid of the climate's column the balance being solved takes
    /// ([`ClimateBody::grid`] of its [`Path`]), which the wet balance
    /// reads.
    pub profile: Profile,
    /// The grid of its paths on its inventory air ([`Path::Inventory`]),
    /// decided once, at its first use ([`ClimateBody::profile_for`] of its
    /// inputs' air): a wet body with plates never reads it.
    inventory_grid: Option<Profile>,
    /// The grid of each collapse search, by the bits of the CO₂ it holds
    /// at its entry ([`ClimateBody::profile_for`]), found once: each
    /// costs a column.
    collapse_grids: BTreeMap<u64, Profile>,
    /// How its last thermostat ended: [`Path::Collapse`] of its most CO₂
    /// when it handed over to that collapse, [`Path::Thermostat`]
    /// otherwise; the slope of the air it settled reads its grid.
    pub thermostat_path: Path,
}

/// The path by which the climate solves a balance ([`super::settle::climate_of`]),
/// which sets the grid of its column (rule H′ of #1299, Wiki study 81 § 7,
/// [`ClimateBody::grid`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Path {
    /// A dry body, or a wet one without plates: the balance of its
    /// inventory air, collapsed (on the collapse's grid) where its surface
    /// cannot keep its CO₂ (#1368).
    Inventory,
    /// The carbon thermostat of a wet body with plates, and its maximum
    /// greenhouse.
    Thermostat,
    /// The collapse search that lets a CO₂ with no thermostat to hold it
    /// frost out where the surface is cold enough (`collapsed_climate`):
    /// every wet body's icy starts, thaw search and frozen branch, a
    /// thermostat past its most CO₂, and an inventory air its surface
    /// cannot keep. `co2` is the CO₂ held at the
    /// search's entry, bar, a weight.
    Collapse { co2: f64 },
}

impl<'a> ClimateBody<'a> {
    /// The body of `inputs` solved with `numerics`, nothing found yet.
    pub(crate) fn new(inputs: &'a ClimateInputs, numerics: Numerics) -> Self {
        let mut body = ClimateBody {
            inputs,
            numerics,
            co2: None,
            greenhouse: None,
            plateau: None,
            collapse_capped: false,
            last_balance: None,
            columns: ColumnCache::default(),
            shortwave: ShortwaveCache::default(),
            insolation: OnceCell::new(),
            linear: BTreeMap::new(),
            upper: None,
            profile: Profile::CLIMATE,
            inventory_grid: None,
            collapse_grids: BTreeMap::new(),
            thermostat_path: Path::Thermostat,
        };
        body.profile = body.grid(body.path());
        body
    }

    /// The path its climate takes now ([`super::settle::climate_of`]): a
    /// dry body, or a wet one without plates or a frozen branch's CO₂,
    /// balances its inventory; a wet one with plates runs its thermostat;
    /// a wet one on its frozen branch collapses its CO₂.
    pub(crate) fn path(&self) -> Path {
        if !self.wet() {
            Path::Inventory
        } else if let Some(co2) = self.co2 {
            Path::Collapse { co2: co2.0 }
        } else if self.inputs.plates {
            Path::Thermostat
        } else {
            Path::Inventory
        }
    }

    /// The grid of its climate's column on `path` (rule H′, the user's,
    /// 2026-12-12, #1299, Wiki study 81 § 7), the one place that decides:
    /// the thermostat and the maximum greenhouse on [`Profile::CLIMATE`];
    /// its inventory on the grid decided once from its inputs' air; a
    /// collapse search on the grid decided at its entry from its inputs'
    /// air with the CO₂ it holds there, kept through the search (both by
    /// [`ClimateBody::profile_for`]). A collapse whose CO₂ does not
    /// condense in the column (Earth's icy starts, at hundredths of a
    /// bar) keeps the climate's grid.
    pub(crate) fn grid(&mut self, path: Path) -> Profile {
        match path {
            Path::Inventory => {
                if let Some(grid) = self.inventory_grid {
                    return grid;
                }
                let air = self.inputs.air;
                let grid = self.profile_for(&air);
                self.inventory_grid = Some(grid);
                grid
            }
            Path::Thermostat => Profile::CLIMATE,
            Path::Collapse { co2 } => {
                if let Some(grid) = self.collapse_grids.get(&co2.to_bits()) {
                    return *grid;
                }
                let held = Weights {
                    co2,
                    ..self.inputs.air
                };
                let grid = self.profile_for(&held);
                self.collapse_grids.insert(co2.to_bits(), grid);
                grid
            }
        }
    }

    /// The grid of the path that settles its air now: its [`Self::path`],
    /// the thermostat's as it last ended, so the grid its balance used.
    fn settling_grid(&mut self) -> Profile {
        match self.path() {
            Path::Thermostat => self.grid(self.thermostat_path),
            path => self.grid(path),
        }
    }

    /// Sets the upper profile; the slopes found under the last one no
    /// longer hold.
    pub(crate) fn set_upper(&mut self, upper: UpperProfile) {
        self.upper = Some(upper);
        self.linear.clear();
    }

    /// The exact annual insolation of its obliquity
    /// ([`annual_insolation`]), built on first use: a body that never
    /// reads its profile (a tidally locked rotator, or the moist limit's
    /// check, `wet::boils`) never builds the table.
    pub(crate) fn insolation(&self) -> &AnnualInsolation {
        self.insolation
            .get_or_init(|| annual_insolation(self.inputs.obliquity))
    }

    /// The pressure its water would weigh as vapour
    /// ([`column_pressure`] of the water kept on its gravity and radius;
    /// legacy `water_bar`).
    pub(crate) fn water_column(&mut self) -> Bar {
        let i = self.inputs;
        column_pressure(i.sea.water(), i.gravity, i.radius)
    }

    /// Whether it keeps water out of a runaway.
    pub(crate) fn wet(&self) -> bool {
        !self.inputs.runaway && self.inputs.sea.water().0 > 0.0
    }

    /// The grid of its climate's column under `air` (Wiki study 81 § 7,
    /// #1299): [`Profile::CO2_PLATEAU`] when the air's CO₂ condenses in
    /// the climate's column ([`co2_saturates`]) at its grey body under no
    /// albedo, the light and the internal heat it absorbs under `air`'s
    /// dry gases radiated with an emissivity of 1, its vapour there for a
    /// wet body; [`Profile::CLIMATE`] otherwise. Under an emissivity of 1
    /// that grey body is the hottest the lowest end of a balance's bracket
    /// (`(absorbed / ε σ)^¼`) reaches, and CO₂ saturates at every
    /// temperature under its plateau's top, so the grid fits every balance
    /// of that air. Two exceptions: a water runaway, whose lowest end is
    /// the boiling point of its steam, and an emissivity under
    /// `1 − albedo`, whose lowest end lies above that grey body.
    pub(crate) fn profile_for(&mut self, air: &Weights) -> Profile {
        let i = self.inputs;
        let light = self.starlight(Fraction::new(0.0).expect("zero is a fraction"));
        let dry = Weights { h2o: 0.0, ..*air }.partial_pressures();
        let light = self.intercepted(light, air);
        let grey = equilibrium(absorbed(light, &dry, i.heat_flux));
        let gases = if self.wet() {
            with_vapour(air, grey.0, self.water_column())
        } else {
            *air
        };
        let saturates = co2_saturates(
            &gases.partial_pressures(),
            grey,
            skin(light),
            i.gravity,
            Profile::CLIMATE,
        );
        if saturates {
            Profile::CO2_PLATEAU
        } else {
            Profile::CLIMATE
        }
    }

    /// The light its surface takes under the Bond `albedo`:
    /// `S₀/4 · Σ flux · (1 − albedo)`, `S₀` the unit of the flux.
    pub(crate) fn starlight(&mut self, albedo: Fraction) -> WattPerSquareMetre {
        WattPerSquareMetre(self.inputs.insolation().0 * (1.0 - albedo.get()))
    }

    /// `starlight` ([`ClimateBody::starlight`]) with what its haze
    /// intercepts beyond its solid disc under `air`
    /// ([`ClimateInputs::disc`]): the light every balance of its column
    /// takes. Each balance applies it on its own air, so that the Bond
    /// albedo and the equilibrium temperature stay those of the solid
    /// disc.
    pub(crate) fn intercepted(
        &self,
        starlight: WattPerSquareMetre,
        air: &Weights,
    ) -> WattPerSquareMetre {
        WattPerSquareMetre(starlight.0 * self.inputs.disc(air))
    }

    /// The weight of each star in its light, `fluxᵢ / Σ flux`; equal
    /// weights when no star sends any.
    fn weights(&self) -> Vec<f64> {
        let sources = &self.inputs.sources;
        let total = self.inputs.combined(|s| s.flux.0.max(0.0));
        sources
            .iter()
            .map(|s| {
                if total > 0.0 {
                    s.flux.0.max(0.0) / total
                } else {
                    1.0 / sources.len() as f64
                }
            })
            .collect()
    }

    /// The frost on its ground at `t` under `air`, gas by gas, weights
    /// ([`frost`] of the condensate [`condense`] leaves of its inventory's
    /// N₂, CH₄ and Ar over `air`'s other gases at `t`, [`condensables`],
    /// with the CO₂ the cold trap froze and its SO₂ frost).
    pub(crate) fn frost(&mut self, t: Kelvin, air: &Weights) -> Weights {
        let i = self.inputs;
        let condensate = condense(&condensables(air, &i.air), t).condensate;
        frost(&condensate, i.frozen_co2, i.so2_frost, t, air)
    }

    /// What lies under its air at `t` under `air` with `ice` on its
    /// ground: the ground's albedo ([`ground_albedo`] of its [`cover`]:
    /// its [`Sea`] when it is wet, none otherwise, its frost, the ice, under
    /// its air's pressure, the ice its age darkened
    /// ([`super::ClimateInputs::clean_ice`]) and the fallout of its
    /// [`methane_haze`], or the whole one its destroyed methane laid,
    /// #1565), the
    /// water clouds ([`cloud_cover`] of its vapour) and the sulphuric deck
    /// ([`sulphuric_deck`] of its SO₂'s partial pressure).
    pub(crate) fn underneath(&mut self, t: Kelvin, air: &Weights, ice: Ice) -> Underneath {
        let sea = if self.wet() {
            self.inputs.sea
        } else {
            Sea::DRY
        };
        let frost = self.frost(t, air);
        let covered = cover(t, sea, self.inputs.radius, &frost, ice);
        let gases = air.partial_pressures();
        let fallout = if self.inputs.fallout {
            Fraction::new(1.0).expect("one is a fraction")
        } else {
            methane_haze(&gases)
        };
        Underneath {
            ground: ground_albedo(&covered, Bar(air.total()), self.inputs.clean_ice, fallout),
            clouds: cloud_cover(t, Bar(air.h2o)),
            deck: sulphuric_deck(t, Bar(gases.so2)),
        }
    }

    /// Its Bond albedo at `t` under `air` with `ice` on its ground: the
    /// [`shortwave_budget`] of its partial pressures at each star's
    /// temperature and metallicity, through the ozone its air's O₂ holds
    /// under that star ([`super::Light::ozone`]), over the same
    /// [`Underneath`] ([`ClimateBody::underneath`]), weighted by the
    /// stars' flux (#592). The ice is the caller's
    /// ([`ClimateBody::ice`] for the climate's own), so the co-albedos
    /// ([`ClimateBody::co_albedos`]) call it with no recursion.
    pub(crate) fn derived_albedo(&mut self, t: Kelvin, air: &Weights, ice: Ice) -> Fraction {
        self.shortwave_mean(t, air, ice, |budget| budget.bond_albedo.get())
    }

    /// The light its ground takes at `t` under `air` with `ice` on it:
    /// the flux-weighted mean over the stars of `1 − bond albedo −
    /// absorbed by the air` (the same [`shortwave_budget`] loop as
    /// [`ClimateBody::derived_albedo`]), the share of the top-of-air
    /// light that reaches the surface and feeds its evaporation.
    pub(crate) fn surface_light(&mut self, t: Kelvin, air: &Weights, ice: Ice) -> Fraction {
        self.shortwave_mean(t, air, ice, |budget| {
            1.0 - budget.bond_albedo.get() - budget.absorbed_by_air.get()
        })
    }

    /// The light of one pass of the outer loop at `t` under `air` and
    /// `upper`: the flux-weighted mean Bond albedo of
    /// [`upper_shortwave`] (as [`ClimateBody::derived_albedo`], over the
    /// same [`Underneath`] with the climate's own ice) and the
    /// [`Heating`] it gives the column, each layer's share of each star's
    /// light times that star's global-mean insolation at the top (its
    /// flux in W/m² over 4, as [`ClimateBody::starlight`]) and the disc its
    /// haze intercepts ([`ClimateInputs::disc`]), the haze laid
    /// by height in the layers (#750). The stars share the profile's
    /// interfaces. `None` when no light heats the
    /// air (a whole deck, no air).
    pub(crate) fn upper_light(
        &mut self,
        t: Kelvin,
        air: &Weights,
        upper: &UpperProfile,
    ) -> Option<(Fraction, Heating)> {
        let ice = self.ice(t, air);
        let under = self.underneath(t, air, ice);
        let weights = self.weights();
        let i = self.inputs;
        let gases = air.partial_pressures();
        let mut albedo = 0.0;
        let mut heating = Heating::default();
        let disc = i.disc(air);
        let mut shared = true;
        for (s, w) in i.sources.iter().zip(weights) {
            let light = upper_shortwave(
                &gases,
                s.ozone,
                t,
                i.gravity,
                s.effective_temperature,
                s.metallicity,
                under,
                upper,
            );
            albedo += w * light.budget.bond_albedo.get();
            if light.absorbed.is_empty() {
                shared = false;
                continue;
            }
            let top = WattPerSquareMetre::from(science::units::EarthFlux(s.flux.0)).0 / 4.0 * disc;
            if heating.pressure_bar.is_empty() {
                heating.pressure_bar = light.pressure_bar;
                heating.absorbed_w_m2 = vec![0.0; light.absorbed.len()];
            }
            for (sum, share) in heating.absorbed_w_m2.iter_mut().zip(&light.absorbed) {
                *sum += share * top;
            }
        }
        let albedo = Fraction::clamped(albedo).expect("a mean of fractions is a fraction");
        (shared && !heating.pressure_bar.is_empty()).then_some((albedo, heating))
    }

    /// The mean over the stars, weighted by their flux, of `share` of
    /// each star's shortwave budget at `t` under `air` and `ice`.
    fn shortwave_mean(
        &mut self,
        t: Kelvin,
        air: &Weights,
        ice: Ice,
        share: impl Fn(&ShortwaveBudget) -> f64,
    ) -> Fraction {
        let under = self.underneath(t, air, ice);
        let weights = self.weights();
        let i = self.inputs;
        let gases = air.partial_pressures();
        let mean: f64 = i
            .sources
            .iter()
            .zip(weights)
            .map(|(s, w)| {
                let budget = shortwave_budget(
                    &gases,
                    s.ozone,
                    t,
                    i.gravity,
                    s.effective_temperature,
                    s.metallicity,
                    under,
                    &mut self.shortwave,
                );
                w * share(&budget)
            })
            .sum();
        Fraction::clamped(mean).expect("a mean of fractions is a fraction")
    }

    /// The ice its climate lays on its ground at `t` under `air`: none on
    /// a body that keeps no water out of a runaway ([`ClimateBody::wet`]),
    /// whose ground [`ClimateBody::underneath`] lays out with no water and
    /// so with no ice whatever the extent (`cover`), so its profile is not
    /// solved for an ice it cannot hold; a tidally locked rotator's 42 K
    /// ice line until #325 ([`Ice::Locked`]); the ice sheets of its annual
    /// energy balance otherwise ([`Annual::ice`], [`ClimateBody::ice_extent`]).
    pub(crate) fn ice(&mut self, t: Kelvin, air: &Weights) -> Ice {
        if !self.wet() {
            Ice::None
        } else if self.inputs.locked {
            Ice::Locked
        } else {
            Ice::Extent(self.ice_extent(t, air).sheets)
        }
    }

    /// The slope `B = dOLR/dT` of the outgoing flux its solve balances
    /// at `t` under `air` (the plan of #796, "The ice edge"): the centred
    /// difference over ±[`SLOPE_STEP`] of its surface's emissivity at `t`
    /// times the climate's column over the air, on the grid of the path
    /// that settles it (its frozen branch's collapse, the thermostat as it
    /// last ended, or its inventory's, [`ClimateBody::grid`]), the
    /// relative humidity held for a wet body (its vapour at each end
    /// [`with_vapour`] of its [`ClimateBody::water_column`], as the wet
    /// balance builds it), the air's own otherwise. The column's
    /// stratosphere sits at the [`skin`] of the light it absorbs free of
    /// ice ([`ClimateBody::co_albedos`]), or is the profile the upper
    /// atmosphere's loop found ([`ClimateBody::set_upper`]). An airless surface sends out
    /// `ε σ T⁴`.
    pub(crate) fn longwave_slope(&mut self, t: Kelvin, air: &Weights) -> WattPerSquareMetreKelvin {
        WattPerSquareMetreKelvin(self.linear(t, air).slope)
    }

    /// Its co-albedos at `t` under `air`, free of ice and under ice: `1 −`
    /// its Bond albedo ([`ClimateBody::derived_albedo`]) with no ice on
    /// its ground ([`Ice::None`]) and with pure ice over the whole disc
    /// ([`Ice::Pure`]): the ice where it lies, whatever its water's reach
    /// (#1018).
    pub(crate) fn co_albedos(&mut self, t: Kelvin, air: &Weights) -> (Fraction, Fraction) {
        let linear = self.linear(t, air);
        (fraction(linear.free), fraction(linear.ice))
    }

    /// Its annual energy balance at `t` under `air`: the global-mean
    /// insolation `Q` ([`ClimateInputs::insolation`], with what
    /// its haze intercepts, [`ClimateBody::intercepted`]), the
    /// slope `B` ([`ClimateBody::longwave_slope`]), the diffusion `D`
    /// ([`diffusion`] of the air on its rotation period, its heat
    /// capacity at `t`), its co-albedos ([`ClimateBody::co_albedos`]) and
    /// the reach of its water's ice sheets ([`ice_reach`], #1018).
    pub(crate) fn annual(&mut self, t: Kelvin, air: &Weights) -> Annual {
        let (free, ice) = self.co_albedos(t, air);
        Annual {
            q: self.intercepted(self.inputs.insolation(), air),
            b: self.longwave_slope(t, air),
            d: diffusion(&air.partial_pressures(), self.inputs.rotation_period, t),
            free,
            ice,
            reach: ice_reach(self.inputs.sea.water(), self.inputs.radius),
        }
    }

    /// Its ice at the global mean `t` under `air`: the edge on the stable
    /// branch of its [`ClimateBody::annual`] balance there, its sheets as
    /// far as its water reaches ([`ice_reach`]) at the coldest end, and
    /// the profile's ice line ([`Annual::ice`], #1018).
    pub(crate) fn ice_extent(&mut self, t: Kelvin, air: &Weights) -> AnnualIce {
        let annual = self.annual(t, air);
        annual.ice(t, self.insolation())
    }

    /// Its ice thresholds under `air` (the plan of #796, "The ice edge"),
    /// each [`ClimateBody::threshold`]: `T_cov` and `T_free`, and whether
    /// both root searches settled.
    ///
    /// # Errors
    ///
    /// [`InteriorError::ThresholdUnbracketed`], as
    /// [`ClimateBody::threshold`].
    #[cfg_attr(
        not(test),
        expect(dead_code, reason = "the solve reads each threshold on its own")
    )]
    pub(crate) fn thresholds(&mut self, air: &Weights) -> Result<Thresholds, InteriorError> {
        let (covered, settled_cold) = self.threshold(air, Turning::Covered)?;
        let (free, settled_warm) = self.threshold(air, Turning::Free)?;
        Ok(Thresholds {
            covered,
            free,
            converged: settled_cold && settled_warm,
        })
    }

    /// Its ice threshold `turning` under `air`, and whether its search
    /// settled. `T_cov` solves `T = T_min(B(T), a(T))`, the lowest mean
    /// of the branch of edges ([`Annual::branch`]) taken at `T` itself;
    /// `T_free` the same with the highest mean. Each is the root of the
    /// gap `T − end(T)` ([`ClimateBody::turning_gap`]):
    ///
    /// - the bracket: from [`ICE_LINE_TEMPERATURE`], probes go the way the
    ///   end points (to `end(T_ice)`, the plain fixed point's first step),
    ///   each twice as far from the ice line as the last, and halving
    ///   towards 0 K rather than crossing it, until the gap changes sign
    ///   (the gap is continuous in `T`, so the sign change holds a root),
    ///   at most the solver's `iterations` probes, stopping at a gap that
    ///   is not finite;
    /// - the root: [`regula_falsi`](science::balance::regula_falsi) in that
    ///   bracket (a bracketed secant, the Illinois rule), until the bracket
    ///   is narrower than the
    ///   numerics' `albedo_tolerance` ([`super::ALBEDO_TOLERANCE_K`], the
    ///   tolerance the plain fixed point stopped by), at most the solver's
    ///   `iterations` evaluations. A search that stops at its cap returns
    ///   its bracket's end and does not settle; one that brackets no sign
    ///   change returns its last finite probe and does not settle either
    ///   (a threshold is only a start point, [`threshold_root`]).
    ///
    /// The plain fixed point `T ← end(T)` this replaces swung between two
    /// iterates on a thick, dry CO₂ air (318 and 777 K under 10.7 bar),
    /// for all its steps. A tidally locked rotator has no profile until
    /// #325: its thresholds are the 42 K ice line's
    /// ([`ICE_COVERED_TEMPERATURE`], [`ICE_FREE_TEMPERATURE`]), settled.
    ///
    /// # Errors
    ///
    /// [`InteriorError::ThresholdUnbracketed`] when the gap at the ice
    /// line, the first probe, is not finite.
    pub(crate) fn threshold(
        &mut self,
        air: &Weights,
        turning: Turning,
    ) -> Result<(Kelvin, bool), InteriorError> {
        self.threshold_over(air, turning, f64::NEG_INFINITY)
    }

    /// The warmer of `t` and its ice threshold `turning` under `air`
    /// ([`ClimateBody::threshold`]), whose root search stops once its
    /// bracket lies at or under `t` ([`regula_falsi_over`]): the root it
    /// would refine lies there too, so the maximum is `t`, the same bits
    /// in fewer evaluations of the profile.
    ///
    /// # Errors
    ///
    /// As [`ClimateBody::threshold`]: the bracket is searched in full.
    pub(crate) fn at_least_threshold(
        &mut self,
        t: Kelvin,
        air: &Weights,
        turning: Turning,
    ) -> Result<Kelvin, InteriorError> {
        let (found, _) = self.threshold_over(air, turning, t.0)?;
        Ok(Kelvin(t.0.max(found.0)))
    }

    /// [`ClimateBody::threshold`], its root search stopped once its
    /// bracket's upper end is at or under `ceiling`, K
    /// ([`regula_falsi_over`]; `-∞` never stops it).
    fn threshold_over(
        &mut self,
        air: &Weights,
        turning: Turning,
        ceiling: f64,
    ) -> Result<(Kelvin, bool), InteriorError> {
        if self.inputs.locked {
            return Ok(match turning {
                Turning::Covered => (ICE_COVERED_TEMPERATURE, true),
                Turning::Free => (ICE_FREE_TEMPERATURE, true),
            });
        }
        let numerics = self.numerics;
        threshold_root(
            |x| self.turning_gap(x, air, turning),
            turning,
            numerics.albedo_tolerance.0,
            numerics.solver.iterations,
            ceiling,
        )
    }

    /// The gap `T − end(T)` of the threshold `turning` under `air` at
    /// `t`, K: the mean less the end of the branch of edges
    /// ([`Annual::branch`]) its [`ClimateBody::annual`] balance at `t`
    /// gives, the lowest for `T_cov`, the highest for `T_free`.
    fn turning_gap(&mut self, t: f64, air: &Weights, turning: Turning) -> f64 {
        let branch = self.annual(Kelvin(t), air).branch(self.insolation());
        let end = match turning {
            Turning::Covered => branch.covered.1,
            Turning::Free => branch.free.1,
        };
        t - end.0
    }

    /// What the climate publishes of its profile at the global mean `t`
    /// under `air` ([`ZonalInputs`]): its [`ClimateBody::annual`] balance
    /// and the ice its albedo read there ([`ClimateBody::ice`]). A body
    /// that lays no ice (dry, or in a runaway) publishes none; a rotator
    /// publishes its sheets, as far as its water reaches at the coldest
    /// end, and its profile's ice line ([`Annual::ice`], #1018).
    ///
    /// # Panics
    ///
    /// On a tidally locked rotator, which has no profile until #325.
    pub(crate) fn zonal(&mut self, t: Kelvin, air: &Weights) -> ZonalInputs {
        assert!(
            !self.inputs.locked,
            "a locked rotator has no profile until #604"
        );
        let annual = self.annual(t, air);
        let (extent, line) = if self.wet() {
            let ice = self.ice_extent(t, air);
            (ice.sheets, ice.line)
        } else {
            let none = IceExtent {
                share: fraction(0.0),
                sunlit: fraction(0.0),
                edge: Edge::None,
            };
            (none, Edge::None)
        };
        let ice = if self.wet() {
            Ice::Extent(extent)
        } else {
            Ice::None
        };
        ZonalInputs {
            annual,
            extent,
            line,
            columns: Columns::of(&air.partial_pressures(), self.inputs.gravity, t),
            mean: t,
            air: air.partial_pressures(),
            disc: self.inputs.disc(air),
            surface_light: self.surface_light(t, air, ice),
        }
    }

    /// The slope and co-albedos at `t` under `air`, found once per exact
    /// temperature and air. The key is exact, not a temperature rounded
    /// to the albedo tolerance: on the 17 solves of three draws (seeds 15
    /// and 42 venus-like, seed 15 super-earth), rounding to 0.1 K saved 7
    /// of 46 evaluations (about 1.5 % of the solve time) and would move
    /// values.
    fn linear(&mut self, t: Kelvin, air: &Weights) -> Linear {
        let profile = self.settling_grid();
        let key = linear_key(t, air, profile);
        if let Some(found) = self.linear.get(&key) {
            return *found;
        }
        let free = self.derived_albedo(t, air, Ice::None);
        let ice = self.derived_albedo(t, air, Ice::Pure);
        let light = self.starlight(free);
        let light = self.intercepted(light, air);
        let e = self
            .emissivity_at(t, air)
            .get()
            .clamp(LEAST_EMISSIVITY, 1.0);
        let outgoing = |body: &mut Self, surface: f64| {
            if air.total() <= 0.0 {
                return e * STEFAN_BOLTZMANN * surface.powi(4);
            }
            let gases = if body.wet() {
                with_vapour(air, surface, body.water_column())
            } else {
                *air
            };
            let i = body.inputs;
            e * outgoing_longwave(
                &gases.partial_pressures(),
                i.longwave_ozone(),
                Kelvin(surface),
                skin(light),
                i.gravity,
                profile,
                body.upper.as_ref(),
                &mut body.columns,
            )
            .0
        };
        let h = SLOPE_STEP.0;
        let slope = (outgoing(self, t.0 + h) - outgoing(self, t.0 - h)) / (2.0 * h);
        let found = Linear {
            slope,
            free: 1.0 - free.get(),
            ice: 1.0 - ice.get(),
        };
        self.linear.insert(key, found);
        found
    }

    /// The emissivity of its surface at `t` under `air`
    /// ([`frost_emissivity`] of its frost there).
    pub(crate) fn emissivity_at(&mut self, t: Kelvin, air: &Weights) -> Fraction {
        frost_emissivity(&self.frost(t, air))
    }

    /// The moist plateau its runaway albedo binds at its stars' limit
    /// (legacy `Body::plateau`, l.1672): for a body in a water runaway
    /// that keeps water, its own steam column's (the moist plateau of its
    /// dry air with its water and its infrared ozone, on its gravity and
    /// the saturated column, started from Earth's) where it exceeds
    /// Earth's air's under the same ozone
    /// ([`earth_moist_plateau_under`]); the own plateau is solved
    /// against that floor by [`moist_plateau_above`], which skips its
    /// later steps when its first lands under it (#806); Earth's air's, ozone-free
    /// ([`EARTH_MOIST_PLATEAU`]), otherwise, where no runaway reads it.
    /// Found once. Both sides hold the body's ozone, so the floor keeps
    /// standing for what Earth's air would send out in its place (a
    /// thick air has no plateau of its own) without handing back the
    /// light its ozone holds in (#761, `docs/science/ozone.md`, "Ozone
    /// on the moist plateau").
    pub(crate) fn plateau(&mut self) -> WattPerSquareMetre {
        if let Some(p) = self.plateau {
            return p;
        }
        let i = self.inputs;
        let p = if i.runaway && i.sea.water().0 > 0.0 {
            let ozone = i.longwave_ozone();
            let earth = earth_moist_plateau_under(ozone, &mut self.columns);
            let dry = Weights { h2o: 0.0, ..i.air };
            let water = self.water_column();
            moist_plateau_above(
                &dry.partial_pressures(),
                ozone,
                water,
                i.gravity,
                Profile::SATURATED,
                &PLATEAU_SURFACES,
                earth,
                &mut self.columns,
            )
        } else {
            EARTH_MOIST_PLATEAU
        };
        self.plateau = Some(p);
        p
    }

    /// The Bond albedo it absorbs its light under, given its `derived`
    /// one (legacy `runaway_albedo_under`): for a body in a water runaway
    /// that keeps water, the blend from `derived` to the runaway albedo
    /// `A_rg` ([`runaway_albedo`] of each star on its [`plateau`],
    /// weighted by the stars' flux) by the [`steam_share`] of its air's
    /// vapour; `derived` otherwise.
    ///
    /// # Errors
    ///
    /// [`InteriorError::ClimateOutOfRange`] with `quantity` `plateau` when
    /// its moist plateau is not finite (#1247).
    ///
    /// [`plateau`]: ClimateBody::plateau
    pub(crate) fn runaway_albedo(&mut self, derived: Fraction) -> Result<Fraction, InteriorError> {
        let i = self.inputs;
        let share = steam_share(Bar(i.air.h2o)).get();
        if !(i.runaway && i.sea.water().0 > 0.0) || share <= 0.0 {
            return Ok(derived);
        }
        let plateau = self.plateau();
        finite("plateau", plateau.0)?;
        let weights = self.weights();
        let moist: f64 = self
            .inputs
            .sources
            .iter()
            .zip(weights)
            .map(|(s, w)| w * runaway_albedo(s.effective_temperature, plateau).get())
            .sum();
        let a = derived.get() + (moist - derived.get()) * share;
        Ok(Fraction::clamped(a).expect("a blend of fractions is a fraction"))
    }

    /// The CO₂ of its maximum greenhouse under `air`
    /// ([`maximum_greenhouse`]): the one searched once on its inventory
    /// air and kept, whatever `air` (#593 lever 2). When the numerics say
    /// `greenhouse_once` is off, an `air` other than the inventory (the
    /// air a colder surface leaves once its nitrogen and methane
    /// condense) is searched again at each call, as legacy rebuilt the
    /// body on the condensed air (`climate.rs` l.1975-1983).
    pub(crate) fn greenhouse_co2(&mut self, air: &Weights) -> Bar {
        let inventory = self.inputs.air;
        if !self.numerics.greenhouse_once && *air != inventory {
            return maximum_greenhouse(self, air);
        }
        if let Some(co2) = self.greenhouse {
            return co2;
        }
        let co2 = maximum_greenhouse(self, &inventory);
        self.greenhouse = Some(co2);
        co2
    }
}

/// The annual insolation of a planet of `obliquity`: the one table of its
/// climate ([`ClimateBody::insolation`]) and of its seasonal profile.
pub(crate) fn annual_insolation(obliquity: Radian) -> AnnualInsolation {
    AnnualInsolation::new(annual_tilt(obliquity))
}

/// `x` as a fraction, held within 0 to 1.
fn fraction(x: f64) -> Fraction {
    Fraction::clamped(x).expect("a finite value held within 0 to 1 is a fraction")
}

/// The tilt the annual insolation reads of an `obliquity` from 0 to π:
/// `β` and `π − β` light every latitude alike over a year (the
/// declination only changes sign, and the annual mean takes both;
/// `Definition:`), so a retrograde spin folds back into `[0, π/2]`.
pub(crate) fn annual_tilt(obliquity: Radian) -> Radian {
    let beta = obliquity.0.rem_euclid(std::f64::consts::TAU);
    let beta = if beta > std::f64::consts::PI {
        std::f64::consts::TAU - beta
    } else {
        beta
    };
    Radian(beta.min(std::f64::consts::PI - beta))
}

/// The root search of an ice threshold `turning` ([`ClimateBody::threshold`])
/// on its `gap`, K: the bracket from [`ICE_LINE_TEMPERATURE`], then
/// regula falsi to `tolerance`, K, each with at most `cap` probes, stopped
/// once the bracket's upper end is at or under `ceiling`, K. A search
/// that brackets no sign change returns its last finite probe, not
/// settled: a threshold is only a start point (the plan of #796).
///
/// # Errors
///
/// [`InteriorError::ThresholdUnbracketed`] when the gap at the ice line,
/// its first probe, is not finite: no probe holds a start.
pub(super) fn threshold_root(
    mut gap: impl FnMut(f64) -> f64,
    turning: Turning,
    tolerance: f64,
    cap: usize,
    ceiling: f64,
) -> Result<(Kelvin, bool), InteriorError> {
    let first = ICE_LINE_TEMPERATURE.0;
    let start = Point {
        x: first,
        f: gap(first),
    };
    if start.f == 0.0 {
        return Ok((ICE_LINE_TEMPERATURE, true));
    }
    if !start.f.is_finite() {
        return Err(InteriorError::ThresholdUnbracketed {
            turning: turning.code(),
        });
    }
    // The way the end points: −gap, the plain fixed point's step.
    let step = -start.f;
    let mut last = start;
    let mut other = None;
    for k in 0..cap {
        let reach = first + step * f64::from(1u32 << k.min(MOST_DOUBLINGS));
        let x = if reach > 0.0 { reach } else { 0.5 * last.x };
        let here = Point { x, f: gap(x) };
        if !here.f.is_finite() {
            break;
        }
        if (here.f < 0.0) != (start.f < 0.0) {
            other = Some(here);
            break;
        }
        last = here;
    }
    // No sign change: a threshold is only a start point (the plan of
    // #796), so the last finite probe stands for it, not settled.
    let Some(other) = other else {
        return Ok((Kelvin(last.x), false));
    };
    // The bracket's ends, ordered, with the gap's sign set so that it
    // is negative at the lower end, as `regula_falsi` takes it.
    let (low, high) = if last.x < other.x {
        (last, other)
    } else {
        (other, last)
    };
    let sign = if low.f < 0.0 { 1.0 } else { -1.0 };
    let signed = |p: Point| Point {
        x: p.x,
        f: sign * p.f,
    };
    let root = regula_falsi_over(
        |x| sign * gap(x),
        signed(low),
        signed(high),
        tolerance,
        cap,
        ceiling,
    );
    Ok((Kelvin(root.x), root.iterations < cap))
}
