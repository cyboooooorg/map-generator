# `guardrails`: architecture checks

Keeps the workspace in the shape of the
[architecture rewrite design](../../docs/superpowers/specs/2026-11-20-architecture-rewrite-design.md)
(section Guardrails). Its tests run in tier 1 (`mise run test:tier1`):

- **Dependency direction** (`src/deps.rs`): every edge between workspace
  crates, normal, build or dev, follows the graph of `CLAUDE.md`;
  the domain crates (`science`, `timeline`, `system`, `world`,
  `catalogue`) have no external dependency unless listed; a crate missing
  from the allowlist fails, so a new crate is placed in the graph first.
- **Sourced constants** (`src/constants.rs`): every numeric `const` or
  `static` of `crates/science`, `crates/system` and `crates/world` has a
  doc comment starting with `Source:`, `Calibration:` or `Definition:`,
  and no `let` binds a bare number. In `system` and `world` the test code
  (`*_tests.rs`, `tests.rs`, `#[cfg(test)]` modules) is skipped: its
  seeds and grid sizes are not data.
- **Science pages** (`src/science_pages.rs`): every article of
  `docs/science/` has a `## Sources` section holding at least one line;
  a page exempted for now (`EXEMPT`, with why) fails once it has one,
  so the list only shrinks.
- **README length** (`src/readme.rs`): the root `README.md` stays at
  600 lines or fewer, each `crates/*/README.md` at 300 or fewer.
- **Clippy configurations** (`src/clippy_config.rs`): every
  `clippy.toml` keeps the determinism entries of the root one.

Its binary gates the test tiers on their budgets, from nextest's JUnit
report:

```bash
cargo run -q -p guardrails -- budget target/nextest/tier1/junit.xml 120 "tier 1"
```

`mise run test:tier1` and `test:tier2` call it after their run.

It checks that a changed engine digest comes with its engine version
(#1177), comparing `crates/regression/data/engine-digests.csv` with
`main`'s copy of it:

```bash
cargo run -q -p guardrails -- engine-digests crates/regression/data/engine-digests.csv target/engine-digests.main.csv
```

Its lines are `engine,version,os,digests`, one per engine and platform,
every line of an engine at one version. It exits 1 on a version below
`main`'s, or a digest changed while its
engine's version stayed `main`'s (a `world` digest may also move with a
raised `system` version, since worlds are keyed on both). An engine
`main` does not pin passes. `mise run engine:digests` writes `main`'s
copy from `origin/main` (an empty file when `main` has none) and fails
when there is no `origin/main`; `mise run ci` and the CI's `fmt-lint` job
run it. It guards pull requests only: on a push to `main`, `origin/main`
is the pushed commit, so the file is compared with itself.

It also compares the oracle's generation times to a reference (#866):

```bash
cargo run -q -p guardrails -- generation-time target/generation-time.csv crates/regression/data/generation-time.csv 0.25
```

Both files start with `# machine: <name>; commit: <sha>`, then
`archetype,seed,step,cpu_s,wall_s`. It sums the CPU time of the cases on
both sides per archetype (system plus world), prints each archetype's
sums, the cases on one side only (never failing) and, for an archetype
past the margin, its cases with their ratios; it exits 1 on an archetype
past `reference x (1 + margin)`, an unreadable file or a malformed
margin. It exits 0, with a message,
when the measure is absent, the reference is absent, or the machines
differ; an empty margin only reports. `mise run test:heavy` calls it with
`GENERATION_TIME_MARGIN`.
