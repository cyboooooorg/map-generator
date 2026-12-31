# map-generator

Generates planetary systems and maps of their worlds from a seed, with
physics taken from the literature: a system engine computes each
system's life from its birth, and a map generator lays one dated state of
a body out on its surface.

## Status

The project is being rewritten from a clean slate (roadmap #427, design:
[architecture rewrite](docs/superpowers/specs/2026-11-20-architecture-rewrite-design.md)).

- **Engine phase.** The workspace holds the new crates, empty for now;
  each feature comes back as its own pull request, starting with slice 1
  (#602): science, system engine at the present, world on a cube-sphere
  grid, catalogue, command line.
- **No server, no viewer.** The web viewer in `web/` is kept untouched
  until the viewer reconnection track (#610); only its checks run.
- **Legacy.** The last legacy commit is the tag `legacy-final`. The
  legacy app keeps running on planets.localhost from that tag. Its
  generator was the new one's statistical oracle until #1476; the
  oracle now reports the new engines' worlds alone.

## Prerequisites

- [mise](https://mise.jdx.dev), which installs the pinned toolchain:
  Rust 1.99, cargo-nextest, markdownlint-cli2, actionlint, shellcheck,
  and Node 26 for the front-end.

## Installation

```bash
git clone https://github.com/cyboooooorg/map-generator.git
cd map-generator
mise install
```

## Usage

`map-generator system` draws a planetary system and prints it as JSON
(without `--seed`, the root seed is drawn and printed on stderr so the run
can be replayed):

```bash
cargo run -q -p map-generator -- system --seed 1
cargo run -q -p map-generator -- system --seed 1 \
  --explain /timelines/1/keyframes/0/state/planet/orbit/period
```

`map-generator system --body <body> --date <Gyr>` prints one body (`A` the
star, `b`, `c`… the planets) at a date of its star's life, in Gyr since the
ZAMS, instead of the report; with a given `--seed` it keeps the keyframe
in the store, so a second call does not draw again:

```bash
cargo run -q -p map-generator -- system --seed 7 --archetype earth-like=1 \
  --body b --date 2.5
```

`map-generator world` builds the world of one planet of that system, at
its present or at `--date <Gyr>` (the relief, its sea mask, the
temperature statistics and the sea ice; the winds, the bands, the
storms and the true colours of a giant), writes a world file and an
equirectangular PNG to `--out`, and keeps the system, its timelines and
the world in a store (`--root`, default `$XDG_DATA_HOME/map-generator`,
else `~/.local/share/map-generator`) whose cache stays under
`--cache-budget` (default 2 GiB). A run without `--seed` adds nothing to
the store: rerun it with the printed seed to keep the system:

```bash
cargo run -q -p map-generator -- world --seed 15 --body c --out out
```

Flags, output and exit codes: [`crates/cli/README.md`](crates/cli/README.md).
The tasks check the workspace:

| Task | What it does |
| --- | --- |
| `mise run ci` | Everything the pipeline runs but the front-end: format, clippy, workflows, the engine digests, tiers 1 and 2 with their budgets, markdownlint, `docs:check` |
| `mise run engine:digests` | Fail when an engine digest pinned by tier 2 changed against `origin/main` without its engine version raised (#1177) |
| `mise run test:tier1` | Unit tests and architecture guardrails (budget 2 min, 10 s per test) |
| `mise run test:tier2` | Regression tests on shared reference systems (budget 8 min) |
| `mise run test:heavy` | Tier 3: full-size worlds, oracle, censuses (release, no time budget, no quiet window, one run at a time on the machine: a second one waits; reports generation times per archetype against the reference, and the lines of the oracle's report that differ from the reference's) |
| `mise run test:heavy:system` | `test:heavy` without the heavy tests that only use world fixtures: the run of a pull request that touches the system engine or `science` (the oracle stays) |
| `mise run test:heavy:world` | `test:heavy` without the heavy tests that only draw systems: the run of a pull request that touches the world engine (the oracle stays) |
| `mise run test:heavy:gate` | Fail when the last oracle measure is past the reference by the margin (on `main`, other sessions idle, before retaking the reference) |
| `mise run test:status` | List the test runs and builds going on on this machine (checkout, tier, elapsed time) and the load average |
| `mise run test:history` | Print the local log of test runs: per tier, its last runs (wall time, failures, load average) and the tests most often slow |
| `mise run test:heavy:reference` | Write the last oracle measure and report as the references, `generation-time.csv` and `world-census.txt` of `crates/regression/data` (by hand, on the reference machine, on a branch from `main` that holds only the reference) |
| `mise run fmt` | Format the code |
| `mise run docs:build` | Build the science book (`docs/science`) into `target/book`, its French translation into `target/book/fr` |
| `mise run docs:po` | Merge the science book's English text, the text of its figures included, into its French catalogue, `docs/science/po/fr.po`, and write the French figures (needs GNU gettext) |
| `mise run docs:figures` | Redraw the book's SVG figures (`-- --check` only compares) |
| `mise run docs:check` | Check the book: figures up to date, pages listed, equations that render on GitHub, French typography (needs GNU gettext), build, links |
| `mise run web:check` | Type-check and test the front-end |

Options after `--` go to nextest, for example
`mise run test:tier1 -- -E 'package(guardrails)'`.

## Configuration

The system draw's inputs are the flags of `map-generator system` (seed,
age, host mass, metallicity, archetypes); `world` takes the same ones.
`--root` and `--cache-budget` set where the store lives and how large its
cache may grow; every command accepts them, before or after its name, and
only `world` uses them so far. Tool versions are pinned in
`mise.toml`; test tiers and their thread count in `.config/nextest.toml`.

## Crates

Dependencies point inwards only; `tools/guardrails` checks it.

| Crate | Role |
| --- | --- |
| [`science`](crates/science/README.md) | Laws of physics and typed units |
| [`timeline`](crates/timeline/README.md) | The contract between the two engines |
| [`system`](crates/system/README.md) | System engine: a system's life, one timeline per body |
| [`world`](crates/world/README.md) | Map generator: one dated state of a body on the simulation grid |
| [`catalogue`](crates/catalogue/README.md) | Stored inputs and regenerable caches |
| [`adapters`](crates/adapters/README.md) | Files, exports, text catalogues |
| [`cli`](crates/cli/README.md) | The `map-generator` command, composition root |
| [`regression`](crates/regression/README.md) | Tier-2 tests on shared reference systems |
| [`tools/guardrails`](tools/guardrails/README.md) | Architecture checks and test budgets |
| [`tools/figures`](tools/figures/README.md) | Offline drawer of the science book's SVG figures |
| [`tools/mdbook-i18n-helpers`](tools/mdbook-i18n-helpers/README.md) | Patch that keeps equations intact in the science book's French build |
| `tools/opacity-table` | Offline builder of the climate's opacity tables from HITRAN |
| [`tools/stellar-spectra`](tools/stellar-spectra/README.md) | Offline builder of the shortwave's table of stellar spectra and of the Balmer share table |
| [`tools/rfmip-shortwave`](tools/rfmip-shortwave/README.md) | Offline builder of the RFMIP clear-sky field the shortwave is tested on |

## Documentation

- Design and plans: `docs/superpowers/specs/`, `docs/superpowers/plans/`.
- Science reference: `docs/science/`, one page per model with its
  sources (rewritten to the new rules as each law is ported), published
  at <https://cyboooooorg.github.io/map-generator/>.
- Studies written before decisions: the
  [Wiki](https://github.com/cyboooooorg/map-generator/wiki).
- Backlog: the repository's issues, label `backlog`, roadmap #427.
- Working on the repository (branches, tests, agents): `CLAUDE.md`.
