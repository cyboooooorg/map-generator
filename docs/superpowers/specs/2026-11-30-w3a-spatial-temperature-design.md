# W3a spatial temperature: design

Issue #797, track T0 (#602). Parent design:
[W3 spatial climate](2026-11-28-w3-spatial-climate-design.md). Science:
[surface temperature](../../science/surface-temperature.md) (study 43),
[energy balance climate](../../science/energy-balance-climate.md)
(study 42).

## Intent

The timeline publishes a seasonal climate by latitude band
(`Surface.zonal`, #796), but the map has no temperature: the relief
stops at heights and a sea mask. W3a turns the zonal climate into a
temperature for every cell of the world at every season step, so that
precipitation (W3b, #798) and the surface layers (Köppen, vegetation,
snow) have a spatial, seasonal temperature to read. It adds what the
zonal model cannot see: a mountain is colder than the plain at its foot,
and a continent's interior swings more with the seasons than its coast.

The map never feeds anything back into the system: nothing here moves
the planet's mean, its profile or its ice line.

## Goals

- A temperature per cell and per season step, built from the published
  profile, the sea mask, the height and the distance to the sea, by the
  laws of study 43, in memory for the rest of the generation run.
- Stored statistics of it, and the published sea ice, as world fields
  the CLI exports.
- A tier-2 check that the map's annual mean, brought back to the datum,
  matches the timeline's global mean within a derived tolerance.
- The lapse rate reads the dry air's heat capacity through the public
  `PartialPressures::dry_heat_capacity(temperature)` that #828 made
  temperature-dependent: one code path with the radiative column.

## Non-goals

- Precipitation, evaporation, winds (W3b, #798).
- Köppen classes, snow and land ice layers (surface layers, after W3b;
  the thresholds on a year that is not Earth's are #827).
- A climate for tidally locked planets (#604).
- Any change to the timeline or the system engine: `system`'s
  `ENGINE_VERSION` does not move (8 since #828).
- Non-water seas (#773).

## Anti-goals

- A value the map invents: every number is sourced, calibrated with its
  `Calibration:` comment, or derived, as CLAUDE.md requires.
- A second ice line: the map's sea ice is the published edge, never one
  the map derives from its own temperatures.
- Forcing the map's mean onto the timeline's: the check measures the
  numerics, it does not correct them.
- Reading the kind of the central object, or any state other than the
  physical forcings of the keyframe.

## Constraints

- `world` reads `timeline` and `science` only (`tools/guardrails`).
- One code path per value: the step temperatures are computed by one
  function; the statistics, the check and the later layers read its
  output, never recompute a temperature their own way.
- The month of the discussion is not an Earth month: a step is a twelfth
  of the planet's own orbit, equal in time, from the northern spring
  equinox (`SEASON_STEPS`). Names and documentation say "step", never
  "month".
- Stored temperature fields cover at least 20 K to 3000 K (acceptance
  criterion carried by #602 from #450).
- Tier-1 budget (2 min locally) is tight since #792: new tier-1 tests
  work on hand-built profiles and small grids only.

## Approaches

Two decisions were made with the user on 2026-11-30.

**What the world stores.**

- A. *Statistics only (chosen).* The twelve step temperatures live in
  memory during generation, in a value handed to the later stages (W3b,
  surface layers); the world stores a few statistics. About 5 fields, of
  the order of 23 MB for an Earth at 15 km.
- B. *The twelve steps stored.* Rereadable from the cache, but about
  55 MB more per world, and against the parent design's choice ("about
  ten fields, not twelve full months").
- C. *A plus the steps behind a debug option.* A second storage path for
  little use.

A was chosen: the parent design already made that call, and a single
function computes the steps, so a later stage of the same run reads
them without recomputing.

**How a cell's value is taken from the 36 band means** (in
`x = sin φ`, the variable the bands are equal in).

1. *Linear between band centres (chosen).* Each band mean is treated as
   the value at the band's centre; a cell interpolates linearly between
   the two centres around its `x`. Continuous, no seam; its error is
   the one `surface-temperature.md` already bounds (terms 1 and 2), with
   a polar term of its own (below).
2. *Conservative piecewise linear.* Each band's mean kept exactly, a
   limited slope within the band: the `h²` terms vanish, but small jumps
   appear at band edges, and the page would need a docs PR first.
3. *Conservative piecewise parabolic* (Colella & Woodward 1984):
   conservative and continuous, more code, a method to source first.

The user chose 1: faithful to the merged page, seamless, and the
discrepancy it introduces is small and measured by the check.

## How the temperature is built

For a keyframe whose `Surface.zonal` is `Some(profile)`, for each cell
`k` and step `s`:

1. **The band's value.** `x = sin φ` of the cell's centre. Band centres
   are `x_i = −1 + (i + ½)h`, `h = 2/36`. Between two centres the value
   is linear in `x`; poleward of the outermost centres
   (`|x| > 1 − 1/36`, about 76.5°) it extrapolates linearly from the two
   outermost centres. Land row or sea row by `relief.sea` (the mask is
   the authority, not the sign of a height).
2. **The coast** (land cells only). With `d` the great-circle distance to
   the nearest sea cell (`stats::distance_to`, no reach) and
   `w(d) = 1 − e^(−d/L)`, `L = 680 km`:
   `T = T_sea + (T_land − T_sea) · w(d) / ⟨w⟩`, where `⟨w⟩` is the
   area-weighted mean of `w` over the land cells of the cell's published
   band (the band that contains its `x`). A world without sea has
   `d = ∞` everywhere, so `w = ⟨w⟩ = 1` and the land row is used as is.
   `T_sea` and `T_land` here are the interpolated values of step 1.
   No cap on `w/⟨w⟩` (decided with the user on 2026-11-30, option A):
   a band whose land is mostly coast with a little interior has a small
   `⟨w⟩`, and its interior gets several times the row's swing (about 9
   for archipelagos at `w ≈ 0.05` plus a continent at `w ≈ 0.9`; Earth's
   `⟨w⟩ ≈ 0.77` gives at most 1.3). The merged law is applied as it is;
   the page's "Where it departs from the science" gains this case, and
   tier 3 measures the largest `w/⟨w⟩` per band on the oracle seeds. A
   high factor there opens a study (for example a reference `⟨w⟩`
   instead of the world's own), not a cap invented in the code.
3. **The height.** `T −= Γ_s · h_k`, with `h_k` the cell's height above
   the datum (the relief's zero: the sea level, or the area mean on a
   dry world). Sea cells take the sea's value at the surface (no
   cooling with depth). On a dry world, a cell below the datum is warmed
   by the same rate, as the law says.

**The lapse rate.** `Γ_s = γ(p_s) · g / c_p`. `γ` is 0 at or below
0.01 bar, 0.30 at 0.5 bar, 0.50 at or above 2 bar, linear in `log p_s`
between (Forget et al. 2013, Fan et al. 2023; the interpolation is the
page's calibration). `p_s` is `Atmosphere.surface_pressure`; `γ = 0` is
set before any logarithm, so an airless body (`p_s = 0`) is covered.
`g` is the bulk surface gravity. `c_p` is the specific heat of the
planet's own dry air at its global mean surface temperature (the user's
choice on #828, study 45 § 4): the timeline's gas weights converted to
partial pressures (`Weights::partial_pressures`), then
`PartialPressures::dry_heat_capacity(temperature)`, the code the
radiative column and the energy balance read (#828, NIST-JANAF tables).
One lapse rate per planet.

**Where the laws live.** `γ(p_s)` with its three points, `L` and
`w(d)`, and `Γ_s` itself go in `science` (sourced, calibrated or
derived values, with their doc-comment prefixes); `world` applies them.
The module's name is the plan's.

**Sea ice.** A `u8` categorical field, 1 on sea cells inside the
published `ice_edge` (`Cap { x }`: `|x_cell| ≥ x`; `Belt { x }`:
`|x_cell| ≤ x`; `Global`: every sea cell; `None`: none), 0 elsewhere.
Annual, as the edge the albedo used is.

## What the world stores (my calls)

- `climate.temperature.mean`: the annual mean (mean of the 12 steps).
- `climate.temperature.warmest`: the mean of the cell's warmest step.
- `climate.temperature.coldest`: the mean of the cell's coldest step.
- `climate.sea-ice`: as above.

Temperatures are `f32` in kelvin, stored `U16` over 20 K to 3000 K
(about 0.045 K per step of the quantisation). A share of the year at or
above 10 °C is not stored: 10 °C is a Köppen threshold, whose meaning on
another planet's year is #827's question; the surface layers compute
what they need from the in-memory steps. Export ramps for the three
temperature fields and the sea ice are added in `adapters`, and the CLI
accepts the new codes for `--field`.

**Which keyframe.** The present one, the only keyframe the CLI builds a
world for today; the climate step reads the same `PlanetState` as the
relief.

**No profile** (`zonal` is `None`, today the tidally locked planets):
the world keeps its relief and gets no climate field; the CLI reports a
code (`world.climate.no-zonal-profile`) rather than failing, whatever
the reason the profile is missing. #604 brings their climate. A body
without a solid surface already stops at the relief
(`world.relief.no-surface`).

**Out of the stored range** *(decided by the user, #837)*. A temperature
outside 20 to 3000 K is not clamped silently, as a clamp would store a
false value: the climate step returns `world.climate.temperature-out-of-range`
with the cell's value, and the CLI treats it as non-fatal like the missing
profile: the world keeps its relief, no climate field is stored, and the
run's notes carry the code (a cache hit repeats it). Three reference
runaway planets have a global mean above 3000 K, so this is not rare.
`unknown-gas` and `unknown-ice-edge` stay fatal. The range is #450's acceptance
criterion; a world that reaches it is a case to study, not to hide.

**Engine version.** `world::ENGINE_VERSION` goes from 2 to 3 (the
world's own counter; cached worlds are invalidated, never migrated).

## The tier-2 check of the mean

On the profiles and airs of the shared reference systems whose present
keyframe has a profile, laid on a coarse grid with a relief built by
hand (no world is generated outside tier 3): the map's annual mean with
the height term added back (`T + Γ_s · h_k`) is area-averaged and
compared with the timeline's global mean surface temperature. The
profile's annual mean is the solver's global mean by construction (mode
0 of the seasonal solve, `science::energy_balance::seasonal`); the plan
confirms which published value that is. Neither the mask nor the coast
moves an annual mean, so only the numerics can.

The tolerance is computed by the test from the annual band means it
checks, `M` being `max|T''|` estimated by second differences over `h²`.
The value compared is `Surface.surface_temperature`, which is the
`mean` handed to `seasonal` (`crates/system/src/planet/climate/settle.rs`,
lines 848-855, checked by the user on 2026-11-30); the plan confirms it
on the rebased code, and stops if they differ, since a difference would
need a term of its own. The land and sea rows have
equal annual means in every band by construction (`seasonal`'s doc:
"the 12-step means of land and sea are equal"), so the mask does not
enter the tolerance; on a world without sea the sea row is simply not
read.

The terms:

- interior (`|x| ≤ 1 − 1/36`, area share 35/36):
  `h²M/8 + h²M/24`;
- polar caps (`|x| > 1 − 1/36`, area share 1/36): linear extrapolation
  over up to `h/2` beyond the last centre gives, by the same error
  theorem, `max|(x − a)(x − b)| = (h/2)(3h/2) = 3h²/4`, so
  `3h²M/8 + h²M/24`;
- the area-weighted sum of those two, plus the quadrature error of the
  grid: the grid's area-weighted mean of the interpolated annual
  profile against the interpolant's exact mean, computed on the profile
  itself.

The polar term is a derivation to add to `surface-temperature.md`
(where the page says the plan needs one) in the same branch, so
`science-coherence-checker` sees page and code agree.

## Tests

Tier 1, on hand-built profiles and small grids:

- `γ` at its three points and 0.40 at 1 bar; `Γ_s` = 3.91 K/km at 288 K
  with the reference Earth air (the page's derived check).
- A CO₂/N₂ air: `g / c_p` for Mars, pure CO₂ at 200 K, 5.07 K/km
  against Forget et al. 2013's 5.05 (`docs/science/gas-heat-capacity.md`,
  check values).
- `w(d)` at 50, 680 and 1360 km (0.07, 0.63, 0.86, from the page).
- The interpolation reproduces a profile linear in `x` exactly, interior
  and polar.
- The coast weighting keeps each band's land mean equal to the land row.
- A sea cell is not cooled with depth; a dry world uses the land row
  unchanged.
- The sea-ice field for each `IceEdge` variant.

Tier 2: the mean check above, and the ice edge's geometry: the area
share of all cells (land and sea) inside the published edge against the
zone the edge bounds (`1 − x` for a cap, `x` for a belt, in
`x = sin φ`), within the grid's quadrature *(my call: the published
`ice_share` is capped by the water's reach and counts land ice, so it is
not the sea-ice field's area)*.

Tier 3: 15 km worlds of the oracle seeds, `mise run test:heavy`, the
census of the largest `w/⟨w⟩` per band (reported in the PR), and
downscaled 2:1 projections of the temperature fields for the user.

## Left to the builder

- The module names in `science` and `world`, and the shape of the
  in-memory value handed to later stages.
- Which reference systems the tier-2 tests use, and the sea-ice
  tolerance.
- Whether distances are computed once per world and shared with W3b.
- Memory: twelve `f32` steps for 2.3 M cells is about 110 MB. The
  in-memory value hides its layout behind an accessor (step, cell), so
  a later change of layout does not touch W3b; `generation-profiler`
  measures it, and any change of layout or precision is decided then,
  not guessed now.

## Documentation

- `docs/science/surface-temperature.md`: "In the app" says what the map
  does now, the interpolation chosen and the polar tolerance term, and
  the mostly-coastal band in "Where it departs from the science".
- `crates/world/README.md`: the climate step and its fields.
- CLI help for the new `--field` codes.
- `docs/science/energy-balance-climate.md` if the profile's mean and the
  global mean need a sentence.
