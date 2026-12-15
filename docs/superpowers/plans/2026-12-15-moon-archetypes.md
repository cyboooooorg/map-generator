# Moon archetypes Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** A request can ask the seven moon archetypes of `legacy-final`
(`io-like`, `europa-like`, `ganymede-like`, `callisto-like`,
`titan-like`, `triton-like`, `enceladus-like`) with `--archetype ID=COUNT`;
each comes out as a moon of its host giant with its pinned mass, orbit,
ice share and Earth's U and Th.

**Architecture:** Moon archetypes are a third static table in
`crates/system/src/archetype.rs` beside `PLACEMENTS` and `COMPOSITIONS`.
Before the planets are placed, moon ids are turned into host counts
(`with_moon_hosts`); once a host giant is modelled, `moons::of_giant`
puts its asked moons into the drawn disc (closest drawn moon replaced)
or into the Triton-like capture. The moon's trial carries its archetype
id, so `planet::draws` applies its composition pins as it does a
planet's.

**Tech Stack:** Rust (crates `system`, `regression`), mdBook science
docs with `docs/science/po/fr.po`.

**Spec:** the decisions D1 to D5 on #1095
(<https://github.com/cyboooooorg/map-generator/issues/1095#issuecomment-7733450462>),
and the legacy files `git show legacy-final:archetypes/<id>.toml`.

## Global Constraints

- Drawn systems stay byte-identical: no new uniform is drawn on an
  existing stream (new streams, read only for an asked moon, are free);
  a zero-width water pin returns its value without a draw. No engine bump, `crates/regression/data/engine-digests.csv`
  unchanged (tier 2 checks it).
- No system or world is generated outside tier 3: tier-1 tests exercise
  pure functions and single-trial draws only (as `planet/chain_tests.rs`
  does); whole systems with asked moons go in a `#[ignore = "heavy: …"]`
  test of `crates/regression/tests/moons_census.rs`.
- No value without its source: each pin carries the legacy file's
  source comment, copied, as `// Source: legacy-final archetypes/<id>.toml; …`.
- K stays at Earth's (Wiki study 76); U and Th pinned at 0 dex (D3).
- Every change of `docs/science/*.md` updates `docs/science/po/fr.po` in
  the same commit.
- Commits: Conventional Commits, English, no emoji, footer `Refs: #1095`.
- No build or test while another session announces a test:heavy window
  (the execution starts after mapgen2's "window closed"); tier 3 runs
  only in a window the main session announces.
- No change to `crates/science` or `crates/world` (else warn mapgen1 or
  mapgen2 first).

## Review Focus

1. An asked moon that cannot last (tidal bound, Roche limit, past the
   reach, or a host that did not end a giant / an ice giant for
   `triton-like`) must fail with `system.asked-moon-lost`, never vanish
   silently. Test in Task 2.
2. Two asked moons of one host nearest the same drawn moon: each takes a
   distinct slot, numbered closest first. Test in Task 2.
3. A host also asked by itself (`jupiter-like=2` with `io-like=1`): two
   Jupiters, Io round the first copy only; `io-like=0` asks nothing.
   Test in Task 1.
4. `enceladus-like` (1.8e-5 M⊕) through the planet chain: it must model,
   or the tier-3 test reports which domain edge it meets (report it to
   the main session, do not widen a bound). Test in Task 3.
5. An asked `earth-like` or any drawn system is unchanged by the
   water-range type change. Covered by the tier-2 engine digests and the
   existing `archetype.rs` tests (Task 1).

---

### Task 1: Moon archetype tables and the host counts (sonnet)

**Files:**

- Modify: `crates/system/src/archetype.rs` (module doc l. 1-43,
  `ArchetypeComposition` l. 111, `COMPOSITIONS` l. 447, tests from l. 770)
- Modify: `crates/system/src/planet/draws.rs:248` (water pin)
- Modify: `crates/system/src/planet/chain_tests.rs:358` (type change only)
- Modify: `crates/system/src/lib.rs:28-29` only if a new item must be public (none expected)

**Interfaces:**

- Produces:
  - `pub(crate) enum MoonOrigin { Disc, Captured }`
  - `pub(crate) struct MoonPlacement { pub host: &'static str, pub origin: MoonOrigin, pub mass: (EarthMass, EarthMass), pub axis_radii: (f64, f64), pub eccentricity: (f64, f64) }`
    (`Captured` means retrograde, 2c's band: D1)
  - `pub(crate) fn moon(id: &ArchetypeId) -> Option<&'static MoonPlacement>`
  - `pub(crate) fn with_moon_hosts(asked: &BTreeMap<ArchetypeId, u32>) -> BTreeMap<ArchetypeId, u32>`:
    moon ids removed; each host's count = max(its own asked count, the
    largest count among its moons); unknown ids pass through (the
    existing `UnknownArchetype` path still reports them).
  - `pub(crate) fn moons_for(asked: &BTreeMap<ArchetypeId, u32>, host: &ArchetypeId, copy: u32) -> Vec<ArchetypeId>`:
    the moon ids whose host is `host` and whose count is above `copy`,
    in id order.
  - `ArchetypeComposition.water_fraction: Option<(f64, f64)>`, a range;
    the planet entries become zero-width (`Some((w, w))`).

- [ ] **Step 1: Write the failing tests** in `archetype.rs` `mod tests`:
  - `moon_archetypes_name_a_giant_host`: for each of the 7 ids,
    `moon(id)` is `Some`, `placement(host)` is `Some`, `placement(id)` is
    `None`, every range has `lo <= hi`; `triton-like` is `Captured`, the
    others `Disc`; `titan-like`'s mass is `(0.0225, 0.0225)`.
  - `moon_compositions_pin_earths_uranium`: for each id,
    `composition(id).radiogenic_abundance == Some(0.0)` and
    `water_fraction` is the table's range below.
  - `moon_ids_ask_their_host`: `with_moon_hosts({io-like:1, europa-like:1})`
    is `{jupiter-like:1}`; `{jupiter-like:2, io-like:1}` gives
    `{jupiter-like:2}`; `{titan-like:2}` gives `{saturn-like:2}`;
    `{io-like:0}` gives `{}`; `{earth-like:1}` is unchanged.
  - `moons_go_round_their_copy`: with `{jupiter-like:2, io-like:1, europa-like:2}`,
    `moons_for(.., jupiter-like, 0) == [europa-like, io-like]`,
    `moons_for(.., jupiter-like, 1) == [europa-like]`.
  - Replace the test at l. 975 (`titan-like` unknown) by one asserting
    `asked_host(&with_moon_hosts(&asked(&[("titan-like", 1)])), None, None)`
    returns Saturn's host (G2V, `SOLAR_AGE`).

- [ ] **Step 2: Run them, expect failure**

  Run: `cargo nextest run -p system archetype::tests`
  Expected: FAIL, `moon`, `with_moon_hosts`, `moons_for` not found.

- [ ] **Step 3: Implement** the items above. Values, each with its legacy
  source comment copied from `legacy-final:archetypes/<id>.toml`
  (masses in Earth masses, axes in host radii):

  | id | host | origin | mass | axis | e | water |
  |---|---|---|---|---|---|---|
  | io-like | jupiter-like | Disc | 0.014–0.016 | 5.8–6.0 | 0.004–0.005 | 0–0 |
  | europa-like | jupiter-like | Disc | 0.007–0.009 | 9.0–10.0 | 0.008–0.01 | 0.06–0.10 |
  | ganymede-like | jupiter-like | Disc | 0.022–0.027 | 14.0–16.0 | 0.001–0.002 | 0.40–0.50 |
  | callisto-like | jupiter-like | Disc | 0.016–0.020 | 25.0–28.0 | 0.005–0.01 | 0.45–0.55 |
  | titan-like | saturn-like | Disc | 0.0225 | 18.0–22.0 | 0.02–0.03 | 0.40–0.50 |
  | triton-like | neptune-like | Captured | 0.003–0.004 | 13.0–15.0 | 0.0–0.0001 | 0.25–0.35 |
  | enceladus-like | saturn-like | Disc | 1.6e-5–2.0e-5 | 3.9–4.0 | 0.004–0.005 | 0.32–0.37 |

  Each moon's `COMPOSITIONS` entry: `FREE` plus `radiogenic_abundance:
  Some(0.0)` (D3, comment: Earth's U and Th, legacy's `[0.9, 1.1]` was a
  calibration without a source, #1354 studies the chondritic rock) and
  `water_fraction: Some(range)`. Not ported, said in the module doc:
  `age_gyr` (the host carries it), Titan's `ch4`/`n2` (D4),
  `[moon.resonance]` (D2). In `draws.rs`, a zero-width range returns its
  value as `Provenance::Input` with no draw; a wider one draws
  `lo + (hi - lo) * uniform_draw(seed.derive(labels.water).derive("asked"))`
  as `Provenance::Drawn`.

- [ ] **Step 4: Run the tests, expect pass**

  Run: `cargo nextest run -p system archetype:: planet::`
  Expected: PASS, the existing earth-like and mars-like tests included.

- [ ] **Step 5: Commit** `feat(system): add the moon archetype tables`

### Task 2: Asked moons round their host (opus: trace and numbering)

**Files:**

- Modify: `crates/system/src/draw/mod.rs:171-190` (`draw_system`)
- Modify: `crates/system/src/engine.rs:72` (pass the asked map)
- Modify: `crates/system/src/moons.rs` (`draw` l. 731, `placed_moon`
  l. 1395, `of_giant` l. 1449, `triton` l. 941, module doc l. 1-74)
- Modify: `crates/system/src/error.rs` (new variant, its Display and its
  table test l. 170)
- Test: `crates/system/src/moons_tests.rs` or the module's existing test file

**Interfaces:**

- Consumes: Task 1's `moon`, `MoonPlacement`, `MoonOrigin`,
  `with_moon_hosts`, `moons_for`.
- Produces:
  - `SystemError::AskedMoonLost { archetype: ArchetypeId }`, Display
    `system.asked-moon-lost: archetype=<id>`.
  - `pub(crate) fn draw(drawn, states, impacts, asked: &BTreeMap<ArchetypeId, u32>, trace)`.
  - `pub(crate) struct AskedMoon { pub id: ArchetypeId, pub mass: EarthMass, pub a: AstronomicalUnit, pub e: f64, pub longitude: f64 }`
    and `fn asked_moon(id, placement: &MoonPlacement, radius: AstronomicalUnit, seed: Seed) -> AskedMoon`:
    uniforms in the order mass, axis, eccentricity, longitude, on the
    stream `planet.seed.derive(&format!("moons/asked/{id}"))`; a
    zero-width range takes no uniform's value (the uniform is still drawn,
    to keep the order fixed).
  - `pub(crate) enum Source { Drawn(usize), Asked(usize) }`: a drawn
    moon's index in the layout (it indexes `OrbitDraws.longitude` and
    `.spacing`, and names its layout neighbour `index - 1`), or an asked
    moon's index in `asked`. (Not `Origin`: that name is the rocky
    moons' enum.)
  - `impl Layout { pub(crate) fn with_asked(&self, placed: Vec<Placed>, asked: &[AskedMoon]) -> Vec<(Placed, Source)> }`:
    asked moons taken in increasing `a`, each replacing the unclaimed
    drawn moon closest in `a` (appended when none is left); then every
    drawn moon closer than `SPACING.0` mutual Hill radii
    (`science::orbit::mutual_hill_spacing`) to an asked one removed;
    the rest sorted by `a`. An asked moon's `Placed` has its own mass, a,
    e and period, `share` 0 and `resonant` false.
  - `fn asked_triton(draws: [f64; 7], ratio: f64, radii: f64) -> Triton`
    (`radii` = the asked `a` over the giant's radius).

- [ ] **Step 1: Write the failing tests** (pure, no system drawn):
  All with a 318 M⊕ giant and moons of 0.01 M⊕.
  - `asked_moon_replaces_the_closest_drawn_one`: drawn `Placed` at 6, 15
    and 30 radii; asking a moon at 14 radii gives
    `[Drawn(0), Asked(0), Drawn(2)]` at 6, 14 and 30.
  - `two_asked_moons_take_distinct_slots` (Review Focus 2): drawn at 6
    and 40; asked at 12 and 15, both closest to 6: the first takes
    slot 0, the second slot 1; result `[Asked(0), Asked(1)]` at 12 and 15.
  - `asked_moon_without_drawn_ones_is_added`: `placed` empty, one asked,
    one tagged moon.
  - `drawn_moon_too_close_to_an_asked_one_is_dropped`: a drawn moon whose
    mutual-Hill spacing with an asked one (`science::orbit::mutual_hill_spacing`)
    is under `SPACING.0` is removed (drawn at 6, 13 and 15, asked at
    14.5: the one at 15 is replaced, the one at 13 goes, about 4 mutual
    Hill radii away; the one at 6, about 30 away, stays).
  - `asked_triton_is_retrograde`: `asked_triton` gives `to_equator` in
    `TRITON_RETROGRADE_EQUATOR`, the given ratio and radii, whatever
    `draws[0]` and `draws[3]`.
  - `asked_moon_lost_displays_its_code`: in `error.rs`'s table.

- [ ] **Step 2: Run them, expect failure** (`cargo nextest run -p system moons:: error::`).

- [ ] **Step 3: Implement.**
  - `draw_system`: `let planets = with_moon_hosts(&request.archetypes);`
    feeds `asked_host`, `host_classes` and `place::place` instead of
    `request.archetypes`.
  - `engine.rs`: pass the request's archetypes (an empty map for a body
    request).
  - `moons::draw`: for each placement, `copy` = how many earlier
    placements carry the same `trial.archetype`; `moons_for(asked, id, copy)`
    gives its asked moons. A planet with asked moons that is not a giant
    (`disc_kind` is `None`), or a `Captured` one round a planet that does
    not `captures_triton`, returns `AskedMoonLost`.
  - `of_giant`: `Disc` asked moons go through `layout.with_asked`; the
    early `return Ok(Vec::new())` (no moon, no capture) also requires no
    asked moon. A `Captured` one replaces the `triton(..)` result by
    `asked_triton(t.draws, ..)`, `t.draws` read from the same
    `moons/capture` stream as today (the stream is read whether or not
    the capture formed), and its e is the archetype's; `capture_nodes`
    then records the asked mass and axis leaves in place of the
    `TRITON_MASS_RATIO` and axis uniforms and of the odds.
  - Trace: an asked moon's mass, axis and e are leaves
    (`Provenance::Input` for zero width, else `Drawn`), with no `SHARE`
    leaf; its perihelion longitude is its own draw; its
    `Trial.archetype` is `Some(id)` (a new parameter of `placed_moon`). A
    drawn moon's axis cites the moon just inside it only when that moon
    is `Drawn(index - 1)` and keeps today's resonant or spacing
    derivation; otherwise it is recorded from its own spacing (or
    first-orbit) draw leaf and the giant's radius, not resonant. A drawn
    moon removed for spacing is recorded with `codes::UNSTABLE` from its
    mass node, as the Roche removal is, and takes no number.
  - An asked moon above the tidal bound, inside the Roche limit or past
    the reach returns `AskedMoonLost` (Review Focus 1); a drawn one keeps
    today's handling.
  - Update the module doc (an **Asked moons** bullet) and
    `crates/system/README.md` (the error table l. 237-239, the slots
    paragraph l. 47).

- [ ] **Step 4: Run tier 1, expect pass** (`mise run test:tier1`).

- [ ] **Step 5: Commit** `feat(system): place asked moon archetypes round their host`

### Task 3: Tier-3 check and the science docs (sonnet)

**Files:**

- Modify: `crates/regression/tests/moons_census.rs` (new heavy test)
- Modify: `docs/science/how-many-moons.md` (new section after l. 545,
  departures in l. 612), `docs/science/planet-interiors.md` (l. 1314-1320
  on asked moons and partners, l. 1542-1543 on the radiogenic range),
  `docs/science/po/fr.po`
- Modify: `crates/cli/README.md:22` ("planets or moons of an archetype"),
  with an example `--archetype titan-like=1`, and the id list of the
  `--archetype` help (`crates/cli/src/args.rs:59-62`)

**Interfaces:**

- Consumes: Task 2's behaviour through `system::generate`.

- [ ] **Step 1: Write the heavy test** `asked_moon_archetypes`,
  `#[ignore = "heavy: draws 7 moon archetypes over 8 seeds"]`, seeds 1-8,
  with an `inputs`-like helper taking a map of archetypes (the file's
  `inputs` takes one id): for each id, the system has one
  moon with that archetype round a planet of the host archetype; its
  mass, axis over the host's radius and e lie in the Task 1 table's
  range; its radiogenic leaf is 0; `triton-like`'s inclination to its
  planet's orbit is above 90°. Plus one request
  `{io-like, europa-like, ganymede-like}` that puts all three round one
  Jupiter. Print each failure's error code rather than stopping at the
  first (Review Focus 4).

- [ ] **Step 2: Docs.** `how-many-moons.md` "How it computes an asked
  moon": D1's rule, the drawn moon dropped by spacing, the asked mass
  outside the disc's budget; departures: no resonance partners (D2),
  Titan's factors not ported (D4). `planet-interiors.md`: replace the
  legacy asked-moon and `[moon.resonance]` sentences, and the "0.9 to
  1.1 times the Earth's (Lodders 2003)" wording by Earth's U and Th
  pinned, K at Earth's, #1354 open. Update `fr.po` for each changed
  paragraph (French glossary of the book).

- [ ] **Step 3: Build the book** (`mise run docs:build`), expect no
  KaTeX or msgid warnings.

- [ ] **Step 4: Commit** `docs(science): describe the asked moon archetypes`
  (the heavy test may go with Task 2's commit if preferred).

### Task 4: Verification (main session)

- [ ] `mise run test` (tiers 1 and 2), outside any other session's
  window: PASS, `engine-digests.csv` unchanged.
- [ ] In a window announced to mapgen1 and mapgen2:
  `cargo nextest run -p regression --run-ignored only asked_moon_archetypes --release`;
  paste its output in the PR.
- [ ] `branch-reviewer` on the whole branch, then `pr-shepherd` (PR into
  `main`, `Closes #1095`).
