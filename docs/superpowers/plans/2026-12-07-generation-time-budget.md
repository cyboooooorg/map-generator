# Generation-time budget: plan

Spec: [generation-time budget](../specs/2026-12-07-generation-time-budget-design.md).
Issue #866. Branch `perf/866-generation-time`. Engines unchanged.

Superseded in part by the spec (amended 2026-12-07 and 2026-12-08): the
gate is per archetype, not per case; the clock is the process's CPU time
through `cpu-time`, not `libc`'s thread clock; the margin is set (0.25).

Every task writes its test first, then the code, then runs
`mise run ci`. No task generates a system or a world outside tier 3.

## Task 1: the comparison in guardrails (sonnet)

- Create `tools/guardrails/src/generation_time.rs`, export it from
  `lib.rs`.
- Format of both files: first line `# machine: <name>; commit: <sha>`,
  then the header `archetype,seed,step,cpu_s,wall_s`, then one row per
  case (`step` is `system` or `world`).
- `parse(&str) -> Result<Measure, String>`, with `Measure { machine,
  rows: BTreeMap<(String, u32, String), (f64, f64)> }`.
- `check(measured, reference, margin) -> Outcome` lists:
  - the cases past `reference_cpu × (1 + margin)`;
  - the cases missing on either side;
  - a skip when the machines differ.
- Tier-1 tests on literal strings:
  - within the margin;
  - past it;
  - a missing case;
  - another machine;
  - a malformed row.
- `main.rs`: subcommand `generation-time <measured> <reference>
  <margin>`. It prints a line per case past the margin, a summary line,
  and exits 1 only on a case past the margin or an unreadable file.
  A missing measured file prints "oracle not run, not checked" and
  exits 0.

## Task 2: the clock and the oracle's timings (sonnet)

- Add `libc` (the workspace's locked version) to
  `crates/regression/Cargo.toml`.
- Create `crates/regression/src/oracle/timing.rs`:
  `thread_cpu() -> Duration` through
  `clock_gettime(CLOCK_THREAD_CPUTIME_ID)`, and a `Timed { cpu, wall }`.
  Tier-1 test: the clock advances over a busy loop.
- `tests/legacy_oracle.rs`:
  - `new_world` times `generate_with` and `world::build` with
    `thread_cpu` and `Instant`;
  - `Pairs` carries the timings of accepted cases;
  - `report` prints, per archetype, the median and max CPU of system and
    world;
  - the test writes `target/generation-time.csv` in the task 1 format,
    with the machine from `sysctl -n machdep.cpu.brand_string` (or
    `unknown`) and the commit from `git rev-parse --short HEAD`.

## Task 3: mise and the docs (sonnet)

- `test:heavy`: delete `target/generation-time.csv` before nextest, then
  run `guardrails generation-time target/generation-time.csv
  crates/regression/data/generation-time.csv
  ${GENERATION_TIME_MARGIN}`. The margin stays unset until the user
  fixes it: while unset, or while the reference file is absent, the
  check only reports.
- `test:heavy:reference`: copy the last measure to the reference.
- Docs:
  - `CLAUDE.md` Tests;
  - `README.md` task table;
  - `crates/regression/README.md` oracle section;
  - `tools/guardrails/README.md`;
  - the oracle's design.

## After the tasks

1. Run the oracle twice on the M1 Pro under the usual load: the noise
   measure that bases the margin.
2. Propose the margin to the user.
3. Once #695 has merged, write the reference and paste
   `mise run test:heavy` in the pull request.
