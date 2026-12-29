# Why is one side of an ocean warmer than the other?

Seen from: the map of the mean temperature (`climate.temperature.mean`),
where the sea at one latitude is warmer along one coast than along the
other.

## Short answer

The winds turn the water of an ocean in great loops, the *gyres*. In the
subtropics the loop carries warm water towards the pole along the west
side of the ocean (the Gulf Stream, the Kuroshio) and cool water towards
the equator along its east side (the Canary, Humboldt and Benguela
currents). Closer to the pole another loop turns the other way, and the
two sides swap: Labrador is cold, western Europe mild.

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

### Where it departs from reality

- The south of the Indian Ocean does not follow the law.
- The west side is too warm in the subtropics, 2.6 °C at 25–30° against
  1.5 °C measured, and not cold enough at 40–45°, −0.8 °C against −2.4 °C.
- The edge of the sea ice follows the latitude only, so the map can show
  ice on a sea its anomaly brings above freezing.
- The narrow band of cold water along the east coast is not drawn (about
  1 °C in 50 km).
- The seasons of the anomaly are left out: on Earth the swap moves from
  about 38° in January–March to 41° in July–September.
- The air over the coast and the rain do not read the anomaly yet, so no
  fog desert such as the Atacama comes of it
  ([#320](https://github.com/cyboooooorg/map-generator/issues/320)).

## Sources

1. World Ocean Atlas 2023, sea surface temperature, 1/4°, mean of
   1991–2020, NOAA National Centers for Environmental Information:
   <https://www.ncei.noaa.gov/products/world-ocean-atlas>.
2. Ji, W., Chen, R. & Yang, J. 2018, *Idealized Wind-driven Ocean
   Circulations On Exoplanets*, arXiv:1809.01376:
   <https://arxiv.org/abs/1809.01376>.
