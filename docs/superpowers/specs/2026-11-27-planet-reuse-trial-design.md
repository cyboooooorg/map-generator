# Reuse the kept trial's planet chain (#771): design

## Intent

Since engine 4, the planet chain (interior, air, climate, life) runs
twice for every planet that is kept. The draw runs it on the circular
trial to classify it, then `planet::model` runs it again on the
placement's eccentric trial. The climate solve's longwave radiative
transfer is most of the generation time of a system with rocky planets.
On the 8 tier-2 references, `model` costs about as much as the kept
trials' `class_of`. Today 40 seeds take about 39 s.

This design runs the chain once per kept planet, on the eccentric trial,
during the draw. `model` reuses it. The goal is roughly halving the
generation time of systems with rocky planets and the time of tier 2.
Doing the cheap placement checks before the climate cuts the cost of
rejected tries too.

It also closes two gaps found by the planet PR 2d-4 review (#771's
comments):

- **K1:** the class the draw reads, from the circular trial, can differ
  from the class `model` gives, from the eccentric trial.
- **The error gap:** a placement whose eccentric chain fails makes
  `map-generator system` exit 1, with no retry. The failure is a
  `SystemError::Planet` that `report.rs` propagates.

## Measured before the choice

Each planet of the 8 references was run through `model` twice, on the
circular trial and on the eccentric one (release build, throwaway test
in the worktree, not committed). The eccentric orbit changes the
climate. The placed spin does not change it, since the climate reads
only the obliquity and the obliquity is the same on both paths. The
change comes from two things:

- the orbit-mean flux factor;
- the tidal heat, which is zero on a circular orbit.

| Reference | Planet | e | ΔT surface | Other |
| --- | --- | --- | --- | --- |
| 5 | b Rocky | 0.157 | +2.58 K | pressure −7.3 % (8e-8 bar) |
| 6 | b Runaway | 0.063 | +1.01 K | regime Episodic → HeatPipe (tidal 1.5e15 W) |
| 6 | c, d, e, f Runaway | 0.013–0.072 | +0.03 to +0.66 K | none |
| 7 | b Rocky | 0.017 | 0.00 K | none |
| 8 | d Runaway, e SteamWorld | 0.060, 0.080 | +1.04, +1.23 K | none |

No reference changes class, albedo, climate state, liquid or life.

The draw reads the radius and density of every kept planet. For rocky
planets they are equal between the two orbits, to about 1e-16. For
giants and hot Neptunes they differ by up to 1.4e-3 relative.

## Goals

- One chain per kept planet, on the eccentric trial. `model` keeps
  computing every value it computes today, but no longer re-solves the
  chain of a kept planet.
- The climate of every planet stays what it is at engine 4: the chain
  on the eccentric trial with the placement's obliquity.
- The class the draw reads is the class of the state (K1 closed).
- A chain failure on the eccentric trial spends the try, as a failure
  on the circular trial does today (error gap closed).
- Rejected tries no longer pay for a climate solve when a check that
  needs no climate rejects them.
- Measured with `generation-profiler`, before and after: 40 seeds, the 8
  references, and the tier-2 wall time.

## Non-goals

- Making the climate cheaper (`science::radiation`): #763 and others.
- A cache keyed on the trial. mapgen3 measured 0 hits within the draw.
- Tidal locking, the substellar point, or reading the rotation period in
  the climate (#604).

## Anti-goals

- Reusing the circular trial's chain in `model` (option A). It drops the
  tidal heat and the eccentricity flux factor, and gives a state whose
  orbit and climate disagree.
- A second code path for a value. The chain stays the one computation of
  every planet value and keeps its cause nodes. The draw records no
  second node for a value the chain computed. In particular, there is
  one spin node set and one class node per kept planet.
- A trace layout that depends on which real caller ran the draw. mapgen3's
  `the_draw_is_pure_within_a_run` compares the timelines of
  `generate_with(ref 1, …)` with those of the references, which are built
  through the regression's logging classifier. Both go through
  `planet::Chain` after the switch (the regression's logging wraps it), so
  they give the same trace node for node. A plain closure carries no
  chain (below) and lays out its trace differently; no test compares a
  closure draw with a `Chain` draw (my call).

## Approaches considered

- **A. Strict reuse of the circular chain.** About ÷2, but the worlds
  change: no tidal heat, one regime change on reference 6, and the
  orbit and climate disagree. Rejected.
- **B. Reuse only when the inputs are equal (e = 0).** No drawn
  eccentricity is 0, so it gains nothing. Rejected.
- **C. Classify the eccentric trial in the draw and carry its chain to
  `model`, with the cheap checks before the climate.** Chosen by the
  user. It closes K1 and the error gap.
- **D. Keep two solves.** No gain. Rejected.
- **E. The draw reads only the pre-climate part, and `model` runs the
  chain once.** Simpler and faster than C. Rejected by the user because
  it keeps the error gap: a climate failure would stay fatal, with no
  retry.

## Design

### What the draw needs from a trial

The draw reads three things from the classifier, all known once
`formed` has run, before the climate:

- **The class group:** `HotJupiter`, a giant (`GasGiant`, `IceGiant`),
  or small. It feeds the eccentricity law (`families/laws.rs:386`), the
  K50 pairs (`faces_k50`), the hot Jupiters' cleared zone, the Roche
  factor and the spin law. A planet that kept an envelope leaves the
  chain right after `formed` (`chain.rs:96-108`). Its class comes from
  the body kind, the mass and the period (`classify::decide`).
- **The mean density,** for the Roche floor (`clear_of_the_star`).
- **The radius,** for the spin and for the compact system's slope.

The fine class of a planet with a surface (Rocky, RunawayGreenhouse,
SteamWorld…) is read by the draw only to record `system.draw.class`.

### The classifier, in two steps

`draw_with`'s classifier gets two steps:

- **`group(&Trial, &Trace) -> Result<TrialOutcome, SystemError>`:** the
  pre-climate read of a circular trial. It runs `formed`, then
  `classify` only for a planet that kept an envelope. It returns the
  class (exact for an enveloped planet, `Rocky` for one with a surface,
  whose group is all the draw reads), the radius and the density. It
  carries no chain.
- **`classify(&Trial, &Trace) -> Result<Classified, SystemError>`:**
  the full chain on the eccentric trial, run on a scratch copy of the
  trace as today. `Classified` holds the `TrialOutcome` and an optional
  kept chain (below).

The call sites stay source-compatible. A `Classify` trait has those two
methods and a blanket impl for every
`Fn(&Trial, &Trace) -> Result<TrialOutcome, SystemError>`. The blanket
impl's `group` calls the closure, and its `classify` calls it and
carries no chain. So the stand-in classifier and the draw's test
closures keep working unchanged. `system::planet` gives a type, called
`Chain` here, that implements both steps and carries the chain.

- `class_of`, `class_read`, `TrialOutcome` and `ClassRead` do not
  change: plain values, the scratch discarded. They and `Chain`'s
  `classify` share one internal function that runs the chain and keeps
  the scratch; `class_read` drops it. So `regression/src/lib.rs` keeps
  compiling untouched until the rebase.
- Every real caller switches from passing `class_of` to `planet::Chain`:
  the CLI's `report.rs`, the engine's `generate_with` once mapgen3's
  `system::generate` is merged, and the regression's `references()`. A
  caller that still passes the `class_of` closure gets the same values,
  with no reuse: its `group` is a full chain on the circular trial, its
  `classify` one on the eccentric trial, and `model` runs a third. It is
  slower than engine 4 until the switch, and the PR is opened only after
  it.

### One try, in order

`Rules::attempt` (`draw/place.rs:299`) becomes as follows. `spaced`
reads the eccentric orbit (`Rules::holds` takes `e`), so the eccentric
trial is built before the spacing checks, as today.

1. Propose the mass and the axis, and build the circular trial. Its
   nodes go into the trace, as today.
2. **`group` on the circular trial.** On an error, an asked slot
   returns it and a drawn slot is `Spent`, as the classifier does today.
3. Draw the eccentricity from the group's class (or the archetype's
   range) and the perihelion longitude, exactly as today: same law, same
   stream, same order.
4. `clear_of_the_star` with the group's density, as today before the
   leaves. Record the e and perihelion leaves, then build the eccentric
   sources and trial, as today.
5. **Cheap checks before the climate:** `spaced` and `cleared` with the
   group's class. A failure is `Spent`.
6. **`classify` on the eccentric trial.** An error spends the try (an
   asked slot returns it). This closes the error gap.
7. If the group of the eccentric outcome differs from the group read in
   step 2, the try is `Spent`. The eccentricity was drawn from the wrong
   law. This happens only when the higher mean flux strips an envelope,
   or the reverse. No reference does it.
8. Run the three checks again with the eccentric outcome's density and
   class. A giant's density moves by up to 1.4e-3, so a try at the edge
   of the Roche floor can flip. A failure is `Spent`.
9. **Adopt the chain's nodes into the trace** (below), when there is a
   chain. Then record the kept class and return `Kept`.

Steps 6 to 8 record nothing in the real trace.

The draw's random streams are consumed within a try as today, since
`group` and `classify` draw nothing from the slot's stream. On the
references, the same tries are kept, unless a giant's density flips a
Roche check or a chain fails on one orbit only. Two things move:

- the radius a giant's spin reads, now the eccentric chain's, which is
  also the radius of the giant's state;
- the trace layout.

### Carrying the chain

- `Chain`'s `classify` runs the chain on `scratch = trace.clone()`, as
  `class_read` does today, and returns the outcome with a kept chain:
  the chain's values (`Chained`, behind an `Arc`), whose node ids are
  valid in the scratch, and the scratch itself until it is adopted.
- Step 9 adopts the scratch with a new `Trace::adopt` in `timeline`. It
  takes the scratch when the real trace is a prefix of it, node for node.
  The ids in `Chained` then mean the same in the real trace. A trace that
  grew or differs is a contract error, never a silent renumbering.
- After adoption, the kept chain holds only the chain's values. `Placed`
  holds it, and `draw_with` puts it in a new field of `Placement`
  (mapgen3 agreed to a field on `TrialOutcome` or `Placement`).
- `model(&Placement, &mut Trace)` keeps its signature:
  - With an adopted chain, it runs only `state_of` and `validate`.
  - With a chain never adopted, it is an error: a contract error at
    first, `SystemError::ChainNeverAdopted` since #791.
  - Without one (a placement built by hand in a test, or a draw run with
    a plain closure), it runs the chain as today. It is the same
    function: no second computation of any value.

### One spin and one class per planet

- **Spin.** Today the chain (`Spun::Trial`) calls `spin::spin` with
  the rocky law and the formed radius, and keeps only the obliquity.
  `draw_with` then calls `spin::spin` again for the placement, with the
  outcome's class and radius. Once the chain's nodes are adopted, that
  would leave two obliquity nodes for one value.

  The placement cannot take the chain's whole `Spin` either. The
  rotation period reads the radius. A steam world's final radius (its
  Turbet et al. 2020 envelope) is not its formed radius, so its period
  would change.

  So the rocky draw of `spin.rs` is split, which is a change in
  mapgen3's module, announced to mapgen3:

  - **The chain** records only the obliquity leaf, with
    `spin::obliquity(archetype, seed, trace)`. It is the same draw from
    `seed.derive("spin")`, and an asked obliquity is an `Input` leaf as
    today.
  - **`draw_with`** passes that node to `spin::spin`, which records the
    break-up fraction and the period from the outcome's radius as
    today, and reuses the given obliquity node instead of recording a
    second one.
  - **Giants**, and a placement without a carried chain, draw their spin
    as today.

  No value changes. A test pins that the obliquity `spin::obliquity`
  gives is bit for bit the one `spin::spin` draws.
- **Class.** The chain records `planet.class`. The draw's
  `system.draw.class` stays: the CLI's `causes` and the tests read it.
  - For a planet with a carried chain, it becomes a node derived from
    the chain's class node alone.
  - Without a chain (the stand-in), it is recorded as today, from the
    mass, the axis and the flux, now the eccentric trial's.
  - The value is the class of the state.
  - The regression check `class_changes_between_draw_and_model_are_pinned`
    becomes an equality: every placement's draw class is its state's
    class.

### The slope probe

`slope` (`place.rs:~461`) reads only the radius of two circular probe
trials. It calls `classify` and drops the chains, never adopted: the
final radius, as engine 4 read it. Decided at the end-of-branch review
(2026-11-28): `group` would give a steam world's formed radius instead
of its steam envelope's, and He et al. 2019's σ_R is a scatter in
observed radius. It costs two chains per compact system.

## Effect on the worlds and the engine version

- **Climate, interior, air, life and class of every kept planet:**
  unchanged where the same tries are kept.
- **A spin period:** moves with the planet's final radius where that
  reads the eccentric orbit: on the references, giants, hot Jupiters and
  hot Neptunes by up to 2.1e-3 relative (rocky planets by about 1e-16);
  a steam world's envelope reads the eccentric flux too. The tier-2
  digests are repinned.
- **A seed whose circular chain failed but whose eccentric chain
  succeeds, or the reverse:** now keeps a different try. No reference
  hits it.
- **The trace layout:** changes. The chain's nodes now sit in the draw,
  and the duplicate spin nodes are gone.
- `ENGINE_VERSION` goes from 4 to 5 with the draw change, or one past
  whatever main holds at the rebase. mapgen3 leaves the bump to this branch.
- The branch changes what the engines produce, so the PR pastes
  `mise run test:heavy`.

## Constraints

- **Coordination with mapgen3:**
  - mapgen3's `system::generate` (branch `feat/system-generate`) merges
    first, and this branch rebases on it.
  - Before the rebase, do not touch `engine.rs`, `cli/src/report.rs` or
    `regression/src/lib.rs`.
  - After it:
    - `Reference.planets` becomes timelines plus an accessor (state,
      keyframe `CauseGraph`).
    - The node walks of `tests/planets.rs` read the keyframe's graph.
    - `Reference.trace` is only for the draw's ids.
  - The `classify` closure type is generalised by a blanket impl, so
    mapgen3's call sites compile unchanged. Switching them to
    `planet::Chain` is this branch's job, after the rebase.
- **No invented numbers:** the design adds no constant.
- **Tests:**
  - Tier 1 uses constructed trials and the draw's stand-in, and
    generates no system.
  - Tier 2 asserts on the shared references.
  - The equivalence of `model` with and without a carried chain is
    asserted in tier 1, on constructed placements, in `planet/`.

## Tests the plan must cover

- **`planet/`, tier 1:**
  - `group` agrees with the full chain's group and bulk on constructed
    trials (enveloped and surface, hot and not).
  - `model` with a carried chain gives the same state as `model` without
    one: values bit for bit. The frozen cause graphs have the same nodes
    (code, value, provenance, and sources named by their code and value);
    the ids may differ, since the two paths record in a different order
    (my call).
  - `spin::obliquity` equals the obliquity `spin::spin` draws, bit for
    bit (asked and drawn).
- **`draw/`, tier 1, with closures:**
  - A classifier that fails only when e > 0 spends the try instead of
    failing the draw, and an asked slot returns the error.
  - A group change between the two steps spends the try.
  - The Roche re-check reads the classified density.
  - `group` sees only circular trials, and `classify` the two circular
    slope probes of a compact system, then only eccentric ones.
- **`timeline`, tier 1:** adoption refuses a trace that grew.
- **Regression, tier 2:**
  - The draw class equals the state class, and cites the chain's class
    node alone.
  - Every placement carries its chain, and a surface planet has one
    obliquity node.
  - The digests are repinned.
  - The draw is pure, with `generate_with(…, planet::Chain)` against the
    references.

## Sequencing

My call. Part 1 is in `system` and `timeline` only, and can be built
before mapgen3's `system::generate` lands:

- the trait;
- `group`;
- the carried chain and its adoption;
- the reused `model`;
- the spin and the class nodes;
- the tier-1 tests.

Until the rebase, the CLI and the regression still pass closures. They
carry no chain, so the values are those the branch targets but with no
reuse (three chains per kept planet). The engine version goes to 5 in
part 1, with the commit that changes the draw.

Part 2 comes after the rebase on `system::generate`:

- switch `report.rs`, `generate_with` and the regression's
  `references()` to `planet::Chain` (its logging wraps `Chain`;
  `LoggedRead` stays `Copy`);
- the tier-2 checks;
- the measurements.

The PR is opened only after part 2.

## Measurements

The plan starts by measuring the share of `formed` in a rocky chain and
in a rejected try, before any code: `group` runs `formed` on every try,
and the full step runs it again on the kept one. If `formed` is a large
share of a rocky chain (more than about a fifth), the plan stops and the
gain is re-estimated with the user before going on. For an enveloped
planet, `group` is already the whole chain, as cheap as today.

`generation-profiler`, the same inputs and two binaries (main at the
rebase point, then the branch):

- the 40 seeds of the issue;
- the 8 references, per stage;
- tier 2's wall time under `mise run ci`.

The PR reports them against #771's table.

## Documentation

- `crates/system/README.md`: the `draw`, `placement` and `planet` rows
  (the two-step classifier, the carried chain).
- `docs/science/system-architectures.md:245`: the class node now
  derives from the chain's.
- `crates/cli/README.md:44`.
- The `planet` module's doc comments for `class_of`, `class_read` and
  `model`.

## Left to the builder

- The names of the trait, the chain type and the `Placement` field.
- How adoption is done (a `Trace` method, or swapping the trace for the
  scratch), as long as a grown trace is refused.
- Whether `Placement`'s `PartialEq` compares the carried chain or
  ignores it. The tests that compare placements decide.
- The order of the cheap checks in step 4, since none records anything.
