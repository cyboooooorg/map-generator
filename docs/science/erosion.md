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

The map will run that law on its own rivers (#635), for 2.5 million
years: the time real rivers take to readjust to a change of their
relief (Whipple 2001), not the much longer time they take to wear a
range flat. Over that time an Earth-like world loses some 70 m of its
land on average.
Pits are cut open or filled, so the map holds fewer lakes and closed
basins, but its land stays much higher than Earth's: rivers alone, over
a sourced time, do not make Earth's lowlands (#1340).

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
the area mean of $K\,Q^{m}S^{n}$ over its land. The rate is measured,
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

The duration, $G$ and the exponents are not calibrated: they come from
their sources (above).

## In the app

Not in the maps yet: the world pass arrives with the second part
of #635. The rules #635 decided on 2026-12-14 (track T1, #603), for the
world pass that will run after the climate on a world with a liquid at its
surface and land:

- **law**: $E = K\,Q^{0.5}S$, with $Q$ the discharge of the routing
  (`hydrology.discharge`, Freeman's partition with $p = 1.1$, Fu's
  runoff: [rivers and lakes](rivers-and-lakes.md#in-the-app)) and $S$
  the drop to each lower neighbour over the great-circle distance;
- **values**: $\tau = 2.5$ Myr (the upper end of Whipple 2001's
  response time), $G = 1.6$ (Hergarten 2020b's median), $K$ from the
  calibration above, scaled by $\rho_{\ell}\,g$; no hillslope
  diffusion;
- **solver**: FastScape's implicit step (Braun & Willett 2013; Yuan et
  al. 2019). In the drainage order, receivers first, each cell's new
  height is $h = (h^{*} + \sum_k F_k h_k)/(1 + \sum_k F_k)$, with
  $F_k = K\,\Delta t\,(Q\,w_k)^{m}/L_k$ over its lower neighbours $k$,
  $w_k$ their shares of its water and $L_k$ their distance, and $h^{*}$
  its height raised by the deposition $G\,Q_s\,\bar p\,\Delta t/Q$. The
  sediment flux comes from upstream, so the step repeats, Gauss–Seidel,
  until the RMS change of the heights is less than $10^{-4}$ of the
  highest plus $10^{-4}$ m, at most 100 times (FastScape's defaults);
- **lakes**: a cell under its lake's level receives deposition and is
  not eroded; the sediment reaching a closed lake fills it in proportion
  to its depth, up to its volume, and the rest passes on (FastScape);
- **after**: the sea level is placed back at the ocean share and the
  sea mask redrawn, the climate runs again on the eroded relief, then
  the surface (drainage, lakes, layers).

What it does, on a throwaway probe over the oracle's seeds 1 to 16
(#635), medians, shares of the land:

| `earth-like` | Under 500 m | Above 2 km | Above 4 km | Lakes | Closed |
| --- | --- | --- | --- | --- | --- |
| 60 km, relief alone | 26.9 % | 24.4 % | 7.6 % | 3.4 % | 40.4 % |
| 60 km, eroded | 29.7 % | 22.8 % | 6.5 % | 2.6 % | 38.2 % |
| 15 km, relief alone | 27.7 % | 22.6 % | 7.4 % | 9.2 % | 43.5 % |
| 15 km, eroded | 29.6 % | 20.9 % | 6.5 % | 6.5 % | 41.4 % |
| Earth | 56.0 % | 10.9 % | 1.77 % | 1.8 % | about 20 % |

Earth's hypsometry is ETOPO 2022 with the ice surfaces (computed in
study 84 on a 0.25° grid), its lakes HydroLAKES (Messager et al. 2016)
and its closed basins Wang et al. (2018). At 60 km the land loses 68 m
on average. The pass about doubles a world's build time at 15 km.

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
- **Lakes and closed basins.** Fewer than before, still more than on
  Earth; their water balance, not the erosion, decides the rest
  ([rivers and lakes](rivers-and-lakes.md#where-it-departs-from-the-science)).
- **The probe's Mars-like line.** The probe's `mars-like` world held
  lakes on 40 % of its land, from a world with no connected sea; it is
  probably an artifact of the probe, which the world pass checks.
- **The grid.** $K$ carries no correction for 15 to 60 km cells, which
  flatten slopes; none was found. Large rivers' profiles are the part
  least sensitive to resolution (Hergarten 2020a), and an MFD routing
  reduces the dependence (Armitage 2019).
- **$G$ past the proof.** The iteration is proven to converge for
  $G \le 1$ only (Yuan et al. 2019, quoted in Hergarten 2020b's
  review); at 1.6 it converged in 2 to 6 iterations on the probe.
- **The anchor.** 54 m per million years is a net denudation rate,
  used for the erosion term alone, before deposition.
- **Another planet.** The gravity and liquid factor holds only if the
  bed and the channels' width answer as on Earth (above).

## Sources

- Study [84](https://github.com/cyboooooorg/map-generator/wiki/84-fluvial-erosion-stream-power)
  of the Wiki, "Fluvial erosion and sedimentation": the study behind
  this page, with the pages read and the probe's full tables.
- Armitage, J. J. (2019). *Earth Surface Dynamics* 7, 67-75.
  [doi:10.5194/esurf-7-67-2019](https://doi.org/10.5194/esurf-7-67-2019).
- Baldwin, J. A., Whipple, K. X., Tucker, G. E. (2003). *Journal of
  Geophysical Research* 108(B3), 2158.
  [doi:10.1029/2001JB000550](https://doi.org/10.1029/2001JB000550);
  abstract only.
- Braun, J., Willett, S. D. (2013). *Geomorphology* 180-181, 170-179.
  [doi:10.1016/j.geomorph.2012.10.008](https://doi.org/10.1016/j.geomorph.2012.10.008).
  Not read; via Barnes (2018, arXiv:1803.02977) and the FastScape code.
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
- Lague, D. (2014). *Earth Surface Processes and Landforms* 39, 38-61.
  [doi:10.1002/esp.3462](https://doi.org/10.1002/esp.3462).
- Leopold, L. B., Maddock, T. (1953). Not read; via Whipple & Tucker
  (1999), eq. 6.
- Messager, M. L., Lehner, B., Grill, G., Nedeva, I., Schmitt, O.
  (2016). Estimating the volume and age of water stored in global lakes
  using a geo-statistical approach. *Nature Communications* 7, 13603.
  [doi:10.1038/ncomms13603](https://doi.org/10.1038/ncomms13603).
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
- Salles, T. (2019). eSCAPE. *Geoscientific Model Development* 12,
  4165-4184.
  [doi:10.5194/gmd-12-4165-2019](https://doi.org/10.5194/gmd-12-4165-2019).
- Salles, T., Husson, L., Lorcery, M., Hadler Boggiani, B. (2023).
  *Nature* 624, 115-121.
  [doi:10.1038/s41586-023-06777-z](https://doi.org/10.1038/s41586-023-06777-z).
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
  abstract only.

## See also

- [How does water find its way to the sea?](rivers-and-lakes.md), the
  discharge that drives the erosion and the lakes it fills.
- [Why are mountains lower on heavier planets?](mountains-and-gravity.md),
  the relief the rivers start from.
