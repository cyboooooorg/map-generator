# Which biome is it: forest, steppe, ice sheet or hydrocarbon sea?

Seen from: the map's named biome, cell by cell, once W4c (issue #863)
derives it from the climate class of
[What climate class is it?](climate-classes.md) and the layers of
[What covers the ground?](surface-layers.md). The study behind this
page is
[Wiki study 61](https://github.com/cyboooooorg/map-generator/wiki/61-named-biomes).
[In the app](#in-the-app) says what the map does with it.

## Short answer

A legend wants a word for each place: forest, steppe, tundra, salt
flat. The map already knows the place's climate class and what covers
its ground, so the biome is a name for what those two say, not a new
model. Köppen drew his climate classes after the vegetation zones, and
Bailey (1980) gives each of his ecoregion divisions a Köppen type and
its vegetation: tundra for ET, boreal forest for Dfc, sclerophyll forest
for Csa, savanna for Aw. The map takes those formations. What the ground
says comes first: an ice sheet, a salt flat, young lava, regolith, or
bare ground where plants cover less than a tenth of it, the "Barren"
limit of the MODIS land-cover legend. Seas are named by their liquid:
water, hydrocarbons, nitrogen or lava.

## The science

### Climate classes drawn after vegetation

Köppen built his classification to follow the vegetation zones, and the
current version keeps the names: Beck et al. (2023) call Af
"rainforest", Aw "savannah", BW "desert", BS "steppe", ET "tundra" and
EF "frost".

### Bailey's divisions

Bailey (1980) splits the United States into ecoregion domains and
divisions, "based largely on Koppen's classification". Each division
names its Köppen type and its natural vegetation:

| Division | Köppen | Vegetation |
| --- | --- | --- |
| Tundra | ET | grasses, sedges, lichens, willow shrubs |
| Subarctic | Dfc | boreal needleleaf forest |
| Warm continental | Dfb | needleleaf and mixed forest |
| Hot continental | Dfa | winter deciduous broadleaf forest |
| Subtropical | Cfa | forest |
| Marine | Cfb | needleleaf forest |
| Mediterranean | Csa | sclerophyll forest of hard-leaved trees and shrubs |
| Steppe | BSk | steppe, shortgrass prairie, semidesert |
| Desert | BW | dry desert, almost negligible ground cover |
| Savanna | Aw | tropical savanna |
| Rainforest | Af | rainforest |

Bailey (1989) extends the divisions to the continents (not read: the
fetch was refused). Each 1980
division names the one Köppen type found in the United States; the map
has thirty, so it extends each division to the classes that share the
letters it is keyed on (study 61, § 2.3), a choice of the project.

### Bare ground

The MODIS land-cover legend (Sulla-Menashe & Friedl 2022, Table 3,
the IGBP classes) calls land "Barren" when it has "less than 10%
vegetation", and has classes of their own for "Permanent Snow and Ice"
and "Water Bodies". The FAO LCCS legends of the same guide use the same
10 %.

### Surfaces Earth lacks

The IAU's descriptor terms name features by their look: *mare* is, on
Titan, "large expanses of dark materials thought to be liquid
hydrocarbons", *fluctus* is "flow terrain", *planitia* a "low plain".
They name features, not places on a map, and there is no term for a
frost plain. The map names what its layers hold in plain words.

### What we do not know

- No published rule extends Bailey's divisions to the thirty classes
  of Beck et al.; the extension is the project's.
- Bailey's Prairie has no Köppen type, so the map has no prairie.
- Frost plains of CO₂ or nitrogen need a frost layer (#818).
- Bailey (1989) and the Forest Service's table of Köppen types against
  ecoregions ("Ecoregion equivalents") could not be fetched.

## In the app

W4c (#863) stores one categorical field, `surface.biome` (world engine
16), laid by `world::surface::biomes` with the rules of
`science::biome`. The first rule that holds gives the code:

| Code | Biome | Rule |
| --- | --- | --- |
| 0 | none | land with no material layer, or a sea whose liquid has no code |
| 1 | ocean | sea of water, no sea ice |
| 2 | sea ice | sea of water inside the ice edge (`climate.sea-ice`) |
| 3 | hydrocarbon sea | sea of hydrocarbons |
| 4 | nitrogen sea | sea of nitrogen |
| 5 | lava sea | sea of lava |
| 6 | ice sheet | material ice |
| 7 | salt flat | material salt |
| 8 | lava flows | material rock (young lava) |
| 9 | regolith plain | material regolith |
| 10 | desert | soil, class BWh or BWk |
| 11 | bare ground | soil with no class, no vegetation layer, a cover under 0.1, or EF |
| 12 | tropical rainforest | Af, Am |
| 13 | savanna | Aw |
| 14 | steppe | BSh, BSk |
| 15 | mediterranean scrub | Csa, Csb, Csc |
| 16 | subtropical forest | Cfa, Cwa |
| 17 | oceanic forest | Cfb, Cfc, Cwb, Cwc |
| 18 | continental forest | Dsa, Dsb, Dwa, Dwb, Dfa, Dfb |
| 19 | taiga | Dsc, Dsd, Dwc, Dwd, Dfc, Dfd |
| 20 | tundra | ET |
| 21 | lake | a liquid off the sea (`surface.liquid` where `relief.sea` is 0), checked first (#1298) |

- A desert stays a desert with or without plants: Bailey's desert has
  almost no cover (the user's choice, 2026-12-07). A Mars-like world
  still gets none: its land that never thaws is regolith, and without a
  water cycle it has no class.
- A world without a modern biosphere has no vegetation layer, so its
  soil is a desert under BW and bare ground elsewhere: no forest grows
  on a lifeless world.
- A body without a zonal climate stores only the liquid: its seas get
  1, 3, 4 or 5 (no sea-ice field, so no code 2), its lakes (the cells
  under the waterline apart from the sea) 21, and its land 0.
- Sand, reserved for #924, follows the soil rules until it is laid.
- The names are in `adapters` (`text::biome`); the domain stores codes.
  The PNG has two styles (#1083): realistic by default, the ground's
  flat colours from orbit after the legacy's satellite-based surface
  colours, and schematic, colours chosen so that every two biomes stand
  apart. Both are display choices, not science values.

- The lake (world engine 22, #1298) is a cell of liquid apart from the
  connected sea ([Where a lake stands](rivers-and-lakes.md#where-a-lake-stands)),
  whatever its liquid and its ice: the acceptance criterion of track
  T1 (#603, from #379) is that such a cell is never an ocean. The other
  inland and shore biomes wait on #1042.

The legacy oracle (#865) compares the share of each biome through the
mapping of study 61, § 6, with the legacy's `Lake`, `FrozenLake` and
`HydrocarbonLake` mapped to `lake`:
the legacy's other relief and shore biomes (mountain, beach, wetland,
river) have no counterpart and are reported apart.

## Sources

- Bailey, R. G. (1980). *Description of the ecoregions of the United
  States*. USDA Forest Service, Miscellaneous Publication 1391.
  [Internet Archive](https://archive.org/details/descriptionofeco1391bail_0).
- Bailey, R. G. (1989). "Explanatory supplement to ecoregions map of
  the continents". *Environmental Conservation* 16, 307–309.
  [doi:10.1017/S0376892900009711](https://doi.org/10.1017/S0376892900009711).
- Beck, H. E., McVicar, T. R., Vergopolan, N., Berg, A., Lutsko, N. J.,
  Dufour, A., Zeng, Z., Jiang, X., van Dijk, A. I. J. M., Miralles, D. G.
  (2023). "High-resolution (1 km) Köppen-Geiger maps for 1901–2099 based
  on constrained CMIP6 projections". *Scientific Data* 10, 724.
  [doi:10.1038/s41597-023-02549-6](https://doi.org/10.1038/s41597-023-02549-6).
- IAU WGPSN, USGS Astrogeology Science Center. *Gazetteer of Planetary
  Nomenclature: Descriptor Terms (Feature Types)*.
  [Page](https://planetarynames.wr.usgs.gov/DescriptorTerms).
- Sulla-Menashe, D., Friedl, M. A. (2022). *MODIS Collection 6.1 (C61)
  Land Cover Type Product User Guide*. NASA LP DAAC.
  [PDF](https://lpdaac.usgs.gov/documents/1409/MCD12_User_Guide_V61.pdf).

## See also

- [What climate class is it, on a year that is not Earth's?](climate-classes.md)
- [What covers the ground: rock, soil, ice, snow or plants?](surface-layers.md)
- [What colour would plants be under another star?](plant-colours.md), the legacy's
  vegetation share per biome.
