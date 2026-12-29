# Star keyframes and a body at a date Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** The system engine emits the star's keyframes at its marked dates at the draw, and the CLI reports one body at one date, cached.

**Architecture:** `system::generate_with` fills the star's timeline through the existing `star::at`; a new public `system::star_at` exposes the same path. A planet's keyframe at a date (`system::planet_at`, existing) is cached one file per keyframe behind a new `catalogue::KeyframeCache` port that `adapters::FsStore` implements. A use case `adapters::body_at` joins them for the CLI's `system --body --date`.

**Tech Stack:** Rust workspace (`science`, `timeline`, `system`, `catalogue`, `adapters`, `cli`, `regression`), clap, serde_json, nextest through `mise`.

**Spec:** `docs/superpowers/specs/2026-12-29-star-keyframes-design.md`

## Global Constraints

- Branch `feat/1526-star-keyframes`, worktree `~/Developer/mg-1526-pr3`. Never run the CLI with its default `--root`: always `--root <scratchpad dir>`.
- No type of the `timeline` crate changes.
- System engine version: 120 (`crates/system/src/lib.rs`, `ENGINE_VERSION`), unless #1535 or #1505 has not merged when this branch is ready: then the next free number above `main`'s. The world engine is not touched.
- Every number in `science`, `system`, `world` has a doc comment starting with `Source:`, `Calibration:` or `Definition:`. This plan adds no new constant.
- The domain emits codes, never human text: a new error is a code (format of #812, `system.<area>.<what>`), its text lives in `adapters` (`crates/adapters/src/error_codes_tests.rs` lists every code).
- One code path per value: the star at a date always goes through `star::at`.
- No file, network or process in `system` and `catalogue`.
- Tier 1: 10 s per test. Tier 2 tests assert on the shared reference systems (`regression::reference_requests`); a CLI test may redraw a reference request.
- `crates/system/README.md` is at its 300-line limit: a line added frees one.
- A change to `docs/science/` carries its French in `docs/science/po/fr.po` through `tools/science-po` (never read `fr.po` whole).
- Commits: Conventional Commits, no emoji, `Refs: #1526` footer, the session's `Co-Authored-By` and `Claude-Session` lines.
- Each task ends with `mise run ci` green before its commit, except task 1.

## Review Focus

1. A present that equals a marked date bit for bit: the star's timeline must hold one keyframe at that date (the present's), or `Timeline::validate` fails with `KeyframesNotOrdered`. Test in task 4.
2. `--date` outside the horizon (before the ZAMS, after the end, NaN, negative): an error code on stderr, exit status non-zero, nothing written to the cache. Test in task 6.
3. A cache file that is truncated, holds another date than its name, or fails `Keyframe::validate`: a miss, recomputed and overwritten, never an error. Test in task 5.
4. `--body` naming a moon or a body the system does not have: `system.…not-a-planet`'s existing code, nothing cached. Test in task 6.
5. `--body` without `--date` or the reverse: refused by clap at parsing. Test in task 6.

---

### Task 1: Settle the date counts (probe, nothing committed)

The handoff and `docs/science/keyframes.md:184` count 408 marked dates for the 2.00 M☉ reference; a probe of reference 6 (`inputs(6, Some(2.0), &[])`) counted 209.

- [ ] **Step 1:** In a throwaway test of `crates/system/src/marks_tests.rs`, print `marked_dates(SolarMass(2.0), Dex(m), KEYFRAME_THRESHOLDS).len()` for `m = 0.0` and for reference 6's drawn metallicity (print it from `generate_with`), and the same for 1.59 and 4.88 M☉. Run `cargo test -p system --release --lib <name> -- --nocapture`.
- [ ] **Step 2:** Compare with the table of `docs/science/keyframes.md:180-186` and with how `crates/regression/tests/keyframe_thresholds.rs` obtains its stars. Report to the main session which is right and why; revert the probe. If the page is wrong, its correction joins task 7; if `marked_dates` is not deterministic for a star, stop and report.

### Task 2: A threshold out of range is an error

**Files:**
- Modify: `crates/system/src/marks.rs:123-130` (the `debug_assert!`), `crates/system/src/error.rs` (or where `SystemError` and its codes live), `crates/system/src/marks_tests.rs`
- Modify: the adapters' text for the new code (find the table with `grep -rn "system.stellar" crates/adapters/src`)

**Interfaces:**
- Produces: `SystemError::ThresholdOutOfRange { threshold: &'static str }`, code `system.keyframes.threshold-out-of-range`, `threshold` one of `"flux"`, `"xuv"`, `"chord"`, `"fluence"`.

- [ ] **Step 1: Failing test** in `marks_tests.rs`:

```rust
#[test]
fn a_threshold_that_is_not_positive_and_finite_is_refused() {
    for (name, bad) in [("flux", 0.0), ("xuv", -0.1), ("chord", f64::NAN), ("fluence", f64::INFINITY)] {
        let mut thresholds = KEYFRAME_THRESHOLDS;
        match name {
            "flux" => thresholds.flux = bad,
            "xuv" => thresholds.xuv = bad,
            "chord" => thresholds.chord = bad,
            _ => thresholds.fluence = bad,
        }
        assert_eq!(
            marked_dates(SolarMass(1.0), Dex(0.0), thresholds),
            Err(SystemError::ThresholdOutOfRange { threshold: name })
        );
    }
}
```

- [ ] **Step 2:** Run `cargo nextest run -p system a_threshold_that` and see it fail (in release the `debug_assert!` is absent; in debug it panics).
- [ ] **Step 3:** Replace the `debug_assert!` by the check, first bad field in the order flux, xuv, chord, fluence; add the variant, its code and its adapters text.
- [ ] **Step 4:** Run the test, then `mise run ci`.
- [ ] **Step 5:** Commit `fix(system): refuse a keyframe threshold out of range`.

### Task 3: The corona's boundaries at a date and at the end

`marked_dates` reads the Balmer energy through `science::xuv::history(…, date)` at each scan age; nothing checks that the corona intervals found for a date are those of the full life cut at that date.

**Files:**
- Test: `crates/science/src/xuv_tests.rs` (or the module's existing test file; it needs the private `History::corona`)

- [ ] **Step 1: Write the test** `the_corona_boundaries_at_a_date_are_those_of_the_whole_life`: for masses 1.59 and 2.0 M☉ at metallicity 0, take `end` from `science::stellar::life`, `whole = history(…, end)`, and for `date` in 8 dates evenly spaced between the ZAMS and `end`, `partial = history(…, date)`. Assert that `partial.corona` equals `whole.corona` with every interval clipped to `[0, date]` and empty intervals dropped, each bound within the bisection's resolution (the module's bisection-steps constant near `xuv.rs:118-123`: derive the tolerance from it, do not invent one).
- [ ] **Step 2:** Run it. **If it fails, do not change `xuv.rs`:** leave the test out of the commit and report the measured differences to the main session, which reports to the user (spec, goal 8).
- [ ] **Step 3:** If it passes: `mise run ci`, commit `test(science): compare a corona's boundaries at a date and at the end`.

### Task 4: The star's keyframes at the draw, `star_at`, engine version

**Files:**
- Modify: `crates/system/src/engine.rs` (`generate_with`, new `star_at`), `crates/system/src/lib.rs` (re-export, `ENGINE_VERSION` and its doc entry)
- Modify: `crates/regression/src/lib.rs:178`, `crates/regression/tests/cli.rs` (near 77-110, incl. `every_timeline_has_one_keyframe_at_the_present`), `crates/regression/tests/planets.rs` (near 972-995)
- Modify: `crates/regression/data/engine-digests.csv` (see `crates/regression/README.md` for how a digest line is retaken; only this platform's line)
- Modify: `crates/adapters/src/report.rs:63-66` (the doc of `timelines`), `crates/system/README.md` line 27

**Interfaces:**
- Consumes: `star::at(state: &StarState, date: Gyr, trace: &mut Trace) -> Result<Star, SystemError>` (`Star.state: StarState`), `marked_dates`, `KEYFRAME_THRESHOLDS`.
- Produces: `pub fn star_at(drawn: &Drawn, trace: &Trace, date: Gyr) -> Result<Keyframe, SystemError>`: `star::at` on a clone of the trace, `Keyframe::new(date, BodyState::Star(star.state), &trace)`; same errors as `planet_at` for the date.
- Produces: the star's `Timeline.keyframes` = one keyframe per marked date in order, plus the present's (`drawn.star`, unchanged state) at its place; a marked date bit-equal to the present is dropped in favour of the present's.

- [ ] **Step 1: Failing tier-2 test** in `crates/regression/tests/planets.rs`, called like its neighbours on the shared references:

```rust
fn the_star_has_a_keyframe_per_marked_date(references: &[Reference]) {
    for reference in references {
        let star = &reference.timelines[0];
        let BodyState::Star(state) = star.present_keyframe().unwrap().1.state() else { panic!() };
        let mut expected = marked_dates(*state.mass.value(), *state.metallicity.value(), KEYFRAME_THRESHOLDS).unwrap();
        expected.retain(|date| date.0.to_bits() != star.present.0.to_bits());
        expected.push(star.present);
        expected.sort_by(|a, b| a.0.total_cmp(&b.0));
        let dates: Vec<Gyr> = star.keyframes.iter().map(Keyframe::date).collect();
        assert_eq!(dates, expected);
        assert_eq!(state, &reference.drawn.star);
        assert!(star.keyframes.iter().all(|k| matches!(k.state(), BodyState::Star(s) if s.interior.is_some() == state.interior.is_some())));
        for timeline in &reference.timelines[1..] {
            assert_eq!(timeline.keyframes.len(), 1);
            assert_eq!(timeline.keyframes[0].date(), timeline.present);
        }
    }
}
```

- [ ] **Step 2:** Run `cargo nextest run -p regression --test planets` and see it fail on the dates.
- [ ] **Step 3:** Implement `star_at`; in `generate_with` build the star's keyframes on the system's trace after the last model call (the comment there says why), the present's from `drawn.star` as today. Raise `ENGINE_VERSION` with its doc entry (`#1526`).
- [ ] **Step 4:** Add to `crates/system/src/engine.rs` tests a tier-1 test `star_at_gives_the_draw_s_keyframe_at_a_marked_date` only if it needs no system draw; otherwise assert in the tier-2 function above that `star_at(&reference.drawn, &reference.trace, date)` has the state of the timeline's keyframe at one marked date (the middle one).
- [ ] **Step 5:** Move the by-index readers to `present_keyframe()`; change the claims of the two test files as the spec's Contract section says (a planet or a moon: one keyframe at the present; the star: validated present keyframe, every keyframe valid). Rename `every_timeline_has_one_keyframe_at_the_present` to match its new claim.
- [ ] **Step 6:** Retake this platform's digest line, run `mise run engine:digests` and `mise run ci`.
- [ ] **Step 7:** Commit `feat(system)!: give the star a keyframe per marked date` with a `BREAKING CHANGE:` footer (the star's timeline, system engine 120).

### Task 5: The keyframe cache

**Files:**
- Modify: `crates/catalogue/src/ports.rs`, `crates/catalogue/src/evict.rs` (`CacheKey`), `crates/catalogue/src/lib.rs`, `crates/catalogue/README.md`
- Modify: `crates/adapters/src/store/paths.rs`, `crates/adapters/src/store/mod.rs`, `crates/adapters/src/store/uses.rs` if use keys are listed there, the store's README (layout block near lines 10-20)
- Test: next to the store's existing tests (`grep -rn "fn .*timelines.*miss" crates/adapters/src/store`)

**Interfaces:**
- Produces, in `catalogue`:

```rust
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct KeyframeKey {
    pub system: SystemId,
    pub body: Designation,
    /// The date's bits (`Gyr.0.to_bits()`): an exact key, no rounding.
    pub date: u64,
    pub engine: EngineVersion,
}

pub trait KeyframeCache {
    type Error: std::error::Error;
    fn get(&self, key: &KeyframeKey) -> Result<Option<Keyframe>, Self::Error>;
    fn put(&self, key: &KeyframeKey, keyframe: &Keyframe) -> Result<(), Self::Error>;
}
```

- Produces: `CacheKey::Keyframe(KeyframeKey)`; file `cache/<engine>/<id>/keyframes/<body_slug>/<date as 16 lowercase hex digits>.json`, written with the store's `write_atomic`, counted in `uses.json` and by `evict` like a world.

- [ ] **Step 1: Failing tests** on a `FsStore` in a temp dir, with a keyframe from `timeline`'s `fixtures` feature: `a_keyframe_is_read_back` (put then get equal); `a_keyframe_of_another_engine_is_a_miss`; `a_damaged_keyframe_file_is_a_miss` (three cases: truncated bytes, a valid keyframe whose date differs from the name, a keyframe failing `validate`) and a `put` after it succeeds; `evict_removes_keyframes_of_another_engine` (and does not delete a current one as "not of the cache form").
- [ ] **Step 2:** Run them, see them fail to compile.
- [ ] **Step 3:** Implement the port, the paths (`keyframe_file`, `parse_keyframe_name`, `keyframe_use_key`, in the style of `world_file`), the `FsStore` impl and the eviction's handling.
- [ ] **Step 4:** Run the tests, `mise run ci`.
- [ ] **Step 5:** Commit `feat(catalogue): cache a body's keyframe at a date`.

### Task 6: `system --body --date`

**Files:**
- Create: `crates/adapters/src/body_at.rs`; Modify: `crates/adapters/src/lib.rs`, `crates/adapters/README.md`
- Modify: `crates/cli/src/system.rs`, `crates/cli/src/lib.rs` or wherever `dispatch` hands the store to `world` (the `system` command gets it the same way), `crates/cli/src/error.rs`, `crates/cli/README.md` and the options' help text
- Test: `crates/regression/tests/cli.rs`

**Interfaces:**
- Consumes: `system::planet_at`, `system::star_at` (task 4), `catalogue::KeyframeCache` (task 5), `adapters::write_cross_section(out, system, body, profile, style)`, `catalogue::resolve`, the `request.store` rule of `adapters::world_run::run` (`crates/adapters/src/world_run.rs:248`).
- Produces:

```rust
/// The keyframe of `body` at `date`: the star computed (never cached), a
/// planet read from `store` or computed and, when `keep`, stored.
pub fn body_at<S>(store: &S, inputs: &Inputs, body: Designation, date: Gyr, keep: bool)
    -> Result<Keyframe, BodyAtError>
where S: SystemRepository + KeyframeCache;
```

  `keep` follows what `world_run::run` does with `request.store`. `BodyAtError` wraps the system's, the store's and the contract's errors, each keeping its code.
- Produces, CLI: `--body <DESIGNATION>` (parsed as `world`'s `--body`) and `--date <GYR>` on `SystemCommand`, each `requires` the other. With them the command prints the keyframe as pretty JSON; `--explain <path>` applies to that JSON; `--cross-sections DIR` writes that body's cross-section at that date only (a star without a profile writes nothing).

- [ ] **Step 1: Failing tier-2 tests** in `crates/regression/tests/cli.rs`, on reference 7 (`earth-like`) with `--root` a temp dir, in the file's existing style of driving the CLI:
  - `a_planet_at_a_date_is_served_by_the_cache_the_second_time`: `system … --body <b> --date 2.0` twice; same stdout; one file under `cache/<engine>/<id>/keyframes/`; the second run does not draw (assert on what the file's tests already use to tell, or on the file's unchanged modification time and a producer counter if the use case is called directly).
  - `the_star_at_a_date_is_not_cached`: `--body <star> --date 2.0` prints a star keyframe dated 2.0 and writes no keyframe file.
  - `a_cross_section_at_a_date`: with `--cross-sections DIR`, one SVG for the body, none for the others.
  - `a_date_outside_the_main_sequence_is_refused`: `--date -1`, `--date 1e3`, `--date NaN` each fail with the stellar error's code on stderr and leave no keyframe file.
  - `a_moon_or_an_unknown_body_at_a_date_is_refused`: the `not-a-planet` code, no file.
  - `body_and_date_go_together`: `--body` alone and `--date` alone fail at parsing.
- [ ] **Step 2:** Run `cargo nextest run -p regression --test cli`, see them fail.
- [ ] **Step 3:** Implement `body_at` and the CLI wiring.
- [ ] **Step 4:** Run the tests and `mise run ci`. Check tier 2's total against its 480 s budget (`mise run test:history`); the planet-at-a-date cases cost about 1.5 s each plus a draw.
- [ ] **Step 5:** Commit `feat(cli): report a body at a date`.

### Task 7: Documentation, the read-back measure, the issues

**Files:**
- Modify: `docs/superpowers/specs/2026-11-20-architecture-rewrite-design.md` lines 19-20, 240, 266-282, 301-304 (spec, goal 7)
- Modify: `docs/science/keyframes.md` ("How it computes them" near line 103, "Where it departs from the science" near line 299), then `docs/science/po/fr.po` through `tools/science-po`
- Modify: `crates/system/README.md`, `crates/regression/README.md` (the tests of tasks 4 and 6)

- [ ] **Step 1:** Rewrite the four places of the architecture design document: the engine computes the star's main-sequence life at the draw and each body's present, a body at another date on demand and cached; the table becomes the four rules of `KEYFRAME_THRESHOLDS` (values copied from `crates/system/src/marks.rs`, linking `docs/science/keyframes.md`), with one line saying the thresholds on a body's own quantities wait for T5 and T7 (#1536, #1549); no minimum or maximum spacing; the horizon is the ZAMS to the end of the main sequence or of the tables (20 Gyr), with no configurable span.
- [ ] **Step 2:** In `keyframes.md`: the star's keyframes are emitted at the draw; a body at a date is computed on demand (`system --body --date`) and cached; the limits: an asked Earth or Mars keeps its measured day at every date (#1534); moons (#1527); which side of the corona's date `planet_at` returns at that exact date (read it in `science::xuv`, state it with the `file:line`) and that a planet's own events are #1549. Correct the dates table if task 1 found it wrong.
- [ ] **Step 3:** French: export, fill, merge with `tools/science-po` (its README, "Translating"), `mise run docs:check`.
- [ ] **Step 4:** Measure, with the release CLI and `--root <scratchpad>`, the time to read `timelines.json` back for references 4, 5, 6 (a second `world` run of a cached system against `main`'s) and the file sizes. Report the numbers to the main session: they go in the pull request and decide, with the user, whether the star's timeline needs its own file.
- [ ] **Step 5:** `mise run ci`, commit `docs: describe the star's keyframes and a body at a date`.
- [ ] **Step 6:** Draft, for the main session to post: a comment on #1549 (the star needs one keyframe at the corona's date, `StarState` holds no XUV; the side `planet_at` returns), on #1534 (stays open, after #1535), on #1526 (what PR 3 did; it closes the issue unless epochs are counted in, which go with #314).

### Task 8: End of branch (main session)

- [ ] `mise run test:heavy -- --success-output final` and paste the oracle's lines in the pull request (the engine's output changes); expect the star's timeline to change no world.
- [ ] End-of-branch agents in parallel: `branch-reviewer`, `test-reviewer`, `science-coherence-checker`, then `issue-auditor`; fix, `mise run ci`.
- [ ] `pr-shepherd` opens the pull request `feat(system)!: emit the star's keyframes and report a body at a date`, `Closes #1526`, `Refs #1534`, `Refs #1549`, `Refs #606`. No merge without the user's explicit approval.
