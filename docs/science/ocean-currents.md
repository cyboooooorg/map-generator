# Why is one side of an ocean warmer than the other?

Seen from: the map of the mean temperature (`climate.temperature.mean`),
where the sea at one latitude is warmer along one coast than along the
other, and the map of the rain (`climate.precipitation.mean`), where the
cold coast is a desert.

## Short answer

The winds turn the water of an ocean in great loops, the *gyres*. In the
subtropics the loop carries warm water towards the pole along the west
side of the ocean (the Gulf Stream, the Kuroshio) and cool water towards
the equator along its east side (the Canary, Humboldt and Benguela
currents). Closer to the pole another loop turns the other way, and the
two sides swap: Labrador is cold, western Europe mild.

In the subtropics it hardly rains beside the cold side: the Atacama and
the Namib are deserts at the edge of an ocean.

## The science

### What Earth shows

The yearly sea surface temperature of the World Ocean Atlas 2023, less the
mean of its latitude, within 500 km of a continent's coast
([study 110](https://github.com/cyboooooorg/map-generator/wiki/110-ocean-boundary-currents)):

| Latitude | West side | East side |
| --- | --- | --- |
| 10–15° | +0.4 °C | −1.1 °C |
| 20–25° | +1.3 °C | −3.1 °C |
| 25–30° | +1.5 °C | −3.4 °C |
| 35–40° | +0.2 °C | −1.5 °C |
| 45–50° | −2.3 °C | +3.0 °C |

The pattern is as wide as the ocean: at 20–30° the east side is still
1.7 °C too cold more than 1500 km from its coast. The water that wells up
along the coast adds about 1 °C in the first 50 km.

### No continent, no loop

A gyre needs a coast on each side to turn the water back. In a sea that
goes all the way round the planet the current runs along the parallels
and no boundary current forms (Ji, Chen & Yang 2018).

### A desert beside the sea

Cold water cools the air above it, which then stays low: it makes low
clouds and fog, and little rain. The yearly rain of the land within 50 km
of a coast that faces west, over the mean of the land at its latitude
(CRU CL 2.0), beside the sea of the World Ocean Atlas
([study 113](https://github.com/cyboooooorg/map-generator/wiki/113-coasts-beside-a-cold-sea)):

| Coast | Sea against its latitude | Rain |
| --- | --- | --- |
| Namib | −6.7 °C | 0.04 |
| Atacama | −4.9 °C | 0.04 |
| Western Sahara | −4.5 °C | 0.08 |
| Baja California | −4.5 °C | 0.25 |
| Western Australia | +0.8 °C | 0.47 |

- **It is the cold, not only the side of the continent.** Australia's west
  coast, beside a warm sea, is dry but far less so. In a climate model,
  giving the sea off Chile the mean temperature of its latitude brings the
  rain back along the coast; lowering the Andes, or warming every sea by
  2.5 °C, does not (Garreaud, Molina & Farias 2010).
- **A warm sea does not add rain** to its coast.
- **Only in the tropics and subtropics.** Past about 35° the rain no
  longer follows the sea beside it.

## What the map does

Each sea cell gets an anomaly on top of the temperature of its latitude,
the same all year (`science::energy_balance::gyre`):

$$
T' = D\,\frac{dT}{d\varphi}\,
\sin\!\left(\frac{\pi\varphi}{\varphi_0}\right)
\left(\frac{x}{W} - \frac{1}{2}\right)
$$

with $\varphi$ the distance to the equator in latitude, $dT/d\varphi$ the
sea's own change of temperature towards the pole, $D$ twice the
displacement of the water on a coast, in degrees of latitude, $x/W$ the place across
the ocean, from 0 on its west coast to 1 on its east coast, and
$\varphi_0$ the latitude where the two sides swap. It is 0 past
$2\varphi_0$.

**In words.** Each side of the ocean has the temperature of the water some
degrees of latitude away: closer to the equator on one side, closer to the
pole on the other. A planet whose sea has one temperature has no warm or
cold side.

**Orders of magnitude.** On Earth at 27.5°, where the sea cools by
0.44 °C per degree, the law gives 3.0 °C on each coast. Averaged as below
and over 500 km from the coast, that is 2.6 °C.

1. **Oceans.** An ocean is a sea at least 2000 km wide along a parallel,
   between continents of at least 3 million km²; islands do not count.
2. **Westerlies.** It must open, towards the pole, on the latitudes past
   the Hadley cell's edge ([precipitation](precipitation.md)). An ocean
   closed before, as the north of the Indian Ocean, has no whole gyre. Nor
   has a planet that turns so slowly that the cell reaches the pole.
3. **Smooth.** The law of each parallel is averaged over 5° of latitude on
   each side, as far as the first continent, so that the tip of a
   continent does not cut the sea in two.
4. **Ice.** The sea is held at the freezing point where it is colder: under
   the ice there is no gradient. The anomaly of the open sea still
   fades out over up to 10° of latitude past the edge of the ice.
5. **Mean.** The two sides cancel out along each parallel, but for the
   islands and the averaging: the heat the ocean carries stays the zonal
   climate's ([energy balance](energy-balance-climate.md)).

Worlds with no water cycle, with a sea of another liquid, or with one face
always towards their star have no anomaly.

### The rain and the air of the coast

The rain of each cell is multiplied by

$$
\exp\left(-s\,f(\varphi)\,C\right), \qquad
C = \max_i\,\max(-T'_i, 0)\,e^{-d_i/\lambda}
$$

with $C$ the cold of the sea felt at the cell: over the sea cells $i$ at
the distance $d_i$, the largest of how much colder they are than their
latitude, fading over $\lambda$ = 300 km. $s$ is 0.70 per kelvin, and
$f$ is 1 inside the Hadley cell and 0 outside, falling in a straight line
from 5° before the cell's edge to 5° past it
(`science::energy_balance::coast`).

**In words.** Up to 5° before the edge of the cell, each degree of cold
halves the rain, at sea and on the shore; 300 km inland a third of the
cold is left. The rain is not lost: each band of latitude keeps the rain of
the water cycle, so it falls elsewhere at the same latitude
([precipitation](precipitation.md)).

**Orders of magnitude.** On Earth the law makes the sea 2.4 °C too cold at
20–25° and 2.6 °C at 27.5°: the factors are 0.19 and, in the fade, 0.26.
That is a dry coast, though less so than the Atacama.

The **air** of the land takes the anomaly of the sea beside it, warm or
cold, fading over 50 km. Without it, the map of the temperature would jump
by up to 3 °C at the shore. The rivers that carve the relief read the same
rain and the same air.

### Calibrations

- **$D$ = 16.6° and $\varphi_0$ = 40° on Earth**, fitted together by least
  squares on the World Ocean Atlas 2023, on Earth's oceans but the North
  Indian. They explain 45 % of the variance of the anomaly. With the first
  form of the law, not averaged over latitude, an Atlantic or a Pacific
  basin left out of a fit without the Indian Ocean was predicted with 41 to
  76 % of its variance.
- **No published law for $D$** was found that gives the anomaly from the
  planet's own temperatures.
- **The span of 5°** was chosen among 0, 2.5, 5 and 7.5°: it smooths the
  map and explains no less of the variance.
- **The thresholds of an ocean**, 2000 km and 3 million km², were chosen
  for the fit. They are the same on a planet of any size.
- **$\varphi_0$ follows the Hadley edge**, 40/30 of it. No published law
  for the edge of a gyre on a planet that turns faster or slower was found.
  The ratio is Earth's, and its use elsewhere is an assumption: the winds
  that drive the gyres move with the cell.

- **The loss of rain, $s$ = 0.70 per kelvin over $\lambda$ = 300 km**, was
  fitted by least squares on CRU CL 2.0's yearly rain within 400 km of the
  coasts and the measured sea, from 8° to 45°, on Earth's oceans but the
  North Indian. It explains 61 % of the variance, and 57 % on an ocean left
  out of the fit; $s$ is then 0.58 to 0.77 and $\lambda$ 200 to 400 km. No
  published law was found.
- **The fade of 5° around the Hadley edge** was chosen among 0, 2.5, 5, 7.5
  and 10°, for the fit. That it follows the edge on other planets is an
  assumption.
- **The same rule at sea.** The rain over the oceans, not used in the fit,
  follows the sea's anomaly alike (GPCP, 8 to 30°, where the sea is colder
  than its latitude): 0.49 per kelvin against the measured sea, 0.71
  against the law's.
- **The 50 km of the air** were chosen among 50, 100, 200, 680 and
  1500 km on the temperatures of CRU CL 2.0 from 8° to 30°, with the
  measured sea; a shorter reach was not tried. With the law's sea the air of
  the map gets no closer to the measures (2.06 °C of error against 2.05 °C
  without the rule): what the rule brings is a map without a step at the
  shore. No published length was found.

### Where it departs from reality

- The south of the Indian Ocean does not follow the law.
- The west side is too warm in the subtropics, 2.6 °C at 25–30° against
  1.5 °C measured, and not cold enough at 40–45°, −0.8 °C against −2.4 °C.
- The edge of the sea ice follows the latitude only, so the map can show
  ice on a sea its anomaly brings above freezing.
- The narrow band of cold water along the east coast is not drawn (about
  1 °C in 50 km). The rules tried for it brought the sea near the coasts
  further from the measures than no band
  ([study 111](https://github.com/cyboooooorg/map-generator/wiki/111-cold-coastal-tongue)),
  and a rule driven by the wind needs a wind law that holds on planets that
  turn slowly
  ([study 112](https://github.com/cyboooooorg/map-generator/wiki/112-surface-wind-stress)).
- The seasons of the anomaly are left out: on Earth the swap moves from
  about 38° in January–March to 41° in July–September.
- With the measured sea, the law alone makes the first 50 km of the Namib
  too dry: 0.01 for a sea 6.7 °C too cold, against 0.04 measured.
- The west side of a continent is dry without a cold sea too
  ([precipitation](precipitation.md#the-dry-west-of-the-continents)). This
  rule was fitted without that one, so part of the dryness is counted as the
  sea's: fitted together on the measured sea, $s$ falls to 0.2–0.4. The map
  keeps 0.70 because its own sea is less cold than the measured one: with
  both rules, on Earth's relief, the Atacama gets 0.04 of the rain of its
  latitude, the Namib 0.16 and the Western Sahara 0.13, against 0.04, 0.14
  and 0.09 measured within 150 km of the sea.
- Since the seas recharge the air (world engine 66), on 60 km cells of one seed,
  these three coasts get 0.05, 0.14 and 0.13, against 0.06, 0.15 and 0.09
  measured on the same cells: 0.70 is kept. Baja California gets further from
  the measure, 0.73 against 0.39 (0.63 before), and Western Australia stays too
  dry, 0.20 against 0.50.
- The law makes the sea off Western Australia 2.5 °C too cold, where it is
  measured 0.8 °C too warm: a coast placed like this one comes out too dry
  (0.18 of the rain of its latitude, against 0.45).
- From 35° to 60° the sea's anomaly goes far inland on Earth, carried by the
  westerlies: Europe's mild winters. The map stops it at the coast.
- The fog itself is not drawn.

## Sources

1. World Ocean Atlas 2023, sea surface temperature, 1/4°, mean of
   1991–2020, NOAA National Centers for Environmental Information:
   <https://www.ncei.noaa.gov/products/world-ocean-atlas>.
2. Ji, W., Chen, R. & Yang, J. 2018, *Idealized Wind-driven Ocean
   Circulations On Exoplanets*, arXiv:1809.01376:
   <https://arxiv.org/abs/1809.01376>.
3. New, M., Lister, D., Hulme, M. & Makin, I. 2002, *A high-resolution data
   set of surface climate over global land areas*, Climate Research 21, 1–25
   (CRU CL 2.0, 10′, mean of 1961–1990):
   <https://crudata.uea.ac.uk/cru/data/hrg/tmc/>.
4. Garreaud, R. D., Molina, A. & Farias, M. 2010, *Andean uplift, ocean
   cooling and Atacama hyperaridity: a climate modeling perspective*, Earth
   and Planetary Science Letters 292, 39–50 (read in part):
   <https://met.dgf.uchile.cl/~rgarreau/PUBS/atacama_plasim_final.pdf>.
5. Global Precipitation Climatology Project (GPCP), monthly rain, 2.5°, mean
   of 1991–2020, NOAA Physical Sciences Laboratory:
   <https://psl.noaa.gov/data/gridded/data.gpcp.html>.
