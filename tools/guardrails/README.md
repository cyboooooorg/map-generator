# `guardrails`: architecture checks

Keeps the workspace in the shape of the
[architecture rewrite design](../../docs/superpowers/specs/2026-11-20-architecture-rewrite-design.md)
(section Guardrails). Its tests run in tier 1 (`mise run test:tier1`):

- **Dependency direction** (`src/deps.rs`): every edge between workspace
  crates, normal, build or dev, follows the allowlist of `src/deps.rs`
  (the graph of `CLAUDE.md`, plus `catalogue -> science`);
  the domain crates (`science`, `timeline`, `system`, `world`,
  `catalogue`) have no external dependency unless listed; a crate missing
  from the allowlist fails, so a new crate is placed in the graph first.
  No domain crate reaches `getrandom` (the operating system's entropy)
  through its normal or build dependency tree, and `timeline`'s code
  names no `science::` path but `science::units`.
- **Crate diagram** (`src/diagram.rs`): the `text` block of `CLAUDE.md`
  (Architecture) has one line per crate with internal dependencies,
  `crate ──> dep, dep`, text in parentheses ignored; its arrows are
  exactly the normal dependencies between workspace members (not dev
  ones, nor the allowlist of `src/deps.rs`). A missing arrow, an extra
  arrow or an unknown crate fails.
- **No human text in the domain** (`src/human_text.rs`): the domain
  emits codes, never text (`CLAUDE.md`, Architecture). Every string
  literal of a domain crate, outside test code, has no space or the
  shape `code: key=value, key=value` (#812), and so does every string
  literal inside a macro (`write!`, `format!`, the `contract_enum!`
  codes). Developer messages are left out: `DEVELOPER_MACROS`
  (`assert!`, `panic!`…), `.expect(…)`, `.expect_err(…)`, attributes,
  doc comments, `#[cfg(test)]` or `#[test]` items, and the files of
  test-only modules (`#[cfg(test)] mod x;`, with their submodules and a
  `#[path]` file). A literal with a
  space that is not text (a designation, a table key) goes in `ALLOWED`
  with why; an entry no longer found fails, so the list only shrinks.
- **Sourced constants** (`src/constants.rs`): every numeric `const` or
  `static` of `crates/science`, `crates/system` and `crates/world` has a
  doc comment starting with `Source:`, `Calibration:` or `Definition:`,
  and no `let` binds a bare number. In `system` and `world` the test code
  (`*_tests.rs`, `tests.rs`, `#[cfg(test)]` modules and the files of
  test-only modules, as for human text, `src/test_code.rs`) is skipped:
  its seeds and grid sizes are not data.
- **Sourced literals** (`src/literals.rs`, #1261): in the same crates,
  a float literal written inside an expression (outside `const` and
  `static` items and test code, in `science` too) has a line comment
  holding `Source:`, `Calibration:` or `Definition:` after it on its
  line, or in the line comments right above its line or above the
  statement that holds it (doc comments do not count), unless it is a
  plain number of `TRIVIAL` (0, ¼, ½, 1 to 4, 10, 100, 1000). Name a
  value that is data as a documented constant; a `let` bound to a bare
  number fails the constants check as well. A macro call's arguments
  are read when they parse as a list of expressions or an array
  (#1292); a body that is neither (a `matches!` guard, a `macro_rules!`
  definition) is skipped. Positions come from `proc-macro2`'s
  `span-locations`.
- **Science pages** (`src/science_pages.rs`): every article of
  `docs/science/` has a `## Sources` section holding at least one line;
  a page exempted for now (`EXEMPT`, with why) fails once it has one,
  so the list only shrinks.
- **README length** (`src/readme.rs`): the root `README.md` stays at
  600 lines or fewer, each `crates/*/README.md` at 300 or fewer.
- **Clippy configurations** (`src/clippy_config.rs`): every
  `clippy.toml` keeps the determinism entries of the root one.
- **Lint escapes** (`src/lints.rs`): every member inherits the workspace
  lints, and no domain crate source allows `clippy::disallowed_*` or the
  groups holding them (`clippy::all`, `clippy::style`). A domain crate
  with no Rust source to scan, or an unreadable file, fails.

Every check fails on an empty input rather than pass on nothing (#1184).

Its binary gates the test tiers on their budgets, from nextest's JUnit
report (a run of no test fails):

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
every line of an engine at one version. It exits 1 on a `main` file that
pins no engine, a version below
`main`'s, or a digest changed while its
engine's version stayed `main`'s (a `world` digest may also move with a
raised `system` version, since worlds are keyed on both). An engine
`main` does not pin passes. `mise run engine:digests` writes `main`'s
copy from `origin/main` and fails when there is no `origin/main` or no
file on it; `mise run ci` and the CI's `fmt-lint` job
run it. It guards pull requests only: on a push to `main`, `origin/main`
is the pushed commit, so the file is compared with itself.

It keeps a local log of the test runs (#1461). `mise run test:tier1`,
`test:tier2` and `test:heavy` end with `history-record`, which appends
one line to `test-runs.csv` in git's common directory (one file for
every worktree, never committed), failed runs included:

```text
timestamp,tier,checkout,commit,wall_s,budget_s,tests,failed,load,slow
```

`commit` ends with `+` when the checkout had uncommitted changes.
`slow` lists the tests past the profile's slow mark (5 s in tier 1,
60 s in the others) as `name=seconds`. `mise run test:history [last]`
prints, per tier, the last runs and the tests most often slow
(`history-show`). A build that failed ran no test and logs nothing.

It also compares the oracle's report to the reference's (#1478):

```bash
cargo run -q -p guardrails -- world-census target/world-census.txt crates/regression/data/world-census.txt 1
```

It pairs the lines of the two reports by archetype and label and prints
those that differ, reference first: the quartiles of both sides, the
shift of each quartile in the line's unit and, in parentheses, in
interquartile ranges of the reference (Q3 − Q1, the only scale the
report holds). Each line starts with a mark:

| Mark | Meaning |
| --- | --- |
| `!` | Structural: the refusals, the count of seeds (`n=`), a line on one side only |
| `*` | A quartile shifted by more than the tolerance (the last argument, in reference ranges), or by more than the rounding when the reference's range is zero |
| (none) | Shifted, under the tolerance |
| `~` | Within the rounding: no quartile moved by more than one unit of the report's third decimal |

```text
lava-world
* relief shape                                 0.696/0.735/0.754 -> 0.459/0.494/0.544  -0.237/-0.241/-0.210  (-4.1/-4.2/-3.6 IQR)
world census (reference -> this run): 1 lines past 1 IQR (*), 0 under, 0 within rounding (~), 0 structural (!)
```

On one platform the engines are deterministic and the seeds the same:
every shift is a change of the worlds, so the tolerance sorts the lines
and hides none. No tolerance covers another platform: no report of
another one exists to measure it against (#1263). It exits 1 only on an
unreadable file or a malformed tolerance.

It also compares the oracle's generation times to a reference (#866):

```bash
cargo run -q -p guardrails -- generation-time target/generation-time.csv crates/regression/data/generation-time.csv 0.25
```

Both files start with `# machine: <name>; commit: <sha>`, then
`archetype,seed,step,cpu_s,wall_s`. It sums the CPU time of the cases on
both sides per archetype (system plus world), prints each archetype's
sums, the cases on one side only and, for an archetype
past the margin, its cases with their ratios; it exits 1 on an archetype
past `reference x (1 + margin)`, a missing or unreadable file, a
malformed margin or no case on both sides. A case on one side only (a
change of output moved the seeds the oracle accepts) is left out with a
warning on stderr that names the archetypes left with no case compared:
the reference is retaken on `main`, not in each pull request (#1454).
When the machines differ it exits 0 with a warning on stderr, nothing
compared; an empty margin only reports the times.
With `--report-only` an archetype past the margin is printed and does
not fail. Both `mise run test:heavy` (with `--report-only`) and
`mise run test:heavy:gate` call it with `GENERATION_TIME_MARGIN`.
