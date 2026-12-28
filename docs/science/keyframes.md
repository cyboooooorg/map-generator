# At which dates of a star's life is a planet computed?

Seen from: nowhere in the app yet. The engine can compute a planet at a
date other than the present (`system::planet_at`, issue #1526); the dates
at which it will be asked and kept are the star's marked dates, described
here. The study behind this page is
[Wiki study 105](https://github.com/cyboooooorg/map-generator/wiki/105-keyframe-thresholds).
[In the app](#in-the-app) says what the code does with it.

## Short answer

A star brightens slowly over its main sequence, and its X-ray and
extreme-ultraviolet light fades quickly in its youth. A planet's climate
follows the first, the loss of its air follows the second. Computing the
planet at every date would be wasteful, and at evenly spaced dates it
would be too coarse where the star moves fast and too fine where it does
not.

So the dates are placed by the star's light: a date is marked each time
the star's total light has moved by 0.5 %, or its high-energy light by
10 %, since the last marked date. Between two marked dates a reader
draws a straight line. The 0.5 % is the largest step for which that
straight line stays within a tenth of a kelvin of the computed surface
temperature on the reference systems.

## The science

### How fast a star's total light moves

A star on its main sequence turns hydrogen into helium in its core. The
core's mean molecular weight rises, the core contracts and heats, and
the star brightens. For the Sun, Gough's law gives the luminosity $L$ at
an age $t$ from the present luminosity $L_\odot$ and the present age
$t_\odot$ (Gough 1981, as written by Feulner 2012, eq. 1):

$$
\frac{L(t)}{L_\odot} = \frac{1}{1 + \frac{2}{5}\left(1 - \frac{t}{t_\odot}\right)}
$$

**In words:** the younger the Sun, the fainter, by two fifths of the
share of its life still ahead of it.

**Orders of magnitude:** with $t_\odot$ = 4.57 Gyr the newborn Sun
shone at 1/1.4 = 71 % of today, "about 30% lower" (Feulner 2012,
section 2.1). The law agrees "very well" with solar models "except for
the first ∼0.2 Gyr" (Feulner 2012). Its present slope is
(2/5)/4.57 = 8.8 % per billion years (derived), or "0.009 % per million
years" (Kopp 2016). A factor 1.4 is 17 steps of 2 %, 34 of 1 % and
about 67 of 0.5 % (derived, $\ln 1.4 / \ln(1 + f)$).

The Sun also flickers. Over its 11-year cycle its total light moves by
"~0.1 %" (Kopp 2016), and at the present slope "it will take
ten-million years for the background solar-brightness to increase by
the 0.1 % typical of a solar-cycle variation" (Kopp 2016). A step much
under 0.1 % would follow a drift smaller than a cycle no evolution
model carries.

### How fast its high-energy light moves

A young star turns fast, and its corona shines in X-rays and extreme
ultraviolet (XUV) at a saturated level, a fixed share of its total
light. As the star's wind brakes it, the XUV light falls as a power of
the age. For a star of one solar mass, saturation ends at about 6, 20 or
300 Myr for a slow, a median or a fast rotator, and the X-ray luminosity
then falls as $t^{-1.12}$, $t^{-1.42}$ or $t^{-2.50}$ (Tu et al. 2015,
section 4).

**Orders of magnitude:** on the median track the X-ray light halves
each time the age grows by a factor $2^{1/1.42}$ = 1.63 (derived): 11
halvings between 20 Myr and the Sun's age. Stars of one age
scatter round such a law by 0.34 to 0.50 dex on the saturated level, a
factor 2 to 3 (Jackson, Davis & Wheatley 2012, Table 2), and the Sun's
own cycle moves its coronal emissions by "a factor of 5 or more" (Woods
et al. 2005).

### How others sample it

The planet-evolution code VPLanet steps with a "dynamical timestepping":
its step is a share $\eta$ of the shortest time in which any variable,
"e.g., the star's luminosity", would change by its own value, where
"η is a number less than 1 that is tuned to provide the desired
accuracy" (Barnes et al. 2020, section 2). This is a relative threshold
like the one used here, but the paper gives no value of $\eta$.

### What we do not know

No published threshold was found for sampling a star's evolution to a
given accuracy on a planet's climate (searched in Barnes et al. 2020,
Tu et al. 2015, Feulner 2012 and the models listed in study 105). The
two values below are calibrated.

## In the app

### What you see

Nothing yet: no command lists the marked dates, and no file keeps a
planet at one of them. Both come with the next step of #1526.

### How it computes them

`system::marked_dates` walks the star's main sequence, from its zero-age
main sequence to its end (or to the end of the tables, 20 Gyr). It marks
the first date, then each first date at which either light has moved
past its threshold since the last marked date, then the last date. With
$L$ the bolometric luminosity
(`science::stellar::main_sequence`), $X$ the XUV luminosity
(`science::xuv`, zero while the star has no corona) and $t_k$ the last
marked date, the next one is the first $t$ with:

$$
|L(t) - L(t_k)| > 0.005\,L(t_k) \quad\text{or}\quad |X(t) - X(t_k)| > 0.1\,X(t_k)
$$

**In words:** a date is marked as soon as the total light has moved by
half a percent, or the high-energy light by a tenth, whichever comes
first. A corona that appears is a move from zero, so it always marks
its date.

A planet on a kept orbit receives both lights in proportion, so the
thresholds are those of the flux it receives. The walk looks at 1024
evenly spread ages, then places each mark between two of them by
bisection:

```rust
// crates/system/src/marks.rs
let moved = |from: [f64; 2], to: [f64; 2]| {
    (to[0] - from[0]).abs() > thresholds.flux * from[0]
        || (to[1] - from[1]).abs() > thresholds.xuv * from[1]
};
```

The code is in
[`crates/system/src/marks.rs`](https://github.com/cyboooooorg/map-generator/blob/main/crates/system/src/marks.rs).

**Orders of magnitude:** the marked dates of the reference systems'
stars, over their whole main sequence:

| Star | Bolometric 0.5 % alone | XUV 10 % alone | Both |
| --- | --- | --- | --- |
| 0.30 M☉ | 20 | 35 | 35 |
| 0.69 M☉ | 85 | 59 | 108 |
| 1.00 M☉ | 178 | 55 | 188 |
| 1.24 M☉ | 189 | 49 | 192 |
| 1.59 M☉ | 149 | 9 | 150 |
| 2.00 M☉ | 150 | 5 | 151 |
| 4.88 M☉ | 189 | 2 | 189 |

A star too hot for a corona has no XUV dates; a red dwarf, which barely
brightens in 20 Gyr, is marked mostly by its fading XUV light.

#### Calibration of `FLUX_THRESHOLD` (#1526)

No source gives the step. It is calibrated against the tolerance the
climate itself is solved to: `ALBEDO_TOLERANCE_K`, 0.1 K
(`crates/system/src/climate/mod.rs`). A reader that draws a straight
line by date between two marked dates should not be further than that
from the planet computed at the date.

The measure is a tier-3 report, `the_keyframe_thresholds_report`
([`crates/regression/tests/keyframe_thresholds.rs`](https://github.com/cyboooooorg/map-generator/blob/main/crates/regression/tests/keyframe_thresholds.rs)).
For each of the eight reference systems and each candidate threshold, it
takes three intervals between marked dates (the one holding the present,
and those a third and two thirds of the way through the marks), computes
every planet at both ends and at the middle, and reads the surface
temperature at the middle against the mean of the two ends.

| Bolometric step | Measures | Median error | Within 0.1 K | Greatest error |
| --- | --- | --- | --- | --- |
| 0.5 % | 27 | 0.000 K | 27 | 0.035 K |
| 1 % | 27 | 0.002 K | 25 | 0.22 K |
| 2 % (the design's first value) | 27 | 0.015 K | 23 | 0.79 K |
| 5 % | 26 | 0.22 K | 11 | 759 K |
| 10 % | 23 | 2.5 K | 2 | 954 K |

0.5 % is the largest candidate that holds the tolerance on every
measure. With both thresholds together, as the engine uses them, the
27 measures stay within 0.058 K (median 0.001 K), the XUV light within
0.25 % and the mass lost between two dates within 0.11 %.

What the measure does not cover:

- Only 27 measures carry a temperature: the planets with a surface, most
  of them hot rocks of reference systems 6 and 8 (stars of 2.0 and
  1.59 M☉). The one temperate planet, reference 7's asked Earth, reads
  288.00 K at both ends of two of its three intervals, so it says
  little.
- At 1 % and 2 % the worst errors are not the star's. Both are round
  reference 8's star near 2.2 Gyr: one planet is 0.79 K off on a rise of
  1.8 K, its neighbour cools by 11 K while the light rises by 2 %. The
  planets themselves changed between the two dates (the cause was not
  looked for). A reader that
  interpolates along the star's light instead of the date does no better
  there (0.92 K at 1 %, 3.0 K at 2 %). Such changes are a planet's own
  thresholds (surface temperature, pressure), which belong to the events
  and the long-term climate (tracks T5 and T7).
- The 759 K and 954 K errors are a planet changing state inside one
  interval.
- So the choice between 0.5 % and 1 % rests on those few cases, and on
  which three intervals the report reads out of the 150 or so a star
  has: a star's light alone, on a planet that does not change, would
  pass at 1 %. The kept pair, whose intervals are shorter, reads 0.058 K
  where 0.5 % alone reads 0.035 K, for the same reason. 0.5 % is the
  cautious side; it doubles the dates, which are only computed when
  asked.

#### Calibration of `XUV_THRESHOLD` (#1526)

No source gives this step either, and the surface temperature does not
weigh on it: marked by the XUV light alone, the dates leave errors of
up to hundreds of kelvins at any step. The design's first value, 10 %, is
kept, on two grounds. The XUV light read on a straight line between two
dates 10 % apart is 0.25 % off at the median (1.9 % at a step of 25 %,
11 % at 50 %), far under the factor 2 to 3 by which stars scatter round
the law itself (Jackson, Davis & Wheatley 2012). And it costs little:
59 dates at most on the reference stars. The error reaches a half only
on the two intervals where a 2 M☉ star gains its corona.

Without the XUV threshold the bolometric dates alone leave the XUV
light up to 22 % off.

### Where it departs from the science

- **The main sequence only.** The dates stop at the end of the main
  sequence or of the tables; the pre-main sequence and the giant phases
  have none.
- **A scan before the bisection.** A light that crosses its threshold
  and comes back within one 1024th of the main sequence is not seen. A
  light that only rises or only falls across such an interval is placed
  exactly.
- **No mass threshold.** A planet losing its envelope is not followed
  by a threshold of its own. Between two bolometric dates the reference
  planets lose at most 0.11 % of their mass (0.23 % at a step of 1 %).
  The loss that asks for care is round a star without a corona, which
  has no XUV dates: there a planet lost 10 % of its mass in 0.11 Gyr
  (#1536).
- **No threshold on the orbit or the surface.** The design's thresholds
  on the semi-major axis, the eccentricity, the obliquity, the surface
  temperature and the pressure wait for the tracks that make them move
  (T5, T7).
- **No cycle.** The star's light is its evolution's: neither the 11-year
  cycle nor flares are modelled.

## Sources

1. Feulner, G. 2012, "The faint young Sun problem", *Rev. Geophys.* 50,
   RG2006, doi:10.1029/2011RG000375: section 2.1 and eq. 1, which is
   Gough 1981's law (read through Feulner, not in Gough's paper).
2. Kopp, G. 2016, "Magnitudes and timescales of total solar irradiance
   variability", *J. Space Weather Space Clim.* 6, A30,
   doi:10.1051/swsc/2016025: sections 1 and 2.1.2.
3. Tu, L., Johnstone, C. P., Güdel, M. & Lammer, H. 2015, "The extreme
   ultraviolet and X-ray Sun in Time: High-energy evolutionary tracks of
   a solar-like star", *A&A* 577, L3 (arXiv 1504.04546): section 4.
4. Jackson, A. P., Davis, T. A. & Wheatley, P. J. 2012, "The coronal
   X-ray–age relation and its implications for the evaporation of
   exoplanets", *MNRAS* 422, 2024,
   doi:10.1111/j.1365-2966.2012.20657.x: Table 2.
5. Woods, T. N. et al. 2005, "Solar EUV Experiment (SEE): Mission
   overview and first results", *J. Geophys. Res.* 110, A01312,
   doi:10.1029/2004JA010765: paragraph 5.
6. Barnes, R. et al. 2020, "VPLanet: The Virtual Planet Simulator",
   *PASP* 132, 024502 (arXiv 1905.06367):
   section 2.

## See also

- [Wiki study 105](https://github.com/cyboooooorg/map-generator/wiki/105-keyframe-thresholds),
  the literature read and the calibration's measures.
- [What is inside a star?](star-structure.md), the tracks the bolometric
  light comes from.
- [Why do some stars have spots, and how fast do they turn?](star-activity.md),
  the corona and its fading.
- [How does a planet's air set its outgoing heat and its albedo?](radiative-transfer.md),
  the climate whose tolerance the step is calibrated against.
