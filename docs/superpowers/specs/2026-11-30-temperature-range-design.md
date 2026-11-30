# The stored temperature range past 3000 K (#841)

## Intent

The world stores `climate.temperature.mean`, `.warmest` and `.coldest`
as U16 over `TEMPERATURE_RANGE`, 20 to 3000 K, a `Definition:` that
quotes #450's acceptance range, not a physical bound. Three tier-2
reference planets (MGS 43177 b and c, MGS 65909 d) lie above it and get
no climate fields (the non-fatal note
`world.climate.temperature-out-of-range`, #837). The range should
cover every surface the system engine publishes inside published
physics, with a sourced upper bound.

## Goals, non-goals, anti-goals

- Goal: a sourced upper bound; the three hot reference planets get their
  climate fields; the resolution stays far under a map's needs.
- Non-goal: the lower bound, 20 K, stays #450's `Definition:`; the PNG
  ramp of #839.
- Anti-goal: a second copy of a value the system engine already holds;
  mapping a surface the engine marks as an extrapolation.

## What the engine can publish

- `science::balance::second_law_ceiling`: a surface never settles
  hotter than its hottest star (study 41, #775), up to the effective
  temperature of an 8 M☉ star, far over any physics the column holds.
- `science::steam::PUBLISHED_SURFACE_TOP`, 4300 K (`Source:` Turbet et
  al. 2020, valid "as far as surface temperature remains between 300 and
  4300 K"); no published steam or CO₂ profile reaches higher (study 41).
  Past it the engine records `planet.climate.past-published-profiles`.
- The reference planets' step temperatures on the tier-2 check grid
  (measured 2026-11-30 on main 29728fb2, scratch probe not committed):
  hottest step 3804.8 K (MGS 43177 c), 3568.9 K (65909 d), 3455.7 K
  (43177 b); every step under 4300 K.

## Approaches

- **A, chosen: one global range, 20 to 4300 K**, its top read from
  `science::steam::PUBLISHED_SURFACE_TOP` (world depends on science).
  One value, one source; a map with a step past it gets the
  out-of-range note. The engine applies the same bound to the global
  mean (`past-published-profiles`), the map to each cell's step, so a
  body under 4300 K on average but with a hotter step gets the note
  without the engine's mark. Step
  (4300 − 20) / 65 535 = 0.065 K (0.045 K today).
- B: a per-body range, the min and max of the body's steps
  (`world_codec` already writes `min` and `max` per U16 field). Best
  resolution and no bound to justify, but it maps the extrapolated
  columns and gives each world its own quantization step.
- C: one range up to the second-law ceiling. Never refuses a body, but a
  step of 0.17 K or coarser (study 41's 11 313 K star already; the
  engine draws stars up to 8 M☉, `science::stellar::MAX_MASS`) and
  maps of columns with no published profile.
- Rejected: a rock bound. Silicate melting lies under surfaces the
  engine publishes legitimately, and the 1-bar boiling points (3127 K
  silica, 3300 ± 300 K forsterite, Davies et al. 2020, study 41) are
  under MGS 43177 c's 3805 K step and move with pressure.

The user chose A on 2026-11-30.

## Design

1. Docs pull request: `docs/science/surface-temperature.md` gets a
   section "The stored range" (why 4300 K, the resolution, the measured
   reference steps, the rejected bounds) with Turbet et al. 2020 under
   `## Sources`.
2. Code pull request (`Closes #841`):
   - `TEMPERATURE_RANGE` top becomes `science::steam::PUBLISHED_SURFACE_TOP`;
     its doc comment cites the source through that constant and keeps
     the 20 K bottom as #450's `Definition:`.
   - The tier-2 test `the_map_mean_matches_the_global_mean` asserts the
     three hot reference planets now pass (`Ok`), and its comment drops
     "20 to 3000 K".
   - The quantized bytes of every world change: `world::ENGINE_VERSION`
     is bumped (number agreed with mapgen3, whose #636 takes 4).
   - The READMEs and docs that quote 3000 K are updated.

## Left to the builder

The exact test assertion (by name or by count of planets in range),
and the wording of the doc comments.
