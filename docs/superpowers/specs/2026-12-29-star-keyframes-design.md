# Star keyframes at the draw, a body at a date from the CLI (#1526, PR 3)

Approved by the user on 2026-12-29. Third and last pull request of #1526
(track T4, #606), after #1530 (`system::planet_at`), #1547 and #1551
(`system::marked_dates`, `KEYFRAME_THRESHOLDS`).

## Intent

T5, T6 and T7 wait for keyframes before and after the present. The engine
can already compute a planet at a date and knows the dates at which a
star's light has moved enough; nothing emits or exposes them yet. This
pull request emits the star's keyframes at the draw and lets the CLI ask
for one body at one date, cached.

## Goals

1. `system::generate` gives the star's timeline one keyframe per date of
   `marked_dates(mass, metallicity, KEYFRAME_THRESHOLDS)` plus the
   present, each with its interior profile. The present keeps its state.
   Planets and moons keep their single present keyframe.
2. The horizon is a definition: the ZAMS to the end of the main sequence
   or of the stellar tables (20 Gyr). `marked_dates` already spans it.
3. `map-generator system … --body <body> --date <Gyr>` (the body as
   `world`'s `--body`: `b`, `A` for the star) prints that body's
   keyframe at that date; with `--cross-sections DIR` it exports its
   cross-section at that date. A planet goes through `system::planet_at`;
   the star through a new public `system::star_at` (the path of
   `star::at`, the one that makes its keyframes). Any date inside the
   horizon is accepted and computed exactly, not snapped to a marked date.
4. A planet's keyframe at a date is cached, one file per keyframe:
   `cache/<engine>/<id>/keyframes/<body>/<bits of the date>.json`, behind
   a new `KeyframeCache` port in `catalogue`. The engine version in the
   path invalidates it; the eviction learns the form. The command stores
   as `world` does: with a given `--seed`, the inputs, the timelines and
   the keyframe, and a later hit needs no draw; a drawn seed stores
   nothing. A miss draws again (the draw and its trace are not stored), then
   computes the body. The star at a date is cached like a planet's, by the
   same code path.
5. The system engine version is raised (the number asked to mapgen1 and
   mapgen3); the digests of `engine-digests.csv` follow.
6. `marked_dates` returns an error, not a `debug_assert!`, for a
   threshold that is zero, negative or not a number. Positive infinity
   stays allowed: it means "never mark on this rule", which the
   calibration report's candidates use.
7. The architecture design document is corrected: the engine computes
   the star's main-sequence life at the draw and each body's present, a
   body at another date on demand; the thresholds table becomes the four
   rules of `KEYFRAME_THRESHOLDS` with a link to
   `docs/science/keyframes.md`; the minimum and maximum spacing go; the
   horizon is goal 2. Thresholds on a body's own quantities are noted as
   left to T5 and T7 (#1536, #1549).
8. A tier-1 test compares the corona boundaries of `history(date)` with
   those of `history(end)` for a star that gains its corona late. If
   they differ, it is reported to the user, not fixed here.

## Non-goals

- Moons at a date (#1527): still refused.
- The day of an asked Earth or Mars at another date (#1534): its own
  pull request, after #1535. `docs/science/keyframes.md` states the
  limit (the measured day at every date).
- A planet's own events between or on marked dates (#1549, T5).
  `StarState` holds no XUV and no corona, so the star needs one keyframe
  at the date its corona lights; this pull request documents which side
  `planet_at` returns at that exact date and comments on #1549.
- A world at a date, epochs, interpolation by a reader (#314).
- Thresholds as a CLI option: nobody asked for one.

## Anti-goals

- A second code path for the star at a date: keyframes and `star_at`
  both go through `star::at`.
- A body's keyframe inserted into `timelines.json`: a world's cache key
  holds the keyframe's index, so an insertion would shift the present
  and serve a stale world.

## Approaches

- **Interior profile at every star keyframe (chosen)** against the
  present only. Measured on references 4, 5 and 6: a star keyframe is 11
  to 13 kB, about 9 kB of it the profile; 127 to 408 dates give 1.4 to
  2.7 MB per system, built in 1 to 3 ms after 4 to 220 ms of
  `marked_dates`. The present-only form saved 80 % of the size but left
  no cross-section of the star at another date without a recomputation
  and a second meaning of `None`. The user chose the cross-section.
- **One `timelines.json` (chosen)** against one file per star keyframe.
  The star's keyframes are made, read (interpolation, history) and
  invalidated together; 100 to 400 files per system would need a new
  `TimelineCache` port and a non-atomic write. The time to read the
  larger file back is measured in the pull request; if it is bad, the
  star's timeline moves to its own file.
- **A cache file per on-demand keyframe (chosen)** against inserting
  into the body's timeline: see Anti-goals.

## Contract

No type of `timeline` changes. The content does: the star's timeline has
100 to 400 keyframes and its present is no longer at index 0. The other
sessions were told before the code. The by-index readers of a star's
timeline move to `present_keyframe()`: found by mapgen2 and mapgen3,
the tier-2 tests that loop over every
timeline in `crates/regression/tests/cli.rs` (near lines 77 to 110) and
`crates/regression/tests/planets.rs` (near lines 972 to 995). Their
claim "every timeline has one keyframe, at the present" becomes: a
planet's or a moon's has one, at the present; the star's has its marked
dates and the present, and its present keyframe is validated.

## Tests

- Tier 1: the thresholds' error; the corona boundaries (goal 8).
- Tier 2, on the shared references: the star's dates are those of
  `marked_dates` plus the present; the present's state is unchanged; the
  digests change with the version. The CLI's `--body --date` twice, the
  second served by the cache.

## Documentation

`docs/science/keyframes.md` and its `fr.po`, the READMEs of `system`
(at its 300-line limit: a line added frees one), `catalogue`, the store
and the CLI, the CLI's help, the architecture design document.

## Left to the builder

- The file name's encoding of a date and of a body, in the style of
  `adapters/src/store/paths.rs`.
- Whether `--body --date` stores for a drawn seed: follow `run_world`'s
  `request.store` rule.
- To check first: the handoff counts 408 dates for the 2.00 M☉
  reference, the probe 209. Settled: 209 was measured with a drawn
  metallicity; with the reference requests' pinned metallicity 0.0 the
  counts are 408 for 2.0 M☉, 391 for 1.588, 140 for 1.0 and 127 for 0.3
  (they agree with `docs/science/keyframes.md`).
