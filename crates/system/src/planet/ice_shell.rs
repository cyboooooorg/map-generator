//! The ice shell of a frozen body over its water layer, and the ocean
//! left beneath it ([`ice_shell`]), ported from
//! `legacy-final:crates/mapgen/src/planet/ice_shell.rs` (its solver): the
//! shell conducts the internal heat out, thinner where the tides heat it
//! most; a shell thick enough convects under a stagnant lid, and when
//! convection carries out more heat than comes in, the ocean freezes until
//! the ammonia it concentrates stops it, or entirely. The shell's base
//! melts colder under its pressure and the ammonia of the ocean; the water
//! below it stays liquid down to where the pressure turns it to
//! high-pressure ice. The laws are `science::ice`'s; the values that tune
//! the solver are here (#914).

use std::f64::consts::PI;

use super::codes;
use super::interior::{Interior, Water, layer_phase};
use science::constants::{GRAVITATIONAL_CONSTANT, ZERO_CELSIUS};
use science::eos::water_on_melting_curve;
use science::ice::{
    NH3_EUTECTIC, base_temperature, conductive_shell, convective_flux, convects, ice_density,
    lid_base_temperature, tidal_pattern,
};
use science::units::{
    Degree, Fraction, Kelvin, Kilogram, KilogramPerCubicMetre, Metre, Pascal, WattPerSquareMetre,
};
use science::water::{IH_III_LIQUID_PRESSURE, III_V_LIQUID_PRESSURE};
use timeline::{
    Code, ContractError, Heat, IceShell, Layer, LayerPhase, LiquidKind, Material, MatterState,
    Trace, Traced,
};

/// Calibration: the central pressure under which a body keeps an
/// unconsolidated, porous core, 300 MPa. It separates Enceladus (centre
/// 33 to 38 MPa) from Callisto and Titan (3.7 to 4.8 GPa), Europa and
/// Ganymede; no published pore-closure pressure was found (Choblet et al.
/// 2017; Roberts 2015; Kisvárdai et al. 2023, arXiv:2308.06006, uses
/// 40 MPa and 16 % porosity at Enceladus's centre).
pub(super) const UNCONSOLIDATED_CORE_PA: Pascal = Pascal(300e6);

/// Definition: no ammonia in the ocean.
const NO_AMMONIA: Fraction = match Fraction::new(0.0) {
    Some(f) => f,
    None => panic!("0 is a fraction"),
};

/// Calibration: the share of the tidal heat of an unconsolidated core
/// that its hydrothermal plumes carry to the polar caps
/// ([`PLUME_CAP_DEG`]), the rest reaching the shell evenly (Choblet et
/// al. 2017, doi:10.1038/s41550-017-0289-8: hot spots of 1 to 5 GW,
/// chiefly at the poles), 0.14. Calibrated on Enceladus, Čadek et al.
/// 2016, doi:10.1002/2016GL068634, 18 to 22 km mean, under 5 km at the
/// south pole (abstract).
const PLUME_SHARE: f64 = 0.14;

/// Calibration: the angular radius of the polar caps over which the
/// plumes of an unconsolidated core rise, 16°: about the size of
/// Enceladus's tiger-stripe region (Porco et al. 2006,
/// doi:10.1126/science.1123013). Calibrated on Enceladus, Čadek et al.
/// 2016, doi:10.1002/2016GL068634, 18 to 22 km mean, under 5 km at the
/// south pole (abstract).
const PLUME_CAP_DEG: f64 = 16.0;

/// Source: the density of the ocean, liquid water near 0 °C, IAPWS-95
/// (999.84 kg/m³ at 273.15 K and 0.1 MPa, rounded). Compression and
/// dissolved salts would raise it by a few percent (Čadek et al. 2016
/// take at least 1030 kg/m³ for Enceladus).
pub(super) const OCEAN_DENSITY: KilogramPerCubicMetre = KilogramPerCubicMetre(1000.0);

/// Calibration: the grain size of the shell's ice, 30 mm, within the 30
/// to 80 mm to which dynamic recrystallisation brings the grains of a
/// convecting ice shell (Barr & McKinnon 2007, doi:10.1029/2006JE002781,
/// abstract) for pure ice; impurities may keep them at 1 to 5 mm (the
/// same abstract). The viscosity goes as its square, yet at 1 or 3 mm no
/// asked moon's shell changes (#535): the ice at the base of the thick
/// shells, cold over their concentrated ammonia, is too stiff to convect,
/// and the thin shells stay under their onset.
pub(super) const GRAIN_SIZE_M: Metre = Metre(0.03);

/// Definition: a numerical resolution, the latitude bands, from the
/// equator to a pole at equal area, over which the mean shell is
/// averaged, 32 (legacy's): fine enough for the smooth tidal pattern.
const BANDS: usize = 32;

/// Definition: a numerical resolution, the depth step of the hydrostatic
/// integrations of the water layer, 100 m (legacy's): small against any
/// shell or ocean.
const DEPTH_STEP_M: f64 = 100.0;

/// Calibration: the hydrostatic pressure, Pa, at the base of an ice shell
/// above which fractures no longer crack it through to the ocean, 2.6 MPa.
/// Rudolph & Manga 2009 (doi:10.1016/j.icarus.2008.10.010) model cracks
/// opened by 1 to 3 MPa of tension against the overburden that closes
/// them, and find that they cross Europa's shell only when it is under
/// about 2.5 km, and Enceladus's when it is under about 25 km. The
/// overburden `ρ g h` of both limits is about the same, 3.0 MPa for
/// Europa (2.5 km under 1.31 m/s²) and 2.6 MPa for Enceladus (25 km under
/// 0.113 m/s²): calibration on those two limits, the lower of them. The
/// tension itself, from the ocean's pressurisation as it freezes (Manga &
/// Wang 2007, doi:10.1029/2007GL029297) or the tides, is not computed.
const CRACK_OVERBURDEN_PA: f64 = 2.6e6;

/// Definition: the widest the cracked cap gets round each pole, 30° of
/// colatitude (legacy's): the fractures stay in the polar region the
/// tides thin most, and the gnomonic plane they are laid out in stretches
/// them 1.15 times at most, at its edge. It bounds the cap of a body
/// whose shell cracks through everywhere (a drawn moon hot enough that
/// its shell is under a kilometre); an asked Enceladus's cap is 16°.
const MAX_REGION_DEG: f64 = 30.0;

/// Definition: a numerical resolution, the step, degrees of colatitude,
/// of the search for the cracked cap's edge, 0.1° (legacy's).
const REGION_STEP_DEG: f64 = 0.1;

/// How the tidal heat reaches an ice shell over an ocean, by latitude.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum TidalHeating {
    /// Dissipated in the shell, in the thin-shell pattern of
    /// [`tidal_pattern`].
    Shell,
    /// Dissipated in an unconsolidated core and carried up by its
    /// hydrothermal plumes ([`core_plume_pattern`]).
    CorePlumes,
}

impl TidalHeating {
    /// The tidal heating of a body of `interior`: [`Self::CorePlumes`]
    /// when its centre is under [`UNCONSOLIDATED_CORE_PA`].
    pub(super) fn of(interior: &Interior) -> Self {
        if *interior.central_pressure.value() < UNCONSOLIDATED_CORE_PA {
            Self::CorePlumes
        } else {
            Self::Shell
        }
    }

    /// The tidal heat, relative to its mean, as `(area share, factor)`
    /// pairs over the surface (shares summing to 1, factors averaging to
    /// 1), and its factor at the poles.
    pub(super) fn pattern(self) -> (Vec<(f64, f64)>, f64) {
        match self {
            Self::Shell => {
                let bands = (0..BANDS)
                    .map(|i| {
                        let mu = (i as f64 + 0.5) / BANDS as f64;
                        (1.0 / BANDS as f64, tidal_pattern(mu))
                    })
                    .collect();
                (bands, tidal_pattern(1.0))
            }
            Self::CorePlumes => {
                let (cap, inside, outside) = core_plume_pattern();
                (vec![(cap, inside), (1.0 - cap, outside)], inside)
            }
        }
    }

    /// The tidal heat at colatitude `colat_deg`, relative to its mean: the
    /// factor of [`Self::pattern`] there.
    pub(super) fn factor_at(self, colat_deg: f64) -> f64 {
        match self {
            Self::Shell => tidal_pattern(colat_deg.to_radians().cos()),
            Self::CorePlumes => {
                let (_, inside, outside) = core_plume_pattern();
                if colat_deg <= PLUME_CAP_DEG {
                    inside
                } else {
                    outside
                }
            }
        }
    }
}

/// The tidal heat of an unconsolidated core reaching the base of the ice
/// shell: Choblet et al. 2017 (doi:10.1038/s41550-017-0289-8) find that
/// the tides of Enceladus's porous core heat the water flowing through it
/// most at the poles, where it rises in hot plumes and thins the ice
/// above. [`PLUME_SHARE`] of it goes into polar caps of
/// [`PLUME_CAP_DEG`], the rest evenly. Returns the caps' share of the
/// surface and the heat factor inside and outside them (averaging to 1).
fn core_plume_pattern() -> (f64, f64, f64) {
    let cap = 1.0 - PLUME_CAP_DEG.to_radians().cos();
    let outside = 1.0 - PLUME_SHARE;
    (cap, outside + PLUME_SHARE / cap, outside)
}

/// The water layer of a body, seen as one (the equation of state's
/// several water shells merged), and what its shell is solved from. SI
/// units throughout.
#[derive(Clone, Copy, Debug)]
pub(super) struct WaterLayer {
    /// Its outer radius, the body's surface, m.
    pub radius: f64,
    /// Its inner radius, the top of the rock, m.
    pub inner: f64,
    /// Its mass, kg.
    mass: f64,
    /// The mass under it, kg.
    below: f64,
    /// Ammonia per kilogram of its ice.
    nh3: f64,
}

/// The condensed water layer of `interior` (its water and ice shells,
/// outermost), its ice carrying `nh3` of ammonia; `None` for a body whose
/// water is not a layer (kept in the mantle, beyond the water laws, or
/// steam).
pub(super) fn water_layer(interior: &Interior, nh3: Fraction) -> Option<WaterLayer> {
    if !matches!(interior.water, Water::Layer { .. }) {
        return None;
    }
    let is_water = |material: &Material| matches!(material, Material::Water | Material::Ice);
    let index = interior
        .shells
        .iter()
        .position(|s| is_water(s.material.value()))?;
    let mass_of = |shells: &[super::interior::ShellRecord]| -> f64 {
        shells.iter().map(|s| s.mass.value().0).sum()
    };
    Some(WaterLayer {
        radius: interior.shells.last()?.outer_radius.value().0,
        inner: index
            .checked_sub(1)
            .map_or(0.0, |i| interior.shells[i].outer_radius.value().0),
        mass: mass_of(&interior.shells[index..]),
        below: mass_of(&interior.shells[..index]),
        nh3: nh3.get(),
    })
}

impl WaterLayer {
    /// Its thickness, m.
    fn thickness(&self) -> f64 {
        self.radius - self.inner
    }

    /// Gravity at radius `r` in the layer, m/s²: `G M(<r) / r²`, the
    /// layer's mass spread evenly through its volume.
    fn gravity(&self, r: f64) -> f64 {
        let share = (r.powi(3) - self.inner.powi(3)) / (self.radius.powi(3) - self.inner.powi(3));
        GRAVITATIONAL_CONSTANT * (self.below + self.mass * share) / (r * r)
    }

    /// Depth, m, under the surface at which the hydrostatic pressure
    /// reaches [`III_V_LIQUID_PRESSURE`], with the shell's ice
    /// ([`ice_density`]) down to `shell` and [`OCEAN_DENSITY`] below;
    /// `None` when it is not reached above the layer's floor.
    pub(super) fn ocean_floor(&self, shell: f64) -> Option<f64> {
        self.depth_at(III_V_LIQUID_PRESSURE, shell)
    }

    /// Depth, m, under the surface at which the hydrostatic pressure
    /// reaches `target`, with the shell's ice down to `shell` and
    /// [`OCEAN_DENSITY`] below; `None` when it is not reached above the
    /// layer's floor.
    fn depth_at(&self, target: Pascal, shell: f64) -> Option<f64> {
        let base = self.thickness();
        let mut pressure = 0.0;
        let mut depth = 0.0;
        while depth < base {
            let step = DEPTH_STEP_M.min(base - depth);
            let mid = depth + step / 2.0;
            let density = if mid < shell {
                ice_density().0
            } else {
                OCEAN_DENSITY.0
            };
            let next = pressure + density * self.gravity(self.radius - mid) * step;
            if next >= target.0 {
                return Some(depth + step * (target.0 - pressure) / (next - pressure));
            }
            pressure = next;
            depth += step;
        }
        None
    }

    /// Depth, m, of the ocean's floor under a shell `shell` thick.
    fn floor(&self, shell: f64) -> f64 {
        self.ocean_floor(shell).unwrap_or(self.thickness())
    }

    /// Thickness, m, of the ocean under a shell `shell` thick, never
    /// negative.
    fn ocean(&self, shell: f64) -> f64 {
        (self.floor(shell) - shell).max(0.0)
    }

    /// Ammonia mass fraction of the ocean under a shell `shell` thick:
    /// the ice excludes ammonia as it freezes, so all of the layer's
    /// ammonia is in the liquid left (Grasset & Sotin 1996,
    /// doi:10.1006/icar.1996.0144, for Titan's ocean, not checked), up to
    /// the eutectic; the eutectic when no ocean is left, 0 without
    /// ammonia.
    fn ocean_nh3(&self, shell: f64) -> Fraction {
        if self.nh3 <= 0.0 {
            return NO_AMMONIA;
        }
        let top = self.radius - shell;
        let bottom = self.radius - self.floor(shell);
        if top <= bottom {
            return NH3_EUTECTIC;
        }
        let ocean = OCEAN_DENSITY.0 * 4.0 / 3.0 * PI * (top.powi(3) - bottom.powi(3));
        Fraction::new((self.nh3 * self.mass / ocean).min(NH3_EUTECTIC.get()))
            .unwrap_or(NH3_EUTECTIC)
    }

    /// Pressure at the base of a shell `shell` thick: the weight of its
    /// ice under the gravity of the layers below and of the water.
    fn base_pressure(&self, shell: f64) -> Pascal {
        let depth = shell.clamp(0.0, self.thickness());
        let steps = (depth / DEPTH_STEP_M).ceil().max(1.0);
        let dz = depth / steps;
        Pascal(
            (0..steps as usize)
                .map(|i| {
                    let r = self.radius - (i as f64 + 0.5) * dz;
                    ice_density().0 * self.gravity(r) * dz
                })
                .sum(),
        )
    }

    /// Temperature at the base of a shell `shell` thick: the melting
    /// point of ice at its pressure lowered by the ammonia of the ocean
    /// beneath ([`base_temperature`]).
    fn base(&self, shell: f64) -> Kelvin {
        base_temperature(self.base_pressure(shell), self.ocean_nh3(shell))
    }
}

/// Whether a surface at `surface`, under the climate's `liquid`, is
/// frozen water: below 0 °C, and no liquid water on it, as
/// `classify::ice_crust` reads them.
pub(crate) fn frozen(surface: Kelvin, liquid: Option<LiquidKind>) -> bool {
    surface.0 < ZERO_CELSIUS && liquid != Some(LiquidKind::Water)
}

/// Whether a shell vents: it conducts (a convecting shell is not thinned
/// at the poles), holds an ocean to vent (`ocean` m), the tides thin its
/// poles (`tidal` W) and its pole `cracks` through.
pub(super) fn can_vent(convecting: bool, ocean: f64, tidal: f64, cracks: bool) -> bool {
    !convecting && ocean > 0.0 && tidal > 0.0 && cracks
}

/// The ice shell of a body of `interior`, making `heat`, under a frozen
/// surface at `surface`, its ice carrying `nh3_per_ice` kg of ammonia
/// per kg; `None` without a condensed water layer, or where the layer's
/// base is no warmer than the surface (a frozen ammonia water world, no
/// shell to publish). The caller decides whether the surface is frozen.
///
/// - **Conduction.** The shell is in equilibrium with all of the
///   internal heat, from below and from the tides alike: latitude by
///   latitude, a conductive shell in a sphere ([`conductive_shell`])
///   carries out the radiogenic and secular flux, spread evenly, plus the
///   tidal flux in the pattern of where it is made ([`TidalHeating`]).
///   The pattern matters only as far as the tides make the heat; without
///   an ocean the heat is spread evenly. `thickness` is the mean over the
///   surface, `polar_thickness` the shell at the poles.
/// - **Melting point.** The shell's base is at the melting point of ice
///   at its pressure, lowered by the ammonia of the ocean, which
///   concentrates as it freezes: a thicker shell has a deeper base and
///   leaves a smaller, richer ocean, both colder, which thins it, so
///   shell and ocean are solved together by bisection.
/// - **Convection.** A shell that reaches the onset of stagnant-lid
///   convection ([`convects`]) carries [`convective_flux`] up into its
///   lid whatever its thickness. If that is more than the internal heat
///   supplies, the ocean freezes: down to where its deeper base and its
///   concentrated ammonia make the base cold enough that convection
///   carries just the heat supplied, or entirely, the shell then reaching
///   the ocean's floor. The lid conducts the heat from the surface down
///   to [`lid_base_temperature`]. A convecting shell is not thinned at
///   the poles.
///
/// - **Vents.** The shell cracks through to the ocean, and vents as
///   Enceladus's geysers, where it lies over an ocean, does not convect,
///   is thinned at the poles by the tides (any tidal heat) and is thin
///   enough there that its overburden `ρ g h`, with [`ice_density`] and
///   the surface gravity, is at most [`CRACK_OVERBURDEN_PA`] (Rudolph &
///   Manga 2009). `vent_cap` is then the cap round each pole where the
///   shell of its colatitude still cracks, by [`REGION_STEP_DEG`] up to
///   [`MAX_REGION_DEG`].
///
/// - **No shell.** Where the base is no warmer than the surface the
///   excess is never positive and no ice holds: `None`, not a sliver
///   (the #537 tier-3 census had 2 ammonia water worlds with a shell of
///   about 1e-9 m, the layer over 2^50).
///
/// The ocean reaches down to the floor of the water layer or to the
/// depth at which the pressure reaches [`III_V_LIQUID_PRESSURE`]
/// ([`WaterLayer::ocean_floor`]), whichever is shallower; a shell
/// reaching it stops there and leaves no ocean.
///
/// Left out: salts in the liquidus; the surface temperature's fall
/// towards the poles; the lateral flow of the ice that evens out the
/// shell, and the concentration of a shell's dissipation where it is
/// thinner (Beuthe 2019), which work against each other.
pub(crate) fn ice_shell(
    interior: &Interior,
    heat: &Heat,
    surface: Kelvin,
    nh3_per_ice: Fraction,
) -> Option<IceShell> {
    frozen_shell(interior, heat, surface, nh3_per_ice, GRAIN_SIZE_M)
}

/// [`ice_shell`] with ice of grains of size `grain`.
pub(super) fn frozen_shell(
    interior: &Interior,
    heat: &Heat,
    surface: Kelvin,
    nh3_per_ice: Fraction,
    grain: Metre,
) -> Option<IceShell> {
    let water = water_layer(interior, nh3_per_ice)?;
    let layer = water.thickness();
    let radius = Metre(water.radius);
    let gravity = *interior.bulk.surface_gravity.value();
    let total = heat.total().0;
    let flux = total / (4.0 * PI * radius.0 * radius.0);
    let tidal = flux * heat.tidal.value().0 / total.max(f64::MIN_POSITIVE);
    let even = flux - tidal;
    let heating = TidalHeating::of(interior);
    let (pattern, polar_factor) = heating.pattern();
    let column = |base: Kelvin, factor: f64| {
        conductive_shell(
            radius,
            base,
            surface,
            WattPerSquareMetre(even + tidal * factor),
        )
        .0
    };
    // The mean shell over the surface for a base at `base`: thinned at
    // the poles over an ocean, even without.
    let mean_shell = |base: Kelvin, ocean: bool| {
        let shell = if ocean {
            pattern
                .iter()
                .map(|&(share, factor)| share * column(base, factor))
                .sum::<f64>()
        } else {
            conductive_shell(radius, base, surface, WattPerSquareMetre(flux)).0
        };
        shell.min(layer)
    };
    // The shell its own base sustains: the excess falls as the shell
    // thickens, so its root is found by bisection, from the side where it
    // is not positive (a shell that would fill the layer fills it, with
    // no sliver of ocean left).
    let excess = |shell: f64| mean_shell(water.base(shell), water.ocean(shell) > 0.0) - shell;
    let (mut lo, mut hi) = (0.0, layer);
    for _ in 0..50 {
        let mid = 0.5 * (lo + hi);
        if excess(mid) > 0.0 {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    if lo == 0.0 {
        return None;
    }
    // Departure from legacy, which stopped only a convecting shell there:
    // no shell, conducting or not, goes below the ocean's floor (#537).
    let mut shell = hi.min(water.floor(layer));
    let convecting = convects(Metre(shell), water.base(shell), surface, gravity, grain);
    let sheds = |shell: f64| convective_flux(water.base(shell), gravity, grain).0 > flux;
    if convecting && sheds(shell) {
        // Convection carries out more than comes in: the ocean freezes
        // until its base, deeper and richer in ammonia, is cold enough
        // that convection carries just the supply, or entirely.
        let floor = water.floor(layer);
        if sheds(floor) {
            shell = floor;
        } else {
            let (mut thin, mut thick) = (shell, floor);
            for _ in 0..50 {
                let mid = 0.5 * (thin + thick);
                if sheds(mid) {
                    thin = mid;
                } else {
                    thick = mid;
                }
            }
            shell = thick;
        }
    }
    let base = water.base(shell);
    let ocean = water.ocean(shell);
    let lid = if convecting {
        conductive_shell(
            radius,
            lid_base_temperature(base),
            surface,
            WattPerSquareMetre(flux),
        )
        .0
        .min(shell)
    } else {
        shell
    };
    let polar = if !convecting && ocean > 0.0 {
        column(base, polar_factor).min(shell)
    } else {
        shell
    };
    let cracks = |thickness: f64| ice_density().0 * gravity.0 * thickness <= CRACK_OVERBURDEN_PA;
    // The tides put more than the mean at the poles in both patterns, so
    // `tidal > 0` says the poles are thinned, as legacy's `polar < mean`
    // did, without tipping on the bisection's rounding when there are none.
    let vent_cap = can_vent(convecting, ocean, tidal, cracks(polar)).then(|| {
        let steps = (MAX_REGION_DEG / REGION_STEP_DEG).round() as u32;
        let cracked = (1..=steps)
            .take_while(|&i| {
                let colat = f64::from(i) * REGION_STEP_DEG;
                cracks(column(base, heating.factor_at(colat)).min(shell))
            })
            .count();
        // The pole itself cracks: the cap is at least one step wide.
        Degree(cracked.max(1) as f64 * REGION_STEP_DEG)
    });
    Some(IceShell {
        thickness: Metre(shell),
        polar_thickness: Metre(polar),
        lid: Metre(lid),
        ocean: Metre(ocean),
        convecting,
        base_temperature: base,
        vent_cap,
    })
}

/// The pressure at radius `r`, linear in radius between the samples round
/// it.
pub(super) fn pressure_at(interior: &Interior, r: f64) -> Pascal {
    interior
        .structure
        .samples
        .windows(2)
        .find(|w| w[1].radius.0 >= r)
        .map_or(Pascal(0.0), |w| {
            let share = (r - w[0].radius.0) / (w[1].radius.0 - w[0].radius.0);
            Pascal(w[0].pressure.0 + share * (w[1].pressure.0 - w[0].pressure.0))
        })
}

/// The radius where the pressure is `p`: the inverse of [`pressure_at`]
/// (pressure falls outwards), `None` outside the samples.
fn radius_at(interior: &Interior, p: Pascal) -> Option<f64> {
    interior
        .structure
        .samples
        .windows(2)
        .find(|w| w[0].pressure.0 >= p.0 && p.0 > w[1].pressure.0)
        .map(|w| {
            let share = (p.0 - w[0].pressure.0) / (w[1].pressure.0 - w[0].pressure.0);
            w[0].radius.0 + share * (w[1].radius.0 - w[0].radius.0)
        })
}

/// A region of the cut water layer: its outer and inner radii, m, and
/// what it is.
type Region = (f64, f64, Material, MatterState, LayerPhase);

/// The published `layers` of `interior` with its water cut under
/// `shell` (C-IS2 of #537): from the surface to the shell's base, ice Ih,
/// then ice III below the depth where the shell's own weight reaches
/// [`IH_III_LIQUID_PRESSURE`], never below the depth of
/// [`III_V_LIQUID_PRESSURE`]; the ocean, liquid water, from the base to
/// its floor; below it, the equation of state's shells (cut at the
/// floor), a liquid one relabelled the ice of the melting curve, cut where
/// its pressure crosses a triple point with the liquid (an isotherm's
/// liquid reaches down to ice VI, #1377). Each piece of a shell keeps its density, its mass the
/// share of its volume: the structure stays integrated as the equation
/// of state built it, the ocean labelled, not integrated again with
/// liquid water's density (#534, #772). The cut never goes under the
/// water layer's floor; `layers` come back as they are without a water
/// layer. Every new node derives from the shell and the layers it cuts.
///
/// # Errors
///
/// The errors of the trace.
pub(super) fn cut_water(
    layers: Vec<Layer>,
    shell: &Traced<IceShell>,
    interior: &Interior,
    trace: &mut Trace,
) -> Result<Vec<Layer>, ContractError> {
    let is_water = |l: &Layer| matches!(l.material.value(), Material::Water | Material::Ice);
    let (Some(water), Some(index)) = (
        water_layer(interior, NO_AMMONIA),
        layers.iter().position(is_water),
    ) else {
        return Ok(layers);
    };
    let radius = |l: &Layer| l.outer_radius.value().0;
    let inner = index.checked_sub(1).map_or(0.0, |i| radius(&layers[i]));
    let top = layers.last().map_or(inner, radius);
    let IceShell {
        thickness, ocean, ..
    } = *shell.value();
    // The shell's ice stops where the pressure reaches ice V's; below,
    // the equation of state's ices stay.
    let ice_v = water
        .ocean_floor(thickness.0)
        .map_or(inner, |depth| top - depth);
    let base = (top - thickness.0).max(inner).max(ice_v);
    let floor = (base - ocean.0).max(inner);
    let ice_iii = water
        .depth_at(IH_III_LIQUID_PRESSURE, thickness.0)
        .map(|depth| top - depth)
        .filter(|&r| r > base);
    let ice = (Material::Ice, MatterState::Solid);
    let mut regions: Vec<Region> = Vec::new();
    if let Some(r) = ice_iii {
        regions.push((top, r, ice.0, ice.1, LayerPhase::IceIh));
        regions.push((r, base, ice.0, ice.1, LayerPhase::IceIii));
    } else {
        regions.push((top, base, ice.0, ice.1, LayerPhase::IceIh));
    }
    regions.push((
        base,
        floor,
        Material::Water,
        MatterState::Liquid,
        LayerPhase::LiquidWater,
    ));
    regions.retain(|&(outer, inner, ..)| outer > inner);

    // The water shells with their inner radii, innermost first.
    let shells: Vec<(f64, &Layer)> = layers[index..]
        .iter()
        .scan(inner, |below, l| {
            Some((std::mem::replace(below, radius(l)), l))
        })
        .collect();
    let volume = |outer: f64, inner: f64| outer.powi(3) - inner.powi(3);
    // The mass of the shells between `outer` and `inner`, and the
    // nodes of the shells it is cut from.
    let mass_in = |outer: f64, inner: f64| {
        let mut from = vec![shell.node()];
        let mut mass = 0.0;
        for &(r0, l) in &shells {
            let r1 = radius(l);
            let (hi, lo) = (r1.min(outer), r0.max(inner));
            if hi > lo {
                mass += l.mass.value().0 * volume(hi, lo) / volume(r1, r0);
                from.extend([l.outer_radius.node(), l.mass.node()]);
            }
        }
        (mass, from)
    };

    // Each part `frozen_parts` gives of a liquid shell of the isotherm
    // left under the ocean's floor is relabelled the ice of the melting
    // curve at the pressure of its middle.
    let melting = water_on_melting_curve();
    let frozen_below = |l: Layer, r0: f64, trace: &mut Trace| -> Result<Layer, ContractError> {
        if l.phase.map(|p| *p.value()) != Some(LayerPhase::LiquidWater) {
            return Ok(l);
        }
        let mid = 0.5 * (r0 + radius(&l));
        let pressure = pressure_at(interior, mid);
        let phase = layer_phase(melting.phase_at(pressure).name);
        let at = [
            shell.node(),
            interior.central_pressure.node(),
            l.outer_radius.node(),
        ];
        Ok(Layer {
            material: trace.record(Code::of(codes::LAYER_MATERIAL), Material::Ice, &at)?,
            state: trace.record(
                Code::of(codes::LAYER_STATE_BY_ICE_SHELL),
                MatterState::Solid,
                &at,
            )?,
            phase: Some(trace.record(Code::of(codes::LAYER_PHASE_BY_ICE_SHELL), phase, &at)?),
            ..l
        })
    };
    // The piece of `l` from `r0` to `top` (its outer radius, or the
    // ocean's floor that cuts it), a liquid one cut at the phase bounds
    // inside it, each part frozen as the ice of its own pressure.
    let frozen_parts =
        |l: &Layer, r0: f64, top: f64, trace: &mut Trace| -> Result<Vec<Layer>, ContractError> {
            let mut cuts: Vec<f64> = if l.phase.map(|p| *p.value()) == Some(LayerPhase::LiquidWater)
            {
                melting
                    .phases()
                    .iter()
                    .filter_map(|phase| radius_at(interior, phase.up_to))
                    .filter(|&r| r0 < r && r < top)
                    .collect()
            } else {
                Vec::new()
            };
            if cuts.is_empty() && top == radius(l) {
                return Ok(vec![frozen_below(l.clone(), r0, trace)?]);
            }
            let split = !cuts.is_empty();
            cuts.sort_by(f64::total_cmp);
            cuts.push(top);
            let mut parts = Vec::new();
            let mut lo = r0;
            for hi in cuts {
                let (mass, mut from) = mass_in(hi, lo);
                if split {
                    // The cut radii come from the structure's pressures.
                    from.push(interior.central_pressure.node());
                }
                let part = Layer {
                    outer_radius: trace.record(
                        Code::of(codes::LAYER_OUTER_RADIUS),
                        Metre(hi),
                        &from,
                    )?,
                    mass: trace.record(Code::of(codes::LAYER_MASS), Kilogram(mass), &from)?,
                    ..l.clone()
                };
                parts.push(frozen_below(part, lo, trace)?);
                lo = hi;
            }
            Ok(parts)
        };
    let mut out = layers[..index].to_vec();
    for &(r0, l) in &shells {
        let r1 = radius(l);
        if r1 <= floor {
            out.extend(frozen_parts(l, r0, r1, trace)?);
        } else if r0 < floor {
            // The shell the ocean's floor cuts: its lower piece.
            out.extend(frozen_parts(l, r0, floor, trace)?);
        }
    }
    for &(outer, inner, material, state, phase) in regions.iter().rev() {
        let (mass, from) = mass_in(outer, inner);
        let at = [shell.node()];
        out.push(Layer {
            outer_radius: trace.record(Code::of(codes::LAYER_OUTER_RADIUS), Metre(outer), &from)?,
            mass: trace.record(Code::of(codes::LAYER_MASS), Kilogram(mass), &from)?,
            material: trace.record(Code::of(codes::LAYER_MATERIAL), material, &at)?,
            state: trace.record(Code::of(codes::LAYER_STATE_BY_ICE_SHELL), state, &at)?,
            transport: None,
            phase: Some(trace.record(Code::of(codes::LAYER_PHASE_BY_ICE_SHELL), phase, &at)?),
        });
    }
    Ok(out)
}
