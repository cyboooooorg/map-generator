# T11 code 2: the upper atmosphere's RCE and its loop over the balance: design

Issue #852, step 2 of track T11 (#757, roadmap #427). The science is
Wiki study 46
([46-column-upper-atmosphere](https://github.com/cyboooooorg/map-generator/wiki/46-column-upper-atmosphere)),
§ 2, § 3, § 5, § 6 and § 8 items 2 to 5, and the three points #851 left
here (the comments "From #851" on #852). Decided with the user on
2026-12-01.

Superseded in part on 2026-12-28 by Wiki study
[83](https://github.com/cyboooooorg/map-generator/wiki/83-rce-sets-surface-temperature),
§ 18: the RCE sets the surface temperature itself, so the pass has no
relaxation and no balance re-solved under its profile.

## Intent

The climate column holds its stratosphere at the skin temperature from
the first radiative level up. Study 40 measured it 7 to 9 K cold at 0.2
to 0.3 bar and 56 K cold at 1 hPa on Earth; the outgoing longwave, the
greenhouse and the carbonate thermostat's CO₂ all read that column.
Issue #851 gave the sunlight at every level; #852 puts a radiative-convective
equilibrium (RCE) above the tropopause, solved once per
planet on the settled climate, and repeats the balance under it until
the surface settles (study 46, option A).

## Goals

- `science` computes the infrared fluxes at every level cheaply, solves
  an RCE for a column given its shortwave heating, and builds the
  climate column with the RCE's temperatures above the tropopause
  (rule C below it, decision 4) and the cold trap's water of § 5.
- The heating, the albedo and the air's absorbed share come from one
  shortwave computation lit by diffuse light at the top (decision 1).
- Ozone's cross-sections follow each layer's temperature (decision 2).
- The system engine runs the outer loop on the settled climate only,
  with the stop rules of § 6; the root finders never call the RCE.
- Tier 1 grows by at most 5 s over the whole of T11; no test is removed.

## Non-goals

- Titan's haze by height (#750), methane's near infrared by layer
  (#752, after #721), Mars's dust (#845), the model Sun's ultraviolet
  (documented departure of `SPECTRA.md`).
- Why the balance fails under an RCE profile on an unregulated hot
  Earth (#850): this design only stops the loop there.
- The cost of the beam terms on the albedo path (#859).
- Steam runaways' columns (study 41, #781).
- Publishing the upper atmosphere's profile in the timeline.

## Anti-goals

- An RCE called inside a root finder, or on a trial climate.
- A value fitted on the reference planets; a test window widened to
  pass.
- A thread-local or any other hidden state carrying the profile (the
  probes did): the profile is an argument.
- Two shortwave computations of the same absorption on different grids
  or lights inside the loop.

## Decisions (user, 2026-12-01)

### 1. One light for the heating and the albedo: diffuse

Measured on Earth's column at 288 K on the albedo's grid (throwaway
probe off main 806728b0, not committed), the light absorbed above each
level, W/m²:

| Above | Beam, μ₀ = 2/3 | Diffuse | Difference |
| --- | --- | --- | --- |
| 0.10 bar | 12.26 | 12.70 | +0.45 (+3.6 %) |
| 0.22 bar | 13.94 | 14.44 | +0.50 (+3.6 %) |
| The ground | 56.76 | 58.30 | +1.54 |

(All-sky; clear sky +0.52 above 0.22 bar, +1.75 in all.) The probe's
diffuse fluxes close on `Paths::budget` within 1e-6. A third of #851's
gap lies above the first radiative level, where the RCE reads the
heating.

The global mean over the sunlit hemisphere weights each zenith angle by
μ₀ dμ₀, which is diffuse light from every direction: the argument that
makes the diffuse set-up exact for a Bond albedo makes it exact for the
global-mean heating too. Cronin (2014)'s μ₀ = 2/3 is the best single
angle; the code's diffuse light has the effective cosine 1/1.66 = 0.60,
inside his absorption-weighted range of 0.550 to 0.686 (Table 1).

Nothing in the engine reads `Paths::fluxes` today (it carries
`expect(dead_code)` for #852), so lighting it differently moves no
engine output. So `Paths::fluxes` is lit by diffuse light at the top in the engine:
the light at the top of `Adding` is diffuse (no beam, a diffuse flux of
1), as `Stack::on_diffuse` lights the albedo. The beam stays available
for the tests that light each RFMIP site at its own μ₀ (the light at
the top becomes an argument). The departure "The albedo and the heating
are lit differently" of `docs/science/radiative-transfer.md` goes;
"The light at the top" is rewritten with the measurement above. This
reverses the heating half of #851's choice, on this argument.

### 2. Ozone's cross-sections at each layer's temperature

`tools/opacity-table --ozone` reduces all eleven temperatures of
Serdyuchenko et al. (2014)'s file (193 to 293 K, steps of 10 K) instead
of two (provenance unchanged, `OPACITY.md`; derived numbers only, CC BY
3.0 paper). `CrossSections` gains an accessor linear in temperature
between the measured temperatures, held at 193 and 293 K outside them
(a documented departure for colder or hotter layers). A shortwave layer
reads the mean of its two levels' temperatures.

The albedo's own column outside the loop (`levels`, skin 0: no
stratosphere, temperatures no table covers above the first radiative
level) keeps 223 K, Calibration 4 of `ozone.md`, as today: the levels
say whether their temperatures are real. So outside the loop no planet's
albedo moves, and the science pull request changes no engine output.

### 3. Inside the loop, the albedo reads the RCE's levels

At each pass the shortwave runs once on the pass's levels, which are
the RCE's own grid: the infrared column's levels (`Profile::CLIMATE`)
up to its top, the RCE's temperatures under rule C (decision 4),
ozone at each layer's temperature. One grid for the heating, the albedo
and the air share, so no remapping (my call; the grid is finer than
`Profile::SHORTWAVE`, so the plan measures the cost per pass first). It it gives
the heating for the next RCE and the albedo and air share under which
the balance is re-solved (held fixed during that root search). About
7 ms per pass. This refines option A's "the settled albedo": the
settled albedo is recomputed on each pass's profile.

### 4. The cloud in the RCE's infrared, and the tropopause (rule C)

Wiki study 46 § 9 (decided with the user, 2026-12-01). The RCE's
infrared carries the climate column's cloud screen (`Sky::Cloudy`: a
grey screen at `CLOUD_TOP_SHARE` of the surface pressure, weight cover
times emissivity) both ways: above it, the upward light is
`(1 − w) F↑clear + w F↑cloud`, the cloudy share starting at the screen
as a black body at its temperature; below it, the downward light is
`(1 − w) F↓clear + w F↓cloud` likewise (Manabe & Wetherald 1967,
Table 1, black clouds in their RCE).

The cloud makes stable pockets under the screen (up to +5.4 K at 0.70
bar on the M-dwarf Earth). Rule C: the **tropopause** is the base of
the topmost unbroken radiative region of the RCE (levels warmer than
its adiabat). Above it the column takes the RCE's temperatures; below
it, the current adiabat plus the RCE's excess over its own adiabat
(zero where convective), the humidity law read at that temperature.
Stable layers stay radiative, as Manabe & Wetherald's requirement 4
says, and the troposphere still follows the surface in a root search.

Accepted departure: with the cloud, the ozone Earth's lower
stratosphere is 13.8 K under the U.S. Standard Atmosphere at 0.1 bar
(§ 4 had 5 to 10 K), the single global-mean column under a screen at
the mean cover; documented in `radiative-transfer.md`.

### 5. Two pull requests

1. **Science** (`feat/852-rce-science`): diffuse light for the
   fluxes, ozone's accessor and table, the per-level infrared sweep,
   the RCE, `with_column` and the balance taking an optional profile.
   Tier-1 tests on constructed columns. No engine output changes, no
   version bump.
2. **System** (`feat/852-rce-loop`, from main once 1 is merged): the
   outer loop, `system::ENGINE_VERSION` bumped to the next free
   number when it merges (13 goes to #868, agreed with mapgen3 on
   2026-12-01; stale, see "Amendments"), tier-2 pins moved,
   `mise run test:heavy` pasted in the pull request.

## Design

### Science

- **Infrared fluxes per level** (`radiation/column.rs`, beside
  `radiate`): the two-sweep form of study 46 § 2, ported from the
  probe `~/Developer/mg-t11-loop` (`crates/science/src/radiation/column_rce.rs`,
  `fluxes`), on main's pieces (`Column::level`, `spectrum::fast_level`,
  `deepen`, `summed_bins`, `Depths::above`): at most three key gases per
  bin (slant depth over 1e-2), weaker ones (over 1e-6) as a layer-mean
  overlap, the rest dropped; a layer-depth cache (about 3 MB for 80
  layers). Its outgoing flux matches `radiate` within the study's 3e-4
  W/m² on the CERES column (4e-4 under a clear sky since the user's
  ruling, see "Amendments"). The cloud screen as decision 4 says, placed
  in its layer as `radiate` places it, so that the cloudy column's
  outgoing flux also matches `radiate`.
- **The RCE** (`science`, a module beside the column): accelerated
  Λ-iteration with Anderson mixing of depth 3, a 15 K step cap, the
  convective floor `T = max(T_radiative, adiabat)` at a fixed surface
  temperature (the column's own adiabat continued without the skin), a
  tolerance of 1e-4 of the outgoing flux. Input: the gases, the surface
  temperature, gravity, the grid, the shortwave heating per layer
  (`Fluxes`, diffuse), the previous profile as a start, on the climate's
  cloudy column (`Profile::CLIMATE`). Output: a profile type (the
  temperatures above the tropopause on ln p, the excess below it, the
  tropopause, the cold point) and a convergence flag. No Newton (study
  46 § 2).
- **The column** (`with_column`): takes an optional profile. Below the
  profile's tropopause, the current adiabat plus the profile's excess
  (rule C, decision 4). From the tropopause up, the column switches to
  the profile's temperatures at the first level where the adiabat plus
  excess is no warmer than the profile (so the switch rises with a
  warmer surface and the temperature stays continuous there; with a
  colder surface it happens at the tropopause, a step whose size moves
  continuously with the surface): the outgoing flux stays continuous
  in the surface temperature for the root finder (a tier-1 test). The
  cold trap at the profile's cold point: water `min(saturation over
  ice, max(humidity law, r_min))`, `r_min` = 3e-6 g/g (Manabe &
  Wetherald 1967, eq. 3) converted by the dry air's molar mass; CO₂ and
  N₂ capped by their saturation as today. `outgoing_longwave`, its
  cache key and `surface_temperature` take the optional profile; with
  none, every result is bit-identical to today.
- **Numbers.** Every new number gets its doc comment: `Source:` (Manabe
  & Wetherald's floor, Serdyuchenko's temperatures) or `Calibration:`
  for the numerical choices measured by study 46's probes (key-gas
  thresholds, Anderson depth, step cap, tolerance share, relaxation
  0.7, the 0.01 K stop, the pass cap), each with its line in the pull
  request description and a calibration section in its page.
- **Pages.** `radiative-transfer.md` (the RCE, the lights, the
  departures of study 46 § 7), `ozone.md` (the temperatures),
  `water.md` or wherever the cold trap is told (the floor).

### System

- **Where.** After `solve` in the settled climate (`settled.rs`,
  `climate_of`), before `record`; never in `branches`, the chains'
  trial climates or a root finder.
- **Skipped.** Airless bodies, runaways with water, surfaces above
  647 K (the probe's rule for steam), and planets whose climate did not
  converge.
- **A pass.** Shortwave on the current levels (decision 3) → RCE from
  the previous profile → relax `T ← T + 0.7 (T_RCE − T)` → the balance
  re-solved under the pass's albedo and the settled emissivity
  (`under_light`), the thermostat's planets keeping their surface and
  moving their CO₂.
- **Regulated planets.** The thermostat holds the surface at 288 K;
  each pass's RCE runs on the gases of the previous pass (its CO₂), and
  the re-solved balance moves the CO₂ (`under_light`'s thermostat
  branch, as the probe did).
- **Stops** (my calls, from the loop probe's rule): the loop ends when
  the surface moves under 0.01 K and the profile under 0.05 K at every
  level between two passes, which also ends a regulated planet's loop
  once its CO₂ and profile settle. It fails on: a pass cap of 8 (Titan,
  the study's slowest, took 4 at w = 0.7 and 8 at w = 1); an
  oscillation, two successive surface moves of opposite sign with the
  second no smaller than the first; a failed balance or RCE. These
  numbers carry `Calibration:` comments.
- **On failure** the whole pre-loop settled climate is restored (every
  field of `Settle`, the gases with their CO₂, the albedo), as if the
  loop had not run, and the cause trace says why the loop stopped
  (#850). The zonal climate runs after, on whichever state is kept.
- **After the loop.** The zonal climate is recomputed from the new
  global state (the probe skipped it, and `the_reference_planets`'s
  "the bands' mean is the published temperature" failed).
- **Causes.** New codes in `system`'s `planet::codes` (the passes'
  count, how the loop ended: settled, capped, oscillating, failed),
  recorded by `climate/record.rs` from the loop's own result, with
  their text in `adapters`' catalogue. Codes are strings in `system`:
  no change to the `timeline` contract.

## Constraints

- Budgets (the user's, 2026-11-30): tier 1 at most +5 s over T11, no
  test removed; slowest tests move to tier 2 only with the user. Tier 2
  measured on the probe: 26.8 to 27.2 s without the loop, 29.4 to
  29.6 s with it (+2.5 s, three runs each, one outlier at 37.7 s).
- Stop and ask the user: tier 1 over budget, a test window to widen, a
  value outside the study's measured ranges (§ 3 table, § 4, § 5).
- mapgen2 edits `radiation/column.rs` (`moist_ascent`, `height_slopes`
  on `feat/798-precipitation-map`): tell mapgen2 before the first
  commit to that file; #852 leaves `moist_lapse_rate` alone.
- RFMIP's LBLRTM data stay uncommitted; only cited values (0d90c410).
- The probe worktrees `mg-t11-sw`, `mg-t11-rce`, `mg-t11-loop` stay
  until this design is written, for reference.

## Left to the builder

- The exact profile type and where the RCE module sits in `science`.
- The tier-1 tests, within these rules: expected values from sources
  or definitions (the converged profile's net flux divergence equals
  its heating at every radiative level; the floor holds; a column with
  no shortwave absorber tends to the skin at the top (dropped, see
  "Amendments"); the two-sweep
  against `radiate`; § 5's rule on its table's cases; the column with
  no profile bit-identical to today), each under 10 s in the test
  build; one small tier-1 test of the loop's oscillation stop on a
  constructed case.
- Whether the RFMIP heating tests' expected windows still hold with
  ozone at the sites' temperatures (they stay lit by the beam at each
  site's own μ₀): today the stratopause layer is +15.0 % over LBLRTM
  against a +25 % bound; the study measured 233 K instead of 223 K
  raising it by 0.07 K/day. If one fails, stop and ask.
- The probe code is in uncommitted files of `~/Developer/mg-t11-loop`
  (`crates/science/src/radiation/column_rce.rs`,
  `crates/system/src/planet/climate/rce_loop.rs`, the diff of
  `column.rs`): read it there; the worktree stays until #852's code is
  written.

## Amendments (2026-12-02)

What the science part (`feat/852-rce-science`) changed against this
design, recorded after the end-of-branch reviews; the text above is
left as decided on 2026-12-01.

- **The sweep's threshold.** The clear-sky sweep is held to 4e-4 W/m²,
  not the study's 3e-4: unrounded, the port misses `radiate` by
  3.41e-4 and the full expansion by up to 3.26e-4 at a level. The user
  ruled on 2026-12-01 to keep three key gases and 4e-4 rather than pay
  four's 91 ms; the cloudy sweep keeps 3e-4 (2.5e-4 measured). Study 46
  § 2 was corrected on the Wiki.
- **The skin at the top.** The tier-1 case "a column with no shortwave
  absorber tends to the skin at the top" was dropped: the column's
  gases are not grey, so its top is colder than the grey skin, and no
  source gives a window to hold it to (ruled in the branch's session,
  2026-12-01).
- **The stratopause's target.** Earth's 1 hPa was first held to the
  U.S. Standard Atmosphere's 270.6 K. After study 46 § 10 and #877
  (the model Sun's ultraviolet), the user moved the target on
  2026-12-02 to RFMIP's global mean, 262.18 K, the window kept at 5 K
  (test `earths_stratopause_is_rfmips_global_mean`, on Earth's loop let
  settle). Measured after #877: 264.47 K at 1 hPa settled (262.60 K
  on the first pass), 205.51 K at 0.1 bar (202.55 K).
- **The lower stratosphere's departure** (decision 4): 13.8 K was the
  probe's; the port measured 13.2 K before #877 (diffuse light and the
  cloud's reflection), 14.2 K after on the first pass, 11.2 K on the
  settled loop (7.4 K at 0.01 bar), accepted by the user on
  2026-12-02.
- **Decision 1's table** was measured before #877. On the same column
  after #877: 10.50 against 10.93 W/m² above 0.10 bar, 12.14 against
  12.62 above 0.22 bar, 55.27 against 56.80 at the ground (about +4 %
  above 0.22 bar).
- **The engine version.** "13 goes to #868" is stale: main is at
  `ENGINE_VERSION` 14 (#877). This part changes no engine output and
  bumps nothing; part 2 takes the next free number when it merges.
- **The switch in σ.** The column switches to the profile at the first
  level at or above the tropopause compared in σ = p / p_s, the
  profile's first level being its ground, not in absolute pressure:
  in a balance whose surface pressure follows the vapour, the
  tropopause's level slid under the tropopause's pressure and took the
  adiabat, a step in the outgoing flux at the root (test
  `the_switch_holds_when_the_vapour_lifts_the_surface_pressure`). The
  excess under the tropopause is read in σ too (user, 2026-12-02;
  `UpperProfile::excess_in_sigma`, Wiki study 49 § 4): read in
  pressure, the thermostat's move of the surface pressure (about 2e-6
  bar a pass) made the first level read a sliver of the pocket above,
  over `RADIATIVE_MARGIN_K`, which forced one RCE step every pass and
  kept seed 7 and the Earth without O₂ from settling within the cap.
- **The RCE radiates its start's water.** The solve builds its column
  under the profile it starts from (the skin's on a first pass), so its
  stratospheric water is the cold trap of that profile and lags one
  outer pass. A first pass does not balance its own water: part 2's
  stop must also wait until a pass takes no step (Earth after #877: 7
  iterations from the skin, then 4, 1 and 0).
- **The tolerance at the start.** The stop is 1e-4 of the outgoing flux
  at the start, at least 1e-6 W/m² (the probe's), not re-read at each
  step.
- **The stop, part 2 (user, 2026-12-02).** The loop's stop goes back to
  "Stops" above: the surface under 0.01 K and the profile under 0.05 K
  at every level between two passes, read at the same σ
  (`UpperProfile::largest_move`), the excess under the tropopause
  included. The wait for a pass with no step (the water lag, above) is
  dropped: a profile that moves under 0.05 K has caught up with its
  water to within the stop.
- **The stop "2f" (user, 2026-12-03).** The profile's part of the stop
  is now per level: each level (the excess under the tropopause, the
  temperature above it, at the same σ, `UpperProfile::moves`) may move
  between two passes by at most max(ε_i, 0.05 K), with
  ε_i = τ / max(λ_i, `LAMBDA_FLOOR_W_M2_K`), τ the pass's RCE tolerance
  and λ_i its Λ diagonal at level i (`solve_rce` returns ε_i). The
  0.05 K is kept as a floor; the surface's 0.01 K is unchanged. ε_i is a
  diagonal estimate, not a strict bound (Wiki study 49 § 6).

## Amendments (2026-12-03): part 2 and the open questions as decided

What `feat/852-rce-loop` changed against this design and the plan's open
questions (D1 to D6), decided with the user on 2026-12-02 and 2026-12-03.

- **D1, #916** (`CLOUD_EMISSIVITY` refit under the RCE profile): right
  after this pull request, in its own, tried on `develop` with this one.
- **D2, #910** (the sweep's tail band on a hot column): measured and fixed
  here; the sweep's levels take the tail through `beyond` (radiative
  transfer page, "Where it departs").
- **D3** (pockets of Mars, Titan, the M-dwarf Earth, the ozone Earth,
  remeasured with the loop): done here, a tier-3 census; rule C stays.
- **D4, #850** (no root under an RCE profile on a hot unregulated planet):
  a guard only. The loop ends `oscillating` or `failed` and the pre-loop
  climate is kept, with the codes `planet.climate.upper.passes` and
  `planet.climate.upper.end`; #850 is traced after, on this loop.
- **D5** (the stop): superseded by the stop "2f" above (the surface under
  0.01 K, every level under max(ε_i, 0.05 K)).
- **D6** (tier 1 over its budget): the two chain tests that looped the
  RCE (about 5.6 s each) were split instead of moved: the draw-level part
  of the asked composition stays in tier 1, and the paths of the asked
  earth-like (composition and obliquity as input leaves, the class read
  against the state) are asserted on reference 7 of `regression`
  (user, 2026-12-03). No nextest exception remains.
- **Where the loop runs.** On every settled climate except airless
  bodies, runaways that keep water, surfaces above water's critical
  point and climates that did not converge. It ends `settled`, `capped`
  (8 passes), `oscillating`, `failed` or `skipped`; any end but
  `settled` and `skipped` restores the pre-loop climate. Oscillation
  ignores surface moves under the balance's tolerance.
- **Water, option A.** The `r_min` floor applies under rule C's switch
  too, and the profile's excess is read in σ as the switch is.
- **Titan's haze.** The haze slab is out of the RCE's heating until #750.
- **The sweep's tail band** goes through `beyond` at every level (#910).
- **Engine version.** `ENGINE_VERSION` is 16 (15 went to #920, merged first).
- **The levels across a moved tropopause.** `UpperProfile::relaxed`
  reads the previous profile at every level, through its held ends, and
  `moves` compares a level that changed side of the tropopause by the
  temperature the profile holds there, so a tropopause that moves one
  level is neither skipped nor counted as 0.
- **The state after the loop.** The state (temperate, runaway,
  snowball...) is derived again on the climate the loop settles
  (`state_of`); the frozen branch keeps the CO₂ of the branch solved
  (`Solved::frozen_co2`), not the one its state would suggest; the
  boil's verdict reads the profile the loop settled on; a new profile
  clears the maximum greenhouse found under the last.
- **The cause trace** records `planet.climate.upper.passes` and
  `planet.climate.upper.end` for every end, not only a failed one (the
  "On failure" paragraph above); `largest_move`, named in the amendment
  "The stop, part 2", became `UpperProfile::moves` with the stop "2f".
- **Where the loop fails on light.** `Failed(Light)` also covers a
  column that never reaches its skin on the first pass, not only a whole
  sulphuric deck (study 49 § 6: the planets from 0.42 to 0.95 au).
