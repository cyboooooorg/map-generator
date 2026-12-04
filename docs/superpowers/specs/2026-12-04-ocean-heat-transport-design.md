# The ocean's share of the heat transport: design

Issue #943. The science is
[Wiki study 53](https://github.com/cyboooooorg/map-generator/wiki/53-ocean-heat-transport)
and the page `docs/science/precipitation.md`, sections "How much of the
heat the ocean carries" and "The ocean's share of the transport".
Decided with the user on 2026-12-04 (three decisions in the issue's
comments); the law was run as a throwaway probe of the engine's tests
(never committed), whose numbers the page reports.

## Intent

The engine's edge flux `F` is the whole poleward transport, air and sea:
its diffusivity is fitted to observed temperatures, which both media
shape. The water cycle takes all of it as the atmosphere's, and the
available energy `A` follows the absorbed sunlight, so the evaporation
peaks at the equator (`E` 1.6° over `E` 17.8° = 1.09), where the ocean's
latent heat in ICOADS has a minimum (0.77). Near the equator the ocean
carries most of the heat (Trenberth & Caron 2001: dominant from 0 to
17° N), and the heat it exports is energy the surface there does not
spend on evaporation. Removing the ocean's divergence from `A` brings the
zonal shape of `E` close to ICOADS (RMS 0.129 to 0.079) and makes the
equatorial minimum appear (ratio 0.80).

## Non-goals

- The evaporation limit (#937): its refit of `AVAILABLE_SHARE` (0.579)
  belongs to it.
- The ITCZ's phase (#944) and the large gross stability at the equator
  (#947).
- Gyres and the deep overturning: nothing past the Hadley edge.
- Feeding the ocean's heat back into the sea column or the temperatures.
- Any change to the timeline: `A` is internal (#934 publishes it per
  band; its values change, not its shape).

## Anti-goals

- A second path for `F`, the temperatures or `P − E`: only `A` moves.
- A value fitted on the reference planets.
- A switch in the engine to turn the ocean off.

## The law

Per band edge `e` (`x = sin φ`, `ZONAL_EDGES` of them, south to north):

```text
y     = |φ_e| / Φ_w                       (annual mean: centred on the equator)
F̄     = mean over the steps of edge_flux[e]          W m⁻² (over 2πa²)
T̄_e   = mean over the steps of edge_mean[e]
γ     = (dh/dT)(T̄_e) / (β c_O)            Held 2001, Eq. 11
f_A   = 3γy² / (1 + y + (3γ − 2) y²)       Held 2001, Eq. 12
F_O   = (1 − f_A) F̄    if y < 1 and β > 0
F_O   = 0              otherwise
```

- `Φ_w`: `WaterInputs::hadley` (`hadley_edge`, `moisture.rs:177`).
- `dh/dT`: `Saturation::energy_slope` (`moisture.rs:264`), `c_p + L_v RH
  dq*/dT` at 80 % RH, read at `T̄_e` under the surface pressure and the
  dry air. Where `Saturation::at` gives `None` (past boiling), `F_O = 0`
  at that edge: it carries no water either.
- `c_O`: `SEAWATER_HEAT_CAPACITY` (`seasonal.rs:78`).
- `β`: the open sea share at the edge, `WaterInputs::ocean` where the
  edge is free of the annual ice, 0 where it is under it (Rose &
  Marshall 2009, p. 2835: the transport goes to zero at the ice edge).
  "Under it" is the closed intervals of `seasonal.rs:457`
  `ice_intervals(edge)`, the same test the co-albedo uses
  (`seasonal.rs:188`): make it `pub(super)` and reuse it, no second
  definition of the ice.
- `F_O` is the same in every step (Held's argument is an annual mean,
  p. 944). Its sign follows `F̄`'s: northward in the north.
- To avoid an infinite `γ` at `β = 0`, the function returns 0 before
  dividing.

Then, per band `b` and step `s`:

```text
A[b][s] = max(0, available_share × absorbed[b][s] − (F_O[b+1] − F_O[b]) / BAND)
```

the divergence over the band in `x`, like the water flux's (`BAND` =
2/36, `moisture.rs`). The bound at 0 is the user's decision (issue,
second comment; no source): it never binds on Earth. `E = η A / L`, the
cap and the clamp then run as today. `P − E`, `x₀`, `h_T` and the
profile are untouched.

## Where the code goes

All of it in `science`; the system only wires one more input.

### `crates/science/src/energy_balance/moisture.rs`

- `pub fn atmosphere_share(y: f64, gamma: f64) -> f64`: Held's Eq. 12,
  `Source:` Held 2001, *J. Atmos. Sci.* 58, 943–948, Eq. 12 (p. 946),
  with the reconstruction note of the page (the extracted text lost the
  symbols; checked against his 3/13).
- `pub fn ocean_transport(inputs: &WaterInputs) -> Vec<WattPerSquareMetre>`:
  `F_O` per edge as above. It lives here because `Saturation` is
  private to this module.
- `WaterInputs` gains `ice: Edge` (`annual::Edge`, the annual ice edge)
  and `ocean_transport: &'a [WattPerSquareMetre]` (`ZONAL_EDGES`
  values, asserted). The engine passes the output of
  `ocean_transport`; the reproductions of study 44 (a model without the
  ocean's share) pass zeros, which is what that study did, without a
  switch in the engine.
- `water_cycle` (`moisture.rs:544`): the `A` loop (`moisture.rs:589`)
  subtracts the divergence and bounds at 0; `Water` gains `bounded:
  usize`, the band-steps where the bound acted, like `clamped`.
- Docs: the module doc's departure "ocean included, all taken as the
  atmosphere's" (`moisture.rs:31`) becomes "the ocean's share inside
  the Hadley cell leaves `A` only (Held 2001), none past it"; the
  `water_cycle` doc states the new `A`.

### `AVAILABLE_SHARE`

0.500 becomes 0.5015 (`moisture.rs:79`). The doc comment keeps its
form, `Calibration:` first: fitted in the model that runs, with the
ocean's share, so that Earth's global annual `L⟨E⟩` is 80.0 W m⁻²
(Trenberth, Fasullo & Kiehl 2009); the fit gives 0.501507; neither 0.501
nor 0.502 is within the test's 0.05 W m⁻² (79.919 and 80.079), so it is
kept to four decimals, 0.5015 (79.999 W m⁻²); link to
`docs/science/precipitation.md#calibrations`. The test tolerance stays
`LATENT_ROUNDING` = 0.05 W m⁻². The PR lists it under its own
calibration heading.

### `crates/system/src/planet/chain.rs`

At `chain.rs:373`: compute `ocean_transport` once, pass it and
`inputs.extent.edge` (the `IceExtent` already given to `seasonal` at
`chain.rs:345`) in `WaterInputs`.

### `crates/system/src/planet/climate/record.rs`

The `available` node (`record.rs:814`) cites today only the profile.
`A` now also reads the Hadley edge, the ocean share, the ice edge, the
surface pressure and the dry gases (`γ`): cite them (one code path, the
node built where the value is). The bound gets its own cause node,
`zonal.water.bounded`, built like `clamped` where the bound acts (user,
2026-12-04).

### `crates/system/src/lib.rs`

`ENGINE_VERSION` takes the next free number (18 unless #934 merges
first): "the water cycle's available energy loses the divergence of the
ocean's share of the transport inside the Hadley cell (#943), and
`AVAILABLE_SHARE` is refit to 0.5015". The evaporation, the rain and so
every world change.

## Tests

### Tier 1 (`moisture_tests.rs`)

Expected values from sources only:

- `held_share_at_a_third`: `atmosphere_share(1/3, 1)` = 3/13 within
  `1e-12` (Held, p. 946: "the atmosphere transports 3/13 ≈ 23%").
  `y = 0` gives 0 and `y = 1` gives 1 (Definition: Eq. 12's ends).
- `ocean_transport_stops`: on Earth's profile, `F_O` is 0 at every edge
  with `y ≥ 1`; with `ice` set to `Global`, 0 everywhere; with a `Cap`
  inside the cell, 0 poleward of it (Rose & Marshall's rule).
- `the_ocean_dominates_near_the_equator`: on Earth's profile, Earth's
  `γ` is printed (Held's estimate ≈ 1, not asserted: the engine gives
  1.10 to 1.33); the ocean's share is above 0.5 at every edge
  equatorward of 10° (Held: 77 % at 10°) and the crossover lies within
  one edge spacing of 17° (Trenberth & Caron 2001, p. 3433; the
  engine's 15.5°). The window is a `Definition:` of the grid (the edge
  spacing at 17°).
- `the_equatorial_evaporation_minimum`: on Earth's profile, `E` at 1.6°
  is below `E` at 17.8° (ICOADS Release 3, 2005–2014, ratio 0.77, study
  53's computation); the ratio and the shape RMS against the ICOADS
  bands are printed, not asserted (no source gives a tolerance).
- `the_ocean_leaves_p_minus_e`: the same inputs with zeros or with
  `ocean_transport` give the same `net`, bit for bit.
- `available_is_bounded_at_zero`: a constructed `ocean_transport` whose
  divergence passes `share × absorbed` gives `A` = 0 there and
  `bounded` > 0.
- `available_share_gives_earth_80`: runs with `ocean_transport` (the
  engine's path) at 0.5015.
- The study 44 reproductions (`earth_check_table`, the sign edges, the
  subtropical minimum and the storm track) pass zeros: they check
  study 44's model, which had no ocean share.

Not asserted anywhere: `F_O`'s peak (1.11 PW at 12.8°, an output of the
code) and the 24° N transport (0.39–0.70 PW against the observed 1.5–2.0:
a departure).

### Tier 2 (`crates/regression/tests/planets.rs`)

- `the_water_node_cites_its_causes` (`planets.rs:1505`): the
  `available` node cites the profile, the Hadley edge, the ocean share,
  the ice edge, the pressure and the dry gases (its doc too).
- `the_earth_like_water_cycle` prints `available` and asserts the cap
  does not bind: rerun; no new pin.
- The water balance of `every_water_sea_has_a_water_cycle` is unchanged
  (`P − E` is), but rerun.

### Tier 3 (`climate_census.rs`)

`the_precipitation_census` prints land and sea ratios, not the zonal
`E`. Add one line per planet with a sea: its annual zonal `E` shape
(band means over their mean, 44° S to 59° N) beside ICOADS's, the RMS
and `E(1.6°)/E(17.8°)` against 0.77. Printed only, the ICOADS bands as
a `Source:` constant shared with tier 1 if both live where they can
share it, else duplicated with the same citation. The PR pastes
`mise run test:heavy`.

## Docs

- `docs/science/precipitation.md`: "not yet in the engine" goes from
  "The ocean's share of the transport"; the Departures item "It includes
  the ocean's share, all taken as the atmosphere's, until …" states what
  the engine now does; the Calibrations item says 0.5015 is the engine's.
- `moisture.rs` module and `water_cycle` docs (above).
- `crates/system/src/lib.rs` version history; `crates/system/README.md`
  "Versions" (it stops at 13: add 14 to 17 and the new one).
- Figures: none draws the water cycle (`tools/figures` has only giants
  and stars); `mise run docs:figures` stays unchanged.

## Departures

Listed on the page
([Departures](../../science/precipitation.md#departures) and "What it
does not do"): no gyres past the Hadley edge; an annual mean; `β` an
area share, not Held's stress share; Held's own caveat (p. 947); no
feedback into the sea; `P − E` keeps the whole `F`; `A` bounded at 0;
two gross stabilities for one cell (#947).

## Risks

- Planets with a sea and a Hadley edge near the pole (slow rotators):
  `y < 1` over most edges and a large `F_O`; the bound at 0 may act
  there. `bounded` makes it visible; the census shows it.
- A belt of ice at the equator (`Belt`): `F_O` = 0 inside, nonzero
  outside within the cell, so a jump of `F_O` at the belt's edge
  dumps the whole `F_O` into one band. Rose & Marshall's rule, as
  decided; watch the census.
- #937 lands after: its own refit (0.579 with this law).
- `ENGINE_VERSION` collides with #934's if both bump to 18: the second
  to merge takes the next.

## Decisions

1. The bound at 0 gets a cause node, `zonal.water.bounded`, like
   `clamped` (user, 2026-12-04). Its code is documented with the other
   `zonal.water.*` codes in `codes.rs` and the system README; like them it
   has no translation in `adapters` yet.
