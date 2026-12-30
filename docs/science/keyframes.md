# At which dates of a star's life is a planet computed?

Seen from: the star's timeline, which holds a keyframe per marked date,
and the command `map-generator system --body <body> --date <Gyr>`, which
prints a body at any date. The engine computes a planet at a date other
than the present (`system::planet_at`, issue #1526); the dates at which
it is asked and kept are the star's marked dates, described here. The study behind this page is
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
the star's total light has moved by 2 %, or its high-energy light by
10 %, or the energy it has emitted so far at high energies by 2 %, since
the last marked date, and wherever the total light bends. Between two
marked dates a reader draws a straight line, which at the middle of the
two stays within a tenth of a kelvin of the computed surface temperature
on the reference systems, as long as the planet itself does not change
state in between.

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
model carries. (The 0.02 % of the chord rule below is not such a step:
it bounds how far the light stands off a straight line, not how often a
drift is followed.)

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
four values below are calibrated.

## In the app

### What you see

`map-generator system` reports the star with one keyframe at each marked
date and one at the present, each with its interior profile (a report of
5.5 MB for `--seed 7 --archetype earth-like=1`). A planet has its present
only; `map-generator system --body <body> --date <Gyr>` prints one body
at any date of the star's main sequence (the star as `A`, a planet as
`b`…), computed exactly, not snapped to a marked date. With `--root`, a
body's keyframe at a date, the star's too, is kept (one file per date)
and a second call does not draw again.

`map-generator world --body <body> --date <Gyr>` maps a planet at such a
date: the planet computed at that date, with the relief drawn from the
same seed under that date's tectonic regime and ocean, its plates
drifted from where they lie at the present (see [Do all rocky planets
have plate tectonics?](plate-tectonics.md#the-rewrite-the-drift)).

### How it computes them

`system::marked_dates` walks the star's main sequence, from its zero-age
main sequence to its end (or to the end of the tables, 20 Gyr). It marks
the first date, then each first date at which one of the quantities it
watches has moved past its threshold since the last marked date, then
the last date. With $L$ the bolometric luminosity
(`science::stellar::main_sequence`), $X$ the XUV luminosity
(`science::xuv`, zero while the star has no corona), $E$ the XUV energy
or the Balmer-continuum energy the star has emitted since its birth
(`science::xuv::History`) and $t_k$ the last marked date, the next one is
the first $t$ with one of:

$$
|L(t) - L(t_k)| > 0.02\,L(t_k) \qquad |X(t) - X(t_k)| > 0.1\,X(t_k)
$$

$$
\left|L(t_m) - \frac{L(t_k) + L(t)}{2}\right| > 0.0002\,L(t_m),
\quad t_m = \frac{t_k + t}{2}
$$

$$
|E'(t) - E'(t_k)| > 0.02\,E'(t_k), \quad E' = \max(E,\ 0.02\,E_\text{end})
$$

**In words:** a date is marked as soon as the total light has moved by
2 %, or the high-energy light by a tenth, or the light at the middle of
the interval stands off the straight line between its two ends by more
than two parts in ten thousand, or the energy emitted so far at high
energies has grown by 2 %. A corona that appears is a move from zero, so it
always marks its date. The energy is counted from a floor, 2 % of what
the star will have emitted at the end: without it, a corona gained late
would start from nothing and mark a date at every doubling of almost
nothing.

A planet on a kept orbit receives all of these in proportion, so the
thresholds are those of what it receives. Each rule answers one way a
planet moves:

- its climate follows the total light;
- the escape of its air follows the high-energy light;
- the air it keeps on the
  [cosmic shoreline](planet-atmospheres.md) and the mass it has lost follow the
  energy received so far, which goes on growing while the light itself
  barely moves;
- the light of the tables is bent at each row of a track (its logarithm
  is a broken line by date), sharply near the end of the main sequence:
  a straight line across a bend is off whatever the step in light.

The walk looks at 1024 evenly spread ages, then places each mark between
two of them by bisection:

```rust
// crates/system/src/marks.rs
let past = |from: f64, to: f64, share: f64| (to - from).abs() > share * from;
if past(from.luminosity, to.luminosity, thresholds.flux)
    || past(from.xuv, to.xuv, thresholds.xuv)
    || past(from.energy[0], to.energy[0], thresholds.fluence)
    || past(from.energy[1], to.energy[1], thresholds.fluence)
{
    return Ok(true);
}
let middle = luminosity(from.date + (to.date - from.date) / 2.0)?;
let chord = (from.luminosity + to.luminosity) / 2.0;
Ok((middle - chord).abs() > thresholds.chord * middle)
```

The code is in
[`crates/system/src/marks.rs`](https://github.com/cyboooooorg/map-generator/blob/main/crates/system/src/marks.rs).

**Orders of magnitude:** the marked dates of the reference systems'
stars, over their whole main sequence:

| Star | Total and XUV light alone (0.5 %, 10 %, before #1546) | All four rules |
| --- | --- | --- |
| 0.30 M☉ | 35 | 127 |
| 0.69 M☉ | 108 | 109 |
| 1.00 M☉ | 188 | 140 |
| 1.24 M☉ | 192 | 159 |
| 1.59 M☉ | 150 | 391 |
| 2.00 M☉ | 151 | 408 |
| 4.88 M☉ | 189 | 210 |

A red dwarf, which barely brightens in 20 Gyr, is marked by its
high-energy light and energy. The stars of 1.6 and 2 M☉ gain their
corona late: their XUV energy then grows from nothing, in 2 % steps from
its floor. Only the star is computed at all of its dates, when the system is
drawn; a planet is computed at one of them, or at any other date, when
asked (`system::planet_at`), on its kept orbit under the star at that
date, and does not depend on the dates asked before.

#### How the thresholds were calibrated (#1526, #1546)

No source gives the steps. They are calibrated against the tolerance the
climate itself is solved to: `ALBEDO_TOLERANCE_K`, 0.1 K
(`crates/system/src/climate/mod.rs`). A reader that draws a straight
line by date between two marked dates should not be further than that
from the planet computed at the date.

There are three measures.

**The star alone, on every interval** (tier 1,
`crates/system/src/marks_tests.rs`): between two marked dates the light
stays within its thresholds, the light at the middle within the chord's,
and the XUV energy within its own (the Balmer-continuum energy is only
bounded through the number of its dates).

**Reference system 8 on every interval** (a star of 1.59 M☉ that gains
its corona at 1.29 Gyr and leaves the main sequence at 2.32 Gyr; a
one-off measure, Wiki study 105): its planets d and e computed at both
ends and at the middle of each of the 216 intervals from 1.25 Gyr on,
planets b and c on the 204 intervals before 1.32 Gyr.

| Rules | Planet d: greatest error | Planet e: greatest error |
| --- | --- | --- |
| Light alone, 0.5 % and 10 % (from 2.05 Gyr on) | 0.29 K | 0.23 K |
| Light 1 %, chord, energy 5 % | 0.16 K | under 0.1 K |
| Light 1 % or 2 %, chord, energy 2 % | 0.050 K | 0.048 K |

The errors of the last two lines are those outside the planets' own
events, listed below. Between two dates planets b and c lose at most
0.12 % of their mass, measured at a bolometric step of 1 % (5 to 6 %
across the one interval the two lights alone left before the
corona, #1536).

**The eight reference systems on nine intervals per star** (tier 3,
`the_keyframe_thresholds_report`,
[`crates/regression/tests/keyframe_thresholds.rs`](https://github.com/cyboooooorg/map-generator/blob/main/crates/regression/tests/keyframe_thresholds.rs)):
the interval that holds the present and eight spread evenly along the
marks, every planet computed at both ends and at the middle.

| Bolometric step, with the chord and the energy | Measures | Median error | Greatest error |
| --- | --- | --- | --- |
| 0.5 % | 81 | 0.000 K | 0.027 K |
| 1 % | 80 | 0.000 K | 0.055 K |
| 2 % (kept) | 81 | 0.000 K | 0.037 K |
| 5 % | 81 | 0.000 K | 0.056 K |
| 0.5 %, without the chord nor the energy (before #1546) | 76 | 0.001 K | 0.29 K |

None of these measures was a jump of a planet (see below); each
candidate reads other intervals, hence the measures' count. With the
kept thresholds the XUV light at the middle is within 0.25 % of the
straight line, and the mass lost between two dates within 0.17 %.

What was chosen, and on what:

- **`FLUX_THRESHOLD`, 2 %.** Every step from 0.5 to 5 % holds the
  tolerance once the chord and the energy are watched, so the measure
  does not choose among them. 2 % is the design's first value; a larger
  step spares under a tenth of the dates.
- **`CHORD_THRESHOLD`, 0.02 %.** Near the end of the main sequence the
  slope of the tables' light about doubles at each row. A step of the
  light alone left it 0.12 % off its chord there at a step of 0.5 %,
  0.26 % at 1 %, and a planet at 1 500 K 0.15 to 0.5 K off. Of the
  candidates 0.01, 0.02 and 0.05 %, 0.05 % is the tolerance itself on
  such a planet; 0.02 % costs at most 9 more dates per star, on 12
  stars of 0.1 to 4.9 M☉. Marking every row instead would cost more: a
  star blends up to four tracks of 44 rows.
- **`FLUENCE_THRESHOLD`, 2 %.** Of the two steps measured on the
  planets of reference system 8, 2 and 5 %, the one that holds the
  tolerance. It is the costly rule: it more
  than doubles the dates of a star that gains its corona late.
- **`XUV_THRESHOLD`, 10 %**, the design's first value, kept: the XUV
  light read on a straight line between two dates 10 % apart is 0.25 %
  off at the median (1.9 % at a step of 25 %, 11 % at 50 %), far under
  the factor 2 to 3 by which stars scatter round the law itself
  (Jackson, Davis & Wheatley 2012).

What the measures do not cover:

- **A planet's own events.** On reference system 8 three changes of a
  planet's state fall inside an interval, and no step of the star's
  light can follow them (#1549): planet d's dynamo ends near 2.04 Gyr
  (its air falls by 19 % at once, 9.5 K off); planet e's water runs out
  between 1.360 and 1.369 Gyr (2 589 to 1 169 K, up to 96 K off over
  six intervals); planet d starts losing its
  steam on the very date the star gains its corona (3 003 to 1 490 K).
  The report prints apart an error past the tolerance and past a quarter
  of the move between the two ends, as a jump of the planet; an error on
  the way to an event, as planet e's, is not told from the reader's.
- **Nine intervals per star.** The tier-3 report reads nine of the
  hundreds of intervals a star has; before #1546 it read three, which
  hid the errors near the end of reference 8's star (0.29 K where it
  reported 0.058 K). Only reference system 8 was read on every
  interval.
- **The middle of an interval only.** The chord rule, its tier-1 test
  and the report all read the middle of two dates. Where the light only
  steepens, it can stand up to twice as far off the straight line
  elsewhere in the interval.
- **The mass on a wider sample.** The mass lost between two dates is
  measured on the eight reference systems only (#1536).
- **Few temperate planets.** Most planets with a surface are hot rocks
  of reference systems 6 and 8. The one temperate planet, reference 7's
  asked Earth, reads 287.99 to 288.01 K on eight of its nine
  intervals, so it says little; on the ninth, near 8.5 Gyr, it is at
  485 K, past a change of state that none of the intervals read holds.

### Where it departs from the science

- **A planet at a date is computed on demand.** The draw emits the
  planet's present only. A moon at a date is refused (#1527), and a
  planet's own events between or on marked dates are not followed
  (#1549). An asked Earth or Mars keeps its measured day at every date
  (#1534).
- **A world at a date knows no history.** `world --date` builds the map
  from the planet's state at that date alone, as if that state had
  always held: the erosion is run whole under that date's climate, and
  the regimes the planet went through before are not read. The relief
  is drawn from the planet's seed under that date's tectonic regime and
  ocean share: the continents are the present's, carried by their
  plates, while the planet has plates at the present and at the date,
  with coasts that follow the ocean, and another draw once the regime
  differs (a planet that has plates today and none at that date).
  Dating such a change is an event's work (#1549), and so is a rule for
  the continents across it.
- **The corona's date.** The star's state holds neither its XUV nor a
  corona flag. A planet at a date reads them from the star's history up
  to that date (`science::xuv::history`), and has the corona's light
  only where the star's effective temperature is strictly below
  `DYNAMO_LIMIT`, 7 200 K (`has_corona`, `crates/science/src/xuv.rs:150`,
  read at `xuv.rs:268` and in `History::exposure`, `xuv.rs:395`). So at the exact date the star
  gains its corona, `planet_at` returns the corona side if the
  temperature there is below the limit, which holds at the marked date
  (checked on a 1.59 M☉ star: 7 199.999999999994 K, XUV light present;
  one date earlier in the same float, 7 200.000000000001 K, none). The
  corona's boundaries of the history up to a date are those of the
  history up to the end of the main sequence: checked on 1.59 and
  2.0 M☉ at solar metallicity, at eight dates each
  (`crates/science/src/xuv_tests.rs`), not on other stars. The star's
  keyframes mark that date (a corona gained is a move from zero) but
  carry no XUV: the side is read through a planet at the date, not in
  the star's state. A planet's own events there are #1549.
- **The main sequence only.** The dates stop at the end of the main
  sequence or of the tables; the pre-main sequence and the giant phases
  have none.
- **A scan before the bisection.** A light that crosses its threshold
  and comes back within one 1024th of the main sequence is not seen. A
  light that only rises or only falls across such an interval is placed
  exactly.
- **No threshold of the planet's own.** A planet's mass and air are
  followed through the energy its star has emitted, not through a
  threshold on the planet: between two dates the reference planets lose
  at most 0.17 % of their mass (#1536). A planet that changes state by
  itself (a dynamo that ends, water that runs out) is not followed
  (#1549).
- **The Balmer-continuum energy is read at the scan's ages**, as a
  straight line between two of them, so a mark it sets is placed within
  a 1024th of the main sequence.
- **No threshold on the orbit or the surface.** The design's thresholds on the
  semi-major axis, the eccentricity, the obliquity, the surface temperature
  and the pressure wait for the tracks that make them move between two dates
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
