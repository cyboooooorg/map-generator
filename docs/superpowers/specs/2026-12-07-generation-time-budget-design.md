# Generation-time budget: design

Issue #866, track T0 (#602), slice-1 plan row 5. Options decided with the
user on 2026-12-07 (comment on #866).

## Intent

The architecture design (Constraints, "Generation time") asks for a
measure of generation time on the rewrite and a budget per system,
enforced like the test budgets. The baseline of 2026-12-07 measured it
(comment on #866): single-threaded, a system draw of 0.2 to 3.2 s at the
median per archetype, a 15 km world of 0.3 to 74 s, a run-to-run spread
of 0.1 to 1 % on an idle machine. This change makes the measure standing
and gates it.

## Decisions (the user's, 2026-12-07)

- **Metric:** the CPU time of the whole process per case (archetype,
  seed), for the system (`generate_with`) and for the world
  (`world::build`), so the rayon workers of #1073 count. The archetypes
  run one after the other, so no other case shares the clock; rayon is
  not capped. Wall time is recorded next to it, because a parallel
  engine makes the two diverge (Tratt 2022). Changed from the thread's
  clock on 2026-12-08 (comment on #866), once #1073 made the engine
  parallel.
- **Budget:** a relative margin per archetype over a committed reference:
  the CPU time summed over the archetype's cases (system plus world).
  Per case was dropped: under load, the same case differed by up to +66 %
  between runs. The margin is a calibration, based on a measure of the
  noise under the load of the other sessions, and fixed by the user
  (0.25, 2026-12-07).
- **Gate:** tier 3, inside the legacy oracle, which already generates
  these 112 worlds: no generation is added.
- **Machine:** the user's Apple M1 Pro. The reference names its machine;
  on another machine the times are reported, never gated.
- **Reference:** taken once #695 has merged, since it changes the
  refusals and times of ocean-world and super-earth. The code lands
  first.

## Goals

- `the_legacy_oracle` prints the CPU and wall time of each case's system
  and world, and writes them to a file under `target/`.
- `guardrails generation-time <measured> <reference> <margin>` fails when
  an archetype's summed CPU time exceeds its reference by more than the
  margin, on the reference's machine only, and prints every case with its
  ratio, so a failing archetype shows which case drifted.
- `mise run test:heavy` runs that check after nextest, and a mise task
  writes a new reference from the last measure.

## Non-goals

- No speed-up: #1069 and #1073 hold those.
- No gate in `mise run ci` or on GitHub: the hosted runners' noise is
  several percent (CodSpeed: CV 2.66 % on GitHub runners; Laaber,
  Scheuner & Leitner 2019: up to tens of percent in the cloud), and the
  tier-3 job (`heavy.yml`) runs on `ubuntu-latest`, another machine.
- No absolute ceiling per system (option B2, not picked).
- No timing of the legacy side.

## Anti-goals

- A margin without a stated basis.
- Any world generated outside tier 3.
- Timing code in the domain crates: the clock lives in `regression`
  (clippy denies `Instant::now` in the domain).

## Design

### Measure

- A process CPU clock in `crates/regression/src/oracle/timing.rs`:
  `CLOCK_PROCESS_CPUTIME_ID` through `cpu-time` (the workspace forbids
  `unsafe`). The oracle runs the archetypes one after the other, nextest
  runs the test in its own process, and the legacy binary is a child
  process, which the clock does not count: the clock counts only the
  case being timed.
- `new_world` returns its two timings with the sample. A refused case has
  no timing.
- `report` prints them per archetype (median and max over the seeds), and
  the test writes `target/generation-time.csv`: a header line with the
  machine (`sysctl -n machdep.cpu.brand_string` on macOS, `unknown`
  elsewhere) and the commit, then `archetype,seed,step,cpu_s,wall_s`.

### Reference

- `crates/regression/data/generation-time.csv`, same format, committed.
- `mise run test:heavy:reference` copies the last measure there. It is
  run by hand on the reference machine, and its pull request says why the
  times moved.
- The reference is taken by `mise run test:heavy:reference` after a
  `test:heavy` run, in oracle conditions, not by an isolated harness:
  thread CPU time grew 8 to 24 % per archetype under the oracle's
  concurrency (then one thread per archetype) and the machine's load. Possible cause, unverified:
  efficiency cores and shared caches.

### Gate

- `guardrails::generation_time` parses both files, sums the CPU time of
  every case per archetype (system plus world), and prints the per-case
  table with each ratio.
- An archetype fails when `measured_sum > reference_sum × (1 + margin)`.
- A case missing from either side is listed, counts in neither sum and
  does not fail: refusals move with the engine.
- A machine that differs from the reference's skips the gate with a
  message.
- The margin is passed by `mise.toml`, like the tier budgets, with its
  `Calibration:` comment.
- `test:heavy` deletes the previous measure before nextest, so a filtered
  run that skips the oracle is never checked against a stale file.

### Margin

Measured once under load: two oracle runs plus one idle baseline of 3
repetitions, Apple M1 Pro, 2026-12-07 (#866 comments). Two loaded runs
differed by 0.94 to 1.05 per archetype; per case by 0.78 to 1.20, and up
to 1.66 against idle. The largest per-archetype ratio was 1.239
(lava-world, oracle under load against an idle harness). The user chose
0.25; the pull request states it under its own Calibration heading.

Measured again on 2026-12-08, once the clock was the process's CPU time
and the archetypes ran in sequence: two oracle runs under load against
one with the other sessions idle, the reference itself (ff4723d4). The
ratios were 0.967 to 1.114 per archetype (venus-like, 42 s the
smallest), and the two loaded runs differed by 0.91 to 1.03. The user
kept 0.25.

## Tests

Tier 1, in `tools/guardrails`, on literal CSV strings:

- parsing;
- a case at +40 % with the archetype sum within the margin passes;
- an archetype sum past the margin fails;
- a case on one side only is excluded from both sums;
- another machine skips;
- a malformed file is an error.

The timing clock gets one test, in tier 2 since the clock lives in
`regression`: it counts a spawned thread's CPU time.
Nothing in tier 1 or 2 generates a system or a world.

## Documentation

- `CLAUDE.md`, Tests: tier 3 has no time budget, but has a
  generation-time gate.
- `README.md`: the task table.
- `crates/regression/README.md`: the oracle section.
- `tools/guardrails/README.md`.
- The oracle's design: it prints timings.
- `.config/nextest.toml`'s header, if it names tier 3's checks.

## Sources

- Tratt, L. (2022). What metric to use when benchmarking?
  <https://tratt.net/laurie/blog/2022/what_metric_to_use_when_benchmarking.html>
- Laaber, C., Scheuner, J., Leitner, P. (2019). Software microbenchmarking
  in the cloud. How bad is it really? Empirical Software Engineering
  24(4), 2469-2508.
- CodSpeed (undated blog post). Benchmarks in CI without noise (vendor data).
  <https://codspeed.io/blog/benchmarks-in-ci-without-noise>
- Georges, A., Buytaert, D., Eeckhout, L. (2007). Statistically rigorous
  Java performance evaluation. OOPSLA.
- Chen, J., Revels, J. (2016). Robust benchmarking in noisy environments.
  IEEE HPEC. arXiv:1608.04295.
