//! The system engine: computes a system from its birth to its horizon
//! (a hierarchical tree of orbits, stars with phases, global climate,
//! interiors, events) and publishes one timeline per body.
//!
//! Owns the request and archetype types (the inputs). Never depends on
//! the map generator.

mod archetype;
mod climate;
mod draw;
pub mod engine;
mod error;
mod families;
mod impact;
mod impacts;
mod inputs;
mod marks;
mod moons;
mod placement;
pub mod planet;
mod random;
mod resonance;
mod sources;
mod spin;
#[cfg(test)]
mod stand_in;
pub mod star;
mod terrain;

pub use archetype::{
    ArchetypeId, composition as archetype_composition, placement as archetype_placement,
};
pub use draw::{Drawn, draw_with};
pub use engine::{Generated, generate, generate_with, planet_at, star_at};
pub use error::SystemError;
pub use families::Family;
pub use inputs::{BodyRequest, INPUTS_SCHEMA, Inputs, Request, SystemRequest};
pub use marks::{KEYFRAME_THRESHOLDS, Thresholds, marked_dates};
pub use placement::{Classified, Classify, Formation, Placement, Trial, TrialOutcome};
pub use planet::KeptChain;
pub use terrain::TIDAL_EPISODE_AGE_SHARE;

use timeline::EngineVersion;

/// Definition: the version of the engines, a counter bumped whenever a
/// timeline or a world could change for the same inputs. A cache key,
/// never migrated.
///
/// 2: the system draw places planets (designations, body seeds, spins),
/// so the same `Inputs` give another system.
/// 3: a compact chain ends at 1071 d (#630), so compact systems lose
/// their far planets.
/// 4: the planet model classifies the draw (class, radius, density from the
/// chain), and spins are drawn from the trial seed.
/// 5: the draw classifies the eccentric trial it keeps, after a group
/// read of the circular one, and carries the planet chain to the model
/// (#771), so a spin reads the final radius of the eccentric trial.
/// 6: a planet's surface publishes its zonal and seasonal climate (the
/// ice edge and share, the land and sea temperature by band and month,
/// #796), the ice thresholds and the albedo's fixed point read the
/// energy balance's ice extent, the chain draws the rocky spin from the
/// formed body's radius, and a frozen sea keeps its ocean share (#794).
/// 7: the wet balance starts from the last root and the condense search
/// stops at the balance's 0.01 K tolerance (#793), which moves a settled
/// climate by up to that tolerance.
/// 8: each gas of the air takes its heat capacity at the temperature where
/// it is used, from the NIST-JANAF tables (#828): the column's adiabats at
/// each step, the energy balance at the global mean surface temperature.
/// (9 and 10 were reserved for #851 and #852, which landed after 11:
/// unused.)
/// 11: a planet's zonal climate publishes its water cycle, the
/// evaporation and P - E by band and month and the Hadley edge (#798).
/// 12: the shortwave lays ozone in every layer of its column and refits
/// the cloud albedo to 0.321 (#851); the albedo stays lit by diffuse
/// light, the column's new fluxes by a direct beam at cos θ = 2/3.
/// 13: a layer cut from an equation of state names its phase (#868):
/// the timelines gain a field and cause nodes, no drawn value changes.
/// 14: the table of stellar spectra carries the ultraviolet measured on
/// nearby dwarfs below 320 nm, and the measured Sun is TSIS-1 HSRS v2
/// (#877).
/// 15: a giant drawn in Jupiter masses turns into Earth masses with
/// science's ratio of the IAU mass parameters, 317.83, instead of 317.8
/// (#920): its mass moves by 0.01 %.
/// 16: the upper atmosphere's radiative-convective equilibrium runs over
/// the settled climate and the surface settles under it (#852).
/// 17: the clouds' infrared emissivity is refitted to 0.847 under the
/// settled upper atmosphere (#916).
/// 18: the zonal water cycle publishes its available energy, the
/// published rows of the surface layers' potential evaporation (#933).
/// 19: the water cycle's available energy loses the divergence of the
/// ocean's share of the transport inside the Hadley cell and is bounded
/// below at zero (#943), and `AVAILABLE_SHARE` is refit to 0.5015.
/// 20 was never used: #957 took 21 first and #937 22.
/// 21: a planet's surface publishes its terrain unit, what last renewed
/// it and its age (#957).
/// 22: the water cycle's evaporation is bounded by the bulk formula
/// (#937), and `AVAILABLE_SHARE` is refit to 0.579.
/// 23: the infrared lays an air's ozone on Earth's global-mean shape,
/// RFMIP's weighted sites, instead of the U.S. Standard's 45° N one, and
/// the clouds' infrared emissivity is refitted to 0.845 under it (#878).
/// 24: a planet's surface publishes its impact flux and crater size
/// against the Moon's (#958).
/// 25: the upper column's heating takes the shape of the sunlit
/// hemisphere's beams (four Gauss-Legendre cosines), scaled to the
/// diffuse light's total (#954).
/// 26: a terrain unit's age is drawn within its renewal's range from the
/// body's `planet/terrain` sub-seed (#982): a stagnant lid keeps 0.80 to
/// 0.95 of its planet's age, a liquid cycle 0.2 to 1 of its own in thick
/// air, sliding to the stagnant range at 0.01 bar, an episodic or
/// heat-pipe surface an age within Venus's or Io's range.
/// 27: the shortwave table reaches 0.6 µm on nine g-points and takes
/// O2, CH4 and ozone's lines and the O2 pairs (#955), `CLOUD_ALBEDO` is
/// refit to 0.323.
/// 28: an asked `mars-like` imposes Mars's composition, its core, bulk
/// water and no envelope (#985), instead of drawing it.
/// 29: Mars's core mass fraction is 0.21 (Khan et al. 2023), not 0.24
/// (#1008).
/// 30: an ice world and an ice lid need a 3 km global equivalent layer
/// of surface water instead of 0.01 Earth ocean, one test for both, and
/// an ice lid a surface under water's melting point (#1006).
/// 31 is unused (#989 moved to 33).
/// 32: a planet's water publishes whether liquid water can stand at its
/// surface, `planet.water.can-be-liquid`: its pressure is at or above
/// water's triple point (#1011).
/// 33 and 34 are unused (#989 moved to 38, #1018 to 37).
/// 35: an ice world, like the ice lid, needs no liquid water at the
/// surface and a surface under water's melting point (#1015); the class
/// reads the surface temperature.
/// 36: a CO₂ collapse solves its balances within 0.001 K
/// (`COLLAPSE_BALANCE_TOLERANCE`) instead of the solver's 0.01 K, so that
/// its root holds within the albedo's tolerance (#1023).
/// 37: the water's reach no longer thins the ice: its sheets lie at the
/// coldest end of the annual profile, pure, and the zonal climate
/// publishes their edge, `planet.surface.zonal.ice-sheet-edge`, beside
/// the profile's ice line (#1018).
/// 38: the shortwave's two-stream layers take PIFM's closure, and the
/// albedo and the upper column's heating are lit by the sunlit
/// hemisphere's four beams instead of diffuse light (#989, #727);
/// `CLOUD_ALBEDO` is refit to 0.325.
/// 39: an ice crust gives its surface an ice lid whatever the silicate
/// regime, plates, episodic or heat pipe included, after a liquid cycle
/// and before the regime's renewal (#560).
/// 40: unused (claimed by #695 before #1049 took 41).
/// 41: a mini-Neptune's radius takes its own cause code,
/// `planet.radius.with-envelope`, apart from the radius a stripped planet
/// keeps (#1049): no drawn value changes.
/// 42: an asked `ocean-world` and `super-earth` set no envelope and their
/// migration flag, an asked `super-earth` draws an M, K or G host, and an
/// asked `mercury-like` and `venus-like` take Mercury's and Venus's core
/// and stay dry (#695).
/// 43: an asked `earth-like`, `mars-like` and `ocean-world` set the
/// factors on their CO2, N2 and NH3 rules in place of the scatter, and
/// `earth-like` and `ocean-world` keep their temperate state (#695).
/// 44: an asked `earth-like` sets Earth's radiogenic abundance, 0 dex,
/// in place of the draw (#695).
/// 45: a giant keeps its structure when the escape brings it under
/// 20 M⊕, read in the giant tables instead of the mini-Neptune's, and a
/// giant puffier than 0.1 g/cm³ under at least 100 F⊕ once escaped runs
/// away to its core (Thorngren et al. 2023; #1045, study 62).
/// 46: an asked `mini-neptune` is drawn at 5 to 10 M⊕, under the line at
/// which an enveloped planet is an ice giant, instead of legacy's 5 to 12
/// (#1047).
/// 47: an asked `ocean-world` and `super-earth` draw their insolation
/// under the host's runaway greenhouse limit (`runaway_flux` at its
/// effective temperature, over the mean flux factor of their widest
/// eccentricity), so that a cool host no longer makes them a runaway
/// by the flux rule of `planet::water` (#1066); a light ocean world can
/// still boil through its own climate (`ocean-world` seed 13).
/// 48: an asked `mini-neptune` draws its envelope from 0.01 (Owen & Wu
/// 2017's smallest initial envelope) instead of Lammer et al. 2014's 8.7e-4,
/// so that it keeps one; an asked `hot-neptune` keeps an M to F host and an
/// eccentricity of at most 0.3 (#1100, study 63).
/// 49: an asked `super-earth` raises its band's low end to the flux at
/// its host's ice line ([`archetype::Band::Dry`]), so that a bright,
/// metal-poor host no longer puts it beyond the line, icy (#1065).
/// 50: a planet of 20 to 30 M⊕ is an ice giant (envelope 0.09 to 0.20,
/// radius from the Lopez & Fortney 2014 tables scaled by their Eq. 3
/// mass exponent) instead of a gas giant; gas giants start at 30 M⊕, the
/// system draw's edge (#1108, Wiki study 64).
/// 51: an asked `hot-neptune` spends a try that ends another class (an
/// envelope stripped by the escape), instead of being kept as a lava
/// world, a runaway greenhouse or a steam world ([`archetype`]'s kept
/// classes, #1111).
/// 52: an asked `lava-world`, `ocean-world`, `super-earth` (a super-Earth
/// or an ocean world) and `venus-like` (a runaway greenhouse) spend the
/// tries that end another class too (#1134).
/// 53: the energy-limited escape of an envelope and of a runaway's steam
/// is divided by the Roche-lobe factor of Erkaev et al. 2007, eq. 11; a
/// planet filling its Roche lobe loses it all (#497, Wiki study 69).
/// 54: every planet records whether it is a remnant core
/// (`planet.remnant-core`): formed a giant or an ice giant, the boil-off
/// and the escape left it without an envelope (#497, Wiki study 69 § 3).
/// 55: a giant the escape leaves richer in heavy elements than the
/// Fortney et al. 2007 tables hold at its mass is read at their largest
/// core there, its radius scaled by Baraffe, Chabrier & Barman 2008's
/// ratio between the two heavy fractions, instead of being refused; a
/// heavy fraction above 0.9 stays refused (#1166, Wiki study 73).
/// 56 and 57: never on `main`; the branches of #701 and #1079 took them
/// while open, and landed as 59 and 60.
/// 58: a drawn slot's classifier error spends the try only at the edge of
/// the planet model's domain (`science.giant.out-of-table`,
/// `science.envelope.out-of-table`, `system.interior.no-heavy-mass-range`,
/// `system.interior.no-envelope`), recorded as a `system.draw.failed-try`
/// node in `Drawn::failed_tries`; any other error fails the system, the
/// slope probe's too (#1101).
/// 59: an envelope round a host without a corona (above 7 200 K) loses
/// the energy-limited escape of its Balmer-continuum light, 912 to
/// 3646 Å, at the efficiency 4.4e-5 (#701, Wiki study 72); an asked
/// `hot-jupiter` spends the tries that end another class.
/// 60: an asked `earth-like`, `mars-like` or `venus-like` searches
/// backwards for the CO2 and N2 factors that give its present air
/// (Earth's N2, Mars's and Venus's pressure) and publishes each target's
/// outcome; `ocean-world`'s and `earth-like`'s CO2 factors are drawn
/// (#1079, Wiki study 74).
/// 61: the radiogenic abundance scales uranium and thorium only;
/// potassium-40, and so the Ar-40 of the air, stays at Earth's (#1092,
/// Wiki study 76).
/// 62: the draw's Roche floor of a gas giant reads it as it formed,
/// before the boil-off and the escape, twice that floor: a gas giant is
/// no longer drawn inside its own Roche limit and left there as a bare
/// core; any other body, ice giants included, keeps the floor of the
/// body kept (#1151, Wiki study 75).
/// 63: what a planet receives from all its stars is one cause node each,
/// recorded once per trial (`Trial::received`), citing every star's:
/// the bolometric flux, the equilibrium temperature
/// (`planet.equilibrium-temperature`) and the XUV and Balmer fluences
/// (`planet.xuv-fluence`, `planet.balmer-fluence`); the laws moved from
/// the timeline to `science::orbit`, the values unchanged (#1183).
/// 64: whether a climate is frozen over, taken once in the solve, is a
/// cause node (`planet.climate.frozen-over`, from the climate's inputs)
/// that the state and a frozen sea's ocean share cite (the share also
/// the runaway flag); the share is the sea share the climate's cover
/// read (`science::surface::Sea`), not computed again; the values
/// unchanged (#1193).
/// 65: Earth's reference dry air is the CIPM-2007 air (with its argon)
/// at the weight of Earth's dry air, not legacy's 0.78/0.21 bar: the
/// diffusion's reference and the moist plateau move, and the plateau
/// (289.7163 W/m²) and `AVAILABLE_SHARE` (0.578) are re-measured on it
/// (#1229, Wiki study 77).
/// 66: a planet whose seasonal profile has a band at or below 0 K has no
/// zonal climate (the linear balance out of its domain, #1145, Wiki
/// study 78); every other value unchanged.
/// 67: the CO2 the climate adds to the bare air's or takes from it is a
/// cause node of its own (`planet.climate.air.co2-change`), the settled
/// CO2's cause with the bare air's (#1265); every value unchanged.
/// 68: the step in which water, CO₂ or N₂ first saturates in the
/// climate's column is split at the root of the gas's excess on the
/// step's own path, not at the excess taken linear across the step: the
/// outgoing radiation no longer saws with the grid where a thick CO₂ air
/// condenses aloft; Earth's moist plateau (289.7181 W/m²) is re-measured
/// (#999, Wiki study 79).
/// 69: the primary star's tides brake every planet's spin from its birth
/// to the system's age (Barnes 2017's constant-phase-lag law, #604); a
/// despun rocky planet is drawn synchronous, 3:2 or 2:1 by its
/// eccentricity (calibrated on Makarov 2012 and Ribas et al. 2016), and
/// a synchronous one reads its climate locked, without a zonal profile; a
/// despun enveloped planet turns pseudo-synchronously (Leconte et al.
/// 2010). `Spin` publishes its state. Mini-Neptunes take the giants' spin
/// law and every enveloped planet stays below the Roche break-up (#478).
/// 71 (70 is held by another pull request): the nesting contract for
/// moons (#1296): a planet's orbit names its host, the star, and carries
/// an inclination, 0 for every planet (`system.draw.coplanar`, a
/// departure until mutual inclinations, #503); its state carries its
/// heliocentric year, its orbital period. No value of a planet changes;
/// the keyframes gain the fields and a cause node.
/// 72: a collapse search whose held CO₂, and a dry body or a wet one
/// without plates whose inventory's CO₂, condenses in the column at the
/// zero-albedo grey body balances on 80 levels per decade; the
/// thermostat and the maximum greenhouse keep 20 (rule H′, #1299, Wiki
/// study 81).
/// 73: gas and ice giants get their regular moons (#1296): a disc drawn
/// by type, mass and count, a chain in 2:1 or spaced in mutual Hill
/// radii out to a third of the Hill radius, each moon modelled by the
/// planet chain on its own orbit (its planet's tides, its planet's year,
/// no envelope, the disc's ice line), synchronous at obliquity 0; one
/// timeline per moon after the planets'.
/// 74: rocky planets draw a giant-impact moon (#1297) and a post-impact
/// spin of 0.279 to 0.316 of their critical spin; the moon migrates
/// outward by constant-Q tides and brakes that spin, a moon massive
/// enough corotating with its planet (`SpinState::Corotating`, #953);
/// the star's tides then brake the spin the moon left, and a planet
/// they despin keeps only a light moon.
/// 75: rocky planets without an envelope draw debris moons (none beside
/// an impact moon) and captured moons, half of them retrograde (#1297);
/// a moon is kept inside the reach (0.36 of the Hill radius prograde,
/// 0.5 retrograde) and outside the rigid Roche limit, regular moons
/// `k50` apart; giants' chains now reach 0.36 of the Hill radius instead
/// of a third; moons are numbered closest first, and a corotating
/// planet names its impact moon's number.
/// 77: 2c (#1316): Triton-like captures of ice giants; Roche check of
/// giant moons. (76 is another change's.)
/// 79: #965/#566: a tidal-episode terrain unit on icy moons of a Laplace chain (asked europa-like and ganymede-like included). (78 is another change's.)
/// 80: a dry or plate-less body whose surface cannot keep its air's CO₂
/// frosts the excess out (`collapsed_climate`), and a surface above CO₂'s
/// critical point keeps no more than the CO₂ whose column cools through
/// it at the critical pressure (von Paris et al. 2013's rule; Wiki study
/// 85, #1368), the thermostat's CO₂ stops at what 288 K keeps; a
/// climate whose air holds more fails
/// `system.climate.out-of-range` with `co2-saturation`.
/// 82: #537: a body with a frozen surface over a condensed water layer
/// publishes its ice shell (`Surface.ice_shell`: mean and polar
/// thickness, stagnant lid, ocean, convection, base temperature), and
/// its published water layers are cut into ice Ih, ice III and a liquid
/// ocean under the shell. (81 is another change's.)
/// 83: #537: a shell over an ocean that the tides thin at the poles, thin
/// enough there that its overburden is at most 2.6 MPa, publishes the cap
/// round each pole where it cracks through and vents
/// (`IceShell.vent_cap`); a shell whose base is no warmer than the surface
/// is no shell.
/// 86: #1371: the inner moon of a 2:1 pair, drawn or asked with its
/// archetype's partner, dissipates the larger of its own tide and the
/// pair's equilibrium heat, under its giant's locked k2/Q. (84 and 85 are
/// other changes'.)
/// 90: #536: the host raises no torque on the outer moon of a 2:1 pair,
/// so the pair's heat is the inner moon's torque times its mean motion
/// less the pair's. (87 to 89 are other changes'.)
/// 91: #750: a hazy air's shortwave lays Titan's haze by height and its
/// absorption heats the equilibrium; its longwave holds the haze's
/// infrared, its nitrile ice, and ethane's and acetylene's lines; the
/// haze grows from none at a methane of 0.1 of the CO₂ to whole at 0.2.
/// 94: #534: the asked Titan (`titan-like`) has an iron-free hydrated core
/// of 2591 kg/m3 under its water, its water share what the core's volume
/// leaves of its mass (study 89). The ammonia share `AMMONIA_DECOMPOSED`
/// goes from 0.120 to 0.224, so every body makes more N2 from its
/// ammonia (Callisto's 0.030 bar becomes 0.055); every body that
/// outgasses methane gets the young pulse over its last 470 Myr (#1070);
/// and `titan-like` pins its N2, NH3 and CH4 factors at 1.
/// (92 and 93 are other changes'.)
/// 95: #744, #750: methane condenses in the column's adiabat (its
/// pseudo-adiabat where it saturates), and each level holds the parcel's
/// methane (the ground's up to its saturation) instead of the cold trap's
/// mixing ratio.
/// 96: #1377: the liquid under a cut ocean is relabelled at the ice V/VI
/// triple point.
/// 98: #1372: the asked Titan outgasses the methane whose photolysis
/// leaves the stock seen on Titan, whatever its star's metallicity and
/// flux, up to its whole birth inventory, and publishes whether it kept it
/// (`planet.archetype.target.methane`). (97 was skipped.)
/// 100: #1421: the CO₂ a surface keeps above CO₂'s critical point is
/// read before the column condenses it: it jumped each time the
/// crossing of the critical temperature changed level. (99 was skipped.)
/// 101: #774: the ocean share reads the water against the basins' capacity
/// (Cowan & Abbot 2014), so a body's size and gravity move its sea; Earth's
/// share stays.
/// 102: #1328: a body whose water is a layer of its structure, under an
/// equilibrium temperature of 150 K, outgasses no CO2, with or without
/// methane; the reducing air and its second climate solve are gone.
/// 104: #1354: a giant's moons are made of chondritic rock (L/LL: U 13,
/// Th 43 ng/g, K 870 ug/g of rock and iron), counted over their core and
/// mantle, in the radiogenic heat and the argon. (103 was skipped.)
/// 105: #1447: the CO₂ a surface keeps above CO₂'s critical point is read
/// where the adiabat crosses the critical temperature with no CO₂
/// condensing: read towards a level the latent heat had warmed, it folded
/// once per level of the grid.
/// 106: #1402: a hazy body takes the starlight its haze intercepts beyond
/// its solid disc, in the ground's balance, the air's heating and the
/// zonal balance; without haze nothing moves.
/// 107: #1431: the upper air's loop runs up to 30 passes instead of 8 and
/// no longer stops on two opposite moves of the surface: bodies it gave
/// up on settle, some of them more than 10 K from where they stood.
/// 108: #1462: an asked moon's pinned ice is a layer of its structure
/// inside its host's ice line too, its migration flag an input `true`
/// (Europa's; Io has none).
/// 109: #1451: above its cold trap the climate's column keeps the methane
/// its parcel has there, no longer the 0.1 bar rule's, and N₂'s onset is
/// placed with the methane condensing along the step: cold bodies with
/// methane move, a few by several kelvins where their upper air now
/// settles.
/// 110: #1395: an asked moon its archetype puts in a Laplace chain, in
/// the giant's innermost slot, is pushed by an inner moon that is not in
/// the system: it sets no lock, and its host keeps the enveloped `k2/Q`.
/// 111: #1496: a level that crosses the tropopause between two passes of
/// the upper air's loop is relaxed toward its own temperature, and the
/// column's methane follows one rule on both sides of the tropopause:
/// Titan-like bodies whose loop cycled now settle, warmer, and any body
/// whose tropopause changes level between passes moves within the loop's
/// stops (an Earth-like world's CO₂ in its fourth digit).
/// 113: #1494: an icy body's `k2/Q` is 1.5e-3, set on Europa's shell, no
/// longer 2.5e-3: every icy tide falls by 40 %, shells thicken and ice
/// lids age. (112 was never merged.)
/// 114: #720: a hazy air holds Titan's hydrogen times its haze's
/// strength, whose pairs with N₂ and methane warm it (the reference Titan
/// by 1.2 K), and each pass of the upper air's loop holds the ground
/// moved by 0.7 of the way to the last balance, not all of it: any body
/// the loop settles moves within its stops, and a loop that failed may
/// settle: a Titan under 1.19 times its light, from 92.5 to 95.0 K.
/// 115: #1441: an asked titan-like aims its surface pressure at Titan's,
/// 1.467 bar, by scaling its NH3 (the nitrogen its interior decomposes):
/// its NH3, air and every value downstream move; 1.268 to 1.778 bar on
/// seeds 1-16 before, 1.466 to 1.468 after. The search takes at most 1.33
/// times the NH3 rule, a calibration, so that round a dim star the pressure
/// is `unreachable` rather than met by an impossible inventory. No other
/// body moves.
/// 116: #852 (Wiki study 83): the radiative-convective equilibrium finds
/// the surface temperature under the upper air itself, its gases
/// following the surface it tries, with no balance under the last pass's
/// profile and no relaxation; an air whose ground lies above its exobase
/// has no such loop (#1374), and a runaway is judged on the skin's column
/// (#1326). Bodies the loop gave up on settle, and 13 of the 16 asked
/// Titans of seeds 1-16 stand 1.0 to 1.4 K warmer.
/// 117: #1533: an asked earth-like or mars-like takes its body's measured
/// day, 23.9345 or 24.6229 h (1.5 to 8.5 h before, on most seeds), unless
/// its star locks it, and keeps only an impact moon that can have left that
/// day: its climate moves, and with it its water, air and moons. No drawn
/// planet moves.
/// 118: #1535: the other asked Solar System planets take their body's
/// measured spin: a venus-like, jupiter-like, saturn-like, uranus-like or
/// neptune-like its day (5832.6, 9.925, 10.561, 17.248 and 16.11 h), as in
/// 117, and a mercury-like the 3:2 resonance. The venus-like and the
/// uranus-like turn backwards (177.36° and 97.77°, their mirror images 2.6°
/// and 82.2° before), so the orbits and fates of their moons move. No drawn
/// planet moves.
/// 120: #1526: the star's timeline holds a keyframe per marked date
/// (`marked_dates`, `KEYFRAME_THRESHOLDS`) besides the present's, each
/// built by `star_at` on a clone of the system's trace, which so stays the
/// draw's and the planet model's nodes. No drawn value moves.
/// 121: #1505 (Wiki study 107 § 3): the radiative-convective equilibrium
/// takes each level's infrared gain between the middles of the layers
/// around it, where it took the mean of the two layers' and could stop on
/// a profile alternating from level to level. The reference Titan goes
/// from 90.46 to 91.74 K; every climate its upper air's loop solves may
/// move.
/// 122: #1520: the tides damp the eccentricity of a giant's drawn moon over
/// the system's age, to 0 or to the one its 2:1 pair's heat holds: moons no
/// resonance feeds lose a tidal heat that could not last, and with it
/// their thaw, their air and their volcanoes. No planet and no asked moon
/// moves.
/// 123: #1550 (Wiki study 107 § 4): the organic fallout of a methane haze
/// darkens the water ice under it, from 0.6 to 0.2 with the haze's
/// strength. The reference Titan goes from 91.74 to 94.66 K; an iced body
/// without haze does not move. The asked Titan aims at 1.3 times the methane
/// seen on Titan, so that the warmest keep their seas.
/// 124: #1555: a body younger than Titan (4.567 Gyr) has released only the
/// share `age / 4.567 Gyr` of its methane: the deep hydrocarbon seas of
/// young moons shrink or go, and the moons left without methane cool.
/// 125: #1565: the water ice of a cold body under an air keeps the dark
/// fallout of the methane its light destroyed, haze or not: the 13
/// nitrogen seas of the drawn moons go, and 8 frozen moons warm by 3 to
/// 14 K and gain a sea (3 of nitrogen, 5 of hydrocarbons).
/// 127: #1605 (Wiki study 117): an ice giant, a hot Neptune or a
/// mini-Neptune publishes the measured winds it blows without its star,
/// Uranus's or Neptune's, drawn on a sub-seed of its own. No other value
/// moves. (126 was never merged.)
/// 128: #658: a giant's moon is not shielded by its own dynamo, so it
/// loses its air on the shoreline as an unmagnetised body: the asked
/// Callistos keep 0.03 bar at most (1.37 before), the Ganymedes 0.21 (6.7
/// before). No planet, asked Titan or asked Triton moves.
/// 129: #297 (Wiki study 120): a gas giant gains the heat of its helium
/// rain, and an ice giant, a hot Neptune or a mini-Neptune the cooling of
/// its envelope, 0.30 times it for one that takes after Uranus. Only these
/// planets' secular heat moves.
/// 130: #560: the ice of an airless ice crust darkens with its surface's
/// age and its body's rock, from 0.60 to 0.11-0.16 on the asked Callistos,
/// to 0.78-0.79 on the Enceladuses. Of 380 moons, 154 move by more than 1 K,
/// 127 of them warmer; no sea, class or terrain age changes.
/// 131: #1606 (Wiki study 121): a gas giant publishes what its storms
/// follow from, Jupiter's or Saturn's, drawn on a sub-seed of its own: the
/// profile, the side and the start of their cycle. No other value moves.
/// 132: #559: the plasma of a planet of 10 Earth masses or more takes air
/// from its moons (Johnson 2004): the asked Ios, Europas, Ganymedes and
/// Callistos are airless, Titan and Triton keep theirs. Of 380 moons, 82
/// move by more than 1 K, 33 fall under 0.01 bar and 3 lose their sea.
/// 133: #977: a moon's impacts are focused by its planet and strike it
/// faster (`planet.impacts.*`): the asked Io gets 4.2 times the Moon's flux,
/// from 0.5. No other value moves.
/// 134: #1407 (Wiki study 126): the asked Callisto and Enceladus take an
/// iron-free hydrated core (2500 and 2300 kg/m³), and so does a giant's
/// drawn icy moon no resonance heats, or whose centre stays under 300 MPa
/// (Titan's 2591 kg/m³).
/// 135: #1657 (Wiki study 126): a giant's moon that keeps an iron core has
/// Ganymede's iron share, 0.156 of its dry mass, no longer drawn from 0 to
/// 0.8.
pub const ENGINE_VERSION: EngineVersion = EngineVersion(135);
