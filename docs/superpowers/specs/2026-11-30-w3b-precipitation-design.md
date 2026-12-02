# W3b precipitation: design

Step 5 of the [W3 spatial climate design](2026-11-28-w3-spatial-climate-design.md)
(issue #798, track #602, roadmap #427). The science is study 44
([Wiki 44](https://github.com/cyboooooorg/map-generator/wiki/44-precipitation)),
whose reader page is [precipitation](../../science/precipitation.md):
"In the app" holds the decided model, "Left to the plan of #798" the
open points this design settles. Decided with the user on 2026-11-30;
version numbers agreed with mapgen1 and mapgen3 the same day.

## Intent

W4 (Köppen-Geiger, biomes) needs a precipitation per cell with its
seasons, next to W3a's temperature. Legacy's rain was fitted without
sources; study 44 derives it instead. The water cycle is a partition of
the energy transport the system engine already computes, so it runs in
the engine (one code path per value) and `world` only spreads its band
values over the cells with the coast and the relief.

## Goals

- The system engine computes, per latitude band (36) and season step
  (12), the evaporation `E` and `P − E` from the seasonal energy
  balance's own transport, and the width of the Hadley cell `Φ_w`. The
  timeline publishes them, traced.
- `world` gives every cell a precipitation per season step (in memory,
  for W4) and stores three fields: the annual mean, the wettest and the
  driest step.
- The tests of study 44's "Earth check" and "Left to the plan" hold: η,
  A, the surface shortwave share, the energy-flux equator, the tier-3
  land against sea census.

## Non-goals

- A land supply limit (Budyko): #824. Land evaporates as the sea does.
- A meridional wind component, orographic rain on east-west ranges: #825.
- Wind-dependent coastal reach (#821), Köppen off Earth's year (#827),
  tidally locked planets (#604): no zonal profile, so no water cycle.
- Humidity or winds as published values; rivers, runoff, soil moisture.
- Köppen classes and biomes (W4).

## Anti-goals

- A second model of the energy transport in `world`, or a diffusion
  coefficient of the water cycle's own (Siler, Roe & Armour's `D_S`
  cancels: the cycle only partitions the engine's `F`).
- A number without `Source:`, `Calibration:` or `Definition:`; a
  tolerance or a pass range no source gives.
- `world` reading the kind of the central object, or writing back into
  the engine.
- Rain created or destroyed by the map: the map's weights only move a
  band's water; the band keeps the engine's `P`.

## Constraints

- Dependencies (`tools/guardrails`): the law in `science`, its wiring in
  `system`, the values in `timeline`, the spreading in `world`.
- Versions: `system::ENGINE_VERSION` 11 (mapgen1 holds 9 for #851 and 10
  for #852; whoever merges last renumbers the history comment),
  `world::ENGINE_VERSION` 6 (mapgen3). The contract change is additive
  (one optional member); mapgen1 confirmed no T11 change to the
  timeline.
- #851 moves the Bond albedos slightly (Earth 0.2930 to about 0.2916):
  tier-2 pinned values move when it merges; they are regenerated, not
  re-tuned.
- Cost: the water cycle runs once per published planet, after
  `seasonal()`, outside the albedo fixed point: cheap. The map's relief
  weight searches 600 km upwind per cell and step; `generation-profiler`
  measures the world before and after.
- No world generated outside tier 3.

## Approaches

How to split the work (user's choice: A):

- **A. Two pull requests** (chosen). (1) `science` + `system` +
  `timeline`: the law, its wiring, the contract, system 11; mapgen1
  reviews it as #796. (2) `world` (+ `adapters`, `cli`): the cells, the
  fields, the ramp, the census, world 6, `Closes #798`. Each reviewer
  stays in their crate; the world PR is small. `develop` carries both
  branches to show maps.
- B. One pull request. Simpler on `develop`, but large, and a system
  remark holds the map back.
- C. Three, the science law alone first. More cycles and reviews, and a
  first PR without a consumer.

Tier-3 pass criterion (user's choice: B):

- **B. Ordinal** (chosen): land drier than sea (ratio < 1), globally and
  between 40° S and 40° N; the direction of the inequality is Adler et
  al.'s (0.779, 0.937). Plus band conservation and `P ≥ 0`. The ratios
  are printed for the user to judge.
- A. Print only. C. A range around Adler's values: no source sets the
  tolerance.

## PR 1: the engine (my calls unless marked)

### The flux at the band edges

The study left open "the numerical derivative of `F_q` at the band
edges". There is none to take: `seasonal()` solves Legendre modes in
closed form, so the transport

```text
F(x, t) = −2π a² D (1 − x²) ∂T̄/∂x,   T̄ = f_L T_L + f_W T_W
```

is exact at any `x` from the same modes (`legendre` and its derivative).
`seasonal()` returns, next to the band means, the step-mean `F` and `T̄`
at the 37 band edges (the step mean of a linear function of the modes is
the function of the step-mean modes). The water flux `F_q` is formed at
each edge, and per band

```text
E − P = (F_q(x_{b+1}) − F_q(x_b)) / (2π a² h L),   h = 2/36
```

a finite-volume balance: `F = 0` at the poles, so `⟨E − P⟩ = 0` exactly,
whatever the resolution. `F_q`'s factors (`q*`, `dq*/dT`, `h`) read the
edge's `T̄` from the modes, not an interpolation of band means.

### The law (`science::energy_balance::moisture`, ported from study 44)

Per band and step, in this order (page "In the app", steps 1-5):

1. `η(T̄, p_s) = 1 / (1 + β₀)` with the planet's air: `q*` at the surface
   pressure, the dry air's `c_p` from the published gas weights, the
   saturation curve and latent heat of `science::water`. No value where
   `e_s ≥ p_s`.
2. `A = s · Q Ĥ a`, the band's absorbed sunlight at the top times one
   share `s`; `LE = η A`. Polar night: `A = 0`, `E = 0`.
3. Hadley share `w(x) = exp(−(x − x₀)² / σ_x²)`, `x₀(t)` the energy-flux
   equator, the study's `argmax T̄`, exact: `T̄` is a polynomial in `x`
   (the step's Legendre modes), so the warmest of the poles and of every
   real root of `dT̄/dx`, found by splitting `[−1, 1]` at the roots of
   the next derivative and bisecting each monotone piece, with `T̄(x₀)`
   read from the modes (PR #858's second fix wave: edge brackets, or
   linear interpolation read at a pole, could miss the maximum and run
   the Hadley branch backwards),
   `σ_x = 0.6 sin Φ_w`; `h_T = 1.06 h(x₀)`, `h = c_p T + L_v RH q*`
   the moist static energy at 80 % relative humidity (`L_v` over ice
   too, so `h` grows with `T`).
4. `F_q` at the edges, `E − P` per band as above.
5. `Φ_w`: Guendelman & Kaspi's descending-branch law, each input clamped
   to their tested range, capped at 90°.
6. The cap: the global mean `L⟨E⟩ ≤ (1 − a_B − s_air) S` with the shortwave
   budget's Bond albedo and air absorption (the surface share of the
   light); `E` scaled down uniformly where it binds.
7. No negative rain: where `E − P > E`, `P = 0` and `E` is raised by the
   difference.

`A_E` becomes the share `s` (Earth's 122.1 / 239.6 = 0.510 in the study).
**Refit in the model that runs:** `s` is a `Calibration:` constant,
fitted by a tier-1 test that runs the law on `seasonal()` with Earth's
law inputs (as `NU` is, `ncc81_northern_mode`) and asserts Earth's
global mean `L⟨E⟩` is 80 W m⁻² (Trenberth et al. 2009) within the fit's
rounding. The page's calibration section gets the refitted value.

The constants (0.6, 1.06, 80 %, 30°, the exponents and clamps,
`s`) each carry `Source:` or `Calibration:` from the page. `Γ_m` for the
map (PR 2) needs `radiation::column`'s private `saturated_step`: PR 1
exposes a public `moist_lapse_rate(air, T, p) -> K/m` wrapping it (one
code path), with its tier-1 test against the page's 5.92 to 3.83 K km⁻¹.

### What the timeline publishes

On `timeline::planet::ZonalClimate`, a new member:

```rust
pub water: Option<Traced<ZonalWater>>,

pub struct ZonalWater {
    // E, after the clamp
    evaporation: Vec<[KilogramPerSquareMetreSecond; SEASON_STEPS]>,
    // P − E
    net: Vec<[KilogramPerSquareMetreSecond; SEASON_STEPS]>,
    // Φ_w
    hadley_edge: Radian,
}
```

- Mass flux, kg m⁻² s⁻¹ (a new `science::units` unit; 1 kg m⁻² s⁻¹ is
  86 400 mm a day, a `Definition:`). `P` is not stored: `ZonalWater::
  precipitation(band, step) = E + (P − E)`, one accessor, the only place
  `P` is formed. Checked like `SeasonalProfile` (`try_from` a raw form:
  36 rows, finite values; `P ≥ 0` within rounding).
- `None` where the water cycle does not run: no air, `e_s ≥ p_s` in every
  band and step, or no sea and no water inventory (pending #855). A band
  or step past `e_s ≥ p_s` inside a running cycle has `E = 0`.
- Cause codes (`system/src/planet/codes.rs`):
  `planet.surface.zonal.water`, with children `…water.evaporation-share`
  (η, A per band visible in the tree), `…water.hadley-edge`,
  `…water.flux-equator` (`x₀` per step: traced, not a timeline field).
- `system::ENGINE_VERSION` 11; `crates/timeline/README.md` and
  `crates/system/README.md` document the member and codes.

### Tier 2 (reference systems)

- Every reference with a zonal climate and liquid water has `water`;
  the others have none.
- Band conservation: the area mean of `P − E` is 0 per step (1e-9 of
  `⟨E⟩`); `P ≥ 0` everywhere.
- The reference Earth (`EARTH_LIKE_REFERENCE`): prints `η` and `A` of
  its bands, its global `L⟨E⟩`, its surface shortwave share; asserts the
  share is at least 0.235 (the cap does not bind, page "Earth check");
  prints `x₀` by step against 5.3° S to 7.2° N, the observed seasonal
  range of Earth's zonal ITCZ ("varies from 5.3 S in the boreal winter
  to 7.2 N in the boreal summer", Donohoe et al. 2013; the ITCZ is the
  energy-flux equator within 1-2°, Bischoff & Schneider 2014). The
  reference's tilt is drawn, not Earth's, so the assertion runs in
  tier 1 on Earth's law inputs (23.44°), every step's `x₀` inside the
  range (study 44 § 4 calls it a check, not a fit).
  Its spin (0.062 d) is faster than Earth's: the Hadley edge's rotation
  clamp is asserted to have acted. The surface share of the light moves
  with T11 (#851 and #852 change `absorbed_by_air`); the 0.235 floor has
  margin.
- Golden digests and pinned planets regenerated.

## PR 2: the map (my calls)

- **Band to cell:** `world::climate::band_value` (the temperature's
  linear interpolation between band centres), on `P` per step.
- **Wind:** easterly where the cell's `|φ| < Φ_w`, westerly elsewhere;
  "upwind" is the next cells east or west along the cell's parallel
  within 600 km, on the grid's own neighbours.
- **Weights:** inland decay `exp(−d / 600 km)` (`stats::distance_to`,
  sea at 1); relief `W = (1 + g h_w) exp(−h_r / (k H_m(T_c)))`, with
  `T_c` the band's step temperature carried up `moist_lapse_rate` from
  the datum to the crest; then renormalised per band and step so the
  band keeps the engine's `P`.
- **In memory:** `world::climate::precipitation(forcing, grid, radius,
  height, sea) -> Rain`, `Rain::at(step, cell)` in kg m⁻² s⁻¹, as
  `Steps`.
- **Stored fields** (`world::climate::fields`): `climate.precipitation.mean`,
  `.wettest`, `.driest` (the per-cell annual mean, largest and smallest
  step), `Values::F32`, `Storage::U16` over a range set in the plan from
  a sourced record (the wettest observed site's annual rain, with its
  source, and its relation to the model's largest weight); a value past
  it is clamped and noted, as #841 does for temperature.
- **No water cycle:** no precipitation fields, a non-fatal note
  `world.climate.no-water-cycle` (wired in `cli` as
  `world.climate.no-zonal-profile` is).
- `adapters::png`: a precipitation ramp; `crates/adapters/README.md`.
- `world::ENGINE_VERSION` 6.

### Tier 3

`climate_census.rs`: for every reference planet with a water cycle, at
15 km, prints per band and globally the land and sea mean `P`, the
land-to-sea ratios against Adler et al. (0.779 global, 0.937 at 40° S
to 40° N), and asserts: each band's area mean equals the engine's `P`
(1e-6 relative), `P ≥ 0`, and both ratios below 1 (user's criterion B).
Also run on the oracle's seeds (seed 15 planet c), with 2:1 projections
for the user.

## Tests (tier 1)

- The law against study 44's Earth check: on Earth's annual observed
  profile, `D_E`, 1 atm, the page's table (`E`, `E − P`, `P` at the nine
  latitudes, within the table's rounding), global means 80.00 W m⁻²,
  sign changes near 9.6° and 37.7°.
- `η(288 K, 1000 hPa) = 0.626` (Siler, Roe, Armour & Feldl: 0.63), the
  pressure series, the slope inside O'Gorman et al.'s range at 280 and
  288 K.
- `Φ_w` and `σ_x` on the page's cases (Earth 0.300, quarter rotation
  0.493, sixteenth capped, 10 bar 0.227).
- The edge flux from the modes against a finite difference of the band
  means on a smooth profile; `F = 0` at the poles.
- The map's rules on hand-built fields: decay, the relief weight on a
  hand-built ridge (the Olympics' ratio 0.133 with `k = 0.570`),
  renormalisation, wind belts around `Φ_w`.

## Calls settled after the builder check (mine)

- **Where the cycle runs.** `water` is `Some` only for a planet whose
  published surface has a zonal climate, air (`p_s > 0`) and a water
  sea, liquid or frozen (`ocean_share > 0`, which #794 keeps for a frozen
  sea). A planet with air and no water sea (dry land, hydrocarbon or
  nitrogen seas, #773) gets `None`, until #855 (with #824's supply limit):
  the study leaves that case open and an evaporation with no water to
  supply it would be invented. An ocean world with no land runs; the
  census skips its land-to-sea ratio.
- **The share `s` is fixed** for every planet (the page: Earth's ratio of
  available energy to absorbed sunlight, kept everywhere); the cap is
  what protects a planet whose surface gets little light. The law takes
  `s` as an argument, so the tier-1 test of the page's table runs it with
  the study's 0.510 on Earth's observed profile, and the engine passes
  the refitted constant. If the refit differs from 0.510, the page's
  table stays (it is the study's derivation) and the calibration section
  gives both.
- **Order, as the page lists it:** `E` (capped globally), then `E − P`
  from the flux, then the clamp. The cap scales `E` and so `P`; `E − P`
  is fixed by the flux. Where the clamp then raises `E` and `P`, the
  global rain can pass the cap again: not resolved by any source, so it
  is reported as a cause-tree value and added to the page's departures,
  not iterated.
- **Linearity of the edge flux.** `seasonal()` holds the co-albedo at the
  annual ice edge, so the problem is linear in the modes (module doc)
  and the step mean of `F` is `F` of the step-mean modes. The edge flux
  uses the same `D` and `f_L` the solve uses, passed through, not
  recomputed.
- **The shortwave budget** for the cap's surface share of the light is
  recomputed at the settled climate (`ClimateBody::zonal`: the settled
  temperature, air and ice extent the profile is drawn at), by the same
  `shortwave_budget` loop as the derived albedo, not carried from the
  fixed point: the fixed point's result holds the albedo and the
  emissivity, not the air's absorbed share, and the published Bond
  albedo goes through the runaway's albedo. One more budget per planet
  keeps the light at the profile's own state, and its causes that
  state's.
- **Clamps of `Φ_w` are traced:** the cause node records each input, its
  clamped value and whether the 90° cap acted.
- **The world `FORMAT`** is bumped only if adding three fields needs it
  under the catalogue's rules; the plan checks.

## PR 2: calls settled before the plan (mine, approved 2026-12-01)

After PR 1 merged (main a486d192, system 11) and a recon of
`world::climate`. World version 6 reconfirmed with mapgen3.

- **H_m in `science`.** A law `saturation_scale_height(air, T, p, g)`,
  `1 / ((α − 1/T) Γ_m)` with `α = L / (R_v T²)` and the engine's own
  `moist_lapse_rate` (one code path), `L` the condensate's at `T`
  (sublimation's below 273.16 K). PR 1's finding that the study's
  2.15 km at 273 K does not follow from that formula was wrong: it took
  `L_v`; with sublimation's `L` the study's `Γ_m` gives 2.15 km. `H_m`
  moves only through the engine's `Γ_m` (about 2.16, 2.73, 2.98, 3.46
  and 4.85 km at 273, 280, 283, 288 and 300 K); `k` is refit so that
  `k · H_m(T_c) = 1.20 km` at the Olympics, the page's calibration table
  recomputed, Wiki study 44 updated (H_m, `k`, § 10), #856 closed.
- **`Forcing`** carries the published `ZonalWater` (optional), the dry
  air's partial pressures, `p_s` and `g`, read in `Forcing::read`.
- **Wind is per cell, not per step.** `Φ_w` is one annual value, so the
  direction (easterly where `|φ| < Φ_w`) and the upwind window (600 km
  along the parallel) depend on the cell only: `h_w` and `h_r` are
  computed once per cell, on a precomputed east and west step index
  over the grid's neighbours (the builder's question, settled). Only
  `H_m(T_c)` varies by step. Settled again at the build: the upwind
  window samples the cell's parallel every half cell through
  `Grid::index_of`, since stepping to the neighbour index drifted up to
  about 6 cells off the parallel (commits 85f0c9ff, ece11045).
- **`T_c`** is the band's sea row at the step (`band_value` at the
  cell's latitude), at the datum, carried up `Γ_m` to the crest's
  height (the highest cell of the window; since the oracle, the top of
  the land run `h + h_r`, the crest that casts the shadow). A sea cell's
  height is 0.
- **Band to cell and renormalisation.** `P` interpolated by
  `band_value`, clamped at 0 (the poleward extrapolation can go
  negative), times the two weights, then scaled per band and step so
  that the band's area mean equals the engine's `P` (1e-6 relative).
  The slope inside the band is kept; a band with `P = 0` stays dry.
- **Storage range.** `climate.precipitation.wettest` is a step value,
  so the range is set by the wettest calendar month on record: 9300 mm
  at Cherrapunji, July 1861 (WMO, Guide to Hydrological Practices, WMO
  No. 168, 5th ed., 1994, through the Bureau of Meteorology's table of
  world record rainfalls), that is `9300 / (31 · 86400)` = 3.47·10⁻³
  kg m⁻² s⁻¹; the range is 0 to that. A value past it is clamped and
  noted (`world.climate.precipitation-clamped`), as #841 does.
- **No water cycle:** no precipitation fields, the non-fatal note
  `world.climate.no-water-cycle`.
- **PNG:** one precipitation ramp on a fixed scale (worlds compare).
  #839 (temperature ramp scaled to the body) stays out: step 43 of T0
  (#602), after #798 (user, 2026-12-01).
- **Cost:** `generation-profiler` measures the world before and after.
- **After #869 (user, 2026-12-01).** The census failed criterion B on
  MGS 20230 b (land/sea 1.165, 1.015), mostly from the planet's
  geography (1.186 with no weights). The windward rise is measured from
  the lowest height within 40 km (Daly et al. 2002), not from the lowest
  point upwind, which was often the sea and boosted every plateau. The
  census asserts the land/sea ratio at equal latitude < 1 globally and
  at 40° S–40° N (Earth 0.783 and 0.916, GPCP v2.3), the raw ratios
  printed beside Adler et al.'s.
- **After the oracle (user, 2026-12-01).** The 15 km render showed rain
  shadows as rectangles the full width of an ocean, with straight edges
  along the parallels: the lee `exp(−h_r/(k H_m))` kept the crest's
  shadow over the 600 km window, sea included. Variant B′ of Wiki study
  44 § 12 is taken: the same law and `k` = 0.570, with `h_r` over the
  land since the sea only (the sea resets the air, Hergarten & Robl
  2022, p. 2074), and the reach read at the top of that land run,
  `h + h_r`. A near term fading over 30 km (model B) was tried and
  dropped: it forced `k` to 0.161, a lee of 0.0008 just behind a crest,
  and the fit hung on Sequim's distance. No decay over land and no
  spread across latitude (#883) are departures.

## Left to the builder

- The exact signature changes of `seasonal()` / `Profile` for the edge
  values, and where the shortwave budget reaches `zonal_of`.
- The storage range of the precipitation fields, with its source
  (settled above).
- Whether the upwind search walks the grid or a precomputed row index.

## Documentation

- `docs/science/precipitation.md`: "In the app" (it runs, with the
  refitted share), "Left to the plan" removed, departures unchanged.
- `docs/science/energy-balance-climate.md`: the edge flux.
- Crate READMEs (`timeline`, `system`, `world`, `adapters`), the W3
  design's step 5 marked done, the engine version histories.
