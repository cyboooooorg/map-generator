# No soil or salt where water cannot be liquid (#1011): design

Issue: [#1011](https://github.com/cyboooooorg/map-generator/issues/1011).
Study: [Wiki study 50, § 3.7, "Water below the triple point"](https://github.com/cyboooooorg/map-generator/wiki/50-surface-layers#37-water-below-the-triple-point-issue-1011).
Reference pages: `docs/science/surface-layers.md` ("Material") and
`docs/science/precipitation.md` ("Where it runs"). Decision: user,
2026-12-06, option (B) of the study (decision 14).

## Problem

Below water's triple-point pressure, 611.657 Pa (IAPWS R10-06(2009),
Table 1; `science::water::TRIPLE_POINT_PRESSURE`), liquid water cannot
exist. The engines already draw no liquid sea there
(`boiling_temperature` is `None`, so `surface.liquid` is `None`), and
the frozen-sea share (#794) and the zonal water cycle (sublimation and
deposition on Mars: Whiteway et al. 2009; Richardson & Wilson 2002)
stand. But the world lays soil from the summer warmth index and salt
from a closed basin's `E > P` without reading whether liquid water can
stand at the surface: both need it.

## Decision

- The system engine publishes `Water::can_be_liquid`
  (`planet.water.can-be-liquid`), a traced bool: liquid water can stand
  at the surface. It is `boiling_temperature(p_s).is_some()`, the law
  `science::surface::liquid` already reads, so one code path decides
  both. Its causes: the surface pressure node. Recorded with the ocean
  share, once the climate is published (`record_ocean_share`); `None`
  before and on a body without a surface.
- `world::surface::Forcing` reads it (`None` reads as false). Where it
  is false the map lays no soil (the ground is regolith) and finds no
  closed-basin lake, so no salt: those cells go to regolith, or to rock
  where young lava claims them. Ice, the snowpack and the water cycle
  are unchanged.
- No new law or constant: the threshold is `science::water`'s.

## Effects (study 50 § 3.7, main 8579c850)

- Bodies below the triple point with water: MGS 19340 c (mars-like
  seed 2, 461 Pa), MGS 99401 d and e (default seed 15), MGS 85937 e
  (default seed 60). None has soil or salt today (seed 2: 0 % and 0 %;
  the others at 133-178 K), so no measured world changes.
- No tier-2 reference body with air is below the triple point (the
  airless ones are, with no water cycle): `PINNED_ICE`
  and the references' worlds do not move. The vegetation fit
  (`AI_HALF`, `AI_SLOPE`) is on Earth data, off the engine.
- The system's output gains a node: system `ENGINE_VERSION` 32
  (reserved with mapgen1 and mapgen3: 30 is #1014, 31 is #989). The
  world's rule changes: world `ENGINE_VERSION` 14.

## Changes

- `crates/timeline/src/planet.rs`: `Water::can_be_liquid:
  Option<Traced<bool>>`; fixtures.
- `crates/system/src/planet/codes.rs`: `WATER_CAN_BE_LIQUID`.
- `crates/system/src/planet/chain.rs` (`record_ocean_share`): record
  it; `water.rs`, `air.rs`: `None` until then.
- `crates/system/src/lib.rs`: system `ENGINE_VERSION` 32.
- `crates/world/src/surface/forcing.rs`: `Forcing::can_be_liquid`.
- `crates/world/src/surface/fields.rs`: no soil, no salt without it.
- `crates/world/src/lib.rs`: world `ENGINE_VERSION` 14.
- Tests: tier 1 in `system` (the flag on each side of the triple
  point, its cause), `world` (soil and salt refused; the forcing reads
  `None` as false); tier 2 contract that every reference surface
  publishes it, with the pressure as cause under an air.
- Docs: `docs/science/surface-layers.md`, `docs/science/precipitation.md`,
  `crates/system/README.md` where it lists the water fields.
