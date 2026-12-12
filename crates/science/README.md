# `science`: laws and typed units

Laws of physics and typed units, shared by both engines: radiative balance,
escape, interiors, orbital mechanics, stellar evolution, and so on. Functions
take and return typed quantities. Anything that knows a body, a system, a seed
or an identifier lives in an engine; nothing here draws at random.

Every constant has a doc comment starting with `Source:` (a citation),
`Calibration:` (what it was fitted against, and how) or `Definition:` (an exact
definition or a unit conversion); a test fails otherwise. Physics is ported from
the tag `legacy-final` with its citation and tests, never rewritten from memory.

Dependencies: `serde` (units serialise as bare numbers), `rayon` (#1073, same
bits at any thread count), `serde_json` in tests. Every other crate may depend
on it; `tools/guardrails` checks both. Design: [Architecture > Science](../../docs/superpowers/specs/2026-11-20-architecture-rewrite-design.md).

## Units

`science::units` holds one newtype per unit, over a public `f64` (`Kelvin`,
`Metre`, `AstronomicalUnit`, `SolarMass`, `Gyr`, ...). Each serialises as a bare
number, adds and subtracts within its own type, multiplies and divides by an
`f64`, and carries its `SYMBOL`. `Fraction` (0 to 1 inclusive) keeps its field
private and rejects out-of-range values, also when deserialised. A field stores
the unit the domain thinks in (au for an orbit, solar masses for a star); `From`
converts both ways between such a unit and its SI one. `EarthRadius` is the IAU
nominal equatorial radius (6378.1 km): a law fitted against the mean radius
(6371 km) converts explicitly. `KilogramPerSquareMetreSecond` (`kg/m2/s`) is a
mass flux: evaporation, precipitation, runoff. `science::numeric`: the table
lookups, bisection and `smoothstep` the laws share (#1186, #1230).

## Constants

`science::constants` holds the sourced values the conversions use: the IAU 2012
astronomical unit and IAU 2015 B3 nominal values (Prša et al. 2016) as
`Definition:`; the CODATA 2018 constants (Tiesinga et al. 2021) as `Source:`;
the solar and Earth masses as the nominal mass parameter over `G`, and the one
`EARTH_MASSES_PER_JUPITER_MASS` (317.83) as Jupiter's over Earth's.
`EARTH_MEAN_RADIUS` is the IUGG mean radius R1 of GRS80 (6 371 008.7714 m,
Moritz 2000); `EarthRadius` stays the IAU equatorial; `EARTH_DENSITY`, NASA's.

## Equations of state

`science::eos` gives density against pressure at the reference temperature (for
water, along a path through the phase diagram): `Eos` (`Vinet`,
`BirchMurnaghan3`, `BirchMurnaghan2`) with `pressure(rho)` and `density(p)`
(safeguarded Newton, bracketed between `rho0` and `100 rho0`, or the pressure
maximum of a third-order form with `K0' < 4`); `Mix` (mass shares added by
volume at equal pressure); `MaterialEos`, phases ordered by pressure, the last
unbounded, each named by a `PhaseName`, built by `MaterialEos::new` so that a
run-time material fits. The materials are `core_alloy()` (Valencia et al. 2006),
`mantle()` (upper and lower, split at 23.83 GPa), `ice_vii()` (Seager et al.
2007), and for water:

- `water(t)`, for 273.31 K <= t < 355 K: liquid (IAPWS-95), ice VI, ice VII
  along the isotherm. Outside the range, and in the last 0.1 mK below
  355 K where ice VI has no range: `EosError::TemperatureOutOfRange`.
- `water_on_melting_curve()`, for colder bodies (Zeng and Sasselov 2013):
  ice Ih, III, V, VI, VII, switching at the IAPWS 2011 triple points.

`science::water` holds the laws (`liquid_pressure`, `ice_ih_density`, the melting,
saturation and sublimation pressures, the ice VI / VII boundary), each checked
against its IAPWS table; values and ranges: [What are planets made of?](../../docs/science/planet-interiors.md#from-layers-to-radius).
Limits: the laws are cold (no thermal pressure), the mantle has no
transition-zone phases (-7.5 % / +3.5 % at 23.83 GPa), ices III, V and VI are
0 K curves, and water has nothing above 355 K.

## Hydrostatic structure

`science::structure::integrate(layers, surface_pressure)` builds a planet in
hydrostatic equilibrium from its layers, centre out (`LayerSpec`: a mass and a
borrowed `MaterialEos`; zero-mass layers are skipped). It returns a `Structure`:
the surface radius, the normalised moment of inertia `C/MR^2`, the `Shell`s (one
per layer and phase present, so a phase change inside a layer is a shell
boundary) and the `Sample`s (radius, enclosed mass, density, pressure at the
centre and at the end of every step). Errors: see [Error codes](#error-codes).

The method is the planet-interior study's prototype (`solve.py`): fourth order
Runge-Kutta in `t = (m/M)^(1/3)`, shooting on the central pressure (Brent, 1e-10
relative); a phase transition ends a step exactly. `STEPS_PER_LAYER` (20, a
calibration) keeps R and C/MR^2 within 1e-4 of the converged answer. Below zero
pressure the density is the zero-pressure one.

```rust
use science::{constants::EARTH_MASS, eos::{core_alloy, mantle}, structure::{LayerSpec, integrate}, units::Pascal};
// Earth: core mass fraction 0.325 (PREM), 1 bar at the surface.
let (core, rock) = (core_alloy(), mantle());
let layers = [
    LayerSpec { mass: EARTH_MASS * 0.325, material: &core },
    LayerSpec { mass: EARTH_MASS * 0.675, material: &rock },
];
let earth = integrate(&layers, Pascal(1e5)).expect("Earth integrates");
println!("R = {} m, C/MR^2 = {}", earth.radius.0, earth.moment_of_inertia);
```

Against measured values (table on the page above): Earth R -0.29 %, C/MR^2
-0.24 %; the other bodies within 2 %, Titan's C/MR^2 not reproduced. The core
alloy (PREM, 364 GPa) is used to 7.85 TPa: converged, not validated.

## Internal heat

`science::heat`: `radiogenic`, `secular` and `tidal` power, and
`k2_over_q(TidalKind)` (rocky, icy, enveloped; the system engine picks the
kind). Radiogenic power comes from the U and Th of a body, scaled by its
abundance, its K held at Earth's (study 76), and Dye 2012's half-lives and
heats (K-40's half-life is DDEP 2025's, shared with the argon,
`potassium_40_decayed`; potassium's heat per kilogram derives from DDEP's
decay data); secular cooling scales Earth's 26.4 TW by the silicate mass;
tidal heat is Peale, Cassen and Reynolds (1979). The `Calibration:` constants
(U, Th, cooling time and mass exponent, rocky and icy k2/Q) are listed,
with what was searched, in [The heat inside](../../docs/science/planet-interiors.md#the-heat-inside).

## Stars, light and orbits

`science::stellar`: `life` (ZAMS age, TAMS or `Beyond(20 Gyr)`), `main_sequence`
(R, L, T_eff) and `profile` (layers; ρ, P, T, fusion share) of a star of 0.08-8
M☉ and [Fe/H] −1 to +0.5, from the tables of `data/`, and `CLASS_BOUNDS`
(Pecaut & Mamajek); see [STELLAR.md](data/STELLAR.md#reading-the-tables).
`science::xuv` (`history`): a star's XUV, Lyman α, Balmer history; see [XUV fluence](../../docs/science/planet-atmospheres.md#xuv-fluence).
`science::orbit`: Kepler, flux, ice line, Roche period, Hill floors, several
stars' light (`combined_light`, `combined_equilibrium`). `science::tides`: [spin-down](../../docs/science/tidal-locking.md#how-it-computes-them).
`science::outgassing` also makes the air's argon (`radiogenic_argon`,
`argon_degassed_share`). `science::{escape, dynamo, outgassing, volatiles,
habitable, tectonics, photochemistry}`: [planet
atmospheres](../../docs/science/planet-atmospheres.md). `science::life_gases`:
`modern_methane` (the methane a `Modern` biosphere keeps, from Earth's flux, the
lifetime under the stars and the gravity), `methane_lifetime`,
`methane_host_factor`; see [life gases](../../docs/science/life-gases.md).
`science::life`: `stage` (life from `LIFE_MIN_GYR` where it arose, then
`Anoxic`, `Oxidising`, `Modern`) and `oxygenate` (no methane, then O₂ at
`O2_PER_N2` of the N₂ by weight and `modern_methane` under the stars on the
gravity); see [Life](../../docs/science/planet-atmospheres.md#life).
`science::classes`: the class thresholds (`HOT_GIANT_MAX_PERIOD`,
`SUPER_EARTH_MIN_RADIUS`), `basin_capacity_oceans`,
`habitable::global_equivalent_layer`; see [Classes](../../docs/science/planet-interiors.md#classes).

## Giants and envelopes

`science::giants`: `giant` (uninflated radius at 1 bar, internal luminosity) and
`core_bounds` read Fortney et al. 2007, cores past theirs scaled by Baraffe et
al. 2008; `ice_rock_core_radius` is Eq. 7; `heavy_mass_fit` is Thorngren 2016.
`science::envelope`: `envelope_thickness` is Lopez & Fortney 2014 (1 to 20 M⊕,
then × (M/20)^-0.21 to 30; 1e-4 to 0.2 of H/He, 20 mbar) minus their core,
1 M⊕, 1e-4, 30 M⊕ bounds calibrated; `lammer_bounds`: Lammer et al. 2014.
`science::hydrogen`: `polytrope_radius_at` places the 100 GPa metallic boundary
of a giant. `science::steam`: a runaway's steam envelope, Turbet et al. 2020's
Eqs. 2 and 3 (`envelope`, `base_pressure`, `steam_temperature`; the thickness
cap is calibrated), the steam world line (`hides_surface`), and the hottest
surface of the published steam profiles (`PUBLISHED_SURFACE_TOP`, 4300 K, and
`past_published_profiles`). Data: [GIANTS.md](data/GIANTS.md);
laws, tests and calibrations: [Mini-Neptunes](../../docs/science/planet-interiors.md#mini-neptunes-and-their-envelopes),
[Giants](../../docs/science/planet-interiors.md#giants-and-the-metallic-hydrogen-boundary),
[Steam](../../docs/science/planet-atmospheres.md#boiling-and-the-steam-envelope-of-the-rewrite-study-26).

## Relief

`science::relief`: a rocky body's height. `spectrum` (Hurst exponent, Haar
amplitude per province, gravity's relief scale), `crust` (Airy), `plates`
(boundary profiles, ridge depth), `highlands`, `volcanoes`; the draws'
tuning is in `world::relief`. Values: [relief study](../../docs/superpowers/studies/2026-11-22-relief/README.md).
Laws: [mountains and gravity](../../docs/science/mountains-and-gravity.md),
[plate tectonics](../../docs/science/plate-tectonics.md), [volcanoes](../../docs/science/volcanoes.md).
`science::craters`: crater counts, shapes, basins, the air's screen; see [Craters](../../docs/science/impact-craters.md).

## Surface

`science::surface`: `cover` and `ground_albedo` (ocean, land, ice, frost),
`RELATIVE_HUMIDITY`, and `liquid`, `frost`, `melting` (the freezing of methane
and nitrogen seas included), all on an air of `Weights`; `surface::condense`:
`condense` keeps in the air the weight whose partial pressure a gas's saturation
allows at a temperature (nitrogen, methane and argon, in rounds since each
raises the others' shares) and returns the condensate; `condensables` puts an
inventory's three condensing gases over an air's others; `cold_trapped` caps an
air's CO₂ and NH₃ at their frost pressures (the chain's cold trap);
`surface_age`: ages by renewal; `impacts`: impacts against the Moon's. Values:
[planet atmospheres](../../docs/science/planet-atmospheres.md#climate-and-surface-liquid).
Map layers: `snowpack`, `sublimation` (on `science::transport`), `evaporation`
(`potential_mm`, `Edge`), `vegetation`, `basin`, `material`; see [surface layers](../../docs/science/surface-layers.md).

## Radiative balance

`science::balance`: the radiative balance of one column (`surface_temperature`
and its root finders, up to the ceiling of `second_law_ceiling`, the hottest
lighting star's effective temperature, on the column `profile` it is given:
`Profile::CLIMATE`, or `Profile::CO2_PLATEAU`, its 80 levels per decade, where
the climate's CO₂ condenses, #1299), the moist plateau of Earth's air and the
runaway albedo; `system::climate` solves with them.

## Radiation

`science::radiation::column`: `outgoing_longwave` (a column's infrared: the
lines of CO₂, water, methane, ozone and N₂O from `data/opacity.bin`, the ozone
column laid out on Earth's global-mean shape, continua, pairs, clouds; past
5000 cm⁻¹ `data/shortwave.bin`'s gases, continua and pairs to 0.6 µm and
Rayleigh scattering past it; the caller owns the `ColumnCache`),
`skin_temperature` and `co2_saturates` (whether a column's CO₂ reaches its
saturation below the skin, the test `system::climate` picks
`Profile::CO2_PLATEAU` by: "The CO₂ plateau's grid" of
[radiative transfer](../../docs/science/radiative-transfer.md));
`radiation::clouds::cloud_cover`; `science::volatiles`: CO₂, methane, nitrogen
and argon saturation. Shortwave: `albedo::shortwave_budget`
(Bond albedo and absorbed light, for a star's temperature and metallicity,
lit by the sunlit hemisphere's four beams, the set-up of a Bond albedo; the
caller owns the `ShortwaveCache`), `starlight` (the star's spectrum, from
`data/stellar-spectra.tsv`, `data/balmer-share.tsv`), `shortwave`
(`data/shortwave.bin`), `ozone` (`ozone_column`, an oxygen air's ozone under
its star, and its cross-sections from `data/ozone.tsv`, in every layer of
the shortwave column since #851), `rayleigh`, `veils`,
`methane::stratospheric_share`. The upper atmosphere (#852, [radiative transfer](../../docs/science/radiative-transfer.md),
"The upper atmosphere's equilibrium"): `radiation::rce::solve_rce` turns a
`Heating` into a `radiation::upper::UpperProfile`, the steps it took and the
temperature it resolves at each level (or an `RceFailure`) from
`column::skin_profile`; `UpperProfile::relaxed` pulls a profile toward the
previous one at the same σ = p / p_s, and `UpperProfile::moves` says how far
each level moved; `albedo::upper_shortwave` gives the heating at every level
(`UpperLight`, the haze's slab apart until #750); `outgoing_longwave` and
`surface_temperature` take an `upper: Option<&UpperProfile>`, `None` the skin.
`radiation::gases::PartialPressures` holds the eight gases of a column (N₂,
CO₂, H₂O, CH₄, NH₃, SO₂, O₂, Ar) as partial pressures, shares of the moles
times the pressure; argon absorbs nothing, weighs, scatters, has a monatomic
heat capacity and broadens the lines as air does. `gases::Weights` holds
them as weights (`m g / 4πR²`, what the system keeps), read back by
`partial_pressures`; `PartialPressures::weights` weighs a measured air and
`Weights::weight_at` a gas capped over the others (#749, [planet
atmospheres](../../docs/science/planet-atmospheres.md), "Weights and partial
pressures"). `gases::heat_capacity::molar_heat_capacity`, of a `HeatGas`
(argon's `AR_HEAT_CAPACITY` is constant) at a temperature: NIST-JANAF, linear
between rows, held outside 100-6000 K, read by `PartialPressures::dry_heat_capacity`;
`heat_capacity::STANDARD_TEMPERATURE` is 298.15 K (#828, [gas heat
capacity](../../docs/science/gas-heat-capacity.md)). `column::moist_lapse_rate`
is the saturated adiabat, K/m, `moist_ascent` air lifted up it (study 44,
[precipitation](../../docs/science/precipitation.md)).
See [OPACITY.md](data/OPACITY.md), [SPECTRA.md](data/SPECTRA.md),
[RFMIP.md](data/RFMIP.md) (the field the shortwave is tested on), [radiative
transfer](../../docs/science/radiative-transfer.md), [stellar
spectra](../../docs/science/stellar-spectra.md).

## Energy balance

`science::energy_balance::insolation`: the light at the top of the atmosphere by
latitude, relative to `S₀/4`. `daily_insolation` and `declination` (Nadeau &
McGehee 2021, ported from `legacy-final`); `AnnualInsolation`, the exact annual
mean `S(x)` of a circular orbit, tabulated once per body, with its Legendre
moments `∫ Pₙ S dx` for modes 0 to 6; `Seasons`, `K` equal-time steps from the
northern spring equinox (12 up to e = 0.3, doubling with the eccentricity to 768
at most), each with its exact time mean of `(a/r)²` and its declination (Vladilo
et al. 2013, appendix A.5); `eccentric_anomaly`, `true_anomaly`, `legendre`,
`legendre_integral` and `legendre_slope` (`(1 − x²) P′ₙ`, finite at the poles).
`seasonal::seasonal` gives a `Profile`, none with a temperature at or below 0 K
(#1145): land and sea by band and step, the mean and the northward flux at the
`ZONAL_EDGES` band edges (`edge_mean`, `edge_flux`, 0 at the poles), `modes[i][n]`
(K, the coefficient of `Pₙ(x)` in `T̄ = (1 − f_W) T_L + f_W T_W` over season step
`i`; the water cycle takes the exact argmax of `T̄` from them) and the absorbed
sunlight by band and step (`absorbed`).
`science::energy_balance::diffusion::diffusion` scales Earth's `D_E` to an air,
a rotation and a global mean surface temperature, at which the air's heat
capacity is read, Earth's at `DIFFUSION_REFERENCE_TEMPERATURE` (298.15 K);
`seasonal::Columns::of` reads the air column's heat capacity at the same
temperature. See [the energy balance
page](../../docs/science/energy-balance-climate.md#the-seasons).

`science::energy_balance::moisture`: the zonal water cycle of study 44 on the
seasonal profile. `water_cycle` gives the evaporation and `P − E` by band and
step (`None` where no band can hold water), the energy flux's Hadley and eddy
shares carrying the latent part of the engine's own `F`; `hadley_edge` the
descending edge of the Hadley cell (Guendelman & Kaspi 2019, clamped to the
fit's range, capped at the pole); `evaporation_efficiency` the Penman share `η`
(Siler, Roe, Armour & Feldl 2018); `latent_heat` the latent heat its evaporation
is converted with (over the stable condensate); `AVAILABLE_SHARE` the share of
the absorbed sunlight available to evaporate, calibrated on Earth's 80 W m⁻²
(0.578); `atmosphere_share` and `ocean_transport` give the ocean's part of the
Hadley transport, whose divergence `A` loses (bounded at 0); `evaporation_limit`
caps `E` (bulk formula). `orography`: the map's rain weights (inland decay,
relief, `H_m`). See [precipitation](../../docs/science/precipitation.md).

`science::energy_balance::spatial`: the map's laws. `lapse_share`
(gamma(p_s): 0 at or below 0.01 bar, 0.30 at 0.5 bar, 0.50 at or above
2 bar, linear in `ln p`; Forget et al. 2013), `dry_adiabat` (`g / c_p` of
the planet's own air at its mean surface temperature), `surface_lapse_rate`
(`Gamma_s = gamma g / c_p`, K/m, 0 for a body without air). The coast
weight (`L` = 680 km, study 43) is in the world crate's `climate/steps.rs`
([surface temperature](../../docs/science/surface-temperature.md)).
`science::koppen`: `Class`, `classify`, `warm_days` ([climate
classes](../../docs/science/climate-classes.md)); [`science::biome`](../../docs/science/biomes.md).

## Error codes

Every error displays a code with named parameters ([format](../timeline/README.md#error-codes)),
checked by `assert_error_codes!` (`src/error_codes_tests.rs`, every crate).

| Code | Parameters | When |
| --- | --- | --- |
| `science.stellar.mass-out-of-range` | `mass`, `min`, `max` (M☉) | A star outside the tables |
| `science.stellar.metallicity-out-of-range` | `metallicity`, `min`, `max` (dex) | A metallicity outside the tables |
| `science.stellar.before-zams` | `zams` (Gyr) | A star still contracting towards the main sequence |
| `science.stellar.after-tams` | `tams` (Gyr) | A star past the main sequence or the end of the tables |
| `science.eos.out-of-range` | `pressure` (Pa) | A pressure negative, not finite or beyond `100 rho0`; `StructureError::Eos` shows the EOS's codes |
| `science.eos.no-convergence` | | The equation of state's iteration ran out of steps |
| `science.eos.temperature-out-of-range` | `temperature` (K) | A material built outside the range of its laws |
| `science.structure.no-mass` | | No layer has mass |
| `science.structure.not-finite` | | A mass or the surface pressure negative or not finite |
| `science.structure.no-convergence` | | No central pressure gives the surface pressure |
| `science.envelope.out-of-table` | `mass` (M⊕), `envelope` (fraction) | Outside Lopez & Fortney's tables |
| `science.giant.out-of-table` | `mass`, `core` (M⊕) | Outside the giant tables, or a heavy fraction over 0.9 |
| `science.units.fraction-out-of-range` | `value` | A number outside 0 to 1 offered as a `Fraction`; also the input that is NaN or infinite of a law that returns a share (`roche_factor`, `shoreline_kept`, `boil_off_ceiling`, `volcanic_intensity`, `so2_kept`, `ice_lid_age_share`), and a non-finite value given to `Fraction::clamped` (#1185) |
| `science.spectrum.octaves-out-of-range` | `longest`, `cell` (m) | `octaves` of a wavelength or a cell that is not positive, or of a ratio that is not finite |
| `science.gases.unknown-gas` | `gas` | A gas code `Weights::from_codes`, the engines' one conversion of an air to `Weights`, has no field for (#1193) |
