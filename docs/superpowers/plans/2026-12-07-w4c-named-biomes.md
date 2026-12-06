# W4c named biomes (#863): plan

Design: `docs/superpowers/specs/2026-12-07-w4c-named-biomes-design.md`.
Study: Wiki 61. Each step test first, `mise run ci` at the end.

1. `science::biome` (new, `crates/science/src/biome.rs`, tests in
   `biome_tests.rs`): `Biome` codes 0-20 with `ALL`, `code`,
   `from_code`, `name` (kebab code); `BARE_COVER` (Source: IGBP);
   `formation(Class) -> Biome`; `land(Material, Option<Class>,
   Option<f64>) -> Biome`. Tests: every class's formation against the
   study's table, BW a desert at any cover, bare under 0.1, the
   materials first, no class or no vegetation gives bare ground.
2. `world::surface::biomes(world) -> Option<(FieldId, Field)>` in
   `crates/world/src/surface/biomes.rs`: reads `surface.liquid`,
   `climate.sea-ice`, `surface.material`, `climate.koppen`,
   `surface.vegetation`, `relief.sea`; `None` without `surface.liquid`.
   `world::build` inserts it last. Bump `ENGINE_VERSION` to 16. Tests:
   sea cells by liquid and sea ice, land by material, land 0 without a
   material layer.
3. `adapters`: `text::biome(Biome)` English names, `Ramp::biome`,
   `ramp_for` arm; tests that every code has a colour and a name.
4. `cli`: legend labels for `surface.biome`, the help and README field
   lists.
5. Tier 2 (`crates/regression/tests/planets.rs`): every cell of the
   reference worlds has a biome agreeing with its liquid and material;
   check `PINNED_ICE` and the other references do not move (the
   biome only adds a field).
6. Tier 3 (`climate_census.rs`): the share of each biome per archetype.
7. Docs: `crates/world/README.md` (field table, engine 16 line),
   `crates/cli/README.md`, `crates/adapters/README.md` ramps,
   `docs/science/biomes.md`.
