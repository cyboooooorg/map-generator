# T11 code 2: the upper atmosphere's RCE and its loop over the balance: design

Issue #852, step 2 of track T11 (#757, roadmap #427). The science is
Wiki study 46
([46-column-upper-atmosphere](https://github.com/cyboooooorg/map-generator/wiki/46-column-upper-atmosphere)),
§ 2, § 3, § 5, § 6 and § 8 items 2 to 5, and the three points #851 left
here (the comments "From #851" on #852). Decided with the user on
2026-12-01.

## Intent

The climate column holds its stratosphere at the skin temperature from
the first radiative level up. Study 40 measured it 7 to 9 K cold at 0.2
to 0.3 bar and 56 K cold at 1 hPa on Earth; the outgoing longwave, the
greenhouse and the carbonate thermostat's CO₂ all read that column.
Issue #851 gave the sunlight at every level; #852 puts a radiative-convective
equilibrium (RCE) above the first radiative level, solved once per
planet on the settled climate, and repeats the balance under it until
the surface settles (study 46, option A).

## Goals

- `science` computes the infrared fluxes at every level cheaply, solves
  an RCE for a column given its shortwave heating, and builds the
  climate column with the RCE's temperatures above the first radiative
  level and the cold trap's water of § 5.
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
up to its top, the RCE's temperatures above the first radiative level,
ozone at each layer's temperature. One grid for the heating, the albedo
and the air share, so no remapping (my call; the grid is finer than
`Profile::SHORTWAVE`, so the plan measures the cost per pass first). It it gives
the heating for the next RCE and the albedo and air share under which
the balance is re-solved (held fixed during that root search). About
7 ms per pass. This refines option A's "the settled albedo": the
settled albedo is recomputed on each pass's profile.

### 4. Two pull requests

1. **Science** (`feat/852-rce-science`): diffuse light for the
   fluxes, ozone's accessor and table, the per-level infrared sweep,
   the RCE, `with_column` and the balance taking an optional profile.
   Tier-1 tests on constructed columns. No engine output changes, no
   version bump.
2. **System** (`feat/852-rce-loop`, from main once 1 is merged): the
   outer loop, `system::ENGINE_VERSION` 13, tier-2 pins moved,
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
  W/m² on the CERES column.
- **The RCE** (`science`, a module beside the column): accelerated
  Λ-iteration with Anderson mixing of depth 3, a 15 K step cap, the
  convective floor `T = max(T_radiative, adiabat)` at a fixed surface
  temperature (the column's own adiabat continued without the skin), a
  tolerance of 1e-4 of the outgoing flux. Input: the gases, the surface
  temperature, gravity, the grid, the shortwave heating per layer
  (`Fluxes`, diffuse), the previous profile as a start. Output: a
  profile type (temperatures on ln p, the first radiative level, the
  cold point) and a convergence flag. No Newton (study 46 § 2).
- **The column** (`with_column`): takes an optional profile; above the
  profile's first radiative level it takes the profile's temperatures
  instead of the skin hold, with the cold trap at the profile's cold
  point: water `min(saturation over ice, max(humidity law, r_min))`,
  `r_min` = 3e-6 g/g (Manabe & Wetherald 1967, eq. 3) converted by the
  air's molar mass; CO₂ and N₂ capped by their saturation as today.
  How the profile joins the adiabat when the surface temperature moves
  in a root search (the loop probe's `with_column_rce`, read
  2026-12-01): the column climbs its adiabat from the surface as today;
  at the first level at or above the profile's first radiative level
  where the adiabat is no warmer than the profile, it switches to the
  profile and keeps it to the top. The join moves with the surface
  temperature and the temperature stays continuous there, so the
  outgoing flux stays continuous in the surface temperature for the
  root finder (a tier-1 test: no step over a fine sweep of the surface
  temperature).
  `outgoing_longwave`, its cache key and `surface_temperature` take the
  optional profile; with none, every result is bit-identical to today
  (a test).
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
  no shortwave absorber tends to the skin at the top; the two-sweep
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
