# `catalogue`: inputs and caches

Stores the inputs of each system, the only source of truth, and caches
everything regenerated from them (timelines, keyframes, worlds) with
the eviction policy. A cache is invalidated by the engine version, never
migrated; only the inputs carry a schema version.

## Identity

A system's id is assigned once, when it is created, and stored with its
inputs: it is never recomputed, so a change of the `Inputs` schema (a
migration, a renamed field) leaves stored systems and their caches where
they are. `StoredSystem::new(inputs, engine)` gives a new system the id
`SystemId::of(&inputs)`, the FNV-1a 64 hash (`timeline::fnv1a64`) of the
inputs' JSON, shown as 16 hex digits. Inputs are hashed as given,
defaults unresolved: `present: None` (draw the age) differs from a fixed
date. A system's MGS number is not a key (it can collide).

`resolve(&repo, &inputs)` gives the id of inputs and whether they are
stored: the stored system's id when it holds equal inputs, so a rerun
finds its caches (equal inputs are one system), else the id a new
system gets. It refuses an id held by
other inputs (`CatalogueError::IdTaken`). After an `Inputs` migration a
migrated system keeps its old id, so rerunning its new inputs makes a
second system; an inputs-to-id index can come with the first migration
(#941).

`StoredSystem` holds the id, the inputs and the engine version that first
generated them (read by nothing yet, kept as a trace for a future
migration notice); a repository refuses an unknown inputs schema
(`CatalogueError::UnknownSchema`) on `get`.

## Error codes

`CatalogueError` displays a code with named parameters ([format](../timeline/README.md#error-codes)).

| Code | Parameters | When |
| --- | --- | --- |
| `catalogue.unknown-schema` | `found`, `expected` | Stored inputs of a schema this build does not read |
| `catalogue.bad-id` | `text` (quoted) | Text that is not a system id |
| `catalogue.id-taken` | `id` | New inputs whose id a stored system with other inputs holds |

## Ports

- `SystemRepository`: `put` and `get` of stored systems. `put` replaces
  what the id held: store new inputs under the id `resolve` returns.
- `TimelineCache`: the timelines of a system for an engine version.
- `KeyframeCache`: one body's keyframe at a date by `KeyframeKey`
  (system, body, the date's bits `Gyr.0.to_bits()`, system engine
  version): an exact key, no rounding.
- `WorldCache`: a world by `WorldKey` (system, body, the bits of the date
  of its state, grid `n` after the cap, system engine version, world
  engine version). It has an associated `World` type because this crate
  cannot name
  `world::World`; the adapter fixes it.

`SystemIndex` (the SQLite read model) comes with the server, track T10.

## Invalidation and eviction

A cache entry of another engine version is a miss and is dropped at the
next eviction; nothing is migrated. `evict(entries, current, budget)`
(`current` is `Engines`: the system and the world engine versions; a
world is current when both match) is pure: it returns the keys to
delete, stale engine versions first, then the least recently used (by a
logical tick, never the wall clock) until the total fits `budget` bytes.
`DEFAULT_BUDGET` is 2 GiB; the store takes the budget at
construction and the CLI exposes it as `--cache-budget`.

## Dependencies

`system` (the inputs type), `timeline`.

The direction of dependencies is checked by `tools/guardrails`
(`mise run test:tier1`). See the [architecture rewrite design](../../docs/superpowers/specs/2026-11-20-architecture-rewrite-design.md),
section Architecture > Catalogue and storage.
