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
so the project chose rules that give Earth exactly the published
classification and keep each criterion's meaning elsewhere:

- **The thresholds of Beck et al. (2023)**, the current published
  version.
- **Precipitation as a rate.** "60 mm in a month" means 60 mm in an
  Earth month of 30.4 days, whatever the planet's month lasts.
- **The growing season as a duration.** "Four months above 10 °C" means
  about 122 Earth days above 10 °C; a world warm all year long has an
  endless growing season.
- **Summer and winter per place.** The year splits at the northern
  spring equinox into two halves; summer is the warmer half of each
  place, which needs no hemisphere and works at any tilt.

## The science

### The classification

Köppen drew his climate groups from vegetation (Köppen 1884). The
version used today was rebuilt by Peel, Finlayson & McMahon (2007) on
station data and mapped at 1 km by Beck et al. (2018, 2023), who keep
Peel's numbers with two changes: every class other than B is written
"Not (B)", so arid climates are found first, and polar climates are
Thot ≤ 10 °C, which closes a gap Peel left at exactly 10 °C. Kottek et
al. (2006), which the legacy biome rules cite, set the temperate/cold
boundary at −3 °C instead of 0 °C; its text could not be read for the
study and nothing here relies on it.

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
than the winter half, s otherwise (Peel et al. 2007, p. 1637; Beck et
al. 2018).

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
(study 48, § 3). On Earth each reduces to the published classification.

### The criteria

Beck et al. (2023) as in the table above: arid first, the
temperate/cold boundary at 0 °C, polar at Thot ≤ 10 °C, 70 % for the
arid threshold, s and w exclusive by the half-year totals. The months
are the twelve season steps of the map, each the mean of a twelfth of
the planet's orbit, equal in time, step 0 starting at the northern
spring equinox. Thot, Tcold, Pdry and the half-year extremes are the
extremes of a cell's twelve steps.

### Precipitation as Earth rates

The engine gives each step's precipitation as a mean flux in
kg m⁻² s⁻¹. A monthly amount is that flux times Earth's mean month,
365.25/12 = 30.4375 days; MAP is the year's mean flux times 365.25
days. (1 kg m⁻² of water is 1 mm.) The thresholds then compare rates of
supply and loss, whatever the year lasts. Summing over a step was
rejected: a 2.5-year step would gather thirty times a month's rain.

### The growing season as a duration

The time a cell spends above 10 °C is the number n10 of its steps whose
temperature is above 10 °C times a step's length P/12, P the orbital
period in days. b needs at least 4 × 30.4375 = 121.75 days. With all
twelve steps above 10 °C the season never ends and b always holds (or
a). The steps need not follow each other, as Köppen's months need not.
Since one step may last less than a month on a short year, the lower
bound of c in C (at least one month above 10 °C, always true on Earth
when Thot > 10 °C) is dropped: c in C is Not (a or b).

### Summer and winter

The year's two halves are steps 0 to 5 and steps 6 to 11. Summer is the
cell's warmer half, winter the other. No hemisphere is needed, so the
rule holds for any obliquity. On Earth this moves Beck's halves
(April-September, October-March) about ten days earlier, which twelve
steps cannot resolve.

A world without seasons (no tilt, a circular orbit) has two equal
halves: no half is summer, Pthreshold takes + 14 and neither s nor w
holds, so the class ends in f. A tidally locked world has no season
steps (`zonal_of` returns none until #604) and gets no class.

### Left to W4a

Which statistics are stored per cell, whether sea cells get a class,
the field's codes and legend, and what the map shows where the class
means nothing (no liquid water, thin air): W4a's design (#861) says.

## Sources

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
