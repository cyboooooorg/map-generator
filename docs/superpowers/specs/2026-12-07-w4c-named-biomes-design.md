# W4c: named biomes (#863), short design

## Intent

T0 (#602) promises a named biome per cell for labels and legends; the
legacy oracle (#865) needs it to compare worlds through a
legacy-to-named mapping. The biome is a name for what the climate class
(W4a) and the surface layers (W4b) already say, not a new model.
Study: [Wiki 61](https://github.com/cyboooooorg/map-generator/wiki/61-named-biomes);
page: `docs/science/biomes.md`.

## Goals, non-goals, anti-goals

- Goal: one categorical field `surface.biome`, codes 0-20, with its PNG
  ramp, legend labels and English names in `adapters`.
- Non-goals: lakes, rivers, shores, wetlands, mountains (no layer for
  them); frost plains (wait for #818); sand (#924).
- Anti-goals: no legacy rule or threshold; no number of our own; no
  second computation of a class or a material: the biome reads the
  values the other fields store.

## Approaches

- **A, chosen by the user (2026-12-07)**: Köppen formations after
  Bailey (1980), overridden by the surface layers; bare under 0.1 cover
  (IGBP "Barren").
- B: one biome per Köppen class: `climate.koppen` renamed.
- C: Whittaker on annual temperature and precipitation: a second
  classification of the climate, in conflict with Köppen.

## Decided

- The 21 codes and their rules: study 61 § 5 and the page's table.
- The four temperate and continental forests stay apart (15-18).
- BW land is a desert with or without plants.
- Plain-word names for non-Earth surfaces (hydrocarbon sea, nitrogen
  sea, lava sea, lava flows, regolith plain, salt flat).
- The legacy-to-named mapping of study 61 § 6 for #865.
- World engine 16 (reserved with mapgen1 and mapgen3 on 2026-12-07).

## Where it goes

- `science::biome`: `Biome` (codes, `ALL`, `code`, `from_code`), the
  land rule `land(material, class, cover)` with `BARE_COVER = 0.1`
  (`Source:` IGBP), and the formation of each class.
- `world::surface::biomes`: the field from the stored `surface.liquid`,
  `climate.sea-ice`, `surface.material`, `climate.koppen` and
  `surface.vegetation`, inserted by `world::build` after the others.
- `adapters`: `text::biome` (names), `Ramp::biome`, `ramp_for`.
- `cli`: legend labels and the help's field list.
- Tests: tier 1 for the rule (every class, every material, the
  threshold) and the field; tier 2 on the shared references (every cell
  of the reference worlds has a biome consistent with its layers);
  tier 3 census of the share of each biome per archetype.

## Left to the builder

- The colours (a display choice): Beck et al.'s colour of a
  representative class for each formation, the liquid, sea-ice and
  material colours for the rest.
- Sand follows the soil rules until #924 lays it.
