# Soil only where the ground thaws (#992): plan

Spec: `docs/superpowers/specs/2026-12-06-thawed-soil-design.md`.
Branch `fix/992-thawed-soil`, worktree `../mg-992`.

1. Test first (`crates/world/src/surface/fields_tests.rs`): under a
   water cycle, a land cell below 0 °C at every step that holds no
   pack is regolith; a cell with one step above 0 °C is soil; warm land
   is soil. Run it: it fails (the cold cell is soil).
2. `fields.rs`: replace the body-level `ground` by a per-cell choice
   on `years[k].swi > 0`; update the doc comment of `layers`.
3. World `ENGINE_VERSION` 12 → 13 with its line in the history comment.
4. Tier 3 (`crates/regression/tests/climate_census.rs`): add the
   regolith share to `the_surface_census`; add
   `the_mars_like_material_census` (seeds 1-12, shares per material).
5. Docs: `docs/science/surface-layers.md` sections listed in the spec;
   Wiki study 50 § 3.4 decision line.
6. `mise run ci`; check `PINNED_ICE` and the vegetation fit.
7. End of branch per CLAUDE.md.
