# What climate class is it, on a year that is not Earth's?

Seen from: the map's Köppen-Geiger class, cell by cell, once W4a
(issue #861) derives it from the climate that W3 lays on the map. The
study behind this page is
[Wiki study 48](https://github.com/cyboooooorg/map-generator/wiki/48-koppen-off-earth)
(issue #827). It starts from the season steps of
[How warm is each latitude?](energy-balance-climate.md), the map's
temperature of
[How cold is a mountaintop?](surface-temperature.md) and its
precipitation of [Where does the rain fall?](precipitation.md).
[In the app](#in-the-app) says what the map will do with it.

## Short answer

Köppen-Geiger sorts a place's climate into about thirty classes from
its monthly temperatures and precipitation: tropical (A), arid (B),
temperate (C), cold (D) and polar (E), each split by its dry season and
its summer. The rules are written in Earth's calendar: "at least four
months above 10 °C", "the driest month of summer", 60 mm in a month.

The map's climate has twelve season steps, each a twelfth of the
planet's own orbit. On Earth a step is a month. On a planet with a
40-day year a step lasts three days; on a 30-year orbit it lasts two and
a half years. No published work says what Köppen's months mean there,
so the project chose rules that give Earth the published classification
(to within the ten days by which the steps are offset from the calendar)
and keep each criterion's meaning elsewhere:

- **The thresholds of Beck et al. (2023)**, the current published
  version.
- **Precipitation as a rate.** "60 mm in a month" means 60 mm in an
  Earth month of 30.4 days, whatever the planet's month lasts.
- **The growing season as a duration.** "Four months above 10 °C" means
  about 122 days above 10 °C within a year of the planet, or within an
  Earth year when the planet's year is shorter.
- **Summer and winter per place.** The year splits at the northern
  spring equinox into two halves; summer is the warmer half of each
  place, which needs no hemisphere and works at any tilt.

## The science

### The classification

Köppen drew his climate groups from vegetation (Hargitai 2010; Köppen
1884, whose title counts "the duration of hot, moderate and cold
periods"). The
version used today was rebuilt by Peel, Finlayson & McMahon (2007) on
station data and mapped at 1 km by Beck et al. (2018, 2023), who keep
Peel's numbers with two changes: every class other than B is written
"Not (B)", so arid climates are found first, and polar climates are
Thot ≤ 10 °C, which closes a gap Peel left at exactly 10 °C. Kottek et
al. (2006), which the legacy biome rules cite, set the temperate/cold
boundary at −3 °C instead of 0 °C (EFSA 2026, which prints Kottek's
criteria next to Beck's; Beck et al. write Köppen's original value as
"3 °C"). Kottek's own text could not be read for the study and nothing
here relies on it.

The criteria of Beck et al. (2023), Table 1 and its footnotes. T in °C,
monthly precipitation in mm per month, MAP in mm per year:

| Symbol | Meaning |
| --- | --- |
| MAT | mean annual air temperature |
| MAP | mean annual precipitation |
| Thot, Tcold | air temperature of the warmest, coldest month |
| Tmon10 | number of months with air temperature above 10 °C |
| Pdry | precipitation of the driest month |
| Psdry, Pswet | precipitation of the driest, wettest month in summer |
| Pwdry, Pwwet | precipitation of the driest, wettest month in winter |
| Pthreshold | 2 × MAT if more than 70 % of the precipitation falls in winter; 2 × MAT + 28 if more than 70 % falls in summer; 2 × MAT + 14 otherwise |
| Summer, winter | the six-month period that is warmer (colder) between April-September and October-March |

| Class | Criterion |
| --- | --- |
| A, tropical | Not (B) & Tcold ≥ 18 |
| Af | Pdry ≥ 60 |
| Am | Not (Af) & Pdry ≥ 100 − MAP/25 |
| Aw | Not (Af) & Pdry < 100 − MAP/25 |
| B, arid | MAP < 10 × Pthreshold |
| BW, desert | MAP < 5 × Pthreshold |
| BS, steppe | MAP ≥ 5 × Pthreshold |
| h, hot | MAT ≥ 18 |
| k, cold | MAT < 18 |
| C, temperate | Not (B) & Thot > 10 & 0 < Tcold < 18 |
| D, cold | Not (B) & Thot > 10 & Tcold ≤ 0 |
| s, dry summer | Psdry < 40 & Psdry < Pwwet/3 |
| w, dry winter | Pwdry < Pswet/10 |
| f, no dry season | Not (s) & Not (w) |
| a, hot summer | Thot ≥ 22 |
| b, warm summer | Not (a) & Tmon10 ≥ 4 |
| c, cold summer (C) | Not (a or b) & 1 ≤ Tmon10 < 4 |
| c, cold summer (D) | Not (a, b or d) |
| d, very cold winter | Not (a or b) & Tcold < −38 |
| E, polar | Not (B) & Thot ≤ 10 |
| ET, tundra | Thot > 0 |
| EF, frost | Thot ≤ 0 |

That makes 30 classes: Af, Am, Aw; BWh, BWk, BSh, BSk; Csa to Csc, Cwa
to Cwc, Cfa to Cfc; Dsa to Dsd, Dwa to Dwd, Dfa to Dfd; ET and EF. When
both s and w hold, w wins if the summer half-year has more precipitation
than the winter half, s otherwise (Peel et al. 2007, p. 1637). Beck et
al. (2018, 2023) word it as making s and w exclusive by the half-year
totals; the R port of Beck et al. (2018)'s Matlab function (MAPASlab)
applies it in exactly Peel's way, only where both hold, s at a tie.

### What the calendar sets

Most criteria are annual values (MAT, MAP) or the extreme of the twelve
months (Thot, Tcold, Pdry and the half-year extremes). Three things
carry Earth's calendar:

- **the month's length**, in the thresholds in mm per month (60, 40,
  100 − MAP/25) set against MAP in mm per year;
- **a count of months**, Tmon10, which separates b from c;
- **the half-years**, which decide summer and winter, the 70 % share
  and the dry season.

### Off Earth

No peer-reviewed paper was found that applies Köppen-Geiger to a year
of another length (study 48, § 2). The Titan map of Olcott (2024) uses
thresholds relative to the planet's own climate and no months; the Mars
zones of Hargitai (2010) drop Köppen for temperature and the tilt's
circles. The best-studied biological threshold of this kind, the tree
line, is an absolute duration: Paulsen & Körner (2014) find that trees
need a growing season of at least 94 days, not a share of the year.

## In the app

The rules W4a (#861) implements, decided by the user on 2026-12-02
(study 48, § 3).

### The criteria

Beck et al. (2023) as in the table above: arid first, the
temperate/cold boundary at 0 °C, polar at Thot ≤ 10 °C, 70 % for the
arid threshold, s and w as Peel applies them (Beck words it by the
half-year totals), see above. The months are the twelve season steps of
the map, each the mean of a twelfth of the planet's orbit, equal in
time, step 0 starting at the northern spring equinox. Thot, Tcold, Pdry
and the half-year extremes are the extremes of a cell's twelve steps.

The temperature is the map's, which is the ground's
([How cold is a mountaintop?](surface-temperature.md)), where Köppen
reads the air's (Beck et al. 2023, Table 1). The map has no air
temperature of its own, so the ground's stands for it. The two part most
on mountains and under thin air, where the ground's lapse rate departs
from the air's.

### Precipitation as Earth rates

The engine gives each step's precipitation as a mean flux $F$ in
kg m⁻² s⁻¹. A monthly amount is that flux over Earth's mean month,
$F \times 30.4375$ days ($365.25/12$), and MAP is the year's mean flux
over 365.25 days, the Julian year. (1 kg m⁻² of water is 1 mm.) The
thresholds then compare rates of supply and loss, whatever the year
lasts. Summing over a step was rejected: a 2.5-year step would gather
thirty times a month's rain.

### The growing season as a duration

The warm time of a cell is counted within a window of one year of the
planet, or one Earth year when the planet's year is shorter:

$$
t_{10} = n_{10} \, \frac{\max(P,\ 365.25\ \text{d})}{12}
$$

with $n_{10}$ the number of the cell's steps above 10 °C and $P$ the
orbital period. b needs $t_{10} \geq 4 \times 30.4375 = 121.75$ days.
On a year longer than Earth's this is an absolute duration: one step of
a 30-year orbit lasts 2.5 years, more than enough. On a shorter year it
is the share of the year, 4 steps of 12, as the warm days a plant gets
in an Earth year: a 40-day year with one cool step is not cut down to c
for that step alone. At $P = 365.25$ days both readings meet, so the
rule has no jump. The steps need not follow each other, as Köppen's
months need not.

The lower bound of c in C (at least one month above 10 °C) always holds
under this rule when Thot > 10 °C, since one warm step counts at least
30.4375 days. So c in C is Not (a or b).

### Summer and winter

The year's two halves are steps 0 to 5 and steps 6 to 11. Summer is the
cell's warmer half, winter the other; when both are exactly as warm,
steps 6 to 11 are summer, as in Beck's code, where April-September is
summer only when strictly warmer. No hemisphere is needed, so the rule
holds for any obliquity.

A world without seasons (no tilt, a circular orbit) has twelve equal
steps: neither half holds 70 % of the precipitation, so Pthreshold is
2 × MAT + 14, and neither s nor w can hold, so the class ends in f. No special
case is needed.

### Worlds with no class

A tidally locked (synchronous, #604) world has no season steps
(`zonal_of` returns none until #325), nor has a world whose seasonal
profile leaves the energy balance's domain (a temperature at or below
0 K, #1145), and a world without a water cycle has no precipitation
(`world.climate.no-water-cycle`): neither gets a class.

### The Earth check

On Earth $P$ is 365.26 days, a step lasts 30.44 days, and the rules reduce to
Beck's criteria. Two differences remain, both from the steps: the half-years
start at the equinox, about ten days before Beck's April-September and
October-March, and each step lasts 30.44 days where Beck's calendar months last
28 to 31 and are totalled, so a February's rain counts about 8 % more on the
map. The tier-3 census of W4a prints the share of land in each main class (A, B,
C, D, E) of the reference earth-like worlds next to Beck et al. (2023)'s
1991-2020 map. The reference is computed from the archive's 0.1° map, each land
pixel weighted by cos φ of its centre (codes 1-3 A, 4-7 B, 8-16 C, 17-28 D,
29-30 E); the 1 km map agrees within 0.6 points. The second row drops the land
south of 60° S, since an earth-like world need not have a polar continent.

| Share of land, % | A | B | C | D | E |
| --- | --- | --- | --- | --- | --- |
| Earth, all land | 20.7 | 28.5 | 12.3 | 24.1 | 14.4 |
| Earth, without land south of 60° S | 22.5 | 31.1 | 13.4 | 26.3 | 6.7 |

### What we do not know

- No published classification of climates on a year of another length
  was found: the rules above are the project's, built to fall back on
  Beck's on Earth. Whether a growing season of 121.75 days means the same
  under another star, or on a 30-year orbit with a winter of decades, no
  source says.
- Köppen's thresholds stand for Earth's plants. Where the map's
  temperature is far from the air's, or where there is no life, the
  class describes the climate's numbers, not a landscape.

### In the map

W4a (#861) stores the statistics the rules read and the class itself,
for every cell of a world with a zonal climate (the codes are in
`world::climate`, the rules in `science::koppen`):

| Code | Storage | Meaning |
| --- | --- | --- |
| `climate.summer` | categorical, exact | 0 when steps 0-5 are the cell's summer, 1 when steps 6-11 are (1 at an exact tie) |
| `climate.warm-season` | `f32`, exact | days above 10 °C: the steps above 10 °C times max(P, 365.25 d) / 12 |
| `climate.precipitation.summer-mean` | `u16` | mean flux of the summer half |
| `climate.precipitation.summer-driest`, `.summer-wettest` | `u16` | driest and wettest step of the summer half (Psdry, Pswet) |
| `climate.precipitation.winter-driest`, `.winter-wettest` | `u16` | driest and wettest step of the winter half (Pwdry, Pwwet) |
| `climate.koppen` | categorical, exact | 0 no class, 1-30 Beck et al. (2023)'s codes |

The precipitation fields share W3b's range and clamp. The warm season has
no published bound (it scales with the orbital period), so it is stored
exactly. The class is computed from the unclamped values, not from the
stored ones. The period is `orbit.period` of the body's state, passed to
the seasonal reduction; it is not part of the forcing.

The codes and colours are those of `legend.txt` in Beck et al. (2023)'s
archive: 1-3 A (Af, Am, Aw), 4-7 B (BWh, BWk, BSh, BSk), 8-16 C (Csa to
Cfc), 17-28 D (Dsa to Dfd), 29-30 E (ET, EF). `science::koppen::Class`
holds the code and the symbol of each, and the PNG ramp is the legend's
colours (`Ramp::koppen`).

Where the class means nothing:

- A sea cell is 0: Beck et al. classify land only, and the map's sea
  temperature is the water's.
- A land cell of a world with a class always gets one of 1-30: the
  criteria cover every case.
- A world with no season steps (a tidally locked rotator, or a profile
  out of the energy balance's domain) has no climate
  field, and a world with no water cycle has the temperature statistics,
  `climate.summer` and `climate.warm-season`, but no precipitation field
  and no class (`world.climate.no-water-cycle`). Asking the CLI for
  `climate.koppen` there is the usual missing-field error.
- A temperature outside the stored range
  (`world.climate.temperature-out-of-range`) stores none of the
  temperature-derived fields, so no class either; the three year
  precipitation fields are still stored.

## Sources

- Beck, H. E., McVicar, T. R., Vergopolan, N., Berg, A., Lutsko, N. J.,
  Dufour, A., Zeng, Z., Jiang, X., van Dijk, A. I. J. M., Miralles, D. G.
  (2023). Data archive of "High-resolution (1 km) Köppen-Geiger maps for
  1901–2099 based on constrained CMIP6 projections", *Scientific Data*
  10, 724: `koppen_geiger_tif.zip` and `legend.txt`.
  [doi:10.6084/m9.figshare.21789074](https://doi.org/10.6084/m9.figshare.21789074).
- Beck, H. E., Zimmermann, N. E., McVicar, T. R., Vergopolan, N., Berg,
  A., Wood, E. F. (2018). "Present and future Köppen-Geiger climate
  classification maps at 1-km resolution". *Scientific Data* 5, 180214.
  [doi:10.1038/sdata.2018.214](https://doi.org/10.1038/sdata.2018.214).
- Beck, H. E., McVicar, T. R., Vergopolan, N., Berg, A., Lutsko, N. J.,
  Dufour, A., Zeng, Z., Jiang, X., van Dijk, A. I. J. M., Miralles, D. G.
  (2023). "High-resolution (1 km) Köppen-Geiger maps for 1901–2099 based
  on constrained CMIP6 projections". *Scientific Data* 10, 724.
  [doi:10.1038/s41597-023-02549-6](https://doi.org/10.1038/s41597-023-02549-6).
- Peel, M. C., Finlayson, B. L., McMahon, T. A. (2007). "Updated world
  map of the Köppen-Geiger climate classification". *Hydrology and Earth
  System Sciences* 11, 1633–1644.
  [doi:10.5194/hess-11-1633-2007](https://doi.org/10.5194/hess-11-1633-2007).
- Kottek, M., Grieser, J., Beck, C., Rudolf, B., Rubel, F. (2006).
  "World map of the Köppen-Geiger climate classification updated".
  *Meteorologische Zeitschrift* 15, 259–263.
  [doi:10.1127/0941-2948/2006/0130](https://doi.org/10.1127/0941-2948/2006/0130).
- Köppen, W. (1884), translated by Volken, E., Brönnimann, S. (2011).
  "The thermal zones of the Earth according to the duration of hot,
  moderate and cold periods and to the impact of heat on the organic
  world". *Meteorologische Zeitschrift* 20, 351–360.
  [doi:10.1127/0941-2948/2011/105](https://doi.org/10.1127/0941-2948/2011/105).
- Olcott, M. (2024). *Investigating the Effect of Titan's Hydrologic
  Cycle on its Surface Environment*. Senior thesis, Yale University.
  [PDF](https://earth.yale.edu/sites/default/files/2025-07/Olcott%20-%20Titan%E2%80%99s%20Hydrologic%20Cycle%20Thesis%202024.pdf).
- Hargitai, H. (2010). "Mars climate zone map based on TES data". 41st
  Lunar and Planetary Science Conference, abstract 1199.
  [PDF](https://www.lpi.usra.edu/meetings/lpsc2010/pdf/1199.pdf).
- EFSA Panel on Plant Health (2026). "Update of the Köppen-Geiger
  climate classification for EFSA PLH risk assessment". *EFSA Journal*
  24, 9859.
  [doi:10.2903/j.efsa.2026.9859](https://doi.org/10.2903/j.efsa.2026.9859).
  A secondary table of Kottek et al. (2006)'s criteria.
- MAPASlab, *KoppenGeiger_inR*, an R port of Beck et al. (2018)'s Matlab
  function, `kgreclass_Rfunction.R`.
  [GitHub](https://github.com/MAPASlab/KoppenGeiger_inR).
- Paulsen, J., Körner, C. (2014). "A climate-based model to predict
  potential treeline position around the globe". *Alpine Botany* 124,
  1–12.
  [doi:10.1007/s00035-014-0124-0](https://doi.org/10.1007/s00035-014-0124-0).
- [Wiki study 48: Köppen-Geiger on a year that is not Earth's](https://github.com/cyboooooorg/map-generator/wiki/48-koppen-off-earth).

## See also

- [How does axial tilt make climate zones and seasons?](axial-tilt-climate.md),
  the legacy biome rules (Kottek et al. 2006).
- [Why is one side of a mountain range dry?](rain-shadows.md), the
  legacy arid limit.
