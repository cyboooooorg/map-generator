# What are planets made of, and how big does that make them?

Seen from: the planet model of the generator. Its interior and heat are
computed by the system engine (`crates/system/src/planet/`) with the laws
of `crates/science/` (equations of state, hydrostatic structure, heat);
it shows them nowhere yet. The moons and
map of the earlier crate (`crates/mapgen/src/planet/`, tag
`legacy-final`) are described where they have not been rewritten.

## Short answer

A planet is a stack of layers: an iron core, a rock mantle, a shell of
water and ices, and sometimes a hydrogen and helium envelope. How much of
each depends on where the planet formed (inside or beyond the ice line),
and how massive it grew (a heavy core
captures gas). Given the layers, the radius follows from how much each
material is squeezed by the planet's own weight, plus the thickness of the
envelope. The model then adds the heat made inside (radioactive decay and
tides), the ice shell a frozen water layer keeps over an ocean, and reads
a class off the result: rocky, super-Earth, ice world,
mini-Neptune, ice giant, hot Neptune, gas giant or hot Jupiter. No class name
goes into
the calculation; it only comes out.

## The science

### What a planet starts with

**The ice line.** Beyond a certain distance from the star, water freezes
in the protoplanetary disc and solid planets form with a large share of
ice. The model reads the system's ice line (see
[How do asteroid belts form?](asteroid-belts.md) and
[giant planet placement](giant-planet-placement.md)): beyond it, ices make
10 to 67 % of the mass of the planets that formed there (Marboeuf et al.
2014; Zeng et al. 2019); the icy moons of the Solar System hold less,
Ganymede about 40 to 50 %. The asked Titan (`titan-like`) holds about 33 %,
what its iron-free hydrated core of 2026 km at 2591 kg/m³ (Petricca et al.
2025) leaves of its mass (study 89), and the asked Callisto and Enceladus,
whose cores are hydrated too, 29.6 and 28.5 %. Inside it, the water share is
between 0.001 % and 1 % of the mass, Earth's bulk (0.27 %, Marty 2012)
inside that range. One planet in ten inside the line is drawn as if it
had formed beyond it and migrated in.

**Iron.** The core's share of the iron and rock mass is drawn between 0 and 0.8
(a giant's moon draws none: it has 0.156, or 0 with a hydrated core, see "The
iron of the giants' moons"), with no dependence on the star's `[Fe/H]`, though
Adibekyan et al. (2021) find the iron fraction of rocky planets rising with
their star's. The earlier model's slope of 0.15 per dex and its Mercury-like
planets with a stripped mantle are not in the new draw.

**Core accretion.** A solid core that grows in the gas disc captures
hydrogen and helium. Below 0.1 Earth masses a body is taken to keep
none. Between 0.1 and 5 Earth masses the share captured rises steeply
with the mass: at most $10^{-4}$ of the mass at 0.1 Earth masses, at most
0.35 at 5 (Lammer et al. 2014). From about 10 Earth masses the core
accretes gas faster than solids and runs away into a giant (Pollack et
al. 1996): Uranus and Neptune hold 10 to 20 % of their mass in gas,
Jupiter and Saturn 85 to 95 % (Guillot 2005, Helled et al. 2011).

#### The draws and their bounds

Every composition draw is uniform between the published bounds of the
plausible physical range, log-uniform where the quantity spans decades,
as the star's mass and metallicity are. The bounds are not the 68 %
interval of an observed distribution: a generator that builds worlds
wants the whole range a planet can take, not the middle of the planets
seen so far, and a mixture of observed and uniform would need a share
that no source gives. One uniform number per value, each from its own
sub-seed, so changing one draw moves no other.

| Draw | Shape | Bounds | Where they come from |
| --- | --- | --- | --- |
| Core mass fraction | uniform | 0 to 0.8 | 0: a planet may form without a metallic core (Elkins-Tanton & Seager 2008); 0.8: "what seems to be the maximum iron enrichment" (Plotnykov & Valencia 2020, abstract and Fig. 8). A giant's moon draws none ("The iron of the giants' moons") |
| Water inside the ice line | log-uniform | $10^{-5}$ to $10^{-2}$ of the mass | Mercury's $10^{-5}$ is the driest of the Solar System's planets (Raymond et al. 2007, Table 1); less than 1 wt % expected inside the snow line (Izidoro & Piani 2022, p. 7) |
| Water beyond the line, or migrated | uniform | 0.1 to 0.67 | 0.67: the ice fraction of icy planets is at most 2/3 (Zeng et al. 2019); 0.1: ices are 10 to 60 % of the planetesimals beyond the snow line (Marboeuf et al. 2014, p. 11-12) |
| Migration chance | n/a | 0.1 | calibration, below |
| Radiogenic abundance (U and Th) | uniform in dex | $-0.5$ to $+0.5$ of the rock's own | 1 to 99 % range of [Eu/Mg] in the Hypatia catalogue, "conservative" (Nimmo et al. 2020, p. 5 and appendix p. 13) |

**What the bounds do not say.** The lower core fraction of 0 is a
theoretical floor, not an observation, though the fits of measured planets
reach it within their error bars (Brinkman et al. 2024, Table 2); the
upper 0.8 is an inference from a sample of about 60 planets, and the
"super-Mercuries" have iron fractions of 59 to 71 % (Adibekyan et al.
2021, Table S4) but 0.31 to 0.56 when the same planets are fitted again
(Brinkman et al. 2024, Table 3, which finds no distinct population).
Marboeuf's 0.1 counts all ices,
not only water, so it is an upper estimate of the least water share. The
radiogenic range is a percentile range of a stellar catalogue, not an
absolute extreme; narrower samples give narrower ranges (Unterborn et al.
2015: 59 to 251 % of the Sun's thorium in solar twins). The
population-level cap of about 3 % water for super-Earths (Rogers et al.
2024) is below the icy range; the draw does not apply it, since the
bounds describe what one planet can be, not the population.

**Observed distributions, kept for the galactic-map mode.** The earlier
draws were these distributions; the code no longer holds them, and a
future galactic-map mode that wants the planets seen so far would
start from these parameters:

- iron share: split normal, median 0.32 (−0.12, +0.14 at 68 %), inferred
  from the composition of stars (Plotnykov & Valencia 2020; Earth's is
  0.325); the abstract's fit of the planets themselves is 0.24 (+0.33,
  −0.18);
- water inside the ice line: log-normal around 0.27 % of the mass,
  Earth's bulk (Marty 2012, 2700 ± 1350 ppm, read as one sigma of 0.5 in
  the logarithm);
- water of a planet formed beyond the line: 0.5 to 0.67 (Zeng et al.
  2019), where the earlier model drew 0.2 to 0.5;
- radiogenic abundance: 0.23 dex, derived from Nimmo et al. 2020;
- envelope of a mini-Neptune: about 1 % of the mass with an intrinsic
  scatter of 0.5 dex (Wolfgang & Lopez 2015).

**Where the study is.** The bounds, with the page of every number and
what was searched and not found, are in the
[draw bounds study](https://github.com/cyboooooorg/map-generator/blob/main/docs/superpowers/studies/2026-11-21-planet-model-2a/draw-bounds.md).

#### The envelope draw

A planet's hydrogen and helium envelope is its mass fraction `f`, drawn
for every planet from its own sub-seed, with one uniform number in every
regime (so a planet's stream never depends on its mass). It is the
primordial envelope: what the planet captured before the disc dispersed,
before the loss of gas of the later pull requests. It is applied at the
planet's final mass, which for a planet that finished after the gas is
more than it held (see "Planets that finish after the gas (study 31)"
below). The bounds depend on the mass:

| Mass | Draw | Bounds | Source |
| --- | --- | --- | --- |
| Under 0.1 $M_\oplus$ | none | n/a | calibration, below |
| 0.1 to 5 $M_\oplus$ | log-uniform | the minimum and maximum of Lammer et al. 2014, at the mass; the maximum is capped at 0.20 | Lammer et al. 2014, Tables 1 to 3 |
| 5 to 10 $M_\oplus$ | log-uniform | $8.7 \times 10^{-4}$ to 0.20 | the 5 $M_\oplus$ minimum; the cap |
| 10 to 30 $M_\oplus$ (ice giants) | uniform | 0.09 to 0.20 | Helled et al. 2011, p. 8; the cap; Lopez & Fortney 2014, § 4 |
| From 30 $M_\oplus$ (gas giants) | the heavy-element mass is log-uniform; $f = 1 - M_z/M$ | $M_z$ within a factor $1.82^2$ of $57.9\,(M/M_J)^{0.61}\,M_\oplus$, inside the cores of the giant tables | Thorngren et al. 2016, Sect. V.1; calibration, below |

Lammer et al. (2014) model a rocky core of 0.1 to 5 $M_\oplus$ in a
nebula at 1 au round a Sun-like star, over 12 cases each (dust depletion
0.001 to 0.1, accretion rate $10^{-5}$ to $10^{-8}$ of the planet's mass
per year). Their minimum and maximum envelope share, which the draw
interpolates log-linearly in mass between the grid masses:

| Core mass ($M_\oplus$) | Minimum | Maximum |
| --- | --- | --- |
| 0.1 | $4.4 \times 10^{-8}$ | $1.0 \times 10^{-4}$ |
| 0.5 | $1.5 \times 10^{-6}$ | $5.9 \times 10^{-3}$ |
| 1 | $8.1 \times 10^{-6}$ | $2.5 \times 10^{-2}$ |
| 2 | $6.1 \times 10^{-5}$ | 0.11 |
| 3 | $2.0 \times 10^{-4}$ | 0.33 |
| 5 | $8.7 \times 10^{-4}$ | 0.35 |

**An asked archetype.** A planet asked as `earth-like` draws none of
this: its envelope is 0, an input in the trace, as are Earth's core
(0.325, `EARTH_CORE_MASS_FRACTION`: Wang, Lineweaver & Ireland 2018, as
Plotnykov & Valencia 2020 quote it, and Zeng et al. 2016, Table 1) and
bulk water (Marty 2012's 2700 ppm, one ocean at the surface). Lammer et
al. (2014) keep a nebular envelope round a 1 $M_\oplus$ core at 1 au in
8 of their 12 cases, but take Earth's lack of one ("for the Earth there
is no evidence that it was surrounded by a dense hydrogen envelope since
the past 3.5 Gyr") as the constraint on its nebula: the archetype
promises that Earth, not a drawn planet of its mass. It also keeps the
temperate branch (legacy's `snowball = false`: its snowball draw is
imposed at 1, under no chance), and its volatiles follow their rule
([planet atmospheres](planet-atmospheres.md), "Volatile inventory at
formation"). Legacy's `life` pin is not ported: forcing life belongs
to the request (#527). Its radiogenic abundance is Earth's, 0 dex, an
input (legacy's `radiogenic = 1.0`: Earth's abundance is the unit), so
that its internal heat is Earth's 46.7 TW (Davies & Davies 2010) rather
than a drawn abundance's, about 35 to 82 TW over the ±0.5 dex draw
(#695, #1092). An asked `ocean-world` keeps the temperate branch too.

A planet asked as `mini-neptune` keeps its draw, but from a floor of
0.01 instead of $8.7 \times 10^{-4}$: log-uniform from 0.01 to 0.20,
the same seed giving the same quantile (#1100). The floor is the
smallest initial envelope of Owen & Wu (2017), whose section 3.3 draws
it "logarithmically flat" from $X_\mathrm{min} = 0.01$ to 0.3, the
form of this draw; their $X$ is the envelope over the core, so 0.01 is
0.0099 of the planet's mass, taken as equal. From the population's
minimum, about one draw in five started
under 0.3 %, close to the 0.1 % under which the escape counts the
envelope gone (`MIN_ENVELOPE`). An asked mini-Neptune then lost it and
came out a bare core, a runaway greenhouse on 3 seeds of 16. With
the floor all 16 keep 1.2 to 16.5 %. Legacy pinned 1 to 5 %.

A planet asked as `mars-like` likewise takes Mars's composition as
inputs (#985): no envelope, its core (0.21, `MARS_CORE_MASS_FRACTION`:
Khan et al. 2023 as Skinner et al. 2026 quote it, the value of the
validation table above; its abstract's 1675 ± 30 km, 6.65 g/cm³ core
under a molten silicate layer of about 150 km weighs 0.204, 0.19 to
0.22 of Mars's mass; Samuel et al. 2023's 1650 km, 6.5 g/cm³ core gives
0.19; the 1830 km core of Stähler et al. 2021, read without that layer,
gave 0.24, #1008) and its bulk
water (1e-4, `MARS_BULK_WATER_FRACTION`: McCubbin et al. 2016's crust of
about 1400 ppm, a 229 m global layer, plus mantle sources of 14 to
73 ppm from the samples without crustal contamination, under the 73 to
290 ppm of McCubbin et al. 2012 that Wiki study 22 quotes, which would
give up to 2.6e-4, still far from an icy bulk). Its surface then keeps
0.004 oceans, Mars's (Carr & Head 2015). Drawn, its water reached 38
to 64 % of its mass on 3 of 12 seeds, an ice world whose craters were
icy; Mars's water, a few hundred metres of global layer at most, is far
too thin to make its crust ice.

A planet asked as `mercury-like` takes Mercury's core as an input
(0.7136, `MERCURY_CORE_MASS_FRACTION`: Skinner et al. 2026 from Genova
et al. 2019's 1975 km core, the value of the validation table above;
the two-layer fits of Margot et al. 2018, a 2002 km core at 1.3344 times
the mean density, and Hauck et al. 2013, 2020 km at 6980 kg/m³, give
0.738 and 0.73), and stays dry: its migration flag is an input `false`,
so its water is drawn in the dry bounds, whose floor is Mercury's
(drawn, one in ten took a water world's share). Drawn, its core had a
median of 0.40 (#695); legacy pinned 0.70, unsourced. A planet asked as
`venus-like` takes Venus's core, 0.30 (`VENUS_CORE_MASS_FRACTION`:
Skinner et al. 2026 near the median of Shah et al. 2022's distribution,
the value of the validation table; Margot et al. 2021's moment of
inertia allows 0.27 to 0.51), and stays dry as Mercury does (its
migration flag an input `false`); legacy pinned 0.31 and 0 to 0.001
Earth oceans.

An asked `ocean-world` and an asked `super-earth` keep their drawn water
and core but set no envelope, the archetype's definition (an ocean world
has its water at the surface, a super-Earth is rocky), and their
migration flag (#695). Drawn, an envelope left 10 of 16 asked ocean
worlds and 13 of 16 asked super-Earths without a surface. The ocean
world is a water world (`migrated` an input `true`): its water is drawn
in the icy bounds above, 0.1 to 0.67, and lies at its surface, where
legacy pinned 300 to 2000 Earth oceans without a source. On seeds 1 to
16 it gave 15 ocean worlds and 1 steam world (engine 47): seed 13, a
light planet (5.7 m/s²) that boils through its own climate at 0.976 of
its host's runaway limit. Since engine 52 such a try is spent and the
next one drawn: an asked ocean world ends an ocean world (#1134,
[System architectures](system-architectures.md)). Its band is cut at
that limit since #1066
([Planet atmospheres](planet-atmospheres.md#surface-water), "Asked
temperate archetypes"). The super-Earth stays dry (`migrated` an
input `false`, legacy's 0 to 2 oceans): its water is drawn in the dry
bounds, which can still hold more surface water than its basins, so 28
of 200 asked super-Earths were ocean worlds at engine 51; they are kept
(#1134). Its host is drawn among M, K and
G stars only (`archetype::host_classes`): around an A or B star its
band, 0.4 to 1 Earth flux, lies beyond the ice line, where a planet
forms icy (6 of 16 asked were ice worlds). At solar metallicity the band
stays inside the line through a G star's main sequence; a metal-poor
star is brighter and still put it beyond late in life (seed 8: a
1.05 M☉ host at [Fe/H] = −0.70 and 5.0 Gyr, 3.74 L☉, put the
0.44-flux orbit at 2.92 AU against a line of 2.84 AU). The band's low
end is therefore raised to the flux at the host's ice line,
$L / a_\text{ice}^2$ (0.462 Earth fluxes there; #1065), and its top cut
at the host's runaway limit (#1066, which an M dwarf's limit, 0.925
Earth fluxes at 3,143 K, had let seed 15 pass). Seeds 1 to 16 give 16
super-Earths (engine 49). The ice line scales with the host's mass, not
its luminosity (#693); a line read from the luminosity would keep the
band inside it by construction.

The grid is by core mass, and the draw reads it at the planet's total
mass: the two differ by the envelope's share, at most 35 % (the 0.35
maximum at 5 $M_\oplus$; 20 % under the cap below). No grid by total
mass was found.

The cap of 0.20 is the edge of the Lopez & Fortney (2014) tables, which
size the envelope's radius (below): a larger share would have no
radius. It truncates the maxima of 3 and 5 $M_\oplus$ (0.33 and 0.35)
and replaces the 0.35 held up to 10 $M_\oplus$ and the 0.25 of Helled
et al. for the ice giants. The 5 to 10 $M_\oplus$ range has no model
above 5 $M_\oplus$ to bound it, only observed envelopes (Lopez & Fortney
2014: 0.14 % to 37.5 % over their Table 1) and the change of regime they
find near 10 $M_\oplus$.

**Known jumps.** The ranges meet at the regime edges without matching.
They are stated, not smoothed:

- at 10 $M_\oplus$ the lowest drawn envelope goes from $8.7 \times
  10^{-4}$ to 0.09, a jump in the draw, not in the radius;
- at 30 $M_\oplus$ the draw goes from at most 0.20 to a gas giant's
  $1 - M_z/M$, whose fit is $M_z = 13.7\,M_\oplus$ there (an envelope of
  0.54), cut to the cores the giant tables cover (0 to 25 $M_\oplus$
  there, so an envelope of 0.17 to 0.86). The edge was 20
  $M_\oplus$ (the user's decision of 2026-11-21), where the tables'
  cores of 0 to 10 $M_\oplus$ forced an envelope of 0.5 to 0.84; it moved
  to 30 $M_\oplus$ with Wiki study 64 (issue #1108, below);
- the radius jumps at 30 $M_\oplus$ too, where the model changes (20 mbar
  against 1 bar, different cores): see "Mini-Neptunes and their
  envelopes" and "Giants and the metallic hydrogen boundary".

The radius is continuous at 1 $M_\oplus$ (below).

**Calibrations of the draw.**

- **No envelope under 0.1 $M_\oplus$.** The lowest mass that Lammer et
  al. (2014) model with a captured envelope is 0.1 $M_\oplus$ (abstract).
  A measured or modelled mass below which no hydrogen is captured was
  searched: none; only Stoekl et al. (2015) say that around Mars's mass
  the atmosphere changes fast and over short timescales. The earlier
  model's cut at 0.5 $M_\oplus$ has no source either.
- **Two sigma on the heavy-element mass.** Thorngren et al. (2016) give
  the fit and its one-sigma scatter, the factor $10^\sigma = 1.82$
  (Sect. V.1: $M_z = 57.9\,(\pm 7.03)\,M^{0.61 (\pm 0.08)}$, 47 planets of
  20 $M_\oplus$ to 20 $M_J$), and no extreme. A published range of
  heavy-element masses per planet mass was searched: none. For Jupiter
  alone, 10 to 40 $M_\oplus$ is quoted (Guillot 1999, in Thorngren et al.
  Table 1). The unit of $M$ is not stated in the sentence of the fit; it
  is Jupiter masses, the only reading under which $M_z < M$ and the one
  that matches their $Z_{pl}/Z_\star = 10\,(M_p/M_J)^{-0.5}$.
- **Why uniform in $f$ for the ice giants.** Helled et al. (2011) give
  heavy-element masses of 10.9 to 13.2 $M_\oplus$ (Uranus, 14.5 $M_\oplus$)
  and 12.9 to 15.4 (Neptune, 17.1 $M_\oplus$), so 9 to 25 % of hydrogen
  and helium (derived); nothing else bounds them, so the draw is uniform
  between the lowest, 0.09, and the cap.
- **The heavy-element mass stops at the highest tabulated core.** From
  about 17.4 $M_J$ (5 545 $M_\oplus$), the low end of the two-sigma band,
  $57.9\,(M/M_J)^{0.61} / 1.82^2$, exceeds 100 $M_\oplus$, the highest
  core of the giant tables (Fortney et al. 2007). There the heavy-element
  mass is 100 $M_\oplus$, both ends of the draw, so the draw never fails
  inside the fit's range (up to 20 $M_J$): at 6 000 $M_\oplus$ the band
  starts at 104.9 $M_\oplus$ and the envelope is $1 - 100/6000$. The
  study's survey of giant tables (its Sect. 1.5) found no other with a
  free core mass, so none with a core above 100 $M_\oplus$.

**Ice giants up to 30 $M_\oplus$ (Wiki study 64, issue #1108).** The
observed planets of 20 to 30 $M_\oplus$ are Neptunes, not gas giants.
Lopez & Fortney (2014, § 4): "From 10−50 M⊕, we have the Neptunes and
super-Neptunes with 10− 30% of their mass in the envelope"; their Table 1
gives GJ 436 b (23.0 $M_\oplus$, 4.22 $R_\oplus$) 12.0 % of gas, Kepler-4
b (24.5) 7.7 % and HAT-P-11 b (26.2) 15.1 %; Petigura et al. (2017,
Table 7) find 10 of 14 sub-Saturns of 15 to 45 $M_\oplus$ at 30 % of gas
or less, and Nettelmann et al. (2010, § 3.1) 13 to 14.5 % for GJ 436 b.
The system draw already parts small planets and giants at 30
$M_\oplus$, "roughly where runaway gas accretion can begin" (Rosenthal
et al. 2023, the lower mass of a giant in CLS IV), so the edge of the
envelope draw (`GAS_GIANT_MIN_MASS`) is that mass, and the draw reuses
it (`SMALL_MASS_MAX`). A known departure (Wiki study 65, decided
2026-12-08): no sub-Saturn of 20 to 30 $M_\oplus$ is drawn. The seven
planets of that mass in Petigura et al. 2017's Table 7 carry 7 to 57 %
of gas, three of them 21 to 28 % (K2-24 b, Kepler-56 b, Kepler-25 c) and
K2-24 c 57 %; Lee (2019) finds sub-Saturns (4 to 8 $R_\oplus$, gas 0.1
to 1.0 of the core) as common as Jupiters within 100 days, but no paper
gives their share against Neptunes at a given mass, and no published
table gives the radius of 20 to 27 $M_\oplus$ with 20 to 54 % of gas
(Lopez & Fortney publish to 20 %; Fortney et al. 2007 have only cores of
0 and 10 $M_\oplus$ there, 54 % of gas and more).

#### Planets that finish after the gas (study 31)

**What the draw assumes.** Lammer et al. (2014) model a core already
grown to its final mass inside the nebula. The draw gives that envelope
to every planet of 0.1 to 5 $M_\oplus$, so no drawn planet can have
finished forming after the gas disc dispersed, as Earth did. A drawn
Earth at 1 au keeps a mini-Neptune's envelope about one draw in three
(an estimate from the draw's bounds, not run per seed; issue #696). This
section is the study of that gap; **the code does not model it**. The
user decided (2026-11-25) to record a departure and adopt no law; what
follows is the outline a future law would rest on.

**When discs go.** The share of young stars with a disc falls with age:
half lose it in about 3 Myr and essentially all in about 6 Myr (Haisch
et al. 2001); an exponential with an e-folding time of 2.5 Myr, about
1.2 Myr above 1.3 $M_\odot$ (Mamajek 2009). Gas accretion stops before
the dust clears, 2.3 against 2.9 Myr (Fedele et al. 2010). Pfalzner et
al. (2026) fit the lifetimes with a Weibull distribution by host mass;
for stars born with a disc ($f_\mathrm{init} = 80\,\%$, their Table 2):

| Host mass ($M_\odot$) | $k$ | $\lambda$ (Myr) | Median (Myr) |
| --- | --- | --- | --- |
| 0.01 to 0.2 | 2.03 | 10.21 | 8.52 |
| 0.2 to 1.0 | 2.55 | 9.40 | 8.14 |
| 1.0 to 3.0 | 1.73 | 6.10 | 4.93 |

Discs disperse up to twice as fast above 2 $M_\odot$ (Ribas et al.
2015). The medians differ from Mamajek's 1.7 Myr by a factor 3 to 5,
from revised cluster ages and the shape of the fit. (The 1.7 Myr is the
half-life of Mamajek's exponential, derived: 2.5 Myr times $\ln 2$.)

**When rocky planets finish.** Embryos of about 0.1 $M_\oplus$ grow in
about 1 Myr (Kenyon & Bromley 2006); the giant impacts that merge them
start once the gas no longer damps their orbits, and last tens of Myr.
From protoplanets at about 1 au, the growth time is
$(0.73 \pm 0.74) \times 10^8$ yr (Kokubo & Genda 2010, Table 1).
Earth's last core formation was 30 to 100 Myr after the first solids
(Hf-W, Kleine et al. 2009, as Raymond et al. 2014 quote it), its
Moon-forming impact at $95 \pm 32$ Myr (Jacobson et al. 2014).
Proto-Earth held 0.53 to 0.58 $M_\oplus$ when the disc dispersed at
about 4 Myr (Lammer et al. 2020b, Icarus 339, from atmospheric noble
gases, as Lammer et al. 2021 quote it). Mars finished within
about 5 Myr, inside the gas (Dauphas & Pourmand 2011, as Raymond et al.
2014 and Lammer et al. 2021 quote it); Venus perhaps too (Lammer et al.
2020), so that both that and the $p_\mathrm{late}$ of 0.96 below give a
bare Venus. Raymond, Scalo & Meadows (2007, § 3.2) find habitable-zone
planets forming in a few Myr round 0.2 $M_\odot$ stars and in 20 to 50
Myr round Sun-like ones, fitted by $t_G \propto (\Sigma v)^{-1}$.

**The envelope of a late planet.** What a growing planet captures and
keeps after the boil-off is small: 0.0035 % of Earth's mass for
proto-Earth (Lammer et al. 2021, p. 24), about 30 times (derived) under
the stripping threshold of the escape law. In a gas-poor nebula, cores lighter than
1 to 2 $M_\oplus$ do not accrete enough gas to look enveloped (Lee &
Connors 2021). Had proto-Earth held more than 0.7 $M_\oplus$ in the
disc, it would have kept at least 0.0042 $M_\oplus$ of hydrogen and
become "sub-Neptune-like" (Lammer et al. 2021, p. 28). A planet that
finished after the gas has, for the model, no envelope.

**No sourced probability.** No paper read gives the probability that a
rocky planet of given mass, orbit and host finished after the gas.
Raymond et al. (2014, § 7.1) leave open how many terrestrial planets go
through a phase of giant impacts at all. Owen & Wu (2017) say bare
planets beyond 30 to 60 days, if abundant, need a population "born
bare". The numbers that exist are for orbits under 100 days and depend
on a model: 20 % of Kepler planets "intrinsically rocky" (Neil & Rogers
2020), 57 to 74 % of close-in planets with a giant impact after the gas
in simulations (Izidoro et al. 2022; derived from the shares with no
giant impact after the gas). They disagree with the law below, which puts
close-in planets in the gas because they grow fast, where Izidoro et al.
find the gas damps their giant impacts until it goes. Neil & Rogers's
born-rocky share falls with period (0.35 at 10 days to 0.14 at 100
days, derived) while the law rises with the orbit. And Cloutier & Menou
(2020) find rocky planets dominant round mid-M dwarfs, where reading B
below gives fewer late planets at a fixed orbit.

**What a calibration would rest on.** If $T_d$ is the disc lifetime
(the Weibull above) and $T_G$ the time the giant impacts end, a planet
finished after the gas with the probability

$$
p_\mathrm{late} = P(T_G > T_d)
= \int_0^\infty f_d(t)
\left[1 - \Phi\left(\frac{\ln t - \ln \tilde T_G}{\sigma}\right)\right] dt,
$$

with $T_G$ log-normal: $\sigma = 0.84$ and a median of 51 Myr at
1 $M_\oplus$, 1 au and 1 $M_\odot$, from Kokubo & Genda's mean and
spread (derived), scaled by Raymond, Scalo & Meadows (2007)'s
$t_G \propto (\Sigma v)^{-1}$. Kokubo & Genda's time is for a whole
system (its largest planet is 1.18 $M_\oplus$ at 0.79 au); moved to
1 $M_\oplus$ at 1 au with the scaling below it would be about 108 Myr
(derived). The 51 Myr is kept because Raymond et al. (2007, Fig. 5: 50
Myr) and Raymond et al. (2014, Table 1: about 50 Myr) give the same for
Earth. Read with their assumption that a planet's mass is that of its
annulus, $\Sigma \propto M_p\,a^{-2}$:

$$
\tilde T_G = 51\ \mathrm{Myr}
\left(\frac{M_p}{M_\oplus}\right)^{-1}
\left(\frac{a}{1\ \mathrm{au}}\right)^{5/2}
\left(\frac{M_\star}{M_\odot}\right)^{-1/2},
$$

which gives back their habitable-zone fit, $t_G \propto M_\star^{3/2}$,
with $a_\mathrm{HZ} \propto M_\star^2$ and $M_p \propto M_\star^3$ (their
$\alpha = h = 1$). The alternative, reading A, takes their disc profile
instead of the planet's mass, $\Sigma \propto a^{-1} M_\star$, and gives
$t_G \propto a^{3/2} M_\star^{-3/2}$; B is recommended because it reads
the planet's mass, which the model draws, where A reads only the orbit
and the host.

The disc and completion constants are sourced; four things are
calibrations, which a law would have to label: (1) the construction
$p_\mathrm{late} = P(T_G > T_d)$, with the two times taken as
independent and every planet as going through giant impacts; (2) the
51 Myr anchor, and Raymond et al.'s scaling used away from the
habitable zone and with the annulus's mass; (3) the domain, 0.1 to
5 $M_\oplus$ inside the ice line, where the sources apply; (4) hosts
above 3 $M_\odot$ read with the 1.0 to 3.0 $M_\odot$ bin, the bins taken
as steps. It gives (derived), for a 1 $M_\odot$ host read with the 1.0
to 3.0 $M_\odot$ bin:

| Planet | $\tilde T_G$ | $p_\mathrm{late}$ |
| --- | --- | --- |
| Earth (1 $M_\oplus$, 1 au) | 51 Myr | 0.99 |
| Venus (0.815 $M_\oplus$, 0.723 au) | 28 Myr | 0.96 |
| 1 $M_\oplus$ at 0.4 au, Sun | 5.2 Myr | 0.54 |
| 1 $M_\oplus$ at 0.2 au, Sun | 0.92 Myr | 0.08 |
| 5 $M_\oplus$ at 1 au, Sun | 10 Myr | 0.78 |

With the 0.2 to 1.0 $M_\odot$ bin for the same host, the values are
0.978 for Earth, 0.34 at 0.4 au, 0.02 at 0.2 au and 0.62 for 5
$M_\oplus$ at 1 au (derived).

Mars comes out late (its 0.107 $M_\oplus$ is a stranded embryo, outside
the annulus assumption) but is bare either way: the largest envelope
the draw gives it, about $1.2 \times 10^{-4}$ (derived), is under the stripping
threshold.

**How it would join the draw.** One code path: the envelope draw takes
$p_\mathrm{late}$ from a law in `science`, draws a second uniform number
from the same sub-seed as the first, in every regime (so the stream never
depends on the mass), and compares it only for 0.1 to 5 $M_\oplus$
inside the ice line (otherwise an ice giant at 20 au would lose its
envelope): it returns 0 when that number is under $p_\mathrm{late}$, the
Lammer value of today otherwise. Study 30 (core-powered loss, issue #697)
neither runs on an in-gas branch nor reads a disc lifetime: its
decisions are Tang et al. 2024's boil-off ceiling at today's flux, with
the flux at dispersal left to #700. If a law came, that ceiling would act
only on planets that formed in the gas, and a disc-lifetime law shared
with #700 would be open.

**Limitations.** The disc lifetimes are dust measures and gas goes
first; no fit covers hosts above 3 $M_\odot$; the gas damps giant
impacts until it goes, which a timescale comparison ignores close in;
the share of planets that grow as "giant embryos" inside the gas,
without giant impacts, is unknown; metallicity enters only through the
planet's mass. The full study, its alternatives and the open decisions
are in
[31-late-formation-audit (Wiki)](https://github.com/cyboooooorg/map-generator/wiki/31-late-formation-audit).

### From layers to radius

The solid part of a planet (iron core, rock mantle, water and ices) is
built by integrating its hydrostatic equilibrium, not by a fit of radius
against mass. Each layer has a mass and a material; a material is a law
of density against pressure. The code is `science::structure` (the
integrator), `science::eos` and `science::water` (the materials).

**The equations.** At radius $r$ inside a planet of mass $M$, with $m(r)$
the mass inside, $P$ the pressure and $\rho(P)$ the density of the
material at that pressure:

$$
\frac{dm}{dr} = 4\pi r^2 \rho, \qquad
\frac{dP}{dr} = -\frac{G\,m\,\rho}{r^2}, \qquad
C = \int_0^M \tfrac{2}{3}\, r^2\, dm
$$

The model integrates outward from the centre with fourth-order
Runge-Kutta, using $t = (m/M)^{1/3}$ as the variable, so that the centre
is not a singularity. The central pressure is not known: Brent's method
searches it until the pressure at mass $M$ equals the surface pressure
(1 bar in the tests, 0 in the system engine until the climate sets
one). A pressure that crosses the boundary between two phases of a
material ends the step exactly there, so a phase change is a shell
boundary and the error stays fourth order. Twenty steps per layer keep
the radius and $C/MR^2$ within $10^{-4}$ of the converged answer for
Earth and for 20 Earth masses (`STEPS_PER_LAYER`, a calibration,
measured when the integrator was written against a 1280-step reference;
the
[prototype](https://github.com/cyboooooorg/map-generator/blob/main/docs/superpowers/studies/2026-11-21-planet-interior/prototype-report.md),
which did not end steps at the phase changes, needed 160).

**In words.** Squeeze the planet under its own weight, layer by layer,
until the pressure at the top is the surface's. The radius, the
pressure and density at every depth and the moment of inertia come out
together.

**Orders of magnitude.** An Earth integrates in about 12 ms. It comes
out 6352 km (6371 measured), with a core 3480 km across (PREM: 3480 km)
and a central pressure of 367 GPa (PREM: 364 GPa).

**The materials.** Each density law is an equation of state, a pressure
$P(\rho)$ that the code inverts. Vinet and third-order Birch-Murnaghan
(BM3) laws are fitted to experiments or to ab initio models near a
reference density $\rho_0$, bulk modulus $K_0$ and its pressure
derivative $K_0'$ (Seager et al. 2007, § 3.1, eqs. 4 and 5; Vinet et al.
1987). With $\eta = \rho / \rho_0$,

$$
P_\mathrm{Vinet} = 3 K_0\, \eta^{2/3} \left(1 - \eta^{-1/3}\right)
\exp\left[\tfrac{3}{2} (K_0' - 1) \left(1 - \eta^{-1/3}\right)\right],
$$

$$
P_\mathrm{BM3} = \tfrac{3}{2} K_0 \left(\eta^{7/3} - \eta^{5/3}\right)
\left[1 + \tfrac{3}{4} (K_0' - 4) \left(\eta^{2/3} - 1\right)\right],
$$

and the second-order law is BM3 with $K_0' = 4$. A mix of minerals
adds the volumes of its parts at equal pressure (Amagat's law), by mass
share. The values are in
`science::eos` and `science::water`, each with its source; the studies
([equations of state](https://github.com/cyboooooorg/map-generator/blob/main/docs/superpowers/studies/2026-11-21-planet-interior/equations-of-state.md),
[core and dynamo](https://github.com/cyboooooorg/map-generator/blob/main/docs/superpowers/studies/2026-11-21-planet-interior/core-and-dynamo.md))
give the search behind them.

| Layer | Material and law | $\rho_0$ (kg/m³), $K_0$ (GPa), $K_0'$ | Source |
| --- | --- | --- | --- |
| Outer core, below 328.851 GPa | Fe alloy, BM3, liquid | 6800, 165, 4.2 | Valencia et al. 2006, Table 1, fitted to PREM |
| Inner core, above | Fe alloy, BM3, solid | 7990, 200, 5.2 | same |
| Upper mantle, below 23.83 GPa | 50 % forsterite, 50 % enstatite, BM3 | 3230, 128, 4.2 and 3200, 107, 7.0 | Stixrude & Lithgow-Bertelloni 2005, as in Unterborn et al. 2016, Table 1 |
| Lower mantle, above | 90 % (Mg0.88 Fe0.12) SiO3 bridgmanite, 10 % periclase, BM3 | 4110, 251, 4.1 and 5180, 272, 4.1 (Mg and Fe ends); 3590, 161, 3.8 | same; the mix after Seager et al. 2007 |
| Liquid water | IAPWS-95, 56-term Helmholtz function | none (full equation) | IAPWS R6-95 (2018) |
| Ice Ih | IAPWS Gibbs function | none (full equation) | IAPWS R10-06 (2009), Feistel & Wagner 2006 |
| Ices III, V, VI | BM3 on the 0 K curve | 1163.5, 9.9, 6; 1244.6, 13.2, 6; 1322.4, 15.2, 6.5 | Journaux et al. 2020, Table 3 |
| Ice VII | Vinet | 1460, 14.3771, 6.57972 | Seager et al. 2007, section 3.3 |

The boundaries between phases of water are the melting curves of ices
Ih and VI and the triple points of the liquid (208.566 MPa at 251.165 K,
350.1 MPa at 256.164 K, 632.4 MPa at 273.31 K, 2216 MPa at 355 K), from the IAPWS
release R14-08 (2011) of Wagner et al., and the ice VI to ice VII
boundary of the AQUA model (Haldemann et al. 2020, eq. 22). The surface
liquid also reads the melting curves of ices III and V (IAPWS R14-08,
eqs. 2 and 3; study 25 of the Wiki and
[the surface liquid](planet-atmospheres.md#climate-and-surface-liquid)).
A water
layer follows one of two paths, chosen by its temperature $T$:

- **273.31 K ≤ $T$ < 355 K:** the isotherm at $T$. Liquid water up to
  the melting pressure of ice VI, ice VI up to the VI to VII boundary,
  ice VII above. At 355 K the ice VI interval closes, so nothing hotter
  has a law yet.
- **Colder:** the melting curve (Zeng & Sasselov 2013): ice Ih, then
  III, V, VI and VII at the triple points. There is no liquid on it.

**Fitted ranges.** The core alloy is fitted to PREM, up to 364 GPa. A 20
Earth-mass planet takes the core alloy to 7.85 TPa at its
centre and the mantle to 2.83 TPa at its base. The laws stay monotone
there, but no source says they are right: that is an extrapolation of
20 times the fitted range for the core, with no high-pressure branch yet
(a Holzapfel iron law, Hakim et al. 2018, and a high-pressure silicate
are the candidates, proposed as a backlog issue).

**Validation.** The measured values come from the sources named in the
tests (`structure.rs`); the computed ones from the integrator, with the
core mass fraction of each body from the cited source. Of the laws, the
liquid and ice Ih are checked against the IAPWS verification tables;
ice VII against Seager et al.'s (2007, Table 3) polytrope at 3 GPa,
within the 5 % they state below 5 GPa. No published density at pressure
was found for ices III, V and VI beyond Journaux et al.'s parameters.

| Body | Measured (source) | Computed | Error |
| --- | --- | --- | --- |
| Earth, radius | 6371.0 km (IUGG mean radius) | 6352.4 km | −0.29 % |
| Earth, $C/MR^2$ | 0.3307 (Williams 1994, via Margot et al. 2018) | 0.3299 | −0.24 % |
| Earth, central pressure | 363.852 GPa (PREM) | 367.45 GPa | +0.99 % |
| Earth, core radius | 3480 km (PREM) | 3479.9 km | 0.0 % |
| Venus, radius | 6051.8 km (NASA NSSDC) | 6028.6 km | −0.38 % |
| Venus, $C/MR^2$ | 0.337 ± 0.024 (Margot et al. 2021) | 0.3333 | −1.11 % |
| Mars, radius | 3389.5 km (NASA NSSDC) | 3412.3 km | +0.67 % |
| Mars, $C/MR^2$ | 0.3638 (Konopliv et al. 2016) | 0.3590 | −1.31 % |
| Mercury, radius | 2439.7 km (NASA NSSDC) | 2435.2 km | −0.19 % |
| Mercury, $C/MR^2$ | 0.346 ± 0.009 (Margot et al. 2018) | 0.3413 | −1.36 % |
| Moon, radius | 1737.4 km (NASA NSSDC) | 1746.4 km | +0.52 % |
| Moon, $C/MR^2$ | 0.392728 (Williams et al. 2014) | 0.3949 | +0.56 % |
| Io, radius | 1821.6 km (Nimmo et al. 2026) | 1814.8 km | −0.37 % |
| Io, $C/MR^2$ | 0.3782 ± 0.0002 (Nimmo et al. 2026) | 0.3712 | −1.86 % |
| Ganymede, radius | 2634.1 km (NASA NSSDC; Gao & Stevenson 2013) | 2631.7 km | −0.09 % |
| Ganymede, $C/MR^2$ | 0.3115 ± 0.003 (Schubert et al. 2004, via Rodriguez-Mozos & Moya 2022) | 0.3067 | −1.53 % |
| Titan, radius | 2574.7 km | 2588.5 km | +0.54 % |
| Titan, $C/MR^2$ | 0.3414 (Iess et al. 2010) | 0.3394 | −0.58 % |
| Callisto, radius | 2410.3 km (Nimmo et al. 2026) | 2410.4 km | +0.00 % |
| Callisto, $C/MR^2$ | 0.345 ± 0.005 (Cascioli et al. 2026) | 0.3418 | −0.93 % |
| Enceladus, radius | 252.1 km (NASA NSSDC) | 252.1 km | +0.01 % |
| Enceladus, $C/MR^2$ | 0.335 (Iess et al. 2014) | 0.3364 | +0.41 % |
| 5 $M_\oplus$ rocky, radius | 9860 km (Zeng et al. 2016 fit) | 9840.6 km | −0.20 % |
| 5 $M_\oplus$, 50 % water, 300 K | 12 175 km (1.911 $R_\oplus$, Zeng et al. 2019) | 12 059.9 km | −0.95 % |

The Earth, Venus, Mars, Mercury and Moon rows use the core mass fractions 0.325
(`EARTH_CORE_MASS_FRACTION`: Wang, Lineweaver & Ireland 2018, as Plotnykov &
Valencia 2020 quote it; Zeng et al. 2016, Table 1), 0.30 (Skinner et al. 2026,
citing Shah et al. 2022), 0.21 (Khan et al. 2023), 0.7136 (Genova et al. 2019)
and 0.0168 (Viswanathan et al. 2019). Ganymede takes the split 0.085 core, 0.46
rock and 0.455 ice of Rodriguez-Mozos & Moya (2022), along the melting curve,
and Io the same iron over its iron and rock, 0.156. The two super-Earth rows
are checked against fits of other models, not measurements; the second assumes
the prototype's split of 0.1625, 0.3375 and 0.5 (an assumption). The prototype
came within 1.1 % of both super-Earth curves; the tests allow 2 % on every
body, the super-Earths included. At 20 Earth masses the integration is only
checked to converge: no published curve is compared there (issue #616).

**Titan.** Two layers, as in study 89: an iron-free hydrated silicate
core of 2026 km and 2591 kg/m³ (Petricca et al. 2025, *Nature* 648,
556), under water on its melting curve. The core takes
$1 - w$ of the mass, with $w = 1 - \rho_c \cdot \tfrac{4}{3}\pi r_c^3 / M$,
about 0.329. The core's density is constant, not compressed: the paper
describes its layers by average properties. This reproduces Titan's
radius and its $C/MR^2$, which a fully differentiated iron, rock and
water body missed by 6.7 %.

**Limits, in short.**

- **Cold structure.** The laws are at the reference temperature, with
  no thermal pressure. Seager et al. (2007), Grasset et al. (2009) and
  Hakim et al. (2018) put the effect at 1.5 % of the radius or less
  below a 1500 K surface. A hotter surface (a lava world) comes out too
  small by more, to be revisited in the second pull request.
- **No transition-zone phases.** The mantle recipe is two mineral sets
  split at 23.83 GPa. It has no olivine to wadsleyite or ringwoodite
  transition, no post-perovskite, no temperature. Against PREM at
  23.83 GPa the upper side comes out 7.5 % too light (3693 against
  3992 kg/m³) and the lower side 3.5 % too dense (4533 against 4381).
  The two errors partly offset: Earth's radius and $C/MR^2$ are still
  within 0.3 %.
- **Water.** Liquid, VI and VII only between 273.31 and 355 K. Colder
  bodies follow the melting curve. Nothing above 355 K (steam, a
  supercritical fluid) exists yet. Within about 0.1 mK below 355 K the
  IAPWS melting pressure of ice VI already passes the AQUA ice VI / ice
  VII boundary (the two fits reach the triple point a hair apart), so the
  isotherm is refused there too. Ices III, V and VI are 0 K curves,
  1 to 4 % denser than at their real temperature (the comparison with
  Acuña et al. 2021 is in the study); ice VII and the rock are
  300 K fits. The solid-solid boundaries between ices III, V and VI away
  from the melting curve were not found in an open source (Choukroun &
  Grasset 2007 and 2010 and Dunaeva 2010 are paywalled), which is why a
  warm layer skips them.
- **The water layer's temperature** is the planet's equilibrium
  temperature until the climate of the second pull request sets the
  surface temperature. A water world at 355 K or more keeps its water
  outside the structure (see "How it computes them").
- **States by pressure.** The core's liquid outer and solid inner parts
  are the two phases of its equation of state, switched at PREM's
  inner-core boundary pressure (328.851 GPa, the Valencia et al. 2006
  fit): for any body but Earth that is a pressure, not a melting state.
  The water's liquid and ices are the phases of its law at its
  temperature; at the zero surface pressure of this slice liquid water
  would boil, and the vapour belongs to the atmosphere of the second pull
  request. The thermal states come with the temperatures of a later pull
  request.

The envelope and the giants are rewritten too, in the two sections that
follow.

#### Mini-Neptunes and their envelopes

The code is `science::envelope` (the law, over the tables of
`crates/science/data/`, and Lammer et al. 2014's envelope bounds,
`LAMMER_2014` and `lammer_bounds`), `system::planet::envelope` (the
draw) and `system::planet::enveloped` (the layers). A
planet drawn with an envelope below 30 $M_\oplus$ is a rocky or icy core
under a hydrogen-helium layer, and its radius is the core's plus the
layer's thickness (a giant the escape brings below 30 $M_\oplus$ stays a
giant, see "Giants that run away" in
[planet-atmospheres](planet-atmospheres.md#envelope-escape)):

- **The core** holds $(1 - f)\,M$, with its water a share of that mass,
  and is built by the structure of the sections above, integrated at
  zero surface pressure (see "Where it departs from the science"). A core
  whose water is beyond the law of water is the condensed planet, as for
  a planet without an envelope.
- **The thickness** is read in Lopez & Fortney (2014), Tables 2 to 4:
  the radius at 20 mbar of a planet over a rock and iron core, for the
  solar-metallicity atmospheres at 100 Myr, 1 Gyr and 10 Gyr, at 0.1, 10
  and 1000 times Earth's light, for masses of 1 to 20 $M_\oplus$ in eight
  steps and envelopes of 0.01 % to 20 % in eleven. The model subtracts
  from each table radius that model's core, $((1 - f)\,M)^{0.25}\,R_\oplus$
  (their Eq. 1, good to about 2 % for an Earth-like core), and
  interpolates the thickness linearly in the decimal logarithm of age,
  light, mass and envelope share. Age and light are clamped to the grid.
  The 100 Myr table is not monotone in the envelope share at its low
  end: at 0.1 and 10 times Earth's light and 1 to 8.5 $M_\oplus$, the
  radius at 0.01 % is larger than at 0.02 % (1.22 against 1.16
  $R_\oplus$ at 1 $M_\oplus$ and 0.1 times Earth's light), as printed in
  the source; the model keeps the printed values.
  The light is the total of every star's, and the record of the thickness
  cites each star's flux.
  Above the tables' 20 $M_\oplus$, up to 30 $M_\oplus$, the thickness is
  the one read at 20 $M_\oplus$ (same envelope, light and age) times
  $(M/20\,M_\oplus)^{-0.21}$, the mass exponent of their Eq. 3: the
  ratio of Eq. 3 at $M$ to Eq. 3 at 20 $M_\oplus$, so Eq. 3 anchored on
  the tables, continuous at 20 $M_\oplus$. With the tables' own core, at
  the fluxes and ages of the NASA Exoplanet Archive, it gives GJ 436 b
  4.24 $R_\oplus$ (4.22 measured), Kepler-4 b 4.04 (4.00) and HAT-P-11 b
  4.81 (4.73), each within one sigma; K2-27 b (30.9 $M_\oplus$, 4.48),
  past the law's 30 $M_\oplus$, would be 4.55 by the same arithmetic
  (Wiki study 64, § 4).
  Eq. 3 is fitted to their enhanced-opacity models, the tables are solar
  metallicity: between the tables' 13 and 20 $M_\oplus$ rows (5 to 20 %
  of gas) the thickness falls as $M^{-0.15}$ on average (−0.37 to
  +0.01), so −0.21 lies inside what the tables do.
- **The layer** is one gas layer of mass $f M$, the thickness above the
  core. The tables' 20 mbar is the level that the radius refers to; the
  radiative atmosphere above the convective envelope is not a layer of
  its own.

**Why the tables and not the fit.** (Above 20 $M_\oplus$ only the fit's
mass exponent is used, anchored on the tables; Eq. 3 alone would jump by
−10 to +14 % at 20 $M_\oplus$, study 64.) Lopez & Fortney's own power
law for the envelope's thickness (their Eq. 3) matches their full models
to about 0.1 dex and they say it is "not to be used in place of the full
models": against their own tables it is off by 4 to 7 % on average and
by up to 35 % (study, Sect. 2.2). The fit of Chen & Rogers (2016) is
tighter inside its range, but its range, 4 to 400 times Earth's light,
excludes the planets of the habitable zone and beyond, and at Neptune's
0.0011 times Earth's light it gives 18.8 $R_\oplus$ for Neptune.

**Orders of magnitude.** A Neptune-mass planet with 15 % gas comes out
27 475 km, 10.9 % above Neptune's 24 764 km (NASA fact sheet); the tables
alone give +9 to +15 % at that gas share for solar metallicity (study,
Sect. 4). The radius is continuous at 1 $M_\oplus$: 1.7799 to
1.7837 $R_\oplus$ between 0.99 and 1.01 $M_\oplus$ (+0.2 %).

**Calibrations of the envelope's thickness.**

- **A planet under 1 $M_\oplus$ is read at 1 $M_\oplus$** (a plan call).
  No model of Lopez & Fortney goes below 1 $M_\oplus$, and neither does
  Chen & Rogers (2016), whose range is 1 to 20 $M_\oplus$ and
  $10^{-4}$ to 0.2 of gas: no table or model below 1 $M_\oplus$ was found
  in the study. The rule keeps the radius continuous at 1 $M_\oplus$ and
  underestimates a light planet's envelope, whose thickness falls with
  the mass (as $M^{-0.21}$ in their fit).
- **Under $10^{-4}$ of gas the thickness at $10^{-4}$ is scaled by
  $f/10^{-4}$**, linearly to zero without gas. The tables stop at
  0.01 %; no model of a thinner envelope was found. The rule is
  continuous at $10^{-4}$ and gives no thickness without gas. It never
  gives a negative thickness: every node's radius exceeds its own core's
  (the least margin is 0.0053 $R_\oplus$, at 20 $M_\oplus$, 0.01 %, 0.1
  times Earth's light), and $M^{0.25}$ is convex in the logarithm of the
  mass; along the envelope share the core's radius is concave in its
  logarithm, and the gap that opens between two nodes stays under that
  margin.
- **The law reads planets up to 30 $M_\oplus$**
  (`EXTRAPOLATED_MAX_MASS`), past the tables' 20 by Eq. 3's mass
  exponent. Lopez & Fortney fit Eq. 3 on their models of 1 to
  20 $M_\oplus$ (§ 3) and state no range for it ("only meant to be a
  rough approximation of the full models", § 3.1); the extrapolation
  holds within one sigma on three measured Neptunes of 23 to
  26.2 $M_\oplus$ and within 2 % on K2-27 b (30.9 $M_\oplus$), and no
  source bounds it further (Wiki study 65, § 3 and § 5; study 64, § 4).
  The bound is the law's own, apart from the ice/gas giant edge of the draw
  (`GAS_GIANT_MIN_MASS`, also 30 $M_\oplus$); a test fails if the draw
  ever passes it.

#### Giants and the metallic hydrogen boundary

The code is `science::giants` (the table, and Thorngren et al. 2016's
heavy-element fit, `heavy_mass_fit`), `science::hydrogen` (the
boundary), `system::planet::envelope` (the heavy-element draw) and
`system::planet::enveloped` (the layers). A planet drawn from
30 $M_\oplus$ is a giant, and stays one if the escape brings it lower
(study 62): the lower mass of a giant in CLS IV (Rosenthal et al. 2023),
inside the Thorngren et al. 2016 sample, which starts at 20 $M_\oplus$
(Wiki study 64; it was 20 $M_\oplus$ until #1108).

**The radius.** Fortney, Marley & Barnes (2007) give the radius, at 1 bar,
of hydrogen-helium planets over a core of 50/50 ice and rock, at ages of
1 Myr to 10 Gyr (nine, half a decade apart), at 0.02, 0.045, 0.1, 1 and
9.5 au from a star of the Sun's luminosity, for cores of 0, 10, 25, 50
and 100 $M_\oplus$ and masses of 10 to 3 594 $M_\oplus$. The model reads
the 25 files of the authors' page (4 550 rows; provenance and checks in
[GIANTS.md](https://github.com/cyboooooorg/map-generator/blob/main/crates/science/data/GIANTS.md)),
not the three printed tables, since one printed value is a misprint
(Table 4, 9.5 au, 25 $M_\oplus$ core, 464 $M_\oplus$: 1.037 against 1.013 at
3.16 Gyr and 0.985 at 10 Gyr in the file).

- A star of another luminosity is read at the flux-equivalent distance
  $d_\mathrm{eq} = 1/\sqrt{F}$ au, $F$ the light received in Earth's. The
  paper gives the idea (its Eq. 11); the exact use is a choice here.
- The radius and the decimal logarithm of the luminosity are interpolated
  linearly in the logarithms of mass, age and $d_\mathrm{eq}$ and linearly
  in the core mass. Age and $d_\mathrm{eq}$ are clamped to the table's
  axes; nothing is extrapolated.
- The tables leave out some young, light, strongly irradiated models. A
  corner of the interpolation without a row at the mass reads the nearest
  older age that has one; with none, `giant` returns a typed error, never
  a guess. The age actually read is part of the result.
- The heavy-element mass of the draw is bounded to the cores that the
  tables cover at the mass, at every distance and age after 0.1 Gyr
  (`core_bounds`): 0 to 10 $M_\oplus$ from 12.92 to 21, 0 to 25 at 30 to
  40, 0 to 50 at 60 to 100, 0 to 100 at 130 to 2 154, and 10 to 100 from
  2 200 to 3 594 (the coreless file at 0.02 au stops at 2 154). This
  makes the draw and the radius agree, so a drawn giant always has a
  radius. From about 17.4 $M_J$ the fit's band lies above 100
  $M_\oplus$ and the heavy-element mass is that highest core (see "The
  envelope draw").
- **A giant the escape leaves richer in heavy elements** (issue #1166,
  [Wiki study 73](https://github.com/cyboooooorg/map-generator/wiki/73-metal-rich-giants-after-escape)).
  The escape removes gas, not heavy elements, so a stripped giant can
  need a core the tables lack at its kept mass: the 100 $M_\oplus$ block
  starts at 129.15 $M_\oplus$ and the 50 $M_\oplus$ block at 59.95, so a
  core of 50 to 100 $M_\oplus$ under 129.15, or of 25 to 50 under 59.95,
  has no row. Such a giant is read at the largest core the tables cover
  at its mass (`core_bounds`), and its radius is multiplied by
  $R(M, Z) / R(M, Z_\mathrm{cap})$ of Baraffe, Chabrier & Barman (2008),
  $Z$ its heavy-element mass over its mass and $Z_\mathrm{cap}$ the
  capped core's. Their evolution tracks cover 10 to 318 $M_\oplus$ at
  $Z$ = 0.5 and 0.9, and up to 3 180 $M_\oplus$ at $Z$ = 0.02 and 0.1,
  from 0.01 to 10 Gyr, under the Sun at 0.045 au, with the heavy elements
  spread through the planet above about 20 $M_\oplus$ (provenance in
  [GIANTS.md](https://github.com/cyboooooorg/map-generator/blob/main/crates/science/data/GIANTS.md)).
  Fortney et al. keep the flux and the age; Baraffe et al. only say how
  much the extra heavy elements shrink the planet. Where both have the
  planet they agree within −2.3 to +6.5 % (100 $M_\oplus$ with
  $Z$ = 0.5 at 1 Gyr and 0.045 au: 0.795 $R_J$ in Fortney's tables,
  0.787 in Baraffe's). A giant of 120.1 $M_\oplus$ with a 76.5
  $M_\oplus$ core at 12 900 $F_\oplus$ and 4.5 Gyr comes out
  0.718 $R_J$, against 0.869 with the capped core of 50 $M_\oplus$. Its
  luminosity is the capped core's (see the calibrations below). A giant
  above $Z$ = 0.9, Baraffe et al.'s last table (under 10 % of gas),
  is still refused, and the placement drops it. Every giant the tables
  cover reads as before.
- No inflation. The tables are the uninflated radius, and hot Jupiters
  stay near 1 $R_J$ until the integrated structure of issue #621 (the
  heating efficiency of Thorngren & Fortney 2018 is not a radius).

![Radius at 1 bar of giant planets against mass, for cores of 0, 10 and 25 Earth masses, with Jupiter and Saturn.](figures/giant-radius.svg)

*Radius at 1 bar, in units of Jupiter's equatorial radius, of giants of 20
to 3 000 $M_\oplus$ at 4.5 Gyr and 5.2 au from a star of the Sun's
luminosity, for cores of 0, 10 and 25 $M_\oplus$. Drawn by
`tools/figures` from `giants::giant` (Fortney, Marley & Barnes 2007, see
[GIANTS.md](https://github.com/cyboooooorg/map-generator/blob/main/crates/science/data/GIANTS.md)),
and regenerated by `mise run docs:figures`. The 25 $M_\oplus$ core starts
near 28 $M_\oplus$, where the tables have a row for it. Jupiter and
Saturn are the NASA planetary fact sheets' masses and equatorial radii at
the 1 bar level (71 492 and 60 268 km; entries 116 and 117), the
convention of Fortney et al.
The curves are at Jupiter's distance; Saturn sits at 9.6 au, where a
planet of its mass is slightly smaller.*

**The core's radius** is Fortney et al.'s Eq. 7 (their coefficients as
corrected in v4 of the paper) at an ice mass fraction of 0.5, the tables'
own core, so that the radius, the core and the layers come from one
model. It reproduces their Table 1: 2.462, 3.172 and 3.985 $R_\oplus$
at 10, 31.6 and 100 $M_\oplus$ against 2.48, 3.23 and 4.03 (the paper
gives 2.5 % on average, over 0.01 to 100 $M_\oplus$). The structure of
the sections above is not used: giant cores of 10 to 100 $M_\oplus$ are
beyond the pressures it is fitted to (issue #616).

**Against Jupiter and Saturn** (tests of `science::giants`): Jupiter's
mass with a 10 $M_\oplus$ core at 9.5 au and 4.5 Gyr gives 71 524 km,
+0.04 % of 71 492 km (NASA fact sheet); Saturn's with cores of 10 and
25 $M_\oplus$ gives 62 504 and 56 715 km, either side of its 60 268 km
(the core that fits lies between); a hot Jupiter with no core at
0.045 au gives 1.1077 $R_J$ against 1.107 in the paper's Table 4. A
drawn Jupiter of the engine's tests comes out 72 635 km (+1.6 %).

**The metallic hydrogen boundary.** Hydrogen turns metallic over a range
of pressures that the published work does not agree on: onset at 50 GPa
(Wahl et al. 2017), critical point near 120 GPa (Morales et al. 2010),
the "ionization boundary" near 100 GPa (1 Mbar) in the Juno-era models of
Jupiter (Debras & Chabrier 2019), visible absorption near 150 GPa and
metallic reflectivity near 200 GPa (Celliers et al. 2018). The two
laboratory measurements differ by up to 95 GPa. The model takes one
pressure, 100 GPa, and no temperature, as the boundary between a
molecular layer and a metallic one.

The pressure is located by an index-one polytrope of the whole giant,
$P = K\rho^2$, with Hubbard's (2013) Eqs. 61 and 62:

$$
\rho(r) = \rho_c\,\frac{\sin\xi}{\xi},\quad \xi = \frac{\pi r}{R},\quad
\rho_c = \frac{\pi^2}{3}\,\bar\rho,\quad K = \frac{2 G R^2}{\pi}
$$

Pressure falls with $r$, so the radius of 100 GPa is found by bisection,
and the mass inside it is $M(\sin\xi - \xi\cos\xi)/\pi$ (the same
solution). The constants follow from the Lane-Emden solution, not from a
printed value. For Jupiter's mass and radius the polytrope puts 0.1 and
2 Mbar at 0.95 and 0.80 of the radius and 1 Mbar at 0.853, inside the
0.80 to 0.93 that Debras & Chabrier give for their region of 0.1 to 2
Mbar (the test checks that range).

A giant has this boundary only above 50 $M_\oplus$ and with a core under
a quarter of its mass; every other planet with an envelope has one gas
layer. The layers of a giant are then the core of the heavy-element mass,
a metallic layer from the core to the boundary (its mass is the
polytrope's mass inside the boundary minus the core's) and a molecular
layer to the surface. A drawn Jupiter has a 10 $M_\oplus$ core to
15 705 km, a metallic layer to 61 648 km (0.849 of the radius,
276.3 $M_\oplus$) and a molecular one to 72 635 km (31.7 $M_\oplus$).

The polytrope is checked against Jupiter only. For Saturn (95.1
$M_\oplus$) and Neptune the same formulas put 1 Mbar at 0.68 and 0.70 of
the radius, and no published pressure profile was found to check them;
"a planet with a large core is not an n = 1 body", hence the 25 % rule.
For a mini-Neptune the thin-shell estimate $P = G M_c M_e/(4\pi
R_c^4)$ gives 0.3 Mbar at the base of a 5 % envelope on 5 $M_\oplus$ and
1.3 Mbar at 10 % on 10 $M_\oplus$ (study, Sect. 5.2; unsourced beyond the
hydrostatic relation): that estimate gives a base pressure, not a
radius, so the model places no boundary there.

**The internal heat of a giant** is its table's internal luminosity $L$,
interpolated like the radius, plus the heat of its helium rain (see [The
heat of the rewrite](gas-giant-bands.md#the-heat-of-the-rewrite)), as the
secular heat; the radiogenic heat is zero, since $L$ is the total the model
carries (a `Definition:`); the tide is the usual one (see "The heat
inside"), over the radius of the whole planet. One computation gives the
radius and the heat. A drawn Jupiter
loses $4.43 \times 10^{17}$ W. A giant whose radius leaves no thickness
over its core (a table radius at or below the core's) is a typed error,
not a clipped radius.

**Calibrations of the giants.**

- **A giant heavier than 3 593.81 $M_\oplus$ is read at that mass.**
  Giants are drawn up to about 13 $M_J$ (4 130 $M_\oplus$) and no table of
  Fortney et al. goes beyond 11.3 $M_J$. The radius is nearly flat there:
  1.055 to 1.023 $R_J$ from 2 154 to 3 594 $M_\oplus$ (their Table 4, 9.5
  au, no core, 4.5 Gyr). A table of heavier giants was searched: none
  (the study's Sect. 1.5 lists the newer and alternative tables).
- **A giant's core is solid.** A placeholder: the state of a dilute
  ice-rock core at tens of Mbar is not modelled until the temperature
  profile of the later pull requests arrives, the same convention as the
  imposed solid mantle of a rocky planet. A state of a giant's core
  usable without a temperature profile was searched: none (Jupiter's may
  be diluted over a large share of its radius, Wahl et al. 2017).
- **The cores are bounded from the ages after 0.1 Gyr.** `core_bounds`
  asks every distance to bracket the mass at every tabulated age after
  0.1 Gyr, a modelling choice: the 0.1 Gyr block leaves out some light
  irradiated models (at 0.02 au a 10 $M_\oplus$ core starts at 21.54
  $M_\oplus$ there), and a corner without its row falls back to the next
  age. Fortney et al. (2007) give no age from which their grid is
  complete.
- **The boundary at 100 GPa.** A single measured value was searched:
  none; the published range is 50 to 200 GPa (above), the boundary has no
  temperature, and 100 GPa is the one that the Jupiter models use.
- **The boundary only above 50 $M_\oplus$.** The polytrope matches
  Jupiter and is unvalidated for Saturn and Neptune; a published mass
  above which a giant has a metallic layer was searched: none found.
- **The boundary only under a quarter of the mass in the core.** A
  published core share up to which an index-one polytrope holds was
  searched: none found; the 25 % is the study's own proposal.
- **A metal-rich giant scaled by Baraffe et al.'s ratio** (Wiki study 73,
  option B, the user's decision of 2026-12-09; `giants::metal_rich`).
  Two calibrations. Baraffe et al.'s tracks are read linearly in $Z$
  between 0.02, 0.1, 0.5 and 0.9, and in the logarithms of mass and age
  like Fortney's, each track clamped to its own ages. Their one
  irradiation, the Sun at 0.045 au, stands for every flux: their
  non-irradiated tracks move the ratio by 3 to 5 % at 100 $M_\oplus$
  and 1 Gyr ($R(0.9)/R(0.5)$ is 0.712 irradiated and 0.735 without).
  The radius steps at the tables' floors by at most 2.3 % at 0.045 au
  and 1 Gyr (under 129.15 $M_\oplus$, cores of 52.84, 76.5 and
  85 $M_\oplus$ give 0.860, 0.740 and 0.704 $R_J$, against 0.862, 0.734
  and 0.688 on it), and by −3.8 to +11.2 % over 0.02 to 9.5 au and 0.1
  to 10 Gyr, the most for young giants close in. The luminosity is not
  scaled: Baraffe et al.'s rises with $Z$ where Fortney's falls with the
  core, so their ratio would widen the step at the floors to up to 3.4
  times Fortney's own row, against up to 2.3 with the capped core's.
  Searched and not found (study 73): a grid above $Z$ = 0.9 at 30 to
  150 $M_\oplus$ with ages and several irradiations, a grid of
  metal-rich giants at several irradiations above 500 $F_\oplus$, and
  how the ratio between two $Z$ moves with the flux above 494
  $F_\oplus$; planetsynth (Müller & Helled 2021) stops at $Z$ = 0.8 and
  735 $F_\oplus$.

**Hydrated moons.** Callisto's moment of inertia, 0.345 ± 0.005 (Cascioli et
al. 2026, entry 211) or 0.355 (Anderson et al. 2001), is too high for an iron
core and dry rock under clean ice, which give 0.319 at most. Two readings
explain it: rock and ice still mixed to some depth, or ice fully separated from
a light rock that kept its water. The model takes the second, as for Titan
([study 126](https://github.com/cyboooooorg/map-generator/wiki/126-differentiation-of-icy-moons)):
a core without iron, of one density, under the water.

| Moon | Core | Water | $C/MR^2$ | Measured |
| --- | --- | --- | --- | --- |
| `titan-like` | 2591 kg/m³ (Petricca et al. 2025) | 32.8 % | 0.339 | 0.3414 |
| `callisto-like` | 2500 kg/m³ (Cascioli et al. 2026) | 29.6 % | 0.342 | 0.345 ± 0.005 |
| `enceladus-like` | 2300 kg/m³ (Park et al. 2024, entry 212) | 28.5 % | 0.336 | 0.335 (Iess et al. 2014) |

The water shares of Callisto and Enceladus are calibrations: each gives the
moon's measured radius over its core.

A drawn moon of a giant that formed with ice takes Titan's core, 2591 kg/m³,
unless it is locked 2:1 with a neighbour, inner or outer: the tides of the
resonance are then held to have dried its rock, and it keeps an iron core
and dry rock, as Ganymede and Europa do. A moon whose
centre stays under 300 MPa (the threshold of an unconsolidated core, see "The
ice shell and the ocean beneath") keeps a hydrated core even in a resonance, as
Enceladus does. Of 255 moons of 60 drawn systems, 49 take one: they grow by 2
to 19 % in radius (6 % for the middle one), and no other body moves.

**In words.** Rock that stayed cool and wet is light, so the mass of the moon
sits less at its centre.

**The iron of the giants' moons.** Every other moon of a giant, asked or drawn,
icy or dry, keeps an iron core of 0.156 of its dry mass (#1657, system engine
135). It is Ganymede's split, 0.085 of core and 0.46 of rock (Rodriguez-Mozos &
Moya 2022, Table 5). Drawn from 0 to 0.8 as a planet's, the iron gave moments of
inertia far too low:

| Moon | $C/MR^2$, iron drawn | $C/MR^2$, iron at 0.156 | Measured (Nimmo et al. 2026, Table 1) |
| --- | --- | --- | --- |
| Io | 0.346 (iron at 0.4) | 0.371 | 0.3782 ± 0.0002 |
| Europa | 0.303 | 0.332 | 0.3547 ± 0.0024 |
| Ganymede | 0.290 | 0.307 | 0.3161 ± 0.004 |

Europa's and Ganymede's are the middle ones of 400 draws
([study 126](https://github.com/cyboooooorg/map-generator/wiki/126-differentiation-of-icy-moons));
Io's are at its measured mass. Io was not used to choose the share, so it is a
check of it.

Of 255 moons of 60 drawn systems, 165 take this share: their radius changes by
−3 to +17 % (+4 % for the middle one), and 29 of them move by more than 1 K,
from −28 to +90 K. Half of these are dry moons that had drawn much iron: wider,
they hold a thinner air. The one that warms by 90 K, an icy moon of 0.18 Earth
masses, holds more rock: it outgasses 22 bar of nitrogen in place of 18, and its
giant's plasma, which took all of it, now leaves it 9. No planet moves.

**A moon's core and water, earlier model.** In the earlier model (tag
`legacy-final`) a moon's layers differed from a planet's in
three ways (`differentiation::moon_core`, for a body heated by the tides
of a host other than its star). Its iron core is the Fe–FeS eutectic, of
5.15 g/cm³, as the Galileo gravity models take Io's (Anderson et al.
2001: a core of about 20 % of the mass and 950 km under a 3.27 g/cm³
mantle) and Europa's (Anderson et al. 1998): segregated at low pressure,
the core keeps its sulfur, where a planet's takes the denser 7.0 its
radii are calibrated on. A small icy moon whose centre stays under
300 MPa (the threshold that keeps its core unconsolidated, see "The ice
shell and the ocean beneath") separates no iron at all: its rock never
compacts nor reaches the Fe–FeS eutectic, and the water that reaches it
hydrates it into a porous core of 2.4 g/cm³ (Iess et al. 2014; Choblet
et al. 2017). And a water layer whose base stays under the 350 MPa of
ice V holds no high-pressure ice: it takes the density of liquid water,
1.0 g/cm³, over its shell of ice Ih, 0.92 (Feistel & Wagner 2006), not
the 1.25 of a large moon's mix of ices. Each other layer keeps its mass
and volume, so the radius follows: Io comes out 1763 to 1811 km (1821.6
observed), Enceladus 247 to 261 km (252.1), with its archetype's ice
share set by mass balance to 32 to 37 % (its 1.61 g/cm³ over a 2.4 g/cm³
core under water of 0.95 to 1).

**The moment of inertia, earlier model.** The earlier model stored the factor
$C / (M R^2)$ of
its layers, each of uniform density:

$$
\frac{C}{M R^2}
  = \frac{2}{5\,M R^2} \sum_i m_i \frac{r_i^5 - r_{i-1}^5}{r_i^3 - r_{i-1}^3}
$$

0.4 for a uniform sphere, less the more the mass sits at the centre.
Over the asked moons of seeds 1 to 20: Io 0.370 to 0.376 (0.378
measured, Anderson et al. 2001), Europa 0.321 to 0.343 (0.346, Anderson
et al. 1998; a Europa drawn with 10 % water comes out lowest),
Enceladus 0.334 to 0.337 (0.335, Iess et al. 2014), Ganymede 0.306 to
0.315 (0.311). Within each layer the compression was left out, so a large
planet came out high (Earth 0.354 against 0.3307 measured); the
integrated structure above gives Earth 0.3299 and replaces it for the
solid layers.

### The heat inside

The code is `science::heat` (the laws) and `system::planet::heat` (which
body gets which law).

**Radiogenic.** Uranium-238 and -235, thorium-232 and potassium-40 decay
and heat the rock. Each isotope's power per kilogram of silicate today is
the abundance of its element in Earth's silicate part, times the heat
per kilogram of the element (Dye 2012, Table 3: U 98.5 and Th 26.3
µW/kg; K $3.400 \times 10^{-3}$ µW/kg, derived below), times the
isotope's share of the element
(U-238: 0.958, derived in the heat study). The abundances are 20 ng/g
for uranium and 80 ng/g for thorium, calibrations inside the published
models (see "Where it departs from the science"), and 280 µg/g for potassium (Arevalo
et al. 2009, a K/U ratio, read in its abstract). Each isotope is carried
to the planet's age by its half-life (Dye 2012, Table 2: 4.468, 0.704
and 14.05 Gyr; for potassium-40 the DDEP evaluation of 2025, 1.2522 Gyr,
Mougeot 2025, which the argon of the air shares, see
[planet atmospheres](planet-atmospheres.md#argon-study-29); Dye 2012's
1.277 Gyr, taken until #694, was 0.6 to 2.3 % longer than every
evaluation, and the earlier model used 1.248 Gyr):

$$
H = m_\mathrm{sil} \Big( a \sum_{i \in \mathrm{U, Th}}
  p_i\, e^{\lambda_i (4.5673 - t)} +
  p_\mathrm{K}\, e^{\lambda_\mathrm{K} (4.5673 - t)} \Big)
$$

where $p_i$ is the isotope's power per kilogram today, $m_\mathrm{sil}$
the silicate mass, $a$ the planet's abundance of uranium and thorium
relative to its rock's, Earth's here (potassium is not drawn, see below),
$\lambda_i = \ln 2 / t_{1/2,i}$, $t$ the age in Gyr and 4.5673 Gyr Earth's
age (Connelly et al. 2012, read in its abstract). Earth's silicate mass
is $4.03 \times 10^{24}$ kg (Dye 2012, Table 7).

**Potassium's heat, derived.** Potassium's heat per kilogram is the
product of its ⁴⁰K atoms, their decay constant and the heat of a decay,
all from the DDEP evaluation of 2025 (the LNE-LNHB table of ⁴⁰K, read,
Mougeot et al. 2026), so that it shares the half-life the argon reads:

$$
h_K = \frac{x_{40} N_A}{m_K} \, \frac{\ln 2}{t_{1/2}} \sum_b P_b E_b
$$

with $x_{40}$ = 0.011668 % of the atoms (Naumenko et al. 2013, as DDEP
takes it), $m_K$ = 39.0983 g/mol (CIAAW), $t_{1/2}$ = 1.2522 Gyr of
Julian years (λ = 17.541e-18 /s), and for each branch its share and the
energy it leaves in the rock: β⁻ 89.56 % with its electron's mean
582.898 keV (the antineutrino leaves the planet), capture to ⁴⁰Ar's
level 10.34 % with the 1460.851 keV transition (the neutrino leaves),
β⁺ 0.00103 % with its positron's mean 251.757 keV and the two 511 keV
photons of its annihilation. The capture to the ground state and the
atomic relaxation after each capture leave at most argon's K-shell 3.2
keV on 10.44 % of the decays, under 0.05 %: left out. That is 673.1 keV
a decay and $h_K = 3.400 \times 10^{-9}$ W/kg. Dye 2012's $3.33 \times
10^{-3}$ µW/kg, taken until #694, is the same product on his λ,
17.200e-18 /s: carried to DDEP's λ it is $3.396 \times 10^{-9}$, 0.1 %
from the derived value (test `potassiums_heat_is_dyes_on_ddeps_decay_constant`,
which also checks the β⁻ activity, 28.233 per second and gram, against
DDEP's measured 28.23 ± 0.06). Earth's radiogenic power today moves
from 20.18 to 20.25 TW (+0.39 %), at formation from 103.1 to 104.1 TW.

**In words.** The younger the planet, the more heat; the isotopes with
short half-lives dominate early.

**Orders of magnitude.** Earth makes 20.3 TW today (20.25): uranium-238
38 %, thorium-232 42 %, potassium-40 19 %, uranium-235 2 %. The published
models span 11 to 38 TW (Dye 2012). The abundance $a$ is drawn uniform
in dex from -0.5 to +0.5 around 1 (Nimmo et al. 2020, see the draw bounds
above); the earlier models drew 0.23 and 0.15 dex. An asked `earth-like`
sets $a = 1$.

**Potassium is not drawn.** The abundance scales uranium and thorium
only: potassium-40 stays at its rock's value, Earth's 280 µg/g or a giant's
moons' 870 µg/g, whatever $a$ (Wiki study 76, issue #1092). The
bound's source varies only uranium and thorium; it notes
that potassium, made by type II supernovae and the s-process, varies
little from star to star, while its volatility spreads it between the
bodies of one system in a way "much harder to predict a priori" (Nimmo et
al. 2020, pp. 4-5). Unterborn et al. 2022 (entry 168) hold it at
Earth's for the same reason. Potassium is 19 % of Earth's radiogenic
heat today and 46 % at formation, so holding it narrows the spread:
at the draw's ends Earth's silicate part makes 9.0 and 55.8 TW today,
against 6.4 and 64.0 TW had potassium followed (derived). The earlier
model scaled all four isotopes by one abundance, with no source for
potassium.

**The moons of giants (#1354, Wiki study 94).** Every moon of a giant,
drawn, asked or captured, takes the radiogenic rock of an L/LL chondrite
in place of Earth's silicate: uranium 13 ng/g, thorium 43 ng/g and
potassium 870 µg/g, the mean of the L group (13, 40, 880) and the LL
group (13, 46, 860) of Lodders 2021 (Table 1, read). They are counted
per kilogram of dry rock and iron, so the heat and the argon take the
core and the mantle together, $(1 - w)\,M$, where Earth's silicate is
counted per kilogram of mantle. Kuskov & Kronrod 2006 (abstract) find
the rock-iron cores of the four Galilean moons alike and close to L/LL
chondrites, and Kronrod et al. 2020 (abstract) take it for Titan. Today
it makes $5.37 \times 10^{-12}$ W/kg (derived, 4.567 Gyr, the mean of
the two groups), against Earth's silicate 5.03. It is not less than
Earth's, though the first guess was that chondrites hold less: Earth's
silicate is 2.65 times CI in uranium and thorium (McDonough 2025, read
in study 94), but a chondrite is measured with its iron and without the
water CI holds, its potassium is 1.9 to 3.1 times Earth's, and the
mantle-only count lost up to 80 % of a moon's heat to its drawn core
fraction (study 94, sections 1 and 4). L/LL on the
rock of Kuskov & Kronrod's Callisto gives 3.9 to 4.0 mW/m² against their 3.3
to 3.7 (derived), and 5.5 to 5.8 on the asked one's, which holds more rock
(#1407); on Titan's
5.8 to 5.9, against about 5.8. Planets and the moons of rocky planets
keep Earth's silicate. The drawn abundance $a$ scales uranium and
thorium only, around the rock's own value; an asked moon's 0 dex is the
chondritic value itself. In the code: `science::heat::Rock`
(`EarthSilicate`, `Chondritic`) and the mark `system.moons.chondritic`,
imposed in `placed_moon`'s two giant callers.

**Secular cooling.** A planet also loses the heat it was born with: its
mantle and core cool. Earth loses 46.7 TW through its surface (Davies &
Davies 2010), so 26.4 TW beyond its radiogenic 20.3 (the model's 46.7 TW
total is that split, by construction). The model scales that by the
silicate mass, which holds the heat, and lets it decay with
age over a cooling time that grows as the area of the body, $R^2$ with
$R^3 \propto M$:

$$
S = S_\oplus\, \frac{m_\mathrm{sil}}{m_{\mathrm{sil},\oplus}}\,
  e^{4.5673/\tau_\oplus - t/\tau},
\qquad \tau = \tau_\oplus \left(\frac{m_\mathrm{sil}}{m_{\mathrm{sil},\oplus}}\right)^{2/3}
$$

with $S_\oplus$ = 26.4 TW and $\tau_\oplus$ = 10 Gyr. Both the
10 Gyr and the exponent 2/3 are calibrations: no source gives a cooling
time or its scaling with mass (see "Where it departs from the science").

**In words.** Every body holds the same heat per kilogram when it forms;
a small one loses it sooner, so an old Mars or Moon keeps little and a
super-Earth keeps more than its share.

**Giants and mini-Neptunes.** A giant's secular heat is the internal
luminosity of the table that gives its radius (see "Giants and the
metallic hydrogen boundary"), helium rain included; its radiogenic heat is
zero, since that luminosity is the total the model carries. A mini-Neptune
has the radiogenic heat of its core's rock, and as its secular heat the rest
of what its core and its envelope lose as they cool (see [The heat of the
rewrite](gas-giant-bands.md#the-heat-of-the-rewrite)). Both have a tide over
the radius of the whole planet, with the response of an enveloped body.

**Tidal.** A host raises tides in a planet on an eccentric orbit, and
friction turns them into heat (Peale, Cassen & Reynolds 1979):

$$
\dot E = \frac{21}{2}\,\frac{k_2}{Q}\,\frac{G M_h^2 R^5 n\, e^2}{a^6}
$$

with $M_h$ the host's mass, $R$ the planet's radius, $a$ and $e$ its orbit's
semi-major axis and eccentricity, $n$ its mean motion, and $k_2/Q$ the
tidal response. The host is the star for a planet; for a moon it is its
planet, on the moon's orbit around it, while the star's light still
arrives at the planet's orbit.

The tidal response $k_2/Q$ depends on what the planet is made of, read
from its composition, never from a class or a type name:

| Body | Rule | $k_2/Q$ | Source |
| --- | --- | --- | --- |
| Enveloped | at least 0.1 % of the mass in gas | $1.102 \times 10^{-5}$ | Jupiter's, measured (Lainey et al. 2009; Lainey 2016, Table 1) |
| Icy | otherwise, at least 5 % water and ices | $1.5 \times 10^{-3}$ | calibration, on Europa's shell alone (Levin et al. 2025; #1494) |
| Rocky | the rest | $6 \times 10^{-3}$ | calibration: $k_2$ 0.3, $Q$ 50 (Henning et al. 2009) |

The two thresholds are calibrations as well, kept from the earlier model.
A mini-Neptune or a giant is enveloped, over the radius of the whole
planet. A gas envelope dissipates little: Jupiter's $k_2/Q$ is about 1400 times
smaller than Io's. The rocky value is a model baseline for a cold
planet, not a measurement: Io's measured 0.015 ± 0.003 is that of a
partly molten body, and Earth's and Mars's, derived from Lainey (2016,
Table 1), are $1.08 \times 10^{-3}$ and $1.74 \times 10^{-3}$. Of the icy
moons only Titan has a measured $\mathrm{Im}(k_2)$, 0.135 ±
0.035 (Petricca et al. 2025), some 90 times the calibration, and its
authors read it as a Titan without an ocean; its spin gives a $k_2/Q$ of
0.058 to 0.12 (Downey & Nimmo 2025). Enceladus's assumed value is
$9 \times 10^{-5}$ (Meyer & Wisdom 2007), or 0.02 as Nimmo et al. (2023)
estimate it. The icy value was $2.5 \times 10^{-3}$ before system engine 113
(#1494), a $k_2$ of 0.25 over an assumed $Q$ of about 100 (Quick & Marsh
2015): a convention, not a measurement.

**Orders of magnitude.** The test of the law takes Io round Jupiter with
Io's measured $k_2/Q$ = 0.015 ± 0.003 (Lainey et al. 2009), $e$ = 0.004
and $a$ = 421 800 km (JPL satellite mean elements): over that $k_2/Q$
range it gets $7.1$ to $10.6 \times 10^{13}$ W, which overlaps the
$1.3 \pm 0.4 \times 10^{14}$ W that Veeder et al. (2004) observe. The
test asserts that overlap, so it does not hang on the third digit of $e$
(0.0041 in secondary sources raises the heat by 5 %). Io's radius and
Jupiter's mass are the NASA fact sheets'. The Veeder range was read in
the abstract through a search result, not in the paper.

**Moons in resonance.** Neighbouring moons locked in a 2:1 resonance
form a chain, as Io, Europa and Ganymede, or Enceladus and Dione
(`system::resonance`, #1371). The host's tides push the inner moon of
each pair outward (a middle moon, as Europa, only in its pair with
Ganymede) with a torque

$$
T_i = \frac{3}{2}\,\frac{k_2}{Q}\bigg|_h\,\frac{G m_i^2 R_h^5}{a_i^6}
$$

and the resonance locks each pair of neighbours together: they migrate
as one, at the mean motion $\bar n = \sum n_i L_i / \sum L_i$ weighted by
their orbits' angular momenta $L_i = m_i n_i a_i^2$. What the torque
pumps into the two orbits and the orbits do not keep is dissipated by the
eccentricity the resonance forces (Meyer & Wisdom 2007, eq. 15, the
inner moon's torque alone, `science::tides::pair_heat`; their eq. 17 adds
the outer moon's torque and halves Enceladus's heat). The host raises no
torque on the outer moon (Nimmo, Neveu & Howett 2023, sect. 3.1: theory
makes a torque on both moons unlikely, but astrometry finds one on Dione,
which Jacobson 2022 measures, and their best guess is a small torque on
Dione and about 50 GW; Fuller, Luan & Quataert 2016, sect. 5.4, find about
50 GW for Enceladus when the outer moon does not migrate), so only the
inner moon's torque $T_0$ pumps the pair, which keeps $\bar n T_0$:

$$
\dot E = T_0 \, (n_0 - \bar n)
$$

The locked $k_2/Q$ stays fitted on the inner moon alone, not on the
pair's joint migration. With no torque on Dione and $k_2/Q$ fitted on the
pair, Nimmo et al. (2023, table 1) find 130 to 350 GW, beyond the 54 GW
bound that Miles et al. (2025) put on Enceladus's total loss; with both
torques, 7 GW.

Each pair's heat goes to its inner moon, as Meyer & Wisdom put all of
the Enceladus–Dione pair's heat in Enceladus (an assumption of theirs,
not a result): the inner moon, closer to
the host, carries the larger forced tide (Io over Europa). The pair, not
the whole chain, so that a moon's heat depends on its own orbit and its
outer neighbour's, not on the moons further out or on any drawn
eccentricity. The outermost moon of a chain gets none.

**A moon no resonance feeds goes round, and cools.** The tide that heats
a moon takes its energy from its orbit, and rounds it in the time
$\tau_e = \frac{2}{21}\frac{Q}{k_2}\frac{m}{M}\left(\frac{a}{R}\right)^5
\frac{1}{n}$ ([tidal-locking.md](tidal-locking.md), "Tides round the orbit
too"; `science::tides::circularisation_time`). A drawn moon of a giant
starts on its drawn eccentricity $e_0$ and is left, at the age $t$ of its
system (#1520, `planet::heat::eccentricity_left`), with

$$
e^2 = e_r^2 + \max(0,\, e_0^2 - e_r^2)\; e^{-2t/\tau_e}
$$

(the last $e$ is the exponential's), where $e_r$ is the eccentricity whose
tide is the pair's heat $\dot E$ above, 0 for a moon that is the inner member
of no pair. It is at most $2^{2/3} - 1 = 0.587$, where the moon would reach
its partner's orbit. Below that cap its orbit and its heat agree: the state
publishes $e$, and the heat is its tide. Before, every moon kept its drawn
eccentricity: of 236 moons above 0.05 Earth radii (96 systems), 171 had a
$\tau_e$ shorter than the age of their system, and only 42 of these a
resonance heat above their own tide. One icy moon gave off 797 W/m² (Io, about
2.5) on an orbit that would be round in 700 years, in a system of 7.6 Gyr. An
asked moon keeps its archetype's eccentricity and the larger of its tide and
its pair's heat, as Io dissipates faster than its resonance resupplies (Lainey
et al. 2009). Since system engine 122, over 309 moons of giants (the same 96
systems), the largest heat flux went from 1990 to 106 W/m², the moons above
2.5 W/m² from 54 to 30, and the icy moons above 270 K from 11 to 5. The 57
whose eccentricity a resonance raised have 0.009 at the median and 0.13 at
most.

The host's $k_2/Q$ is not one value per planet but follows from
resonance locking (Fuller, Luan & Quataert 2016,
`science::tides::locked_k2_over_q`): the host dissipates so that its
innermost regular moon migrates outward over the system's age,
$a/\dot a = t$, which gives

$$
\frac{k_2}{Q}\bigg|_h = \frac{n a^8}{3\,t\,G m R_h^5}
$$

for that moon's $m$, $a$ and $n$. Two calibrations set it: the migration
time is one age of the system (`MIGRATION_AGES`, from Fuller, Luan &
Quataert's eq. 1 and 12, a migration "comparable to the age of the solar
system"), and $k_2/Q$ is at most $3 \times 10^{-3}$
(`MAX_HOST_K2_OVER_Q`, a calibration: Saturn's dissipation at Titan's
frequency from radio tracking, $(3.08 \pm 0.55) \times 10^{-3}$ at 3
sigma, a $Q$ of 124 with a $k_2$ of 0.382 $\pm$ 0.017 at 3 sigma,
Lainey et al. 2020, table 1 and text; no limit set by a giant's
structure was found, see the calibrations below).
One value per giant, taken at its innermost regular
moon, drawn or asked (never a captured one), as the measured ones are
taken at their inner moons' frequencies (Jupiter's at Io's, Lainey et
al. 2009; Saturn's from its inner moons, Lainey et al. 2012). It is
recorded only round a giant with a pair, and used for this heat alone.

**A chain member alone sets no lock.** `europa-like` and
`ganymede-like` stand inside a Laplace chain, not at its inner end: the
real Europa is pushed out by Io, not by its own lock. When such a moon is
asked and is the giant's innermost, the moon that would push it is not in
the system, and its host keeps Jupiter's measured
$1.102 \times 10^{-5}$ (#1395, system engine 110). `io-like` and
`enceladus-like` are the inner members of their chains, and lock their
host.

**Two values, on purpose.** The tidal bound on the moons' masses
([how-many-moons.md](how-many-moons.md)) keeps Jupiter's constant, not
the locked value. Barnes & O'Brien (2002) integrate a $Q$ that does not
depend on the tide's frequency; under a lock a moon migrates in about the
age of the system whatever its mass, so no bound on its mass follows. The
choice hardly shows: of the 355 moons of 90 drawn chains (the tier-3
censuses, system engine 108), Jupiter's value and the locked one remove
none, Saturn's $1.59 \times 10^{-4}$ or $2.3 \times 10^{-4}$ two, round
one ice giant at 0.20 au (Wiki study 99).

**Which drawn moons are locked.** The disc decides (`system::moons`,
[how-many-moons.md](how-many-moons.md)): a disc with an inner cavity
traps its inner three moons in 2:1 and its fourth in half the discs, an
open disc with no dominant moon each pair with odds of 8.5 %, a dominant
or an impact disc none (sources on that page). A locked moon is placed
at exactly twice its inner neighbour's period. No capture model is
ported: legacy judged which pairs converge and lock from their migration
rates (a convergent pair meeting a first-order resonance slowly is
captured, Goldreich 1965; Peale 1976; Murray & Dermott 1999, §8.12; as
Io drove Europa and the two Ganymede into the Laplace resonance, Yoder
1979). A moon of a chain of three or more, not its innermost
(`system::moons::laplace_members`), went through Laplace-like
resonances, whose tidal episode an ice crust keeps (see
[impact-craters.md](impact-craters.md), "A past tidal episode renews
part of a resonant moon").

**Asked moons.** A moon asked by archetype is never moved and links to
no drawn neighbour (#1095): it breaks the chain at its place. Its
archetype names its outer partner instead, by its mass over the host's,
drawn in a range from legacy's archetypes and the JPL masses: Dione for
`enceladus-like` ($1.85$ to $2.0 \times 10^{-6}$), Europa for `io-like`
($2.4$ to $2.6 \times 10^{-5}$), Ganymede for `europa-like` ($7.5$ to
$8.1 \times 10^{-5}$). The partner sits at the commensurability,
$2^{2/3}$ times the moon's axis, and heats the moon without being placed
in the system, as the Laplace flag of an asked moon is (#566).

**Orders of magnitude.** At 4.57 Gyr, locking gives Jupiter (with Io)
$8.5 \times 10^{-6}$, against the $1.1 \times 10^{-5}$ measured (Lainey et al.
2009), and Saturn (with Enceladus) $2.2 \times 10^{-4}$, against the
$(2.3 \pm 0.7) \times 10^{-4}$ measured (Lainey et al. 2012): Saturn's about
20-fold (21-fold measured: 2.3e-4 over 1.1e-5) stronger dissipation comes out of
its moon's closer orbit and smaller mass, with no value of its own. Under it
Enceladus and Dione dissipate 27.6 GW, all of it in Enceladus, inside the 18 to
54 GW that Park et al. (2024, as quoted by Miles et al. 2025) and Miles et al.
(2025) bound its loss with; Jupiter's constant would give them 1.4 GW. Measured
on the asked moon in the chain tests, one seed: an asked Enceladus gets 27.56 GW
(13.63 GW while the host also torqued the outer moon, before system engine 90).
The Io–Europa pair gives Io $1.88 \times 10^{13}$ W ($1.83 \times 10^{13}$ W
before), under its own tide (22.4 TW on the asked moon in the chain tests, one
seed, before system engine 135), which stands. The Europa–Ganymede pair gives
Europa 0.32 TW (0.27 TW before), under its own tide's 0.46 TW as measured there
before system engine 135 (0.77 TW before system engine 113). Asked alone in a
drawn system, it keeps its own tide on seeds 1 to 8 too: seed 1's, its giant's
innermost moon, gets 0.60 TW from its pair against 0.90 TW of its own (0.80 TW
before system engine 135, 1.33 TW before 113), where before system engine 110 it
locked its host at $2.4 \times 10^{-4}$ and took 12.9 TW.

### The ice shell and the ocean beneath

Ported from the earlier crate's model
(`legacy-final:crates/mapgen/src/planet/ice_shell.rs`),
issue #537: the laws are in `crates/science/src/ice.rs` and the solver in
`crates/system/src/planet/ice_shell.rs`. The shell is computed from the
settled climate only, and only when the body's water is a layer (not kept
in the mantle, not steam) and its surface is below 0 °C with no liquid
water on it. Any other body has no shell, nor has one whose surface is
warmer than the melting point of its ammonia water (a known departure of
the climate, [planet atmospheres](planet-atmospheres.md#climate-and-surface-liquid)).
What is not ported yet is named where it comes: the geysers' fallout,
ring and jets (#609, #610). The figures below
are the earlier model's, except where the rewrite's are said (see "In the
rewrite" at the end of this section).

A body with a water layer whose surface is frozen (no liquid water on it,
a mean surface temperature under 0 °C) carries its internal heat out
through an ice shell. The conductivity of ice rises as it gets colder,
$k = 651/T$ W m⁻¹ K⁻¹ (Petrenko & Whitworth 1999; Klinger 1980 gives
$567/T$), so Fourier's law integrates to a shell of plane thickness
$d_0$, which the sphere thins to $d$ (its base is smaller than its
surface; a derivation from Fourier's law in a sphere):

$$
d_0 = \frac{651\,\ln(T_b / T_s)}{q}, \qquad d = \frac{R\,d_0}{R + d_0}
$$

with $T_s$ the surface temperature, $q$ the internal heat flux (radiogenic,
tidal and secular), $R$ the radius and $T_b$ the melting point at the base
(Hussmann, Sohl & Spohn 2006). Ice melts colder under pressure: the base
follows the IAPWS melting curve of ice Ih (Wagner et al. 2011),

$$
\frac{p}{p_t} = 1 + \sum_{i=1}^{3} a_i \left(1 - \theta^{b_i}\right),
\qquad \theta = \frac{T}{273.16\ \mathrm{K}}
$$

with $p_t$ = 611.657 Pa, $a_i$ = 1 195 393.37, 80 818.3159, 3338.2686 and
$b_i$ = 3, 25.75, 103.75, from 273.16 K at no pressure through about
263 K at 100 MPa to 251.165 K at the ice Ih–III–liquid triple point
(208.566 MPa); deeper, the curve of ice III,
$p/p_t = 1 - 0.299948\,(1 - \theta^{60})$ from that point, rises to
256.164 K at 350.1 MPa. The pressure at the base is the weight of the
shell's ice. A deeper base is colder, which thins the shell: Ganymede's
base, near 200 MPa, melts some 20 K below 273 K. Below the shell the
water stays liquid: an ocean, down to the floor of the water layer or
to the depth where the hydrostatic pressure reaches 350.1 MPa,
whichever comes first. That
pressure is the ice III, ice V and liquid triple point of the IAPWS
melting curves (Wagner et al. 2011): deeper, water near its melting point
freezes into ice V. The pressure integrates $\rho\,g(r)$ from the surface,
with ice Ih at 917 kg/m³ in the shell (Feistel & Wagner 2006) and water at
1000 kg/m³ below it (IAPWS-95 near 0 °C), and $g(r) = G M(<r) / r^2$
from the model's layers. When the shell would be thicker than the water
layer, the whole layer is ice; when its base already lies beyond
350.1 MPa, the water below it is high-pressure ice. Either way there is
no ocean.

The shell and its ocean sit on the water layer only: under a partly
differentiated moon's, the mixed rock-and-ice layer is the floor.

**Thinner at the poles.** The shell is in equilibrium with all the heat
that leaves through it, from below and from the tides alike. The
radiogenic and secular heat is spread evenly; the tidal heat follows the
pattern of where it is made, solved latitude by latitude for the flux
$q_\mathrm{even} + q_\mathrm{tidal}\,w$, the shell's thickness being
the mean over the surface and its polar thickness the shell at the pole.

- **In the shell.** The eccentricity tide of a thin shell over an ocean
  dissipates, in the membrane limit, as $\Psi_A + \tfrac{9}{2}\Psi_C$
  (Beuthe 2013), averaged over longitude:

  $$w(\mu) = 1 + \frac{-\tfrac{7}{2}\,a_{20} P_2(\mu) + \tfrac{7}{4}\,a_{40} P_4(\mu)}{\tfrac{11}{2}\,a_{00}}$$

  with $\mu$ the cosine of the colatitude and $a_{00} = 21/5$,
  $a_{20} = -33/7$, $a_{40} = 387/140$ (Beuthe 2013, table 1): 1.92
  times the mean at the poles, 0.72 times at the equator, in 32 bands of
  equal area.
- **In an unconsolidated core.** A small moon's rock core stays a porous
  pile of fragments, which water flows through and its tides heat
  (Roberts 2015; Choblet et al. 2017): Beuthe (2019) finds that
  Enceladus's shell, with standard ice rheology, dissipates too little,
  and its core the rest. Choblet et al. find the heated water rising in
  plumes chiefly at the poles, thinning the ice above. A body whose
  centre is under 300 MPa keeps such a core (a calibration: an asked
  Enceladus's centre is at 33
to 38 MPa in the model, Callisto's and Titan's at 3.7 to 4.8 GPa). Its plumes carry
  14 % of the tidal heat into polar caps 16° in radius, about the size
  of Enceladus's tiger-stripe region (four fractures 130 km long and
  35 km apart, Porco et al. 2006), the rest reaching the shell evenly.
  Both numbers are calibrated on Enceladus: the share so that its polar
  shell is a quarter of its mean or less, as Čadek et al. (2016) find
  under 5 km at the south pole over a mean of 18 to 22 km.

A body heated by its rock alone keeps an even shell; a body without an
ocean too.

**Ammonia.** Ammonia dissolved in the ocean lowers the temperature at
which it freezes, along the liquidus of the water–ammonia phase diagram
at low pressure, a fit in the ammonia mass fraction $X$ of the liquid
that the earlier model attributes to Leliwa-Kopystyński et al. 2002 (a
calibration, see "Calibrations of the ice shell"):

$$
T_\mathrm{liq} = 273 - 53.07\,X - 1651.4\,X^2 + 11842\,X^3 - 46269\,X^4 + 56695\,X^5
$$

from 273 K for pure water through about 259 K at 10 % to about 176.6 K
at the eutectic, 32.6 % of ammonia ("a minimum at 176.2 K for 32.6%
NH3", Leliwa-Kopystyński et al. 2002 as Tjoa et al. 2020 print it),
below which no liquid is left. The ice carries the ammonia of the body's drawn volatiles:
0.7 % of its mass (`ICE_NH3`) times $10^s$, $s$ the body's ammonia
scatter in dex; no disk strips it. Ice excludes the
ammonia as it freezes, so all the water layer's ammonia is in the ocean
left (Grasset & Sotin 1996): a thicker shell leaves a smaller, richer
ocean, whose colder liquidus thins the shell. The ammonia lowers the
melting point under pressure by as much as at none,
$T_b = T_\mathrm{melt}(p) - (273 - T_\mathrm{liq}(X))$ (adding the two
lowerings is an approximation, no source). The shell and the ocean are
solved together, by bisection on the shell's thickness. A body whose
shell would fill its water layer without ammonia keeps a thin, cold
ocean with it.

**Convection.** A thick shell convects under a stagnant lid. The ice
creeps by diffusion, a Newtonian viscosity (Goldsby & Kohlstedt 2001,
eq. 4, as Shibley & Goodman 2023 write it in their eq. 3, with stress and
strain rate as scalar invariants, $\sigma = \eta\,\dot\varepsilon$):

$$
\eta = \frac{R\,T\,d^2}{42\,V_m\,D_0\,e^{-Q/RT}}
$$

with $D_0$ = 9.1 × 10⁻⁴ m²/s, $Q$ = 59.4 kJ/mol, $V_m$ = 1.97 × 10⁻⁵
m³/mol and a grain size $d$ of 30 mm, the low end of the 30 to 80 mm
that dynamic recrystallisation brings a convecting shell's grains to
(Barr & McKinnon 2007, abstract): about 6 × 10¹⁷ Pa s at 273 K. Impurities may
keep the grains at 1 to 5 mm (the same abstract), and Barr & Pappalardo
2005 find that no ice I shell of the Galilean moons convects with grains
over 2 cm. Bland, Showman &
Tobie 2008 (table 3) agree: their $A$ = 1.2 × 10⁻¹⁰, times the
$3^{(n+1)/2} = 3$ they apply, is $42\,V_m D_v / R T$ at 250 K. The
earlier model took 84, the viscosity as $\sigma / 2\dot\varepsilon$,
half the rewrite's (a departure from it, #537). The
shell convects when its Rayleigh number with the viscosity at its base
reaches the stagnant-lid onset (Solomatov 1995, as Hammond, Barr &
Parmentier 2016 print it):

$$
Ra = \frac{\rho\,g\,\alpha\,\Delta T\,D^3}{\kappa\,\eta(T_b)} \ge 20.9\,\theta^4,
\qquad \theta = \frac{Q\,\Delta T}{R\,T_b^2}
$$

with $\alpha$ = 1.6 × 10⁻⁴ K⁻¹ and $\kappa = k / \rho c_p$, $c_p$ =
2097 J kg⁻¹ K⁻¹ (Feistel & Wagner 2006). It then carries up into its lid
a flux that does not depend on its thickness (Solomatov & Moresi 2000,
whose Newtonian coefficient 0.53, with exponents 1/3 and 4/3, Bland,
Showman & Tobie 2008 print in their table 3):

$$
q_c = 0.53\,k\left(\frac{R\,T_b^2}{Q}\right)^{4/3}\left(\frac{\rho\,g\,\alpha}{\kappa\,\eta(T_b)}\right)^{1/3}
$$

taken at the base's temperature, which overestimates it a little. If
$q_c$ is more than the internal heat supplies, the ocean freezes: down to
where its concentrated ammonia lowers the liquidus enough for $q_c$ to
match the supply, or entirely when there is no ammonia (or not enough),
the shell then reaching the ocean's floor. The lid conducts the heat down
to $T_b - 2\,R T_b^2 / Q$ ("estimates typically give" 2, Foley &
Bercovici 2014 after Solomatov & Moresi 2000). A convecting shell is
not thinned at the poles. With 30 mm grains and its base colder under
pressure, no asked moon's shell convects. Nor does any with 1 or 3 mm
grains (about 7 × 10¹⁴ and 6 × 10¹⁵ Pa s at 273 K): measured at system
engine 86, one seed, the five asked icy moons keep the same shells
(#535). The thick shells of Ganymede, Callisto and Titan end over thin
oceans whose concentrated ammonia keeps their bases at 193 to 210 K,
where the ice is too stiff to convect at any of these grains, and the
thin ones of Europa and Enceladus stay under their onset (some 35 and
90 km at 1 mm). Only at 0.3 mm do Europa's and Enceladus's shells
convect, Enceladus's only flagged so, at its conductive thickness and
without its vents (#1400, measured at system engine 86 on a 40.7 km
shell). A Ganymede of 3 mW/m² without ammonia, a unit
test, convects with 1 mm grains and freezes its ocean.

**Geysers.** Where the shell is thin enough, fractures crack it through
and the ocean vents, as the "tiger stripes" of Enceladus's south pole
(Porco et al. 2006). A body vents when its shell lies over an ocean, does
not convect, is thinned at the poles by the tides (any tidal heat: both
patterns above put more than the mean at the poles, so a body heated by
its rock alone never vents) and its overburden at the pole,
$\rho\,g\,h$ with the ice's 917 kg/m³ and the surface gravity, is at
most 2.6 MPa. Rudolph & Manga (2009) find that cracks opened by 1 to
3 MPa of tension cross Europa's shell only under about 2.5 km and
Enceladus's under about 25 km: 3.0 and 2.6 MPa of overburden, of which
the lower is taken (a calibration on those two limits). The vents fill
the cap round each pole where the shell of its colatitude still cracks,
searched by 0.1° up to 30°, a definition that bounds the cap of a body
whose shell cracks everywhere (the fractures' gnomonic layout stretches
them 1.15 times at its edge). The shell publishes that cap's radius,
`vent_cap`, or none. The plume's fallout on the albedo, the ring
it feeds (#609) and the jets in the viewer (#610) are not ported.

**In the rewrite.** The shell publishes its mean and polar thickness, its
lid, its ocean, whether it convects, its base temperature and its vent
cap (`Surface.ice_shell`), and the published water layers are cut at its
base and at the ocean's floor: ice Ih from the surface, ice III below the
pressure of the ice Ih, ice III and liquid triple point (208.566 MPa),
then the liquid ocean. The masses follow the volumes, they are not
integrated again with liquid water's density, so the profile is not
self-consistent (a departure, #534). Below the ocean's floor the
equation of state's shells stay, a liquid one relabelled the ice of
the melting curve, split at the ice V, ice VI and liquid triple point
(632.4 MPa: ice V above, ice VI below; since system engine 96, #1377);
the root cause, an isotherm under a frozen surface, is left to #772. A
shell that fills its water layer publishes no ocean and no liquid layer.
Measured on the asked moons at system engine 82, one seed: Europa
22.2 km of shell over 137 km of ocean, Titan 246 km, Ganymede 236 km,
Callisto 281 km, and Enceladus
freezes through (83 km of ice, no ocean, its base at the eutectic's
176.6 K). No asked moon's shell convects, so the viscosity factor of 42
rather than 84 leaves these thicknesses as they were. Since system
engine 86 the resonance equilibrium heats Enceladus (#1371), and since
engine 90 (#536) the host torques the inner moon only: measured on the
asked moon in the chain tests, one seed, its 27.6 GW give it a shell of
22.2 km, 4.8 km at the poles, over 60.4 km of ocean, venting over a cap
of 16° (13.63 GW gave 40.7 km, 9.5 km and 41.8 km of ocean). The
chain tests' Europa, one seed, had 18.6 km of shell over 141 km of
ocean once the chondritic rock (#1354, system engine 104) had raised
its radiogenic heat from 90 to 237 GW, and has 26.2 km over 133 km since
system engine 113 (#1494). Its tide, 0.46 TW (0.77 TW before), is 28 % under
the 0.64 TW that the law gives with Europa's own radius and orbit, as that
seed then drew a dense body, 1462 km in radius (before system engine 135, which
fixed its iron).
Since system engine 94 (#534) the asked Titan's
core is the iron-free hydrated one of study 89: drawn in its system over eight
seeds, with its N₂, NH₃ and CH₄ factors pinned, its shell is 64.6 to 143.6 km
thick over 126.9 to 199.5 km of ocean (main: 85.6 to 249.0 km over 0 to 164 km,
two seeds frozen through), under #534's bound of 230 km.

With the chondritic rock of giants' moons (#1354, system engine 104; one
asked moon per system, seeds 1 to 8), the shells thin as the heat rises.
Callisto has 125 to 140 km of ice over 134 to 160 km of ocean (149 to
264 km of ice before), against 135 to 150 km over 120 to 180 km in
Kuskov & Kronrod 2006 (entry 184). Ganymede has 78 to 114 km over 134 to
159 km, thinner than the about 150 km of ice of Saur et al. 2015 (entry
188); Titan 64 to 108 km over 160 to 200 km; Triton 241 to 295 km over
55 to 123 km, an ocean on every seed where five of the eight had none.
Enceladus, heated by its tides, barely changes. An asked Europa lies
inside its host's ice line, where its water stayed in its mantle, with no
shell; since system engine 108 (#1462) it is a layer there too: 7.7 to
17.6 km of ice over 103 to 181 km of ocean, on a radiogenic flux of
8.0 mW/m² (10.0 while the water counted as rock).

Since system engine 113 (#1494) every icy tide is 40 % weaker. On the same
seeds, Europa has 12.0 to 25.4 km of ice (median 20.3, 13.6 before) over 96
to 175 km of ocean; Titan 80.3 to 109.6 km over 158 to 185 km (66.8 to 107.2
over 160 to 197 before); Ganymede 80.0 to 115.8 km over 133 to 159 km;
Callisto 126.3 to 140.3 km over 133 to 159 km. Enceladus, heated by its pair,
and Triton do not move. Of 162 drawn icy moons (32 free systems, 24 asked
giants), 46 shells move by more than 10 %, 4 moons lose their ocean, 2 their
geysers, and 2 go from an ice lid to a liquid cycle (before system engine
122 damped the drawn moons' tides, #1520).

Since system engine 125 (#1565) the ice of the moons that lost their methane
stays dark under its fallout ([Ice under an old
fallout](planet-atmospheres.md)), and a warmer surface makes a thinner shell.
On the same eight seeds, Callisto, at 114 to 118 K instead of 97 to 101, has
107 to 118 km of ice (126 to 140 before) over 153 to 179 km of ocean (133 to
159). Its ocean stays in the 120 to 180 km of Kuskov & Kronrod 2006, but its
ice is now 12 to 29 % thinner than their 135 to 150 km: the former thickness
was closer, under a ground three times too bright. Ganymede has 70 to 100 km
of ice (80 to 116 before) over 145 to 170 km of ocean, further from the about
150 km of Saur et al. 2015; one of the eight does not move. Nor do Titan,
Europa and Triton.

Since system engine 128 (#658) the giants' moons lose their air as bodies
without a magnetic field ([The rewrite's giant moons, without their
shield](planet-atmospheres.md)), and most of the Callistos are bright and cold
again. On the same eight seeds Callisto has 115 to 140 km of ice over 133 to
165 km of ocean, and Ganymede 76 to 111 km over 132 to 159 km. Titan, Europa
and Triton do not move.

Since system engine 130 (#560) the ice of an airless moon has the albedo of its
age ([Icy albedo from surface age](planet-atmospheres.md)). On the same eight
seeds, seven Callistos warm to 118 to 121 K, and Callisto has 103 to 116 km of
ice over 156 to 182 km of ocean: again thinner than the 135 to 150 km of
Kuskov & Kronrod 2006, under a ground as dark as observed. Two Ganymedes thin by
10 to 12 km. Enceladus, brighter and 10 K colder, thickens from 18 to 25 km to
20 to 28 km, 4.3 to 6.2 km at the poles (3.9 to 5.6 before), still a quarter of
its mean or less. Europa's shells move by 0.7 km at most.

Since system engine 132 (#559) the giant's plasma takes the air of these moons
([Plasma loss of a giant's moon](planet-atmospheres.md)). On the same eight
seeds, six Ganymedes cool and thicken by 3 to 6 km: Ganymede has 80 to 108 km of
ice over 135 to 154 km of ocean. One Callisto thins by 4 km; Callisto has 103 to
115 km over 156 to 182 km. Titan, Europa, Enceladus and Triton do not move.

Since system engine 134 (#1407) Callisto and Enceladus have a hydrated core
("Hydrated moons", above), so more rock and less water. On the same eight seeds
Callisto, heated by more rock, has 84 to 92 km of ice over 189 to 201 km of
ocean, where Cascioli et al. 2026 find 10 to 120 km over about 300 km. Enceladus
has 22 to 29 km of ice, 4.8 to 6.6 km at the poles, over 22 to 29 km of ocean (43
to 64 before): Park et al. 2024 find 27 to 33 km over 21 to 26 km. Ganymede does
not move.

Since system engine 135 (#1657) the moons that keep an iron core all have
Ganymede's share of iron. On the same eight seeds Europa has 11.9 to 24.7 km of
ice over 93 to 162 km of ocean, and Ganymede 86 to 109 km over 144 to 160 km,
nearer the about 150 km of ice of Saur et al. 2015. Triton has 261 to 309 km of
ice over 44 to 82 km.

**Europa against Juno.** Juno's microwave radiometer finds a conductive shell of
29 ± 10 km, for pure ice and over the region it saw, and 15 to 35 mW/m² through
it (Levin et al. 2025). The sources disagree. Equilibrium models find 23 to 47
km in all (Howell 2021) and around 30 km at around 20 mW/m² (Hussmann et al.
2002). Ringed basins ask for more than 20 km in all, but under a conductive lid
of 6 to 8 km over convecting ice (Wakita et al. 2024), and the crater shapes fit
a conductive shell of 8 km (Silber & Johnson 2017) or warm ice at 7 to 8 km
(Schenk 2002).

The icy $k_2/Q$ is a calibration, set on Europa alone and on Juno's side
(Wiki study 102, #1494). With Europa's own radius and orbit ($e$ = 0.009,
JPL) and 7.9 mW/m² from its rock, the model gives:

| $k_2/Q$ | Tide | Whole flux | Shell | Surface age |
| --- | --- | --- | --- | --- |
| $2.5 \times 10^{-3}$ (before) | 1.06 TW | 43 mW/m² | 16 km | 11 to 13 Ma |
| $1.5 \times 10^{-3}$ (the model) | 0.64 TW | 29 mW/m² | 23 km | 53 to 63 Ma |
| $1.0 \times 10^{-3}$ | 0.42 TW | 22 mW/m² | 30 km | 156 to 185 Ma |
| Published | | 15 to 35 mW/m² | 29 ± 10 km | 40 to 90 Ma |

Juno's 39 to 19 km take 0.6 to $2.0 \times 10^{-3}$. The age is a consistency
check, not a second measurement: the ice lid's law was itself fitted on
Europa ([impact craters](impact-craters.md)). The crater studies' 6 to 8 km of
cold ice ask for more heat, and the calibration moves away from them. The
asked Europas have 11.9 to 24.7 km of conductive ice under 21 to 53 mW/m² of
tide and 7 to 8 mW/m² from the rock; the spread is mostly their orbits',
drawn in radii of the host, and their eccentricities'.

**In words.** The more heat comes up from inside, the thinner the ice and
the deeper the ocean; a colder surface thickens the ice, but only through
the logarithm. Where the tides make the heat, the poles get more of it
and thinner ice. Ammonia keeps a thin ocean under a shell that would
otherwise freeze through; a shell thick enough to convect sheds its heat
faster than it comes and freezes its ocean, unless ammonia stops it.

**Orders of magnitude** (asked moons, seeds 1 to 40, under the surface
temperatures their icy albedos give, legacy's `albedo::icy_unit_albedo`,
ported with other constants, #560, and the earlier crate's rock, before #1354: the
current shells are above). Europa (8 % water, its tides from its
resonances) gets a shell of 12 to 34 km, 6 to 19 km at the poles, over
an ocean of 80 to 158 km. Enceladus, under legacy's law (11 to 17 GW
from its resonance with Dione), under a surface at 60 to 64 K, gets 44.6
to 53.8 km of ice, 10.5 to 13.3 km at the poles, over 3 to 20 km of
ocean. Ganymede, heated mostly by its rock, gets 131 to 189 km of ice
and 75 to 126 km of ocean above ice V; Titan, with its ammonia, 125 to
177 km over 63 to 120 km; Callisto, whose water layer above its mixed
rock and ice is thin, and whose dark surface is at 111 to 119 K, gets
155 to 240 km of ice over 0 to 99 km of ocean. The Solar System's moon
archetypes pin uranium and thorium at 0 dex, not the ±0.5 dex drawn
across stellar systems: for a moon of a giant that is the chondritic
rock's own value (U 13 ng/g, Th 43 ng/g, K 870 µg/g, "The heat inside",
issue 1354), and Earth's for `earth-like`.

**Geysers.** The system crate decides whether a body vents and over
what cap (`IceShell::vent_cap`); the world engine lays the fractures
out and cuts them (world engine 26, #537; the albedo shift, the detail
tiles and the epochs of the paragraphs below are not ported). A shell
over an ocean cracks through where it is thin enough: Rudolph & Manga
(2009) model cracks opened by 1 to 3 MPa of tension against the weight
of the ice that closes them, and find that they cross Europa's shell only
when it is under about 2.5 km, and Enceladus's under about 25 km. The
weight at the base of both limits,
$\rho\,g\,h$, is about the same, 3.0 and 2.6 MPa: a body vents when the
shell at a pole is under 2.6 MPa of ice (a calibration on the lower of
the two). The tension itself, from the ocean pressurised as it freezes
(Manga & Wang 2007) or from the tides, is not computed. The body must
also have an ocean, a shell that does not convect, and tides that make
at least half of its heat and thin the shell at the poles. The tides
thin both poles alike; Enceladus vents from its south pole alone, so the
body's seed picks one. Its fractures fill the cap round that pole where
the shell still passes, up to 30° from it, as Enceladus's four "tiger
stripes", about 130 km long and 35 km apart (Porco et al. 2006), and
the body's seed lays them out so that no two moons vent alike: a mean
spacing drawn once per body from 25 to 45 km (35 km on average), each
gap within 20 % of it and in that range, across a common strike, each
fracture turned by up to 15° off it, 60 to 100 % of its edge-to-edge
chord long and shifted along it by up to 15 % of the chord, and on a
third of the bodies a short branch, a third to a half of its parent's
length, splaying off at 20 to 40° near one end. A layout whose drawn
lines (with their meanders) come within 10 km of each other is drawn
again with less turn, so the fractures never cross; at most 12 are
stored, spaced wider to fill a larger cap. They
are stored on the model (`PlanetModel.geysers`: the pole, and each
fracture's centre, strike and length) so that the surface map and the
viewer draw them at the same place, and the innermost moon with geysers
close to its giant feeds its plume ring (see
[ring-extent.md](ring-extent.md)).

The surface map cuts each fracture into the ice (`stripes.rs`): a
trough about 500 m deep and 2 km wide between two ridges about 100 m
high, as the tiger stripes' profile (Porco et al. 2006), tapering to
nothing over the last tenth of its length at each end and darker than
the plains (an albedo shift of −0.25, a look constant: the stripes read
darker than the plains in Cassini's clear-filter images). Narrower than
1.5 pixels of the base map, the trough is drawn that wide and
shallower, keeping the area of its cross-section, so that the map
keeps it. The fractures resurface the cap round their pole, twice as
far from it as their farthest end and at most 40° (Enceladus's young
south polar terrain, bounded near 55° S, reaches about 35° from its
pole): no crater centred there is kept, on the base map, the detail
tiles and at every epoch.

Over seeds 1 to 20, every asked Enceladus vents (a polar shell of 7 to
10 km, at most 1 MPa of ice under its 0.11 m/s², over a cap of 16°:
three to six fractures, four or five on most seeds). When that was
measured, Europa's polar shell, 6 to 16 km under 1.3 m/s², never
cracked through, nor did Ganymede's, Titan's or Callisto's. Nor does an
asked Europa's inside its host's ice line (#1462): asked alone, seeds 1
to 8, it gets 0.7 to 1.6 TW and keeps 6.2 to 14.0 km of ice at its poles
(system engine 135). Across 300
drawn systems, measured before system engine 113 (which stills 2 of the 25
venting moons among 162 drawn icy ones), 11 % of the icy moons and 3 % of
the icy planets vent;
the moons among them are close-in, most of them in a 2:1 chain (some
vented on their own tide, which system engine 122 damps, #1520).

**Cryovolcanism.** The regime is the rock's, read off the heat flux
alone: a moon whose tides push out more than Io's 1 W/m² is a heat pipe
whether or not ice and water lie over its rock. But silicate magma,
2,700 to 3,000 kg/m³, is about three times as dense as ice and cannot
rise through a water layer and its shell; what erupts on an icy body is
water, brine or an ammonia–water melt from the ocean or from melt in the
shell, which freezes at the surface (Kargel 1995; Fagents 2003). Liquid
water is denser than the ice it crosses, so it does not build cones as
lava does: it floods the lows into smooth plains, as the smooth lanes of
Ganymede's bright terrain, troughs flooded by water-ice lavas (Schenk et
al. 2001), Europa's smooth plains (Fagents 2003) and Triton's walled
plains (Croft et al. 1995); fresh flows and vents stand out where it
erupts most, as Enceladus's south polar terrain, the youngest and
brightest ground of the moon (Porco et al. 2006; its Bond albedo is
0.81, Howett et al. 2010). So a body whose crust is an ice shell (an ice
world's share of water, no liquid water at its surface, and a shell the
model derives) has no lava, ash or magma sea on its map in any regime:
its volcanic zones are fresh ice. Where the zone is strongest it draws
`FreshIceFlow`, the brightest ground of the palette; in the lows around
it `CryovolcanicPlain`, smooth and a little greyer; its highland keeps
its ridges. A heat-pipe one does not take the `volcanic` look: its
volcanic zones spread over its lowlands as an Io's do and its flows
cover the cores of its provinces, about 15 % of the surface, the plains
most of the rest, under an Io's young surface. The tides stated in issue #550
(a Titan-sized moon of 55 % ices, 5.0e14 W, 5.6 W/m²) give such a
body: before, its map was the `volcanic` look throughout (magma seas,
scorched waste, lava); now, at 256 × 128, about 15 % flows, 71 % plains
and none of the silicate biomes. A frozen sea over a rocky crust (a
snowball Earth) is no ice shell crust: its volcanoes stand on rock and
stay lava.

### Classes

The class is read off the result, in this order; the first rule that holds
wins. The table gives the rules the rewrite ports in planet PR 2d-4, as
[study 27](https://github.com/cyboooooorg/map-generator/wiki/27-life-and-class-audit)
checked them and the user decided on 2026-11-24, with the giant and
small-planet rules only; the surface classes are in
[the atmospheres page](planet-atmospheres.md#the-chain-and-the-surface-classes).
The thresholds are in `science::classes` (`HOT_GIANT_MAX_PERIOD`,
`SUPER_EARTH_MIN_RADIUS`) and `system::planet::classify` (the ice
crust's `ICY_MIN_WATER` and `ICE_CRUST_MIN_LAYER`, `DENSE_AIR_BAR`; the
tides read `ICY_MIN_WATER` too); the families
draw their hot Jupiters within the same `HOT_GIANT_MAX_PERIOD`.

| Class | Rule | Source of the threshold |
| --- | --- | --- |
| Giant: gas giant | a `Body::Giant`: drawn at 30 $M_\oplus$ or more, with an envelope (it stays one when the escape brings it lower, study 62) | the lower mass of a giant in CLS IV, Rosenthal et al. 2023 (`GAS_GIANT_MIN_MASS`, Wiki study 64) |
| Giant: hot Jupiter | a gas giant with a period of 10 days or less | Wright et al. 2012, § 3: "P < 10 d" |
| Giant: ice giant | a `Body::MiniNeptune` drawn at 10 $M_\oplus$ or more (the trial's mass, see below) | Lopez & Fortney 2014 p. 8 (`MINI_NEPTUNE_MAX_MASS`) |
| Giant: hot Neptune | an ice giant with a period of 10 days or less (the sparse "Neptune desert") | Wright et al. 2012; Mazeh, Holczer & Faigler 2016 put the desert "below ~5–10 d" |
| Mini-Neptune | a `Body::MiniNeptune` under 10 $M_\oplus$: it kept at least 0.1 % of its mass in gas | `MIN_ENVELOPE`, a calibration of the escape |
| Ice world | an ice crust: at least 5 % water and ices, surface water of at least 3 km of global equivalent layer, no liquid water at the surface and a surface under 273.15 K | `ICY_MIN_WATER`, a calibration shared with the tides; `ICE_CRUST_MIN_LAYER`, a calibration (#1006, below) |
| Super-Earth | 1.25 $R_\oplus$ or more | Borucki et al. 2011: "Earth-size (Rp < 1.25 R⊕)" |
| Rocky | the rest | |

Legacy's rules, and why the rewrite departs from them:

- **The giants.** Legacy took a giant from 10 $M_\oplus$ and 5 % of gas,
  and a gas giant from 50 % of gas. Its 10 $M_\oplus$ cited Pollack et
  al. 1996, whose abstract gives no critical core mass; Lopez & Fortney
  2014 (p. 8) give the "fundamental change ... around ~10 M⊕", which the
  rewrite already reads as the edge of the mini-Neptunes' envelope draw.
  No source gives a share of hydrogen and helium that parts gas giants
  from ice giants: Helled et al. 2020 only say that the ice giants'
  compositions "are not dominated by" it. The rewrite parts them at 30
  $M_\oplus$ (Wiki study 64), and its envelope draw gives a 30
  $M_\oplus$ giant about 54 % of gas at the fit's centre: legacy's 50 %
  line would have made some of those ice giants. The class reads the
  body kinds the chain already decides, so no second constant holds
  either line, and the 5 % and 50 % lines are gone.
- **Which mass the 10 $M_\oplus$ line reads.** The trial's mass, the
  one the envelope draw read to choose its regime: the line splits the
  draw's regimes (Lammer's grid and the mini-Neptunes below, the ice
  giants' 9 to 20 % above), so a planet drawn an ice giant's envelope is
  classed an ice giant. The bulk would not do: when a hot core's water
  is beyond the laws, the bulk is the condensed planet without that
  water, and a 13.5 $M_\oplus$ water-rich hot Neptune would read
  6.7 $M_\oplus$ and become a mini-Neptune. The mass kept after escape
  would not either: the escape thins the envelope the draw gave, it does
  not redraw its regime.
- **The hot giants.** Wright et al. 2012 define a hot Jupiter by its
  period under 10 days and a mass over 0.1 $M_J$ (about 32 $M_\oplus$),
  "not ... presumed 'ice giants' with M < 0.1MJup". The rewrite keeps
  its one 30 $M_\oplus$ line: a 30 to 32 $M_\oplus$ giant within 10 days
  is a hot Jupiter for the model, a hot Neptune for Wright.
- **The mini-Neptune.** Legacy also asked for 1.6 $R_\oplus$. Rogers
  2015 is a statement on a population, the Kepler planets within 50 days
  that have measured masses; the 1.6 $R_\oplus$ is the 95 % upper bound
  of its transition (median 1.48). Fulton et al. 2017 find the gap
  between 1.5 and 2.0 $R_\oplus$, and Lopez & Fortney 2014 suggest
  1.75 $R_\oplus$. The model knows the envelope itself, and a body that
  keeps at least 0.1 % of its mass in gas has no surface: legacy's rule
  gave a rocky class to a body with no ground. The radius rule is
  dropped.
- **The ice world.** No source sets a share of water that makes an ice
  world: Europa holds 6 to 9 % of ice and water by mass (Kuskov &
  Kronrod 2005, as a 2025 review quotes them), and the definitions found
  are by volume of the crust. The 5 % is the calibration the rewrite
  already has for the tides, which legacy said is the same share; the
  class reads that one.
- **The super-Earth.** Borucki et al. 2011 say what legacy cites.

**Calibration of the ice crust's surface water (#1006).**
`ICE_CRUST_MIN_LAYER`, 3 km, is the least surface water, as a global
equivalent layer (GEL), that makes an icy body's crust ice. The ice world
class and the terrain's ice lid (`Renewal::IceLid`) read the same test,
`system::planet::classify::ice_crust`: at least 5 % water and ices
(`ICY_MIN_WATER`), that layer, no liquid water at the surface and a
surface under water's melting point, so that a steam world's hot column
or a warm body's vapour is no crust (the class reads the last two
since #1015, engine 35, the ice lid since #1006). The GEL is the
inventory spread as liquid water over the body's bulk radius,
`m / (ρ 4π R²)` (`science::habitable::global_equivalent_layer`,
ρ = 1000 kg/m³, IAPWS R6-95(2018) Table 8: 999.887 kg/m³ for saturated
liquid at 275 K): the same water is a thicker layer on a smaller body.
The melting point is 273.15 K (`science::constants::ZERO_CELSIUS`,
within 3 mK of IAPWS R10-06's 273.152519 K at one atmosphere).

- **What it was fitted against.** Three results, none of which gives the
  threshold itself:
  - an ice crust shapes the craters about twice as wide as it is deep:
    Europa's conductive shell of about 8 km fits its depth-diameter
    trend and gives craters of 17 km (Silber & Johnson 2017), and
    Schenk (2002) ties its shape transitions at about 4 and 8 km to warm
    ice at 7 to 8 km;
  - a shell thinner than 3 to 4 km lets the impact melt reach the ocean
    and keeps no central peaks (Turtle & Pierazzo 2001, read only as
    Silber & Johnson 2017 report it);
  - ice mixed into rock stops flowing as ice: Ceres keeps craters
    several km deep for over 1 Gyr, so its shallow crust holds at most
    30 to 40 % ice by volume (Bland et al. 2016), and particles stiffen
    ice from a tenth of the volume (Durham, Kirby & Stern 1992). A crust
    is ice only where ice dominates it, not where a thin layer of it
    soaks the regolith.
- **How.** By hand: an ice-dominated crust at least about half as deep
  as the craters meant to look icy are wide, at the low end of Turtle &
  Pierazzo's 3 to 4 km. 3 km is about 1.1 Earth oceans on an Earth-size
  body, 0.3 on a Mars-size one and 0.2 on a Ganymede-size one. No
  distribution was fitted.
- **What it replaces.** Legacy's `ICE_WORLD_MIN_OCEANS`, 0.01 Earth
  ocean (#452): a little over twice Mars's 0.004, its polar deposits and
  shallow ground ice of about 34 m of GEL (Carr & Head 2015, as study 22
  reads it in the abstract). That is 27 m of GEL on an Earth-size body
  and 0.16 km on a Ganymede-size one, 20 to 100 times under every figure
  above: a body with 5 % of water but under an ocean at its surface was
  an ice world, and got an ice lid, while its crust would crater as
  rock. Mars's own ground ice only shifts its simple-to-complex
  transition (Robbins & Hynek 2012), a rocky regime.
- **Searched and not found**
  ([58-ice-crust-threshold (Wiki)](https://github.com/cyboooooorg/map-generator/wiki/58-ice-crust-threshold)):
  a GEL, a surface
  water mass or a crust thickness at which a planet's crust switches
  from rocky to icy cratering; a planet classification that uses a
  surface-ice thickness (Léger et al. 2004 define ocean planets without
  a number; study 27 found the COSPAR draft's icy worlds defined by the
  crust's volume). Not read: the primary text of Turtle & Pierazzo
  2001 (paywalled); Schenk 2002 was read in its abstract.

## In the app

### What you see

Nothing yet. The system engine computes the interior and the heat of
every planet it draws and records them in the timeline's trace, but no
card shows the layers or the heat. The sections "Measuring it" and "From
the model to the map" below, and the envelope, giants and moons above,
describe the earlier crate (tag `legacy-final`), which the tracks of the
roadmap replace.

### How it computes them

`system::planet` draws a composition and builds the interior and the
heat of a trial from it (`draws`, `interior`, `heat`; the trace codes are
in `codes`). The draw takes the seed from its caller: the planet model
will pass the body's seed, so each body depends on no other, and the
class trial of the backward search the trial's seed.

- **Iron.** The core's share of the refractory mass is uniform from 0 to
  0.8 (see [the draws and their bounds](#the-draws-and-their-bounds):
  Elkins-Tanton & Seager 2008; Plotnykov & Valencia 2020). The earlier
  model's slope of 0.15 per dex of `[Fe/H]` is gone: the new draw has
  none.
- **Water inside the ice line.** Log-uniform from $10^{-5}$ to
  $10^{-2}$ of the mass, the bulk water (see [the draws and their
  bounds](#the-draws-and-their-bounds)); Earth's is 2700 ppm (Marty
  2012), the reference the surface share is calibrated on. A planet
  beyond the ice line, or one in ten that migrated in (Calibration, as
  the earlier model), is a water world and draws a uniform share between
  0.1 and 0.67 instead (Marboeuf et al. 2014; Zeng et al. 2019). The
  trace says why: a flag that the planet
  formed beyond the ice line (from its orbit and the ice line) and a
  migration flag, drawn or set by an asked archetype (`ocean-world`
  true, `super-earth` false), from which the water fraction derives. An
  asked moon's water share is its archetype's, and the flag follows it
  (true above 0, #1462; see [how many moons](how-many-moons.md)).
- **Radiogenic abundance.** Uniform in dex from -0.5 to +0.5 around the
  rock's own, Earth's or a giant's moons' (Nimmo et al. 2020, see [the
  draws and their bounds](#the-draws-and-their-bounds)), or Earth's own,
  set by an asked `earth-like` as an input.
- **Layers.** Core alloy $c (1 - w) M$ and mantle $(1 - c)(1 - w) M$,
  integrated at zero surface pressure (the system has no atmosphere
  before the climate of the second pull request). The drawn $w$ is the
  bulk water. A dry planet's stays in its mantle, which weighs
  $(1 - c)(1 - w) M + w M$: hydrated silicate, whose ocean comes from
  outgassing (Marty's 2700 ppm is the bulk Earth's water, not its
  oceans'). The planet model's water step (`system::planet::water`)
  keeps a share of it at the surface, its ocean,
  `science::habitable::SURFACE_WATER_SHARE` (0.085, Earth's ocean over
  Marty's bulk water, a calibration; #663 and [surface
  water](planet-atmospheres.md#surface-water)); the rest stays in the
  mantle. A water world's water is not shared out: its layer, or its
  water beyond the laws, is all at its surface. A water world adds a water layer
  $w M$ on the isotherm of its equilibrium temperature, which stands for
  the surface temperature until then: the isotherm from 273.31 to 355 K,
  the melting curve colder. From 355 K, past the water laws, its water
  is kept as an inventory without a layer, outside the structure, until
  the climate gives it a steam envelope (`interior::steam_interior`,
  after Turbet et al. 2020; #659); its surface gravity
  and mean density are those of the condensed planet under it. Its
  escape and the steam it loses read its whole mass, water included
  (`Body::whole_mass`).
- **Outputs.** Radius, surface gravity, mean density, the core, mantle
  and water masses, each shell's outer radius, mass, material and state,
  and the three heats. The structure node is the central pressure the
  integration finds, derived from the mass, the two fractions and the
  water temperature when a layer uses it; the radius and every shell
  derive from it, each shell also from its layer's mass. The heats scale
  with the recorded mantle mass.

**Orders of magnitude.** An Earth trial (1 $M_\oplus$ at 1 au, iron share
0.325, water 0.27 % in the mantle) comes out 6354 km, 0.27 % below the
mean radius 6371.0087 km, and gravity 9.874 m/s², 0.69 % above
9.80665. Its mantle weighs $4.04 \times 10^{24}$ kg, near Dye's
$4.03 \times 10^{24}$ kg silicate Earth.

### Measuring it

*Legacy only: `planet_census` is an example of the legacy crate
(`legacy-final`); the rewrite measures its archetypes with the tier-3
censuses instead.*

```bash
cargo run --release -p mapgen --example planet_census -- 500
```

draws 500 whole systems (seeds 1 to 500, nothing written) and prints the
base preset each world renders with (`planet::interim::base_of`; the
`body_type` is the class itself), the share of planets per
radius bin of Fulton et al. (2017), and the median age, iron share, water
and envelope per class
([planet_census.rs](https://github.com/cyboooooorg/map-generator/blob/legacy-final/crates/mapgen/examples/planet_census.rs)).

### From the model to the map

*Legacy only: this section describes `legacy-final`'s `planet::interim`;
the rewrite's world engine reads the timeline's forcings instead.*

A drawn planet's world is generated from its model, not from a type name
(`planet::interim`, a transitional layer that issue #424 replaces with
archetypes):

- `base_of` picks the built-in preset whose rules, palette and remap
  render the model, the first rule that holds: a giant class renders as
  `gas-giant`, `hot-jupiter` or `ice-giant` (a hot Neptune as a hot
  Jupiter, its methane gone; a mini-Neptune as an ice giant); a lava
  world or a heat-pipe regime as `volcanic`, unless its crust is an ice
  shell (see **Cryovolcanism** above: it takes the rules that follow, and
  its volcanic zones are drawn as fresh ice); a runaway
  greenhouse as `caustic`; a body whose envelope hides its surface as
  `frozen` for an ice world, `barren` otherwise; liquid hydrocarbons as
  `frozen`; liquid water
  as `terran`; no liquid, under 273 K and at least 5 % water, or at
  least 0.01 Earth oceans kept at the surface, as `frozen`; otherwise
  `barren`. The thresholds are the ones of the classes, so the look
  follows the class (Earth is `terran`, Venus `caustic`, Mars and
  Mercury `barren`, Titan `frozen`), except for a cold rock whose bulk is
  dry but whose surface keeps water: its sea level is calibrated on that
  water, which the barren look would draw as rock, so it renders
  `frozen`, a frozen sea in its basins (the 0.01 oceans: a little over
  twice Mars's 0.004, its polar deposits and ground ice of about 34 m of
  global layer, Carr & Head 2015, doi:10.1002/2014GL062464).
- A body that is no giant whose envelope hides its surface (the model
  derives none under it; about 0.3 % of drawn planets) keeps its
  class's preset at the model's radius and gravity, with no ocean, and
  its world aims at a bare surface's temperature, its equilibrium plus
  its internal heat (`calibrate_enveloped`). Part 3b of #423 derives the
  surface under the envelope.
- A giant, and a mini-Neptune rendered as one, takes the giant radius for
  its model's composition (iron, water and gas shares) and light: the
  interior's radius, at the model's mass, which its map and its moons
  take too, however light (issue #446). A giant world without a model
  takes the radius of a giant whose composition is not known.
- The gravity and the tectonic regime are the model's, and the radius is
  the interior's. The world is resolved at that gravity, so the star's
  tides, the moons it draws, the tilt they leave it and its tidal flats
  read the model's mass, not the one the rocky relation gives its size. The
  relief parameters follow: volcanism from the heat
  flux (Earth's 0.087 W/m2 gives the preset's value), halved when
  stagnant, full under a heat pipe; the age of the surface from the
  regime.
- The grid offset: the temperature shift of the world is found when the
  world is generated, so that the grid's mean matches the model's surface
  temperature (`generation::warming_for`). The sea level is found the
  same way, where the oceans the model keeps fill the relief
  (`sea_level_for_water`), none for a runaway whose water is steam, and
  none for a body whose water lies under its ice shell: a crust of ice
  (an ice world's share of water, no liquid water at its surface) with a
  shell over its water layer (Europa, Ganymede, Callisto, Enceladus) has
  that shell for its surface, land with its regime's relief and craters,
  not a frozen sea over a rocky floor. A frozen sea on a rocky planet (a
  snowball Earth, a cold Mars that kept its water) still fills its
  basins. A world with no water at its surface is dry: no open water anywhere, its
  sea level only the datum of its relief (the legacy's `DRY_SEA_LEVEL`;
  the rewrite takes the relief's area-weighted mean height, see
  [mountains and gravity](mountains-and-gravity.md)). Both
  pass over a coarse grid of the relief (about a second in release), so a
  system's draw leaves them to the generation of the world: the
  parameters stored with the body keep the drawn values, and the
  calibrated ones are in the world's `world.json`.
- Calibrations, no source: the share of water that makes a body frozen
  (5 %) and the water at its surface that does (0.01 oceans), the
  hydrocarbon world's land share (Titan's 99 %), the erosion of methane
  (half of water's).

The rewrite's world engine reads the vent cap of the ice shell
(`IceShell::vent_cap`) and, in the relief, cuts the geysers' fractures as
stripes into the height (metres) before the craters, drawn at the
legacy profile (500 m deep, 2 km wide, 100 m ridges, floored at 1.5 grid
cells with the cross-section area kept), and keeps no crater centred in
the young cap round their pole. The stripes' albedo shift is not ported
(the world has no albedo field).

### Where it departs from the science

**The integrated interior and the heat.** What the new interior and heat
leave out or fit, and what changed from the earlier model. The first
four are explained in "From layers to radius".

- **Cold structure.** No thermal pressure: up to 1.5 % of the radius
  below a 1500 K surface. A hotter surface (a lava world) is a known
  limit for the second pull request to revisit.
- **No transition-zone phases.** The mantle comes out 7.5 % too light
  above 23.83 GPa and 3.5 % too dense below it, against PREM; Earth's
  radius and $C/MR^2$ stay within 0.3 %.
- **Extrapolated pressures.** The core alloy is fitted to PREM, up to
  364 GPa, and used up to 7.85 TPa at 20 $M_\oplus$ (the mantle to
  2.83 TPa, past the post-perovskite transition the model does not
  have). Super-Earth radii above about 5 $M_\oplus$ carry that extra
  error; a high-pressure branch is proposed, not built.
- **Water.** Liquid, ice VI and ice VII between 273.31 and 355 K, the
  melting curve for colder bodies, nothing above 355 K. Ices III, V and
  VI are 0 K curves, 1 to 4 % too dense. The layer's temperature is the
  equilibrium temperature until the climate of the second pull request.
  The triple points are IAPWS 2011's (208.566, 350.1 and 632.4 MPa), not
  the 209.5, 355.0 and 618.4 MPa Zeng & Sasselov (2013) took from
  Choukroun & Grasset (2007). The ice VI to VII fit is quoted by Haldemann
  et al. (2020) up to the triple point; its lower limit in temperature is
  not stated, and the model uses it from 273.31 K.
- **Titan.** The core is the hydrated, iron-free one of Petricca et al.
  2025 (study 89), at a constant density: no compression, no layering
  inside it. $C/MR^2$ is 0.58 % low and the radius 0.54 % high. Ganymede
  is reproduced. Petricca et al. 2025 fit Titan without a global ocean,
  while the model keeps the ocean that Titan's tidal Love number implies
  (Iess et al. 2012, [doi:10.1126/science.1219631](https://doi.org/10.1126/science.1219631));
  only the core is taken from Petricca.
- **Mixing shares.** The 90 % bridgmanite and 10 % periclase of the lower
  mantle are taken as mass shares (the sources do not say). The iron mole
  fraction 0.12 becomes a mass share through molar masses computed from
  the table's $\rho_0$ and molar volumes, about 0.1 % off.
- **One chondritic rock for every moon of a giant (#1354).** The
  chondrite groups span 3.3 to 5.4e-12 W/kg, and no uranium, thorium or
  potassium was ever measured in a moon's rock: L/LL is a model's choice
  from density and moment of inertia (Kuskov & Kronrod 2006; Kronrod et
  al. 2020, for Titan; study 94 lists the CI cores others take). It is 6
  to 20 % high on a Callisto of 48 to 55 % of water. Since its hydrated core
  (#1407) the asked Callisto loses 5.5 to 5.8 mW/m², 50 to 75 % over Kuskov &
  Kronrod's 3.3 to 3.7, and the asked Enceladus makes 0.38 to 0.46 GW, 27 to
  52 % over the bound of 0.3 GW (seeds 1 to 8). The rock also leaves
  an asked Ganymede 86 to 109 km of ice, under the about 150 km of Saur
  et al. 2015 (entry 188). Water bound in hydrated rock (Titan's core,
  perhaps 10 % and more, and those of Callisto, Enceladus and the drawn
  hydrated moons) is counted as rock, which overstates its heat
  by that share; potassium leached into Titan's ocean (30 %, study 94)
  still heats the body, but not from its core.
  The iron core of 0.156 of the dry mass is not read from L/LL (20 to 22 %
  iron in all, rock included, Lodders 2021), and it does not enter the
  radiogenic heat. Planets beyond the ice line keep Earth's silicate
  (#707).
- **One iron share for the giants' moons (#1657).** Ganymede's 0.156 is given to
  Io, Europa, Triton and every drawn moon that keeps an iron core; real moons
  differ. Europa stays 6 % under its moment of inertia, and its eight asked
  seeds are 1547 to 1646 km in radius for 1560.8 km measured: its own moment
  would take about 0.09 of iron and 5 % of water, a calibration not made.
  Triton's moment was never measured.
- **Hydrated moons (#1407).** Nothing measured says which drawn moon kept its
  water in its rock: the resonance is a choice. Resonant heating can melt much
  of Ganymede's ice (Showman & Malhotra 1997), but Bland et al. 2008 find that it
  does not explain its magnetic field (both read in search extracts). The outer
  moon of a pair counts as the inner one, though the model gives it no heat of
  the pair. A captured moon, whose tides heat it
  too, still takes the hydrated core. Cascioli et al. 2026 was read only through
  search extracts: its core density is "about 2500 kg/m³" there.
- **Not modelled.** No partial differentiation: the earlier model's law (the
  kept accretion heat, then the impacts, after Barr & Canup 2008 and 2010) took
  two calibrations without a source, and the impacts are contested (Wong et al.,
  arXiv:1811.04870). Whether Callisto is differentiated is still open (Nimmo et
  al. 2026, entry 213). No dynamo in the new
  interior; the earlier model's versions of these are described above
  and below. The ice shell is ported (see "The ice shell and the ocean
  beneath").

The envelopes, the giants and the draws of the planet model's second
pull request add these:

- **Mini-Neptune core at zero surface pressure.** The core is integrated
  as a planet without an envelope, at zero pressure at its surface. Under
  its gas the core's surface is at 0.3 to 2.9 Mbar by the thin-shell
  estimate (5 % on 5 $M_\oplus$ to 20 % on 10 $M_\oplus$, study Sect. 5.2),
  so it is built less compressed than it is, and the table's thickness
  is taken over a core of $M^{0.25}$, a different model of the same
  core. The sum mixes the two; its size was not computed.
- **A water-rich core under a thickness computed for a dry core.**
  Lopez & Fortney's cores are rock and iron. A planet whose core holds
  water gets the thickness of a dry core of the same mass, and no
  published rule for the effect was found: the earlier model thinned
  the envelope by the water share, a rule fitted on Neptune alone, and
  is not carried over. A Neptune-mass planet at 30 au lies beyond the
  test system's ice line, so its water is a thin ice layer, not water
  bound in the mantle, and it still lands at +10.9 %.
- **One floor, 1 $M_\oplus$, for the tables.** A lighter planet with an
  envelope reads the 1 $M_\oplus$ row (see the calibration above), and an
  envelope under $10^{-4}$ is scaled down linearly. The draw reaches both
  (under 1 $M_\oplus$ for the mass, under 3 for the share).
- **A mini-Neptune under 30 $M_\oplus$ with more than 20 % gas is
  refused**, with a typed error, and `science::envelope` refuses a mass
  over 30 $M_\oplus$. From 20 to 30 $M_\oplus$ it reads the tables at 20
  $M_\oplus$ and scales the thickness by Eq. 3's $M^{-0.21}$, an
  extrapolation up to 1.5 times the tables' last row, checked against
  three measured Neptunes only (Wiki study 64, § 4; a fourth, K2-27 b,
  is past 30 $M_\oplus$). No mini-Neptune
  table covers 12 to 28 $M_\oplus$ with 20 to 60 % gas (study, Sect. 4;
  at 20 to 27 $M_\oplus$, 20 to 54 %, Wiki study 65, § 2):
  the draw does not go there, and the model does not fill the gap with a
  fit. A giant the escape brings there is read in the giant tables of
  Fortney et al. (2007), whose model files hold rows from 10 $M_\oplus$
  without a core and 12.92 $M_\oplus$ with a 10 $M_\oplus$ core; one
  outside those rows is refused by them (study 62). One whose
  heavy-element mass is above the largest core they cover at its mass
  is scaled by Baraffe et al. (2008), up to a heavy-element fraction of
  0.9 (study 73, "Giants and the metallic hydrogen boundary"). A third
  route, an integrated structure, is issue #621.
- **Two radius levels.** A mini-Neptune's radius is at 20 mbar (Lopez &
  Fortney), a giant's at 1 bar (Fortney et al.), about nine scale heights
  apart. At 30 $M_\oplus$ the radius changes model, the core changes
  (rock and iron against 50/50 ice and rock) and the radius jumps; the
  draw's envelope jumps there too (see "The envelope draw"). The radius
  is continuous at the tables' 20 $M_\oplus$.
- **No hot-Jupiter inflation.** The tables are the uninflated radius (1.1077
  $R_J$ at 0.045 au, 4.5 Gyr, no core). Inflation waits for the
  integrated structure (issue #621; user's decision, 2026-11-21).
- **A giant's layers are a polytrope's.** The metallic boundary is found
  by an index-one polytrope of the whole planet, validated against
  Jupiter alone, and the layer masses mix its enclosed mass with the
  tabulated core's. The core is compact; Jupiter's may be diluted over a
  large share of the radius (7 to 25 $M_\oplus$, Wahl et al. 2017) and
  Saturn's reaches 0.6 of its radius (Mankovich & Fuller 2021, 55.1
  $M_\oplus$, of which 17.4 of ice and rock). No temperature enters the
  boundary. The core's state, a gas layer's state when there is no
  metallic layer, and an envelope's are imposed values, not computed.
- **Steam worlds.** `interior::steam_interior` puts the envelope of a
  steam world on the iron and rock shells of its rock (the core, its
  mass the whole less the steam, its radii the condensed structure's); a
  dry body's rock shells give up the steam's mass (each scaled by `1 -
  steam / rock`), so the shells add up to the whole. Water beyond the
  range of `science::water` (above 355 K, which is the ice VI-VII-liquid
  triple point, not a steam criterion) is recorded as such: the planet
  that has a bulk is the condensed one (dry mass, dry radius, its
  gravity and density), the water mass kept apart, and no radius of
  steam or supercritical water is computed. The published criteria
  (Turbet et al. 2020, Eqs. 2 and 3 up to a few percent of water;
  Aguichine et al. 2021 from 10 %) need the climate of the 2d pull
  request. A mini-Neptune with such water in its core is the condensed
  planet's bulk plus its envelope, at the radius of core plus
  envelope. Study 26
  ([Wiki](https://github.com/cyboooooorg/map-generator/wiki/26-boiling-and-steam-audit),
  for PR 2d-3b) read both: Turbet et al.'s Eq. 3 is stated valid to
  27 kbar of steam (its structures reach 270 kbar), and their
  `R_core + z` holds while the steam's base stays well under about
  1e10 Pa, where MgSiO₃ starts to compress (their Appendix A);
  Aguichine et al.'s fits cover water shares of 0.1 to 1 at irradiation
  temperatures of 400 to 1300 K, about 4.3 S⊕ and more round a
  Sun-like star. Neither covers a water-rich planet near the runaway
  limit, such as the 4.78 M⊕ body of #492 (12 % water, 5.6e5 bar of
  steam near 1 S⊕). PR 2d-3b keeps Turbet's equations with their
  inputs clamped to the fit's grid, the core uncompressed by its steam:
  a documented departure ([planet
  atmospheres](planet-atmospheres.md#boiling-and-the-steam-envelope-of-the-rewrite-study-26)).
  Decided with the user (2026-11-24): only a steam world (a runaway
  whose steam weighs at least water's critical pressure) gets the
  envelope and its radius;
  its steam loss and cosmic shoreline read that radius in one pass, the
  envelope computed on the water handed to the loss, a deliberate upper
  bound of the loss.
  Inside the structures of Turbet's § 2.1 (27 bar to 270 kbar), past
  § 2.2's 27 kbar, the steam world is larger than its condensed twin
  (a test on 5 M⊕ with 3 % water at 1 S⊕). The #492 body is outside it
  and comes out at 1.643 R⊕ against its condensed twin's 1.655 R⊕: only
  its radius above the dry core (1.454 R⊕) holds (Refs #684).
- **The envelope is the primordial one.** The loss of gas after the disc
  is the job of the escape pull request (2c), so an old, close-in
  planet's drawn envelope is more than it keeps.
- **Every drawn planet finishes inside the gas.** The draw gives each
  planet of 0.1 to 5 $M_\oplus$ the envelope of a core fully grown in
  the nebula; none finishes after the disc, as Earth did. A drawn Earth
  at 1 au keeps a mini-Neptune's envelope about one draw in three (an
  estimate, not run per seed). No sourced probability of late formation
  exists. Decided with the user (2026-11-25): a departure, no law
  adopted; what a calibration would rest on is in "Planets that finish
  after the gas (study 31)" (issue #696).
- **The core of a light giant is bounded by the tables.** The
  heavy-element mass is cut to the cores the tables cover (0 to 25
  $M_\oplus$ at 30 $M_\oplus$), narrower than Thorngren's fit there.

| What | Earlier model | Now | Source |
| --- | --- | --- | --- |
| Radius | Zeng et al. 2016 fit, uniform layers | integrated structure | prototype report |
| Earth $C/MR^2$ | 0.354 | 0.330 | Williams 1994: 0.3307 |
| Potassium-40 half-life | 1.248 Gyr | 1.2522 Gyr (1.277 until #694) | DDEP 2025 (Mougeot 2025); Dye 2012, Table 2 |
| Iron share | normal, 0.325 + 0.15 per dex of `[Fe/H]`, σ 0.05 | uniform 0 to 0.8, no slope; 0.156 for a giant's moon | Elkins-Tanton & Seager 2008; Plotnykov & Valencia 2020 |
| Water inside the ice line | log-normal around 0.27 % | log-uniform $10^{-5}$ to $10^{-2}$ | Raymond et al. 2007; Izidoro & Piani 2022 |
| Water beyond the ice line | uniform 0.2 to 0.5 | uniform 0.1 to 0.67 | Marboeuf et al. 2014; Zeng et al. 2019 |
| Radiogenic spread | 0.15 dex | uniform ±0.5 dex | Nimmo et al. 2020 |
| What the abundance scales | U, Th and K | U and Th; K at Earth's | Nimmo et al. 2020; Wiki study 76 |
| Envelope, under 0.5 $M_\oplus$ | none | none under 0.1 $M_\oplus$, then Lammer et al.'s bounds | Lammer et al. 2014 |
| Envelope, 0.5 to 10 $M_\oplus$ | chance (M − 0.5)/4.5, median 0.02 M/5, 0.5 dex, cap 0.3 | log-uniform between bounds, cap 0.20 | Lammer et al. 2014; Lopez & Fortney 2014 |
| Envelope, 10 to 30 $M_\oplus$ | uniform 0.05 to 0.3 | uniform 0.09 to 0.20 | Helled et al. 2011; Lopez & Fortney 2014 |
| Giants | from 30 $M_\oplus$, core uniform 5 to 20, cap 0.1 M | from 30 $M_\oplus$, heavy-element mass log-uniform around the fit | Thorngren et al. 2016 |
| Envelope thickness | power-law fit, thinned by the water share | Lopez & Fortney tables | Lopez & Fortney 2014 |
| Giant radius | law through Neptune, Saturn and Jupiter, inflated when hot | Fortney et al. tables, uninflated | Fortney et al. 2007 |
| Rocky tidal $k_2/Q$ | 0.015 (Io's) | $6 \times 10^{-3}$ | Henning et al. 2009 |
| Earth radiogenic heat | 20 TW | 20.3 TW from abundances | Dye 2012; DDEP 2025 for potassium |

**Calibrations of the interior and the heat.** Each is a choice, not a
measurement; this is what was searched and not found.

- **Uranium 20 ng/g and thorium 80 ng/g** of Earth's silicate part.
  Inside the published models (Dye 2012, Table 7: uranium 12 to 22
  ng/g cosmochemical, 20 to 35 geophysical; thorium 45 to 83 and 77 to
  135). A single abundance set that all sources agree on was searched:
  none, the models span 11 to 38 TW. Potassium, 280 µg/g, is a source
  (Arevalo et al. 2009), read in the abstract.
- **Cooling time 10 Gyr.** A sourced cooling time or law of cooling
  against mass: none found. Arevalo et al. (2009) give 70 to 130 K/Gyr,
  which on a 1600 to 1700 K mantle makes an e-folding time of 10 to
  20 Gyr (derived here). Herzberg et al. (2010) and Plesa et al. (2018)
  were not read for this.
- **Cooling-time exponent 2/3.** A sourced scaling of secular cooling
  with mass: none found. Valencia et al. (2007) call it difficult; Van
  Heck & Tackley (2011) and arXiv:2110.03295 were not opened.
- **Rocky $k_2/Q$ 6e-3.** A model baseline (Henning et al. 2009: $k_2$
  0.3, $Q$ 50), not a measurement of a body.
- **Icy $k_2/Q$ 1.5e-3.** Set on Juno's heat flow and shell on Europa
  ("Europa against Juno", #1494, Wiki study 102). No measured value was
  found for Europa, nor a sourced law that covers both Europa and Titan.
  Beuthe's (2015) law of a viscoelastic shell over an ocean was tried: a
  conductive shell whose ice has $10^{13}$ to $10^{15}$ Pa s at the melting
  point gives Europa 0.9 to $0.15 \times 10^{-3}$ and 31 to 64 km (derived).
  It needs a viscosity that is not known, and says nothing of Titan's
  high-pressure ice. Enceladus does not constrain the value: its pair's heat
  exceeds its own tide, and its shell is the same from 1.0 to
  $2.5 \times 10^{-3}$. Ganymede's 0.0025 and Callisto's 0.045 (Downey et
  al. 2020) are fitted by an orbital scenario, not measured.
  Of the legacy citations, Wahr et al. 2006 was not reached and Howett
  et al. 2011 (abstract) gives a heat, 15.8 $\pm$ 3.1 GW, not a
  $k_2/Q$. Earth, the Moon and Mars at $6 \times 10^{-4}$ to
  $1.7 \times 10^{-3}$ (Lainey 2016, Table 1) lie around it and Enceladus's
  assumed $9 \times 10^{-5}$ below it; Nimmo et al. (2023) estimate
  Enceladus's at 0.02, above it (#1494).
- **Icy threshold 5 % water and envelope threshold 0.1 % gas** for the
  tidal kind. A published threshold of the tidal response against
  composition was searched (heat study, section A4): none. They come from
  the earlier model: Europa (about 8 % water) is icy, Io and Earth
  (0.02 %) are rocky, and from 0.1 % an envelope lifts a 5 $M_\oplus$
  core by about 0.15 $R_\oplus$ (Lopez & Fortney 2014).
- **Migrated water-rich planets, one in ten.** A published fraction of
  water-rich planets that formed beyond the ice line and migrated in was
  searched: none found (Luque & Pallé 2022 say they exist, with no
  fraction in the main text; heat study, section B7).
- **Migration time of one age and a host $k_2/Q$ cap of $3 \times 10^{-3}$**
  (`MIGRATION_AGES`, `MAX_HOST_K2_OVER_Q`) of the resonance heat of moon
  pairs. No measurement sets either for every giant: the migration time is
  read from Fuller, Luan & Quataert (2016, "comparable to the age of the
  solar system"), the cap is Saturn's $(3.08 \pm 0.55) \times 10^{-3}$ at
  Titan's frequency from radio tracking (Lainey et al. 2020, table 1),
  rounded, not a limit. Their astrometry gives about $6 \times 10^{-3}$
  there, far less tightly ($Q = 61^{+240}_{-31}$). Jacobson (2022), who
  could not replicate the radio result, finds a $Q$ about ten times radio
  tracking's, 1224 ± 119, a $k_2/Q$ of $(3.13 \pm 0.31) \times 10^{-4}$.
  Petricca et al. (2025) lower Lainey et al.'s $Q$ to about 75 once
  Titan's own dissipation is counted (same expansion rate, not an
  independent measurement), and Magnanini et al. (2026, abstract, sharing
  authors with Lainey et al. 2020) confirm a low one. A bound set by the
  giant's structure was searched and not found (Wiki studies 99 and 100).
  The cap binds 2 of the 84 giants with moons of the censuses. The locking
  checks and the orders of magnitude are in the section on moons' resonance
  heat, above.
- **Twenty steps per layer.** Fitted on a $10^{-4}$ accuracy goal; ten
  steps give $1.03 \times 10^{-4}$ against a 1280-step reference.
- **Test tolerances against PREM.** 1 % for the core (the study gives no
  fit quality for Valencia et al. 2006; 1 % is Zeng et al.'s for theirs),
  8 % for the upper mantle and 4 % for the lower one: the measured gaps
  of the recipe, not fits.

**Calibrations of the ice shell.** Each is a choice, not a measurement
(#537).

- **300 MPa for an unconsolidated core.** It separates Enceladus (centre
  33 to 38 MPa) from Callisto and Titan (3.7 to 4.8 GPa), Europa and Ganymede.
  No published pore-closure pressure was found: Choblet et al. 2017 and
  Roberts 2015 give none, and Kisvárdai et al. 2023 (entry 172) use
  40 MPa and 16 % porosity at Enceladus's centre.
- **Plume share 0.14 and cap 16°.** Calibrated on Enceladus, on Čadek et
  al. 2016: 18 to 22 km mean, under 5 km at the south pole (abstract).
- **Grain size 30 mm.** The low end of the 30 to 80 mm to which
  dynamic recrystallisation brings the grains of pure ice (Barr &
  McKinnon 2007, abstract). #535 weighed 1 mm, the low end of the 1 to 5 mm of
  ice whose impurities keep its grains small (the same abstract) and the
  smallest grain Čadek et al. 2019 allow Enceladus's shell to stay in
  steady state ($\eta \ge 3 \times 10^{14}$ Pa s at the melting
  point). It kept 30 mm, as no asked moon's shell changes at 1 or 3 mm;
  a smaller grain would matter only to bodies with warmer bases.
- **The ammonia liquidus.** The earlier model's quintic and its 273 K
  constant term, attributed to Leliwa-Kopystyński et al. 2002, whose
  fit was not found in any open text (#537). Checked instead against the
  liquidus measured by Chua et al. 2023 (table 1, 5.2 to 26.9 % of
  ammonia): within 0.7 K, always slightly low, and a test holds it within
  1 K. Chua et al.'s mass fractions are read off Croft, Lunine & Kargel
  1988's liquidus, so the check is not independent of that curve.

**Calibrations of the draws, envelopes and giants.** Each is a choice, not
a measurement. What was searched and not found is in the section of each:

- **Migrated water-rich planets, one in ten:** above, with the
  calibrations of the heat.
- **No envelope under 0.1 $M_\oplus$** and **two sigma on the
  heavy-element mass:** "The envelope draw".
- **Planets under 1 $M_\oplus$ read at 1 $M_\oplus$**, **thickness
  scaled linearly under $10^{-4}$ of gas** and **the law read up to
  30 $M_\oplus$:** "Mini-Neptunes and their envelopes".
- **Giants over 3 593.81 $M_\oplus$ read at that mass**, **the boundary of
  metallic hydrogen at 100 GPa**, **only above 50 $M_\oplus$** and **only
  with a core under 25 % of the mass** and **a metal-rich giant scaled
  by Baraffe et al.'s ratio:** "Giants and the metallic hydrogen
  boundary".
- **The envelope and icy thresholds of the tide** (0.1 % gas, 5 % water):
  above, with the calibrations of the heat.

**Secondary and partial reads.** Some values were read at second hand, to
be replaced by a primary source when one is reached.

- Earth's mean radius, 6 371 008.7714 m, is read on the Wikipedia GRS80
  page, which cites Moritz (2000); the IAG-hosted copy did not open and
  the paper was not read.
- The Veeder et al. (2004) heat range for Io was read in its abstract,
  through a search result.
- Potassium's abundance is from the abstract of Arevalo et al. (2009),
  Earth's age (4.5673 Gyr) from the abstract of Connelly et al. (2012).
- Venus's, Mars's, Mercury's and the Moon's core mass fractions are read
  through Skinner et al. (2026) and the prototype report (Mars's checked
  against the abstracts of Khan et al. 2023 and Samuel et al. 2023,
  entries 151 and 152); the planets'
  masses and radii through the NASA fact sheets as read there.

**The earlier model, still described above.** The departures that follow are
those of the envelope, giants, moons, ice shell and map of the earlier crate.

- **Calibrations.** Every constant marked "Calibration, no source" in the
  code is a choice, not a measurement: the iron and water densities of the
  earlier model, its $k^{1.5}$ compression
  of water, and the class thresholds that the table marks. The
  calibrations of the new interior and heat are listed above. Each names the
  bodies it reproduces.
- **Mini-Neptunes and the radius valley.** Photoevaporation now strips
  close-in envelopes (see [planet-atmospheres.md](planet-atmospheres.md)),
  and mini-Neptunes make 18.7 % of the planets (16.3 % of those within
  100 days; the census of 500 systems). The census still shows
  no dip between 1.5 and 2 $R_\oplus$ (Fulton et al. 2017), because the
  generator draws few planets that large; the doc reports it as measured.
- **Round moons of drawn systems** go through `derive_moon_model` (see
  [planet-atmospheres.md](planet-atmospheres.md) and
  `docs/system-spec.md`, "Moons"); a moon too small to be round has no
  model. Their craters keep the lunar law and the Moon's rate (see
  [impact-craters.md](impact-craters.md)).
- **The ice shell's ocean is lighter than Čadek's.** Its density is
  1000 kg/m³, liquid water near 0 °C, where Čadek et al. 2016 take at
  least 1030 kg/m³ for Enceladus's ocean. The published water layers are
  cut into ice Ih, ice III and an ocean by volume: their masses are not
  integrated again (#534). Below the ocean's floor, a liquid shell of
  a water world on the isotherm (liquid down to ice VI) is relabelled
  the ice of the melting curve, split at 632.4 MPa into ice V above and
  ice VI below (#1377), its mass and radii kept.
- **No shell below the ocean's floor.** The earlier model stopped only a
  convecting shell at the depth of 350.1 MPa; a conducting one could go
  deeper and overwrite ice V and VI with ice III. The rewrite stops every
  shell there, which leaves no ocean.
- **The ice shell** leaves out salts in the melting point (only
  ammonia and pressure lower it, their lowerings added). Its surface
  temperature is the body's mean, without the colder poles that would
  thicken the polar shell; its ice does not flow sideways to even out
  its thickness, and the shell's own dissipation is not concentrated
  where it is thinner (Beuthe 2019), two effects that work against each
  other. Convection uses one grain size and the viscosity at the base;
  with 30 mm grains and a base colder under pressure, it starts in no
  asked moon and no drawn body of the census, so every shell the model
  makes is conductive. What keeps the thick shells from convecting is
  their cold bases more than their grains (#535): 1 or 3 mm grains
  change no asked moon. Drawn icy moons and planets, whose radiogenic
  abundance keeps its 0.15 dex scatter, have shells and oceans that
  follow that draw.
- **Polar plumes heat both poles.** An unconsolidated core's plumes thin
  the shell at both poles alike, where Enceladus's south pole is thinner
  than its north. Their share and caps are calibrated on Enceladus
  alone, and the threshold of 300 MPa that keeps a core unconsolidated
  has no source. Legacy's Enceladus had a mean shell of 44.6 to 53.8 km
  over seeds 1 to 40 (10.5 to 13.3 km at the poles), more than twice the
  18 to 22 km observed (Čadek et al. 2016), for a heat of 11 to 17 GW.
  Since engine 90 (#536) the host torques the inner moon only, which
  gives an asked Enceladus 27.6 GW (one seed) and a mean shell of
  22.2 km, 4.8 km at the poles: just above the 18 to 22 km of Čadek et
  al., under the 27 to 33 km of Park et al. 2024 (as quoted by Miles et al.
  2025). Since engine 130 (#560) its ice is brighter and colder, and the
  shell of one seed is 24.2 km thick on average, 5.3 km at the poles:
  above the 5 km of Čadek et al., within the 23 ± 4 km and 7 ± 4 km of
  Beuthe et al. (2016). Its north pole stays thinned, where Miles et al.
  (2025, Sci. Adv. 11, PMC12594170) find 20 to 23 km: the plumes thin
  both poles alike.
- **Geysers crack by weight alone.** Whether a shell cracks through is
  read from the weight of the ice at its base against a threshold
  calibrated on the two limits of Rudolph & Manga (2009); the tension
  that opens the cracks, and the fractures' own spacing, are not
  computed: their gaps, turns, lengths and branches are drawn in ranges
  set around Enceladus's. A drawn moon or planet whose shell is under a
  kilometre everywhere (heated by its tides near melting) vents over the
  whole 30° cap. The model stores at most 12 fractures, spaced wider
  than 35 km when the cap would hold more: a storage and rendering limit
  (the map and the viewer draw each one), not physics.
- **Young terrain without craters.** The cap the fractures resurface
  keeps no crater at all, where Enceladus's south polar terrain keeps a
  few small ones (Porco et al. 2006); its size, twice the fractures'
  reach, is a calibration on that one body. The stripes' profile is the
  same on every body, whatever its gravity or shell.
- **The host pulls the inner moon alone.** The outer moon's torque is left
  out, against the astrometry, and the lock is not fitted on the pair
  (about 380 GW for Enceladus if it were, derived, Wiki study 100).
- **Drawn moons end on rounder orbits than Uranus's.** The tides are the only
  thing that changes a drawn eccentricity: no past resonance, no neighbour
  pumps it again, and the outer moon of a pair keeps none. Uranus's regular
  moons still have 0.0012 to 0.0039 (Gomes & Correia 2024, table 1; source
  206). The model's icy $k_2/Q$, set on Europa, is also some 70 times the
  $2.04 \times 10^{-5}$ they adopt for Ariel, for which they assume a $Q$ of
  500: they damp Ariel's eccentricity in 0.26 Gyr and leave Titania's and
  Oberon's as they are over the age of the Solar System, where the model takes
  4 Myr, 0.5 and 3.5 Gyr (derived). The heat missed is small: Ariel's tide
  gives 0.1 mW/m² with the model's $k_2/Q$ (derived). The orbit's axis is not
  moved as it rounds (by $e^2$ of itself, at most 0.1 %), and $\tau_e$ is
  today's. The range the drawn eccentricities start on is a calibration on
  today's moons, not on moons just formed.
- **A drawn moon's spin reads its drawn eccentricity.** A resonance can
  hold a moon past 0.06, where the capture law, read for planets round a
  star, starts to allow 3:2 (6 of 309 moons, 0.13 at most): the moon stays
  synchronous. A moon that loses its steam is damped on the body its first
  loss leaves, not on the last one nor on the radius of a steam envelope.
- **Resonances are drawn, not captured.** Which drawn neighbours are
  locked comes from the disc's draw, with no history of their migration,
  and only 2:1 resonances are looked for (not Mimas–Tethys's 4:2 or
  Titan–Hyperion's 4:3). An asked moon's partner is not placed in the
  system, and an asked moon links to no drawn neighbour. Each pair's
  heat goes wholly to its inner moon, held at the equilibrium
  whatever the system's age, though a wide pair of a young system may not
  have reached it; a pair member that the Roche
  limit or the tides remove later still heats its partner. The host's
  $k_2/Q$ comes from the moon in its innermost slot alone, read before
  the Roche limit and the tidal bound can remove it, as the pair members
  are, with a migration time of exactly the system's age, capped at
  $3 \times 10^{-3}$: a light or distant innermost moon gives its host a
  strong dissipation, and a moon in that slot that is the inner member of
  a pair sets the dissipation that heats it. An asked `europa-like` or
  `ganymede-like` in that slot sets none: its host, whatever its kind,
  then has Jupiter's value for every pair round it. A giant's dissipation
  depends on the moon's frequency (Saturn's $k_2/Q$ grows about 50-fold
  from Tethys to Titan, Lainey et al. 2020), and Fuller, Luan & Quataert
  lock each chain on its own inner moon: a drawn chain that starts
  farther out takes the innermost moon's lock all the same (11 of the 146
  drawn pairs of the censuses, Wiki study 99).
- **Tides** use one $k_2/Q$ per kind of body, not one per planet: a cold
  rocky planet takes $6 \times 10^{-3}$, a model baseline (Mars's is
  about $1.7 \times 10^{-3}$, Lainey 2016), and every enveloped planet
  takes Jupiter's, from a mini-Neptune to a hot Jupiter. An icy moon
  takes $1.5 \times 10^{-3}$, set on Europa ("Europa against Juno", above).
  Titan's is 40 to 90 times higher, 0.058 to 0.12 from its spin (Downey &
  Nimmo 2025) and an $\mathrm{Im}(k_2)$ of 0.135 (Petricca et al. 2025), so
  the model heats Titan far too little by its tide; the next entry says why it
  is kept. The tides neglect the planet's own mass.
- **Titan's strong tide is left out** (#1512, Wiki study 108; source 207).
  Three reasons:
  - It cannot last. At the measured values Titan's eccentricity damps in 30 to
    65 Myr, so it was raised recently (Downey & Nimmo 2025, within about 350
    Myr; Petricca et al. 2025), by an event still debated. It would take a
    $k_2/Q$ of at most 0.001 to keep it for the age of the Solar System. The
    model has no such event: with Titan's value the orbit of a drawn icy moon
    that no resonance feeds would go round, and the moon would lose that heat
    (above).
  - It fits badly with the ocean the model gives Titan. Petricca et al. put
    most of the heat, about 3.5 TW, in high-pressure ice close to melting;
    under an ocean their models reach an $\mathrm{Im}(k_2)$ of 0.050 at most.
    Whether Titan has an ocean is disputed: Goossens et al. 2024, as they
    quote it, keeps one, and Downey & Nimmo assume one. At 0.135 the model's
    asked Titans would keep 2.7 to 28 km of ice over their ocean, two of the
    eight venting (#1494).
  - The viscosity of that ice is not known well enough for a law. Petricca et
    al. need about $10^{12}$ Pa s. The measurements do not agree: $10^{12}$ to
    $10^{14}$ Pa s for ice VI measured at high stress (Sotin et al. 1985, as
    extrapolated by Ahrens et al., source 208), against, for solid ice VI from
    its diffusion, some $10^{16}$ to $10^{17}$ Pa s with grains of 0.1 mm and
    $10^{20}$ to $10^{21}$ with grains of 1 cm, at 300 and 270 K (Noguchi &
    Okuchi 2020, figure 6; source 209), who take 1 to 10 mm, the grains of the
    Earth's ice sheets, as a guide. No law measured for partly melted
    high-pressure ice was found.
- **Cryovolcanism** is drawn on the volcanic zones of the silicate
  volcanism, their noise, provinces and cones, with fresh ice in place of
  lava: no eruption rate, reservoir or cryomagma composition is computed,
  and where it erupts is not tied to where the shell is thinnest or to
  the geysers' fractures. The cones still raise the relief, as
  cryovolcanic domes do (Ahuna Mons on Ceres, about 4 km high, Ruesch et
  al. 2016), but water would more often fill lows than build them. The
  vent threshold of a heat-pipe icy body (0.55, flows over about 15 % of
  the surface) and the colours of the two biomes are calibrations, no
  source, on Enceladus's active south polar terrain (about a tenth of the
  moon) and its brightness. A shell frozen to its floor, with no ocean,
  is drawn as cryovolcanic too, from melt in the shell.

## Sources

1. Adibekyan, V. et al. 2021, "A compositional link between rocky exoplanets
   and their host stars", *Science* 374, 330–332,
   [doi:10.1126/science.abg8794](https://doi.org/10.1126/science.abg8794).
2. Anderson, J. D., Jacobson, R. A., Lau, E. L., Moore, W. B. & Schubert,
   G. 2001, "Io's gravity field and interior structure", *Journal of
   Geophysical Research: Planets* 106, 32963–32969,
   [doi:10.1029/2000JE001367](https://doi.org/10.1029/2000JE001367).
3. Anderson, J. D., Jacobson, R. A., McElrath, T. P., Moore, W. B.,
   Schubert, G. & Thomas, P. C. 2001, "Shape, mean radius, gravity field,
   and interior structure of Callisto", *Icarus* 153, 157–161,
   [doi:10.1006/icar.2001.6664](https://doi.org/10.1006/icar.2001.6664).
4. Anderson, J. D., Schubert, G., Jacobson, R. A., Lau, E. L., Moore, W. B.
   & Sjogren, W. L. 1998, "Europa's differentiated internal structure:
   inferences from four Galileo encounters", *Science* 281, 2019–2022,
   [doi:10.1126/science.281.5385.2019](https://doi.org/10.1126/science.281.5385.2019).
5. Arevalo, R., McDonough, W. F. & Luong, M. 2009, "The K/U ratio of the
   silicate Earth", *Earth and Planetary Science Letters* 278, 361–369,
   [doi:10.1016/j.epsl.2008.12.023](https://doi.org/10.1016/j.epsl.2008.12.023).
6. Barr, A. C. & Canup, R. M. 2008, "Constraints on gas giant satellite
   formation from the interior states of partially differentiated
   satellites", *Icarus* 198, 163–177,
   [doi:10.1016/j.icarus.2008.07.004](https://doi.org/10.1016/j.icarus.2008.07.004).
7. Barr, A. C. & Canup, R. M. 2010, "Origin of the Ganymede–Callisto
   dichotomy by impacts during the late heavy bombardment", *Nature
   Geoscience* 3, 164–167,
   [doi:10.1038/ngeo746](https://doi.org/10.1038/ngeo746).
8. Barr, A. C. & McKinnon, W. B. 2007, "Convection in ice I shells and
   mantles with self-consistent grain size", *Journal of Geophysical
   Research: Planets* 112, E02012,
   [doi:10.1029/2006JE002781](https://doi.org/10.1029/2006JE002781).
9. Beuthe, M. 2013, "Spatial patterns of tidal heating", *Icarus* 223,
   308–329,
   [doi:10.1016/j.icarus.2012.11.020](https://doi.org/10.1016/j.icarus.2012.11.020).
10. Beuthe, M. 2019, "Enceladus's crust as a non-uniform thin shell: II
    tidal dissipation", *Icarus* 332, 66–91,
    [doi:10.1016/j.icarus.2019.05.035](https://doi.org/10.1016/j.icarus.2019.05.035).
11. Borucki, W. J. et al. 2011, *The Astrophysical Journal* 736, 19,
    [doi:10.1088/0004-637X/736/1/19](https://doi.org/10.1088/0004-637X/736/1/19).
12. Goldreich, P. 1965, "An explanation of the frequent occurrence of
    commensurable mean motions in the Solar System", *Monthly Notices of the
    Royal Astronomical Society* 130, 159–181,
    [doi:10.1093/mnras/130.3.159](https://doi.org/10.1093/mnras/130.3.159).
13. Murray, C. D. & Dermott, S. F. 1999, *Solar System Dynamics*, Cambridge
    University Press (ch. 8, resonant capture; not checked).
14. Peale, S. J. 1976, "Orbital resonances in the Solar System", *Annual
    Review of Astronomy and Astrophysics* 14, 215–246,
    [doi:10.1146/annurev.aa.14.090176.001243](https://doi.org/10.1146/annurev.aa.14.090176.001243).
15. Yoder, C. F. 1979, "How tidal heating in Io drives the Galilean orbital
    resonance locks", *Nature* 279, 767–770,
    [doi:10.1038/279767a0](https://doi.org/10.1038/279767a0).
16. Čadek, O. et al. 2016, "Enceladus's internal ocean and ice shell
    constrained from Cassini gravity, shape, and libration data",
    *Geophysical Research Letters* 43, 5653–5660,
    [doi:10.1002/2016GL068634](https://doi.org/10.1002/2016GL068634).
17. Chen, J. & Kipping, D. 2017, "Probabilistic forecasting of the masses and
    radii of other worlds", *The Astrophysical Journal* 834, 17,
    [doi:10.3847/1538-4357/834/1/17](https://doi.org/10.3847/1538-4357/834/1/17).
18. Choblet, G. et al. 2017, "Powering prolonged hydrothermal activity
    inside Enceladus", *Nature Astronomy* 1, 841–847,
    [doi:10.1038/s41550-017-0289-8](https://doi.org/10.1038/s41550-017-0289-8).
19. Croft, S. K., Kargel, J. S., Kirk, R. L., Moore, J. M., Schenk, P. M.
    & Strom, R. G. 1995, "The geology of Triton", in *Neptune and Triton*,
    ed. D. P. Cruikshank, University of Arizona Press, 879–947 (not
    checked beyond its title).
20. Davies, J. H. & Davies, D. R. 2010, "Earth's surface heat flux",
    *Solid Earth* 1, 5–24,
    [doi:10.5194/se-1-5-2010](https://doi.org/10.5194/se-1-5-2010).
21. Fagents, S. A. 2003, "Considerations for effusive cryovolcanism on
    Europa: the post-Galileo perspective", *Journal of Geophysical
    Research: Planets* 108, 5139,
    [doi:10.1029/2003JE002128](https://doi.org/10.1029/2003JE002128).
22. Feistel, R. & Wagner, W. 2006, "A new equation of state for H₂O ice
    Ih", *Journal of Physical and Chemical Reference Data* 35, 1021–1047,
    [doi:10.1063/1.2183324](https://doi.org/10.1063/1.2183324).
23. Foley, B. J. & Bercovici, D. 2014, "Scaling laws for convection with
    temperature-dependent viscosity and grain-damage",
    [arXiv:1410.7652](https://arxiv.org/abs/1410.7652).
24. Fuller, J., Luan, J. & Quataert, E. 2016, "Resonance locking as the
    source of rapid tidal migration in the Jupiter and Saturn moon
    systems", *Monthly Notices of the Royal Astronomical Society* 458,
    3867–3879,
    [doi:10.1093/mnras/stw609](https://doi.org/10.1093/mnras/stw609).
25. Fulton, B. J. et al. 2017, "The California-Kepler Survey. III. A gap in
    the radius distribution of small planets", *The Astronomical Journal*
    154, 109,
    [doi:10.3847/1538-3881/aa80eb](https://doi.org/10.3847/1538-3881/aa80eb).
26. Goldsby, D. L. & Kohlstedt, D. L. 2001, "Superplastic deformation of
    ice: experimental observations", *Journal of Geophysical Research*
    106, 11017–11030,
    [doi:10.1029/2000JB900336](https://doi.org/10.1029/2000JB900336).
27. Grasset, O. & Sotin, C. 1996, "The cooling rate of a liquid shell in
    Titan's interior", *Icarus* 123, 101–112,
    [doi:10.1006/icar.1996.0144](https://doi.org/10.1006/icar.1996.0144).
28. Guillot, T. 2005, "The interiors of giant planets: models and
    outstanding questions", *Annual Review of Earth and Planetary
    Sciences* 33, 493–530,
    [doi:10.1146/annurev.earth.33.092203.122639](https://doi.org/10.1146/annurev.earth.33.092203.122639).
29. Helled, R. et al. 2011, *The Astrophysical Journal* 726, 15,
    [doi:10.1088/0004-637X/726/1/15](https://doi.org/10.1088/0004-637X/726/1/15).
30. Herzberg, C., Condie, K. & Korenaga, J. 2010, "Thermal history of the
    Earth and its petrological expression", *Earth and Planetary Science
    Letters* 292, 79–88,
    [doi:10.1016/j.epsl.2010.01.022](https://doi.org/10.1016/j.epsl.2010.01.022).
31. Howett, C. J. A., Spencer, J. R., Pearl, J. & Segura, M. 2010, "Thermal
    inertia and bolometric Bond albedo values for Mimas, Enceladus, Tethys,
    Dione, Rhea and Iapetus as derived from Cassini/CIRS measurements",
    *Icarus* 206, 573–593,
    [doi:10.1016/j.icarus.2009.07.016](https://doi.org/10.1016/j.icarus.2009.07.016).
32. Howett, C. J. A., Spencer, J. R., Pearl, J. & Segura, M. 2011, "High
    heat flow from Enceladus' south polar region measured using 10–600
    cm⁻¹ Cassini/CIRS data", *Journal of Geophysical Research* 116, E03003,
    [doi:10.1029/2010JE003718](https://doi.org/10.1029/2010JE003718).
33. Hussmann, H., Sohl, F. & Spohn, T. 2006, "Subsurface oceans and deep
    interiors of medium-sized outer planet satellites and large
    trans-neptunian objects", *Icarus* 185, 258–273,
    [doi:10.1016/j.icarus.2006.06.005](https://doi.org/10.1016/j.icarus.2006.06.005).
34. Iess, L. et al. 2010, "Gravity field, shape, and moment of inertia of
    Titan", *Science* 327, 1367–1369,
    [doi:10.1126/science.1182583](https://doi.org/10.1126/science.1182583).
35. Iess, L. et al. 2014, "The gravity field and interior structure of
    Enceladus", *Science* 344, 78–80,
    [doi:10.1126/science.1250551](https://doi.org/10.1126/science.1250551).
36. Jackson, B., Greenberg, R. & Barnes, R. 2008, "Tidal evolution of
    close-in extrasolar planets", *The Astrophysical Journal* 678,
    1396–1406, [doi:10.1086/529187](https://doi.org/10.1086/529187).
37. Kargel, J. S. 1995, "Cryovolcanism on the icy satellites", *Earth, Moon,
    and Planets* 67, 101–113,
    [doi:10.1007/BF00613296](https://doi.org/10.1007/BF00613296).
38. Kimura, J. 2024, "Europa's structural conditions for the existence of
    subsurface ocean and the absence of metallic core-driven magnetic
    field", arXiv:2403.01336,
    [arxiv.org/abs/2403.01336](https://arxiv.org/abs/2403.01336).
39. Korenaga, J. 2008, "Urey ratio and the structure and evolution of
    Earth's mantle", *Reviews of Geophysics* 46, RG2007,
    [doi:10.1029/2007RG000241](https://doi.org/10.1029/2007RG000241).
40. Lainey, V. 2016, "Quantification of tidal parameters from Solar System
    data", *Celestial Mechanics and Dynamical Astronomy* 126, 145–156
    (table 1),
    [doi:10.1007/s10569-016-9695-y](https://doi.org/10.1007/s10569-016-9695-y).
41. Lainey, V. et al. 2012, "Strong tidal dissipation in Saturn and
    constraints on Enceladus' thermal state from astrometry", *The
    Astrophysical Journal* 752, 14,
    [doi:10.1088/0004-637X/752/1/14](https://doi.org/10.1088/0004-637X/752/1/14).
42. Lainey, V. et al. 2020, "Resonance locking in giant planets indicated
    by the rapid orbital expansion of Titan", *Nature Astronomy* 4,
    1053–1058,
    [doi:10.1038/s41550-020-1120-5](https://doi.org/10.1038/s41550-020-1120-5).
43. Lainey, V., Arlot, J.-E., Karatekin, Ö. & Van Hoolst, T. 2009, "Strong
    tidal dissipation in Io and Jupiter from astrometric observations",
    *Nature* 459, 957–959,
    [doi:10.1038/nature08108](https://doi.org/10.1038/nature08108).
44. Lee, E. J. & Chiang, E. 2016, *The Astrophysical Journal* 817, 90,
    [doi:10.3847/0004-637X/817/2/90](https://doi.org/10.3847/0004-637X/817/2/90).
45. Leliwa-Kopystyński, J., Maruyama, M. & Nakajima, T. 2002, "The
    water–ammonia phase diagram up to 300 MPa: application to icy
    satellites", *Icarus* 159, 518–528,
    [doi:10.1006/icar.2002.6932](https://doi.org/10.1006/icar.2002.6932).
46. Lodders, K. 2003, "Solar System abundances and condensation
    temperatures of the elements", *The Astrophysical Journal* 591,
    1220–1247,
    [doi:10.1086/375492](https://doi.org/10.1086/375492).
47. Lopez, E. D. & Fortney, J. J. 2014, "Understanding the mass-radius
    relation for sub-Neptunes: radius as a proxy for composition", *The
    Astrophysical Journal* 792, 1,
    [doi:10.1088/0004-637X/792/1/1](https://doi.org/10.1088/0004-637X/792/1/1).
48. Manga, M. & Wang, C.-Y. 2007, "Pressurized oceans and the eruption of
    liquid water on Europa and Enceladus", *Geophysical Research Letters*
    34, L07202,
    [doi:10.1029/2007GL029297](https://doi.org/10.1029/2007GL029297).
49. Marty, B. 2012, "The origins and concentrations of water, carbon,
    nitrogen and noble gases on Earth", *Earth and Planetary Science
    Letters* 313–314, 56–66,
    [doi:10.1016/j.epsl.2011.10.040](https://doi.org/10.1016/j.epsl.2011.10.040).
50. McDonough, W. F. & Sun, S.-s. 1995, "The composition of the Earth",
    *Chemical Geology* 120, 223–253,
    [doi:10.1016/0009-2541(94)00140-4](https://doi.org/10.1016/0009-2541(94)00140-4).
51. Meyer, J. & Wisdom, J. 2007, "Tidal heating in Enceladus", *Icarus*
    188, 535–539,
    [doi:10.1016/j.icarus.2007.03.001](https://doi.org/10.1016/j.icarus.2007.03.001).
52. Nettelmann, N., Helled, R., Fortney, J. J. & Redmer, R. 2013, "New
    indication for a dichotomy in the interior structure of Uranus and
    Neptune from the application of modified shape and rotation data",
    *Planetary and Space Science* 77, 143–151,
    [doi:10.1016/j.pss.2012.06.019](https://doi.org/10.1016/j.pss.2012.06.019).
53. Neukum, G., Ivanov, B. A. & Hartmann, W. K. 2001, "Cratering records in
    the inner solar system in relation to the lunar reference system",
    *Space Science Reviews* 96, 55–86,
    [doi:10.1023/A:1011989004263](https://doi.org/10.1023/A:1011989004263).
54. Peale, S. J., Cassen, P. & Reynolds, R. T. 1979, "Melting of Io by tidal
    dissipation", *Science* 203, 892–894,
    [doi:10.1126/science.203.4383.892](https://doi.org/10.1126/science.203.4383.892).
55. Petrenko, V. F. & Whitworth, R. W. 1999, *Physics of Ice*, Oxford
    University Press, ISBN 978-0-19-851894-6 (thermal conductivity of ice
    Ih, $k = 651/T$ W m⁻¹ K⁻¹; Klinger 1980, *Science* 209, 271–272,
    gives $567/T$).
56. Plesa, A.-C. et al. 2018, "The thermal state and interior structure of
    Mars", *Geophysical Research Letters* 45, 12198–12209,
    [doi:10.1029/2018GL080728](https://doi.org/10.1029/2018GL080728).
57. Pollack, J. B. et al. 1996, "Formation of the giant planets by
    concurrent accretion of solids and gas", *Icarus* 124, 62–85,
    [doi:10.1006/icar.1996.0190](https://doi.org/10.1006/icar.1996.0190).
58. Porco, C. C. et al. 2006, "Cassini observes the active south pole of
    Enceladus", *Science* 311, 1393–1401,
    [doi:10.1126/science.1123013](https://doi.org/10.1126/science.1123013).
59. Roberts, J. H. 2015, "The fluffy core of Enceladus", *Icarus* 258,
    54–66,
    [doi:10.1016/j.icarus.2015.05.033](https://doi.org/10.1016/j.icarus.2015.05.033).
60. Rudolph, M. L. & Manga, M. 2009, "Fracture penetration in planetary
    ice shells", *Icarus* 199, 536–541,
    [doi:10.1016/j.icarus.2008.10.010](https://doi.org/10.1016/j.icarus.2008.10.010).
61. Rogers, L. A. 2015, "Most 1.6 Earth-radius planets are not rocky", *The
    Astrophysical Journal* 801, 41,
    [doi:10.1088/0004-637X/801/1/41](https://doi.org/10.1088/0004-637X/801/1/41).
62. Ruesch, O. et al. 2016, "Cryovolcanism on Ceres", *Science* 353,
    aaf4286,
    [doi:10.1126/science.aaf4286](https://doi.org/10.1126/science.aaf4286).
63. Schenk, P. M., McKinnon, W. B., Gwynn, D. & Moore, J. M. 2001, "Flooding
    of Ganymede's bright terrains by low-viscosity water-ice lavas",
    *Nature* 410, 57–60,
    [doi:10.1038/35059018](https://doi.org/10.1038/35059018).
64. Schubert, G., Anderson, J. D., Spohn, T. & McKinnon, W. B. 2004,
    "Interior composition, structure and dynamics of the Galilean
    satellites", in *Jupiter: The Planet, Satellites and Magnetosphere*,
    Cambridge University Press, 281–306.
65. Solomatov, V. S. & Moresi, L.-N. 2000, "Scaling of time-dependent
    stagnant lid convection: application to small-scale convection on
    Earth and other terrestrial planets", *Journal of Geophysical
    Research* 105, 21795–21817,
    [doi:10.1029/2000JB900197](https://doi.org/10.1029/2000JB900197).
66. Solomatov, V. S. 1995, "Scaling of temperature- and stress-dependent
    viscosity convection", *Physics of Fluids* 7, 266–274,
    [doi:10.1063/1.868624](https://doi.org/10.1063/1.868624).
67. Thorngren, D. & Fortney, J. J. 2018, "Bayesian analysis of hot-Jupiter
    radius anomalies", *The Astronomical Journal* 155, 214,
    [doi:10.3847/1538-3881/aaba13](https://doi.org/10.3847/1538-3881/aaba13).
68. Wagner, W., Riethmann, T., Feistel, R. & Harvey, A. H. 2011, "New
    equations for the sublimation pressure and melting pressure of H₂O ice
    Ih", *Journal of Physical and Chemical Reference Data* 40, 043103,
    [doi:10.1063/1.3657937](https://doi.org/10.1063/1.3657937).
69. Wahr, J. M., Zuber, M. T., Smith, D. E. & Lunine, J. I. 2006, "Tides on
    Europa, and the thickness of Europa's icy shell", *Journal of
    Geophysical Research* 111, E12005,
    [doi:10.1029/2006JE002729](https://doi.org/10.1029/2006JE002729).
70. Wright, J. T. et al. 2012, *The Astrophysical Journal* 753, 160,
    [doi:10.1088/0004-637X/753/2/160](https://doi.org/10.1088/0004-637X/753/2/160).
71. Zahnle, K., Schenk, P., Levison, H. & Dones, L. 2003, "Cratering rates
    in the outer Solar System", *Icarus* 163, 263–289,
    [doi:10.1016/S0019-1035(03)00048-4](https://doi.org/10.1016/S0019-1035(03)00048-4).
72. Zeng, L. et al. 2019, "Growth model interpretation of planet size
    distribution", *Proceedings of the National Academy of Sciences* 116,
    9723–9728,
    [doi:10.1073/pnas.1812905116](https://doi.org/10.1073/pnas.1812905116).

    The three DOIs above were checked against the publishers' pages; the
    DOIs of the tidal sources (Howett, Jackson, Kimura, Lainey, Wahr) and of
    the ice shell's (Hussmann, and the IAPWS ice papers Feistel &
    Wagner 2006 and Wagner et al. 2011) against their Crossref records; the
    $651/T$ conductivity is quoted as the ice-shell literature cites Petrenko
    & Whitworth, not checked in the book itself. Of the tidal figures,
    Jupiter's and Io's $k_2/Q$,
    Saturn's $1.59 \times 10^{-4}$ and Mars's $k_2$ and $Q$ match table 1 of
    Lainey 2016; Saturn's $2.3 \times 10^{-4}$, the planetary $Q$ of
    $10^{6.5}$ of Jackson et al. and Kimura's 10 to 50 mW/m² match their
    abstracts; Howett's 15.8 GW matches the abstract of Howett et al. 2011 and
    Wahr's $k_2$ of 0.25 was not checked in the paper itself. Of the
    resonance sources (#1371), Fuller, Luan &
    Quataert 2016's migration "comparable to the age of the solar system"
    was read in its eq. 1 and 12 (arXiv:1601.05804), and Lainey et al.
    2012's $(2.3 \pm 0.7) \times 10^{-4}$ matches its arXiv abstract and
    Lainey et al. 2020's values table 1 of its submitted version
    (arXiv:2006.06854); Meyer & Wisdom 2007 was read in full (eq. 15 and 17: 2.4
    and 1.1 GW for Saturn's $k_2/Q$ of $1.9 \times 10^{-5}$), Jacobson 2022 and
    Park et al. 2025 in part, and Lainey et al. 2009's Jupiter at $1.1 \times
    10^{-5}$ and Io's 0.015, and Magnanini et al. 2026, in their abstracts only
    (Lainey et al. 2009 gives no heat in watts; the 7.5e13 W of the Io tests is
    derived from its low k2/Q). The resonance sources' DOIs and page ranges were
    not checked. Rudolph &
    Manga's limits (2.5 km for Europa, 25 km for Enceladus, under 1 to
    3 MPa of tension) match their abstract; Manga & Wang 2007 is cited for
    its mechanism, its DOI and pages not checked. Of the
    figures quoted from papers, Marty's 1000 to 3000 ppm of water and up to
    500 ppm of carbon match the abstract; his 2 ppm of nitrogen (the abstract
    only says nitrogen is depleted by about an order of magnitude) and the
    "5 of 22 rocky planets" of Adibekyan et al. 2021 (22 comes from press
    reports of the paper) were not checked in the papers themselves. The
    DOIs of Goldreich 1965, Peale 1976, Yoder 1979, Anderson et al. 1998
    and 2001 (Io) and Iess et al. 2014 were checked against their
    Crossref records; their figures (Io's 20 % core of 5.15 g/cm³,
    Enceladus's 2.4 g/cm³ core) are quoted as the literature cites them.
73. Zeng, L., Sasselov, D. D. & Jacobsen, S. B. 2016, "Mass-radius
    relation for rocky planets based on PREM", *The Astrophysical Journal*
    819, 127,
    [doi:10.3847/0004-637X/819/2/127](https://doi.org/10.3847/0004-637X/819/2/127).

74. Acuña, L. et al. 2021, ice phases for interior models,
    [arXiv:2101.08172](https://arxiv.org/abs/2101.08172) (cross-check only).
75. Connelly, J. N. et al. 2012, *Science* 338, 651,
    [doi:10.1126/science.1226919](https://doi.org/10.1126/science.1226919)
    (abstract only).
76. Dye, S. T. 2012, "Geo-neutrinos and the radioactive power of the
    Earth", *Reviews of Geophysics* 50, RG3007,
    [arXiv:1111.6099](https://arxiv.org/abs/1111.6099).
77. Gao, P. & Stevenson, D. J. 2013, *Icarus* 226, 1185,
    [doi:10.1016/j.icarus.2013.07.034](https://doi.org/10.1016/j.icarus.2013.07.034).
78. Grasset, O., Schneider, J. & Sotin, C. 2009, *The Astrophysical
    Journal* 693, 722.
79. Haldemann, J. et al. 2020, "AQUA", water equation of state for
    planetary interiors, [arXiv:2009.10098](https://arxiv.org/abs/2009.10098).
80. Hakim, K. et al. 2018, *Icarus* 313, 61,
    [doi:10.1016/j.icarus.2018.05.005](https://doi.org/10.1016/j.icarus.2018.05.005).
81. Henning, W. G., O'Connell, R. J. & Sasselov, D. D. 2009, *The
    Astrophysical Journal* 707, 1000.
82. IAPWS R6-95(2018), R10-06(2009) and R14-08(2011): the IAPWS-95
    formulation for ordinary water, the Gibbs energy of ice Ih (Feistel &
    Wagner 2006) and the melting pressure curves (Wagner et al. 2011).
83. Journaux, B. et al. 2020, *Journal of Geophysical Research: Planets*
    125, e2019JE006176,
    [doi:10.1029/2019JE006176](https://doi.org/10.1029/2019JE006176).
84. Luque, R. & Pallé, E. 2022, *Science* 377, 1211,
    [doi:10.1126/science.abl7164](https://doi.org/10.1126/science.abl7164).
85. Margot, J.-L. et al. 2018, "Mercury's Internal Structure", in
    *Mercury: The View after MESSENGER*, Cambridge University Press,
    [arXiv:1806.02024](https://arxiv.org/abs/1806.02024) (eq. 19, the
    moment of inertia; section 5.3, the two-layer model); Margot, J.-L. et
    al. 2021, Venus's moment of inertia, *Nature Astronomy* 5, 676.
86. Moritz, H. 2000, "Geodetic Reference System 1980", *Journal of
    Geodesy* 74, 128 (read at second hand, see "Secondary and partial
    reads").
87. Nimmo, F., Primack, J., Faber, S. M., Ramirez-Ruiz, E. & Rieke, G.
    2020, radiogenic heating and planetary habitability,
    [arXiv:2011.04791](https://arxiv.org/abs/2011.04791).
88. Plotnykov, M. & Valencia, D. 2020, *Monthly Notices of the Royal
    Astronomical Society* 499, 932,
    [doi:10.1093/mnras/staa2615](https://doi.org/10.1093/mnras/staa2615).
89. Rodriguez-Mozos, J. M. & Moya, A. 2022, interior models of the
    Solar System bodies (PREM tables, Ganymede),
    [arXiv:2203.01065](https://arxiv.org/abs/2203.01065).
90. Seager, S., Kuchner, M., Hier-Majumder, C. A. & Militzer, B. 2007,
    *The Astrophysical Journal* 669, 1279.
91. Skinner, Pudritz & Cloutier 2026, core mass fractions of the
    terrestrial planets,
    [arXiv:2604.15304](https://arxiv.org/abs/2604.15304).
92. Unterborn, C. T. et al. 2016, *The Astrophysical Journal* 819, 32.
93. Valencia, D., O'Connell, R. J. & Sasselov, D. D. 2006, "Internal
    structure of massive terrestrial planets", *Icarus* 181, 545,
    [doi:10.1016/j.icarus.2005.11.021](https://doi.org/10.1016/j.icarus.2005.11.021).
94. Veeder, G. J. et al. 2004, *Icarus* 169, 264 (abstract only, via a
    search result).
95. Zeng, L. & Sasselov, D. 2013, "A detailed model grid for solid planets
    from 0.1 through 100 Earth masses",
    [arXiv:1301.0818](https://arxiv.org/abs/1301.0818).
96. Stixrude, L. & Lithgow-Bertelloni, C. 2005, thermodynamics of mantle
    minerals, as tabulated by Unterborn et al. (2016), Table 1.
97. Also, as named in the text and listed in the studies: Dziewonski &
    Anderson 1981 (PREM, through Rodriguez-Mozos & Moya 2022, Table 1),
    Williams 1994 and Williams et al. 2014, Konopliv et al. 2016
    (through Dehant et al. 2020, arXiv:1910.03899), Genova et al. 2019,
    Khan et al. 2023, Viswanathan et al. 2019, Shah et al. 2022, Lopes
    et al. 2023, and the NASA NSSDC and JPL fact sheets.

98. Brinkman, C. et al. 2024, re-fit of the core mass fractions of rocky
    planets, [arXiv:2409.08361](https://arxiv.org/abs/2409.08361), Tables 2
    and 3.
99. Celliers, P. M. et al. 2018, deuterium to 600 GPa, *Science* 361, 677,
     [doi:10.1126/science.aat0970](https://doi.org/10.1126/science.aat0970)
     (abstract).
100. Debras, F. & Chabrier, G. 2019, models of Jupiter's interior, *The
     Astrophysical Journal* 872,
     [arXiv:1901.05697](https://arxiv.org/abs/1901.05697).
101. Elkins-Tanton, L. T. & Seager, S. 2008, "Coreless terrestrial
     exoplanets", [arXiv:0808.1908](https://arxiv.org/abs/0808.1908).
102. Fortney, J. J., Marley, M. S. & Barnes, J. W. 2007, "Planetary radii
     across five orders of magnitude in mass and stellar insolation:
     application to transits", *The Astrophysical Journal* 659, 1661,
     [doi:10.1086/512120](https://doi.org/10.1086/512120)
     ([arXiv:astro-ph/0612671](https://arxiv.org/abs/astro-ph/0612671),
     v4), and the 25 tables of the author's page, as kept in
     [GIANTS.md](https://github.com/cyboooooorg/map-generator/blob/main/crates/science/data/GIANTS.md).
103. Hubbard, W. B. 2013, index-one polytrope of Jupiter, *The
     Astrophysical Journal* 768, 43,
     [doi:10.1088/0004-637X/768/1/43](https://doi.org/10.1088/0004-637X/768/1/43),
     Sect. III.3, Eqs. 61 and 62.
104. Izidoro, A. & Piani, L. 2022, "Origin of water in the terrestrial
     planets", [arXiv:2302.02674](https://arxiv.org/abs/2302.02674).
105. Lammer, H. et al. 2014, "Origin and loss of nebula-captured hydrogen
     envelopes from sub- to super-Earths in the habitable zone of Sun-like
     stars", *Monthly Notices of the Royal Astronomical Society*,
     [arXiv:1401.2765](https://arxiv.org/abs/1401.2765), Tables 1 to 3.
106. Marboeuf, U. et al. 2014, "From stellar nebula to planetesimals",
     *Astronomy & Astrophysics* 570, A35,
     [arXiv:1407.7271](https://arxiv.org/abs/1407.7271).
107. Morales, M. A. et al. 2010, liquid-liquid transition in hydrogen,
     *Proceedings of the National Academy of Sciences* 107, 12799,
     [doi:10.1073/pnas.1007309107](https://doi.org/10.1073/pnas.1007309107)
     (abstract).
108. Raymond, S. N., Quinn, T. & Lunine, J. I. 2007, *Astrobiology* 7,
     [arXiv:astro-ph/0510285](https://arxiv.org/abs/astro-ph/0510285),
     Table 1.
109. Rogers, J. G., Dorn, C., Raj, A., Schlichting, H. E. & Young, E. D.
     2024, "Most super-Earths have less than 3 % water",
     [arXiv:2409.17394](https://arxiv.org/abs/2409.17394) (abstract).
110. Stoekl, A. et al. 2015, atmospheres of Mars-mass planets,
     [arXiv:1505.06859](https://arxiv.org/abs/1505.06859) (abstract).
111. Thorngren, D. P., Fortney, J. J., Murray-Clay, R. A. & Lopez, E. D.
     2016, "The mass-metallicity relation for giant planets", *The
     Astrophysical Journal* 831, 64,
     [arXiv:1511.07854](https://arxiv.org/abs/1511.07854), Sect. V.1.
112. Wahl, S. M. et al. 2017, Jupiter's interior models, *Geophysical
     Research Letters* 44, 4649,
     [arXiv:1707.01997](https://arxiv.org/abs/1707.01997).
113. Wolfgang, A. & Lopez, E. 2015, envelope fractions of sub-Neptunes,
     [arXiv:1409.2982](https://arxiv.org/abs/1409.2982) (abstract).
114. Also, as named in the text and listed in the studies: Chen & Rogers
     2016 (arXiv:1603.06596), Helled et al. 2011 (arXiv:1010.5546), Lopez &
     Fortney 2014 (arXiv:1311.0329), Mankovich & Fuller 2021
     (arXiv:2104.13385), Turbet et al. 2020 and Aguichine et al. 2021 (steam
     worlds; entries 118 and 119), Guillot 1999, Unterborn et al. 2015
     (arXiv:1505.00280).
115. NASA Space Science Data Coordinated Archive, Jupiter Fact Sheet: mass
     1,898.13 x 10^24 kg and equatorial radius at 1 bar 71,492 km,
     <https://nssdc.gsfc.nasa.gov/planetary/factsheet/jupiterfact.html>,
     read 2026-11-23.
116. NASA Space Science Data Coordinated Archive, Saturn Fact Sheet: mass
     568.32 x 10^24 kg and equatorial radius at 1 bar 60,268 km,
     <https://nssdc.gsfc.nasa.gov/planetary/factsheet/saturnfact.html>,
     read 2026-11-23.
117. Turbet, M., Bolmont, E., Ehrenreich, D. et al. 2020, "Revised
     mass-radius relationships for water-rich rocky planets more
     irradiated than the runaway greenhouse limit", *A&A* 638, A41,
     [doi:10.1051/0004-6361/201937151](https://doi.org/10.1051/0004-6361/201937151),
     [arXiv:1911.08878](https://arxiv.org/abs/1911.08878) (v3 read in
     full, study 26).
118. Aguichine, A., Mousis, O., Deleuil, M. & Marcq, E. 2021,
     "Mass-radius relationships for irradiated ocean planets", *ApJ*
     914, 84,
     [doi:10.3847/1538-4357/abfa99](https://doi.org/10.3847/1538-4357/abfa99),
     [arXiv:2105.01102](https://arxiv.org/abs/2105.01102) (read, study
     26).
119. Mougeot, X. 2025, "Decay data evaluation of ⁴⁰K", DDEP, poster at
     ICRM 2025, HAL cea-05087440 (read): the half-life of potassium-40,
     1.2522(27) Gyr, and its branches (study 29 of the Wiki, issue #694).
120. Mougeot, X. et al. 2026, *Metrologia* 63, 019001,
     [doi:10.1088/1681-7575/ae3733](https://dx.doi.org/10.1088/1681-7575/ae3733),
     the DDEP evaluation of ⁴⁰K as the LNE-LNHB table publishes it
     (*Table de Radionucléides*, ⁴⁰K, 2025, read on lnhb.fr, which asks
     to be cited so; the paper itself was not read): the branches, the
     mean β⁻ and β⁺ energies, the 1460.851 keV transition and the decay
     constant 17.541e-18 /s, for potassium's heat per kilogram.
121. CIAAW, standard atomic weight of potassium, 39.0983(1) (ciaaw.org,
     read for study 29).
122. Tiesinga et al. 2021, "CODATA recommended values of the
     fundamental physical constants: 2018", *Rev. Mod. Phys.* 93,
     025010: the elementary charge and the electron's mass energy.
123. Naumenko et al. 2013, *Geochim. Cosmochim. Acta* 122, 353:
     ⁴⁰K, 0.011668 % of potassium's atoms (as the DDEP evaluation of
     2025 takes it).
124. Haisch, K. E., Lada, E. A. & Lada, C. J. 2001, "Disk frequencies and
     lifetimes in young clusters", *ApJ* 553, L153,
     [doi:10.1086/320685](https://doi.org/10.1086/320685),
     [arXiv:astro-ph/0104347](https://arxiv.org/abs/astro-ph/0104347) (read,
     study 31).
125. Mamajek, E. E. 2009, "Initial conditions of planet formation: lifetimes
     of primordial disks", *AIP Conference Proceedings* 1158,
     [doi:10.1063/1.3215910](https://doi.org/10.1063/1.3215910),
     [arXiv:0906.5011](https://arxiv.org/abs/0906.5011) (read, study 31).
126. Fedele, D., van den Ancker, M. E., Henning, Th., Jayawardhana, R. &
     Oliveira, J. M. 2010, "Timescale of mass accretion in pre-main-sequence
     stars", *A&A* 510, A72,
     [doi:10.1051/0004-6361/200912810](https://doi.org/10.1051/0004-6361/200912810),
     [arXiv:0911.3320](https://arxiv.org/abs/0911.3320) (abstract, study
     31).
127. Ribas, Á., Bouy, H. & Merín, B. 2015, "Protoplanetary disk lifetimes vs
     stellar mass and possible implications for giant planet populations",
     *A&A* 576, A52,
     [doi:10.1051/0004-6361/201424846](https://doi.org/10.1051/0004-6361/201424846),
     [arXiv:1502.00631](https://arxiv.org/abs/1502.00631) (read, study 31).
128. Pfalzner, S., Dincer, F., van der Marel, N. & Wagner, F. W. 2026, "Disc
     lifetime distribution as a function of the mass of host star", *ApJ*
     (accepted), Table 2,
     [arXiv:2604.25277](https://arxiv.org/abs/2604.25277) (read, study 31).
129. Kenyon, S. J. & Bromley, B. C. 2006, "Terrestrial planet formation. I.
     The transition from oligarchic growth to chaotic growth", *AJ* 131,
     1837, [doi:10.1086/499807](https://doi.org/10.1086/499807),
     [arXiv:astro-ph/0503568](https://arxiv.org/abs/astro-ph/0503568) (read,
     study 31).
130. Kokubo, E. & Genda, H. 2010, "Formation of terrestrial planets from
     protoplanets under a realistic accretion condition", *ApJL* 714, L21,
     Table 1,
     [doi:10.1088/2041-8205/714/1/L21](https://doi.org/10.1088/2041-8205/714/1/L21),
     [arXiv:1003.4384](https://arxiv.org/abs/1003.4384) (read, study 31).
131. Raymond, S. N., Scalo, J. & Meadows, V. S. 2007, "A decreased
     probability of habitable planet formation around low-mass stars",
     *ApJ* 669, 606, § 3.2 and Fig. 5,
     [doi:10.1086/521587](https://doi.org/10.1086/521587),
     [arXiv:0707.1711](https://arxiv.org/abs/0707.1711) (read, study 31).
132. Raymond, S. N., Kokubo, E., Morbidelli, A., Morishima, R. & Walsh, K.
     J. 2014, "Terrestrial planet formation at home and abroad", *Protostars
     and Planets VI*,
     [doi:10.2458/azu_uapress_9780816531240-ch026](https://doi.org/10.2458/azu_uapress_9780816531240-ch026),
     [arXiv:1312.1689](https://arxiv.org/abs/1312.1689) (read, study 31;
     Kleine et al. 2009 and Dauphas & Pourmand 2011 as quoted there).
133. Jacobson, S. A. et al. 2014, "Highly siderophile elements in Earth's
     mantle as a clock for the Moon-forming impact", *Nature* 508, 84,
     [doi:10.1038/nature13172](https://doi.org/10.1038/nature13172),
     [arXiv:1504.01421](https://arxiv.org/abs/1504.01421) (read, study 31).
134. Lammer, H. et al. 2020, "Loss and fractionation of noble gas isotopes
     and moderately volatile elements from planetary embryos and early
     Venus, Earth and Mars", *Space Science Reviews* 216, 74,
     [doi:10.1007/s11214-020-00701-x](https://doi.org/10.1007/s11214-020-00701-x),
     [arXiv:2011.01064](https://arxiv.org/abs/2011.01064) (read, study 31).
135. Lammer, H., Brasser, R., Johansen, A., Scherf, M. & Leitzinger, M.
     2021, "Formation of Venus, Earth and Mars: constrained by isotopes",
     *Space Science Reviews* 217, 7,
     [doi:10.1007/s11214-020-00778-4](https://doi.org/10.1007/s11214-020-00778-4),
     [arXiv:2102.06173](https://arxiv.org/abs/2102.06173) (read, study 31).
136. Lee, E. J. & Connors, N. J. 2021, "Primordial radius gap and
     potentially broad core mass distributions of super-Earths and
     sub-Neptunes", *ApJ* 908, 32,
     [doi:10.3847/1538-4357/abd6c7](https://doi.org/10.3847/1538-4357/abd6c7),
     [arXiv:2008.01105](https://arxiv.org/abs/2008.01105) (read, study 31).
137. Owen, J. E. & Wu, Y. 2017, "The evaporation valley in the Kepler
     planets", *ApJ* 847, 29, § 3.3, § 4.7,
     [doi:10.3847/1538-4357/aa890a](https://doi.org/10.3847/1538-4357/aa890a),
     [arXiv:1705.10810](https://arxiv.org/abs/1705.10810) (read, study 31).
138. Neil, A. R. & Rogers, L. A. 2020, "A joint mass-radius-period
     distribution of exoplanets", *ApJ* 891, 12, Table 1,
     [doi:10.3847/1538-4357/ab6a92](https://doi.org/10.3847/1538-4357/ab6a92),
     [arXiv:1911.03582](https://arxiv.org/abs/1911.03582) (read, study 31).
139. Izidoro, A., Schlichting, H. E., Isella, A. et al. 2022, "The exoplanet
     radius valley from gas-driven planet migration and breaking of resonant
     chains", *ApJL* 939, L19,
     [doi:10.3847/2041-8213/ac990d](https://doi.org/10.3847/2041-8213/ac990d),
     [arXiv:2210.05595](https://arxiv.org/abs/2210.05595) (read, study 31).
140. Cloutier, R. & Menou, K. 2020, "Evolution of the radius valley around
     low mass stars from Kepler and K2", *AJ* 159, 211, Table 6,
     [doi:10.3847/1538-3881/ab8237](https://doi.org/10.3847/1538-3881/ab8237),
     [arXiv:1912.02170](https://arxiv.org/abs/1912.02170) (abstract and §
     6.2 and Table 6, study 31).
141. Lammer, H., Leitzinger, M., Scherf, M. et al. 2020b, "Constraining the
     early evolution of Venus and Earth through atmospheric Ar, Ne isotope
     and bulk K/U ratios", *Icarus* 339, 113551,
     [doi:10.1016/j.icarus.2019.113551](https://doi.org/10.1016/j.icarus.2019.113551)
     (record only, as Lammer et al. 2021 quote it, study 31).
142. Carr, M. H. & Head, J. W. 2015, "Martian surface/near-surface water
     inventory: sources, sinks, and changes with time", *Geophysical
     Research Letters* 42, 726–732,
     [doi:10.1002/2014GL062464](https://doi.org/10.1002/2014GL062464)
     (abstract, as study 22 reads it; not reached by study 27).
143. Mazeh, T., Holczer, T. & Faigler, S. 2016, "Dearth of short-period
     Neptunian exoplanets", *Astronomy & Astrophysics* 589, A75,
     [doi:10.1051/0004-6361/201528065](https://doi.org/10.1051/0004-6361/201528065),
     [arXiv:1602.07843](https://arxiv.org/abs/1602.07843).
144. Helled, R., Nettelmann, N. & Guillot, T. 2020, "Uranus and Neptune:
     origin, evolution and internal structure", *Space Science Reviews*
     216, 38,
     [doi:10.1007/s11214-020-00660-3](https://doi.org/10.1007/s11214-020-00660-3),
     [arXiv:1909.04891](https://arxiv.org/abs/1909.04891).
145. Kuskov, O. L. & Kronrod, V. A. 2005, Europa's share of ice and water,
     as quoted in "Icy worlds: moons and dwarf planets",
     [arXiv:2511.18776](https://arxiv.org/abs/2511.18776) (search summary,
     study 27).
146. Dawson, R. I. & Johnson, J. A. 2018, "Origins of hot Jupiters",
     *Annual Review of Astronomy and Astrophysics* 56, 175–221,
     [doi:10.1146/annurev-astro-081817-051853](https://doi.org/10.1146/annurev-astro-081817-051853),
     preprint [arXiv:1801.06117](https://arxiv.org/abs/1801.06117).
147. Wang, H. S., Lineweaver, C. H. & Ireland, T. R. 2018, *Icarus* 299,
     460,
     [doi:10.1016/j.icarus.2017.08.024](https://doi.org/10.1016/j.icarus.2017.08.024):
     Earth's core mass fraction, 0.325, as Plotnykov & Valencia 2020 quote
     it ("the Earth (cmf = 0.325 Wang et al. (2018))", with their
     Figure 4; read in arXiv:2010.06480).
148. Stähler, S. C. et al. 2021, "Seismic detection of the martian core",
     *Science* 373, 443,
     [doi:10.1126/science.abi7730](https://doi.org/10.1126/science.abi7730):
     a core of radius 1830 ± 40 km and mean density 5.7 to 6.3 g/cm³
     (abstract read).
149. McCubbin, F. M. et al. 2016, "Heterogeneous distribution of H2O in
     the Martian interior", *Meteoritics & Planetary Science* 51, 2036,
     [doi:10.1111/maps.12639](https://doi.org/10.1111/maps.12639):
     mantle sources of 14 to 73 ppm H₂O and a crust of about 1400 ppm, a
     229 m global layer, from the samples without crustal contamination
     (read in its GSA 2016 abstract,
     [NTRS 20160011250](https://ntrs.nasa.gov/citations/20160011250)).
150. Khan, A. et al. 2023, "Evidence for a liquid silicate layer atop
     the Martian core", *Nature* 622, 718,
     [doi:10.1038/s41586-023-06586-4](https://doi.org/10.1038/s41586-023-06586-4):
     a core of radius 1675 ± 30 km and density 6.65 ± 0.1 g/cm³ under a
     molten silicate layer 150 ± 15 km thick, 0.204 (0.19 to 0.22) of
     Mars's mass (derived; abstract read). `MARS_CORE_MASS_FRACTION`
     takes the 0.21 that Skinner et al. 2026 (entry 92) quote from it.
151. Samuel, H. et al. 2023, "Geophysical evidence for an enriched molten
     silicate layer above Mars's core", *Nature* 622, 712,
     [doi:10.1038/s41586-023-06601-8](https://doi.org/10.1038/s41586-023-06601-8):
     a core of radius 1650 ± 20 km and density 6.5 g/cm³, 0.19 of Mars's
     mass (abstract read).
152. Silber, E. A. & Johnson, B. C. 2017, "Impact crater morphology and
     the structure of Europa's ice shell", *Journal of Geophysical
     Research: Planets* 122, 2685–2701,
     [doi:10.1002/2017JE005456](https://doi.org/10.1002/2017JE005456)
     ([arXiv:1711.08997](https://arxiv.org/abs/1711.08997), abstract and
     full text read): an 8 km conductive shell fits Europa's
     depth-diameter trend and gives craters of 17 km; Turtle & Pierazzo
     2001 (*Science* 294, 1326), read only through it: a shell under 3
     to 4 km keeps no central peaks.
153. Schenk, P. M. 2002, "Thickness constraints on the icy shells of the
     Galilean satellites from a comparison of crater shapes", *Nature*
     417, 419–421, [doi:10.1038/417419a](https://doi.org/10.1038/417419a)
     (abstract read): Europa's transitions at about 4 and 8 km, warm ice
     at 7 to 8 km.
154. Bland, M. T. et al. 2016, "Composition and structure of the shallow
     subsurface of Ceres revealed by crater morphology", *Nature
     Geoscience* 9, 538–542,
     [doi:10.1038/ngeo2743](https://doi.org/10.1038/ngeo2743) (abstract,
     rheology paragraph and Methods read): at most 30 to 40 % ice by
     volume in Ceres's shallow crust, whose craters stay several km deep.
155. Durham, W. B., Kirby, S. H. & Stern, L. A. 1992, "Effects of
     dispersed particulates on the rheology of water ice at planetary
     conditions", *Journal of Geophysical Research* 97, 20883–20897,
     [doi:10.1029/92JE02326](https://doi.org/10.1029/92JE02326) (abstract
     read): particles stiffen ice from a tenth of the volume.
156. Robbins, S. J. & Hynek, B. M. 2012, "A new global database of Mars
     impact craters ≥1 km: 2. Global crater properties and regional
     variations of the simple-to-complex transition diameter", *Journal
     of Geophysical Research* 117, E06001,
     [doi:10.1029/2011JE003967](https://doi.org/10.1029/2011JE003967)
     (abstract read): Mars's transition depends on the terrain and is
     attributed to ground ice.
157. Léger, A. et al. 2004, "A new family of planets? 'Ocean-Planets'",
     *Icarus* 169, 499–504
     ([arXiv:astro-ph/0308324](https://arxiv.org/abs/astro-ph/0308324),
     abstract read): ocean planets defined without a water fraction.
158. Hauck, S. A. et al. 2013, "The curious case of Mercury's internal
     structure", *Journal of Geophysical Research: Planets* 118, 1204,
     [doi:10.1002/jgre.20091](https://doi.org/10.1002/jgre.20091) (its
     abstract's core radius and density).
159. Lee, E. J. 2019, "The Boundary between Gas-rich and Gas-poor
     Planets", *The Astrophysical Journal* 878, 36,
     [arXiv:1904.10470](https://arxiv.org/abs/1904.10470) (abstract,
     § 5 and § 6).
160. Petigura, E. A. et al. 2017, "Four Sub-Saturns with Dissimilar
     Densities: Windows into Planetary Cores and Envelopes", *The
     Astronomical Journal* 153, 142,
     [arXiv:1702.00013](https://arxiv.org/abs/1702.00013) (Table 7,
     § 5.2 and § 5.3).
161. Nettelmann, N., Kramm, U., Redmer, R. & Neuhäuser, R. 2010,
     "Interior structure models of GJ 436b", *Astronomy & Astrophysics*
     523, A26, [arXiv:1002.4447](https://arxiv.org/abs/1002.4447) (§ 3.1).
162. Rosenthal, L. J. et al. 2023, California Legacy Survey IV,
     [arXiv:2310.08707](https://arxiv.org/abs/2310.08707) (p. 2, the
     lower mass of a giant).
163. Wiki study 64, [Neptunes above 20 Earth
     masses](https://github.com/cyboooooorg/map-generator/wiki/64-neptunes-above-twenty-earth-masses).
164. Baraffe, I., Chabrier, G. & Barman, T. 2008, "Structure and
     evolution of super-Earth to super-Jupiter exoplanets. I. Heavy
     element enrichment in the interior", *Astronomy & Astrophysics* 482,
     315–332,
     [doi:10.1051/0004-6361:20079321](https://doi.org/10.1051/0004-6361:20079321)
     ([arXiv:0802.1810](https://arxiv.org/abs/0802.1810)), § 7, and the
     irradiated tracks of the first author's
     [PLANET08 page](https://perso.ens-lyon.fr/isabelle.baraffe/PLANET08/),
     as kept in
     [GIANTS.md](https://github.com/cyboooooorg/map-generator/blob/main/crates/science/data/GIANTS.md).
165. Müller, S. & Helled, R. 2021, "Synthetic evolution tracks of giant
     planets", *Monthly Notices of the Royal Astronomical Society* 507,
     2094, [arXiv:2108.00949](https://arxiv.org/abs/2108.00949) (the
     bounds of planetsynth, read in its code).
166. Wiki study 73, [Metal-rich giants after the
     escape](https://github.com/cyboooooorg/map-generator/wiki/73-metal-rich-giants-after-escape):
     the grids searched, the overlap with Fortney et al. 2007 and the
     join.
167. Unterborn, C. T., Foley, B. J., Desch, S. J. et al. 2022, "Mantle
     degassing lifetimes through galactic time and the maximum age
     stagnant-lid rocky exoplanets can support temperate climates",
     arXiv:2204.04243 (read): potassium held at Earth's, its planetary
     share not constrained by the star.
168. Wiki study 76, [Potassium in the radiogenic
     draw](https://github.com/cyboooooorg/map-generator/wiki/76-potassium-in-the-radiogenic-draw):
     the sources on potassium's spread, the heat at the draw's ends with
     and without it, and the options weighed (#1092).
169. Vinet, P., Ferrante, J., Rose, J. H. & Smith, J. R. 1987,
     "Compressibility of solids", *Journal of Geophysical Research* 92,
     9319,
     [doi:10.1029/JB092iB09p09319](https://doi.org/10.1029/JB092iB09p09319):
     the universal equation of state, as Seager et al. 2007 (entry 91)
     write it, eq. 4.
170. Shibley, N. C. & Goodman, J. C. 2023,
     [arXiv:2309.16821](https://arxiv.org/abs/2309.16821) (eq. 3 read):
     the viscosity as stress over strain rate, for the viscosity factor
     (#537).
171. Hammond, N. P., Barr, A. C. & Parmentier, E. M. 2016,
     [arXiv:1606.04840](https://arxiv.org/abs/1606.04840) (section 2.3,
     eq. 3 read): the stagnant-lid onset 20.9 as Solomatov 1995 gives it.
172. Kisvárdai, R. et al. 2023,
     [arXiv:2308.06006](https://arxiv.org/abs/2308.06006) (read for its
     40 MPa and 16 % porosity at Enceladus's centre).
173. Bland, M. T., Showman, A. P. & Tobie, G. 2008, "The production of
     Ganymede's magnetic field", *Icarus* 198, 384–399,
     [doi:10.1016/j.icarus.2008.07.011](https://doi.org/10.1016/j.icarus.2008.07.011)
     (table 3 and eqs. 9-11 read): the stagnant-lid coefficient 0.53 of
     Solomatov & Moresi 2000 and the diffusion-creep constant of ice
     (#537).
174. Chua, B. H. et al. 2023, "Low-temperature specific heat capacity of
     water–ammonia mixtures down to the eutectic", *ACS Earth and Space
     Chemistry* 7, 1971–1979,
     [doi:10.1021/acsearthspacechem.3c00091](https://doi.org/10.1021/acsearthspacechem.3c00091)
     (table 1 read): measured liquidus points of the water–ammonia
     system at 1 bar, the check of the liquidus (#537).
175. Tjoa, J., Mueller, M. & van der Tak, F. F. S. 2020,
     "The subsurface habitability of small, icy exomoons", *Astronomy &
     Astrophysics*, [arXiv:2003.09231](https://arxiv.org/abs/2003.09231):
     the eutectic of Leliwa-Kopystyński et al. 2002, 176.2 K at 32.6 % of
     ammonia (#537).
176. Barr, A. C. & Pappalardo, R. T. 2005, "Onset of convection in the
     icy Galilean satellites: Influence of rheology", *Journal of
     Geophysical Research: Planets* 110, E12005,
     [doi:10.1029/2004JE002371](https://doi.org/10.1029/2004JE002371)
     (abstract read): no convection in their ice I shells with grains
     over 2 cm (#535).
177. Čadek, O. et al. 2019, "Long-term stability of Enceladus' uneven
     ice shell", *Icarus* 319, 476–484,
     [doi:10.1016/j.icarus.2018.10.003](https://doi.org/10.1016/j.icarus.2018.10.003)
     (abstract read): the shell is in steady state only for a viscosity
     at the melting point of at least 3 × 10¹⁴ Pa s, diffusion creep
     with grains of 1 mm or more (#535).
178. Nimmo, F., Neveu, M. & Howett, C. 2023, "Origin and evolution of
     Enceladus's tidal dissipation", *Space Science Reviews* 219, 57,
     [doi:10.1007/s11214-023-01007-4](https://doi.org/10.1007/s11214-023-01007-4):
     theory suggests the host raises no torque on the outer moon (sect.
     3.1); with none on Dione the pair gives 130 to 350 GW, with Saturn's
     torque on both 7 GW (table 1); best guess about 50 GW (#536).
179. Miles, G. et al. 2025, "Endogenic heat at Enceladus' north pole",
     *Science Advances* 11 (PMC12594170): a shell of 20 to 23 km at the
     north pole, a loss bound of 54 GW, and Park et al. 2024's 18 GW low
     end and 27 to 33 km mean shell, as quoted there (#536).
180. Park, R. S. et al. 2024, *Journal of Geophysical Research: Planets*
     129, e2023JE008054, as quoted by Miles et al. 2025 (entry 179) for
     #536; its abstract was read for #1407 (entry 212).
181. Petricca, F., Vance, S. D., Parisi, M. et al. 2025, "Titan's strong
     tidal dissipation precludes a subsurface ocean", *Nature* 648,
     556–561,
     [doi:10.1038/s41586-025-09818-x](https://doi.org/10.1038/s41586-025-09818-x):
     Titan's core, 2026 km at 2591 kg/m³, iron-free and hydrated; the
     paper fits Titan without a global ocean (#534, study 89).
182. Iess, L., Jacobson, R. A., Ducci, M. et al. 2012, "The Tides of Titan",
     *Science* 337, 457–459,
     [doi:10.1126/science.1219631](https://doi.org/10.1126/science.1219631):
     the tidal Love number that implies Titan's ocean (#534).
183. Lodders, K. 2021, "Relative atomic solar system abundances, mass
     fractions, and atomic masses of the elements and their isotopes,
     composition of the solar photosphere, and compositions of the
     major chondritic meteorite groups", *Space Science Reviews* 217,
     44, Table 1 (read): U, Th and K of the L and LL chondrites.
184. Kuskov, O. L. & Kronrod, V. A. 2006, COSPAR2006-A-00761 (abstract
     read): the rock-iron cores of Io, Europa, Ganymede and Callisto
     close to L/LL chondrites; Callisto's radiogenic flux, 3.3 to
     3.7 mW/m².
185. Kronrod, V. A., Dunaeva, A. N., Gudkova, T. V. & Kuskov, O. L. 2020,
     *Solar System Research* 54, 405,
     [doi:10.1134/S0038094620050044](https://doi.org/10.1134/S0038094620050044)
     (abstract read): Titan's rock of L/LL type.
186. Nimmo, F., Lunine, J., Zahnle, K. & Stixrude, L. 2024, *The Planetary
     Science Journal* 5, 109,
     [doi:10.3847/PSJ/ad3b93](https://doi.org/10.3847/PSJ/ad3b93)
     (section 3 read): potassium stays chondritic beyond 10 au.
187. Wiki study 94, [The chondritic rock of
     moons](https://github.com/cyboooooorg/map-generator/wiki/94-chondritic-rock-of-moons)
     (#1354): the abundances, the heat per kilogram and the checks.
188. Saur, J. et al. 2015, *Journal of Geophysical Research: Space
     Physics* 120, 1715,
     [doi:10.1002/2014JA020778](https://doi.org/10.1002/2014JA020778)
     (not read, cited by the test of the asked Ganymede): Ganymede's
     ocean under about 150 km of ice.
189. Levin, S. M. et al. 2025, "Europa's ice thickness and subsurface
     structure characterized by the Juno microwave radiometer", *Nature
     Astronomy* 10, 84,
     [doi:10.1038/s41550-025-02718-0](https://doi.org/10.1038/s41550-025-02718-0)
     (read, Methods excepted): a conductive shell of 29 ± 10 km, 15 to
     35 mW/m².
190. Howell, S. M. 2021, "The likely thickness of Europa's icy shell",
     *The Planetary Science Journal* 2, 129,
     [doi:10.3847/PSJ/abfe10](https://doi.org/10.3847/PSJ/abfe10)
     (read, abstract and summary): 23 to 47 km in all.
191. Wakita, S. et al. 2024, "Multiring basin formation constrains
     Europa's ice shell thickness", *Science Advances* 10, eadj8455,
     [doi:10.1126/sciadv.adj8455](https://doi.org/10.1126/sciadv.adj8455)
     (read in part): over 20 km in all, a lid of 6 to 8 km.
192. Hussmann, H., Spohn, T. & Wieczerkowski, K. 2002, "Thermal
     equilibrium states of Europa's ice shell: implications for internal
     ocean thickness and surface heat flow", *Icarus* 156, 143–151,
     [doi:10.1006/icar.2001.6776](https://doi.org/10.1006/icar.2001.6776)
     (read, abstract): around 30 km at around 20 mW/m².
193. Wiki study 98, [Europa's ice
     shell](https://github.com/cyboooooorg/map-generator/wiki/98-europas-ice-shell)
     (#1394): the sources compared and the calibration.
194. Lainey, V., Zannoni, M., Robert, V. & Guillot, T. 2025,
     "Quantification of tides in giant planets from observations", *Space
     Science Reviews* 221, 93,
     [doi:10.1007/s11214-025-01209-y](https://doi.org/10.1007/s11214-025-01209-y)
     (read in part, arXiv:2603.01796): the giants' values compared.
195. Jacobson, R. A. 2022, "The orbits of the main Saturnian satellites,
     the Saturnian system gravity field, and the orientation of Saturn's
     pole", *The Astronomical Journal* 164, 199,
     [doi:10.3847/1538-3881/ac90c9](https://doi.org/10.3847/1538-3881/ac90c9)
     (read in part): Saturn's $k_2/Q$ at Titan's frequency
     $(3.13 \pm 0.31) \times 10^{-4}$, and a torque at Dione's.
196. Barnes, J. W. & O'Brien, D. P. 2002, "Stability of satellites around
     close-in extrasolar giant planets", *The Astrophysical Journal* 575,
     1087, [doi:10.1086/341477](https://doi.org/10.1086/341477)
     (section 3.1 read, arXiv:astro-ph/0205035): a $Q$ independent of the
     tide's frequency.
197. Wiki study 99, [The two k2/Q of a giant
     planet](https://github.com/cyboooooorg/map-generator/wiki/99-host-tidal-dissipation)
     (#1395): the sources compared and the counts.
198. Magnanini, A. et al. 2026, *Astronomy & Astrophysics* 708, A369,
     [doi:10.1051/0004-6361/202557884](https://doi.org/10.1051/0004-6361/202557884)
     (read, abstract): confirms a low $Q$ for Saturn.
199. Park, R. S. et al. 2025, *Nature* 638, 69,
     [doi:10.1038/s41586-024-08442-5](https://doi.org/10.1038/s41586-024-08442-5)
     (read in part): Io's $k_2/Q$ of $0.0109 \pm 0.0054$ from Juno.
200. Wiki study 100, [The sources of the resonance
     heat](https://github.com/cyboooooorg/map-generator/wiki/100-resonance-heat-sources)
     (#1398): the sources compared.
201. Quick, L. C. & Marsh, B. D. 2015, "Constraining the thickness of
     Europa's water–ice shell: Insights from tidal dissipation and
     conductive cooling", *Icarus* 253, 16–24,
     [doi:10.1016/j.icarus.2015.02.016](https://doi.org/10.1016/j.icarus.2015.02.016)
     (read in part, the section on tidal heat): $k_2$ 0.25 over an assumed
     $Q$ of about 100, about 1 TW.
202. Downey, B. G. & Nimmo, F. 2025, "Titan's spin state as a constraint
     on tidal dissipation", *Science Advances* 11, eadl4741,
     [doi:10.1126/sciadv.adl4741](https://doi.org/10.1126/sciadv.adl4741)
     (read in part, PMC11797539): Titan's $k_2/Q$, 0.058 to 0.12.
203. Downey, B. G., Nimmo, F. & Matsuyama, I. 2020, "Inclination damping
     on Callisto", *Monthly Notices of the Royal Astronomical Society* 499,
     40–51, [doi:10.1093/mnras/staa2802](https://doi.org/10.1093/mnras/staa2802)
     (read in part, arXiv:2009.05002): the $k_2/Q$ that their scenario fits,
     0.045 for Callisto and 0.0025 for Ganymede.
204. Beuthe, M. 2015, "Tides on Europa: the membrane paradigm", *Icarus*
     248, 109–134,
     [doi:10.1016/j.icarus.2014.10.027](https://doi.org/10.1016/j.icarus.2014.10.027)
     (read in part, arXiv:1410.4735): the tidal response of a thin
     viscoelastic shell over an ocean.
205. Wiki study 102, [One k2/Q for every icy
     body](https://github.com/cyboooooorg/map-generator/wiki/102-icy-tidal-response)
     (#1494): the sources compared, the calibration and what it moves.
206. Gomes, S. R. A. & Correia, A. C. M. 2024, "Dynamical evolution of the
     Uranian satellite system I. From the 5/3 Ariel-Umbriel mean motion
     resonance to the present", preprint
     [arXiv:2403.17896](https://arxiv.org/abs/2403.17896) (introduction, table
     1 and the section on eccentricity damping read). The eccentricities of
     Uranus's regular moons, and the time tides are expected to take to damp
     Ariel's.
207. Wiki study 108, [Titan's tidal
     dissipation](https://github.com/cyboooooorg/map-generator/wiki/108-titan-tidal-dissipation)
     (#1512): the measurements of Titan's tide and of high-pressure ice, and
     why the model keeps one icy $k_2/Q$.
208. Ahrens, C. et al., "Physical Chemistry and Thermal Evolution of Ices at
     Ganymede", chapter 2.6, author manuscript, [NTRS
     20210014758](https://ntrs.nasa.gov/citations/20210014758) (the section on
     viscosity read): the measurements of Sotin et al. 1985 on ice VI,
     extrapolated to the stresses of convection, and the higher viscosities of
     Durham et al. 1996.
209. Noguchi, N. & Okuchi, T. 2020, "Rheological property of H2O ice VI
     inferred from its self-diffusion: Implications for the mantle dynamics of
     large icy bodies", *Icarus* 335, 113401,
     [doi:10.1016/j.icarus.2019.113401](https://doi.org/10.1016/j.icarus.2019.113401)
     (read in the author manuscript).
210. Beuthe, M., Rivoldini, A. & Trinh, A. 2016, "Enceladus's and Dione's
     floating ice shells supported by minimum stress isostasy", *Geophys. Res.
     Lett.* 43 (19),
     [doi:10.1002/2016GL070650](https://doi.org/10.1002/2016GL070650),
     [arXiv:1610.00548](https://arxiv.org/abs/1610.00548) (abstract read): a
     shell of 23 ± 4 km, 7 ± 4 km at the south pole.
211. Cascioli, G., Petricca, F., Mazarico, E. et al. 2026, "Updated Interior
     Structure of Callisto From a Reanalysis of Galileo Data", *Geophysical
     Research Letters* 53, e2025GL120812,
     [doi:10.1029/2025GL120812](https://doi.org/10.1029/2025GL120812)
     (not opened; read in search extracts).
212. Park, R. S. et al. 2024, "The Global Shape, Gravity Field, and Libration of
     Enceladus", *Journal of Geophysical Research: Planets* 129, e2023JE008054,
     [doi:10.1029/2023JE008054](https://doi.org/10.1029/2023JE008054)
     (abstract read).
213. Nimmo, F. et al. 2026, *Space Science Reviews* 222, 50, Table 1 and
     section 2 (read): the radii and moments of the Galilean moons.

Entry 148 was read in Plotnykov & Valencia 2020 (entry 89). The values,
tables and pages read for entries 143 to 147 are in
[27-life-and-class-audit (Wiki)](https://github.com/cyboooooorg/map-generator/wiki/27-life-and-class-audit)
and, for Carr & Head 2015,
[22-surface-water (Wiki)](https://github.com/cyboooooorg/map-generator/wiki/22-surface-water).

The values, tables and pages read for entries 125 to 142 are in
[31-late-formation-audit (Wiki)](https://github.com/cyboooooorg/map-generator/wiki/31-late-formation-audit),
which says, for each number, the page it was read on or how it was
derived.

The values, tables and pages read for entries 99 to 115 are in the
[draw bounds](https://github.com/cyboooooorg/map-generator/blob/main/docs/superpowers/studies/2026-11-21-planet-model-2a/draw-bounds.md)
and
[giants and envelopes](https://github.com/cyboooooorg/map-generator/blob/main/docs/superpowers/studies/2026-11-21-planet-model-2a/giants-and-envelopes.md)
studies, which say, for each number, whether it was read in the paper or
computed from what was read.

The values, tables and pages read for each source of the integrated
interior and heat (entries 75 to 98) are in the studies
([equations of state](https://github.com/cyboooooorg/map-generator/blob/main/docs/superpowers/studies/2026-11-21-planet-interior/equations-of-state.md),
[core and dynamo](https://github.com/cyboooooorg/map-generator/blob/main/docs/superpowers/studies/2026-11-21-planet-interior/core-and-dynamo.md),
[heat and composition](https://github.com/cyboooooorg/map-generator/blob/main/docs/superpowers/studies/2026-11-21-planet-interior/heat-and-composition.md))
and the
[prototype report](https://github.com/cyboooooorg/map-generator/blob/main/docs/superpowers/studies/2026-11-21-planet-interior/prototype-report.md);
their source tables say how much of each paper was read.

## See also

- [What is the habitable zone?](habitable-zone.md): the zone whose planets
  this model sizes.
- [Why does a world always show the same face to its
  host?](tidal-locking.md): the system's age, now drawn, sets how far
  locking has gone.
- [docs/superpowers/specs/2026-11-11-physical-planet-model-design.md](https://github.com/cyboooooorg/map-generator/blob/main/docs/superpowers/specs/2026-11-11-physical-planet-model-design.md):
  the design of the model.

For the atmosphere, climate and XUV history of a planet see
[planet-atmospheres.md](planet-atmospheres.md).
