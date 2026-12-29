# `adapters`: the outside world

Implementations of the domain ports: filesystem storage with atomic
staging, PNG projections, SVG cross-sections, the English text catalogue
of codes and cause trees, relief files. The only library crate allowed to
read and write files.

## Filesystem store

`FsStore::new(root, budget)` (`DEFAULT_BUDGET` is 2 GiB) implements
`SystemRepository`, `TimelineCache`, `KeyframeCache` and `WorldCache`. Layout:

```text
systems/<id>/inputs.json
cache/<engine>/<id>/timelines.json
cache/<engine>/<id>/keyframes/<slug>/<date bits>.json
cache/<engine>/<id>/worlds/<slug>/<date bits>-<grid>-w<world>.world
cache/uses.json
cache/CACHEDIR.TAG
```

`<date bits>`: the date of a keyframe, or of the state a world is built
from (the present's or a date asked), 16 hex digits of its `f64` bits.
`<slug>` is the body's designation with `-` for spaces (`MGS-12345-b`,
`MGS-12345-b-I` for a moon),
`<grid>` the cells per face side, `<world>` the map generator version
(`world::ENGINE_VERSION`) that made it. `<id>` is the id stored in
`inputs.json`, assigned when the system was created and never recomputed
from the inputs, so migrated inputs stay in their directory. Never write
under `root` by hand: inputs are the only truth, the rest is rebuilt.

Writes are staged in `<file>.<pid>-<n>.tmp`, synced, renamed, then the directory
is synced (Unix) so the rename survives a crash; there is no lock, so two
writers of one file race and the last rename wins. `evict` also deletes leftover
`*.tmp` files under `cache/`, once they are ten minutes old: a younger one may
be another process's write in progress. A cache file or directory another run
removes during the sweep is skipped. A cache hit never fails because `uses.json`
could not be updated. `WorldCache::put` and `KeyframeCache::put` refuse a value
that does not match its key (`StoreError::KeyMismatch`). A cache file that
cannot be read or parsed is a miss, and so is a keyframe that fails
`Keyframe::validate` or has another date than its name, and a timeline list that
is empty (a system always has its star), fails `Timeline::validate` or has
another engine than its file's (#1178). `cache/uses.json` holds a logical use
counter (no wall clock); `FsStore::evict(current)` (a `catalogue::Engines`)
deletes the entries of other engine versions (system, and world for worlds),
then the least recently used ones until the cache fits `budget` bytes. World,
keyframe and timeline files are all listed. It also deletes every regular file
under `cache/` that is not a cache file of the current form (`uses.json`,
`CACHEDIR.TAG`, `<engine>/<id>/timelines.json`,
`<engine>/<id>/keyframes/<slug>/<name>.json`,
`<engine>/<id>/worlds/<slug>/<name>.world` with an engine that is a number and
an id, a slug and a name that parse): an older layout, or a directory that does
not parse, which no budget would count. They are not returned. Staging files
keep the ten-minute rule, symlinks are left alone, nothing outside `cache/` is
touched, and the `uses.json` keys of the deleted files and the directories this
leaves empty go too. The entries of any system whose `inputs.json` no longer
exists go as well, so removing a system frees its caches at the next eviction.
`cache/CACHEDIR.TAG` marks `cache/` as the store's (#1257): a non-empty `cache/`
with neither it nor `uses.json` is never written or swept.

`try_evict` is `evict` that keeps its partial result: when it fails
midway it saves `uses.json` for the entries already removed and returns
them (`Eviction::removed`) with the error (`Eviction::error`); `evict`
returns only the error.

One store root belongs to one build. Eviction deletes every entry of an
engine version other than the running one, so two binaries of different
engine versions sharing a root evict each other's caches at every run:
give each build its own `root`.

A `.world` file is the binary layout of `encode(world, notes)` and
`decode(bytes) -> (World, notes)` (see `src/world_codec.rs`): magic
`MGWORLD4` (an `MGWORLD1` to `MGWORLD3` file is a miss, rebuilt and
overwritten at the same path), then the system and world engine
versions, then the little-endian header and fields, then the notes
`world::build` returned with the world (each a `world::Note` rendered
by `render_note` as the CLI prints it). The
world cache stores the pair: `FsStore`'s `WorldCache::World` is
`(world::World, Vec<String>)`, so a cache hit reads its notes back
instead of recomputing them. A truncated, corrupt or mismatching file is
a cache miss.
A grid above `world::MAX_N` is refused on both sides: `put` errors and
`decode` returns `Invalid`.

PNG projections: `encode_png(raster, ramp)` colours a `world::Raster`
through a `Ramp` (linear stops, `Ramp::grey` for a grey scale; NaN is
black) into the bytes of an 8-bit RGB PNG.

Export: `export(out, world, notes, system, field, width, ramp)` projects `field`
first (a missing field is `ExportError::World` and nothing is created), then
writes `<out>/<slug>-<id8>-n<grid>-<date bits>.world` (the codec bytes) and
`<out>/<slug>-<id8>-n<grid>-<date bits>-<field code>.png` (`width` by `width / 2`
pixels), creating `out` when needed. `<id8>` is the first 8 hex digits of the
`SystemId` and `<grid>` the grid's subdivision count
(`MGS-12345-b-0123abcd-n64-3.world`): an export of another grid, or of another
system with the same number, never replaces an earlier one in the same
directory. `Ramp::relief()` is the hypsometric tint for heights in metres: blues
under water, green at the coast, then ochre, brown and white at 6000 m.
`Ramp::dry()` is the tint of a world without a sea (no blue: dark brown in the
lows to pale in the highs), and `Ramp::sea_mask()` colours `relief.sea` (land,
sea). `Ramp::temperature()` is the fixed temperature scale in kelvin (blue from
180 K, white at 273.15 K, then yellow to dark red at 350 K), kept public for
worlds that must compare. `Ramp::temperature_over(low, high)` scales it to a
body: the fixed ramp when the body stays within 180 to 350 K, so Earth-like
worlds compare; white kept at 273.15 K with each overflowing side stretched to
`low` or `high` when the body spans freezing; the six colours spread over `low`
to `high` otherwise, so an 822 K dry body or a cold outer body shows its
structure instead of one flat colour (a uniform body keeps the fixed ramp). The
three `climate.temperature.*` fields share the scale from the lowest coldest to
the highest warmest temperature of the body. `Ramp::stops()` gives the stops,
which the CLI prints as the PNG's legend. `Ramp::sea_ice()` colours
`climate.sea-ice` (open sea, ice, and land at `LAND`, which `export` sets on the
land of the sea mask; without the mask the export fails, as the snow season's
and the vegetation's do without `surface.liquid`). `export` writes the PNG
before the `.world`. `Ramp::precipitation()` colours the three
`climate.precipitation.*` fields on a fixed scale in kg m⁻² s⁻¹ (stops at 0, 1,
3, 6, 12 and 25 mm a day, from dry tan through green to deep blue).
`ramp_for(world, field, biome_style)` picks the ramp a field is drawn with, the
same for the CLI and the previews: the relief ramp for the height of a world
with a sea cell, the dry one otherwise, the mask's for the mask, the temperature
ramp scaled to the body, the sea-ice and precipitation ramps for the climate
fields, a grey scale over the finite values for any other field.
`Ramp::koppen()` is the 30 colours of Beck et al. (2023)'s legend over the codes
1 to 30 (`climate.koppen`), `Ramp::summer()` the half of the year
(`climate.summer`), and `Ramp::warm_season()` the days above 10 °C; the five
half-year precipitation fields use the precipitation ramp. The surface layers:
`Ramp::material()` (`surface.material`, one colour per code, 0 water),
`Ramp::liquid()` (`surface.liquid`, 0 land then water, hydrocarbons, nitrogen,
lava, on sea and lakes), `Ramp::snow_season(max)` (grey at 0 days to white at
the world's largest value, at least 1), `Ramp::vegetation()` (tan at 0 to green
at 1) and `Ramp::biome(style)` (`surface.biome`): `BiomeStyle::Realistic` (the
default), the ground's flat colours from orbit, the albedo a renderer shades;
`Schematic`, colours that keep every two biomes at least 80 apart in RGB
(#1083). The snow season and the vegetation are 0 on the sea and the lakes, so
`export` sets their pixels of `surface.liquid` not 0 to `SEA_PIXEL` (-1), which
their ramps draw in the sea colour of `Ramp::sea_ice()`. Errors display their
code first (`adapters.export.io: ..` or the world error's own code; the format
is in the [timeline README](../timeline/README.md#error-codes)). `export` panics
on a zero or odd `width`: callers check it (`run_world` refuses it with
`adapters.world.width`).

## Cross-sections

`cross_section_svg(body, profile, style)` draws the SVG cross-section of
a body's `InteriorProfile` (the layers only: radial profiles wait on
issue #772). The body is a half disc cut along its vertical diameter, the
centre on the left; each layer is a nested half disc at its true
radius, coloured by material and state, or by zone for a star (its
layers are all plasma and differ by energy transport). A solid layer
with a phase takes the phase's shade instead, so that layers of one
material and state tell apart: the lower mantle (bridgmanite,
periclase) darker than the upper (olivine, pyroxene), and the ices
darker with pressure, from ice Ih to ice VII. A layer
thinner than 2 px is drawn 2 px thick where there is room, pushed
inward from the surface down so the outer radius stays exact (never
past the centre), and a note says so. The legend
lists every layer from the surface in: its label from the English
text catalogue (`layer_label`: "Iron, liquid", "Rock (olivine,
pyroxene), solid", "Ice VII, solid", "Plasma, convective zone"), its
inner and outer radii and thickness in km, and its share of the
radius. A leader line runs from a dot in the middle of each drawn ring
to its legend swatch, along the ray from the centre of the cut, so no
two leaders cross, even over thin rings. The bytes depend only on the
profile and the style.

`CrossSectionStyle` picks the look; the layout above is the same in
both:

- `Textured` (the default): each ring has a radial gradient, lighter at
  its inner edge and darker at its outer one, a sphere shading darkens
  the rim of the disc, and a texture tells materials, phases and zones
  apart: coarse grain for the upper mantle and other rock, a finer,
  darker grain for the lower mantle, a lattice per crystal system for
  the ices (Ih hexagonal, III and VI tetragonal, V monoclinic, VII
  cubic) over pale facets, a sheen for liquid iron and water, a brushed
  grain for solid iron, wisps for steam, concentric bands for
  envelopes, cells for a star's convective zones and radial streaks for
  its radiative zones. The legend swatches carry the same texture.
  Textures are `feTurbulence` noises with fixed seeds and `<pattern>`
  lattices: no randomness, and only the definitions a drawing uses are
  written.
- `Schematic`: one flat fill per material and state, phase or zone, as
  described above.

`write_cross_section(out, system, body, profile, style, date)` writes it to
`<out>/<body slug>-<id8>-interior.svg`
(`MGS-12345-b-0123abcd-interior.svg`, `<id8>` as for `export`; for a `date`
other than the present, `…-interior-<date bits>.svg`) through the same
staged write as the store, creating `out` when missing; the profile is
checked and drawn first, so a bad profile writes nothing.
`write_cross_sections(out, system, timelines, style)` writes one per
body, each at its present, and returns the paths in the order of the
timelines: a star without an interior profile is skipped, and a
timeline without a keyframe at its present fails with
`CrossSectionError::NoPresentKeyframe` (a `PresentError`) before
anything is written. The CLI runs it with `system --cross-sections DIR`
(`--cross-section-style schematic` for the flat style).

The English text catalogue (`material`, `state`, `transport`, `phase`,
`layer_label`, and `biome`, exported as `biome_name`, the names of the
map's biomes) holds only these labels for now. `field_labels` is the
legend of a class field: the 30 Koppen classes of `climate.koppen`, the
materials, liquids and biomes of the `surface.*` fields, none for any
other field; the CLI prints it as the summary's `labels`. A phase adds its words
after the material, in parentheses ("Rock (bridgmanite, periclase)")
except after "Ice" ("Ice Ih"), and nothing when the material and state
already say it (a core's alloy, liquid water). A variant added to the
contract and missing there shows its contract code.

## The world use case

`run_world(&FsStore, &Inputs, &WorldRequest, producer)` is what
`map-generator world` runs: refuse a bad body, width or `out` under the
store's `cache/` (a `WorldRefusal`, with the `adapters.world.*` codes),
resolve the system (stored or not), take its timelines from the cache or
from `producer` (called on a miss only), store the inputs and caches when
`request.store` is set, build the world with `world::build` or read it
from the cache, export it, then evict (an eviction that fails is
reported in `WorldRun::eviction_error` without failing the run). `WorldRun` is the
typed result; the CLI prints `WorldRun::summary(field)`, a `WorldSummary`
whose `schema` is `WORLD_SUMMARY_SCHEMA`. `WorldRunError` carries the
producer's `SystemError`, a `PresentError` (no keyframe at the present)
and the store, build, codec and export errors.

`run_world_at(&FsStore, &Inputs, &WorldRequest, date, producer, at)` is
the same at a date (`world --date`; `run_world` is its `date = None`,
the present). For a date other than the timeline's present, the body's
keyframe is read from the keyframe cache or computed by `at`
(`system::planet_at`, called on a miss only) and cached when
`request.store` is set; the world is built from it with the body's seed
and keyed by that date (`WorldKey::date`). `at`'s error is the
producer's (`system.not-a-planet` for a moon, #1527).

`body_at(&FsStore, &Inputs, body, date, keep, draw)` is what
`system --body --date` runs: a body's keyframe at a date, the star's too,
cached (no `draw` on a hit), then the caches are evicted; errors keep codes.

## Cause trees

`render_tree(&CauseGraph, root)` is the text `system --explain` prints
for a node: one line per node (code, value, provenance), its sources
indented below, a repeated node as `code (see above)`, numbers in
scientific notation outside 1e-3 to 1e6. It walks the typed graph.

`explain(&Value, path)` finds the node first, in the report serialised
to JSON: `path` is a JSON pointer to a traced value (an object with
exactly `value` and `node`; its graph is the `causes` of its nearest
ancestor that has one) or a cause code. A code held by several cause
trees fails with `ExplainError::Ambiguous`, listing the pointers that
hold it or, when none holds it itself, those that depend on it. The CLI
only passes the `--explain` flag and prints the text.

## System report

`report(&Inputs)` draws a system and returns the `SystemReport` the CLI
prints as JSON for `system` (schema `REPORT_SCHEMA`): the inputs, one
timeline per body, what the draw decided of each planet (`PlanetDraw`),
the failed tries and the frozen cause graph. It fails with a
`ReportError`, which shows the code of the system or contract error it
carries.

## Error codes

`CodecError`, `StoreError`, `ExportError`, `CrossSectionError`,
`ReportError`, `ExplainError`, `PresentError`, `WorldRefusal` and
`WorldRunError` display a code with
named parameters
([format](../timeline/README.md#error-codes)); a variant that carries a
world, contract or catalogue error shows that error's own code, one that
carries an `io::Error` or a `serde_json::Error` shows its code and then
that text.

| Code | Parameters | When |
| --- | --- | --- |
| `adapters.codec.magic` | | A world file without the world magic |
| `adapters.codec.truncated` | | A world file that ends before its layout |
| `adapters.codec.invalid` | `reason` (`grid-size`, `field-type`, `trailing-bytes`…) | Bytes that describe no valid world |
| `adapters.store.io` | the OS's text | A store file could not be read or written |
| `adapters.store.json` | `serde_json`'s text | A stored system that is not the expected JSON |
| `adapters.store.key-mismatch` | | A world put under a key that does not describe it |
| `adapters.store.id-mismatch` | `directory`, `stored` | A stored system under another id's directory |
| `adapters.store.foreign-cache` | `dir` | `<root>/cache` is not the store's (not empty, without the store's `CACHEDIR.TAG` or a `uses.json` that parses): nothing is written or evicted there. Pick another `--root`, or delete that `cache/` if it is an old store's |
| `adapters.export.io` | the OS's text | An export file could not be written |
| `adapters.cross-section.empty` | | A cross-section of a profile without layers |
| `adapters.cross-section.radius` | | A cross-section whose innermost layer does not end above the centre |
| `adapters.cross-section.io` | the OS's text | A cross-section file could not be written |
| `adapters.no-present-keyframe` | `body` | The body's timeline has no state at its present (`world`, `system --cross-sections`) |
| `adapters.world.invalid-body` | `body` | The body is not a body part (`b`, `b I`…, `A`); refused before the draw |
| `adapters.world.no-such-body` | `body` | The system has no such body; `body` is the full designation (`MGS 99401 f`) |
| `adapters.world.not-a-planet` | `body` | The body is the star |
| `adapters.world.width` | `width` | The width is odd, zero or above 16384 (the CLI's flag refuses it first) |
| `adapters.world.out-in-cache` | `out` | The output directory lies under `<root>/cache` |
| `adapters.explain.not-found` | `path` | No value at the pointer, or no node with the code |
| `adapters.explain.not-traced` | `path` | The pointer leads to a value with no cause tree (a designation, say) |
| `adapters.explain.ambiguous` | `code`, `trees` (how many cause trees hold it), `indirect`, `pointers` | Several values share the code |

`WorldRunError` shows the code of the error it carries.

## Ports

None of its own: it implements the ports of the domain crates.

## Dependencies

Any domain crate. No domain crate may depend on it.

The direction of dependencies is checked by `tools/guardrails` (`mise run
test:tier1`). See the [architecture rewrite
design](../../docs/superpowers/specs/2026-11-20-architecture-rewrite-design.md),
section Architecture > Crates.
