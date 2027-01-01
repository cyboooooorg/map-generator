# `regression`: tier-2 tests

The tier-2 regression suite (see `CLAUDE.md`, Tests): a few reference
systems generated once per run on a coarse grid, then statistics with
tolerances, contracts and determinism asserted on them. No test
generates a system or a world other than the shared reference requests
outside tier 3; tier 2 may redraw a reference request (purity, the CLI's
commands) where reading the shared references would cost more (#1271):
`generation_is_pure_within_a_run` and
`the_census_path_reads_what_generation_gives` in `tests/planets.rs`
and each test of
`tests/cli.rs`, since `regression::references()` costs about 350 s per
nextest process (#785). The world digest's 240 km world stays an
exception the user granted (#1177).

Test-only: it may depend on every engine, which a domain crate may not,
even as a dev-dependency. Budget: 8 minutes on CI.

`tests/planets.rs` holds one test, `the_reference_planets`, whose named
sub-checks share one generation of the references (`system::generate_with`;
nextest runs each test in its own process, and each process that calls
`references()` draws and models the eight systems again): the pinned
digests of what the engines produce and the purity of the generation
(reference 1 generated again with `planet::Chain`, same digest and
timelines; a failure names the first differing body and field, as a
JSON pointer), one sub-seed per drawn value (reference 1 with its host
asked for the mass it drew, same digest, #1269), the escape census's path
(every reference drawn again with `draw_with` and each planet modelled,
without the moons: the same star mass and temperature, and each planet's
trial mass, orbit and radius, as `generate_with`'s (#1391)), `generate`'s
timelines
as `adapters::run_world` reads them (one per
body, star first, body seeds, one keyframe at the present, the star's
one per marked date too), every
placement modelled with a
valid state, unique trial seeds, reference 7's asked `earth-like` placed
with a surface (the archetype's promise), the obliquity the chain read
equal to the placement's, the draw's class equal to the state's (the
chain carried by every placement, the draw's class node citing the
chain's, one obliquity node per planet with a surface) and
the planets' class, liquid, biosphere and temperature pinned, the
living planets' stage, the boil-off leaving references 6 and 8's
stripped planets bare, the settled CO2 the bare air's plus its
`planet.climate.air.co2-change` step (#1265), and a planet at another
date (`a_planet_at_a_date`, #1526, on reference 7): `system::planet_at`
at the present gives every planet's present keyframe value for value; at
an earlier date the closest planet's flux follows the star's luminosity
(`science::stellar`) and a planet with an envelope has its spin braked
up to that date; the star, a moon and an unplaced planet are refused. The
star has a keyframe per marked date
(`the_star_has_a_keyframe_per_marked_date`, issue 1526): `marked_dates`
plus the present, `system::star_at` giving the same values and refusing
a date outside its main sequence.

The digests live in `data/engine-digests.csv`, each line with its engine
version (#1177): `system`, one digest per reference system over its drawn
values and every keyframe state (canonical JSON, reals to 9 digits, no
node ids), the earth-like reference's (7th) digest also folding in the
state of its first planet at the star's first marked date besides the
present (`system::planet_at`, which the present's keyframes do not run, and
whose keyframes the cache keeps keyed on the engine version alone), and
`world`, the encoded bytes of the world `world::build` lays for the first
reference planet under plate tectonics and a sea, on a 240 km grid (the
one world tier 2 builds, an exception the user granted on 2026-12-10).
The check fails on any change of output, and prints the
lines to paste. `mise run engine:digests` (in `mise run ci` and CI)
compares the file with `origin/main`'s and fails when a digest changed
without its engine version raised (a system bump also covers the world
digest), since the caches are keyed on the versions alone. Each engine
has one line per platform (`std::env::consts::OS`): macOS and Linux's
libm differ by an ulp in places (the first Linux run moved reference 7
and the world). Each platform checks its own lines; CI checks Linux's and
prints them on a failure, to paste after a change made on macOS.
The same world, built once per process (`regression::reference_world`),
also checks that two export widths agree (#381, #1267,
`two_export_widths_agree`): the area means of 96- and 384-pixel rasters
match the grid's, and the 384-pixel share above zero, within three
standard deviations of the projection's sampling.

`tests/relief.rs` holds one test, `the_reference_reliefs` (about 30 s
in debug): it lays the relief (`world::relief::generate`, 60 km cells)
of every reference planet with a surface once, then checks Earth's
hypsometry and Hurst exponent on the wet plate-tectonics planets
(reference 7's `earth-like`), Venus's unimodality on the dry, solid,
episodic ones (reference 5's rocky b; the molten runaways and steam
world of references 6 and 8 are left out), the storage range on all,
and the determinism of the plate path. The censuses with no reference
analogue stay in `crates/world/tests/relief_heavy.rs` (tier 3).

`tests/contracts.rs` checks the reference seeds and a pinned system id.

`tests/climate_census.rs` holds the heavy climate censuses (tier 3,
ignored by default, run by `mise run test:heavy`). On the 15 km worlds
of the reference planets: the coast factors, the land and sea rain
against GPCP (Adler et al. 2018) and Earth's equal-latitude ratios, the
Köppen classes and the surface layers against Earth. They generate
their own worlds, which tier 3 allows. `the_mars_like_snowfall_census`
lays no world: it draws the systems of the twelve Mars-like seeds of
the #979 oracle and prints each one's zonal snowfall against Earth's
cold end (study 50 § 2.6, #983); it asserts that each has a surface and
none an ice lid (#985).

`tests/escape_census.rs` (tier 3) draws the census of Wiki study 75
(#1151): the 14 archetypes over seeds 1 to 100, plus `super-earth` and
`mini-neptune` over seeds 101 to 600, about 2 400 systems, each drawn
with its planets modelled but neither its moons nor its timelines
(#1387, #1390; about 3 820 s on an Apple M1 Pro within a full
`mise run test:heavy`). It asserts that at most 3 % of the drawn
planets of 0.5 to 1.4 M☉ hosts within 30 d fall inside the hot-Neptune desert of
Castro-González et al. 2024, and that the radius valley's slope and
centre stay near Petigura et al. 2022's (bounds chosen by the user,
study 75, Decisions).

`tests/erosion_census.rs` (tier 3, #635) fits the erodibility table on
the earth-like reference world, then builds the oracle's cases at
15 km (the planet archetypes `ARCHETYPES`, the seeds and the cell of
`src/oracle/`) on six cores, each relief drawn once and eroded on a
copy (#1362), and prints the
hypsometry, lakes, closed basins and hollows before and after the pass. It
asserts that every `earth-like` seed is built and eroded by the pass, and that
their median hollows that hold their water cover Earth's share at its depth,
within 26 % (#1433, #1582).

Both censuses run their cases through `regression::in_order`, on a rayon
pool of six threads that their draws' and worlds' own rayon passes share,
so neither uses more than six cores (#1390).

`tests/keyframe_thresholds.rs` (tier 3, #1526, #1546) is the calibration
report of the keyframe thresholds (Wiki study 105): for the kept
thresholds (`system::KEYFRAME_THRESHOLDS`) and four candidates, on nine
intervals between marked dates of each reference star (the present's and
eight spread along the marks), every planet computed at both ends and at
the middle (`system::planet_at`), and what a straight line between the
ends gets wrong at the middle (surface temperature, pressure, flux, XUV
light) with the mass lost across the interval. An error past 0.1 K and
past a quarter of the move between the ends is printed apart, as a jump
of the planet itself (#1549). It asserts nothing on the errors, a report
read to choose the thresholds
(`mise run test:heavy -- -E 'test(the_keyframe_thresholds_report)'
--success-output final`, about 10 min on six cores); it fails only when
every case was refused.

`tests/chain_far_from_present.rs` (tier 3, #1528) is the report of the
planet chain at dates no drawn present has: every planet of the eight
shared references through `system::planet_at` at its star's first marked
date (the ZAMS), the second, the present, the last before the end and
the end (the main sequence's, or the tables' 20 Gyr), one line per planet
and date with the refusal's code or the age-dependent outputs (radius,
mass, the three heats, spin, flux, XUV, and for a planet with a surface
its temperature, pressure, regime, core, oldest surface, life and
impacts). A value that is not finite or is negative where it cannot be,
or a surface older than its date, is marked `!!`. It asserts nothing on
the values, a report read to find the laws that extrapolate
(`mise run test:heavy -- -E 'test(the_planet_chain_far_from_the_present)'
--success-output final`, about 1 min); it fails only when every case was
refused.

`tests/moons_census.rs` (tier 3, #1296) draws free seeds 1 to 32 and
the `jupiter-like`, `saturn-like` and `uranus-like` archetypes over seeds
1 to 8, and prints the giants' moons per class, the share of adjacent
pairs in 2:1, the dominant chains and the synchronous moons against the
Solar System's, and the captured Triton-like moons; it asserts that some
giant has moons and some ice giant captured one (the per-capture checks,
mass ratio, axis, circular orbit, no regular moon past a third of the
axis, run on every capture drawn).
Its `asked_moon_archetypes` (#1095, heavy, ignored) asks each of the seven
moon archetypes, and the three Galilean ones together, over seeds 1 to 8:
each moon is found by its archetype, round a host of the archetype's
host, inside the table's ranges, with an input radiogenic leaf of 0 dex,
and a retrograde `triton-like`.

`tests/cli.rs` runs the `map-generator system` command through the
library (`report`, `explain`, `dispatch`) on reference 1's inputs only:
the report's shape and `--explain`. Reference 1's planets are giants
only, but it solves its moons' climates (#1296): each test generates it
(about 2.5 s in debug, #1296) rather than read `references()`, which
would cost each test's process the eight systems.
The `body_at` checks (#1526) are in `tests/planets.rs`
(`a_body_at_a_date`: reference 7 and clones of its draw, no draw of its
own, ending with the command, which draws once); here only the refusal of a
bad body and the parsing of `--body`/`--date`, which draw nothing.
`src/files.rs` reads the files a test left under a temp root.

`src/oracle/` and `tests/world_census.rs` hold the oracle (#865, tier
3). The module has the statistics (weighted quantiles, quartiles), the
per-seed sample builder, and the cases (`ARCHETYPES`, `SEEDS`, `CELL`)
the erosion census shares, and the oracle's own `MOON_ARCHETYPES` and
`oracle_seeds`; its unit tests, on hand-built arrays and a hand-built
six-cell world (#1477), run in tier 2 with the crate.
`the_world_census` builds the world, on the default grid
(`world::default_cell`: 15 km, finer under the Moon's radius, #1654), of
seven rocky archetypes, then of the asked moon of `titan-like`,
`triton-like` (#1486: the first has a sea of hydrocarbons),
`europa-like`, `ganymede-like` and `enceladus-like` (#1604: ice crusts;
each moon asks its host giant too), over seeds 1 to 32 (1 to 16 for
`earth-like` and `super-earth`, which are three quarters of its time, #1061)
and prints, per archetype, the quartiles over the seeds of the land share, the
relief shape, the land heights, the temperatures and the share of each biome;
it asserts nothing on them, and fails only on a crash or when every case was
refused (a refusal is counted). The archetypes run one after the other. Its
last sections, `drawn moons, sea of <liquid>`, hold the other moons of the
systems it drew that have a sea, by the sea's liquid (the kind the system
engine publishes, lava left out), with n counting moons: no archetype asks for
a moon with a nitrogen sea (#1503). Their worlds are built outside the cases'
clocks.

It writes the same report, without the times, to
`target/world-census.txt`. `data/world-census.txt` is the report of
`main`, retaken with the time reference: `mise run test:heavy` ends
with the lines that differ, which is what changed in the
worlds since that retake, by the pull request and those merged in
between: each with the shift of its quartiles, in its unit and in
interquartile ranges of the reference, and marked `*` past
`WORLD_CENSUS_TOLERANCE` of them (`mise.toml`, the user's to fix;
`guardrails world-census`, #1478, marks in
[`tools/guardrails`](../../tools/guardrails/README.md)).
The report is the reference machine's: on
another platform the engines' bytes, so the lines, may differ (#1263).

Until #1476 the oracle also ran the `legacy-final` binary on the same
cases and compared the two sides (Cliff's delta, Anderson-Darling,
a legacy-to-named biome mapping). The two generators had drifted apart
on nearly every line (101 of 137 with a large delta on 2026-12-24), the
legacy is not a target, and its side cost about 16 min of a 70 min
oracle: it was dropped. The code is in the history before #1476.

The oracle also times each accepted case's system draw (`generate_with`)
and world (`world::build`) on the process's CPU clock, one archetype after
the other so that only that case runs, with the wall time next to it
(#866; `src/oracle/timing.rs`, through the `cpu-time` crate since the
workspace forbids `unsafe`). The clock's unit test lives in this crate,
so it runs in tier 2: the domain crates may not read a clock. The oracle
prints the median and max CPU per archetype and writes
`target/generation-time.csv` (machine and commit, then
`archetype,seed,step,cpu_s,wall_s`). `mise run test:heavy` then runs
`guardrails generation-time` against `data/generation-time.csv`, per
archetype, on the CPU time summed over the cases both files have. It
only reports the ratios; `mise run test:heavy:gate` holds the same
measure to the margin `GENERATION_TIME_MARGIN`.

A pull request does not retake the reference, and its heavy run needs
no quiet window (#1454). The run is scoped to the engine the pull request
touches: `mise run test:heavy:system` or `mise run test:heavy:world`
(the oracle runs in both), none when no present state and no world
changes, the full `test:heavy` for both engines and once a day on `main`
with the reference retake. Measured on an Apple M1 Pro, 2026-12-23, on
70c8d50c:

- A heavy run makes another session's tier 1 fail its 10 s per-test cap
  (27 s and a slowest test of 2.1 s when idle; a timeout beside four
  heavy tests, also under `nice -n 19` and with `RAYON_NUM_THREADS` at 1
  or 2). Under `taskpolicy -c utility` the same tier 1 passed in 39 s,
  its slowest test at 4.5 s; beside a whole heavy run it passed in
  54.5 s, two tests past 5 s. `test:heavy` therefore runs in that class.
- Two heavy runs side by side took 4 h 02 and 4 h 06 (2026-12-24,
  6b797d27, the second without the escape census), against 103 to
  128 min for one alone. `test:heavy` therefore holds a lock
  (`heavy-run.lock` in `${XDG_CACHE_HOME:-~/.cache}/map-generator`,
  `lockf`) and a second run waits for the first to end (#1455), from
  any clone or worktree on the machine: beside the run log, two clones
  each took their own lock and ran side by side for more than 3 h 15
  (2026-12-28, #1538).
- One run of 70c8d50c, beside the other sessions' work, took 103 min against
  74 idle, and every archetype's CPU time came out 14 to 27 % above the
  reference of the same commit, one past the margin of 25 %. So the
  gate cannot fail a pull request's run: it reports there.
- In the order of the binaries, on four slots, the oracle started
  35 min into the run and ended it alone: 98 min (2026-12-24, d729bedf)
  and 82 min on an idle machine (another branch's
  engines, 8b269a5b). The `heavy` profile
  therefore starts the oracle and the escape census first
  (`priority`, `.config/nextest.toml`): 74 min under a load of 22
  (3fa5bf1f), both ending near 70 min. The oracle then shares the
  machine with three tests from start to end, so its CPU times read
  higher against a reference taken before this change (#1455).

The reference is retaken on a branch from `main` that holds nothing
else, with its own pull request, at most once a day, with the other
sessions idle: `mise run test:heavy`, `mise run test:heavy:gate`, then
`mise run test:heavy:reference` (the times and the oracle's report). An
archetype past the margin is
explained in that pull request, or filed as a regression, before the
reference is rewritten.

## Ports

None.

## Dependencies

Every engine, `adapters`, and `map-generator` (the CLI's library) for
`tests/cli.rs`.

The direction of dependencies is checked by `tools/guardrails`
(`mise run test:tier1`). See the [architecture rewrite design](../../docs/superpowers/specs/2026-11-20-architecture-rewrite-design.md),
section Guardrails > Tests.
