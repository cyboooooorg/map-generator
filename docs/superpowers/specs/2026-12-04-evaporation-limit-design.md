# The evaporation limit at low pressure: design

Issue #937. The science is
[Wiki study 51](https://github.com/cyboooooorg/map-generator/wiki/51-evaporation-limit-low-pressure)
(§ 6.2 for the refit on engine 19) and the page
`docs/science/precipitation.md`, section "The limit at low pressure".
The law was decided with the user on 2026-12-04 (study 51 § 7); it was
run as a throwaway probe of the engine's tests (never committed), whose
numbers the page reports.

## Intent

The Penman share `η(T̄, p_s)` tends to 1 as the pressure falls, so under
Mars's 600 Pa the water cycle evaporates `A / L` whatever the air can
carry: 348 µm a sol at 210 K, where the sublimation the sources measure
is 43 to 62 µm a sol. The bulk formula bounds what a wind can carry away
from a wet surface. The evaporation becomes the smaller of the two:

```text
L E = min( η(T̄, p_s) A,  L ρ_a V [q*(T̄ + ΔT) − RH q*(T̄)] )
```

On Earth the limit binds in the mid-latitudes' spring and summer, and
`AVAILABLE_SHARE` is refit so that the global mean stays 80 W m⁻².

## Non-goals

- W4b's PET (#862): it calls the new function after its rebase, on its
  own branch.
- A planet's own wind, `ΔT` or humidity: one Earth-ocean `V` and `ΔT`
  for every planet, land and ice included (study 51 § 8).
- Monteith's radiatively coupled Penman (study 51 § 8, a follow-up).
- Any change to the timeline: `E` changes value, not shape.

## Anti-goals

- A second path for the limit: the water cycle and the PET call the
  same function.
- A value fitted on the reference planets.
- A switch to turn the limit off.

## The law

Per band `b` and step `s`, at the band-step's mean temperature `T̄`
(the land and sea mix the water cycle already uses), under the surface
pressure `p_s` of the dry air:

```text
q*_s = q*(T̄ + ΔT)   where e_s(T̄ + ΔT) < p_s
q*_s = 1             otherwise (the form's own limit, study 51 § 7.5)
ρ_a  = p_s M_dry / (R T̄)
E_lim = ρ_a V (q*_s − RH q*(T̄))          kg m⁻² s⁻¹
E     = min(η A / L, E_lim)
```

- `q*`: `Saturation::q` (`moisture.rs`), the saturation mixing ratio of
  the Penman share. Where `e_s(T̄) ≥ p_s`, `η` has no value and `E` is 0
  as today.
- `RH`: `MOIST_RELATIVE_HUMIDITY` (0.8, Siler, Roe & Armour 2018), the
  cycle's own; ICOADS's 80.1 % only confirms it (study 51 § 4).
- `M_dry`: `PartialPressures::molar_mass` of the dry air (`h2o` = 0),
  as `Saturation::at` does.
- The limit is a mass flux: `L` cancels, so `E_lim` holds over ice as
  over water.
- The global cap and the clamp then run as today, after the limit.

## Where the code goes

All of it in `science`; the system only records one more count.

### `crates/science/src/energy_balance/moisture.rs`

- `pub const TRANSFER_VELOCITY: f64 = 9.141e-3` (m s⁻¹). `Source:`
  Large & Yeager 2004, Eqs. 6a–b, `C_E = 34.6 √C_D × 10⁻³` with `C_D =
  (2.7/U + 0.142 + U/13.09) × 10⁻³` at `U` = 8 m s⁻¹, the mean ocean
  wind of Wentz et al. 2007 (0.08 m s⁻¹ a decade being 1.0 %); `V = C_E
  U`.
- `pub const SURFACE_AIR_DIFFERENCE: Kelvin = Kelvin(0.76)`. `Source:`
  ICOADS Release 3 (Freeman et al. 2017), 1° enhanced monthly
  summaries 2005–2014, the area-weighted mean of `T_s − T_a`, computed
  in study 51 § 4 (the script is in the study).
- `pub fn evaporation_limit(t: Kelvin, pressure: Pascal, air:
  &PartialPressures) -> Option<KilogramPerSquareMetreSecond>`: `E_lim`
  above; `None` where `Saturation::at(t)` is `None`. Public: W4b's
  `surface::potential_mm` calls it.
- `water_cycle`: in the `A` loop, `E = min(η a / L, E_lim)`, and
  `latent_total` adds `L E`. `Water` gains `limited: usize`, the
  band-steps where the limit binds, like `bounded`.
- `AVAILABLE_SHARE`: 0.5015 becomes **0.579**. `Calibration:` first,
  as now: fitted with the ocean's share and the limit, so that Earth's
  global annual `L⟨E⟩` is 80.0 W m⁻² (Trenberth, Fasullo & Kiehl 2009);
  the fit gives 0.578693, kept to three decimals (80.024 W m⁻², within
  `LATENT_ROUNDING`); link to `precipitation.md#calibrations`. The PR
  lists it under its own calibration heading.
- Docs: the module doc and `water_cycle`'s doc state the limit; the
  departure "no limit at low pressure" goes.

### `crates/system/src/planet/climate/record.rs` and `codes.rs`

A new cause node `zonal.water.limited`, `BandSteps(water.limited)`,
built like `zonal.water.bounded` where the water nodes are recorded. It
cites the profile, the surface pressure and the dry gases, the inputs
of the limit. The `evaporation` node, if it cites its causes, adds it.
The code is documented with the other `zonal.water.*` codes in
`codes.rs` and the system README; like them it has no translation in
`adapters` yet.

### `crates/system/src/lib.rs`

`ENGINE_VERSION` 22 (main is at 21 since #957): "the water cycle's evaporation
is bounded by the bulk formula (#937), and `AVAILABLE_SHARE` is refit
to 0.579". Every world with a sea changes.

## Tests

### Tier 1 (`moisture_tests.rs`)

Expected values from sources only:

- `transfer_velocity_is_large_and_yeager`: Large & Yeager's Eqs. 6a–b
  at 8 m s⁻¹ give `TRANSFER_VELOCITY` within its rounding (5 × 10⁻⁷).
- `the_limit_without_delta_t`: with `ΔT` = 0 the deficit is `(1 − RH)
  q*(T̄)` (Definition: the bulk formula with `T_s = T_a`); a private
  helper takes `ΔT`, the public function passes the constant.
- `the_limit_continues_past_boiling_at_the_surface`: at a `T̄` where
  `e_s(T̄ + ΔT) ≥ p_s > e_s(T̄)`, `evaporation_limit` is `ρ_a V (1 − RH
  q*(T̄))`, and approaching that `T̄` from below it has no jump larger
  than the step's own change (study 51 § 7.5).
- `mars_sublimation_is_bounded`: under 600 Pa of CO₂ at 210 K, with `A`
  = 55 W m⁻², the Penman share's `E` is above Naar et al. 2026's and
  Dundas & Byrne 2010's 43–62 µm a sol and the limited `E` is below
  them (the page's "On Mars"; the 55 W m⁻² is the page's illustration,
  a test input).
- `available_share_gives_earth_80`: at 0.579 with the ocean's share and
  the limit; `bounded` stays 0, `limited` is printed.
- The study 44 reproductions (`earth_check_table` and the shape tests)
  reproduce a model without the limit: they need the limit off without
  a switch in the engine. The plan picks how (an infinite `V` passed
  through `WaterInputs`, as #943 passed zeros for the ocean, or the
  probe's assertion moved to the limit-free `η A / L` they already
  compute).
- `the_equatorial_evaporation_minimum` (#943): `E(1.6°) < E(17.8°)`
  still holds with the limit (108.2 against 123.6 W m⁻² in the probe);
  rerun.

Not asserted anywhere: the 204 limited band-steps, the zonal shape
(RMS 0.103) and the 16° edge of the limit, outputs of the code.

### Tier 2 (`crates/regression/tests/planets.rs`)

- `the_water_node_cites_its_causes`: the `limited` node and its causes.
- `the_earth_like_water_cycle`: prints `limited`; `!capped` stays
  asserted; rerun.
- `the_water_cycle_balances`, `every_water_sea_has_a_water_cycle`:
  rerun.

### Tier 3 (`climate_census.rs`)

The census already prints the zonal shape against ICOADS (#943): rerun.
It reads the timeline, which has no `limited`, so the count stays in the
tier-2 print of the Earth-like reference. The PR pastes `mise run
test:heavy`.

## Docs

- `docs/science/precipitation.md`: "not yet in the engine" goes from
  the limit's sections; the Departures say what the engine now does.
- `moisture.rs` module, constants and `water_cycle` docs.
- `crates/science/README.md` (`AVAILABLE_SHARE`), `crates/system/README.md`
  (version 22, the `limited` node), `crates/system/src/lib.rs` version
  history, `crates/timeline/src/planet.rs` doc of `available` (the
  potential evaporation is now limited).
- Figures: none draws the water cycle; `mise run docs:figures`
  unchanged.

## Departures

Listed on the page (study 51 § 8): one ocean `V` and `ΔT` everywhere;
Mars's `ΔT` follows the day; `RH` 0.8 is Earth's; the band-step deficit
is smaller than the mean one (3.48 against 3.86 g/kg, absorbed by the
share); the clamp can raise `E` past the limit; `E` still jumps to 0
where `e_s(T̄)` reaches `p_s`.

## Risks

- The tropics lose the agreement #943 gave them (shape RMS 0.079 to
  0.103): the share's rise lifts the equator by 20 %. Known when the law
  was decided (study 51 § 6.1 found the same direction); watch the
  census.
- `ENGINE_VERSION`: #957 merged first with 21, so #937 takes 22.
- W4b's rebase depends on `evaporation_limit`'s signature.
