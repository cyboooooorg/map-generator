# Reuse the kept trial's planet chain (#771): implementation plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use
> superpowers:subagent-driven-development (recommended) or
> superpowers:executing-plans to implement this plan task-by-task. Steps
> use checkbox (`- [ ]`) syntax for tracking.

**Goal:** run the planet chain once per kept planet. The draw runs it on
the eccentric trial, and `model` reuses it. The cheap placement checks
run before the climate.

**Architecture:**

- A `Classify` trait gives the draw two steps:
  - `group`, the pre-climate read of a circular trial;
  - `classify`, the full chain on the eccentric trial, run on a scratch
    copy of the trace, returning the outcome and the kept chain.
- The kept try's scratch nodes are adopted into the real trace. The
  chain's values ride in a new `Placement` field to `model`, which then
  only builds the state.
- `TrialOutcome`, `ClassRead`, `class_of` and `class_read` do not change.
  A plain closure carries no chain, so the CI stays green at every task,
  with no early touch to `regression/src/lib.rs`.

**Tech stack:** Rust workspace (`timeline`, `system`, `cli`,
`regression`), cargo-nextest, `mise run ci`.

**Spec:** `docs/superpowers/specs/2026-11-27-planet-reuse-trial-design.md`.
Read it first: the order of a try, the anti-goals and the effect on the
worlds are there.

## Global constraints

- **One code path per value.** The chain stays the only computation of
  every planet value, with its cause nodes:
  - with a carried chain, one obliquity node and one class source per
    kept planet;
  - without one, `model` runs the same `chain` function, as at engine 4.
- **The climate of every planet stays engine 4's:** the chain on the
  eccentric trial with the placement's obliquity.
- **The draw's random streams** are consumed in the same order as today
  within a try. `group` and `classify` draw nothing from the slot's
  stream.
- **No new number.** Every constant this plan touches already exists,
  with its `Source:`/`Calibration:`/`Definition:` comment.
- **No system or world is generated outside tier 2 or tier 3.**
  - Tier-1 tests use constructed trials (`planet/chain_tests.rs`
    helpers), the draw's stand-in, closures and small structs.
  - Every test that needs `planet::Chain` inside a whole draw goes to
    tier 2 (Task 6).
- **Before the rebase on mapgen3's `system::generate`** (the checkpoint
  before Task 6), do not touch `crates/system/src/engine.rs`,
  `crates/cli/src/report.rs` or `crates/regression/src/lib.rs`.
- **`mise run ci` passes at the end of every task.**
- **Implementers run on sonnet**, except Tasks 3 and 5 (ownership of the
  trace, draw order), which run on opus. There is no per-task review:
  the end-of-branch agents review once (Task 7).

## Review focus

1. **A trace that grew between the scratch copy and the adoption** (a
   node recorded between `classify` and `Kept`). Adoption must refuse
   it, never renumber. Tests in Tasks 1 and 3.
2. **An asked archetype slot whose eccentric chain fails.** It must
   return the error, as a failing classifier does today, not spend the
   try. Test in Task 5.
3. **A steam world's spin.** Its period must keep reading the outcome's
   final radius, not the formed one. Test in Task 2, and checked by the
   repinned digests in Task 6.
4. **A giant whose eccentric density flips the Roche check.** The
   re-check must spend the try. Test in Task 5.
5. **A placement built by hand, or drawn with a plain closure, with no
   carried chain.** `model` must still run the chain. Test in Task 3.

---

### Task 0: Baseline and the `formed` gate

**Files:** none. This is a measurement only. The throwaway
`crates/regression/tests/measure_771.rs` is already removed.

- [ ] **Step 1:** dispatch `generation-profiler` on the worktree's
  `HEAD`, which is main 4685cd15 plus the docs, in a release build. It
  measures:
  - the 40 seeds of #771 (wall time);
  - the 8 references, per stage (draw and `model`);
  - the inclusive share of `bare::formed` against the whole chain in a
    rocky `class_of` call, and in a rejected try.

  It keeps the binary for Task 7's after run.
- [ ] **Step 2: gate.** If `formed` is more than about a fifth of a
  rocky chain, stop. Report the numbers to the user and re-estimate the
  gain with them before Task 1. Otherwise, write the numbers in a comment
  on #771 (`gh issue comment 771`) and go on.

### Task 1: `Trace::adopt`

**Files:**

- Modify: `crates/timeline/src/cause.rs` (`impl Trace`, near `len`).
- Modify: `crates/timeline/src/error.rs` (`ContractError`).
- Test: `crates/timeline/src/cause_tests.rs`.

**Interfaces:**

- Produces:
  - `pub fn adopt(&mut self, scratch: Trace) -> Result<(), ContractError>`.
    It replaces `self` with `scratch` when `self`'s nodes are a prefix of
    `scratch`'s (same length or longer, and equal node for node up to
    `self.len()`).
  - `ContractError::NotAPrefix { len: usize }` otherwise, where `len` is
    `self.len()`. Nothing changes on error.

- [ ] **Step 1: write the failing tests.**
  - `adopt_takes_the_nodes_a_scratch_copy_appended`: clone a trace with
    2 leaves, record 2 nodes on the clone, `adopt` it. The result has
    `len() == 4`, and `node(NodeId(3))` is the clone's.
  - `adopt_refuses_a_trace_that_grew`: clone a trace of 2 leaves, then
    record a different leaf on each. `adopt` returns
    `Err(NotAPrefix { len: 3 })`, and the original still has `len() == 3`
    with its own third node.
  - `adopt_refuses_a_foreign_trace`: two independent traces of 2
    different leaves each give `Err(NotAPrefix { len: 2 })`.
- [ ] **Step 2:** run `cargo nextest run -p timeline adopt`. Expect a
  compile failure (no `adopt`).
- [ ] **Step 3:** implement `adopt` and the variant. Give the variant
  its text wherever `ContractError` is matched exhaustively (grep
  `ContractError::` across `crates/`).
- [ ] **Step 4:** run `cargo nextest run -p timeline adopt`. Expect all
  3 to pass. Then run `mise run ci`.
- [ ] **Step 5:** commit
  `feat(timeline): adopt the nodes a scratch trace appended`.

### Task 2: Split the rocky obliquity out of `spin::spin`

mapgen3 owns `spin.rs`, was told, and confirmed nothing is in flight
there.

**Files:**

- Modify: `crates/system/src/spin.rs`.
- Modify: the callers of `spin::spin`:
  - `crates/system/src/draw/mod.rs:72`;
  - `crates/system/src/planet/chain.rs:110-125`;
  - `crates/system/src/planet/chain_tests.rs:65` (`placed`);
  - `crates/system/src/draw/tests.rs:725`.
- Test: `spin.rs`'s test module.

**Interfaces:**

- Produces:
  - `pub(crate) fn obliquity(archetype: Option<&ArchetypePlacement>,
    seed: Seed, trace: &mut Trace) -> Result<Traced<Degree>, SystemError>`:
    the rocky law's obliquity, drawn from `seed.derive("spin")`. It is
    the archetype's asked one as an `Input` leaf when given, otherwise
    the drawn one as a `Drawn` leaf. The code is `codes::OBLIQUITY`, as
    today.
  - `spin::spin(class, mass, radius, archetype, seed,
    obliquity: Option<Traced<Degree>>, trace)`:
    with `Some(node)` and a non-giant class, it records the break-up
    fraction and the period as today and returns `node` as the obliquity
    without recording one. A `debug_assert` checks that the node's value
    equals the drawn or asked value. With `None`, or for a giant, it
    behaves as today.
- The rocky vector draw is factored into one private function that both
  `obliquity` and `spin` call. It is one code path: the vector, its
  rate and its angle.

- [ ] **Step 1: write the failing tests.**
  - `obliquity_is_the_one_spin_draws`: for 20 seeds, with no archetype
    and with an asked obliquity of 23.44°,
    `*obliquity(..).value() == *spin(Rocky, .., None, ..).obliquity.value()`,
    bit for bit.
  - `spin_reuses_a_given_obliquity_node`: `spin(Rocky, .., Some(node), ..)`
    returns `obliquity.node() == node.node()`, records exactly 2 nodes
    (fraction and period), and its period equals, bit for bit, the
    period of `spin(.., None, ..)` on another trace.
  - `a_given_obliquity_keeps_the_period_of_the_radius_given`: with
    `Some(node)`, the same seed with radius 1.0 and 1.3 gives different
    periods. This covers the steam world: the period reads the radius
    passed, not the chain's.
- [ ] **Step 2:** run `cargo nextest run -p system spin`. Expect a
  compile failure.
- [ ] **Step 3:** implement. The existing callers pass `None`, except the
  chain's `Spun::Trial` branch, which now calls `spin::obliquity(...)`
  in place of `spin::spin(...).obliquity`.
- [ ] **Step 4:** run `mise run ci`. Everything passes, the tier-2
  digests included: no value moved.
- [ ] **Step 5:** commit
  `refactor(system): draw the rocky obliquity on its own`.

### Task 3: The kept chain, and `model` reusing it (opus)

**Files:**

- Modify: `crates/system/src/planet/mod.rs` (`KeptChain`,
  `classified`, `class_read` built on it, `model`).
- Modify: `crates/system/src/planet/chain.rs` (`Chained` reachable
  through `KeptChain`).
- Modify: `crates/system/src/placement.rs` (`Placement.chain`).
- Modify: `crates/system/src/draw/mod.rs:80` and
  `planet/chain_tests.rs::placed`: add `chain: None` to the `Placement`
  literals.
- Test: `crates/system/src/planet/chain_tests.rs`.

**Interfaces:**

- Consumes: `Trace::adopt` (Task 1).
- Produces:
  - `pub struct KeptChain` in `planet`, re-exported at the crate root.
    Its fields are private: an `Arc` of the `Chained`, and the scratch
    `Trace` until it is adopted. It derives `Clone, Debug, PartialEq`.
    - `pub(crate) fn adopt_into(&mut self, trace: &mut Trace) -> Result<(), SystemError>`
      takes the scratch and calls `trace.adopt(scratch)`. A second call,
      or a grown trace, is `SystemError::Contract(NotAPrefix)`.
    - `pub(crate) fn obliquity(&self) -> Option<Traced<Degree>>` is the
      chain's rotation obliquity, `None` without a surface.
    - `pub(crate) fn class(&self) -> Traced<PlanetClass>` is the
      chain's class node.
  - `pub struct Classified { pub outcome: TrialOutcome,
    pub chain: Option<KeptChain> }`
    in `placement.rs`.
  - `pub(crate) fn classified(trial: &Trial, trace: &Trace)
    -> Result<Classified, SystemError>`
    in `planet`. It runs the chain on `trace.clone()` and keeps the
    scratch. `class_read` becomes `classified` with the chain dropped,
    plus the obliquity. Its signature and result are unchanged, and so
    are `class_of`'s.
  - `Placement` gets `pub chain: Option<KeptChain>`.
  - `model(&Placement, &mut Trace)` keeps its signature:
    - With an adopted chain, it runs
      `state_of(placement, (*chained).clone(), trace)`, then `validate`.
    - With a chain not adopted yet, it returns
      `SystemError::Contract(ContractError::NotAPrefix { .. })`.
    - With `None`, it runs the chain as today.

- [ ] **Step 1: write the failing tests** (`chain_tests.rs`, on the
  existing temperate and runaway constructed trials).
  - `model_reuses_an_adopted_chain`: build two placements of the same
    trial.
    - Path A: on `trace_a`, call `classified`, then
      `chain.adopt_into(&mut trace_a)`. Build the placement with the
      chain and a spin from `spin::spin(.., chain.obliquity(), ..)`,
      then run `model`.
    - Path B: on `trace_b`, `placed(...)` with `chain: None`, then
      `model`.

    The states' values are equal. Compare the states' JSON with every
    node id zeroed: write a small helper that walks `TracedFields`. The
    frozen graphs (`trace.freeze(&mut state)`) have the same multiset of
    `(code, value, provenance)`.
  - `model_refuses_a_chain_never_adopted`: a placement whose chain still
    holds its scratch makes `model` return `Err(SystemError::Contract(_))`.
  - `adopting_twice_is_refused`: a second `adopt_into` returns
    `Err(SystemError::Contract(_))`, and leaves the trace as it was.
  - `class_read_is_unchanged`: `class_read(trial, &trace)` equals the
    outcome of `classified` and the obliquity of its chain. That is
    Review focus 5's other half: `class_of`'s callers see no change.
- [ ] **Step 2:** run `cargo nextest run -p system model_ adopt class_read`.
  Expect a compile failure.
- [ ] **Step 3:** implement.
- [ ] **Step 4:** run `mise run ci`. Every existing test passes
  unchanged.
- [ ] **Step 5:** commit
  `feat(planet): carry a kept chain to model`.

### Task 4: The `Classify` trait and the `group` step

**Files:**

- Modify: `crates/system/src/placement.rs` (the trait, next to
  `Classified`).
- Modify: `crates/system/src/lib.rs:27` (export `Classify`,
  `Classified`, `KeptChain`).
- Modify: `crates/system/src/planet/mod.rs` (`group_of`, `Chain`).
- Modify: `crates/system/src/planet/chain.rs` (the shared path up to
  `formed`).
- Modify: `crates/system/src/draw/place.rs` (`same_group`).
- Test: `crates/system/src/planet/chain_tests.rs`, and
  `draw/tests.rs` for `same_group`.

**Interfaces:**

- Consumes: `Classified` and `classified` (Task 3).
- Produces:
  - `pub trait Classify` with two methods:
    - `fn group(&self, trial: &Trial, trace: &Trace) -> Result<TrialOutcome, SystemError>`;
    - `fn classify(&self, trial: &Trial, trace: &Trace) -> Result<Classified, SystemError>`.
  - A blanket
    `impl<F: Fn(&Trial, &Trace) -> Result<TrialOutcome, SystemError>>
    Classify for F`:
    - `group` calls the closure;
    - `classify` calls it and returns `Classified { outcome, chain: None }`.
  - `pub fn group_of(trial: &Trial, trace: &Trace) -> Result<TrialOutcome, SystemError>`
    in `planet`. On a scratch copy, it runs the composition draw and
    `formed`:
    - `Ground::Enveloped` gives the class of
      `classify(trial, &enveloped(bare), …)`;
    - `Ground::Formed` gives `PlanetClass::Rocky`;
    - the radius and density are the ground body's bulk.
  - `pub struct Chain;` in `planet`, implementing `Classify` with
    `group` as `group_of` and `classify` as `classified`.
  - `pub(crate) fn same_group(a: PlanetClass, b: PlanetClass) -> bool`
    in `draw/place.rs`. It compares the three groups of
    `families/laws.rs:386`: `HotJupiter`, `GasGiant | IceGiant`, and the
    rest.

- [ ] **Step 1: write the failing tests.**
  - `group_of_agrees_with_class_of_on_the_group_and_bulk` (in
    `chain_tests.rs`, with the existing `trial(...)` helper). Use four
    trials:
    - a hot giant: 300 M⊕ at 0.05 au;
    - a cold giant: 300 M⊕ at 5 au;
    - a mini-Neptune: 8 M⊕ at 1 au;
    - a temperate rocky planet: 1 M⊕ at 1 au, not a steam world.

    For each, `same_group(group_of.class, class_of.class)` holds, and
    the radius and density are equal bit for bit. For the three
    enveloped trials, the class is equal too.
  - `group_of_leaves_the_trace_as_it_was`: `trace.len()` is unchanged.
  - `same_group_follows_the_eccentricity_law`:
    - `same_group(GasGiant, IceGiant)` holds;
    - `!same_group(HotJupiter, GasGiant)`;
    - `same_group(Rocky, RunawayGreenhouse)` and
      `same_group(Rocky, HotNeptune)` hold;
    - `!same_group(Rocky, GasGiant)`.
- [ ] **Step 2:** run `cargo nextest run -p system group`. Expect a
  compile failure.
- [ ] **Step 3:** implement. `group_of` reuses `chain.rs`'s path up to
  `formed`; do not copy it. Expose
  `pub(super) fn ground(trial: &Trial, trace: &mut Trace)
  -> Result<(Drawn, Ground), SystemError>`
  from `chain.rs`, which `chain` and `group_of` both call.
- [ ] **Step 4:** run `mise run ci`.
- [ ] **Step 5:** commit
  `feat(planet): read a trial's group before its climate`.

### Task 5: The draw classifies the eccentric trial (opus)

**Files:**

- Modify: `crates/system/src/draw/place.rs`:
  - `Placer` and `place`, whose bound becomes `C: Classify`;
  - `attempt` (`:299-411`);
  - `slope` (`:461`);
  - `Try::Kept`;
  - `Placed`, in `families/mod.rs:152`, which gets
    `chain: Option<KeptChain>`.
- Modify: `crates/system/src/draw/mod.rs`:
  - `draw_with` and `draw_system`, now `classify: impl Classify`;
  - the placement's spin, given `chain.obliquity()` when there is a
    chain;
  - `Placement.chain` taken from `Placed`.
- Modify: `crates/system/src/lib.rs:40`, `ENGINE_VERSION` from 4 to 5.
  The draw's output changes in this commit.
- Modify: `crates/system/README.md`, the `draw`, `placement`, `planet`
  and `stand_in` rows.
- Modify: `docs/science/system-architectures.md:245` (the class node).
- Modify: `crates/cli/README.md:44`.
- Modify: `crates/regression/tests/planets.rs`, the pinned digests, only
  if they move (see Step 4).
- Test: `crates/system/src/draw/tests.rs`.

**Interfaces:**

- Consumes:
  - `Classify`, `Classified` and `same_group` (Task 4);
  - `KeptChain::adopt_into`, `KeptChain::obliquity` and
    `KeptChain::class` (Task 3);
  - `spin::spin(.., Some(obliquity), ..)` (Task 2).
- Produces: `draw_with(inputs: &Inputs, trace: &mut Trace,
  classify: impl Classify) -> Result<Drawn, SystemError>`.
  Every existing call site compiles unchanged through the blanket impl.

`attempt`, in this order. `spaced` reads the eccentric orbit
(`Rules::holds` takes `e`), so the eccentric trial is built before the
checks, as today:

1. Build the circular trial.
2. `group`. On an error, an asked slot returns it and a drawn slot is
   `Spent`.
3. Draw e from `group.class` (or from the archetype's range), and the
   perihelion longitude, as today.
4. `clear_of_the_star` with the group outcome. Record the e and
   perihelion leaves, then build the eccentric sources and trial, as
   today.
5. `spaced` and `cleared` with `group.class`. A failure is `Spent`.
6. `classify(&trial, trace)`. Error handling as in step 2.
7. If `!same_group(group.class, classified.outcome.class)`, the try is
   `Spent`.
8. `clear_of_the_star`, `spaced` and `cleared` again, with
   `classified.outcome`. A failure is `Spent`.
9. If there is a chain, `chain.adopt_into(trace)?`. Record
   `system.draw.class`:
   - with a chain, from `[chain.class().node()]`;
   - without one, from today's mass, axis and flux nodes, now the
     eccentric trial's.

   Then return `Kept(trial, classified)`.

Steps 6–8 record nothing in `trace`.

`slope` calls `group`.

- [ ] **Step 1: write the failing tests** (`draw/tests.rs`). Build the
  closures and small structs on `stand_in::classify`.
  - `an_eccentric_failure_spends_the_try`: a classifier whose `classify`
    returns `Err(SystemError::Planet(..))` for every trial with
    `e > 0.0`. On the file's free-seed inputs, `draw_with` returns `Ok`.
    No placement has `e > 0`: drawn eccentricities are never exactly 0,
    so the drawn slots are empty.
  - `an_asked_slot_returns_an_eccentric_failure`: the same classifier on
    an `earth-like` request gives `draw_with(..).unwrap_err()`. That is
    Review focus 2.
  - `a_group_change_spends_the_try`: a struct whose `group` returns the
    stand-in's outcome and whose `classify` turns every `Rocky` into
    `GasGiant`. No placement has a mass below 2 M⊕ (the stand-in's
    `Rocky` step), since every such try is spent.
  - `the_roche_recheck_reads_the_classified_density`: a struct whose
    `classify` returns a density of 1 kg/m³. That puts the Roche floor
    beyond any proposed axis, which is checked through
    `orbit::roche_period` in the test. The draw has no placement. That
    is Review focus 4.
  - `the_steps_see_the_right_orbits`: a struct that logs the
    eccentricity of every trial passed to `group` and to `classify`.
    Every `group` trial, the slope probes included, has `e == 0`. Every
    `classify` trial has `e > 0`. Run it on a compact-family seed of the
    file, so the slope runs.
  - `a_chainless_classifier_keeps_the_draw_class_causes`: with the
    stand-in, each `system.draw.class` node cites the placement's mass,
    axis and flux nodes, the flux being the placement's (eccentric) one.
- [ ] **Step 2:** run `cargo nextest run -p system draw`. Expect the new
  tests to fail.
- [ ] **Step 3:** implement, and bump `ENGINE_VERSION` to 5.
- [ ] **Step 4:** run `mise run ci`.
  - Expect only the tier-2 pinned digests to fail, if they fail at all.
    The CLI and the regression still pass closures, so their planets
    carry no chain: the values follow engine 4's paths, except the
    giants' spin radius (now the eccentric outcome's) and a try whose
    chain fails on one orbit only.
  - If a digest of a system without a giant moves, stop and find out
    why before repinning: the spec says the climate does not change.
  - Repin, with a comment citing #771 above the pinned digests.
- [ ] **Step 5:** update the README rows and the two doc lines, then run
  `mise run ci` again.
- [ ] **Step 6:** commit
  `feat(system)!: classify the eccentric trial in the draw`, with
  `BREAKING CHANGE: engine version 5; the draw classifies the eccentric
  trial` and `Refs: #771`.

### Checkpoint: wait for `system::generate`

Do not start Task 6 until mapgen3's `feat/system-generate` is merged into
main. mapgen3 sends the PR number. Ask the user; do not poll.

Then:

1. `git fetch origin && git rebase origin/main`, resolving on this
   branch. If main's `ENGINE_VERSION` moved, this branch's is one past
   it.
2. Re-read `generate_with`'s signature, and `regression/src/lib.rs` and
   `tests/planets.rs` as they landed. `Reference.planets` becomes
   timelines plus an accessor (state, keyframe `CauseGraph`), and node
   walks read the keyframe graph.
3. Run `mise run ci`.

### Task 6: Switch the callers to `planet::Chain`, and tier 2

**Files:**

- Modify: `crates/cli/src/report.rs`:
  `draw_with(inputs, &mut trace, planet::Chain)`.
- Modify: `crates/system/src/engine.rs`: the `classify` parameter of
  `generate_with` becomes `impl Classify` (mapgen3 agreed), and its
  callers pass `planet::Chain`.
- Modify: `crates/regression/src/lib.rs`:
  - the logging closure becomes a struct implementing `Classify`;
  - its `group` is `group_of`, unlogged;
  - its `classify` calls `planet::Chain.classify`, logs a `LoggedRead`
    built from the plain outcome and `chain.obliquity()`, and returns
    the `Classified` with its chain;
  - `LoggedRead` and `ClassRead` stay `Copy`.
- Modify: `crates/regression/tests/planets.rs`:
  - `class_changes_between_draw_and_model_are_pinned` becomes
    `the_draw_class_is_the_state_class`, an equality for every
    placement;
  - `the_draw_is_pure_within_a_run` passes `planet::Chain` to
    `generate_with`;
  - `golden_digests` is repinned if it moves;
  - new checks (one `the_reference_planets` test runs them in turn, as
    today):
    - `every_reference_placement_carries_its_chain`: every placement
      has `chain.is_some()`;
    - `the_draw_class_cites_the_chain_class`: each placement's
      `system.draw.class` node has exactly one source, a `planet.class`
      node of the same value. Walk `Reference.trace`, which holds the
      draw's nodes.
    - `one_obliquity_node_per_surface_planet`: for every planet with a
      surface, the trace holds exactly one `codes::OBLIQUITY` node for
      its trial seed's spin. Equivalently, the placement's
      `spin.obliquity` node is `chain.obliquity()`'s.

- [ ] **Step 1:** make the code changes above. Run
  `cargo nextest run -p regression`.
  - Expect the new checks to pass.
  - The digests should not move: the values are those of Task 5. Only
    the trace layout changes.
  - If a digest moves, stop and find out why.
- [ ] **Step 2:** run `mise run ci`, tiers 1 and 2 within their
  budgets. The tier-2 time should drop. Note it for Task 7.
- [ ] **Step 3:** commit
  `feat(system): classify with the planet chain in every caller`, with
  `Closes: #771`.

### Task 7: Measure, heavy tier, end of branch

- [ ] **Step 1:** dispatch `generation-profiler` on the same inputs as
  Task 0, with Task 0's binary and this branch's. Report the 40 seeds,
  the 8 references per stage, and tier 2's wall time, against #771's
  table.
- [ ] **Step 2:** run `mise run test:heavy`, and keep the oracle report
  and the censuses for the PR text.
- [ ] **Step 3:** run the end-of-branch agents of CLAUDE.md, in
  parallel, each given the branch, the spec and this plan:
  - `branch-reviewer`;
  - `test-reviewer`;
  - `science-coherence-checker`, since `docs/science` is touched;
  - then `issue-auditor` with their reports and the draft PR text.
- [ ] **Step 4:** fix the findings, then run `mise run ci` again. File
  the missing issues (`issue-writer`). Open the PR with `pr-shepherd`.
  The PR text holds:
  - the measurements;
  - the heavy output;
  - the effect on the worlds;
  - `Closes #771`.
