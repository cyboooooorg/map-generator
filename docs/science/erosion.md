# How do rivers wear the land down?

Seen from: the map's relief once its rivers have worked on it. The
water of [How does water find its way to the sea?](rivers-and-lakes.md)
cuts into the relief of [Why are mountains lower on heavier
planets?](mountains-and-gravity.md) and drops what it carries further
down (#635). The study behind this page is study
[84](https://github.com/cyboooooorg/map-generator/wiki/84-fluvial-erosion-stream-power)
of the Wiki, the erosion literature study of track T1 (#603).
[In the app](#in-the-app) says what the map does with it.

## Short answer

A river erodes its bed faster where it carries more water and where it
runs steeper. Geomorphologists write it as the stream-power law: the
lowering rate is a power of the discharge times a power of the slope
(Whipple & Tucker 1999; Lague 2014). Part of what is torn off settles
again further down, more of it where the river is small for the load it
carries (Davy & Lague 2009; Hergarten 2020b).

The map runs that law on its own rivers (#635), for 2.5 million
years: the time real rivers take to readjust to a change of their
relief (Whipple 2001), not the much longer time they take to wear a
range flat. Over that time an Earth-like world loses some 60 m of its
land on average.
Pits are cut open or filled, so the map holds fewer lakes, but its land
stays much higher than Earth's: rivers alone, over a sourced time, do
not make Earth's lowlands (#1340).

## The science

### The stream-power law

The rate at which a river lowers its bed, $E$, grows with its discharge
$Q$ and its slope $S$:

$$
E = K\,Q^{m}\,S^{n}
$$

Whipple & Tucker (1999) derive it from the hydraulics: the erosion rate
is a power $a$ of the stream power per unit bed area (their eq. 2),
whose channel width grows as $W = k_w Q^{b}$ (eq. 6, $b = 1/2$ after
Leopold & Maddock 1953). Then $n = a$ (eq. 10c), and on discharge
$m = a(1 - b)$ (study 84, § 3.3), so $a = 1$ gives $m = 0.5$ and
$n = 1$. On bedrock channels Lague (2014) measures $b = 0.35 \pm 0.11$
instead, which would give $m = 0.65$ (study 84, § 3.3). Global
landscape models use the same law on discharge, with
the same exponents (Salles 2019, eq. 5; Salles et al. 2023).

**The exponents in the field.** The ratio $m/n$, the river's concavity,
is "predicted to fall into a narrow range near 0.5 (0.35 < m/n < 0.6)"
(Whipple & Tucker 1999, p. 17,664); over 5,033 basins its median is
0.425, its interquartile range 0.225–0.575 (Gailleton et al. 2021).
The slope exponent is above 1: about 2 at steady state (Lague 2014,
p. 41), 1.3 to 2.3 in a global fit to ¹⁰Be rates (Ruetenik et al.
2023). $n = 1$ is the convention of the implicit solvers (Braun &
Willett 2013; FastScape), kept because it makes each step exact.

**In words.** Double the water and a river cuts about 1.4 times faster;
double the slope and it cuts twice as fast. Big rivers on steep ground
do most of the work.

### Gravity and the liquid

The same derivation puts the weight of the liquid in the erodibility
$K$ (Whipple & Tucker 1999, eq. 10a):

$$
K = k_e\,k_w^{-a}\,k_q^{a(1-b)}\,f(q_s)\,\rho^{a}\,g^{a}
$$

On discharge the $k_q$ term drops out. With $a = n = 1$, a planet's
erodibility is Earth's times $\rho_{\ell}\,g / (\rho_{w}\,g_{\oplus})$,
the liquid's density $\rho_{\ell}$ times the surface gravity $g$ over
water's on Earth. That assumes the bed's own erodibility $k_e$ and the
width coefficient $k_w$ are Earth's; no source gives them for another
planet or another liquid. Eq. 10a's sediment term $f(q_s)$ is left
out here: the deposition below takes its place.

### Deposition

A river does not carry all it erodes to the sea. Davy & Lague (2009)
let each grain travel a length $\xi(q)$, "the average travel distance
of a particle in the flow before being trapped on topography", that
grows with the discharge. Hergarten (2020b, eqs. 28 and 32) writes the
deposition per unit area as $G\,Q_s/A$: the sediment flux $Q_s$ over
the drained area $A$, times a dimensionless $G$, "exactly the relation
proposed by Davy and Lague (2009)". That holds under uniform rain: the
transport length grows with the water flux, so FastScape weights $A$
by the precipitation (Yuan et al. 2019; `StreamPowerLaw.f90`). The map
weights it by the runoff, $A = Q/\bar p$, with $\bar p$ the land-mean
runoff of the world, so that a dry basin's sediment settles sooner
than a wet one's (the user's decision, 2026-12-14, #635). At
equilibrium a river with deposition runs steeper by $1 + G$ (Hergarten
2020b, eq. 33).

**Orders of magnitude.** Guerit et al. (2019) measure $G$ from the
slopes of rivers where they leave their catchment for their fan, on 29
experiments and 68 natural rivers: "a continuum from detachment-limited
(G = 0) to transport-limited behavior (G > 0.4 from the studied
examples)". Hergarten (2020b, Sect. 6) gives their natural rivers a
median of 1.6 for $n = 1$.

### How long

Earth's relief is still being built: uplift and erosion run together.
The map's relief has no uplift once it is drawn, so the erosion must
stop at the time a river takes to readjust to a change, not at the time
it takes to wear the relief down. Whipple (2001) puts that response
time at "0.25 to 2.5 Ma, depending on the non-linearity of the incision
rule and the magnitude and type of perturbation", a minimum by his own
statement. Without uplift, stream power wears an orogen down in
"relatively short postorogenic decay times of 1–10 Myr" (Baldwin,
Whipple & Tucker 2003); real orogens last far longer, held up by
isostasy, thresholds and landslides (Baldwin et al. 2003; Egholm,
Knudsen & Sandiford 2013).

**Orders of magnitude.** Basins dated by ¹⁰Be erode at a median 54 m
per million years (Portenga & Bierman 2011, 1,149 basins), and the
large rivers carry 54 mm per thousand years of rock off the land
(Wittmann et al. 2020). Basin slope is the strongest single correlate
of those rates; mean elevation is a weak one (Portenga & Bierman 2011).

### How depressions end

A closed depression does not last once its basin stops subsiding.
"Although fluvial incision and sediment deposition make large
depressions rare in landscapes with long fluvial histories ... most
depressions within DEMs are artifacts" (Lindsay 2016, p. 846). For
tectonic lakes, "post-tectonic lake extinction is ensured by sediment
overfill and/or outlet erosion", and "the evaporation rate at the lake
surface is revealed as a key factor triggering drainage closure"
(García-Castellanos 2006, abstract): a lake that overflows ends, while
one whose evaporation takes all its inflow can stay closed. The Ebro
basin stayed closed for about 15 Myr, then opened by "lake capture by
escarpment erosion and lake level rise associated with sediment
accumulation" (García-Castellanos et al. 2003, abstract).

Which of the two ends a lake depends on its height over its base level,
the level its outlet river falls to. "Lakes slightly above the base
level undergo very little incision in the outlet [...] and extinguish
very slowly, mostly by sediment overfilling. High-altitude lakes, in
contrast, disappear soon after opening", and "lake extinction will not
occur if the bottom of the lake is below the base level"
(García-Castellanos 2006).

On a map, filling a depression to its spill "mimics the inundation";
breaching its outlet down to its pit cuts a long, deep channel (Lindsay
2016, p. 849). Soille (2004a, abstract) removes each pit by a hybrid of
the two, at the least total change of height. Both correct a height map,
where a fill needs no rock; a real fill is the catchment's sediment.

**Orders of magnitude.** Averaged onto the map's grid, ETOPO 2022's
land lies 12.1 % inside the filled depressions at 15 km, 103 m deep on
average, and 9.6 % at 115 m at 60 km (study 92, § 2). The largest are
endorheic basins (the Caspian, the Tarim, Lake Chad, Lake Eyre), and
some are basins whose outlet is narrower than a cell. The Black Sea is
one of these, closed on the grid and joined to the Caspian's hollow.
With it and the Baltic counted as sea, the depressions cover 11.7 % of
the land, 73 m deep (15 km), and 8.9 %, 77 m deep (60 km).

Most of them overflow. Under the measured rain (CRU CL 2.0), in the
engine's water balance, the depressions that hold their water cover
4.4 % of the land, 104 m deep on average, at 15 km, with the Black Sea
and the Baltic as sea (4.9 %, 176 m, with them closed; study
[116](https://github.com/cyboooooorg/map-generator/wiki/116-closed-basins-share),
§§ 10 and 11).

A closed basin does not stay closed for ever. The sediment its rivers
bring stays in it and raises its floor until the lake overflows, and the
outlet wears down: the two ends of a tectonic lake in García-Castellanos
(2006), quoted above. A basin with no room
left for its sediment fills and spills (Carroll & Bohacs 1999's
overfilled basins).

### Hillslopes

Soil also creeps down slopes, as a diffusion of the height, $D \approx
0.003$ m² yr⁻¹ on the Oregon Coast Range (Roering et al. 1999, via
Roering & Gerber 2005). Over 2.5 million years it spreads a height over
$\sqrt{D\tau} \approx 87$ m, $1/173$ of a 15 km cell. Crossing one cell
would take it $L^2/D \approx 7.5 \times 10^{10}$ years. At the map's
scale it does nothing (study 84, § 9).

## Calibrations

**Erodibility $K$.** Fitted so that the Earth reference world's land
erodes at a mean of 54 m per million years at the start of the pass:
the area mean of $K\sum_k (Q\,w_k)^{m}S_k$, the solver's own sum over a
cell's lower neighbours, over the land that erodes. Perennial ice and
the floors of depressions (a lake's, or an overflowing one's) are left
out: they do not erode, and the rate is measured on eroding basins (the
user's decision, 2026-12-14). The rate is measured,
the median of ¹⁰Be basin rates (Portenga & Bierman 2011) and the
large-river rate (Wittmann et al. 2020); $K$ is a calibration against
it. Searched and not found (study 84, § 4): an erodibility measured on
discharge with $m = 0.5$ and $n = 1$ for mixed rock (the published
values are per lithology and on drainage area, Stock & Montgomery 1999,
or a model's own, Salles 2019; Salles et al. 2023), and any correction
of $K$ or of the slope for cells of 15 to 60 km. Slopes are gentler
on coarser cells, so $K$ is fitted once per cell size: at 15, 60 and
240 km, on the earth-like reference world, and interpolated between
them (the user's decision, 2026-12-14, #635). Each world's own rain and
relief then set its rate. Other planets scale it by $\rho_{\ell}\,g$
([Gravity and the liquid](#gravity-and-the-liquid)).

The fit, on reference request 7's `earth-like` at its present keyframe
(`world::erodibility_fit`; the tier-3 test
`the_erodibility_table_erodes_the_reference_at_the_earth_rate` in
`crates/regression/tests/erosion_census.rs` refits it and fails beyond
1 %), in m$^{1-3m}$ s$^{m}$ per year with $Q$ in m³ s⁻¹, for liquid
water at Earth's gravity (the reference world's own factor
$\rho_{\ell}\,g$ divided out), refitted at world engine 69, whose
plates are grown over the crust (#1600,
[plate tectonics](plate-tectonics.md#the-rewrite-worldrelief-plates)):
shorter collisions leave the land less high ground, and gentler slopes
need more erodibility for the same erosion. At world engine 66 and
system engine 133, whose seas recharge the air little by little (#1649,
[how rain fades inland](precipitation.md#how-rain-fades-inland)), it
was 10.42, 6.662 and $4.555 \times 10^{-4}$. At world engine 63 it was
10.27, 6.694 and $4.799 \times 10^{-4}$, at 59, before the
[dry west](precipitation.md#the-dry-west-of-the-continents), 10.19, 6.621 and
$4.733 \times 10^{-4}$, and before the rain faded inland over 1500 km
(world engine 48)
11.41, 7.948 and $6.464 \times 10^{-4}$:

| Cell | $K$ |
| --- | --- |
| 15 km | $1.167 \times 10^{-3}$ |
| 60 km | $8.522 \times 10^{-4}$ |
| 240 km | $5.103 \times 10^{-4}$ |

Between the sizes $\ln K$ is linear in the logarithm of the cell size;
outside them the nearest end holds. This form is a calibration too: no
source gives $K$ against the cell size (the user's decision,
2026-12-15). The cell size is the
grid's, $\pi r / 2n$ for $n$ cells per face side.

**Time steps.** The 2.5 million years are cut into 10 steps of
250,000 years. The implicit step is stable at any length for $n = 1$
(Braun & Willett 2013), but the routing, the lakes and the deposition
are redrawn only between steps. On the probe of #635 (`earth-like`,
oracle seeds 1 to 16, 60 km), 10 steps lowered the land by 63.7 m
against 68.8 m at 20, and left lakes on 2.4 % of the land against
2.3 %: 10 was kept (the user's decision, 2026-12-14). No source gives a
step for a pass without uplift on cells of 15 to 240 km.

**Under-relaxing the deposition.** With $G = 1.6$, past the proof of
Yuan et al. (2019), the Gauss–Seidel pass falls into an oscillation of
period 2 (#1351): from the second pass on, 99.5 to 100 % of the squared
change comes from cells whose change flips sign at every pass, mostly
downstream of overflowing depressions. It damps slowly, so a step
stopped either at the second pass or about 20 passes later, on one side
of the oscillation, with a few thousand cells tens to hundreds of metres
from the fixed point. From the second pass on, the deposition is
therefore $\omega$ times the new one plus $1 - \omega$ times the last,
with $\omega = 1/2$. The value is a calibration: searched and not
found, a published $\omega$ for this iteration (FastScape,
fastscapelib, Yuan et al. 2019, Hergarten 2020b). What the sources give:

- Relaxing an iteration by $\omega$ maps an eigenvalue $\mu$ of the
  iteration to $1 - \omega(1 - \mu)$; the best $\omega$ for eigenvalues
  between $\mu_{\min}$ and $\mu_{\max}$ is $2/(2 - \mu_{\min} -
  \mu_{\max})$ (Saad 2003, Example 4.1, written for Richardson's
  iteration). A mode of period 2 ($\mu = -1$) vanishes at $\omega =
  1/2$; if the fast modes ($\mu \approx 0$) count too, the best is
  $2/3$. Both assume no slow mode with $\mu > 0$, which would push the
  best towards 1; the spectrum of this nonlinear, capped iteration is
  not known, so the measurements below choose.
- Averaging, $x \leftarrow (x + T x)/2$, is the classic remedy where
  the plain iteration oscillates: Krasnosel'skii (1955) proved it
  converges for nonexpansive maps under compactness conditions, and
  Mann (1953) wrote the weighted form. Nothing shows this iteration
  nonexpansive: the result backs the method, not the value.
- FastScape has no such damping: it relaxes only its Newton solve of
  one cell for $n \ne 1$ (`omega = 0.875/n`, `StreamPowerLaw.f90`), and
  Yuan et al. (2019) show the plain iteration converging up to $G = 10$
  on their tests, without counting its passes past $G = 2$. Hergarten
  (2020b) solves the linear model directly, without iteration, but on a
  single flow direction and without the deposition's cap
  ([Where it departs](#where-it-departs-from-the-science)): neither
  holds here.

Measured on the oracle's worlds at 15 km (world engine 24, main
061fda71, #1380; the planets have moved since the first measure
of #1351, at c3428f0c), each step against a reference solved to 1/100 of the tolerance,
over the land: the passes of the ten steps, then the error of steps 2
to 10 and the RMS error of step 1, which starts without a deposition to
start from:

| World | $\omega$ | Passes | RMS error | Largest error | Cells > 10 m off | Step 1 RMS |
| --- | --- | --- | --- | --- | --- | --- |
| `earth-like` 1 | none | 86 | 1.09–1.73 m | 64–125 m | 1.8k–3.8k | 1.81 m |
| | 0.4 | 22 | 0.34–0.93 m | 29–152 m | 80–870 | 1.98 m |
| | 1/2 | 22 | 0.47–0.57 m | 34–106 m | 250–370 | 1.24 m |
| | 0.6 | 22 | 0.61–0.78 m | 47–76 m | 440–710 | 0.71 m |
| `super-earth` 6 | none | 211 | 0.29–0.84 m | 103–551 m | 0.6k–1.8k | 0.79 m |
| | 0.4 | 33 | 0.35–0.47 m | 73–337 m | 1.1k–1.5k | 0.76 m |
| | 1/2 | 33 | 0.37–0.44 m | 79–279 m | 1.3k–1.5k | 0.33 m |
| | 0.6 | 32 | 0.41–0.49 m | 88–320 m | 1.6k–2.0k | 0.40 m |
| `super-earth` 7 | none | 87 | 0.64–0.78 m | 202–318 m | 1.9k–2.3k | 0.85 m |
| | 0.4 | 22 | 0.19–0.29 m | 43–110 m | 440–800 | 1.02 m |
| | 1/2 | 22 | 0.20–0.27 m | 52–131 m | 450–630 | 0.66 m |
| | 0.6 | 22 | 0.22–0.30 m | 59–112 m | 520–740 | 0.40 m |

Between 0.4 and 0.6 the passes barely change (32 or 33 on
`super-earth` 6). On the RMS error and the cells off, $1/2$ is never
the worst of the three; on the largest error it is, on `super-earth` 7.
On the first step, 0.4 is the furthest off on all three worlds. 0.7 did
worse than $1/2$ everywhere (#1351). On the seven oracle worlds, $1/2$
cut the passes from 38–211 to 22–33, 1.7 to 6.4 times fewer.

The stopping rule stays FastScape's: a rule on the land alone, or on
each cell (Yuan et al. 2019 stop on the largest change, below $10^{-3}$
of the uplift of a step, and the pass has no uplift), took more passes
undamped (#1351). Damped, the change between two passes is about half
the distance to the fixed point, so the rule stops a little earlier
than its tolerance says; the errors above include it.

**Breach passes.** The breach of the open depressions (In the app), and
that of the filled ones after each step, repeat until no height changes,
at most 16 times. On the erosion census (oracle seeds 1 to 16,
`earth-like` and `super-earth` at 15 km, the 26 worlds that erode) the
last pass that changed a height was the 4th to the 8th for the open
depressions alone (world engine 37, allowed 64 passes), and the 2nd to
the 13th with the filled ones (world engine 59, 286 breaches, each ended
before the limit). It is a numerical budget: no source gives one, and the
passes end on their own.

The duration, $G$ and the exponents are not calibrated: they come from
their sources (above).

## In the app

The world pass of #635 (track T1, #603), world engine 24, its
deposition under-relaxed since engine 25 (#1380), its overflowing
lakes filled by their sediment since engine 28 (#1415), its
overflowing depressions breached before its steps since engine 29
(#1420), its overflowing lakes' net evaporation taken off their water
since engine 33 (#1408), its breach cutting outlets only since engine 37
(#1468), its closed basins opened once their sediment fills them since
engine 59 (#1582). It runs on a
world with a zonal climate, a sea, land and a water cycle, where water
can be liquid at the surface (`can_be_liquid`) and the surface liquid
(`surface::Forcing::liquid`) is water: the erosion by other liquids
waits on its study (#1343); elsewhere the relief stays as drawn.
`world::build` runs, in order: the relief, a first climate on it (the
precipitation and the potential evaporation of each cell, and its
perennial ice), the erosion, the sea placed back at the ocean share in
the basin it was in (`relief::move_sea`), then the climate again on the eroded
relief and the surface (drainage, lakes, layers) on it
(`crates/world/src/build.rs`, `eroded_relief`;
`crates/world/src/surface/erosion.rs`).

- **law**: $E = K\,Q^{0.5}S$, with $Q$ the discharge of the routing
  (`hydrology.discharge`, Freeman's partition with $p = 1.1$, Fu's
  runoff: [rivers and lakes](rivers-and-lakes.md#in-the-app)) and $S$
  the drop to each lower neighbour over the great-circle distance;
- **values**: $\tau = 2.5$ Myr (the upper end of Whipple 2001's
  response time) in 10 steps, $G = 1.6$ (Hergarten 2020b's median), $K$
  from the [calibration](#calibrations) at the grid's cell size, scaled
  by $\rho_{\ell}\,g$ (liquid water's density: the only liquid that
  runs, #1343); no hillslope diffusion;
- **solver**: FastScape's implicit step (Braun & Willett 2013; Yuan et
  al. 2019). In the drainage order, receivers first, each cell's new
  height is $h = (h^{*} + \sum_k F_k h_k)/(1 + \sum_k F_k)$, with
  $F_k = K\,\Delta t\,(Q\,w_k)^{m}/L_k$ over its lower neighbours $k$
  (`StreamPowerLaw.f90`), $w_k$ their shares of its water, $L_k$ their
  distance and $h_k$ their height (0, the sea's surface, for a sea
  cell), and $h^{*}$ its height raised by the deposition
  $G\,Q_s\,\bar p\,\Delta t/Q$, at most the volume $Q_s\,\Delta t$
  reaching it over its area. The sediment flux comes from upstream, so
  the step repeats, Gauss–Seidel, until the RMS change of the heights is
  less than $10^{-4}$ of the largest absolute height (ocean depths
  included) plus $10^{-4}$ m, at most 100
  times (FastScape's defaults), each step starting from the deposition
  the previous one converged on; from the second pass on, the
  deposition is under-relaxed, half the new one plus half the last
  ($\omega = 1/2$, [calibration](#calibrations));
- **ice and lakes**: a cell under perennial ice receives deposition and
  is not eroded (glacial erosion is #1340); a depression's floor is
  neither eroded nor raised by the deposition; the sediment reaching a
  depression's floor fills it in proportion to its depth, up to its
  spill level, as FastScape fills its lakes ([study
  90](https://github.com/cyboooooorg/map-generator/wiki/90-open-lakes-and-the-reliefs-depressions),
  #1415): a depression that overflows keeps what its free volume takes
  within the step and passes all the rest on, as FastScape's lakes do,
  whatever its lake evaporates; a closed lake has no outlet, and the
  rest is lost (a departure, below);
- **filled basins**: a depression whose free volume a step's sediment has
  filled is opened after that step, as the open depressions below are,
  even if its lake would evaporate all its water: it has no room left to
  hold a lake (García-Castellanos 2006; study
  [116](https://github.com/cyboooooorg/map-generator/wiki/116-closed-basins-share),
  § 11, #1582);
- **open depressions**: before the steps, the outlet of each depression
  whose lake overflows is cut, and nothing is filled (#1420, #1468;
  studies
  [92](https://github.com/cyboooooorg/map-generator/wiki/92-breaching-the-reliefs-open-depressions)
  and
  [104](https://github.com/cyboooooorg/map-generator/wiki/104-rock-of-the-breach-and-closed-basins)).
  The cut follows the path a priority-flood from the sea
  reached the pit by (Soille, Vogt & Colombo 2003, via Lindsay 2016),
  through the other open depressions on its way, down to the first cell
  lower than the pit, to the sea or to the floor of a closed depression.
  Every cell of the path above the pit is lowered to the pit's height, or
  to its base level when that is higher: the sea's surface, or the closed
  floor the path ends on. So a closed depression downstream keeps its floor
  and its rim, and a pit under its base level stays a hollow, which the
  steps' sediment fills. The water a cut outlet lets through may make
  another depression overflow, so the breach repeats until nothing
  changes ([calibration](#calibrations)); a depression that holds its
  lake keeps its rim (García-Castellanos 2006) until its sediment fills
  it. Without erodibility
  nothing is cut.

What it does, on the oracle's seeds 1 to 16 at 15 km
(`the_erosion_census`, tier 3, world engine 59), medians, shares of the
land:

| `earth-like` | Under 500 m | Above 2 km | Above 4 km | Lakes | Closed |
| --- | --- | --- | --- | --- | --- |
| Relief alone | 31.9 % | 19.8 % | 7.1 % | 13.7 % | 27.9 % |
| Eroded | 34.0 % | 18.5 % | 6.2 % | 3.2 % | 18.7 % |
| Earth | 56.0 % | 10.9 % | 1.77 % | 1.8 % | 23.7 % |

Earth's hypsometry is ETOPO 2022 with the ice surfaces (computed in
study 84 on a 0.25° grid), its lakes HydroLAKES (Messager et al. 2016)
and its closed basins the engine's water balance on ETOPO's 15 km grid
under the measured rain, the Black Sea and the Baltic as sea (study 116,
§ 11; 25.1 % with them closed; Wang et al. 2018's map gives
21.8 %). The land of an `earth-like` loses 60 m on average (median; 46
to 86 m: the drop of its mean height
above the sea, the sea level placed back included). The pass runs on 10
of the 16 `super-earth` seeds, where the land's mean height drops by
34 m in the median, 11 to 63 m: their rivers end mostly in closed
basins, whose floors the pass does not erode. On all 26 worlds the breach
and each step remove rock on the whole; none adds any (world engine 37).
`mars-like`, `venus-like`, `mercury-like` and `lava-world` have
no sea or no liquid water at the surface, and `ocean-world` no land: the
pass does not run on them.

### Where it departs from the science

- **The slope exponent.** $n = 1$ where the field measures 1.3 to 2.3
  (Ruetenik et al. 2023) or about 2 (Lague 2014): with $n > 1$ the
  steep reaches would erode faster against the gentle ones.
- **The hypsometry.** The land stays far from Earth's: the probe needed
  25 to over 50 million years of erosion, 10 to 20 times the response
  time, to reach ETOPO's shape. The duration is not stretched to fit
  it; the gap is followed in #1340 (the W2 relief, glacial erosion
  after Egholm et al. 2009, isostasy), see [W2 hypsometry
  departures](mountains-and-gravity.md#w2-hypsometry-departures).
- **Lakes and closed basins.** The lakes cover nearly twice
  Earth's share of the land (#1631); their water balance decides which
  of those the erosion leaves hold water ([rivers and lakes](rivers-and-lakes.md#where-it-departs-from-the-science)).
  Closed basins drain 18.7 % of the land, against 23.7 % on Earth by
  the same measure, since the rain reaches further inland and the
  basins full of sediment open (#1582). On a
  world like Earth the depressions that hold their water cover 4.8 % of
  the land, 117 m deep on average, against 4.4 % and 104 m on Earth
  ([depth of the closed
  hollows](mountains-and-gravity.md#depth-of-the-closed-hollows), #1433).
  On the `super-earth` seeds that erode, whose sea leaves ocean floor
  dry, they stay hundreds of metres deep.
- **The breach.** The outlets of the open depressions are cut at once,
  before the steps, all the way to the pit or the base level: this
  stands for the outlet erosion of a basin's history, not a process the
  steps model. A real outlet wears down over millions of years while
  sediment fills its lake (García-Castellanos 2006), and nothing bounds
  the cut by the river's power or the rock's strength: the deepest on
  the census's `earth-like` worlds is 6.8 km at 15 km (9.9 km before the
  closed hollows were raised; probe of world engine 37, study
  [106](https://github.com/cyboooooorg/map-generator/wiki/106-depth-of-the-closed-basins),
  § 4). The rock cut is removed, not laid down downstream.
- **The deposition's cap.** A cell keeps at most the sediment that
  reaches it. FastScape has no such cap; without it the deposition
  $G\,Q_s\,\bar p/Q$ grows without bound where the runoff, so $Q$,
  nears 0 under a world's mean runoff $\bar p$, and the iteration
  diverged on desert cells ($Q$ down to $10^{-21}$ m³ s⁻¹, heights past
  $10^{38}$ m on `earth-like` seed 1 at 15 km, #635).
- **The lakes' sediment.** FastScape's lakes all spill: each fills
  with the sediment reaching it, the rest going on downstream
  (`StreamPowerLaw.f90`). The map's overflowing lakes do the same
  (#1415). Its closed lakes have no outlet, so what exceeds a full
  closed lake within a step is lost: mass is lost in the step where a
  closed lake fills up. The basin then opens (#1582), and its rivers
  carry the next steps' sediment on.
- **The filled basins' outlet.** It is cut at once, down to the raised
  floor, like the open depressions' (above), whatever the climate. No source was
  found that says how much water a filled basin needs to open.
- **Ice.** A cell under perennial ice receives deposition but is not
  eroded: the stream-power law is for rivers, and glacial erosion
  (Egholm et al. 2009) is not modelled (#1340). The breach does not look
  at the ice: an outlet that crosses it is cut like any other.
- **The sea level after the pass.** The pass keeps the ocean share,
  which the system's climate reads, not the sea's volume. The level is
  the one at which the connected sea alone covers that share: the basins
  apart from it take no part of the share, as Earth's 0.71 leaves the
  Caspian out (#773; [study
  95](https://github.com/cyboooooorg/map-generator/wiki/95-sea-level-and-detached-basins)).
  The sea stays in its basin: it is the connected set that holds the
  largest area of the sea before the pass, which carved the rivers
  towards it, and not the largest set of all, which a rival basin can
  become (#1468; study 104, § 8).
  The connected sea's area jumps when a sill drowns, so some shares are
  reached by no level: the sea then takes the nearest area it can.
  Measured at 15 km (world engine 37, oracle seeds 1 to 16, the worlds
  that erode): an `earth-like` sea is within 0.01 points of its share; 7
  of the 10 `super-earth` seas are within a point, seeds 9 and 12 fall
  2.3 and 2.4 points short (12.1 % for 14.4 %, 17.7 % for 20.1 %), and
  seed 1 covers 52.5 % of the sphere for a share of 42.4 %. The land of
  the basins apart may lie under the sea level, on 9 % of a
  `super-earth`'s sphere (median; at most 23 %).
- **Lakes that fill up close their basins.** A lake raised by its
  sediment holds less water, so a depression that used to overflow can
  end its water instead: on some `super-earth` seeds the closed basins
  grow (24 % to 59 % of the land on seed 7, world engine 59) while the
  lakes shrink. A depression filled to its spill level opens; one only
  partly filled does not.
- **The grid.** $K$ carries no correction for 15 to 60 km cells, which
  flatten slopes; none was found. Large rivers' profiles are the part
  least sensitive to resolution (Hergarten 2020a), and an MFD routing
  reduces the dependence (Armitage 2019).
- **$G$ past the proof.** The Gauss–Seidel pass is proven to converge
  only where its matrix is strictly diagonally dominant, $G \le 1$ with
  the precipitation weight (Yuan et al. 2019, Sect. 2); its convergence
  "slows down strongly" towards the transport-limited end (Hergarten
  2020b, Sect. 1). At 1.6 the pass oscillates with a period of 2
  instead; under-relaxed ([calibrations](#calibrations)), it settles in
  some 20 to 35 passes per world, but a few hundred to 1500 cells per
  step still stop tens to a few hundred metres from the fixed point,
  and it holds
  only with the deposition's cap (above), which bounds it in the driest
  cells.
- **The anchor.** 54 m per million years is a net denudation rate,
  used for the erosion term alone, before deposition.
- **Another planet.** The gravity and liquid factor holds only if the
  bed and the channels' width answer as on Earth (above).

## Sources

- Study [84](https://github.com/cyboooooorg/map-generator/wiki/84-fluvial-erosion-stream-power)
  of the Wiki, "Fluvial erosion and sedimentation": the study behind
  this page, with the pages read and the probe's full tables.
- Study [90](https://github.com/cyboooooorg/map-generator/wiki/90-open-lakes-and-the-reliefs-depressions)
  of the Wiki, "Open lakes, the relief's depressions and the lakes'
  sediment": the overflowing lakes' sediment (#1415).
- Study [92](https://github.com/cyboooooorg/map-generator/wiki/92-breaching-the-reliefs-open-depressions)
  of the Wiki, "Breaching the relief's open depressions": ETOPO 2022's
  depressions on the map's grid, where the map's come from, and the
  breach (#1420).
- Study [95](https://github.com/cyboooooorg/map-generator/wiki/95-sea-level-and-detached-basins)
  of the Wiki, "The sea level, the detached basins and the liquids other than
  water": the sea level placed back after the pass (#773).
- Study [104](https://github.com/cyboooooorg/map-generator/wiki/104-rock-of-the-breach-and-closed-basins)
  of the Wiki, "The rock of the breach, and the depth of the closed
  basins": the breach that only cuts (#1468).
- Study [106](https://github.com/cyboooooorg/map-generator/wiki/106-depth-of-the-closed-basins)
  (the depth of the closed hollows and the deepest cut with it).
- Study [116](https://github.com/cyboooooorg/map-generator/wiki/116-closed-basins-share)
  of the Wiki, "Why the closed basins drain twice Earth's share": Earth's
  depressions that hold their water (#1582).
- Armitage, J. J. (2019). *Earth Surface Dynamics* 7, 67-75.
  [doi:10.5194/esurf-7-67-2019](https://doi.org/10.5194/esurf-7-67-2019).
- Baldwin, J. A., Whipple, K. X., Tucker, G. E. (2003). *Journal of
  Geophysical Research* 108(B3), 2158.
  [doi:10.1029/2001JB000550](https://doi.org/10.1029/2001JB000550);
  abstract only.
- Braun, J., Willett, S. D. (2013). *Geomorphology* 180-181, 170-179.
  [doi:10.1016/j.geomorph.2012.10.008](https://doi.org/10.1016/j.geomorph.2012.10.008).
  Not read; via Barnes (2018, arXiv:1803.02977) and the FastScape code.
- Carroll, A. R., Bohacs, K. M. (1999). Stratigraphic classification of
  ancient lakes: balancing tectonic and climatic controls. *Geology*
  27(2), 99-102. Search extracts read.
  [doi:10.1130/0091-7613(1999)027<0099:SCOALB>2.3.CO;2](https://doi.org/10.1130/0091-7613%281999%29027%3C0099:SCOALB%3E2.3.CO;2).
- Davy, P., Lague, D. (2009). Fluvial erosion/transport equation of
  landscape evolution models revisited. *Journal of Geophysical
  Research* 114, F03007.
  [doi:10.1029/2008JF001146](https://doi.org/10.1029/2008JF001146);
  abstract only.
- Egholm, D. L., Nielsen, S. B., Pedersen, V. K., Lesemann, J.-E.
  (2009). Glacial effects limiting mountain height. *Nature* 460,
  884-887. [doi:10.1038/nature08263](https://doi.org/10.1038/nature08263);
  abstract only.
- Egholm, D. L., Knudsen, M. F., Sandiford, M. (2013). *Nature* 498,
  475-478. [doi:10.1038/nature12218](https://doi.org/10.1038/nature12218);
  abstract only.
- ETOPO 2022: NOAA National Centers for Environmental Information
  (2022). ETOPO 2022 15 Arc-Second Global Relief Model.
  [doi:10.25921/fd45-gt74](https://doi.org/10.25921/fd45-gt74).
- FastScape: fastscape-lem/fastscapelib-fortran,
  `src/StreamPowerLaw.f90` and `src/FastScape_ctx.f90`, commits
  a5841094 and 45f9036b.
- Gailleton, B., Mudd, S. M., Clubb, F. J., Grieve, S. W. D., Hurst,
  M. D. (2021). Impact of changing concavity indices on channel
  steepness and divide migration metrics. *Journal of Geophysical
  Research: Earth Surface* 126(10), e2020JF006060.
  [doi:10.1029/2020JF006060](https://doi.org/10.1029/2020JF006060).
- García-Castellanos, D. (2006). Long-term evolution of tectonic
  lakes: climatic controls on the development of internally drained
  basins. In *Tectonics, Climate, and Landscape Evolution*, GSA Special
  Paper 398, 283-294.
  [doi:10.1130/2006.2398(17)](https://doi.org/10.1130/2006.2398(17)).
- García-Castellanos, D., Vergés, J., Gaspar-Escribano, J., Cloetingh,
  S. (2003). Interplay between tectonics, climate, and fluvial
  transport during the Cenozoic evolution of the Ebro Basin (NE
  Iberia). *Journal of Geophysical Research* 108(B7), 2347. Abstract
  read. [doi:10.1029/2002JB002073](https://doi.org/10.1029/2002JB002073).
- Guerit, L., Yuan, X. P., Carretier, S., Bonnet, S., Rohais, S., Braun,
  J., Rouby, D. (2019). Fluvial landscape evolution controlled by the
  sediment deposition coefficient: estimation from experimental and
  natural landscapes. *Geology* 47(9), 853-856.
  [doi:10.1130/G46356.1](https://doi.org/10.1130/G46356.1); abstract
  only.
- Hergarten, S. (2020a). Rivers as linear elements in landform
  evolution models. *Earth Surface Dynamics* 8, 367-377.
  [doi:10.5194/esurf-8-367-2020](https://doi.org/10.5194/esurf-8-367-2020).
- Hergarten, S. (2020b). Transport-limited fluvial erosion – simple
  formulation and efficient numerical treatment. *Earth Surface
  Dynamics* 8, 841-854.
  [doi:10.5194/esurf-8-841-2020](https://doi.org/10.5194/esurf-8-841-2020).
- Krasnosel'skii, M. A. (1955). Two remarks on the method of
  successive approximations. *Uspekhi Matematicheskikh Nauk* 10(1),
  123-127. [Math-Net.Ru record](https://www.mathnet.ru/eng/rm7954).
  Not read; the averaged iteration with weight 1/2, via its record and
  the literature on Krasnosel'skii–Mann iterations.
- Lague, D. (2014). *Earth Surface Processes and Landforms* 39, 38-61.
  [doi:10.1002/esp.3462](https://doi.org/10.1002/esp.3462).
- Leopold, L. B., Maddock, T. (1953). Not read; via Whipple & Tucker
  (1999), eq. 6.
- Lindsay, J. B. (2016). Efficient hybrid breaching-filling sink
  removal methods for flow path enforcement in digital elevation
  models. *Hydrological Processes* 30, 846-857. Read.
  [doi:10.1002/hyp.10648](https://doi.org/10.1002/hyp.10648).
- Mann, W. R. (1953). Mean value methods in iteration. *Proceedings of
  the American Mathematical Society* 4(3), 506-510.
  [doi:10.1090/S0002-9939-1953-0054846-3](https://doi.org/10.1090/S0002-9939-1953-0054846-3).
  Not read; cited for the weighted form only.
- Messager, M. L., Lehner, B., Grill, G., Nedeva, I., Schmitt, O.
  (2016). Estimating the volume and age of water stored in global lakes
  using a geo-statistical approach. *Nature Communications* 7, 13603.
  [doi:10.1038/ncomms13603](https://doi.org/10.1038/ncomms13603).
- New, M., Lister, D., Hulme, M., Makin, I. (2002). A high-resolution
  data set of surface climate over global land areas (CRU CL 2.0).
  *Climate Research* 21, 1-25. The measured rain of study 116.
- Portenga, E. W., Bierman, P. R. (2011). *GSA Today* 21(8), 4-10.
  [doi:10.1130/G111A.1](https://doi.org/10.1130/G111A.1).
- Roering, J. J., Kirchner, J. W., Dietrich, W. E. (1999). *Water
  Resources Research* 35(3), 853-870.
  [doi:10.1029/1998WR900090](https://doi.org/10.1029/1998WR900090);
  value via Roering & Gerber (2005).
- Roering, J. J., Gerber, M. (2005). *Geology* 33(5), 349-352.
  [doi:10.1130/G21260.1](https://doi.org/10.1130/G21260.1).
- Ruetenik, G. A., Jansen, J. D., Val, P., Ylä-Mella, L. (2023). *Earth
  Surface Dynamics* 11, 865-880.
  [doi:10.5194/esurf-11-865-2023](https://doi.org/10.5194/esurf-11-865-2023).
- Saad, Y. (2003). *Iterative Methods for Sparse Linear Systems*, 2nd
  edition. SIAM. Sect. 4.2, Example 4.1;
  [the author's copy](https://www-users.cse.umn.edu/~saad/IterMethBook_2ndEd.pdf).
- Salles, T. (2019). eSCAPE. *Geoscientific Model Development* 12,
  4165-4184.
  [doi:10.5194/gmd-12-4165-2019](https://doi.org/10.5194/gmd-12-4165-2019).
- Salles, T., Husson, L., Lorcery, M., Hadler Boggiani, B. (2023).
  *Nature* 624, 115-121.
  [doi:10.1038/s41586-023-06777-z](https://doi.org/10.1038/s41586-023-06777-z).
- Soille, P. (2004a). Optimal removal of spurious pits in grid digital
  elevation models. *Water Resources Research* 40, W12509. Abstract
  read. [doi:10.1029/2004WR003060](https://doi.org/10.1029/2004WR003060).
- Soille, P., Vogt, J., Colombo, R. (2003). Carving and adaptive
  drainage enforcement of grid digital elevation models. *Water
  Resources Research* 39(12), 1366. Not read; via Lindsay (2016).
  [doi:10.1029/2002WR001879](https://doi.org/10.1029/2002WR001879).
- Stock, J. D., Montgomery, D. R. (1999). *Journal of Geophysical
  Research* 104(B3), 4983-4993.
  [doi:10.1029/98JB02139](https://doi.org/10.1029/98JB02139); abstract
  only.
- Wang, J., Song, C., Reager, J. T., et al. (2018). Recent global
  decline in endorheic basin water storages. *Nature Geoscience* 11,
  926-932.
  [doi:10.1038/s41561-018-0265-7](https://doi.org/10.1038/s41561-018-0265-7).
- Whipple, K. X. (2001). *American Journal of Science* 301(4-5),
  313-325.
  [doi:10.2475/ajs.301.4-5.313](https://doi.org/10.2475/ajs.301.4-5.313);
  abstract only.
- Whipple, K. X., Tucker, G. E. (1999). *Journal of Geophysical
  Research* 104(B8), 17661-17674.
  [doi:10.1029/1999JB900120](https://doi.org/10.1029/1999JB900120).
- Wittmann, H., et al. (2020). *Earth-Science Reviews* 204, 103147.
  [doi:10.1016/j.earscirev.2020.103147](https://doi.org/10.1016/j.earscirev.2020.103147).
  Not read; via an EGU22 abstract of the same group,
  [doi:10.5194/egusphere-egu22-4535](https://doi.org/10.5194/egusphere-egu22-4535).
- Yuan, X. P., Braun, J., Guerit, L., Rouby, D., Cordonnier, G. (2019).
  A new efficient method to solve the stream power law model taking
  into account sediment deposition. *Journal of Geophysical Research:
  Earth Surface* 124(6), 1346-1365.
  [doi:10.1029/2018JF004867](https://doi.org/10.1029/2018JF004867);
  Sect. 2 and Fig. 2 read in the submitted manuscript
  ([HAL hal-02136641](https://hal.science/hal-02136641)).

## See also

- [How does water find its way to the sea?](rivers-and-lakes.md), the
  discharge that drives the erosion and the lakes it fills.
- [Why are mountains lower on heavier planets?](mountains-and-gravity.md),
  the relief the rivers start from.
