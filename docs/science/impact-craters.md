# How do impact craters form and fade?

Seen from: the planet view of a dead world (`barren`, `mars-like`,
`mercury-like`): its globe and map, the *Epoch* panel of the dock (the time
slider), and the *Geology* line of the world card ("stagnant lid,
surface 4 Ga").

## Short answer

Every rocky surface is hit by asteroids and comets. Small impacts leave
simple bowls; above a size set mostly by gravity, the crater collapses into a
flat floor with a central peak, then a ring of peaks. Most impacts happened
in the first few hundred million years, and the rate has been low and steady
for the last three billion years, so counting craters tells how old a surface
is. Craters then fade: younger impacts batter them, water and wind fill them,
lava floods them, plates recycle the ground they sit on. A world without air,
water or tectonics keeps them for billions of years; Earth keeps almost
none.

## The science

### How many: the cratering record dates a surface

The Moon is the reference. Its rocks, brought back by the Apollo and Luna
missions, were dated in the laboratory, and the crater density of the plains
they came from was counted. Neukum, Ivanov & Hartmann (2001) fit the
cumulative number $N_1$ of craters of 1 km or more per km² on a surface of
age $T$ (in Ga, billions of years) with:

$$
N_1(T) = a\left(e^{bT} - 1\right) + c\,T,
\quad a = 5.44\times10^{-14}\ \text{km}^{-2},\ b = 6.93\ \text{Ga}^{-1},
\ c = 8.38\times10^{-4}\ \text{km}^{-2}\,\text{Ga}^{-1}
$$

Marchi et al. (2009) quote the same coefficients from Neukum's earlier
work, and fit the same function to their own model.

**In words.** Two terms: an exponential, a flux that fell steeply and
dominates on surfaces older than about 3.6 Ga, and a straight line, the
constant flux since. A surface twice as cratered is not twice as old:
the old part of the curve is steep.

**Orders of magnitude.** A 4 Ga surface carries 0.063 craters of 1 km or more
per km², a 3.5 Ga surface 0.0048, a 3 Ga surface 0.0026. Half the craters of
a 4 Ga surface formed in its first 110 million years. At today's flux the
whole Moon (3.8 × 10⁷ km²) gets one crater of 1 km or more about every
30 000 years.

The sizes follow a power law. With $N(>D)$ the number of craters larger than
$D$ per km²:

$$
N(>D) = N_1\,D^{-\beta}, \qquad \beta \approx 2 \quad (D \text{ in km})
$$

**In words.** Each halving of the size gives about four times as many
craters. Hartmann (2005) fits the lunar curve in pieces: a slope of −1.80
from 1.4 to 64 km, −2.2 above 64 km, and −3.82 below 1.4 km, where
secondary craters (thrown out by larger impacts) take over.

**Orders of magnitude.** With $\beta = 2$, a 4 Ga Moon carries
0.063 / 20² × 3.8 × 10⁷ ≈ 6 000 craters of 20 km or more (about 5 500
with Hartmann's −1.80 slope from 1.4 km). Head et al.
(2010) catalogued more than 5 000 on the Moon from laser altimetry
(NASA SVS).

Applying the lunar curve to another body needs the ratio of its impact rate
to the Moon's: "on the basis of models predicting the impactor flux ratio
between the reference body and another generic body, it is possible to
estimate the age of the latter" (Marchi et al. 2009).

### Saturation

A surface cannot hold craters without limit. Once craters cover it, each new
one erases about as many as it adds: the surface reaches *saturation
equilibrium* (Gault 1970). Head et al. (2010) found that "the most-densely
cratered portion of the highlands reached a state of saturation
equilibrium". For craters of a single size packed edge to edge, a hexagonal
packing holds $2/(\sqrt3\,D^2) \approx 1.15\,D^{-2}$ craters per km²; for a
power law of sizes, Gault's geometric saturation is $1.54\,D^{-2}$ (Gault 1970,
as Minton et al. 2019 give it). Real surfaces saturate well below that, at 1 to
10 % of it in Gault's experiments, at densities that vary from one surface to
another (Xiao & Werner 2015). The lunar highlands, with craters of tens of km,
sit near a tenth of it: Hartmann's (1984) empirical equilibrium,
$n = 0.0064\,r^{-1.83}$ per m², is $0.148\,D^{-2}$ at 60 km and
$0.16\,D^{-2}$ at 100 km (as quoted by Minton et al. 2019).

### Simple and complex craters

![Simple-to-complex transition diameter against surface gravity for the
Moon, Mercury, Mars and Earth, with the app's rule](images/impact-craters-transition.svg)

A small impact digs a bowl. Its steep walls slump a little into it, and it
stays a *simple crater*, about a fifth as deep as it is wide (Melosh &
Ivanov 1999). A larger one collapses: the floor rises into a central peak,
the walls slide into terraces, and the floor flattens. That is a *complex
crater*. The collapse happens once gravity wins over the strength of the
rock. O'Keefe & Ahrens (1993), from impact simulations, find the transition
diameter $D_t$ for a crust of effective strength $Y$ and density $\rho$ under
a gravity $g$:

$$
D_t = 9.0\,\frac{Y}{\rho\,g}
$$

(9.0 in their abstract; their 1992 preprint writes 8.6, and the paper itself
was not read.)

**In words.** The stronger the rock, the larger a crater it can hold up; the
stronger the gravity, the sooner it collapses. For the same rock, $D_t$
scales as $1/g$. The strength that matters is not that of intact rock: the
impact shatters and shakes the ground, which behaves for a short while as a
weak material. Melosh & Ivanov (1999) call its apparent strength "very low:
only a few bars"; the Bingham fluid that reproduces the collapsed craters
needs a yield stress "in the vicinity of 30 bars" (3 MPa).

**Orders of magnitude.** The transition lies at about 15 km on the Moon
(Melosh & Ivanov 1999; Pike 1980, the mean of three transition centres), 15
to 20 km by other counts (Silber et al. 2017, "approximately 20 km"). Earth
(9.8 m/s²) turns complex at 2 km in sedimentary and 4 km in crystalline
rock (Dence 1972), about 3 km in both by the newer Impact Earth database
(Osinski et al. 2022), 3 to 5 km for Melosh & Ivanov (1999); Mars (3.7 m/s²)
at 7 to 8 km
(Barnouin et al. 2012; 8.0 ± 0.5 km, Garvin & Frawley 1998, secondary). Pike (1980)
gives the Moon's eleven changes of shape a mean of 17.5 km over about 10
to 20 km. Mercury, at Mars's gravity, turns complex at about 11 km for
Barnouin et al. (2012), who recall Pike's explanation that Mars's crust,
richer in volatiles, is weaker, but "near 8 km" for Talpe (2012), with
newer altimetry; faster impacts would also raise Mercury's (Silber et al.
2017).

How deep they are, on the Moon, for a diameter $D$ and a depth $d$ from the
rim to the floor, both in km (Pike 1977, as given by Feoktistova & Ipatov
2021):

$$
d = 0.196\,D^{1.01} \quad (D < 15\ \text{km}),
\qquad
d = 1.044\,D^{0.301} \quad (D \ge 15\ \text{km})
$$

**In words.** Simple craters keep the same shape at every size. Complex
craters barely get deeper as they widen: their collapse spreads them out.

**Orders of magnitude.** A 10 km lunar crater is 2.0 km deep (1 : 5). A
100 km one is 4.2 km deep (1 : 24): a shallow dish with a central peak.

Their rims follow two fits too (Pike 1980): $0.036\,D$ for the simple
craters, $0.236\,D^{0.399}$ for the complex ones, which meet near 21 km (22.8
km with the simple fit's exponent taken as 1): a 100 km crater's rim stands
1.48 km above the plain.

In ice, large craters are shallow. Simple craters keep rock's shape (0.21 of
their diameter on Ganymede), but they turn complex from about 2 km across,
and complex ones stop deepening near 26 km; nothing there is 2 km deep
(Schenk et al. 2004). A 100 km crater of Ganymede is 1.0 km deep, not 4.2
(Schurmeier et al. 2024). Ice flows slowly where it is warm enough: Bland &
Bray (2023) find that the craters over 40 km wide could form deep and sink
to these depths within 0.5 to 3 billion years, while their rims stay, but
hardly at all near the poles, at 100 K.

Larger still, the central peak gives way to a ring of peaks. On the Moon,
Baker et al. (2011) count "3 protobasins (137-170 km", with a ring and a
peak, and "17 peak-ring basins (rim-crest diameters range from 207 km to
582 km)". That transition also appears to scale as $1/g$ (Melosh & Ivanov
1999). The largest basins, like Orientale, are surrounded by several rings
of scarps; that transition "does not scale as 1/g" and depends on a weak
layer under the surface (Melosh & Ivanov 1999).

Around every crater lies its *ejecta blanket*, the rock thrown out of it,
thickest at the rim and thinning about as the cube of the distance
(McGetchin, Settle & Head 1973).

### How craters fade

```mermaid
flowchart LR
  F["A fresh crater:<br/>sharp rim, bright ejecta"]
  F --> D["Small impacts<br/>soften it slowly"]
  F --> W["Water and wind<br/>fill it in"]
  F --> L["Lava floods it"]
  F --> B["Younger craters<br/>bury or erase it"]
  F --> P["Plates recycle<br/>the ground under it"]
  D --> G["It fades into the plain"]
  W --> G
  L --> G
  B --> G
  P --> G
```

**On airless worlds** the main eraser is cratering itself. Countless small
impacts stir the ground and let it creep downhill, which smooths relief as
heat spreads in a solid. With $h$ the height of the ground, $t$ the time and
$\kappa$ a *topographic diffusivity*:

$$
\frac{\partial h}{\partial t} = \kappa\,\nabla^2 h
$$

**In words.** Bumps flatten and hollows fill, the sharpest ones fastest. A
feature fades once $\sqrt{\kappa t}$, the distance the creep reaches, is a
fair share of its size.

**Orders of magnitude.** Fassett & Thomson (2014) measured craters of 800 m
to 5 km on the lunar maria and find "~5.5 m2/Myr" over the past 3 Ga, so
$\sqrt{\kappa t} \approx 130$ m in 3 Ga. In that time "a 1 km diameter crater
is reduced to approximately ~52% of its initial depth and a 300 m diameter
crater is reduced to only ~7%", and "craters smaller than ~200–300 m are
degraded beyond recognition". Large craters are hardly touched: they are
erased by younger craters and their ejecta instead.

**With water** craters fill much faster. On Mars, Forsberg-Taylor, Howard &
Craddock (2004) find "a small population of post‐Noachian craters with
little infilling, whereas most Noachian craters are strongly infilled", the
pattern of erosion by running water, which also wears small craters first.
On Earth, "unlike the Moon, small craters on Earth are rapidly eroded"
(Bland & Artemieva 2006).

**Volcanism and tectonics** erase whole surfaces. Venus's craters are spread
at random over the whole planet and almost none is flooded by lava: the
planet was resurfaced about 300 million years ago (Strom, Schaber & Dawson
1994; Schaber et al. 1992 found about 0.5 Ga). Io resurfaces itself "faster
than comets and asteroids can mark it with large craters" (NASA).

**Icy moons** show the same rule in ice, which flows and melts far more
readily than rock. Callisto, warmed by little more than its rocks' decay,
keeps a surface saturated with craters about 4 Ga old; Ganymede's dark
terrain is as old, its bright grooved terrain about 2 Ga. Europa, kneaded
by Jupiter's tides, has very few craters: its surface is only 40 to 90
million years old (Zahnle et al. 2003). Enceladus's south polar terrain,
where its plumes vent, is nearly free of craters, while its old plains
elsewhere are cratered.

### Air screens small impactors

A thick atmosphere slows and breaks up small bodies before they reach the
ground.

- **Venus** (92 bar): its craters range "from 1.5 to 280 km", and the
  density of craters smaller than 35 km "declines rapidly with decreasing
  diameters because of atmospheric filtering" (Schaber et al. 1992).
- **Earth** (1 bar): iron bodies of a few metres reach the ground and dig
  craters of about 100 m, while stony bodies of more than 10⁸ kg (some tens
  of metres across) can still break up low in the air, as at Tunguska
  (Bland & Artemieva 2006).
- **Mars** (0.006 bar): new craters of 3.9 m and more appear at a rate of
  1.65 × 10⁻⁶ per km² per year, and more than half form in clusters
  (Daubar et al. 2013): even that thin air breaks some impactors up.
- **Titan** (1.5 bar): under its low gravity its air weighs ten times
  Earth's per square metre. It strongly slows and breaks up impactors
  well under 1 km across (Artemieva & Lunine 2003); only about 60 craters
  are known on the whole moon (Neish & Lorenz 2012), its methane rain and
  dunes wearing and burying the rest. What screens an impactor is the mass
  of air it must cross, the column, more than the pressure.

### What we do not know

- **The early flux.** The lunar curve rests on few dated samples: of 18
  calibration points, "12 of which are older than 3 Gyr", and "the region
  from 1 Gyr to 3 Gyr lacks completely in data points" (Marchi et al. 2009).
  Whether the early flux declined smoothly or spiked at about 3.9 Ga (the
  Late Heavy Bombardment) is debated (Boehnke & Harrison 2016).
- **The transition diameter.** Gravity sets its trend, but rock strength,
  layering and impact speed move it: Mercury and Mars, with the same
  gravity, differ by 1.5 to 2 times (Barnouin et al. 2012; Silber et al.
  2017 for the role of impact speed).
- **Saturation.** The equilibrium density is not a single number (Xiao &
  Werner 2015).

## In the app

*"What you see" describes the legacy app (`legacy-final`) and its viewer
(`web/`, paused during the engine phase): its presets, the Epoch panel
(#960), worn craters (#962), rays and maria (#959), detail tiles and the
form. The rewrite's crater field is described in "How it computes them"
below.*

### What you see

Dead worlds are covered in craters: `mercury-like` (4 Ga, airless) is
densely cratered; `mars-like` shows worn old craters and sharp young ones;
`venus-like` has scattered ones and none small; `terran` worlds keep only a
few large, faint ones. Fresh craters wear bright ejecta
and rays. Some old basins are flooded with dark lava, like the lunar maria.
Zooming in on the globe reveals smaller craters, down to a few pixels of the
detail tile.

The *Epoch* panel of the dock holds the time slider, on worlds without
liquid water today: from the surface age (4 Ga on `mercury-like`, 3.5 Ga on
`mars-like`, the end of its wet era) to a billion years ahead. Going back,
craters disappear one by one, youngest first, and the others look fresher;
going forward, new ones appear. The surface age is a field of the generation
form ("Surface age (Ga)"), and the world card shows it with the tectonic
regime.

### How it computes them

*Steps 1 to 8 below are ported, to `science::craters` and
`world::relief::craters`; "On the rewrite's world grid (#634)" below
holds where they differ (#1210 rewrites this section for the rewrite).
Legacy only: the wear of step 9 (#962), the future craters of step 4
(#960), the impact factor $I$ of the belts and giants (the rewrite takes
$I$ = 1), and the rays and maria.*

[`craters.rs`](https://github.com/cyboooooorg/map-generator/blob/legacy-final/crates/mapgen/src/craters.rs) draws a crater field that
depends only on the planet and the seed:

1. **How many.** `crater_density` is the lunar chronology above. The density
   is multiplied by the body's flux against the Moon's, and its craters are
   the Moon's at `D / crater_scale` (`impacts::rates`, see "The flux from
   the orbit" below). A moon is struck on its planet's orbit, focused by
   its planet ("A moon" below).
2. **Where and how large.** Diameters are split into octaves
   `[2^k, 2^(k+1)]` km, each with its own grid on a cube projected on the
   sphere. Each cell holds a Poisson number of craters, set by the octave's
   share of Hartmann's piecewise law (`size_share`: slope −3.82 below
   1.4 km, −1.80 to 64 km, −2.2 above), placed at random from the cell's
   hash; within an octave, diameters follow the local slope. The base map
   draws the craters of 4 pixels or more; the detail tiles add the smaller
   ones.
3. **Saturation.** Each octave is capped on its own at
   $0.75 \times 0.115 / D^2$ craters per km² (`SATURATION`, 0.115: "a tenth
   of the hexagonal packing", in fact 7.5 % of Gault's saturation; the
   rewrite takes 0.15, Hartmann's highlands at 60 km). The craters kept
   are the youngest formed: the oldest are erased first. At an epoch, the craters formed by then are kept
   youngest first, so erased ones come back in the past. Up to twice the
   kept count is drawn (`ERASED_DRAWN`), so that the detail tiles stay
   cheap.
4. **Ages** invert the chronology, so most craters of an old surface are
   very old. A second population, at today's flux (the term $c$), holds the
   craters still to come, up to 1 Ga ahead.
5. **Air.** No crater below `0.1 km × c^0.75`, and fewer up to ten times
   that, $c$ the air's column, its surface pressure over its gravity,
   against Earth's (1 bar under 9.81 m/s²): 3.2 km and 32 km on Venus
   (a column 100 times Earth's), 0.6 km and 6 km on a Titan (ten times),
   4 m on Mars.
6. **Shape.** A radial profile with a transition $D_t$. A planet takes
   it from O'Keefe & Ahrens's $9.0\,Y/(\rho g)$ with the strength and
   density of its crust, read from its model (`generation::crust_kind`):
   - **dry rock** (Mercury, Venus, and plate worlds like Earth, whose
     crust is recycled): $Y$ = 9.2 MPa at 2.8 g/cm³, fitted on Earth's
     central 3 km, which gives Mercury 8.0 km (Talpe 2012's "near 8 km";
     Barnouin et al.'s 10.9 km lies higher, see below), Venus 3.3 km (no
     transition is measured on Venus: its air screens the craters under
     it) and a planet at the Moon's gravity 18.3 km, within Pike's (1980)
     10 to 20 km for the Moon
     ([Wiki study 68](https://github.com/cyboooooorg/map-generator/wiki/68-the-crater-transition-at-low-gravity));
   - **wet rock**, a crust rich in volatiles: no plates, no runaway and
     over 0.001 Earth oceans of water kept (Mars, about 0.006), as strong
     as dry rock since #1147: Mars at 8.0 km, Garvin & Frawley's
     8.0 ± 0.5 km (the 1.5 times weaker crust it had matched Barnouin et
     al.'s gap between Mercury and Mars, which Talpe's Mercury closes);
   - **ice**, an ice world (at least 5 % water and ices, a global layer
     of at least 3 km of them at the surface, no liquid water, a surface
     under water's melting point; #1006): 0.37 MPa at 0.917 g/cm³,
     where an icy moon of the same gravity turns complex. An ocean world's
     sea floor and a frozen Earth's ground under its ice sheet stay rock.

   The strengths are calibrations on those bodies, not measured
   strengths. A moon keeps the lunar law, a round one whose model gives
   it a crust too (the rock strength would put the Moon at 18.3 km):
   `15 km × 1.62 / g`, times 0.15 when its bulk density is under
   2.5 g/cm³ (ice). Below the transition, a bowl $0.2\,D$ deep. Above it, Pike's
   complex depth law, written in transition diameters,
   $0.157\,D_t\,(D/D_t)^{0.301}$ (4.2 km at 100 km on the Moon); the depth
   passes from the bowl to that law as the crater turns complex, from 1 to
   1.5 transitions, because Pike's two fits do not meet. On icy bodies
   (bulk density under 2.5 g/cm³) complex craters are 0.4 as deep (a calibration:
   Schenk 2002 measures 1.1 ± 0.3 km at 26 km across on Ganymede and
   Callisto, against 2.8 km from Pike's law on the Moon, a ratio of
   0.4). A central peak grows with the complex crater; a ring
   replaces it from 137/15 = 9.1 transitions (protobasins) to
   207/15 = 13.8 (peak-ring basins), the Moon's onsets of Baker et al. (2011)
   over its 15 km transition. A rim of $0.036\,D$ ($0.036\,D_t\,(D/D_t)^{0.4}$
   above the transition, 20 to 25 % under Pike's complex rims; the rewrite
   joins Pike's two fits where they meet) and ejecta thinning as
   $(r/R)^{-3}$ surround it, with irregular outlines. On an airless body
   without plates heavier than a Moon analogue, basins keep only the share of
   their relief its impact cap keeps (Mercury about half, see [Why are mountains
   lower on heavier planets?](mountains-and-gravity.md), small bodies; the
   rewrite takes Baker et al.'s basin depth fits instead, below).
7. **Small craters.** The rim and ejecta of a crater only a few pixels wide
   would be caught or missed by chance by the pixel under the crest, a ring
   of dots. They fade in with the crater's size in pixels: nothing at 4
   pixels across, full from 12. The floor keeps its depth.
8. **Superposition.** Craters are drawn oldest first. Inside a crater the
   old relief is replaced (15 % of it kept); outside, ejecta thinning as
   $(r/R)^{-3}$ out to 3 radii bury it. The floor lies flat at the mean
   level of the site, but the wall and the rim stand on the ground they
   are dug in: from half a radius out to the rim, the profile passes from
   that level to the pixel's own ground. Without it, a large crater on a
   slope (its rim is low against its radius) lost its rim uphill, where the
   ground climbs higher than the rim stands.
9. **Wear.** *Legacy only (#962).* Each crater keeps a share of its relief: the diffusion of small
   impacts since it formed, and on worlds that had water, an exponential
   wear for the time it spent in the wet era (`[geology] wet_until`).
   Craters of the wet era are drawn before the hydraulic erosion, which wears
   them further; the others after it, fresh. Craters on the floor of a sea
   that is still there leave nothing.

The profile and the wear, trimmed (from `crates/mapgen/src/craters.rs`):

```rust
// Shape (Profile::shaped): Pike's complex depth law, in transition
// diameters, blended from the simple bowl as the crater turns complex.
let complex = f64::from(smoothstep(1.0, 1.5, (d / t) as f32));
let simple_depth = 0.2 * d;
let complex_depth =
    complex_depth * COMPLEX_DEPTH * t * (d / t).powf(COMPLEX_DEPTH_EXPONENT);
let depth = simple_depth + complex * (complex_depth - simple_depth);
let ring = f64::from(smoothstep(
    PROTOBASIN_TRANSITIONS as f32,
    PEAK_RING_TRANSITIONS as f32,
    (d / t) as f32,
));

// fn wear: diffused since it formed, until the epoch shown.
let since_ga = (crater.age_ga - self.epoch_ga).max(0.0);
let diffused = DIFFUSIVITY_M2_PER_MA * since_ga * 1000.0;
let mut wear = 1.0 / (1.0 + diffused / (DIFFUSION_SHARE * radius_m * radius_m));
let exposure = (crater.age_ga - self.wet_until_ga).max(0.0);
if exposure > 0.0 && self.erosion > 0.0 {
    let lasts = WEAR_GA * crater.diameter_km / WEAR_KM / self.erosion;
    wear *= (-exposure / lasts).exp();
}
```

`t` is the transition diameter, `craters::transition_km` (step 6), and
`complex_depth` is 1, or 0.4 on ice. Diffusion is that of a
hollow spreading under $\partial h / \partial t = \kappa\,\nabla^2 h$: it
keeps its volume, so its depth falls as the inverse of its widening area, not
exponentially. A crater of radius $R$ keeps $1 / (1 + \kappa t / (s R^2))$ of
its relief, with $\kappa$ = 5.5 m²/Ma and $s$ = `DIFFUSION_SHARE` = 0.0715,
set so that a 1 km crater keeps 52 % after 3 Ga as Fassett & Thomson (2014)
measure; a 300 m one keeps 8.9 % (they find about 7 %). `WEAR_GA` and
`WEAR_KM` make a 20 km crater keep $1/e$ of its relief after 0.1 Ga of water
at erosion 1.

**Orders of magnitude.** A Moon-sized world with a 4 Ga surface has about
5,500 craters of 20 km or more (Head et al. count more than 5,000 on the
Moon). A
crater of 170 m or less is worn out (below 3 % of its relief, `WORN_OUT`)
after 3 Ga.

**On the rewrite's world grid (#634).** `world::relief::craters` digs the
craters into the relief as a pass of `relief::generate`, after the mountains
and the volcanoes and before the sea level, from the seed
`relief.craters`; the laws are `science::craters`'. What it reads and how it
departs from legacy:

- **Inputs from the timeline.** Each terrain unit of the surface
  (`surface.terrain.units`, #957) at the age the system drew around its model
  age (#982), and the surface's flux and crater size against the Moon's
  (`surface.impacts`, #958). A tidal episode's unit has its place on the map
  (Ganymede, below) and keeps its craters; the units of any other body spread
  theirs over the sphere, each at its share of the density.
- **The crust.** Ice under an ice lid (`Renewal::IceLid`: the ice
  world's crust, at least 5 % water and ices and 3 km of global layer of
  surface water, no liquid water and a surface under 273.15 K, #1006;
  legacy's 0.01 Earth ocean was 20 to 100 times too thin for a crust to
  crater as ice, see
  [the calibration](planet-interiors.md#classes)); wet rock without
  plates, without a runaway and with over 0.001 Earth oceans of water; dry
  rock otherwise. The strengths are calibrations: ice's is legacy's, rock's
  was refitted by #1147 (Wiki study 68).
- **Sizes.** Only the craters of 4 cells or more: 60 km on the 15 km grid.
  The rest (and the air, which screens nothing that wide under a column
  less than 235 times Earth's) wait for detail at a finer grid.
- **Saturation** at $0.15\,D^{-2}$, Hartmann's highlands at 60 km, a tenth of
  Gault's saturation: about 30 % more craters on saturated surfaces than
  legacy's 0.115. The craters kept are the youngest; no erased one is drawn
  (`ERASED_DRAWN` served the epochs, #960).
- **Rims** on rock follow Pike's two fits, joined where they meet, 1.52 transitions
  (22.8 km on the Moon): Pike's own rims on the Moon, where legacy's were 20
  to 25 % low.
- **Basins** keep a share of their relief, against the Moon's, on an
  airless body without plates, from the protobasins on. At Mercury's
  gravity it is the ratio of Baker et al.'s (2012) two fits of peak-ring
  basin depths, read at the basin's diameter $D$ (km),
  $r(D) = \min\left(1, \frac{0.039\,D^{0.83}}{0.35\,D^{0.44}}\right)$
  (Mercury: $d = (0.039 \pm 0.040)\,D^{0.83 \pm 0.19}$, $R^2$ = 0.88;
  Moon: $d = (0.35 \pm 1.0)\,D^{0.44 \pm 0.48}$, $R^2$ = 0.37): 0.67 at
  100 km, 0.90 at 210 km, 1 from where the fits cross, near 280 km.
  "Basins on Mercury also have slightly smaller d/Dr ratios for a given
  diameter than does the Moon, which may be a function of global
  differences in thermal evolution, surface gravitational acceleration,
  or target properties." Under gravity $g$, held between the Moon's
  1.62 and Mercury's 3.70 m/s², the share is
  $r(D)^{\ln(1.62/g) / \ln(1.62/3.70)}$: 1 at the Moon's gravity,
  Baker's ratio at Mercury's, interpolated in the logarithm of $g$
  between (`science::craters::basin_relief`), a modelling choice no
  source checks. Baker's ratio compares the two bodies' basins at one
  diameter, so a rock crust on these bodies anchors its basins on the
  Moon's: the Moon's basin written in transitions over the Moon's
  measured 15 km transition scaled by gravity alone,
  $15\,\max(1, 1.62/g)$ km (Williams & Zuber's depth at $D/s$ times
  $s = \max(1, 1.62/g)$, Pike's lunar rim in the same ratio), not over
  the body's own transition, then the share above: gravity counts once
  (`science::craters::with_basins`). At and above the Moon's gravity it
  is the Moon's basin at $D$ itself; below, the $1/g$ of the transition
  law (O'Keefe & Ahrens 1993) is extrapolated from the Moon, continuous
  there. The protobasins still fade in, over the body's own transition,
  from its transition-scaled complex crater. Only airless rock bodies
  under a stagnant or episodic lid take it, as in legacy: a heat pipe
  (Io) is resurfaced by lava, not impacts, and an icy crust has its own
  curve (below). Legacy's
  $(2.03/g)^{1.2}$ fitted the whole relief of Mercury, 9.85 km (Zuber et
  al. 2012, its northern hemisphere), against the Moon's: its 1.2 needs
  LOLA's 19.9 km (Smith et al. 2010), not the 13 km it cited. The
  rewrite first took $(1.62/g)^{0.5}$, a calibration on Baker's ratio
  at 100 km for every basin: 0.66 on Mercury, too little relief once
  Mercury's gravity was right (#1051).
- **Basin depths** follow Williams & Zuber (1998), $\log d = 0.41
  (\log D)^{0.57}$ (km, read in their abstract only), from the peak-ring
  basins on, faded in over the protobasins with the rings
  (`science::craters::basin_share`, `with_basins`); their rim, peak and
  rings shrink in the same ratio. A rock body with air,
  plates or a heat pipe takes them written in its own transitions, as
  Pike's law is: a basin $D$ wide is $s$ times the Moon's $D/s$ basin,
  $s = D_t / 15$ km. Pike's complex law, extrapolated, dug a 2,000 km lunar
  basin 10.3 km deep where their fit gives 6.5 km; the Moon's deepest
  point, −9.1 km, lies in Antoniadi, a 143 km crater on the floor of
  South Pole–Aitken (Smith et al. 2010). Legacy kept Pike's (#507).
- **Icy craters** follow Ganymede's (#507,
  [Wiki study 124](https://github.com/cyboooooorg/map-generator/wiki/124-depth-and-rim-of-icy-craters)).
  Past the transition, the depth is the shallowest of three trends, in km
  (`science::craters::ICE_COMPLEX_DEPTHS`): $0.29\,D^{0.42}$ for the craters
  of 2.2 to 40 km and $1.63\,D^{-0.102}$ for the fresh ones of 40 to 100 km
  (Schurmeier et al. 2024, after Schenk 2002), then $78.6\,D^{-0.83}$ for
  the largest, drawn through 1.07 km at 177 km and 0.55 km at 395 km (Schenk
  et al. 2004, read off their Fig. 18.2). They cross at 27 and 205 km, so
  the law gives 0.96 km at 177 km. Another
  icy body scales diameters and depths alike with its transition. The rim
  stands at 30 % of the depth (`ICE_RIM_SHARE`, a calibration).
- **The relief before the craters** of those airless bodies is capped
  at the depth of the deepest crater not drawn (#984, see [Why
  are mountains lower on heavier planets?](mountains-and-gravity.md)):
  the noise stands for the craters under the grid. The depth runs from the
  rim's crest to the floor; the rim's height was added to it, so counted
  twice, until #507.
- **The sea.** On a world with liquid water, a crater whose site lies under the
  sea's height before the craters (found by the same rule as the sea level)
  leaves nothing. A sea of methane or nitrogen is laid after the craters
  and floods them (#773).
- **Drawn oldest first, one at a time**, each over the cells within its
  ejecta's reach (a flood fill over the grid's neighbours, which crosses
  the cube's seams). No wear, no diffusion (#962), no rays nor maria (#959),
  no epoch (#960), no leading hemisphere (#961).
- **On a world like Earth**, plates and a wide sea, a crater of the land is
  a closed hollow like the others: it keeps a fifth of its depth
  ([depth of the closed
  hollows](mountains-and-gravity.md#depth-of-the-closed-hollows), #1433).

**Orders of magnitude, seed 1 of each archetype** (tier-3 census
`crates/regression/tests/craters_census.rs`): a `mercury-like` whose
surface drew 3.95 Ga (0.86 of its age, #982; 2,800 km in radius) holds
about 2,100 craters of 60 km or more, a `mars-like` of 3.66 Ga (an ice
lid, so an ice crust, #985; 3.7 times the Moon's flux) about 1,050, an
`earth-like` (plates, 64 Myr) one.

**The flux from the orbit.** [`impacts.rs`](https://github.com/cyboooooorg/map-generator/blob/legacy-final/crates/mapgen/src/impacts.rs)
gives a world with a model its flux per unit area and its crater size
against the Moon's, the reference of the chronology (a body at 1 AU from a
Sun-like star, $g$ = 1.62 m/s², $v_{esc}$ = 2.37 km/s). A moon adds its
planet's gravity to it (below).

$$\frac{\phi}{\phi_m} = I \cdot B_{20}\!\left(B_6\!\left(\frac{n(a)}{n(1\,\mathrm{AU})}\right) \cdot
\frac{v_\infty}{v_{\infty,m}} \cdot
\frac{1 + v_{esc}^2/v_\infty^2}{1 + v_{esc,m}^2/v_{\infty,m}^2}\right),
\qquad
\frac{D}{D_m} = \left(\frac{g}{g_m}\right)^{-\mu/(2+\mu)}
\left(\frac{v}{v_m}\right)^{2\mu/(2+\mu)}$$

with $B_C(s) = s\,C / (s + C - 1)$ a smooth ceiling: 1 at the Moon's, rising
to $C$, never above it.

- $I$ is the system's impactors, `belts::impact_factor` (its giants and
  belts; 1 with Jupiter and the main belt), or the giants drawn for a world
  alone (`giants::impact_factor`). A lone world (a planet alone with its
  star, or one asked for without giants) has neither drawn: its unknown
  context takes the Solar System's impactors, $I$ = 1, and its flux is its
  orbit's alone. The floor of 0.05 × 0.7 is for a world of a drawn system
  without belts or giants.
- $v_\infty$, the impactors' speed far from the body, is Earth's
  $\sqrt{(1.04 \times 19.7)^2 - 11.2^2}$ = 17.2 km/s (Le Feuvre & Wieczorek
  2011: the Moon's mean impact speed of 19.7 km/s, and Earth's 1.04 times
  it, Table 3, without Earth's escape speed), scaled as the orbital speed
  $\sqrt{G M_\star / a}$. A swarm strikes a body at a rate proportional to
  that speed, through a cross-section $\pi R^2 (1 + v_{esc}^2/v_\infty^2)$
  (gravitational focusing).
- $n(a)$ is the asteroids crossing the orbit: the near-Earth ones
  everywhere, plus the belt's own (at $2.7\sqrt{L}$ AU in legacy, inside
  the ice line; the rewrite puts it at the ice line, $2.7 M_\star$ au, see
  below)
  where their eccentricity reaches the orbit,
  $n = 1 + N \exp(-(1 - a/a_{belt})^2 / 2\sigma^2)$. $N$ = 1223 is the main
  belt's (1.2 ± 0.5) × 10⁶ asteroids of 1 km or more (Tedesco & Désert
  2002) over the 981 ± 19 near-Earth ones (Mainzer et al. 2011). Against
  the Moon's, $s = n(a)/n(1\,\mathrm{AU})$ is bounded smoothly by a ceiling
  of 6, $B_6(s)$: a planet near the belt clears it or is destabilised by
  it, and the Mars-crossers that remain give Mars about three times the
  Moon's flux (Le Feuvre & Wieczorek: 2.76 averaged, 3.20 today).
- The whole orbit's flux, crossers, speed and focusing together, is
  bounded the same way by a ceiling of 20, $B_{20}$: the speed grows as
  $\sqrt{M_\star / a}$ without end close to a star (an Earth-sized world
  at 0.005 AU of the Sun would get about 14 times the Moon's flux, and more
  around a heavier star). The spread $\sigma$ = 0.1305 and both ceilings
  are calibrations with no source: $\sigma$ is set on Mars's 2.6 under both
  ceilings, with Mars's own orbit, gravity and radius (NASA fact sheet; the
  legacy's 0.135 was set on its `mars-like` archetype and gives Mars 2.91),
  the crossers' ceiling at about twice what Mars gets, the
  whole flux's so that the Solar System's look-alikes lose only 2 to 3 %
  of their flux to it.
- The crater of the same impactor follows π-scaling in the gravity regime
  (Holsapple 1993; values read in Singer, Jolliff & McKinnon 2020's copy of
  Holsapple's table), with $\mu$ = 0.55 for wet and rocky targets (0.41 for dry
  sands and soils) and the impact speed $v = \sqrt{v_\infty^2 + v_{esc}^2}$
  against the Moon's cited $v_m$ = 19.7 km/s. The Moon is not rebuilt from
  the same $v_\infty$: Le Feuvre & Wieczorek's Moon and Earth do not share
  one (Earth's 17.2 km/s and the Moon's escape speed would give the Moon
  17.3 km/s), and the cited speed keeps Earth's 1.04. The speed ratio
  $v/v_m$ is left as it is up to 1.5, above every look-alike's (Mercury's
  1.42), and bounded smoothly beyond by Mercury's mean impact speed, 2.16
  times the Moon's (Le Feuvre & Wieczorek, Table 3), as
  $1.5 + 0.66 \tanh((v/v_m - 1.5)/0.66)$: the π-scaling has not been
  tested much beyond the Solar System's impact speeds. The knee and the use
  of Mercury's speed as the ceiling are calibrations.

**A moon.** The impactors of the outer giants' moons are mostly
ecliptic comets, focused by the giant's gravity, at a rate per unit area
that falls outward through its moons (Zahnle et al. 2003). Since system
engine 133 (#977) every moon takes the rule above at its planet's orbit
round the star, with the escape speed from its planet at its own distance
$a$, $v_h^2 = 2 G M_p / a$, in two places. The planet's focusing adds to
the moon's own, under the same ceiling of 20 (a calibration: legacy left a
giant's focusing outside it):

$$\frac{\phi}{\phi_m} = B_{20}\!\left(B_6\!\left(\frac{n(a_p)}{n(1\,\mathrm{AU})}\right)
\frac{v_\infty}{v_{\infty,m}} \cdot
\frac{1 + (v_h^2 + v_{esc}^2)/v_\infty^2}{1 + v_{esc,m}^2/v_{\infty,m}^2}\right)$$

with $a_p$ and $M_p$ the planet's orbit and mass, and $v_\infty$ the
encounter speed at $a_p$. And the impactors strike faster, at
$v = \sqrt{v_\infty^2 + \tfrac{3}{2} v_h^2 + v_{esc}^2}$: their fall to the
moon's orbit gives them $v_h^2 = 2 v_K^2$, and the moon's own motion, at
$v_K$, adds $v_K^2$ on average (Zahnle et al. 2003, as quoted by
Brasser et al. 2025). The crater size is the π-scaling of that speed
and of the moon's own gravity.

Against the times between impacts of bodies over 1 km of Nesvorný et al. (2023, Tables 1
to 3, with comet disruption), over each moon's area and the Moon's own
rate (a 1 km body strikes the Earth every 650 kyr, and the Moon 20 times
less often: sources 67 and 68):

| Moon | Flux (rule) | Published | Speed (rule), km/s | Published | Crater size (rule) |
|---|---|---|---|---|---|
| Io | 4.2 | 4.4 | 31.1 | 31.5 | 1.19 |
| Europa | 3.0 | 3.2 | 25.0 | 25.2 | 1.16 |
| Ganymede | 2.1 | 1.8 | 20.5 | 20.0 | 1.04 |
| Callisto | 1.5 | 1.2 | 16.3 | 15.5 | 0.98 |
| Mimas | 3.8 | 4.3 | 25.4 | 26.6 | 2.24 |
| Enceladus | 3.2 | 3.9 | 22.5 | 23.3 | 1.88 |
| Titan | 1.0 | 1.2 | 11.4 | 11.2 | 0.82 |
| Miranda | 1.5 | 10.9 | 12.2 | 12.7 | 1.57 |
| Oberon | 0.5 | 2.9 | 6.8 | 6.5 | 0.88 |

The tests hold the flux of the eleven moons of Jupiter and Saturn within
25 % of the published one, and the speeds of the sixteen moons, Uranus's
too, within 6 %. The Moon itself gets 1.007 times its own flux from the
Earth's focusing. A Callisto's crater density still follows its surface
age through the lunar chronology.

Among the Solar System's impactors ($I$ = 1), the planets themselves (orbit,
gravity and radius from the NASA fact sheets) get, by the rewrite's
`science::impacts`:

| World | Flux (rule) | Target | Crater size (rule) | Target |
|---|---|---|---|---|
| Mercury | 1.55 | 1.82 | 0.97 | 1.18 |
| Venus | 1.41 | 1.75 | 0.74 | 0.78 |
| Earth | 1.37 | 1.58 | 0.69 | 0.69 |
| Mars | 2.61 | 2.6 | 0.74 | 0.751 |

Mars's targets are Hartmann's isochron page (2.6 for asteroid impactors;
Mars's craters against the Moon's for the same impactor, 0.865 × 0.868 =
0.751); with them its craters of 1.4 to 64 km are 10^0.191 = 1.55 times the
Moon's at equal age, and the rule gives 1.52. The others are Le Feuvre &
Wieczorek (2011, Table 3): impact rates of 1.82, 1.75 and 1.58 times the
Moon's, and the crater sizes their impact speeds (2.16, 1.28, 1.04 times the
Moon's) and gravities (2.2, 5.3, 5.9) give through the same π-scaling. Where
the two disagree (Mars: 2.76 times the Moon's flux at 0.53 times its speed,
a crater 0.64 times as wide), Hartmann's values are kept, as before. The
tests hold each value within 20 %. A world closer to the belt than Mars
gets more impactors, up to the ceiling: from 0.3 to 3 AU around a Sun-like
star, a Mars-sized world peaks at 4.0 times the Moon's flux (near 2 AU), an
Earth-sized one, which focuses more, at 5.8 (at 3 AU). Closer to the star
the speed raises the flux and the craters, both bounded: at 0.005 AU, the
closest orbit a request takes, an Earth-sized world gets 8.4 times the
Moon's flux around the Sun and 10.3 around an A0V star, never above 20,
and its craters 0.94 times the Moon's (1.17 for a Mars-sized one) instead
of growing with the speed. Since the flux is bounded, so is the
population of future craters, which has no saturation cap.

**Epochs.** *Legacy only: the rewrite has no epochs.*
[`epoch.rs`](https://github.com/cyboooooorg/map-generator/blob/legacy-final/crates/mapgen/src/epoch.rs) shows the
surface at another time $t$. The generation keeps the elevation without the
craters of the dry era (`raw_data/elevation_base.png`). At an epoch, the
craters at least $t$ old (and, in the future, those formed by then) are
drawn on it again with the same `CraterField::apply`, each diffused for its
age minus $t$; the temperature and the biomes follow the new relief. Only
worlds below `LIQUID_WATER_BAR` (0.01 bar) offer epochs, back to the surface
age or to `wet_until`, whichever is more recent: on a wet world the relief
would move lakes and rivers, which are not recomputed.

**Rays and maria.** *Legacy only (#959).* Fresh craters brighten their floor, ejecta and 6 to 14
rays into `raw_data/albedo.png`, which fade with age, `1/e` every 250 Ma.
On presets with `[geology] maria`, 30 to 90 % of the basins of 100 km or
more are flooded flat at a date of that window and darkened.

### Where it departs from the science

- **The crust's strength is calibrated, in three kinds.** O'Keefe &
  Ahrens's law is sourced, but its strengths are not: they are fitted so
  that Earth, Mercury, Mars and the Moon land in their measured ranges,
  and a crust is dry rock, wet rock or ice, with nothing in between. Rock
  is fitted on Earth's central 3 km (9.2 MPa, #1147): Mars, Talpe's
  Mercury and the Moon then ask 8.8 to 9.2 MPa, and only Barnouin et
  al.'s 10.9 km Mercury asks more (12.5 MPa, the strength before #1147,
  which put the Moon at 24.8 km). Faster impacts move Mercury's
  transition up (Silber et al. 2017), which the model leaves
  out. Schenk et al. (2021, abstract) find the transitions scale with
  gravity near $g^{-0.65}$, not $1/g$, perhaps through porosity; their
  table was not read. Wet rock is as strong as dry rock, so the crust's
  kind no longer moves the transition. Moons keep the lunar law until
  they get a model (part 4). Icy simple craters keep rock's bowl (#311).
- **Basin depths rest on one abstract.** Williams & Zuber's (1998) full
  text was not reachable: their fit is read as km, and its range and
  depth's definition are not read. It is applied past the 29 lunar
  craters and basins it was fitted on, to every rock body through the
  transition, and the basins' rims take the same ratio as their depth: no
  law of rim height for basins was found. Checked on the Moon and
  Mercury only: a Moon analogue (a `mercury-like` state at the Moon's
  gravity, radius and flux, its unit the age at which the lunar
  chronology gives the Moon Head et al.'s 5,185 craters of 20 km or
  more, 3.99 Ga) spans 14.0 km (median of seeds 1–32), 8 % under the
  Moon on the same 15 km cells outside South Pole–Aitken, 15.27 km
  ([Wiki study 70](https://github.com/cyboooooorg/map-generator/wiki/70-the-moons-span-at-the-census-grid),
  from LOLA's grid). The Moon's lowest point lies in South Pole–Aitken,
  its largest and oldest basin, 2400 km across (Garrick-Bethell & Zuber
  2009; Neumann et al. 2015), which the analogue cannot draw (its craters
  stop under 2048 km, #1146); on 15 km cells the whole Moon spans
  17.96 km, and LOLA's own grid 19.9 km. Before #1147 the analogue's
  24.8 km transition made its complex craters deeper than the Moon's,
  and it spanned 17.3 km, 13 % under 19.9 km
  ([Wiki study 66](https://github.com/cyboooooorg/map-generator/wiki/66-the-moon-analogue-span);
  seeds 1–8 gave 18.2 km, then 16.8 km once one world's seed changed
  with its planet's place, #1117; 20.8 km while its basins were scaled
  with that transition). `mercury-like` spans 13.3 km (seeds 1–32,
  Mercury's core, #695, 3.62 to 3.82 m/s²; 13.5 km before #1147, 12.7 km
  on seeds 1–8) since
  its basins are the Moon's at their own diameter times Baker et al.'s
  share (#1051; on seeds 1–8 and drawn cores of 2.69 to 3.43 m/s²,
  13.6 km, 9.95 km with the earlier $(1.62/g)^{0.5}$ on
  transition-scaled basins, 14.9 km at its planet's whole age before its
  surface age was drawn, #982), above Mercury's 9.45 km on the same
  15 km cells (9.85 km on MLA's own grid; tier-3 oracle
  `craters_census.rs`,
  [Wiki study 71](https://github.com/cyboooooorg/map-generator/wiki/71-mercurys-span-at-the-census-grid)).
  At Mercury's gravity that is 41 % above Mercury's span (35 % against
  the fine-grid 9.85 km; 37 % before #1147, 29 % on seeds 1–8), more
  than the gap between
  Williams & Zuber's lunar basin depths and Baker et al.'s own lunar
  fit (4.56 against 3.60 km at 200 km, +27 %, see below); the model
  also lacks the smooth plains that fill Mercury's craters and basins
  (Barnouin et al. 2012), a departure.
  `mars-like`, which has air and keeps its whole noise, loses through its
  shallower basins: 17.4 to 14.5 km (medians of seeds 1–8,
  world-coherence-checker, before ice had its own curve),
  further from Mars's 30 km, which its volcanoes and Tharsis would carry
  (#422). None of these laws serves an icy crust, whose depths are
  measured on Ganymede.
- **Icy craters rest on one moon.** The rim's 30 % of the depth is a
  calibration, the share Schurmeier et al. (2024) gave their models: it
  makes a 40 km crater's rim 0.34 km high where Bray et al. (2012, as
  quoted there) measure 0.46 km on Ganymede, and a 100 km one's 0.31 km,
  the low end of their 0.31 to 1.19 km past 51 km. Their own rim law was
  searched and could not be read. No source checks the scaling of
  Ganymede's curve with gravity: against the 47 craters of Pluto and the 23
  of Charon that Bray et al. (2025) measure are 20 and 27 % shallower than
  it in the median. Nothing was compared under Rhea's gravity, 0.26 m/s²: on
  Enceladus the law is an extrapolation. There the relief is
  the noise's, and depends on the cells: the `enceladus-like` moon of seed 1
  spans 6.8 km from lowest to highest point on 15 km cells and 1.8 km on
  2 km cells, where Park et al. (2024) measure 7.0 km on Enceladus, at
  0.5 km (#1653). Europa's craters
  turn shallow from 8 km, for its thin warm shell; the law waits for 30 km
  (#1608). Titan's are 250 to 800 m shallower than Ganymede's (Schurmeier et
  al. 2024), which the law ignores (#1646). Every icy crater is dug at
  today's depth: craters that sink with age, and Ganymede's older ones,
  which Schenk et al. (2004) draw shallower, are left out.
- **Basin relief rests on two fits of one abstract.** Baker et al.'s
  (2012) lunar fit is loose ($R^2$ = 0.37, an exponent of 0.44 ± 0.48),
  and they do not say which cause sets Mercury's shallower basins:
  thermal evolution, gravity or the target. The rewrite reads the
  difference as gravity's, interpolated in $\ln g$ between the two
  bodies and held at Mercury's share above its gravity, a choice no
  source checks. So is anchoring rock's basins on the Moon's measured
  15 km transition (`MOON_TRANSITION_KM`) scaled by $1.62/g$ below the
  Moon's gravity rather than on the body's own transition, which the
  planets' rock strength puts at 18.3 km on the Moon. The fits are of the freshest basins, Mercury's in its
  northern hemisphere only, and their diameter range is shown only in a
  figure; the share is applied to every basin from the protobasins on,
  through the ring transition, with the basins' rims, peaks and rings in
  the same ratio. Baker et al. find Mercury's peak rings "generally
  larger" than the Moon's (their section 2), where the rewrite lowers
  them with the depth. Williams & Zuber's lunar depth, not Baker's
  lunar fit, carries the ratio: at 200 km it gives 4.56 km against
  Baker's 3.60, so a Mercury basin of 200 km is 4.02 km deep against
  Baker's Mercury fit's 3.17, and one of 300 km 4.87 km against 4.44.
- **No multi-ring basins.** The largest basins, up to one to two radii,
  are peak-ring craters scaled up. Orientale's rings of scarps are not drawn:
  their onset does not scale as $1/g$ and no rule scales it from the Moon.
- **The flux from the orbit is a sketch.** The chronology is the Moon's,
  scaled by a flux and a crater size drawn from the orbit. The asteroids'
  supply is one belt (at $2.7\sqrt{L}$ AU in legacy, at the ice line in
  the rewrite) whose crossers spread as a
  Rayleigh law of eccentricity, its spread calibrated on Mars and bounded
  by a calibrated ceiling of six times the Moon's crossers (no source gives
  the impact rate of a planet between Mars and the belt), not the
  drawn belts nor the resonances that feed near-Earth asteroids; comets
  only enter through the system's impact factor. The encounter speed
  scales as the orbital speed, which puts Mars's impacts at 14.9 km/s
  where Le Feuvre & Wieczorek find about 10, and Mercury's at 28 where
  they find 43: the rule's crater sizes stay within 20 % of the targets
  above, but its speeds are not theirs. Mercury, Venus and Earth come out
  13 to 19 % below Le Feuvre & Wieczorek's fluxes (Venus at the edge of
  the tests' 20 %).
- **A giant's comets are the asteroids' rule moved out.** Its moons'
  heliocentric flux is the asteroid rule's at the giant's orbit (its
  crossers there are the near-Earth population's, its speed the orbital
  speed's scaling), not a comet population: no source ties the two, nor
  gives a rate for a giant of any mass and orbit. It lands on Jupiter's
  and Saturn's moons, but gives Uranus's 5 to 8 times fewer impacts than
  Nesvorný et al. (2023). The published rates themselves differ: Brasser
  et al. (2025) find 1.9 to 3.7 times fewer than theirs on the fifteen
  moons both give, so that the rule is 1.7 to 3.1 times over them round
  Jupiter and Saturn, and 0.4 to 0.65 times theirs round Uranus.
- **A moon's craters are rock's, all around it.** The crater size takes the
  impactor's density as the Moon's: a comet's, lower, would dig smaller
  craters. The leading side, struck more often than the trailing one, is
  not told apart (#961), and the flux through time is the lunar
  chronology's, not a comet population's.
- **The deep past of old surfaces lacks its oldest craters.** At most twice
  the kept count is drawn per octave. Where an octave formed more than that
  (craters of 1 km on surfaces older than about 4.2 Ga, sub-km ones at
  4 Ga), the oldest are never drawn, so going far back in time shows fewer
  craters than equilibrium would.
- **Small craters outlast Fassett & Thomson's.** The diffusion matches their
  1 km crater (52 %) and nearly their 300 m one, but craters wear out (below
  3 % of their relief) only under about 170 m, where they find craters
  smaller than 200 to 300 m "degraded beyond recognition". It only shows in
  the detail tiles of old surfaces: base-map craters lose under 1 %.
- **Calibrations with no source.** The wet-era wear (a 20 km crater keeping
  $1/e$ of its relief after 0.1 Ga of water, larger ones in proportion) gives
  worn Noachian craters on `mars-like`, but no study fixes these numbers.
  `SATURATION` (a tenth of hexagonal packing) is a choice: real equilibrium
  densities vary. The rewrite's 0.15 is Hartmann's (1984) lunar highlands at
  60 km, read through Minton et al. (2019); the original was not read.
  The passage from Pike's simple bowl to his complex depth, from 1 to 1.5
  transitions (`craters::COMPLEX_RAMP`), is legacy's: his two fits do
  not meet, and no source gives how wide the passage is (Pike's 1980
  spread of the Moon's changes of shape, 10 to 20 km, is one of shapes,
  not of depths).
  The shape of a crater past Pike's depth and rim is legacy's, with no
  source found in the constants study of #634: the ejecta's reach (3
  radii, thinning out from 2), the rim's and the ejecta's irregularity
  (6 % and 40 %, from the second and the third harmonic), the 15 % of
  the old relief kept inside, the rim standing on its ground from half a
  radius and giving way to the ejecta between 0.92 and 1.08 radii, the
  wall rising as the power 1.6 of the distance from the floor, the
  central peak at 0.3 and the peak ring at 0.18 of the depth, the peak
  0.13 radius wide and the ring at 0.5 radius, 0.07 wide, the flat floor
  from 0.25 to 0.6 radii between a crater at the transition and one
  sixteen transitions wide, the site's level read at 0.7 radius, and the
  rim growing to its height on a crater three times the smallest drawn. So is the smallest crater
  the world draws, 4 cells, below which a rim is a ring of dots. So is
  the largest: the draw's last octave of diameters is the one that holds
  the body's radius, so craters stay under a bound between one and two
  radii (2048 km, 1.18 radii, on the Moon, which cannot draw South
  Pole–Aitken). The largest basins observed range from 0.15 radius
  (Valhalla on Callisto) to about 1.9 (Rheasilvia on Vesta), and the one
  limit found, before a body shatters, is about 1.2 radii for ice and 1.6
  for rock, on bodies of radius up to 265 km (Leliwa-Kopystynski et al.
  2008, abstract; Vesta lies above it, unexplained). Their table, and a
  limit for bodies held by gravity, were searched and not found
  ([Wiki study 67](https://github.com/cyboooooorg/map-generator/wiki/67-the-largest-crater-a-body-holds),
  #1146). The rays fade with `1/e` in 250 Ma, gone in about 1 Ga,
  chosen for the time scale of the Moon's young craters, not fitted. The ice
  factor 0.4 is one crater depth ratio, 1.1 km on Ganymede against
  2.8 km from Pike's law on the Moon at 26 km, which Schenk (2002) gives
  as a depth that begins to fall below the complex-crater trend, applied to
  every complex crater. The rewrite applied it to a law already lowered by
  ice's small transition, so counted ice twice (0.31 km at 26 km), until
  #507 gave icy craters their own curve.
- **The air filter is a fit.** `0.1 km × c^0.75` on the column matches
  Venus's smallest craters (3.2 km, where the air stops primary craters
  under 2 to 3 km, Phillips et al. 1991 and Herrick & Phillips 1994; the
  smallest observed is 1.5 km) and Mars's
  (4 m against craters of a few metres) roughly. It ignores what the
  impactor is made of: on Earth iron bodies get through where stony ones
  of the same size do not. On Titan it thins craters only up to about
  6 km, where its air depletes them up to about 20 km (Wood et al. 2010):
  its methane rain's wear (erosion half Earth's) removes most of the rest.
- **The rewrite's terrain: one unit per planet (#957).** The system
  engine publishes each surface's terrain unit, what last renewed it and
  its age (`system::terrain`, laws and ages in
  `science::surface_age`), from the rules below. A world with plates,
  unless an ice crust covers it (see the ice lid below), is aged at the mean age of Earth's ocean crust, 64.2 Myr (Seton et al.
  2020, `PLATES_SURFACE_AGE`): its sea floor is most of its surface, and
  its land keeps a crater record only as long as erosion lets it
  (complete above 6 km only, as later papers report Hergarten & Kenkmann
  2015). It replaces the legacy's 0.2 to 0.6 Ga, which cited no
  source; continents are not a unit of their own. The episodic and
  heat-pipe regimes draw their age within Venus's 0.3 to 0.8 Ga (Strom,
  Schaber & Dawson 1994; McKinnon et al. 1997) and Io's 0 to
  1 Myr (no impact crater, resurfaced near 0.1 cm a year, Johnson et
  al. 1979). No unit is older than its planet (a
  young episodic planet is not 0.3 Ga old), a bound the legacy did not
  apply.
- **A stagnant lid keeps 0.80 to 0.95 of its planet's age (#982).** As
  the legacy's map did, the system draws each unit's age within its
  renewal's range, from the body's own sub-seed (`planet/terrain`), so
  that the timeline carries the drawn age and the craters read it
  (`system::terrain`). A stagnant lid, rock or ice, and an ice lid
  over any regime keep a share of their model age
  (`STAGNANT_AGE_SHARE`); plates keep their mean, which
  no source spreads. The share is the age that gives the surface's mean
  density of large craters, which its oldest units set, and the whole
  range is a calibration. Its upper bound, 0.95, lets a surface be as old
  as the Moon's saturated highlands, above Mercury's oldest surfaces,
  4.0 to 4.1 Ga, 0.90 of 4.57 Ga (Marchi et al. 2013). Its lower bound,
  0.80, sits a little under Mars, whose Hesperian and Amazonian plains
  cover 55 % of it (Tanaka et al. 2014) and which comes to about 0.84 by
  Neukum's chronology ([the study on #982](https://github.com/cyboooooorg/map-generator/issues/982#issuecomment-7457942661), a computation on
  assumed unit ages, not a published value): no source read gives a
  stagnant lid whose large craters are younger than about 3.5 Ga. The
  legacy's 0.7, unsourced, is dropped: a 3.2 Ga surface keeps about 5 %
  of the large craters of a 4.0 Ga one. A liquid cycle draws its share
  within Titan's 0.2 to 1 (`LIQUID_CYCLE_AGE_SHARE`, Neish & Lorenz 2012)
  in air of 0.1 bar or more, sliding to the stagnant lid's range at
  0.01 bar along the same log-pressure ramp as its age, so that the
  drawn age is continuous in pressure too (a calibration, no source for
  the slide; the legacy's jumped from 0.7 to 0.2). The
  volatile ice below is the legacy's: the rewrite has none yet (#964
  needs the climate's frost cover published).
- **The rewrite's impacts: the Solar System's impactors, a belt at the
  ice line (#958).** The system engine publishes each surface's impact
  flux and crater size against the Moon's (`Surface::impacts`,
  `system::impacts`, laws and constants in `science::impacts`),
  by the rule of the flux from the orbit above, with two changes. The
  impactors $I$ are the Solar System's, 1, for every planet: the legacy's
  system impact factor (`belts::impact_factor` times
  `giants::impact_factor`) needs the drawn belts, which come with T8, and
  a view of the giant beyond the orbit. The belt sits at the disk's ice
  line, $2.7 M_\star$ au (Ida & Lin 2005, `science::orbit::ice_line`), the
  system's only ice line, not at the legacy's $2.7\sqrt{L}$ au: the two
  agree for the Sun, so the Solar System's look-alikes keep their values,
  but around a 0.2 M☉ dwarf of 0.005 L☉ the belt moves from 0.19 to
  0.54 au. A moon
  adds its planet's gravity since engine 133 (#977). The values are
  those of the keyframe's date; how they add up over a surface's age is
  the world's (#634, then #960 across keyframes). Without the Earth's focusing, the Moon
  gets exactly its own flux, but a crater 0.95 times its own: its impact speed
  rebuilt from Earth's encounter speed (17.3 km/s) is not its cited
  19.7 km/s, the gap noted above.
- **An ice lid's age follows its heat by a calibration.** A world with an
  ice crust keeps `1 / (1 + (F / 10 mW/m²)⁴)` of the
  surface age a rock lid would (its drawn share of its planet's age,
  `STAGNANT_AGE_SHARE`, as the legacy's map did), `F` its internal heat
  flux, radiogenic,
  tidal and secular (`science::surface_age::ICE_LID_HALF_FLUX`). The law
  is a calibration that puts Callisto (2 to 5 mW/m² in the model) and
  Ganymede's dark terrain near 4 Ga and Europa (about 29 mW/m² of tides
  and rock, 35 of tides alone when it was fitted, before system engine 113)
  at 64 Ma before the share drawn, within its 40 to 90 Ma (Zahnle et al.
  2003; Bierhaus et al. 2009). The Europas asked by name, seeds 1 to 8, come
  out 3 to 81 Ma old, 32 at the median (0.5 to 18 before). No study read for these pages gives a surface age as
  a function of an ice shell's heat flux: the crater counts of the Galilean moons
  (Zahnle et al. 2003) give ages, not the law, so the law was fitted to
  them. Past the 35 mW/m² of the fit the law is an extrapolation, kept on purpose
  (#1041). Of the 8 ice lids of seeds 1 to 300 (engine 39), four lie
  past it. Two are just past it, at 40 and 42 mW/m², aged 12 and
  5.6 Myr, younger than Europa's 40 to 90 Ma. Two are hot young worlds, at
  249 and 343 mW/m², aged 523 years and 19 years. These two ages stay under Io's bound (younger
  than 1 Myr) and keep no crater at any grid. An age of decades is the
  law's arithmetic, not a resurfacing rate: an age read from the rate at
  which eruptions bury craters is #1046.
  The ice crust renews its surface whatever its silicates do (#560,
  engine 39): after a liquid cycle (Titan) and before the regime's own
  renewal, plates, episodic or heat pipe included. 5 % of water or more
  is a layer of water and ice about 85 km deep on a Ganymede and 600 km
  on an Earth, so mantle plates do not reach the surface; mobile ice
  tectonics, Europa's (Kattenhorn & Prockter 2014, *Nature Geoscience*
  7, 762, doi:10.1038/ngeo2245), is the ice shell's, driven by the heat
  flux the law reads. Before engine 39 only a stagnant lid read the ice
  crust: an ice world over plates kept the ocean floor's 64.2 Myr.
  Ganymede's two terrains are two units (the tidal episode below);
  Enceladus's young south pole (its model's tides give it a quarter of the
  heat it radiates) is not told apart, Enceladus taking its old plains'
  age (Triton's young surface is the volatile-ice unit below).
- **A past tidal episode renews part of a resonant moon (Ganymede).**
  A moon of a resonant chain of three or more, not its innermost, was
  captured into it after its inner moons had locked, through Laplace-like
  three-body resonances that pumped its eccentricity for a while:
  Ganymede's to about 0.07, tidal heating several hundred times today's,
  enough to resurface its grooved terrain (Showman & Malhotra 1997,
  Icarus 127, 93, doi:10.1006/icar.1996.5669;
  `TIDAL_EPISODE_ECCENTRICITY`). That is the source's scope: a moon
  locked in a 2:1 pair alone gets no episode (an outer moon's forced
  eccentricity in a pair is small, Dione's about 0.002). Over an ice
  crust the episode leaves a `TidalEpisode` terrain unit
  (`system::terrain::tidal_episode`):
  - **who**: a moon of a 2:1 chain of three or more, not its innermost
    (`system::moons::laplace_members`, for the drawn chains). The asked
    `europa-like` and `ganymede-like` carry the flag as an input (#566):
    their resonant partners are not drawn;
  - **when**: `TIDAL_EPISODE_AGE_SHARE` = 0.44 of the moon's age, for every
    moon: a calibration on Ganymede, 2.0 Ga at 4.57 Ga, the age crater counts
    give its grooved terrain (Zahnle et al. 2003, model A, which could not be
    read; Pappalardo et al. 2004 cite it for a nominal age of about 2 Ga, in a
    range from 0.4 to over 4 Ga). The rewrite has no capture model to date the
    episode by, so the share is the same for every moon, and the moons track
    (T4, #606) may replace it. The legacy dated each drawn moon by its
    capture, and scattered the age;
  - **how much**: `TIDAL_EPISODE_SHARE` = 65 % (Ganymede's light
    terrain, its dark materials covering 35 %, Collins et al. 2013, USGS
    SIM 3237; a calibration, no law says why the episode stopped short)
    times the share an ice lid would renew at the episode's flux
    (`1 − 1 / (1 + (F / 10 mW/m²)⁴)`, the tide at e = 0.07 on the moon's
    present orbit, `ICY_K2_OVER_Q`). Ganymede's episode heats it about
    0.18 W/m², so the share is 65 %; a small or distant moon, barely
    heated, keeps more of its surface, and a patch under 1 %
    (`TIDAL_EPISODE_MIN_SHARE`, a calibration with no source found) is
    no unit;
  - **who keeps it**: only an ice crust's lid; a moon whose lid is
    younger than the episode (Europa) keeps one unit, a rocky moon (Io)
    none; the innermost moon of a chain, a moon of a pair alone, and a
    moon in no chain (Callisto) have no episode.

  `ganymede-like` has the two units, the grooved terrain and its dark
  terrain on the ice lid's age; `europa-like` has one. In the free-seed
  census of the drawn moons (tier 3, `moons_census::asked_moon_terrain`,
  seeds 1 to 32), 8 of 41 drawn icy moons carry an episode (20 %, system
  engine 128; the legacy's 58 of 449, 13 %). Until engine 128 the
  `ganymede-like` of seed 8 kept enough air for a liquid cycle (#1361).
- **The two terrains of Ganymede are placed as lanes** (#1607, [Wiki study
  122](https://github.com/cyboooooorg/map-generator/wiki/122-ganymedes-terrains-as-regions)).
  The bright terrain of a tidal episode cuts the old dark one into a
  "polygonal patchwork" (Pappalardo et al. 2004). `relief::terrain` draws
  lanes, stretches of great circles at random places and directions, until
  they cover the unit's share, and the field `surface.terrain` says how each
  cell's ground was last renewed. Each unit keeps the craters centred on its
  own ground, at its full density. The lanes cut the craters older than them,
  rims and ejecta too. The edges are sharp, as mapped.
  - **the lanes' size**: 100 to 900 km wide and 1,000 to 8,000 km long on
    Ganymede, even in the logarithm, scaled with the moon's radius. A
    calibration: no law was found that says where the lanes go. The source
    gives widths of "10s to 100s of kilometers"; lanes under 100 km are left
    out, for they leave no dark block the size of Galileo Regio, 8.9 % of the
    globe (derived, as a round cap 3,200 km across, NASA's figure; another,
    4,439 km, was seen without its source and would give 17 %). Over sixteen
    draws the largest dark block covers 4 to 14 %;
  - **the share**: counted on 20,000 points, the same on every grid. A lane
    stays if it brings the lanes nearer to the share, so they end within half
    a lane of it, at most 4 % of the globe, and under twice a small share;
  - **the height**: the bright terrain lies 250 m under the dark one. A
    calibration, the middle of the 0 to 500 m between them (Schenk et al.
    2021); the grooved terrain "generally lies lower" (Pappalardo et al.
    2004);
  - **left out**: the grooves of the bright terrain and the dark terrain's cover
    of non-ice material (#1607), its furrows, and the places of every other
    body's units (#552), whose craters stay mixed over the sphere.
- **A liquid cycle renews a stagnant lid's surface (Titan).** A world in
  the stagnant regime with air of 0.01 bar or more over liquid water,
  hydrocarbons or nitrogen gets one `LiquidCycle` terrain unit
  (`science::surface_age::liquid_cycle_age`), 0.2 to 1 Ga old instead
  of its planet's age: Titan keeps about 60 craters, a
  crater retention age of 0.2 to 1 Ga (Neish & Lorenz 2012,
  doi:10.1016/j.pss.2011.02.016; `LIQUID_CYCLE_RETENTION` = 1 Ga,
  scattered by `LIQUID_CYCLE_AGE_SHARE` = 0.2 to 1). The model age is
  1 Ga from 0.1 bar up and rises with the log of the pressure to the
  planet's age at 0.01 bar, so that it is continuous in pressure (a
  calibration, no source for the interpolation); the rewrite slides the
  drawn share the same way (#982, above), where the legacy's jumped. The 0.01 bar (`ERODING_PRESSURE`) is a
  calibration too: water's triple point, 0.006 bar, rounded up, under
  which the legacy kept no liquid; no source gives the pressure under
  which a liquid cycle stops renewing a surface. Plate, episodic and heat-pipe regimes keep
  their own, faster, ages; Mars and Mercury (no liquid) stay old. A
  nitrogen sea takes the hydrocarbons' age, in the rewrite too, and in
  the legacy only their erosion as well
  (`HYDROCARBON_EROSION`, 0.5, as `NITROGEN_EROSION`; the rewrite's
  world has no erosion factor): nitrogen rain and
  rivers are analogous to Titan's methane cycle, and no source gives them
  their own, an assumption (issue #558). In the legacy's census, of the 38 nitrogen-sea planets of 500
  drawn systems (`planet_census 500`), the 29 under a stagnant lid change surface age
  (the others have plates, a faster renewal), all 38 gain erosion.
- **Mobile volatile ice renews the surface (Triton).** *Legacy only:
  the rewrite has no volatile-ice unit yet (#964).* A body whose air
  is in vapour equilibrium with a nitrogen or methane frost (the
  condensate of `atmosphere::condense` under the gas's triple point or
  its sea's freezing point, `climate::frost`; carbon monoxide is not a
  gas of the model) gets a `VolatileIce` terrain unit whose share is the
  frost's share of the disc (`albedo::cover`, `frost_bar /
  FROST_LAYER_BAR`); the unit under it keeps the rest. Triton's surface
  keeps 10 to 100 Ma of craters (Schenk & Zahnle 2007, Icarus 192, 135,
  doi:10.1016/j.icarus.2007.07.004: `VOLATILE_ICE_RETENTION_GYR` = 0.1
  Ga, scattered by `VOLATILE_ICE_AGE_SHARE` = 0.1 to 1). Triton's N2
  frost covers all of its disc, so the unit is the whole surface and the
  map reads under 0.1 Ga. The SO2 frost of Io is not mobile ice: its
  heat pipe renews faster.
- **Sea floors are cleared by the preset, not by plates.** *The
  rewrite does the same with the sea of its ocean share, with no
  preset.* A crater on the
  floor of a sea that still fills the basins leaves nothing on any world,
  whatever its tectonic regime: the rule reads only the sea, and plate
  recycling is not modelled apart.
- **The slider stops at the wet era.** *Legacy only: the rewrite has no
  epochs.* Worlds with liquid water today offer
  no epochs, and dry worlds stop at the end of their wet era: before it,
  rivers and lakes would change too.

## Sources

1. Neukum, G., Ivanov, B. A. & Hartmann, W. K. 2001, "Cratering records in
   the inner Solar System in relation to the lunar reference system",
   *Space Science Reviews* 96, 55–86,
   [doi:10.1023/A:1011989004263](https://doi.org/10.1023/A:1011989004263).
   The chronology; its coefficients checked in Marchi et al. 2009.
2. Marchi, S., Mottola, S., Cremonese, G., Massironi, M. & Martellato, E.
   2009, "A new chronology for the Moon and Mercury", *Astronomical
   Journal* 137, 4936–4948,
   [doi:10.1088/0004-6256/137/6/4936](https://doi.org/10.1088/0004-6256/137/6/4936),
   preprint [arXiv:0903.5137](https://arxiv.org/abs/0903.5137).
3. Hartmann, W. K. 2005, "Martian cratering 8: Isochron refinement and the
   chronology of Mars", *Icarus* 174, 294–320,
   [doi:10.1016/j.icarus.2004.11.023](https://doi.org/10.1016/j.icarus.2004.11.023).
   The slopes as given on Hartmann's [isochron
   page](https://www.psi.edu/epo/resources/special-topics-in-planetary-science/isochrons-for-martian-crater-populations)
   at the Planetary Science Institute.
4. Head, J. W. et al. 2010, "Global distribution of large lunar craters:
   implications for resurfacing and impactor populations", *Science* 329,
   1504–1507,
   [doi:10.1126/science.1195050](https://doi.org/10.1126/science.1195050);
   NASA Scientific Visualization Studio, [Counting craters on the
   Moon](https://svs.gsfc.nasa.gov/3662).
5. Gault, D. E. 1970, "Saturation and equilibrium conditions for impact
   cratering on the lunar surface: criteria and implications", *Radio
   Science* 5, 273–291,
   [doi:10.1029/RS005i002p00273](https://doi.org/10.1029/RS005i002p00273).
6. Xiao, Z. & Werner, S. C. 2015, "Size-frequency distribution of crater
   populations in equilibrium on the Moon", *JGR Planets* 120, 2277–2292,
   [doi:10.1002/2015JE004860](https://doi.org/10.1002/2015JE004860).
7. Melosh, H. J. & Ivanov, B. A. 1999, "Impact crater collapse", *Annual
   Review of Earth and Planetary Sciences* 27, 385–415,
   [doi:10.1146/annurev.earth.27.1.385](https://doi.org/10.1146/annurev.earth.27.1.385).
8. O'Keefe, J. D. & Ahrens, T. J. 1993, "Planetary cratering mechanics",
   *JGR Planets* 98, 17011–17028,
   [doi:10.1029/93JE01330](https://doi.org/10.1029/93JE01330).
9. Silber, E. A., Osinski, G. R., Johnson, B. C. & Grieve, R. A. F. 2017,
   "Effect of impact velocity and acoustic fluidization on the
   simple-to-complex transition of lunar craters", *JGR Planets* 122,
   800–821,
   [doi:10.1002/2016JE005236](https://doi.org/10.1002/2016JE005236),
   preprint [arXiv:1704.04247](https://arxiv.org/abs/1704.04247).
10. Barnouin, O. S. et al. 2012, "The morphology of craters on Mercury:
    results from MESSENGER flybys", *Icarus* 219, 414–427,
    [doi:10.1016/j.icarus.2012.02.029](https://doi.org/10.1016/j.icarus.2012.02.029).
    Mercury's transition, Mars's (after Garvin & Frawley 1998), and Pike's
    explanation.
11. Pike, R. J. 1977, "Size-dependence in the shape of fresh impact craters
    on the Moon", in *Impact and Explosion Cratering*, Pergamon, 489–509
    ([ADS](https://ui.adsabs.harvard.edu/abs/1977iecp.symp..489P)); depth
    laws as quoted by Feoktistova, E. A. & Ipatov, S. I. 2021, "Depths of
    Copernican craters on lunar maria and highlands", *Earth, Moon, and
    Planets* 125, 1,
    [doi:10.1007/s11038-021-09538-y](https://doi.org/10.1007/s11038-021-09538-y),
    preprint [arXiv:2103.00291](https://arxiv.org/abs/2103.00291).
12. Baker, D. M. H. et al. 2011, "The transition from complex crater to
    peak-ring basin on the Moon", *Icarus* 214, 377–393,
    [doi:10.1016/j.icarus.2011.05.030](https://doi.org/10.1016/j.icarus.2011.05.030)
    (abstract).
13. McGetchin, T. R., Settle, M. & Head, J. W. 1973, "Radial thickness
    variation in impact crater ejecta: implications for lunar basin
    deposits", *Earth and Planetary Science Letters* 20, 226–236,
    [doi:10.1016/0012-821X(73)90162-3](https://doi.org/10.1016/0012-821X(73)90162-3).
14. Fassett, C. I. & Thomson, B. J. 2014, "Crater degradation on the lunar
    maria: topographic diffusion and the rate of erosion on the Moon", *JGR
    Planets* 119, 2255–2271,
    [doi:10.1002/2014JE004698](https://doi.org/10.1002/2014JE004698).
15. Forsberg-Taylor, N. K., Howard, A. D. & Craddock, R. A. 2004, "Crater
    degradation in the Martian highlands", *JGR Planets* 109, E05002,
    [doi:10.1029/2004JE002242](https://doi.org/10.1029/2004JE002242).
16. Bland, P. A. & Artemieva, N. A. 2006, "The rate of small impacts on
    Earth", *Meteoritics & Planetary Science* 41, 607–631,
    [doi:10.1111/j.1945-5100.2006.tb00485.x](https://doi.org/10.1111/j.1945-5100.2006.tb00485.x).
17. Schaber, G. G. et al. 1992, "Geology and distribution of impact craters
    on Venus: what are they telling us?", *JGR Planets* 97, 13257–13301,
    [doi:10.1029/92JE01246](https://doi.org/10.1029/92JE01246).
18. Strom, R. G., Schaber, G. G. & Dawson, D. D. 1994, "The global
    resurfacing of Venus", *JGR Planets* 99, 10899–10926,
    [doi:10.1029/94JE00388](https://doi.org/10.1029/94JE00388).
19. Daubar, I. J., McEwen, A. S., Byrne, S., Kennedy, M. R. & Ivanov, B.
    2013, "The current martian cratering rate", *Icarus* 225, 506–516,
    [doi:10.1016/j.icarus.2013.04.009](https://doi.org/10.1016/j.icarus.2013.04.009).
20. Boehnke, P. & Harrison, T. M. 2016, "Illusory Late Heavy
    Bombardments", *PNAS* 113, 10802–10806,
    [doi:10.1073/pnas.1611535113](https://doi.org/10.1073/pnas.1611535113).
21. Schenk, P. M. 2002, "Thickness constraints on the icy shells of the
    galilean satellites from a comparison of crater shapes", *Nature* 417,
    419–421,
    [doi:10.1038/417419a](https://doi.org/10.1038/417419a). Read in the
    NASA NTRS copy: at a diameter of about 26 km on Ganymede and Callisto,
    "crater depths begin to decrease slightly (d ≈ 1.1 ± 0.3 km)". The
    ratio of 0.4 to the Moon is computed here from Pike's law.
22. NASA, [Io](https://science.nasa.gov/jupiter/jupiter-moons/io/), and
    NASA Space Science Data Coordinated Archive, [planetary fact
    sheet](https://nssdc.gsfc.nasa.gov/planetary/factsheet/) (surface
    gravities).
23. Le Feuvre, M. & Wieczorek, M. A. 2011, "Nonuniform cratering of the
    Moon and a revised crater chronology of the inner Solar System",
    *Icarus* 214, 1–20,
    [doi:10.1016/j.icarus.2011.03.010](https://doi.org/10.1016/j.icarus.2011.03.010).
    Read in the [HAL copy](https://hal.science/hal-00768797): the Moon's
    mean impact speed of 19.7 km/s (the text beside Table 3; checked
    again for #958 in the HAL accepted manuscript) and Table 3, impact
    rate, mean
    impact speed and gravity against the Moon's.
24. Holsapple, K. A. & Housen, K. R., "Craters from impacts and
    explosions", the notes behind Holsapple's cratering calculator (read
    for the legacy; the site was unreachable when #958 checked it again,
    see 37):
    the gravity-regime π-scaling and "for wet and rocky targets [µ] is about
    0.55", after Holsapple, K. A. 1993, "The scaling of impact processes in
    planetary sciences", *Annual Review of Earth and Planetary Sciences*
    21, 333–373.
25. Tedesco, E. F. & Désert, F.-X. 2002, "The Infrared Space Observatory
    deep asteroid search", *Astronomical Journal* 123, 2070–2082 (abstract
    read): (1.2 ± 0.5) × 10⁶ main-belt asteroids larger than 1 km.
26. Mainzer, A. et al. 2011, "NEOWISE observations of near-Earth objects:
    preliminary results", *Astrophysical Journal* 743, 156,
    [arXiv:1109.6400](https://arxiv.org/abs/1109.6400) (abstract read):
    981 ± 19 near-Earth asteroids larger than 1 km.
27. Zahnle, K., Schenk, P., Levison, H. & Dones, L. 2003, "Cratering
    rates in the outer Solar System", *Icarus* 163, 263–289,
    [doi:10.1016/S0019-1035(03)00048-4](https://doi.org/10.1016/S0019-1035(03)00048-4).
    Europa's surface 40 to 90 Ma old; Callisto's and Ganymede's dark
    terrain about 4 Ga; the impactors of the giants' moons ecliptic comets
    focused by the giant, Jupiter struck by 0.005 (+0.006, −0.003) comets
    of 1.5 km or more a year (abstract).
28. Neish, C. D. & Lorenz, R. D. 2012, "Titan's global crater
    population: a new assessment", *Planetary and Space Science* 60,
    26–33,
    [doi:10.1016/j.pss.2011.02.016](https://doi.org/10.1016/j.pss.2011.02.016).
    About 60 craters on Titan.
29. Artemieva, N. & Lunine, J. 2003, "Cratering on Titan: impact melt,
    ejecta, and the fate of surface organics", *Icarus* 164 (abstract, as
    summarised by a search): impactors over 1 km hardly affected by
    Titan's air, those well under it strongly decelerated and broken up.
30. Wood, C. A. et al. 2010, "Impact craters on Titan", *Icarus* 206
    (abstract, as summarised by a search): 24 possible craters under
    20 km, consistent with an air that destroys most but not all small
    impactors (Ivanov, Basilevsky & Neukum 1997).
31. Nesvorný, D., Dones, L., De Prá, M., Womack, M. & Zahnle, K. J. 2023,
    "Impact rates in the outer Solar System",
    [arXiv:2307.15670](https://arxiv.org/abs/2307.15670) (read): Tables 1
    to 3 give Zahnle et al. (2003)'s impact probabilities of the moons of
    Jupiter, Saturn and Uranus beside their own (Io 1.4 × 10⁻⁴, Europa
    6.6 × 10⁻⁵, Ganymede 1.2 × 10⁻⁴, Callisto 6.1 × 10⁻⁵; Mimas
    1.7 × 10⁻⁶, Titan 5.4 × 10⁻⁵), and the rate per unit area of a moon
    far inside its planet's sphere of influence as $1/(a\,v_\infty^2)$;
    the mean impact speeds and the times between impacts of bodies over
    1 km are those of the table of the moons above.
32. Seton, M., Müller, R. D., Zahirovic, S., Williams, S., Wright, N. M.,
    Cannon, J., Whittaker, J. M., Matthews, K. J. & McGirr, R. 2020, "A
    global data set of present-day oceanic crustal age and seafloor
    spreading parameters", *Geochemistry, Geophysics, Geosystems* 21,
    e2020GC009214,
    [doi:10.1029/2020GC009214](https://doi.org/10.1029/2020GC009214). The
    mean age of the ocean crust, 64.2 Myr, the plates' surface age;
    abstract read, not the full text.
33. Hergarten, S. & Kenkmann, T. 2015, "The number of impact craters on
    Earth: any room for further discoveries?", *Earth and Planetary
    Science Letters* 425, 187–192,
    [doi:10.1016/j.epsl.2015.06.009](https://doi.org/10.1016/j.epsl.2015.06.009).
    Earth's land record is complete above 6 km, erosion erasing the
    smaller craters; as later papers and the press release report it,
    the article not read.
34. McKinnon, W. B. et al. 1997, chapter on Venus's cratering in *Venus
    II* (Bougher et al., eds.), University of Arizona Press. Venus's
    surface about 0.75 Ga old, the upper end of the episodic regime's
    age; as the legacy code cites it, the chapter, its authors and pages
    not checked.
35. Johnson, T. V., Cook, A. F., Sagan, C. & Soderblom, L. A. 1979,
    "Volcanic resurfacing rates and implications for volatiles on Io",
    *Nature* 280, 746–750,
    [doi:10.1038/280746a0](https://doi.org/10.1038/280746a0). Io's
    surface resurfaced faster than craters form, at a rate near 0.1 cm a
    year (the NASA technical report's abstract; the legacy's "about 1 cm"
    is not the abstract's), the heat-pipe regime's age; the article not
    read.
36. Bierhaus, E. B. et al. 2009, chapter on Europa's craters in *Europa*
    (Pappalardo, McKinnon & Khurana, eds.), University of Arizona Press.
    Europa's surface 40 to 90 Ma old, which the ice lid's calibration
    aims at; as the legacy code cites it, the chapter, its authors and
    pages not checked.
37. Singer, K. N., Jolliff, B. L. & McKinnon, W. B. 2020, "Lunar secondary
    craters and estimated ejecta block sizes reveal a scale-dependent
    fragmentation trend", *Journal of Geophysical Research: Planets* 125,
    e2019JE006313, doi:10.1029/2019JE006313 (arXiv:2008.10132, Table S1
    read): Holsapple's scaling parameters "from a website maintained by
    Dr. Holsapple", μ = 0.55 for hard rock, wet soil and water, 0.41 for
    dry sand and lunar regolith. Read for #958, Holsapple's own site being
    unreachable.
38. Ida, S. & Lin, D. N. C. 2005, as quoted by Kennedy, G. M. & Kenyon,
    S. J. 2008, *ApJ* 673, 502,
    [arXiv:0710.1065](https://arxiv.org/abs/0710.1065): the ice line
    $2.7\,\mathrm{au} \times M_\star$ the rewrite puts the asteroid belt at.
39. NASA,
    [Moon Fact Sheet](https://nssdc.gsfc.nasa.gov/planetary/factsheet/moonfact.html):
    the Moon's surface gravity, 1.62 m/s², and volumetric mean radius,
    1737.4 km, the chronology's reference body.
40. Pike, R. J. 1980, "Geometric interpretation of lunar craters", USGS
    Professional Paper 1046-C (read): simple depths $0.196\,D^{1.010}$, rims
    $0.036\,D$ and $0.236\,D^{0.399}$, the depth inflection near 15 km,
    and eleven changes of shape "within a diameter range of 10 to 30 km
    (average, 17.5 km)" (abstract), "about 10-20 km" (p. C31). Read for
    #634 and #1147.
41. Minton, D. A., Fassett, C. I., Hirabayashi, M., Howl, B. A. &
    Richardson, J. E. 2019, "The equilibrium size-frequency distribution of
    small craters reveals the effects of distal ejecta on lunar landscape
    morphology", *Icarus* 326, 63–87,
    [arXiv:1902.07746](https://arxiv.org/abs/1902.07746) (read): Gault's
    geometric saturation and Hartmann's (1984) highlands equilibrium, as
    `SATURATION` takes them.
42. Hartmann, W. K. 1984, "Does crater 'saturation equilibrium' occur in the
    solar system?", *Icarus* 60, 56–74 (not read; through Minton et al.
    2019).
43. Baker, D. M. H., Head, J. W., Prockter, L. M. et al. 2012, "New
    morphometric measurements of peak-ring basins on Mercury and the Moon:
    Results from the Mercury Laser Altimeter and Lunar
    Orbiter Laser Altimeter", LPSC 43, abstract 1238 (read, NTRS
    20120009918, [PDF](https://www.lpi.usra.edu/meetings/lpsc2012/pdf/1238.pdf)):
    the peak-ring basin depth fits of Mercury and the Moon the rewrite's
    basin relief takes at each diameter.
44. Smith, D. E., Zuber, M. T., Neumann, G. A. et al. 2010, "Initial
    observations from the Lunar Orbiter Laser Altimeter (LOLA)", *GRL* 37,
    L18204, [doi:10.1029/2010GL043751](https://doi.org/10.1029/2010GL043751)
    (read): the Moon's range, 10.78 km to −9.12 km, 19.9 km; the lowest
    point at 70.36° S, 187.5° E, in Antoniadi.
45. Zuber, M. T. et al. 2012, "Topography of the northern hemisphere of
    Mercury from MESSENGER laser altimetry", *Science* 336, 217–220,
    [doi:10.1126/science.1218805](https://doi.org/10.1126/science.1218805)
    (read): the northern hemisphere's range, 9.85 km.
46. Osinski, G. R. et al. 2022, "Impact Earth: a review of the terrestrial
    impact record", *Earth-Science Reviews* 232, 104112,
    [doi:10.1016/j.earscirev.2022.104112](https://doi.org/10.1016/j.earscirev.2022.104112)
    (section 9.1 read): Earth's transition, about 3 km, and Dence's (1972)
    2 and 4 km.
47. Phillips, R. J. et al. 1991, "Impact craters on Venus: initial analysis
    from Magellan", *Science* 252, 288–297,
    [doi:10.1126/science.252.5003.288](https://doi.org/10.1126/science.252.5003.288)
    (abstract read): the air "appears to have prevented the formation of
    primary impact craters smaller than about 3 km".
48. Herrick, R. R. & Phillips, R. J. 1994, "Effects of the Venusian
    atmosphere on incoming meteoroids and the impact crater population",
    *Icarus* 112, 253–281,
    [doi:10.1006/icar.1994.1180](https://doi.org/10.1006/icar.1994.1180)
    (abstract read): no craters under about 2 km form.
49. Williams, K. K. & Zuber, M. T. 1998, "Measurement and analysis of
    lunar basin depths from Clementine altimetry", *Icarus* 131, 107–122,
    [doi:10.1006/icar.1997.5856](https://doi.org/10.1006/icar.1997.5856)
    (abstract read): 29 lunar craters and basins, depths fit by
    $\log d = 0.41 (\log D)^{0.57}$, a slope lower than the complex
    craters'.
50. Marchi, S., Chapman, C. R., Fassett, C. I., Head, J. W., Bottke, W. F.
    & Strom, R. G. 2013, "Global resurfacing of Mercury 4.0–4.1 billion
    years ago by heavy bombardment and volcanism", *Nature* 499, 59–61,
    [doi:10.1038/nature12280](https://doi.org/10.1038/nature12280)
    (read): Mercury's oldest surfaces, 4.0 to 4.1 Ga; its northern and
    Caloris-exterior smooth plains, 3.55 to 3.8 Ga.
51. Tanaka, K. L., Robbins, S. J., Fortezzo, C. M., Skinner, J. A. &
    Hare, T. M. 2014, "The digital global geologic map of Mars:
    chronostratigraphic ages, topographic and crater morphologic
    characteristics, and updated resurfacing history", *Planetary and
    Space Science* 95, 11–24,
    [doi:10.1016/j.pss.2013.03.006](https://doi.org/10.1016/j.pss.2013.03.006)
    (USGS SIM 3292 pamphlet, table 1, read): Noachian, Hesperian and
    Amazonian units cover 45, 29 and 26 % of Mars.
52. Kattenhorn, S. A. & Prockter, L. M. 2014, "Evidence for subduction in
    the ice shell of Europa", *Nature Geoscience* 7, 762–767,
    [doi:10.1038/ngeo2245](https://doi.org/10.1038/ngeo2245)
    (abstract read): plate-like motion and subduction within Europa's
    ice shell, not its silicates.
53. Garrick-Bethell, I. & Zuber, M. T. 2009, "Elliptical structure of the
    lunar South Pole-Aitken basin", *Icarus* 204, 399–408,
    [doi:10.1016/j.icarus.2009.05.032](https://doi.org/10.1016/j.icarus.2009.05.032)
    (read, through Wiki study 66): its iron and thorium are "well
    described by ellipses with axes measuring 2400 by 2050 km".
54. Neumann, G. A., Zuber, M. T., Wieczorek, M. A. et al. 2015, "Lunar
    impact basins revealed by Gravity Recovery and Interior Laboratory
    measurements", *Science Advances* 1, e1500852,
    [doi:10.1126/sciadv.1500852](https://doi.org/10.1126/sciadv.1500852)
    (read, through Wiki study 66): Table 1, basins of 200 km or more,
    South Pole–Aitken the largest and oldest at 2400 km.
55. Leliwa-Kopystynski, J., Burchell, M. J. & Lowen, D. 2008, "Impact
    cratering and break up of the small bodies of the Solar System",
    *Icarus* 195, 817–826,
    [doi:10.1016/j.icarus.2008.02.010](https://doi.org/10.1016/j.icarus.2008.02.010)
    (abstract read, through Wiki study 67): 21 of the largest craters on
    13 satellites and 8 asteroids; a crater up to about 1.2 R (icy) or
    1.6 R (rocky) before the body shatters.
56. Talpe, M. J. 2012, *Updated crater morphometry and crater
    morphology on the Moon and Mercury* (thesis, MIT),
    [DSpace](https://dspace.mit.edu/entities/publication/b2131035-99d1-4d74-a470-c60b6d900e11)
    (abstract read, through Wiki study 68): the Moon's transition "near
    16 km", Mercury's "near 8 km, 2 km smaller than previously
    determined".
57. Schenk, P. et al. 2021, "Compositional control on impact crater
    formation on mid-sized planetary bodies: Dawn at Ceres and Vesta,
    Cassini at Saturn", *Icarus* 359, 114343,
    [ADS](https://ui.adsabs.harvard.edu/abs/2021Icar..35914343S)
    (abstract read, through Wiki study 68): transitions scale with
    gravity "near -0.65 rather than -1".
58. Becker, K. J. et al. 2016, "First global digital elevation model of
    Mercury", LPSC 47, abstract 2959;
    the DEM: USGS Astrogeology,
    [Mercury MESSENGER Global DEM 665m v2](https://astrogeology.usgs.gov/search/map/mercury_messenger_global_dem_665m)
    (read, through Wiki study 71): 9.88 km on its 665 m grid, 9.45 km on
    15.3 km cells.
59. Showman, A. P. & Malhotra, R. 1997, "Tidal evolution into the Laplace
    resonance and the resurfacing of Ganymede", *Icarus* 127, 93–111,
    [doi:10.1006/icar.1996.5669](https://doi.org/10.1006/icar.1996.5669).
    The passage through resonances that pumped Ganymede's eccentricity to
    about 0.07 and heated it enough to resurface its grooved terrain, the
    tidal episode's source; the 0.07 checked against its abstract.
60. Collins, G. C. et al. 2013, "Global geologic map of Ganymede", USGS
    Scientific Investigations Map 3237,
    [doi:10.3133/sim3237](https://doi.org/10.3133/sim3237). Dark materials
    cover 35 % of Ganymede, nearly all the rest is light terrain; read on
    the USGS publication page, the map itself not read.
61. Schenk, P. M. et al. 2004, "Ages and interiors: the cratering record of
    the Galilean satellites", in *Jupiter: The Planet, Satellites and
    Magnetosphere*, chapter 18,
    [LASP copy](https://lasp.colorado.edu/mop/files/2015/08/jupiter_ch18-1.pdf).
62. Schurmeier, L. R. et al. 2024, "Rapid impact crater relaxation caused
    by an insulating methane clathrate crust on Titan", *Planet. Sci. J.*
    5, 211, [doi:10.3847/PSJ/ad7018](https://doi.org/10.3847/PSJ/ad7018):
    eq. 3 and Table 1, Ganymede's depths; it quotes the rims of Bray, V. J.
    et al. 2012, *Icarus* 217, 115, not read.
63. Bray, V. J. et al. 2025, "Crater dimensions on the dwarf planets",
    *Planet. Sci. J.* 6, 37,
    [doi:10.3847/PSJ/ad9fec](https://doi.org/10.3847/PSJ/ad9fec), Tables 1
    and 2.
64. Bland, M. T. & Bray, V. J. 2023, "Large shallow craters on Callisto and
    Ganymede as an inevitable result of viscous relaxation",
    [LPSC 54, abstract 2104](https://www.hou.usra.edu/meetings/lpsc2023/pdf/2104.pdf).
65. Park, R. S. et al. 2024, "The global shape, gravity field, and libration
    of Enceladus", *J. Geophys. Res. Planets* 129, e2023JE008054,
    [doi:10.1029/2023JE008054](https://doi.org/10.1029/2023JE008054),
    heights from −3.6 to 3.4 km about the best-fit ellipsoid.
66. Brasser, R., Wong, E. W. & Werner, S. C. 2025, "The current cratering
    rate on the regular satellites of Jupiter, Saturn, and Uranus",
    [arXiv:2501.17509](https://arxiv.org/abs/2501.17509) (read): the
    focusing and the mean encounter speed $\sqrt{3}\,v_K$ of Zahnle et al.
    (2003), and lower impact rates than Nesvorný et al. (2023).
67. Nesvorný, D. et al. 2024, "NEOMOD 2: An updated model of near-Earth
    objects from a decade of Catalina Sky Survey observations",
    [arXiv:2312.09406](https://arxiv.org/abs/2312.09406) (read): a body
    over 1 km strikes the Earth every 650 kyr.
68. Nesvorný, D. et al. 2023, "NEOMOD: A new orbital distribution model
    for near Earth objects",
    [arXiv:2306.09521](https://arxiv.org/abs/2306.09521) (read): an
    Earth-to-Moon ratio of 20 in number of impacts.
69. Pappalardo, R. T. et al. 2004, "Geology of Ganymede", in *Jupiter: The
    Planet, Satellites and Magnetosphere*, Cambridge University Press,
    chapter 16, [LASP copy](https://lasp.colorado.edu/mop/files/2015/08/jupiter_ch16-1.pdf).
70. Schenk, P. et al. 2021, "The topography of Ganymede (and Callisto)",
    [LPSC 52, 2228](https://www.hou.usra.edu/meetings/lpsc2021/pdf/2228.pdf).
71. NASA NSSDC, [caption of Voyager 2 image
    20608.11](https://nssdc.gsfc.nasa.gov/imgcat/html/object_page/vg2_2060811.html):
    Galileo Regio, about 3,200 km in diameter.

## See also

- [08-geology (Wiki)](https://github.com/cyboooooorg/map-generator/wiki/08-geology): the study behind
  the app's craters and time slider, sections 3, 5 and 6.
- [66-the-moon-analogue-span (Wiki)](https://github.com/cyboooooorg/map-generator/wiki/66-the-moon-analogue-span):
  what the Moon analogue's crater census measures.
- [67-the-largest-crater-a-body-holds (Wiki)](https://github.com/cyboooooorg/map-generator/wiki/67-the-largest-crater-a-body-holds):
  the largest crater against the body's radius.
- [68-the-crater-transition-at-low-gravity (Wiki)](https://github.com/cyboooooorg/map-generator/wiki/68-the-crater-transition-at-low-gravity):
  the rock strength fitted on Earth's central transition.
- [70-the-moons-span-at-the-census-grid (Wiki)](https://github.com/cyboooooorg/map-generator/wiki/70-the-moons-span-at-the-census-grid):
  the Moon's span on 15 km cells, with and without South Pole–Aitken.
- [71-mercurys-span-at-the-census-grid (Wiki)](https://github.com/cyboooooorg/map-generator/wiki/71-mercurys-span-at-the-census-grid):
  Mercury's span on 15 km cells.
- [Do all rocky planets have plate tectonics?](plate-tectonics.md): the
  other way a surface is renewed.
- [What decides whether a world has an atmosphere?](atmospheres.md): the air
  that screens small impactors.
- The README's [Impact craters](https://github.com/cyboooooorg/map-generator/blob/main/README.md#impact-craters) and
  [Epochs](https://github.com/cyboooooorg/map-generator/blob/main/README.md#epochs--a-surface-through-time) sections.
