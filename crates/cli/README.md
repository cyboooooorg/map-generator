# `map-generator`: the command line

The composition root: wires the adapters into the engines' ports and parses the
command line. Two commands: `system` draws a planetary system, `world` maps one
of its planets (see [The `world` command](#the-world-command)). Run them from
the workspace with `cargo run -q -p map-generator -- system …`, or install the
binary with `cargo install --path crates/cli` and call `map-generator`:

```bash
map-generator system [--seed N] [--present GYR] [--host-mass M]
    [--metallicity DEX] [--archetype ID=COUNT ...] [--explain PATH]
    [--cross-sections DIR] [--cross-section-style STYLE] [--body B --date GYR]
```

| Flag | Meaning |
| --- | --- |
| `--seed N` | The root seed of the run. Omitted: drawn from the OS |
| `--present GYR` | The star's age in Gyr. Omitted: drawn. Must be finite (`nan` and `inf` are refused, as for the next two) |
| `--host-mass M` | The host star's mass in solar masses, 0.08-8. Omitted: drawn |
| `--metallicity DEX` | The host star's metallicity. Omitted: drawn |
| `--archetype ID=COUNT` | Ask for planets or moons of an archetype (`jupiter-like=1`, `titan-like=1`: a moon asks its host giant too); repeatable, counts add up |
| `--explain PATH` | Explain one value of the draw: a JSON pointer or a cause code (see below) |
| `--cross-sections DIR` | Also write the SVG cross-section of each body (see [Cross-sections](#cross-sections)) |
| `--cross-section-style STYLE` | `textured` (default) or `schematic`: the look of the cross-sections |
| `--body BODY --date GYR` | Print one body's keyframe at `GYR` (since the ZAMS) instead of the report; each needs the other. `BODY` is the last part of its designation (`b`, `c`… a planet, `A` the star; a moon is refused). `--explain` applies, `--cross-sections DIR` cuts that body at that date only, in `…-interior-<date bits>.svg` (16 hex digits), apart from the present's. A body's keyframe (the star's too) is cached under `--root` (`cache/<engine>/<id>/keyframes/`), none with a drawn seed; a date outside the star's life is refused. Example: `map-generator system --seed 7 --archetype earth-like=1 --root /tmp/mg --body b --date 2.5` |

Without `--seed`, the root seed is drawn from the OS, the only random source of
the program. It is printed on stderr (`map-generator: seed N drawn; rerun with
--seed N`) and is in the JSON's `inputs.seed`: rerun with `--seed N` and the
same other flags to get the same bytes.

## Output

stdout is one pretty-printed JSON document (`schema` 4: schema 3 had no
`failed_tries`; schema 2 had a `star` timeline and each planet's `state`
under `planets`, with one cause graph for all the planets; schema 1 had
a `classifier` field):

- `inputs`: the draw's inputs as given, to rerun it;
- `engine`, `family`: the engine version and the family of the system;
- `timelines`: `system::generate`'s output, one timeline per body: the
  star's first, then one per planet in the draw's order (closest first),
  then one per moon of the giants, grouped by planet (closest first, #1296),
  each with its body seed and one keyframe at the present (the star's: one
  per marked date too, #1526, with its interior profile: 5.5 MB for
  `--seed 7 --archetype earth-like=1`). A planet's keyframe holds the
  planet model's `PlanetState` (orbit, spin, stellar sources, class,
  climate, liquid, biosphere...) on the drawn orbit, under `state/planet`;
  the star's holds its state under `state/star`. Each
  keyframe has its own `causes` graph, used by the pointers into it. The
  draw classifies each planet on its drawn, possibly eccentric, orbit (its
  class is `system.draw.class`), so its class is the state's;
- `planets`: what the draw decided of each planet beyond its state, in
  `timelines[1..]`'s order: its designation, archetype and drawn mass;
- `failed_tries`: the tries of drawn slots that the planet model refused
  at the edge of its domain, in draw order (#1101). Each is the error's
  code (`science.giant.out-of-table`, `science.envelope.out-of-table`,
  `system.interior.no-heavy-mass-range` or `system.interior.no-envelope`)
  and the node `system.draw.failed-try`, caused by the trial's mass,
  semi-major axis and eccentricity (0 for the circular read that picks
  the eccentricity law). A compact system's slope probe adds its two
  circular trials when they fail, first in the list: one at the system
  mass, one at the probe mass (1.1 times it, or divided by 1.1), both
  with e = 0. Explain one with `--explain /failed_tries/0`. Such a try
  is spent and the slot draws again; any other classifier error fails
  the system, and every error of an asked archetype does;
- `causes`: the cause graph of `planets` (the drawn masses) and of
  `failed_tries`.

## Cross-sections

`--cross-sections DIR` writes, next to the JSON on stdout (unchanged), the SVG
cross-section of each body's interior layers at its present:
`DIR/MGS-12345-A-0123abcd-interior.svg` for the star, then one per planet
(`MGS-12345-b-0123abcd-interior.svg`…) and one per moon
(`MGS-12345-b-I-0123abcd-interior.svg`…), creating `DIR` when missing.
`0123abcd` stands for the first 8 hex digits of the system's id (the `system`
field of `world`'s summary), so two systems with the same number write apart. A
star without an interior profile gets no file. The files are written once the
system is drawn and before the JSON or the explanation is made, so they are
written with `--explain` too, and not when the draw fails. Existing files of the
same name are overwritten; other files in `DIR` (the planets of an earlier,
larger draw) are left as they are, and a write that fails part-way leaves the
bodies written before it.

```bash
map-generator system --seed 42 --cross-sections cuts > system.json
```

The drawings are textured by default: gradients for volume and a
texture per material, phase and stellar zone, in the drawing and the
legend. `--cross-section-style schematic` draws them with flat fills
instead, for a plain document view; the option has no effect without
`--cross-sections`. Any other value is refused.

```bash
map-generator system --seed 35 --archetype jupiter-like=1 \
    --cross-sections cuts --cross-section-style schematic > system.json
```

Each drawing is a half disc at true scale with a legend of the layers'
names, radii, thickness and share of the radius; a layer names its
phase when its material and state do not tell it from its neighbour
("Rock (olivine, pyroxene), solid" over "Rock (bridgmanite,
periclase), solid", "Ice Ih, solid" to "Ice VII, solid") and has its
own shade (and its own texture in the textured style); a leader line
ties each layer to its legend row; a layer thinner than 2 px is
drawn 2 px thick (see the [adapters README](../adapters/README.md#cross-sections)).
Only the layers are drawn: the radial profiles wait on #772. A file
that cannot be written fails with `adapters.cross-section.io`; a
timeline without a keyframe at its present with
`adapters.no-present-keyframe`, the code `world` refuses it with too.

## Explaining a value

`--explain PATH` prints the cause tree of one drawn value as text, not JSON.
`PATH` is either a JSON pointer into the output, or a cause code:

```bash
map-generator system --seed 1 \
  --explain /timelines/1/keyframes/0/state/planet/orbit/period
```

```text
system.draw.period = 5.350512601505564 d
  system.draw.semi-major-axis = 0.10157348219710759 au [drawn]
  system.star.mass = 4.883678834209888 Msun [drawn]
```

One line per node, indented by depth. A leaf ends with its provenance
(`input`, `observed`, `drawn`, `imposed`); a derived node is followed by the
nodes it comes from. A node already printed in the tree appears as
`code (see above)`. Dimensionless values print without a unit. A value
with `|x| >= 1e6` or `0 < |x| < 1e-3` prints in scientific notation with
5 significant digits (`1.1447e30 kg`); the JSON output keeps full precision.

A code several values share (the flux of each planet) is ambiguous: the
error lists the pointers to choose from. A code no field holds itself, only
values that depend on it (`system.draw.break-up-fraction`), is reported with
`indirect=true` and lists those instead. A code reads present keyframes only.

Its errors (`adapters.explain.*`) are listed in the
[adapters README](../adapters/README.md#error-codes).

## The `world` command

`world` draws a system with the same flags as `system`, builds the world of one
of its planets at its present, or at `--date` (the same relief draw under the
planet's state at that date, its plates drifted, #314), and writes it to a directory:
the world file and an equirectangular PNG of one field. Run it to look at a
planet, or to fill the store's cache.

```bash
map-generator [--root PATH] [--cache-budget SIZE] world --body BODY --out DIR
    [--seed N] [--present GYR] [--host-mass M] [--metallicity DEX]
    [--archetype ID=COUNT ...] [--date GYR] [--cell-km KM] [--field CODE] [--width PIXELS]
    [--biome-style STYLE]
```

| Flag | Meaning |
| --- | --- |
| `--body BODY` | Required. The last part of the body's designation: `b`, `c`… for the planets in order from the star, `"b I"`, `"b II"`… for the moons of planet `b`, `A` for the star |
| `--out DIR` | Required. Where the world file and the PNG are written, as `<body>-<id8>-n<grid>-<date>.world` and `<body>-<id8>-n<grid>-<date>-<field>.png` (`MGS-99401-c-0123abcd-n64-401247ae147ae148.world`; `<id8>`: the first 8 hex digits of `system`, `<grid>`: `grid`, `<date>`: the 16 hex digits of the bits of `date`): another `--cell-km`, another `--date` or another system does not replace an earlier export. Never under `<root>/cache` |
| `--date GYR` | The date of the world, in Gyr since the star formed, from the ZAMS to the end of the star's main sequence, instead of the present. The planet is computed at that date as by `system --body BODY --date GYR` and, with a given `--seed`, its keyframe is kept in the store. A moon is refused at a date other than the present (#1527) |
| `--cell-km KM` | The grid's cell size in km, finite and above 0. Default 15, finer on a body smaller than the Moon: it gets as many cells as the Moon (about 199,000), so 2.2 km on Enceladus, but never under 2 km |
| `--field CODE` | The field to project: `relief.height` (default), `relief.sea` (the sea mask: the largest connected liquid under the waterline), `climate.temperature.mean`, `climate.temperature.warmest`, `climate.temperature.coldest` (K), `climate.sea-ice` (0 or 1), or `climate.precipitation.mean`, `climate.precipitation.wettest`, `climate.precipitation.driest` (kg m⁻² s⁻¹), `climate.precipitation.summer-mean`, `.summer-driest`, `.summer-wettest`, `.winter-driest`, `.winter-wettest` (the half-years, same unit), `climate.summer` (0 or 1), `climate.warm-season` (days above 10 °C), `climate.koppen` (Köppen-Geiger class, 1-30, 0 on the sea), `surface.liquid` (the liquid of the sea and the lakes: 0 land, 1 water, 2 hydrocarbons, 3 nitrogen, 4 lava), `surface.material` (0 water, 1 ice, 2 regolith, 3 rock, 4 soil, 5 salt, 6 sand), `surface.snow-season` (days of snow cover), `surface.vegetation` (cover, 0-1), `surface.biome` (the named biome, 0-21; see `docs/science/biomes.md`), `surface.terrain` (how the ground was last renewed, on a moon with a past tidal episode: 5 ice-lid, the old dark terrain, 8 tidal-episode, the bright lanes) or `hydrology.discharge` (the mean river discharge through each land cell, m³ s⁻¹, 0 on the sea; see `docs/science/rivers-and-lakes.md`). A giant or a mini-Neptune has no ground and holds only `wind.zonal` (the wind along the parallels, m s⁻¹, eastward above 0; its default), `wind.band` (0 none, 1 belt, 2 zone, drawn in the planet's true colours, its storms too; with `labels`), `cloud.top` (0 clear air, 1 methane, 2 ammonia, 3 water, 4 haze, 5 deep silicates, 6 silicates; with `labels`), `storm.kind` (0 none, 1 great spot, 2 white oval, 3 large oval, 4 great white spot, 5 hexagon, 6 polar cyclone, 7 dark spot; with `labels`) and `cloud.reflectance.red`, `.green`, `.blue` (0 to 1, linear, under a white light); see `docs/science/gas-giant-bands.md`. The surface fields exist only for a body with a surface (the liquid only, without a zonal climate; the snow season needs a water cycle, the vegetation also a modern biosphere; the discharge a water cycle, a sea and liquid water at the surface). The climate fields exist only for a body with a zonal climate; the precipitation fields and the class only when its keyframe also carries a water cycle; the half-year fields and the class also need the temperatures in range. The summary of `climate.koppen` also carries a `labels` array, `[value, "Af"]`, naming each class; `surface.material`, `surface.liquid`, `surface.terrain` and `surface.biome` (the English names) carry one too |
| `--width PIXELS` | The PNG width, even, 2 to 16384 (about 2 GiB of memory at the top); the height is half. Default 2048 |
| `--biome-style STYLE` | How `surface.biome` is drawn: `realistic` (default), the ground's flat colours as seen from orbit, without shading; or `schematic`, colours that tell every two biomes apart; `wind.band` likewise, the giant's own colours or contrasted ones. Other fields ignore it |
| `--root PATH` | The store's root directory. Default `$XDG_DATA_HOME/map-generator` when `XDG_DATA_HOME` is an absolute path, else `~/.local/share/map-generator` (`map-generator-store` in the working directory when there is no home), so every working directory shares one store. The store owns `<root>/cache/`, marks it with `CACHEDIR.TAG` and deletes anything in it it did not write; it refuses a `cache/` it did not make (`adapters.store.foreign-cache`), but `--root` should still be a directory of its own |
| `--cache-budget SIZE` | The cache budget in bytes, with `KiB`, `MiB`, `GiB` or `TiB`. Default 2 GiB. SI suffixes (`MB`) are refused |

The height of a world without a sea (no liquid, a liquid other than
water, or a frozen ocean, for now) is drawn without blues, from dark
brown in the lows to pale in the highs; a world with a sea keeps blues
under the sea.

The `system` flags (`--seed` and the others) mean what they mean for
`system`, and a drawn seed is announced on stderr the same way.
`--root` and `--cache-budget` belong to every command: they go before or
after the command's name. Only `world` reads them so far; `system` shows
them in its help and ignores them (#787).

`--body` takes the body part only: the command builds the full designation (`MGS
99401 c`) from the drawn system's number. A text that is not a body part is
refused before the system is drawn (`adapters.world.invalid-body`); the star `A`
is refused once it is drawn (`adapters.world.not-a-planet`), and so is a planet
with neither a solid surface nor winds (`world.relief.no-surface`). A moon's
body part (`--body "b I"`, upper-case Roman numerals from `I`) names one of a
planet's moons, closest first: a giant's regular moons (#1296) or its captured
Triton-like moon (#1316, an ice giant's last one), or a rocky planet's impact,
debris and captured moons (#1297), whose world is built as a planet's; a moon
the system does not have ends the run with `adapters.world.no-such-body`.
Multiple-star systems (#585) will name their stars `A`, `B`… with no change to
the flag.

With `--seed`, the first run stores the inputs, then caches the timelines and
the world; a second run with the same flags reads both from the cache and writes
the same bytes. Without `--seed`, the run writes its files to `--out` but adds
nothing to the store: keeping every drawn system would fill it. Rerun with the
printed `--seed N` to keep one. After each run's export, the eviction deletes
every cache entry of another engine version (a cache is never migrated), then
the least recently used ones until the cache fits the budget. An eviction that
fails (a cache directory it cannot read) does not fail the run: the files are
already written, and `eviction_error` gives the error (`evicted` still counts
what it removed before). One `--root` belongs to one build: binaries of other
engine versions sharing it evict each other's caches.

The command parses the flags and prints the summary; the store, caches,
build ([world crate](../world/README.md)), export and eviction are
[`run_world`](../adapters/README.md#the-world-use-case). Its notes are
stored with the world in its cache entry (and in the exported `.world`):
a cache hit prints them as read back, never recomputed.

A store under the old default (`map-generator-store` in the working
directory) is not moved: pass `--root map-generator-store` or move it.

It prints a JSON summary on stdout (`schema` 2: schema 1 had the present
keyframe's index, `keyframe`, for `date`; made by `adapters`):

| Field | Meaning |
| --- | --- |
| `schema` | The version of this summary's shape (`adapters::WORLD_SUMMARY_SCHEMA`), raised when a field changes or goes |
| `system` | The system's id (16 hex digits): the stored system's for these inputs, else the id it gets once stored; a drawn seed is not stored, rerun with its `--seed` to store it under this id |
| `body` | The full designation |
| `date` | The date of the state the world shows, Gyr since the star formed: the present, or `--date` |
| `grid` | The grid's subdivision count |
| `engine`, `world_engine` | The system engine and map generator versions |
| `timelines_cached`, `world_cached` | Whether each came from the cache |
| `evicted` | How many cache entries the eviction removed, also those it removed before an error |
| `eviction_error` | The error that stopped the eviction, such as `adapters.store.io: …`; absent when it ran. The entries removed before it still count in `evicted` and leave `uses.json` |
| `world`, `png` | The files written |
| `labels` | The name of each class code, `[code, "name"]` (`[1.0, "Af"]`), for `climate.koppen`, `surface.liquid`, `surface.material`, `surface.terrain`, `surface.biome`, `wind.band`, `cloud.top` and `storm.kind`; absent for other fields |
| `ramp` | The PNG's legend: the stops of its colour ramp, each `[value, [r, g, b]]` in the field's unit (kelvin for a temperature), linear between stops and clamped at the ends; the true colours of `wind.band` leave out the storms, which the PNG shows |
| `notes` | Codes of non-fatal outcomes, empty when none: `world.climate.no-zonal-profile` when the body has no zonal climate (a tidally locked rotator, or a seasonal profile with a temperature at or below 0 K, out of the model's domain; a giant has no such note), so the world holds the relief only and a `climate.*` `--field` is refused; `world.climate.temperature-out-of-range: cell=…, kelvin=…` when a step temperature leaves the stored 20 to 4300 K range (a runaway greenhouse past the hottest published surface) or is not a number, with the same outcome: the relief is kept, no temperature field is stored; `world.climate.no-water-cycle` when the keyframe carries no water cycle, so no precipitation field is stored (the temperature fields are); `world.climate.precipitation-clamped: cells=…` when a step's precipitation passed the stored range's top (9300 mm a month) and was clamped to it. The precipitation fields are stored even when the temperature left its range. `world.surface.no-plants` when a water cycle meets no plants (no vegetation field), `world.surface.no-outlet` when it has no sea for its rivers to reach; `world.relief.drift-past-reach: myr=…` when the plates of a `--date` have drifted for more than 300 Myr, past what reads as a reconstruction. A cache hit prints the notes stored with the world, the same as the run that built it |

Map planet c of seed 15, which has surface water with engine 4:

```bash
map-generator world --seed 15 --body c --out out
```

The same with a smaller cache, given before the command:

```bash
map-generator --cache-budget 512MiB world --seed 15 --body c --out out
```

The `world` command fails with exit 1 and a code: those of the draw
(`system.*`), the relief (`world.relief.*`), the climate
(`world.climate.unknown-gas`: the air holds a gas without a weight field;
`world.climate.unknown-ice-edge`: an ice edge of an unknown kind), and
the `adapters.*` ones of the use case, the store, the cache codec and the
export, listed in the
[adapters README](../adapters/README.md#error-codes).

A `--field` that no world stores (`relief.slope`, a typo) is refused as a
usage error before anything is drawn (`world::FIELDS` lists the codes). A
listed field this body's world lacks (a climate field on a body without a
zonal climate) is still refused by the export, after the world is built.

The world is stamped with the body timeline's engine version and the map
generator's, so a new engine never reads an old cache entry.

## Error codes

`CliError` displays a code with named parameters
([format](../timeline/README.md#error-codes)); a failure of a library
shows that library's
own code (`system.*`, `contract.*`, `world.*`, `adapters.*`…). The
`adapters.*` codes (`--explain`, `world`, `--cross-sections`) are listed in
the [adapters README](../adapters/README.md#error-codes); the others are:

| Code | Parameters | When |
| --- | --- | --- |
| `cli.json` | `serde_json`'s text | The output could not be written as JSON |
| `cli.seed.unavailable` | `getrandom`'s text | The OS gave no random source for the root seed |
| `cli.io` | the OS's text | Stdout could not be written |

## Exit codes

| Code | Meaning |
| --- | --- |
| 0 | Success (also when the reader closes stdout early) |
| 1 | The command failed; stderr is `map-generator: <code>[: <parameters>]` ([format](../timeline/README.md#error-codes)) |
| 2 | Usage error: a bad flag, a malformed `ID=COUNT`, a `--cell-km` at or below 0 or not finite, an odd, zero or too large `--width`, a malformed `--field` |

A stdout write error other than a closed pipe exits 1 with `cli.io`.

## Ports

None.

## Dependencies

Every crate.

The direction of dependencies is checked by `tools/guardrails`
(`mise run test:tier1`). See the [architecture rewrite design](../../docs/superpowers/specs/2026-11-20-architecture-rewrite-design.md),
section Architecture > Crates.
