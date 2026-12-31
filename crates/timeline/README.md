# `timeline`: the contract between the engines

The published language shared by the system engine and the map
generator: per body, its keyframes (the full state at a date, with its
cause trees) and the present date. Dated events are not in the contract
yet. Data types only, with validation.

A keyframe carries physical forcings and states (fluxes per stellar
source, orbit, spin, interior, climate, atmosphere, surface liquid), never
the kind of the central object.

## Types

- `Seed`, `Designation`: the seed hierarchy and the catalogue name of a
  body, a `BodyPath`: the star `MGS 12345 A`, the planet `MGS 12345 b`
  (letters `b` to `zz` from the star, ranks 0 to 649), or the moon
  `MGS 12345 b I` of that planet (upper-case Roman numerals from `I`,
  index 1, to `C`; `MAX_MOONS`, 100, bounds the parse, not the science).
  Only canonical numerals parse (`IIII` does not). `Designation::moon`
  checks the rank and the index. A `Designation`'s `Display`, `FromStr`
  and serde use the text; a `BodyPath` stored as `Orbit.host` is a
  kebab-case tagged enum (`"star"`, `{"planet":{"rank":0}}`,
  `{"moon":{"planet":0,"index":1}}`); `seed_key()` is frozen: the
  star's and the planets' keys never change, a moon's is its text
  (#1296).
- `Trace`, `Traced<T>`, `CauseGraph`: the causes (see below).
- `StellarSources`: one to three stars as a planet sees them (flux,
  equilibrium temperature, star parameters, and per band of high-energy
  light, XUV, Lyman α and Balmer, a `BandLight`: present flux in W/m² and fluence
  since the star's birth in J/m²). Data only: combining the stars is
  `science::orbit`'s (`combined_light`, `combined_equilibrium`), and the
  system engine records each combined value as a cause node.
- `StarState`, `PlanetState` (and their parts: `Orbit`, `Spin`, `Bulk`,
  `Composition`, `Heat`, `Surface`, `Atmosphere`, `GlobalClimate`,
  `SurfaceLiquid`, `Terrain`, `Impacts`, `Biosphere`): the state of a body
  at a date. `Impacts` holds the impact flux and crater size against the
  Moon's (`MoonFlux`, `MoonCrater`), the inputs of the world's craters.
  `Biosphere` is the air life has made, from `Lifeless` (none) through
  `Anoxic` (the air it found) and `Oxidising` (methane gone) to `Modern`
  (oxygen); it is a `Traced` leaf of `Surface`, drawn by the planet model,
  never by the world.
  A giant has no `Surface`; an ice giant, a hot Neptune or a mini-Neptune has a
  `WindProfile` (`uranus` or `neptune`), the measured winds it blows without its
  star, and a gas giant has `Storms`: whose it has (`jupiter` or `saturn`), their
  side, and the star's age when their cycle started. A free or corotating spin
  turns in a time above zero. An `Atmosphere`
  holds its surface pressure and a weight per `Gas` (N₂, CO₂, H₂O, CH₄, NH₃,
  SO₂, O₂, Ar; the gas's mass times the gravity over the planet's area, in bar,
  in the field `partial`), whose sum is the surface pressure. A gas's partial
  pressure depends on the whole air: a reader converts it
  (`science::radiation::gases::Weights::partial_pressures`, issue #749).
- `Orbit` names its `host` (a `BodyPath`, not traced): the star for a
  planet, its planet for a moon, checked by `Timeline::validate`
  (`contract.host-mismatch`). Its `inclination` is measured against the
  plane of the host's orbit: the system's invariable plane for the star,
  the planet's orbit for a moon. `PlanetState::year` is the heliocentric
  year, the orbital period round the star (a moon's is its planet's):
  the world reads the seasons from it. On an orbit round the star it is
  `orbit.period`, checked by `PlanetState::validate`
  (`contract.year-mismatch`).
- `Spin` holds the rotation period, the obliquity and a `SpinState`
  (`Free`, `Synchronous { substellar_longitude }`, `Resonant { spin,
  orbit }`, `Corotating { moon }`, #604, #1297): a held state's period is
  `SpinState::period`'s on the orbit, exactly; `Corotating` (a planet
  locked to its own moon, Pluto-Charon; `moon` counts from 1 as
  `BodyPath::Moon`'s `index`) has no such period, its `rotation_period`
  is the moon's orbital period and consumers treat it as `Free`; checked by `Spin::validate`
  (`PlanetState::validate`, `contract.spin-state-mismatch`).
- `ZonalClimate` (`Surface::zonal`, engine 6): the profile's ice line
  (`ice_edge`, an `IceEdge`: `None`, `Cap { x }`, `Belt { x }` or
  `Global`, with `x = sin φ`), the edge of the ice sheets the albedo
  used, as far as the water reaches (`ice_sheet_edge`, since system
  engine 37, #1018), their area share, and the `SeasonalProfile`: the surface
  temperature of the land and of the sea in `ZONAL_BANDS` (36) bands
  equal in `x = sin φ`, from south to north, at each of `SEASON_STEPS`
  (12) equal-time steps from the northern spring equinox (`land(band,
  step)`, `sea(band, step)`). The 12-step mean of a band is the same for
  land and sea. Both vectors must hold one row per band, else
  `contract.profile-bands` on construction and on deserialisation, and
  every temperature must be above 0 K, else
  `contract.profile-not-above-zero` (the engine publishes no profile
  below its domain, #1145). The
  diffusion `D` and the longwave slope `B` it was solved with are cause
  nodes (`planet.surface.zonal.diffusion`,
  `planet.surface.zonal.longwave-slope`), not fields, as is the light a
  hazy disc takes (`planet.surface.zonal.insolation`). `ZonalClimate::water`
  (`planet.surface.zonal.water`, optional, absent from the serialised
  form when `None`) is the `ZonalWater` cycle: the evaporation E and the
  net flux P - E in kg m-2 s-1 and the available energy A in W m-2
  (before the evaporation cap, never below 0, `contract.negative-available`)
  per band and step (36 x 12, else `contract.water-bands`), and the
  Hadley cell's poleward edge in radians. Precipitation is
  `ZonalWater::precipitation`, E + (P - E)
  floored at 0, the only place P is formed; a negative sum beyond a
  rounding margin (`PRECIPITATION_MARGIN`, a share of E) is
  `contract.negative-precipitation`. `zonal` is `None`
  for a tidally locked rotator (#604) and where the seasonal balance
  leaves its domain, a temperature at or below 0 K (#1145).
  `Water::ocean_share` is the share of the surface under one connected
  sea, liquid or frozen;
  `Water::can_be_liquid`, whether liquid water can stand at the surface
  (the pressure at or above water's triple point).
- `IceShell` (`Surface::ice_shell`, optional, absent from the serialised
  form when `None`; C-IS1 of #537): the ice shell of a frozen body over
  its water layer (`None` where the layer's base is no warmer than the
  surface), its mean and polar thickness, its stagnant lid, the ocean
  beneath, whether it convects, its base temperature and `vent_cap`
  (C-IS3, optional): the angular radius round each pole where the shell
  cracks through to the ocean and vents; `None` when the body does not.
- `InteriorProfile`: layers with their stored mass, and radial samples.
  A `Layer` has an outer radius, a mass, a `Material` and a
  `MatterState`; a star's zone adds its `Transport`, and a layer cut from
  an equation of state its `LayerPhase` (`olivine-pyroxene` and
  `bridgmanite-periclase` for the upper and lower mantle,
  `hydrated-silicate` for a hydrated core,
  `liquid-iron-alloy` and `solid-iron-alloy` for the core,
  `liquid-water`, `ice-ih`, `ice-iii`, `ice-v`, `ice-vi`, `ice-vii`), so
  that two adjacent layers of one material and state tell apart.
  `phase` is optional: `None` for an envelope, steam, a giant's core or
  a star's zone. Under an `IceShell` the water layers are cut (C-IS2 of
  #537): ice Ih, then ice III, down to the shell's base, the liquid
  ocean down to its floor, the equation of state's ices below; each
  piece keeps its density, so mass and outer radius stay.
- `Keyframe`: a date, a `BodyState` and the cause graph of its fields.
- `Timeline`: the keyframes of one body, with its seed, the
  `EngineVersion` of the system engine that made it and the present date.
  `present_keyframe()` returns the index and the keyframe dated at the
  present, if any.
- `WorldEngine`: the version of the map generator, a type of its own so
  that a world's two engine versions cannot be swapped.

Enums are `#[non_exhaustive]`, serialise in kebab-case and report their
variant as a code to the cause graph.

## The cause rule

- Only a `Trace` makes a `Traced<T>`: the code that computes a value
  records its node (`leaf` for an input, `record` for a derived value
  with its sources). Nothing recomputes a value to explain it.
- One trace per system. Each keyframe freezes its own subgraph:
  `Keyframe::new` keeps the nodes its state holds and their sources,
  renumbers them from 0 and rewrites the ids in the state.
- A keyframe that came through deserialisation is checked with
  `Keyframe::validate`: valid graph, valid state, every id present.

## The seed rule

`fnv1a64` is public: the catalogue hashes the inputs of a system with it
to make its id, so its output never changes.

Nothing draws outside the seed hierarchy: a child seed is derived from
its parent by label (`Seed::derive`). A timeline stores its seed and
engine version; both are cache keys, nothing is migrated.

## Validation

`Keyframe::new` and `Timeline::new` return a `ContractError` (a code
with parameters, never text): eccentricity below 1, interior layers
strictly increasing in radius, finite numbers, at least one keyframe,
dates strictly increasing, one kind of body per timeline.

## Error codes

Every error of the workspace, `ContractError` and those of the other
crates, displays in one format, so that `adapters` or a reader can match
it without parsing a sentence:

```text
<code>[: <key>=<value>, <key>=<value>...]
```

- The code follows the grammar of a cause `Code` (dotted segments of
  `[a-z][a-z0-9-]*`) and starts with its crate: `contract.` for this
  one, then `science.`, `system.`, `world.`, `catalogue.`, `adapters.`,
  `cli.`, and `figures.` for the figures tool
  (`contract.not-finite: code=keyframe.date`,
  `science.stellar.before-zams: zams=0.1`).
- Parameters are named and carry no unit: the variant's doc comment
  gives it. Numbers, codes and designations are written as they are;
  any other text (what a user typed, a path) is quoted with Rust's
  `Debug`, lists too (`pointers=["/a", "/b"]`), so a value never holds the
  separators (a comma, an `=`) unquoted.
- A variant that only carries another error of the workspace displays
  that error's text, unchanged (`SystemError::Contract(NoSource)` shows
  `contract.no-source`). One that carries a foreign error (`io::Error`,
  `serde_json::Error`) shows its own code, then that error's text, last
  and unquoted (`cli.io: disk full`), after its parameters if it has
  any (`figures.io: path="/x/a.svg", disk full`): a reader takes the
  `key=value` pairs from the left and the rest as that text.

Each crate's README lists its own codes. The contract's:

| Code | Parameters | When |
| --- | --- | --- |
| `contract.invalid-designation` | `text` (quoted) | A designation that does not parse or is out of range |
| `contract.rank-out-of-range` | `rank`, `max` (the last rank, 649) | A planet rank past `zz`, in a designation built by hand through its public fields (a parsed one fails with `contract.invalid-designation`) |
| `contract.moon-index-out-of-range` | `index`, `max` (100) | A moon index outside 1 to 100, in a designation built by hand through its public fields |
| `contract.invalid-code` | `text` (quoted) | A cause or event code that is not a valid code |
| `contract.not-finite` | `code` | A NaN or infinite number, found under `code` |
| `contract.unknown-node` | `node` | A reference to a cause node that does not exist |
| `contract.no-source` | | A star without any source |
| `contract.too-many-sources` | `count` | More sources than a keyframe holds |
| `contract.eccentricity-not-below-one` | | An orbit of eccentricity 1 or more |
| `contract.layers-not-ordered` | | Interior layers or samples not ordered by radius |
| `contract.keyframes-not-ordered` | | Keyframes not ordered by date |
| `contract.no-keyframe` | | A timeline without keyframe |
| `contract.mixed-body-kinds` | | Keyframes of several kinds of body in one timeline |
| `contract.body-kind-mismatch` | | A designation of one kind of body on keyframes of another |
| `contract.age-mismatch` | | A planet state whose age is not its keyframe's date |
| `contract.present-outside-keyframes` | | A present outside the keyframes' span |
| `contract.sources-not-ordered` | | Stellar sources not in non-increasing mass |
| `contract.not-a-prefix` | `len` | A scratch trace adopted by a trace that is not its prefix |
| `contract.profile-bands` | `land`, `sea` (row counts) | A seasonal profile without one row per band |
| `contract.profile-not-above-zero` | `band`, `step` | A seasonal profile with a temperature at or below 0 K, land's first |
| `contract.water-bands` | `evaporation`, `net`, `available` (row counts) | A zonal water cycle without one row per band |
| `contract.negative-available` | `band`, `step` | A zonal water cycle whose available energy A is below 0 |
| `contract.negative-precipitation` | `band`, `step` | A zonal water cycle whose E + (P - E) is below 0 beyond `PRECIPITATION_MARGIN` |
| `contract.year-mismatch` | | A planet state round the star whose year is not its orbital period |
| `contract.host-mismatch` | | An orbit round another host than the designation names: the star for a planet, its planet for a moon |

Each crate checks every variant of its errors with
`science::assert_error_codes!` (#803): one row per variant, a pattern,
a sample and its text. The rows build a match with no wildcard arm, so a
new variant does not compile until it has its row, sample included.

## Features

`fixtures`: structural fixtures (`timeline::fixtures`, for example
`earth_like_fixture` and `leaf`) for the tests of the crates that consume
the contract. Enable it in `dev-dependencies` or a test crate, as `world`
does: a production build does not need it.

## Left to later tracks

The fields not in the contract yet are listed in the table of the
[rewrite contract design](../../docs/superpowers/specs/2026-11-21-rewrite-contract-design.md),
section Fields left to later tracks.

## Ports

None: the map generator receives timeline states as arguments.

## Dependencies

`science` (units only).

The direction of dependencies is checked by `tools/guardrails`
(`mise run test:tier1`). See the [architecture rewrite design](../../docs/superpowers/specs/2026-11-20-architecture-rewrite-design.md),
section Architecture > Timeline (the contract).
