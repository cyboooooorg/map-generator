# Soil only where the ground thaws (#992): design

Issue: [#992](https://github.com/cyboooooorg/map-generator/issues/992).
Study: [Wiki study 50, § 3.4, "Soil or regolith on a cold world"](https://github.com/cyboooooorg/map-generator/wiki/50-surface-layers#soil-or-regolith-on-a-cold-world-issue-992).
Reference page: `docs/science/surface-layers.md`, "Regolith and rock"
and "Material". Decision: user, 2026-12-06, option (a) of the study.

## Problem

`world::surface::layers` lays soil on every land cell that is neither
ice, salt nor rock as soon as the body has a water cycle
(`rain.is_some()`). The rule reads nothing of the cell. Since #979
sublimates the snowpack, the Mars-like land freed of ice is soil on
every seed (0 % regolith), where legacy and the planetary usage give
regolith.

## Decision

Soil where the cell's summer warmth index (SWI, the sum of the season
steps' mean temperatures above 0 °C, already computed for the
vegetation) is above 0, that is where at least one step's mean is above
the melting point; regolith elsewhere. A body with no water cycle keeps
regolith everywhere. Ice, salt and rock keep their order and their
claim.

- 0 °C is the melting point (a definition).
- Taking it on the mean of a season step, not on warm days, is a
  calibration: a cell whose monthly mean stays below 0 °C can still
  thaw on warm days (Hopkins et al. 2006) and form soil by thin films
  (University Valley, Tamppari et al.). The page says so under "Where it
  departs from the science".

No new constant: the rule reads `Year::swi`, the same value the
vegetation's cold limit reads, so one code path gives both.

## Effects (study 50 § 3.4, main 6d8d357c)

- Mars-like seeds 1-12: soil becomes regolith on ten seeds; soil stays
  on about 31 % of the land of seed 2 and 60 % of seed 6.
- Earth-like reference (seed 7): about 5 % of its soil (4 % of its
  land) becomes regolith.
- After #985 pinned the Mars-like composition (main 1c21f441, system
  engine 28), the twelve Mars-like seeds have regolith on 74.5-99.9 %
  of their land and soil on 0-2.1 %: seeds 2 and 6 no longer thaw.
- Ice is unchanged, so tier 2's `PINNED_ICE` does not move. The cells
  that turn to regolith have SWI 0, where the cold limit of the
  vegetation is already 0, so the vegetation field does not move, and
  the vegetation fit (`AI_HALF`, `AI_SLOPE`, fitted on Earth data off
  the engine) is untouched.

## Changes

- `crates/world/src/surface/fields.rs`: the ground of a cell is soil
  when its `Year::swi > 0`, regolith otherwise; doc comment of
  `layers`.
- `crates/world/src/lib.rs`: world `ENGINE_VERSION` 13.
- Test in `fields_tests.rs`: land that never thaws is regolith, land
  with one thawed step is soil, under a water cycle.
- Tier-3 census: `the_surface_census` prints the regolith share of
  land; a Mars-like material census prints, per seed, the shares of
  ice, soil, regolith, rock and salt.
- Docs: `docs/science/surface-layers.md` ("Short answer", "Regolith
  and rock", "Material", "What we do not know", "Where it departs from
  the science", "The Mars-like check", Sources); study 50 § 3.4
  decision line.
