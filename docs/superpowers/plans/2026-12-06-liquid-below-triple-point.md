# No soil or salt where water cannot be liquid (#1011): plan

Spec: `docs/superpowers/specs/2026-12-06-liquid-below-triple-point-design.md`.
Branch `fix/1011-liquid-below-triple-point`, worktree `../mg-1011`.

1. Docs first: `docs/science/surface-layers.md` ("Material": soil and
   salt need liquid water; the triple point) and
   `docs/science/precipitation.md` ("Where it runs": the cycle below
   the triple point stands for sublimation and deposition).
2. Timeline: `Water::can_be_liquid`, fixtures; build.
3. System, test first (`chain_tests.rs`): a body under 611.657 Pa
   publishes `can_be_liquid = false`, one above `true`, with the
   pressure node as cause. Then `WATER_CAN_BE_LIQUID` and the record in
   `record_ocean_share`; system `ENGINE_VERSION` 32.
4. World, test first (`fields_tests.rs`): with `can_be_liquid` false, a
   thawed cell is regolith and a closed basin with `E > P` has no salt.
   Then `Forcing::can_be_liquid` and the two rules; world
   `ENGINE_VERSION` 14.
5. Tier 2 (`crates/regression/tests/planets.rs`): every reference
   planet with a climate publishes the flag, true for those at or above
   the triple point.
6. `mise run ci`; check `PINNED_ICE`, the references and the vegetation
   fit; tier-3 censuses.
7. End of branch per CLAUDE.md.
