# Agent instructions

## Architecture

The project is being rewritten from a clean slate (design:
[architecture rewrite](docs/superpowers/specs/2026-11-20-architecture-rewrite-design.md),
roadmap #427). The last legacy commit is the tag `legacy-final`: read the
legacy code there (`git show legacy-final:<path>`,
`git grep <term> legacy-final`), never from memory.

Crates, and the direction of their dependencies: one line per crate
that has internal ones, its normal dependencies (not dev ones), text in
parentheses an annotation. `tools/guardrails` checks this block against
the code; its `src/deps.rs` holds the allowed edges, which also let
`catalogue` reach `science`:

```text
map-generator (crates/cli) ──> adapters, catalogue, system, world, timeline, science
adapters ──> catalogue, system, world, timeline, science
catalogue ──> system (the inputs type), timeline
system ──> timeline, science
world ──> timeline, science
timeline ──> science (units only)
regression (tier 2) ──> map-generator, adapters, catalogue, system, world, timeline, science
figures ──> science
```

Where a change goes:

| Change | Crate |
| --- | --- |
| A physical law, a unit, a calibrated constant | `science` |
| How a body or system changes over time, an event | `system` |
| What the engines exchange | `timeline` |
| How a state is laid out on the surface | `world` |
| What is stored, cached, evicted | `catalogue` |
| A file format, an export, a text catalogue, a command's use case (what it runs between the store and the export) | `adapters` |
| Wiring, command-line options | `cli` |

A law or a value that holds outside this generator (a body's property, a
relation between quantities, a published model's output) goes in
`science`. A sourced value that tunes a draw or a solver (a draw's
bounds, a population fit the draw imitates, a tolerance) stays next to
the code that uses it, with its `Source:` or `Calibration:` (#914).

Rules (the anti-goals of the design):

- The map generator (`world`) never feeds anything back into the system
  engine, and never reads the kind of the central object: it reads
  physical forcings from the timeline.
- One code path per value: the computation that derives a value produces
  its cause node; nothing recomputes a value to explain it.
- The domain emits codes, parameters and cause trees, never human text;
  translation lives in `adapters` (`tools/guardrails` checks the
  domain's string literals).
- Only the inputs are stored truth; timelines and worlds are caches,
  invalidated by the engine version, never migrated. Exports (`--out`)
  are outputs handed to the user, neither stored nor migrated. A change of
  output raises its engine's version: tier 2 pins the engines' digests
  with their versions, one line per platform
  (`crates/regression/data/engine-digests.csv`), and
  `mise run engine:digests` fails when a digest changed against `main`
  without its version raised (#1177).
- Physics is ported from `legacy-final` with its source and its tests,
  never rewritten from memory.
- No random draw outside the seed hierarchy, no file, network or process
  in the domain crates: clippy denies them (`clippy.toml`), and
  `tools/guardrails` allows each domain crate only its listed external
  dependencies (`external_allowed` in `src/deps.rs`) and checks that
  every number of `science`, `system` and `world` is sourced (see No
  invented data, rule 3).
- A parallel pass (rayon) gives the same bytes at any thread count:
  combine results in a fixed order, never in a parallel sum, and test it
  on pools of different sizes (#1073).

## No invented data

Values have been made up in the past where the science was missing. For
Claude and every agent:

1. **Missing or thin science stops the work.** When a law, a constant or
   a range is needed and `docs/science/` does not cover it, or covers it
   too shallowly for the case, do the study first: search the
   literature, then create or extend the reference page (with its
   sources) before writing the code. A larger question gets a study in
   the [Wiki](https://github.com/cyboooooorg/map-generator/wiki), and the
   page cites it.
2. **Calibrate only when no data exists.** A calibrated value has a doc
   comment starting with `Calibration:` (what it was fitted against, how,
   a link to the page), a calibration section in its page saying what was
   searched and not found, and a line under its own heading in the pull
   request description.
3. **Every number in `science`, `system` and `world` is sourced,
   calibrated or a definition.** Its doc comment starts with `Source:`
   (the citation), `Calibration:` or `Definition:` (an exact definition
   or a unit conversion). A tier-1 test fails otherwise; in `system` and
   `world` it skips the test code (`*_tests.rs`, `tests.rs`,
   `#[cfg(test)]` modules and their files), whose seeds and grid sizes
   are not data. A decimal number written inside an expression needs a
   line comment with one of the three prefixes after it on its line, or
   right above its line or its statement, unless it is a plain number
   (0, ¼, ½, 1 to 4, 10, 100, 1000; `tools/guardrails/src/literals.rs`,
   #1261).
4. **Every page of `docs/science/` lists its references** under a
   non-empty `## Sources` heading. A tier-1 test fails otherwise; the
   pages exempted for now are listed, with why, in
   `tools/guardrails/src/science_pages.rs`.
5. `branch-reviewer` flags any new number that is neither sourced nor
   calibrated, in the engines too.

## Tests

Three tiers with budgets (the user's to change), split by
`.config/nextest.toml`:

| Tier | What | Where | Budget |
| --- | --- | --- | --- |
| 1. Unit | Laws, pure functions against published values, guardrails | Every test outside `crates/regression` | 2 min, 10 s per test |
| 2. Regression | Shared reference systems, contracts, determinism | `crates/regression` | 8 min |
| 3. Heavy | 15 km worlds, oracle, censuses, profiles | `#[ignore = "heavy: …"]` | None |

The budgets are measured locally. CI's runners vary by about 2×, so the
CI job gives tier 1 4 min (`TIER1_BUDGET` in `.github/workflows/ci.yml`).

Tier 1 also caps each test: a warning at 5 s, the test terminated (so
failed) at 10 s locally, and 20 s in CI (`slow-timeout` of the `tier1`
and `tier1-ci` profiles in `.config/nextest.toml`; the CI job selects
`tier1-ci` with `TIER1_PROFILE`). The cap is the user's to change, like
the budgets.

- `mise run ci` runs what the pipeline runs (format, clippy, tiers 1 and
  2 with their budgets, markdownlint, `docs:check`): run it before every
  pull request.
  `mise run web:check` covers the front-end; never run it in a worktree
  (no `npm ci` there on this machine).
- A change to a law drawn by a figure regenerates it with
  `mise run docs:figures`: CI fails on a stale figure.
- No test generates a system or a world other than the shared reference
  requests outside tier 3: tier-2 tests assert on the shared reference
  systems. Tier 2 may redraw a reference request (purity, the CLI's
  commands) where reading the shared references would cost more (the
  user's, 2026-12-11, #1271). One exception, the user's (2026-12-10,
  #1177): the world digest builds one world of a reference planet on a
  240 km grid in tier 2, so that a change of `world::build` forces its
  engine bump. A tier-1 test that would build one is marked
  `#[ignore = "heavy: …"]` (#1192).
- Expected values come from sources, not from the code. A test that pins
  the code's current output is allowed only in tier 2, as a regression
  net.
- Over a budget, or over tier 1's per-test cap, arbitrate: move a test to
  tier 3, merge it with another, reduce it or delete it. Never raise the
  cap for a test. `test-reviewer` proposes; the user decides when a budget
  is at stake.
- A pull request that changes what the engines produce pastes the output
  of the heavy run its change calls for in its description (oracle
  report, censuses), and never the full one unless both engines changed:
  - Neither a present state nor a world changes (the change only adds
    output, such as keyframes at other dates): no heavy run. The
    description pastes instead the comparison that shows it: the
    `system` reports of the reference requests against `main`'s, and
    the world digest unchanged in
    `crates/regression/data/engine-digests.csv`.
  - The system engine (or `science`) changed: `mise run test:heavy:system`,
    the full run without the heavy tests that only build a world from
    fixtures.
  - The world engine changed: `mise run test:heavy:world`, the full run
    without the heavy tests that only draw systems.
  - Both changed, or the change is not clearly in one: `mise run
    test:heavy`. The full run is also the daily one on `main`, with the
    reference retake (below).

  The two wrappers pass `-E` filters to `test:heavy` and keep its lock,
  class and reports; the oracle runs in both. A new heavy test runs in
  both until `mise.toml` excludes it from the wrapper it does not
  concern. The oracle is `the_world_census` (`crates/regression/tests/world_census.rs`):
  the engines' worlds per archetype, as distributions over its seeds.
  It asserts nothing on them, a report the user reads; besides a
  crash, it fails only when every case was refused. `test:heavy` ends
  with the lines of the report that differ from the committed
  `crates/regression/data/world-census.txt`, the report of `main` at its
  last retake: what changed in the worlds since, by this pull request
  and those merged in between, on the reference's platform. Each line
  gives the shift of its quartiles, in its unit and in interquartile
  ranges of the reference; `*` marks a shift past
  `WORLD_CENSUS_TOLERANCE` of them (`mise.toml`, the user's to fix),
  `!` a change of refusals or of seed counts or a line on one side
  only, `~` a rounding (#1478). It no
  longer runs the `legacy-final` binary (#1476).
- Tier 3 has no time budget but a generation-time gate: the oracle times
  each case's system draw and world on the process's CPU clock, one
  archetype after the other
  (`target/generation-time.csv`), and `guardrails generation-time`
  compares it to the committed
  `crates/regression/data/generation-time.csv`, per archetype, on the
  CPU time summed over its cases. `mise run test:heavy` only reports the
  ratios: beside the other sessions' work they move by more than the
  margin (#1454). `mise run test:heavy:gate` fails on an archetype past
  the reference by `GENERATION_TIME_MARGIN` (`mise.toml`, the user's to
  fix), on the reference's machine only. Both fail when the measure or
  the reference is missing (a filtered run that skips the oracle) and,
  on the reference's machine, when no case is compared; a case on one
  side only (a change that makes the oracle accept or refuse another
  seed) is left out with a warning. Another machine skips the comparison
  with a warning: the engines' bytes, so the seeds the oracle accepts,
  can differ between platforms (`engine-digests.csv`, #1263).
- A pull request does not retake the reference (#1454). Its heavy run
  (above) needs no quiet window (`mise run test:status`
  lists the runs going on on the machine, `mise run test:history` the
  past ones with the tests most often slow): it runs in macOS's
  utility class beside the other sessions' work, which goes on, waits
  for its turn while another heavy run is going on the machine, in any
  clone or worktree (two side by side took twice as long each, #1455,
  #1538), and is
  not run again after merging `main` unless the merge conflicted in an
  engine: the output pasted before the merge stands. A pull request that
  slows an archetype on purpose says so in its description. The
  reference is retaken on a branch from `main` that holds nothing else,
  with its own pull request, at most once a day, with the other sessions
  idle (only that run asks them for a window). That daily run is the
  full `mise run test:heavy` on `main`, the one that catches what the
  scoped runs of the pull requests skipped: `mise run test:heavy`,
  `mise run test:heavy:gate`, then `mise run test:heavy:reference`,
  which writes the times and the oracle's report. An
  archetype past the margin there is explained in that pull request (the
  merged change that moved it) before the reference is rewritten, or
  filed as a regression. The retake is due when `test:heavy` warns of
  cases on one side only, reports a ratio past the margin, or prints on
  `main` lines of the oracle's report that differ from the reference.

## Branches and pull requests

`main` holds what has been tested. `develop` is a test branch: `main` plus
the pull requests being tried, rebuilt from `main` at every cycle.

1. Every feature or fix gets its own branch from `main` (`feat/…`,
   `fix/…`, `docs/…`) and its own pull request into `main`.
2. Before trying a pull request, rebuild `develop` on the current `main`,
   then merge the pull request's branch into it, keeping the branch:

   ```bash
   git fetch origin
   git checkout -B develop origin/main
   git merge --no-ff origin/<branch>   # once per pull request still under test
   git push --force-with-lease origin develop
   ```

3. Test on `develop`. During the engine phase (no server), build
   `develop` and run the CLI on the oracle's seeds; deliver the oracle
   report and downscaled 2:1 projections of a few bodies, which the user
   looks at before approving the merge.
4. A change to make goes on the pull request's own branch, never on
   `develop`. Then start again from step 2.
5. Once it works on `develop`, merge the pull request into `main` (with
   the user's approval; GitHub then deletes its branch, see below) and
   reset `develop` to `main`:

   ```bash
   git fetch origin
   git push --force-with-lease origin origin/main:develop
   ```

Before opening a pull request, at the end of the branch:

1. Run `mise run ci`.
2. Run the end-of-branch agents in parallel, each given the branch and
   its spec or plan, not your conclusions:
   - `branch-reviewer`, always;
   - `test-reviewer`, when the branch adds or changes tests;
   - `science-coherence-checker`, when the branch touches
     `crates/science`, a law in an engine, `docs/science/` or a Wiki
     study;
   - `issue-auditor`, always, last, given the other reports and the
     draft PR text too.
3. Fix the findings on the branch, then re-run `mise run ci` (not a new
   review, unless a fix changes the design). File the issues the audit
   found missing (`issue-writer`), post its comments, put its closing
   keywords in the PR text.
4. Then open the pull request (`pr-shepherd`).

Rules that follow from it:

- A session never sits idle on a test run or on an approval. It first
  takes independent work, on its own branch from `main`. It stacks (a
  branch from the waiting pull request's branch, the one exception to
  step 1) only when the next step depends on that pull request, within
  its own track, and on one unmerged pull request at most. The stacked
  pull request has the waiting branch as its base (GitHub moves it to
  `main` when that one is merged), says "stacked on #N" in its
  description, is never merged before #N, and runs its heavy tests only
  once #N is merged. Never stack on another session's pull request.
- `develop` is rewritten at every cycle: never base a branch on it, never
  commit to it directly.
- Branches are merged into `develop` locally, with `git merge` and a push
  (step 2), never through GitHub: no pull request targets `develop`, and
  a pull request's base is never switched to it. The repository deletes
  a pull request's branch as soon as the pull request is merged
  ("Automatically delete head branches"), so a pull request merged into
  `develop` would delete a branch still under test.
- Several pull requests can be on `develop` at once: step 2 merges each
  of them again on top of the new `main`.
- Two sessions working at once tell each other before rebuilding
  `develop`, since a rebuild drops what the other merged into it.
- A pull request that conflicts with `main` is rebased (or `main` merged
  into it) on its own branch before step 2.
- Merge commits follow Conventional Commits too: git's default message
  (`Merge remote-tracking branch …`) fails the cocogitto check. Give each
  one a message such as `chore: merge main into fix/<branch>` or
  `chore: merge fix/<branch> (#123) into develop` (`git merge -m`), and
  merge pull requests into `main` with a conventional subject
  (`gh pr merge --merge --subject "feat(web): … (#123)"`).

## Backlog and issues

The backlog lives in the repository's GitHub issues (label `backlog`, plus
a theme label). `docs/backlog.md` keeps the legacy decisions and history.

- A new backlog item, or a review remark left for later, becomes an issue
  (`gh issue create --label backlog`).
- Place every new issue in the roadmap when filing it, so none is
  forgotten or goes stale outside the plan. The roadmap is #427; each
  track (T0 to T10) is a tracking issue whose sub-issues are its steps.
  - An issue that belongs to a track becomes a sub-issue of that track's
    tracking issue, and goes into its ordered list (`## Steps, in order`):

    ```bash
    id=$(gh api repos/{owner}/{repo}/issues/<n> --jq .id)
    gh api repos/{owner}/{repo}/issues/<track>/sub_issues -F sub_issue_id="$id"
    ```

  - An issue that waits on a track without belonging to it goes under
    `## Issues waiting on a track` in #427, with what it waits for. A
    large idea not scheduled yet goes under `## Later, not scheduled`.
  - A small, independent issue stays out of the roadmap: its theme label
    is enough, and it can be picked any time.
  - A new track gets its tracking issue, a row in #427's `## Tracks`
    table, a place in `## Order`, and becomes a sub-issue of #427.
  - An issue closed as not planned or as a duplicate leaves its track's
    list; one moved to another track moves in both places.
- A pull request that resolves an issue says so in its description with a
  closing keyword, one per issue (`Closes #123`, `Fixes #124`), so that
  GitHub closes the issue when the pull request is merged into `main`. A
  pull request that only advances an issue writes `Refs #123` instead.
  Commit footers may repeat them (`Closes: #123`).
- Comment on issues and pull requests whenever it helps the next reader:
  what was found, what was decided, why an issue stays open or is split,
  what a review left for later (with the follow-up issue's number).

## Subagents

`.claude/agents/` holds the subagents for the recurring tasks of this
repository, each with its model and effort fixed. Prefer them over generic
agents:

| Agent | Use it to | Model, effort |
| --- | --- | --- |
| `codebase-mapper` | Find interfaces with `file:line` before a plan | sonnet, medium |
| `repo-state-auditor` | Check branches, worktrees and PRs (read-only) | haiku, low |
| `science-fixer` | Port or fix one law in `science`, test first, on a `fix/` branch | opus, high |
| `branch-syncer` | Merge `main` into open branches and run `mise run ci` | sonnet, medium |
| `branch-reviewer` | Review a whole branch before its PR (read-only) | opus, high |
| `test-reviewer` | Check a branch's tests: tiers, duplicates, sources, budgets | sonnet, medium |
| `science-coherence-checker` | Check code, `docs/science` and Wiki agree before a PR | opus, high |
| `issue-auditor` | Check no issue was forgotten before a PR (read-only) | sonnet, medium |
| `develop-rebuilder` | Rebuild `develop` from `main` with the listed PRs | sonnet, low |
| `generation-profiler` | Time and profile generation before and after | sonnet, medium |
| `world-coherence-checker` | The oracle: a branch's worlds against the reference's, by distributions | sonnet, medium |
| `pr-shepherd` | Push, open the PR, watch CI, merge when approved | sonnet, low |
| `issue-writer` | File a backlog issue from a review remark | sonnet, medium |
| `develop-deployer` | Paused during the engine phase (no server) | sonnet, medium |
| `viewer-visual-check` | Paused during the engine phase (no viewer) | sonnet, medium |

The main session keeps what needs the conversation's context:

- design and spec discussions with the user;
- deciding to merge or push: `pr-shepherd` merges only when the request
  quotes the user's explicit approval for that pull request;
- warning the other sessions before `develop` is rebuilt, and agreeing on
  changes to the `timeline` contract and branch overlap;
- judging whether a change that alters the generated worlds is acceptable.

## Translating the science book

The French book is `docs/science/po/fr.po` (about 2 MB): never read it
whole, nor paste it into the context. Follow the "Translating" section of
`docs/science/README.md`, and fill entries through
[`tools/science-po`](tools/science-po/README.md): `export` an article to
JSON, along with each figure it links (`export images/<name>.svg`), have
one agent per article or figure fill it (sonnet), check its code blocks,
interface labels and link texts, and render each French figure to check
that no label overflows, then `merge` and `mise run docs:check`
(which runs `check`). One pull request per batch of articles, `Refs #1109`.

Render a figure with headless Chromium (Playwright's
`chrome-headless-shell --headless --screenshot`), then shrink it with
`sips -Z 800` before reading it: `sips` and `qlmanage` alone misplace SVG
text. The command is in "Rendering a figure" of
[`tools/science-po`](tools/science-po/README.md). To fix an entry already
merged, correct its JSON and rebuild `fr.po` from `main`; never
`msgattrib --only-file` with a hand-made PO.

## Context and token economy

Every turn resends the whole conversation, so a long context costs on every
turn that follows. A session of 992 turns reached 831k tokens of context
and reread 433M tokens from the cache.

### Images

- Never `Read` a full-resolution render in the main session: an image
  stays in the context until the session ends.
- When the main session must see an image itself, downscale a copy in the
  scratchpad first and read the copy:

  ```bash
  sips -Z 800 shot.png --out "$SCRATCH/shot-800.png"
  ```

### Large documents

`docs/backlog.md`, `docs/system-spec.md`, the design documents and many
`docs/science/*.md` pages are too large to read whole. Find the section
first (`grep -n '^#' <file>` or `grep -n '<term>'`), then read only that
range with an offset and a limit. The same goes for subagents. Studies
live in the [Wiki](https://github.com/cyboooooorg/map-generator/wiki).

### Implementation plans and reviews

The agents of `.claude/agents/` replace the generic workflows. When a plan
is executed with subagents (superpowers `subagent-driven-development` or
otherwise):

- implementers run on sonnet; opus only for a task the plan marks as hard
  (physics, formats, concurrency) or for `science-fixer`;
- no review subagent after each task: the implementer runs `mise run ci`,
  and the end-of-branch agents (Branches and pull requests) review the
  whole branch once, before the PR;
- after a fix following that review, re-run `mise run ci`, not a new full
  review, unless the fix changes the design;
- recon goes to `codebase-mapper`, never to `Explore` or `general-purpose`.

### Session length

One session per topic: once a PR is open or a topic is settled, tell the
user it is a good point for `/clear`. Past about 200k tokens of context,
suggest a `/compact` that keeps the decisions, the branch and the open
questions.
