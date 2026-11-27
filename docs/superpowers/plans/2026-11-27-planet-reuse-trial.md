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
  - `classify`, the full chain on the eccentric trial, on a scratch
    copy of the trace.
- The kept try's scratch nodes are adopted into the real trace. The
  chain's values ride in a new `Placement` field to `model`, which then
  only builds the state.

**Tech stack:** Rust workspace (`timeline`, `system`, `cli`,
`regression`), cargo-nextest, `mise run ci`.

**Spec:** `docs/superpowers/specs/2026-11-27-planet-reuse-trial-design.md`.
Read it first: the order of a try, the anti-goals and the effect on the
worlds are there.

## Global constraints

- **One code path per value.** The chain stays the only computation of
  every planet value, with its cause nodes. Each value has one node: one
  obliquity node, and one class node per kept planet.
- **The climate of every planet stays engine 4's:** the chain on the
  eccentric trial with the placement's obliquity.
- **The draw's random streams** are consumed in the same order as
  today. `group` and `classify` draw nothing from the slot's stream.
- **No new number.** Every constant this plan touches already exists,
  with its `Source:`/`Calibration:`/`Definition:` comment.
- **No system or world is generated outside tier 2 or tier 3.** Tier-1
  tests use constructed trials (`planet/chain_tests.rs` helpers) and the
  draw's stand-in or closures.
- **Before the rebase on mapgen3's `system::generate`** (Task 6), do not
  touch `crates/system/src/engine.rs`, `crates/cli/src/report.rs` or
  `crates/regression/src/lib.rs`.
- **`ENGINE_VERSION`** goes from 4 to one past main's at the rebase, in
  Task 6.
- **Implementers run on sonnet**, except Tasks 4 and 5 (ownership of the
  trace, draw order), which run on opus. `mise run ci` runs at the end of
  each task. There is no per-task review: the end-of-branch agents
  review once (Task 7).

## Review focus

1. **A trace that grew between the scratch copy and the adoption** (a
   node recorded in steps 7–8 of a try). Adoption must refuse it, never
   renumber. Test in Task 1 and Task 5.
2. **An asked archetype slot whose eccentric chain fails.** It must
   return the error, as a failing `classify` does today, not spend the
   try. Test in Task 5.
3. **A steam world's spin.** Its period must keep reading the outcome's
   final radius, not the formed one. Test in Task 2, and checked by the
   repinned digests in Task 6 (only giants' periods may move).
4. **A giant whose eccentric density flips the Roche check.** The
   re-check (step 8) must spend the try. Test in Task 5.
5. **A placement built by hand, with no carried chain** (tests,
   `chain_tests::placed`). `model` must still run the chain. Test in
   Task 4.

---

### Task 0: Baseline and the `formed` gate

**Files:** none. This is a measurement only.

- [ ] **Step 1:** dispatch `generation-profiler` on the worktree's
  `HEAD`, which is main 4685cd15 plus the spec, in a release build. It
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
  - `adopt_refuses_a_trace_that_grew`: clone, then record 1 leaf on the
    original and 1 on the clone. `adopt` returns
    `Err(NotAPrefix { len: 3 })`, and the original still has `len() == 3`.
  - `adopt_refuses_a_foreign_trace`: two independent traces of equal
    length with different leaves give `Err(NotAPrefix { .. })`.
- [ ] **Step 2:** run `cargo nextest run -p timeline adopt`. Expect a
  compile failure (no `adopt`).
- [ ] **Step 3:** implement `adopt` and the variant. Give the variant
  its message wherever `ContractError` is matched exhaustively (grep
  `ContractError::` in `crates/adapters`).
- [ ] **Step 4:** run `cargo nextest run -p timeline adopt`. Expect all
  3 to pass. Then run `mise run ci`.
- [ ] **Step 5:** commit
  `feat(timeline): adopt the nodes a scratch trace appended`.

### Task 2: Split the rocky obliquity out of `spin::spin`

Tell mapgen3 before starting: `spin.rs` is their module. The change is
crate-internal: `spin` gains one parameter, and `obliquity` is new.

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
  - `pub(crate) fn obliquity(archetype: Option<&ArchetypePlacement>, seed: Seed, trace: &mut Trace) -> Result<Traced<Degree>, SystemError>`:
    the rocky law's obliquity, drawn from `seed.derive("spin")`. It is
    the archetype's asked one as an `Input` leaf when given, otherwise
    the drawn one as a `Drawn` leaf. The code is `codes::OBLIQUITY`, as
    today.
  - `spin::spin(class, mass, radius, archetype, seed, obliquity: Option<Traced<Degree>>, trace)`:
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
    (fraction and period), and its period equals the period of
    `spin(.., None, ..)` on another trace.
  - `a_given_obliquity_keeps_the_period_of_the_radius_given`: the same
    seed with radius 1.0 and 1.3 gives different periods with
    `Some(node)`. This covers the steam world: the period reads the
    radius passed, not the chain's.
- [ ] **Step 2:** run `cargo nextest run -p system spin`. Expect a
  compile failure.
- [ ] **Step 3:** implement. The existing callers pass `None`, except the
  chain's `Spun::Trial` branch, which now calls `spin::obliquity(...)`
  in place of `spin::spin(...).obliquity`.
- [ ] **Step 4:** run `cargo nextest run -p system`. Everything passes,
  including `planet` and `draw` unchanged: no value moved. Then run
  `mise run ci`.
- [ ] **Step 5:** commit
  `refactor(system): draw the rocky obliquity on its own`.

### Task 3: The `Classify` trait and the `group` step

**Files:**

- Modify: `crates/system/src/placement.rs` (the trait, next to
  `TrialOutcome`).
- Modify: `crates/system/src/lib.rs:27` (export `Classify`).
- Modify: `crates/system/src/planet/mod.rs` (add `group_of` and
  `Chain`).
- Test: `crates/system/src/planet/chain_tests.rs`.

**Interfaces:**

- Produces:
  - `pub trait Classify` with two methods:
    - `fn group(&self, trial: &Trial, trace: &Trace) -> Result<TrialOutcome, SystemError>`;
    - `fn classify(&self, trial: &Trial, trace: &Trace) -> Result<TrialOutcome, SystemError>`.
  - A blanket
    `impl<F: Fn(&Trial, &Trace) -> Result<TrialOutcome, SystemError>> Classify for F`,
    where both methods call `self(trial, trace)`.
  - `pub fn group_of(trial: &Trial, trace: &Trace) -> Result<TrialOutcome, SystemError>`
    in `planet`. On a scratch copy, it runs the composition draw and
    `formed`:
    - `Ground::Enveloped` gives `classify(trial, &enveloped(bare), …)`'s
      class;
    - `Ground::Formed` gives `PlanetClass::Rocky`;
    - the radius and density are the ground body's bulk.
  - `pub struct Chain;` in `planet`, implementing `Classify` with
    `group` as `group_of` and `classify` as `class_of`.
- Group equality, used by Task 5:
  `pub(crate) fn same_group(a: PlanetClass, b: PlanetClass) -> bool`
  in `draw/place.rs`. It compares the three groups of
  `families/laws.rs:386`: `HotJupiter`, `GasGiant | IceGiant`, and the
  rest.

- [ ] **Step 1: write the failing tests** (`chain_tests.rs`, constructed
  trials with the existing `trial(...)` helper).
  - `group_of_agrees_with_class_of_on_the_group_and_bulk`. Use four
    trials:
    - a hot giant: 300 M⊕ at 0.05 au;
    - a cold giant: 300 M⊕ at 5 au;
    - a mini-Neptune: 8 M⊕ at 1 au;
    - a rocky planet: 1 M⊕ at 1 au.

    For each, `same_group(group_of.class, class_of.class)` holds. For an
    enveloped trial, `group_of` gives exactly the class, radius and
    density of `class_of`. For a rocky trial it gives `Rocky`, and the
    radius and density of `class_of` unless the class is `SteamWorld`.
  - `group_of_leaves_the_trace_as_it_was`: `trace.len()` is unchanged.
  - `a_closure_classifies_both_steps`: the stand-in passed as `&impl Classify`
    gives the same outcome from `group` and `classify`.
- [ ] **Step 2:** run `cargo nextest run -p system group_of`. Expect a
  compile failure.
- [ ] **Step 3:** implement. `group_of` reuses `chain.rs`'s path up to
  `formed`; do not copy it. Expose a `pub(super) fn ground(trial, trace) -> Result<Ground, SystemError>`
  from `chain.rs` that both `chain` and `group_of` call.
- [ ] **Step 4:** run `cargo nextest run -p system`. Expect a pass, then
  run `mise run ci`.
- [ ] **Step 5:** commit
  `feat(planet): read a trial's group before its climate`.

### Task 4: Carry the kept chain and reuse it in `model` (opus)

**Files:**

- Modify: `crates/system/src/placement.rs` (`TrialOutcome`, `Placement`,
  `ClassRead`).
- Modify: `crates/system/src/planet/mod.rs` (`class_read`, `model`, a
  new `KeptChain`).
- Modify: `crates/system/src/planet/chain.rs` (`Chained` reachable
  through `KeptChain`).
- Modify: `crates/system/src/stand_in.rs`,
  `crates/system/src/draw/tests.rs:550` and
  `crates/system/src/draw/mod.rs:80`: add `chain: None` to the
  `TrialOutcome` and `Placement` literals.
- Test: `crates/system/src/planet/chain_tests.rs`.

**Interfaces:**

- Produces:
  - `pub struct KeptChain` in `planet`. Its fields are private: an
    `Arc` holding the `Chained` and, until adoption, the scratch
    `Trace`. It derives `Clone, Debug, PartialEq`.
    - `pub(crate) fn take_scratch(&mut self) -> Option<Trace>` hands
      the scratch to the draw for `Trace::adopt`.
    - `pub(crate) fn obliquity(&self) -> Option<Traced<Degree>>` is the
      chain's rotation obliquity, `None` without a surface.
  - `TrialOutcome` gets `pub chain: Option<KeptChain>`. It and
    `ClassRead` lose `Copy` and keep `Clone, Debug, PartialEq`.
  - `Placement` gets `pub chain: Option<KeptChain>`.
  - `class_read`, and through it `class_of`, return
    `outcome.chain = Some(KeptChain { chained, scratch })`. The scratch
    is the trace copy the chain ran on.
  - `model(&Placement, &mut Trace)` keeps its signature:
    - With a `chain` whose scratch was taken (adopted), it runs
      `state_of(placement, chained.clone(), trace)` and `validate`.
    - With a `chain` whose scratch is still there, it returns
      `SystemError::Contract(ContractError::NotAPrefix { .. })`: the
      nodes were never adopted.
    - With `None`, it runs the chain as today.

- [ ] **Step 1: write the failing tests** (`chain_tests.rs`).
  - `model_reuses_an_adopted_chain`: on a temperate rocky trial and a
    runaway trial, build two placements of the same trial.
    - Path A: `class_of` on `trace.clone()`, take the scratch,
      `trace_a.adopt(scratch)`, then a placement with the chain and a
      spin from `spin::spin(.., chain.obliquity(), ..)`, then `model`.
    - Path B: `placed(...)` with `chain: None`, then `model`.

    The states are equal after zeroing node ids. Compare their JSON with
    the node ids stripped, or compare field values. The frozen graphs of
    the two have the same multiset of `(code, value, provenance)` nodes.
  - `model_refuses_a_chain_never_adopted`: a placement whose chain still
    holds its scratch makes `model` return `Err(SystemError::Contract(_))`.
  - `model_without_a_chain_runs_it`: the existing chain tests keep
    passing. That is Review focus 5.
- [ ] **Step 2:** run `cargo nextest run -p system model_`. Expect a
  compile failure.
- [ ] **Step 3:** implement.
- [ ] **Step 4:** run `cargo nextest run -p system`. Expect a pass. The
  regression crate does not compile yet if `LoggedRead` derives `Copy`.
  Do not touch `regression/src/lib.rs`: run `mise run ci` excluding
  `regression` (`cargo nextest run --workspace --exclude regression`),
  and note in the commit body that `LoggedRead` loses `Copy` in Task 6.
- [ ] **Step 5:** commit
  `feat(planet): carry the kept chain to model`.

### Task 5: The draw classifies the eccentric trial (opus)

**Files:**

- Modify: `crates/system/src/draw/place.rs`:
  - `Placer`, `place`, `attempt` (`:299-411`);
  - `slope` (`:461`);
  - `same_group`.
- Modify: `crates/system/src/draw/mod.rs`:
  - `draw_with` and `draw_system`, whose bound becomes
    `classify: impl Classify`;
  - the placement's spin, given `chain.obliquity()`;
  - `Placement.chain`.
- Modify: `crates/system/README.md`, the `draw`, `placement`, `planet`
  and `stand_in` rows.
- Modify: `docs/science/system-architectures.md:245` (the class node).
- Modify: `crates/cli/README.md:44`.
- Test: `crates/system/src/draw/tests.rs`.

**Interfaces:**

- Consumes:
  - `Classify` and `same_group` (Task 3);
  - `KeptChain::take_scratch` and `KeptChain::obliquity` (Task 4);
  - `Trace::adopt` (Task 1);
  - `spin::spin(.., Some(obliquity), ..)` (Task 2).
- Produces: `draw_with(inputs: &Inputs, trace: &mut Trace, classify: impl Classify) -> Result<Drawn, SystemError>`.
  Every existing call site compiles unchanged through the blanket impl.

`attempt`, in this order:

1. Build the circular trial.
2. `group`. On an error, an asked slot returns it and a drawn slot is
   `Spent`.
3. Draw e from `group.class`, and the perihelion longitude. Record
   their leaves.
4. `clear_of_the_star`, `spaced` and `cleared` with the group outcome.
5. The eccentric sources and trial.
6. `classify(&trial, trace)`. Error handling as in step 2.
7. If `!same_group(group.class, outcome.class)`, the try is `Spent`.
8. The three checks again with `outcome`.
9. Take the scratch, `trace.adopt(scratch)?`, record
   `system.draw.class`, then `Kept`.

The class node's causes:

- with a carried chain, `[chain class node]`. Add
  `KeptChain::class(&self) -> Traced<PlanetClass>` in Task 4's file if
  it is missing.
- without one, today's mass, axis and flux nodes, now from the eccentric
  trial.

`slope` calls `group`.

- [ ] **Step 1: write the failing tests** (`draw/tests.rs`, with
  closures wrapping `stand_in::classify`).
  - `an_eccentric_failure_spends_the_try`: a classifier that returns
    `Err(SystemError::Planet(..))` when
    `trial.orbit.eccentricity.value().get() > 0.0` must leave the draw
    `Ok`. Every placement then has e = 0, or the slot is empty. Use the
    free-seed inputs already in the file.
  - `an_asked_slot_returns_an_eccentric_failure`: the same classifier on
    an `earth-like` request gives `draw_with(..).unwrap_err()`. That is
    Review focus 2.
  - `a_group_change_spends_the_try`: a classifier whose `group` says
    `Rocky` and whose `classify` says `GasGiant`, for one mass. Build it
    as a small struct implementing `Classify`. No placement has that
    mass with class `GasGiant`.
  - `the_roche_recheck_reads_the_eccentric_density`: `group` gives a
    density of 5500 and `classify` a density that puts the Roche floor
    above the periapsis. Every such try is spent. That is Review
    focus 4.
  - `the_slope_reads_only_group`: a struct classifier that counts its
    `classify` calls. For a compact system, the count equals the number
    of tries that passed the checks, never the probe trials.
  - `the_draw_class_is_the_chain_class`: on one constructed system with
    `planet::Chain`, the `system.draw.class` node of each placement has
    exactly one source, the chain's `planet.class` node, with the same
    value.

    This test runs the real chain. If it takes more than a few seconds
    in debug, move it to tier 2 in Task 6 instead (no generated system in
    tier 1).
  - `one_obliquity_node_per_surface_planet`: with `planet::Chain`, the
    placement's `spin.obliquity` node is the chain's
    (`chain.obliquity().node()`).
- [ ] **Step 2:** run `cargo nextest run -p system draw`. Expect the new
  tests to fail.
- [ ] **Step 3:** implement. Steps 7–8 record nothing. A `debug_assert`
  before `adopt` checks that the trace length is still the scratch's
  base.
- [ ] **Step 4:** run `cargo nextest run --workspace --exclude regression`.
  Expect a pass. Update the README rows and the two doc lines. Then run
  `mise run ci`, excluding `regression` as in Task 4.
- [ ] **Step 5:** commit
  `feat(system)!: classify the eccentric trial in the draw`, with the
  footer `Refs: #771`.

### Checkpoint: wait for `system::generate`

Do not start Task 6 until mapgen3's `feat/system-generate` is merged into
main. Ask the user; do not poll.

Then:

1. `git fetch origin && git rebase origin/main`, resolving on this
   branch.
2. Re-read `generate_with`'s signature and `regression/src/lib.rs` as
   they landed.

### Task 6: Switch the callers, then tier 2 and the engine version

**Files:**

- Modify: `crates/cli/src/report.rs` (`draw_with(inputs, &mut trace, planet::Chain)`).
- Modify: `crates/system/src/engine.rs` (`generate_with`'s callers pass
  `planet::Chain`). Its bound becomes `impl Classify` if it names
  `Fn(&Trial, &Trace)`.
- Modify: `crates/regression/src/lib.rs`:
  - `LoggedRead` keeps only the plain values it logs (class, radius,
    density, obliquity) and stays `Copy`; the logging classifier returns
    the outcome itself, with its chain, rather than a copy (mapgen3's
    note: the closure pushes `read` and then returns `read.outcome`);
  - the logging classifier becomes a struct implementing `Classify`,
    whose `group` is `group_of` and whose `classify` logs
    `class_read`.
- Modify: `crates/regression/tests/planets.rs`:
  - `class_changes_between_draw_and_model_are_pinned` becomes
    `the_draw_class_is_the_state_class`, an equality for every
    placement;
  - `the_draw_is_pure_within_a_run` passes `planet::Chain`;
  - `golden_digests` is repinned.
- Modify: `crates/system/src/lib.rs:40`, `ENGINE_VERSION` one past
  main's.
- Delete: `crates/regression/tests/measure_771.rs`. It is not committed:
  `rm` it, and check that `git status` is clean.

- [ ] **Step 1:** make the code changes above. Run
  `cargo nextest run -p regression`.
  - Expect `golden_digests` to fail, and nothing else. The new digests
    must differ only in systems holding a giant, whose spin period
    moved, or where a Roche check flipped.
  - If a system without a giant changes digest, stop and investigate:
    it breaks the spec's "climate unchanged".
- [ ] **Step 2:** repin the digests. Add a comment above them citing
  #771: the giants' spin now reads the eccentric radius.
- [ ] **Step 3:** run `mise run ci`, tiers 1 and 2 within their
  budgets. The tier-2 time should drop. Note it.
- [ ] **Step 4:** commit
  `feat(system)!: classify with the planet chain in every caller`, with
  a `BREAKING CHANGE:` footer (engine version, trace layout) and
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
