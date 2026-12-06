# Plan: ice at the coldest end, as far as the water reaches (#1018)

Spec: `docs/superpowers/specs/2026-12-06-ice-reach-edge-design.md`.
Study: Wiki 60 (`60-ice-reach-placement`). Branch
`fix/1018-ice-reach-edge`, worktree `~/Developer/mg-1018`. Engines:
system 37, world 15 (reserved with mapgen1 and mapgen3, 2026-12-06; 34 at first, moved past main's 35).

Each task writes its tests first, sees them fail, then the code, then
`cargo nextest run -p <crate>`; `mise run ci` at the end of tasks 3, 5
and 7.

1. **science, reach.** `surface::ice_reach` extracted from `cover`;
   `Ice::Pure`; `cover` takes `Extent` as given and caps `Full` and
   `Locked` (night side first). Tests: `Pure` uncapped, `Locked` capped,
   `Full` = reach, `ice_reach` against the arithmetic of a known
   inventory.
2. **science, annual.** `AnnualIce`, `Annual::ice(mean, ins, reach)`:
   the capped sheets at the coldest end and the profile's ice line.
   Tests: Global → `Cap(1 − r)` and `Belt(r)` by orientation, share and
   sunlit by definition; uncapped bit for bit; reach 0 → none; the line
   brackets the crossing.
3. **system.** `linear` with `Ice::Pure`; `ice_extent` through
   `Annual::ice`; `ZonalInputs.line`; ocean transport on the line;
   `record::zonal` with `ice_sheet_edge` and its code; engine 37.
   Tests: the recorded sheet edge and share, the causes of `ice_share`.
4. **timeline.** `ZonalClimate.ice_sheet_edge`, docs, fixtures
   (`crates/timeline`, `crates/cli`, `crates/world` tests).
5. **world.** `Forcing.ice_sheet_edge`; the no-cycle land ice reads it;
   engine 15. Tests: land ice only in the sheets under a `Global` line;
   sea ice on the line.
6. **regression.** Tier 2: `PINNED_ICE`, references and contract tests
   run; explain any move. Tier 3: `the_ice_reach_census`.
7. **docs.** `planet-atmospheres.md` ("The ice reach", "Bond albedo",
   "Ice weighted by sunlight"), `energy-balance-climate.md`,
   `surface-layers.md`, the crates' READMEs.
