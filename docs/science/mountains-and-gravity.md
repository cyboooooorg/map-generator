# Why are mountains lower on heavier planets?

Seen from: the planet view of a rocky world, its relief on the globe and the
map (and the **Relief** slider of the **Map** panel), and the **Gravity**
row of its **Info** panel; the form sets it through **Circumference (km)**.

## Short answer

A mountain presses on the rock beneath it with its own weight. The heavier
the planet, the more each kilometre of mountain weighs, and rock can only
bear so much before it flows or breaks. So the tallest mountain a planet can
hold is roughly inversely proportional to its surface gravity: on Mars,
with 38 % of Earth's gravity, volcanoes stand two and a half times as high
as Everest. On Earth, glaciers often wear the highest ranges down before
they reach that limit, and on small bodies the limit is set by the size of
the body itself.

## The science

![The tallest mountains of Earth, Venus, Mars, Io and Vesta against their surface gravity, with a curve falling as one over gravity through Everest](images/mountains-and-gravity-heights.svg)

### The weight of a mountain

Take a column of rock of height $h$ and density $\rho$ on a planet of
surface gravity $g$. At its base it presses down with the pressure
$\rho g h$. Rock holds only up to a certain stress, its strength $\sigma$;
beyond it, it breaks and slides, or creeps and flows. The tallest column it
can hold is therefore about

$$
h_\text{max} \approx \frac{\sigma}{\rho\,g}
$$

**In words.** The same rock holds a mountain twice as high under half the
gravity. Nothing else in the estimate depends on the planet: strength and
density are properties of the rock. Weisskopf (1975) made this kind of
estimate of the height of mountains a classic example of "qualitative
physics".

**Orders of magnitude.** Everest stands 8,848.86 m above sea level (the
joint survey of China and Nepal, 2020). Under its summit, taking a rock
density of 2.7 g/cm³ (an assumption for this example, typical of continental
rock), the pressure at sea level is
$2700 \times 9.82 \times 8849 \approx 2.3 \times 10^8$ Pa, 230 MPa. The
same pressure under Mars's gravity, 3.73 m/s² against Earth's 9.82 (NASA
fact sheets), holds a column 2.6 times as high: 23 km. Mars's highest
volcano, Olympus Mons, rises 21.1 km above the Martian datum, with almost
22 km of relief over its surroundings (Plescia 2004). Venus, with 8.87 m/s²,
should hold about 10 km; its highest point, in Maxwell Montes, lies at a
radius of 6,062 km (Pettengill et al. 1991), about 10 km above the planet's
mean radius of 6,051.84 km (Ford & Pettengill 1992).

The whole range of heights, from the deepest point to the highest, follows
gravity only loosely: it spans 30 km on Mars, 20.4 km on Earth (sea floors
included), 13 km on Venus, 19.9 km on the Moon (LOLA, Smith et al. 2010;
the NASA fact sheet's 13 km has no traceable source), and only 7 km on
Mercury, whose
gravity equals Mars's (NASA fact sheets). Gravity sets a ceiling; whether a
world comes near it depends on what builds its relief.

### Isostasy: mountains float

A mountain range is not a column on a rigid table. The crust floats on a
denser mantle, and a range sinks a root into it until the root's buoyancy
balances the range's weight (Airy 1855). For a range of height $h$ above
crust of density $\rho_c$ over a mantle of density $\rho_m$, the root's
depth $r$ follows from equal weights of the two columns:

$$
\rho_c\, g\, h = (\rho_m - \rho_c)\, g\, r
\quad\Rightarrow\quad
r = h\,\frac{\rho_c}{\rho_m - \rho_c}
$$

**In words.** Gravity cancels out: isostasy says how deep the root goes,
not how high the range can be. Its height is still limited by what the
crust can bear, which still scales as $1/g$.

**Orders of magnitude.** With densities of 2.8 g/cm³ for the crust and
3.3 g/cm³ for the mantle (typical values, assumed for this example), the
root reaches 5.6 times the height of the range: a range 5 km high stands on
a root 28 km deep.

**Thickness sets height.** The same balance, read the other way, says how
high a crust of thickness $t$ stands above a thinner one $t_o$: their tops
differ by

$$
\Delta h = (t - t_o)\left(1 - \frac{\rho_c}{\rho_m}\right)
$$

**In words.** A thick crust floats high, a thin one low, and gravity
cancels out again. Earth's continental crust is 41.1 km thick on average,
weighted by the area of each kind of province (Christensen & Mooney 1995;
Cogley 1984 finds 36 km), its mean density 2.83 g/cm³ (Christensen &
Mooney 1995); the igneous oceanic crust is 7.1 ± 0.8 km thick away from
fracture zones and hot spots (White et al. 1992). Over a mantle of
3.3 g/cm³, the continents stand $34 \times (1 - 2.83/3.3) \approx 4.8$ km
above old ocean floor. Continental crust covers 41 % of Earth's surface,
30.6 % of it under the sea (Cogley 1984): the shore lies on the
continents, not at their edge. Mars has no continents but a dichotomy:
the modal thickness of its crust is 58 km in the southern highlands and
32 km in the northern lowlands, with a mantle 600 kg/m³ denser than the
crust (Neumann et al. 2004), so $26 \times 0.6/3.5 \approx 4.5$ km for a
crust of 2.9 g/cm³.

### Erosion: often the real limit on Earth

Strength gives an upper bound. On Earth, the height of many ranges is set
by the climate instead: glaciers erode the ground above the snowline, and
the unloading lifts the land beneath. Egholm et al. (2009) found that the
maximum heights of many high ranges follow the snowline altitude, so that
"differences in the height of mountain ranges generally reflect variations
in local climate" rather than tectonics. A world whose ranges are not worn
by ice and water could keep them closer to the strength limit.

### Small bodies: the limit outgrows the body

At low gravity the estimate gives mountains larger than the body itself. On
Vesta, whose surface gravity is about 0.25 m/s² (its mass and mean radius,
NASA asteroid fact sheet), $1/g$ scaled from Everest gives 340 km: more than
Vesta's radius of about 262 km. Its tallest feature, the central mound of
the Rheasilvia impact basin, is about 22 km high and 180 km wide (Yingst et
al. 2012): small in absolute terms, but a twelfth of the body's radius.
There the shape of the whole body, not a mountain on it, is what gravity
struggles to hold round: see [Why are small moons shaped like
potatoes?](moon-shapes.md).

### What we do not know

- **Which limit binds.** Rock strength, erosion, the supply of magma for a
  volcano and the thickness of the lithosphere all set limits. Which one
  stops a given range is a question for each range.
- **Io's mountains** stand well under the $1/g$ curve. They average 6.3 km,
  the highest, Boösaule Montes, 17.5 ± 3 km (Schenk et al. 2001), and they
  look like tilted crustal blocks thrust up by compression rather than
  volcanoes: how they form may set their height more than their weight.
- **Strength is not one number.** The estimate takes one strength for all
  rock, but rock is hot or cold, dry or wet, loaded briefly or for ages.
  Venus's surface averages 737 K (NASA), yet the south-west face of Maxwell
  Montes has kilometre-scale slopes above 30° (Ford & Pettengill 1992).

## In the app

*"What you see" describes the legacy viewer (`web/`, paused during the
engine phase) and its form.*

### What you see

A rocky world's relief is drawn on the globe and the flat map, shaded by
its slopes; the **Relief** slider exaggerates it for the eye. The **Info**
panel gives the world's **Gravity**, in Earth's. A world of small
circumference (the form's **Circumference (km)**; drawn worlds run from
20,000 to 80,000 km) has low gravity and taller, more jagged ranges and
volcanoes, up to twice Earth's; a large one, lower and rounder relief. The
continents themselves and the sea floor look alike at any gravity.

### How it computes them

#### The rewrite: `world::relief`

The rewrite builds the relief of every planet whose keyframe has a
surface on the cube-sphere grid, in metres, from the physical forcings
of the timeline: radius, surface gravity, tectonic regime, heat flux and
surface liquid. It never reads what the central object is. The laws
live in `science::relief`, the passes and their tuning constants in
`world::relief`; each
number below and its source is in the [relief
study](https://github.com/cyboooooorg/map-generator/blob/main/docs/superpowers/studies/2026-11-22-relief/README.md#retained-values).

1. **Analogue.** The regime picks the body whose measured statistics the
   relief takes: Earth with plates, Mars for a stagnant, episodic or
   heat-pipe lid (a calibration, below).
2. **Continents.** A fractal noise over each cell's position on the
   sphere, lacunarity 2, persistence $2^{-H}$, from a first wavelength
   of the body's radius down to two grid cells. $H$ is the analogue's measured
   Hurst exponent above 10 km, 0.479 for Earth and 0.53 for Mars
   (Landais, Schmidt & Lovejoy 2019), where the legacy's persistence of
   0.5 meant $H = 1$, too smooth, and rounded its coasts. The crust line
   is the area quantile of the noise that leaves the analogue's
   thick-crust share above it, 41 % (Cogley 1984) or 58 % (Marinova et
   al. 2008). On a world with liquid water the noise is then measured from the
   crust line (0 on it, positive on the thick crust, negative on the
   thin), so that the height rises with the noise across the line and
   the boundary between the crusts stays sharp. The thick crust then
   carries the upper part of the noise, 1 to 2 km above the thin
   crust's on average; the platform is lowered by that much, so that
   the mean step between the crusts is Airy's (#636). Centred within
   each crust instead, the noise pulled the cells near the line across
   it: 12 % of Mars's thick crust stood below the col of its
   hypsometry. Each crust is then scaled so
   that the noise's mean Haar fluctuation at 100 km, measured on the
   noise itself, matches the analogue's there: on Earth 131 m on the
   continents and 246 m on the ocean floor (ETOPO 2022, windows wholly on
   land or wholly on the sea floor), on Mars 233 m on both (MOLA, whole
   surface), all measured for this study. The Haar fluctuation is the
   mean of $|M_2 - M_1|$, the means of the two halves of a window one lag
   long; the plain height difference over the lag is about twice as
   large on the same noise.
3. **Floating crust.** Thick crust stands above thin crust by Airy's
   balance (above), Earth's crusts (41.1 and 7.1 km, 2830 kg/m³, over
   PREM's uppermost mantle, Dziewonski & Anderson 1981,
   3380 kg/m³: 5.53 km) or Mars's (58 and 32 km, 2900 and 3500 kg/m³:
   4.46 km). The step falls from the continent's edge at the continental
   slope, 2.4°, the mean gradient of Earth's sea floor between 200 and
   2500 m deep near land (ETOPO 2022, measured for the study), over a
   distance to the crust line computed on the grid. The legacy shelf and
   platform shaping is not ported.
4. **Plates.** On a plate world, the boundaries add trenches, arcs,
   rifts, ranges and ridges (see [Do all rocky planets have plate
   tectonics?](plate-tectonics.md#the-rewrite-worldrelief-plates)).
5. **Mountains.** A ridged noise on the same spectrum, weighted by the
   plates' orogeny or, without plates, by the legacy highland provinces
   (`HIGHLANDS`), and on a world without liquid water the legacy's rolling
   plains (`DRY_PLAINS`), both ported as the calibrations they were.
   Both keep the unit they were fitted in: the plains are 3 km per unit
   of the legacy's five-octave noise, whose deviation is 0.187 of the
   rewrite's unit-variance noise. The ridged crests are divided by their
   own maximum, so the highest summit stands `MOUNTAIN_RELIEF` (Everest
   less the Tibetan plateau, 3.85 km at Earth's gravity) above its
   plateau, as that height is defined.
6. **Volcanoes.** Cones from the planet's heat flux (see [How tall do
   volcanoes grow, and how many are there?](volcanoes.md)).
7. **Gravity.** What loads the crust (mountains, boundary relief,
   cones) is multiplied by the relief scale $\min(g_0/g, 2.49)$, $g_0$
   the standard gravity, capped at Olympus Mons's relief over Everest's
   height (22 / 8.849); the floating crust and the ridges are not. A
   height measured on Mars (its noise amplitude) already stands at Mars's
   gravity, 3.73 m/s² (its mean surface gravity, NASA fact sheet; the
   same constant as the cones' Olympus Mons scaling): it is multiplied by the ratio of
   the relief scales, $s(g) / s(g_\text{Mars})$, so gravity is counted
   once. Mars sits at the cap, so this ratio is 1 at Mars's gravity and
   below it.
8. **Sea level.** The height at which the largest connected set of cells
   at or under it covers `ocean_share` of the sphere, or the nearest
   area it can reach where drowning a sill makes it jump (#773; study
   [95](https://github.com/cyboooooorg/map-generator/wiki/95-sea-level-and-detached-basins)
   of the Wiki); heights are stored relative to it. A world without
   liquid, or with a share of 0, is measured from its area-weighted
   mean, the convention of Mars and Venus. A share of 1 puts the sea at
   the highest cell. A sea of hydrocarbons or nitrogen has no share,
   only a volume: the published inventory over the liquid's density,
   methane's 451.48 kg/m³ or nitrogen's 867.22 kg/m³ at their triple
   points (NIST). Its level is the one at which the largest connected
   set holds that volume, or the nearest volume where none holds it, as
   when a sill drowns (`stats::connected_fill`, #773).
9. **Closed hollows.** On a plate world whose water sea can cover its
   whole thin crust, 59 % of the sphere, every hollow of the land keeps a
   fifth of its depth under its spill level, with its outline ([depth of the closed hollows](#depth-of-the-closed-hollows),
   a calibration, #1433, #1582). The hollows are apart from the sea, which
   keeps its cells and its level.
10. **Range.** Heights are stored in metres over ±25 km (Olympus Mons, the
   tallest known relief, stands almost 22 km; Plescia 2004), a step
   under a metre. The legacy `tanh` compression is gone.

Published hypsometry is a test, never a curve imposed on the relief.
Earth-like worlds are checked against ETOPO 2022 (29.1 % land, over 70 %
of the sea floor deeper than 1 km), Venus-like ones against Ford &
Pettengill's 80 % within 1 km of the mean. The land under 500 m, above
2 km and above 4 km and the sea floor deeper than 6 km are printed, not
asserted: W2 lacks the processes that set them
([W2 hypsometry departures](#w2-hypsometry-departures)). The Mars
highland share and H are asserted in tier 3 on a wet Mars-like world.

#### The legacy generator (`legacy-final`)

```mermaid
flowchart LR
  C["Circumference"] --> G["Gravity<br/>mass–radius<br/>relation (Zeng 2016)"]
  G --> S["Relief scale<br/>min(1/g, 2)"]
  S --> B["Mountain blend<br/>0.45 × scale"]
  B --> M["Mountain ridges"]
  S --> P["Plate boundary<br/>uplift"]
  S --> V["Volcanic cones"]
  G --> K["Crater transition<br/>9.0 Y / (ρ g)"]
```

1. **Gravity.** `rocky_gravity` in
   [`world.rs`](https://github.com/cyboooooorg/map-generator/blob/legacy-final/crates/mapgen/src/world.rs) takes the mass of a rocky
   world from the mass–radius relation $M \propto R^{3.7}$ (Zeng, Sasselov &
   Jacobsen 2016, fitted from 1 to 8 Earth masses; its coefficient, 1.002 at
   Earth's core, is taken as 1). With $r = C / C_\oplus$ and
   $C_\oplus = 40{,}075$ km, the surface gravity is
   $g/g_\oplus = \max(r^{1.7},\, 0.607\,r)$: the floor is the density of
   uncompressed rock, the Moon's 3.344 g/cm³ over Earth's 5.513 (NASA fact
   sheets), reached at 0.48 Earth radii. It is capped at 5 g (from 2.6 Earth
   radii, far beyond the fit). A moon has the gravity of its card, from its
   density (`WorldParams::gravity`), and a reloaded world keeps the gravity
   it was generated with.
2. **Mountains.** The elevation before erosion is the floating crust, plus
   the plates' uplift, plus
   `mountain × mountain_weight × mountain_blend`, plus the volcanoes
   ([`generation.rs`](https://github.com/cyboooooorg/map-generator/blob/legacy-final/crates/mapgen/src/generation.rs)). The blend is
   $0.45 \times \min(1/g,\ 2)$: 0.45 at Earth's gravity, 0.9 at the cap,
   0.14 at 3.2 g (twice Earth's size). The 0.45 is a calibration on
   Earth's hypsometry, with the platform below. Worlds with plates keep
   half the mountain weight (their other ranges follow the plate
   boundaries). Worlds without keep it whole, but only in a few highland
   provinces (`HIGHLANDS`): without plates to stack crust into ranges, a
   world is plains with its craters, basins and volcanoes. A low-frequency
   noise ramps the mountains in past its middle on about 9 % of the
   sphere, Venus's share: tesserae cover about 7–8 % of it (Ivanov & Head
   2011), highlands with them about a tenth, plains 70–80 %. Venus's
   hypsometry is unimodal, more than 80 % of it within 1 km of the mean
   radius (Pettengill et al. 1980; Ford & Pettengill 1992): with the
   rolling plains of a dry world (3 km of relief per unit of the
   continents' noise at Earth's gravity, `DRY_PLAINS_KM`, the rewrite's
   `DRY_PLAINS` of `world::relief`, scaled as
   `1/g`), the `venus-like` archetype gets 79 % within ±1 km of its
   median.
3. **Plate boundaries.** The ranges, arcs and trenches that
   [`plates.rs`](https://github.com/cyboooooorg/map-generator/blob/legacy-final/crates/mapgen/src/plates.rs) raises at plate
   boundaries are given "at Earth's gravity" and multiplied by the same
   `relief_scale`. The swell of mid-ocean ridges is not: it comes from the
   heat of young floor, not from weight (see [Do all rocky planets have
   plate tectonics?](plate-tectonics.md)).
4. **Volcanoes.** The height of cones, provincial and arc, is multiplied by
   `relief_scale` as well.
5. **Floating crust.** The continents and the sea floor are not scaled.
   A wet world's crust has a thickness, read from the continents' noise
   (`crust_thickness_km`): thin crust below a crust line, the level that
   leaves the thick crust's share of the surface above it (on a fixed grid
   whatever the resolution): 41 % with plates (Cogley's share of
   continental crust), 58 % without (Mars's southern highlands, its
   northern lowlands covering about 42 %, Marinova et al. 2008), and
   above it a slope, a shelf and a platform
   thickening inland to the full thick crust. `floating` turns the
   thickness into a height by Airy's balance, above a fixed datum (the old
   ocean floor), and lets the old floor deepen below the line by up to
   2.4 km, Parsons & Sclater's (1977) 6.4 km less their 4 km. The datum
   does not set the depths under the sea, the water's volume does: with
   Earth's ocean the old floor lies about 3.25 km under the sea on
   `earth-like` worlds and the abyss reaches about 5.65 km, shallower than
   Earth's 4 and 6.4 km, since the noise's basins have no ridges or
   margins to hold part of the water above 4 km. Worlds with plates take Earth's crust
   (41.1 and 7.1 km, 2.83 and 3.3 g/cm³: the continents 4.8 km above the
   old floor), worlds without plates Mars's dichotomy (58 and 32 km, 2.9
   and 3.5 g/cm³: the highlands 4.5 km above the lowlands; `crust_of`).
   The sea does not shape the crust: it fills the relief from its water
   (`sea_level_for_water`), so a world with less water than Earth's
   exposes its shelves, then its ocean floors. Crust floats at the same
   height under any $g$ (Airy), so none of it depends on gravity. The
   widths in the noise, the shelf (0.3 km) and the platform's inland rise
   (1.45 km), and the mountains' onset are calibrations on Earth's
   hypsometry (ETOPO 2022, NOAA NCEI, doi:10.25921/fd45-gt74): about
   0.42 km median land height, 56 % of the land under 500 m, a tenth above
   2 km, 2 % above 4 km. With Earth's ocean, `earth-like` worlds (seeds 1
   to 3, 256 × 128) keep 29–32 % land, 52–65 % of it under 500 m, 6–9 %
   above 2 km and 1.3–2.9 % above 4 km. A dry world keeps its rolling
   plains, laid from its datum. The biomes' highland band (mountain and
   snow, 2 km above the waterline) ignores the Airy step on worlds without
   plates (`highland_datum`): the height of the thick crust above the
   datum is taken off the elevation it reads, so a highland plateau counts
   as if its crust were thin, and only the relief built on it (mountains,
   volcanoes, crater rims) reaches the band. A choice, no source: Mars's
   southern highlands are cratered plains, not mountains. Measured from
   the sea, the whole plateau of `mars-like` was mountain (41 % of the
   sphere, seeds 1–3, against about 9 % before the crust floated); without
   the step, 11–16 %. On worlds with plates the band stands above the
   higher of the sea and the continental datum, the shelf break (3.09 km
   above the old floor with Earth's crust): a world with little water,
   its sea low and its continents high and flat, no longer reads its
   platforms as mountains (`super-earth`'s plate worlds, seeds 1–4, 6
   and 8 at 256 × 128: 1–17 % of land Mountain or Snow, against 35–69 %
   measured from the sea). An `earth-like` world whose sea stands above
   the shelf break keeps its band (seeds 1–4: 6.5–13.5 %, unchanged); a
   drier or heavier draw, its sea below it, measures it from the shelf
   break (with 0.8 Earth oceans, seeds 1–3: 5.8–12.8 % against 12–25 %
   from the sea). Dry worlds and moons keep the band above the sea.
6. **Range.** Elevations beyond ±0.85 units are compressed with `tanh` into
   $[-1, 1]$ (`within_range`), not clipped, so the tall relief of light
   worlds keeps its summits.
7. **Small bodies.** `relief_share` keeps the noise relief whole until its
   span, from the old floor to the highest mountains, would pass 8 % of the
   body's radius: a body of about 230 km in radius or more at Earth's
   gravity, 370 km at the cap, keeps it all. Smaller ones have their relief
   cut to 8 % of their radius. On an airless
   body without plates whose lid is stagnant or episodic (a moon, a dead
   world, an airless world that overturns now and then) the span is also
   capped at 9 km at a Moon analogue's gravity (`IMPACT_RELIEF_KM`), and at 0.4
   of that on an icy one (an ice world's crust, `generation::crust_kind`;
   for a moon, a bulk density under 2.5 g/cm³). A heavier such body keeps
   $(g_a/g)^{1.2}$ of it (`impact_relief`), $g$ held between a Moon
   analogue's and Mercury's: Mercury about half. The analogue,
   $g_a = 0.207$ g, is a dry body of the Moon's mass at the largest core
   share the planet model draws for a body not stripped by giant impacts
   (0.55, `moon_analogue_gravity`): the model gives Moon-mass moons an
   Earth-like core, denser than the Moon's (0.165 g), and every one it
   draws keeps the whole relief. Its basins (from the
   protobasins on) keep the same share of their depth, rim, peaks and
   rings: volcanic plains fill them (Barnouin et al. 2012 find Mercury's
   complex craters shallower the more degraded, mostly from infilling) and
   their long-wavelength relief relaxes faster under a stronger gravity,
   while fresh complex craters keep Pike's depths. The exponent is fitted
   on Mercury's 9.85 km (the range of its northern hemisphere, Zuber et al.
   2012; 9.86 km globally in Becker et al. 2016) against the Moon's: with
   the analogue's gravity, 1.2 needs LOLA's 19.9 km for the Moon (1.17),
   not the 13 km the cap is set on. The rewrite caps the same bodies
   another way (#984, see Where it departs, The rewrite); its
   rock basins are the Moon's at their own diameter, times the ratio
   of Baker et al.'s Mercury and Moon basin depth fits at that
   diameter, interpolated in $\ln g$ between the two bodies, and
   grow as $1.62/g$ below the Moon's gravity; an icy crust takes
   Ganymede's depths (#1051, #507, see [How do
   impact craters form and fade?](impact-craters.md)). In legacy, `mercury-like` on a surface
   4 Ga old or more spans 9.6–11.3 km at 256 × 128 (19.7–22.7 km with the
   Moon's relief), and a heavier airless dry world keeps Mercury's share
   rather than the `1/g` that would flatten it. A heat-pipe body (Io) is
   not capped: lava resurfaces it, and its sinking crust breaks into
   blocks up to 17 km high (Schenk et al. 2001).
8. **Craters.** The size above which a crater gets a flat floor and a
   central peak is $9.0\,Y/(\rho g)$ (O'Keefe & Ahrens 1993) on a planet,
   with the strength $Y$ and density $\rho$ of its crust (dry rock, wet
   rock or ice), and $15\,\text{km} \times 1.62 / g$ (g in m/s²), the
   Moon's 15 km scaled as $1/g$, on a moon
   ([`craters.rs`](https://github.com/cyboooooorg/map-generator/blob/legacy-final/crates/mapgen/src/craters.rs),
   [impact craters](impact-craters.md#simple-and-complex-craters)).

The gravity and the relief scale, trimmed (from
`crates/mapgen/src/world.rs` and `crates/mapgen/src/generation.rs`):

```rust
pub fn rocky_gravity(radius: f32) -> f32 {
    let radius = radius.max(0.0);
    let density = radius
        .powf(ROCKY_MASS_RADIUS_EXPONENT - 3.0)
        .max(UNCOMPRESSED_ROCK_DENSITY);
    (density * radius).min(MAX_ROCKY_GRAVITY)
}

pub(crate) fn relief_scale(gravity: f32) -> f32 {
    (1.0 / gravity.max(1e-3)).min(MAX_RELIEF_SCALE)
}

// Sampler::new
mountain_blend: MOUNTAIN_BLEND * relief_scale(p.gravity_modifier()),
// Sampler::sample
let tectonic_uplift = plates.uplift * self.relief_scale + plates.swell;
let cone_height = cone_height * self.relief_scale;
```

Examples: Mars's size gives 0.34 g (Mars: 0.38), Venus's 0.92 (0.90), the
Moon's 0.165 (0.165), twice Earth's size 3.2 g, which keeps 31 % of Earth's
relief. A Mars-sized world and a Moon-sized moon both reach the cap and get
ranges twice Earth's. Measured on a Mars-sized `terran` world at 29 % land:
median land height 0.33 km, 6.7 % of the land above 2 km, 1.3 % above 4 km.

### Where it departs from the science

#### The rewrite

Calibrations (each with its `Calibration:` doc comment; what was
searched is in the [relief
study](https://github.com/cyboooooorg/map-generator/blob/main/docs/superpowers/studies/2026-11-22-relief/README.md#final-calibration-list)):

- **Regime to analogue.** Plates take Earth's statistics, every other
  regime Mars's. No measured Hurst exponent exists for Venus, so a
  Venus-like world takes Mars's *(a choice of the design)*; checked
  against its unimodal hypsometry.
- **Highlands and dry plains** (`HIGHLANDS`, `DRY_PLAINS`): ported from
  the legacy with their calibrations, below.
- **Mountain onset and blend**, only if the Earth hypsometry test needs
  them.

Choices of the design:

- **One thick-crust share per regime,** Earth's 41 % or Mars's 58 %,
  whatever the planet's history (`surface.terrain` carries ages, not
  crust).
- **Crusts do not scale with the planet's mass:** a super-Earth with
  plates gets Earth's crust.
- **Only liquid water makes the step between the crusts** (#846). Water
  makes granite, and granite the continents (Campbell & Taylor 1983), so
  a world whose liquid is methane, nitrogen or lava takes the relief of a
  dry world. Titan's hypsometry agrees: "unimodal and strikingly narrow
  compared with the terrestrial planets" (Lorenz et al. 2011).
- **A sea of another liquid is laid from its volume** (#773), after the
  craters, which do not see it. Its area feeds nothing back: the climate
  was solved without it. Hydrocarbons count as pure methane at one
  density. No law was found from a hydrocarbon inventory to an area, and
  nothing was fitted. At 15 km, the `titan-like` moons of seeds 1 to 16
  get a sea over 0.18 to 1.18 % of the surface, 0.68 % at the median
  (system engine 123, whose stock of methane is 1.3 times the one seen on
  Titan, #1550; 0.31 to 1.17 % and 0.66 % at engine 116); Titan's
  three seas cover 0.83 % (derived from Hayes 2016). The agreement is
  partly a compensation: the model holds about 1 to 7.6 times the least
  volume measured there (1.5 to 7 at engine 116), on a relief with deeper
  pits (study
  [95](https://github.com/cyboooooorg/map-generator/wiki/95-sea-level-and-detached-basins),
  § 6 and 7 bis).
- **Lava and frozen oceans make no sea:** the inventory of lava is
  published as 0, and a frozen water ocean has no liquid (#1483).
- **The amplitude is per crust, measured per surface.** Earth's land
  and sea-floor values (131 and 246 m at 100 km) were measured in windows
  wholly above sea level or wholly deeper than 200 m; the noise applies
  them to the continental and oceanic crust, shelves included. Mars and
  the worlds without liquid take the whole surface's (233 m on Mars).
  Landais et al.'s figure gives Earth about 115 m at 100 km, near the
  land value (Mars agrees with the recomputation); the study keeps the
  reproducible values.
- **The platform is Airy's step less the noise's.** The noise, measured
  from the crust line, makes part of the step between the crusts by
  itself (1.0-1.3 km of Mars's 4.46 km at 60 km cells, 2.1-2.4 km of
  Earth's 5.53 km); the platform is the rest, never below 0. The noise
  grows as gravity falls and Airy's step does not, so on a wet world
  light enough (an Earth analogue under about 0.4 g) the platform is 0
  and the mean step exceeds Airy's by up to about 0.5 km. A wet
  world without plates raises its highland ranges on the thick crust
  only, as a plate world does, so no range lifts a lowland above the
  dichotomy's line.

More choices and departures of the rewrite:

- **The Andean plateau starts at the arc and is 375 km wide.** The middle
  of the Altiplano's 350-400 km (Allmendinger et al. 1997); where a
  plateau starts relative to the arc is a modelling choice bounded by
  the Altiplano, not a published value. It is in the study's calibration
  list. Only a margin whose continent advances on its trench raises it
  (see [plate tectonics](plate-tectonics.md)).
- **The plateau and the arc apply on continental crust only,** and
  orogen heights are elevations above sea level: a range lifts a column
  to them (the weight times what is missing), it never adds them on top.
- **Boundary relief uses strength levels** (`RELIEF_LEVELS` = 4) and
  reach-limited distances (3 sigmas); a trench takes its full depth on
  both sides of its boundary.
- **Ridges stand above the floor 70 Ma old** (Parsons & Sclater 1977,
  5.43 km), not the legacy's unsourced 4 km, and a ridge spreading slower
  than about 1.5 cm/yr gets no relief, which Gakkel contradicts.
- **`MOUNTAIN_RELIEF` is Everest minus Tibet** (8.849 km less
  `COLLISION_HEIGHT` 5 km: 3.85 km); the ridged crests are bounded, the
  highest summit standing exactly that above its plateau.
- **The amplitude is the per-province Haar statistic**, the noise scaled
  on its own measured fluctuation at 100 km; gravity then scales it
  relative to the analogue's gravity (Earth 9.80665, Mars 3.73 m/s², the
  mean on NASA's Mars fact sheet), counted once.
- **`DRY_PLAINS` is in the legacy noise unit** (3 km per unit of its
  five-octave noise, 0.187 of a unit-variance fBm), not in metres of the
  rewrite's noise.
- **`PLATE_WEIGHT` is not fitted yet** (see the plates page).
- **Impact-shaped bodies** (airless, under a stagnant or episodic lid; not a
  heat pipe) keep, before their craters, at most the relief of the deepest
  crater up to 60 km wide, the smallest the 15 km grid draws, rim crest to
  floor: 3.6 km on the Moon and 1.2 km on Ganymede
  (`world::relief::craters::noise_cap_km`, #984; the rim's height was added to
  it until #507). On an ice crust it is at most 3.5 km (`ICE_NOISE_SPAN`, a
  calibration, below). Their noise and highland ranges stand for those small
  craters; neither plates nor volcanism build ranges there. Legacy capped them
  at 9 km, calibrated on a Moon span of 13 km with no traceable source. The
  depth is a derivation, the 60 km a choice. On the Moon and Mercury the cap
  moves the span little: with no noise at all, the drawn craters alone give
  within about 1 km of it (measured with a cap of 9 km against none).
  With Williams & Zuber's basin depths and Baker et al.'s share,
  `mercury-like` spans 13.3 km (median of seeds 1–32 at 15 km, with
  Mercury's core, #695), between Mercury's 9.45 km and the whole Moon's
  17.96 km on the same 15 km cells (Wiki studies 70 and 71; 9.85 km and
  19.9 km on MLA's and LOLA's own grids), and a Moon analogue
  14.0 km, 8 % under the Moon on the same 15 km cells outside South
  Pole–Aitken, which it cannot draw (tier-3 oracle `craters_census.rs`,
  #1051, #1117, #1147; Wiki studies 66 and 70).
- **The noise of an ice crust is calibrated on one moon.** Averaged on cells
  of 2.2 to 15 km, the heights of Enceladus scatter by 0.42 to 0.44 km (root
  mean square; computed on Schenk & McKinnon's 2024 map, [Wiki study
  125](https://github.com/cyboooooorg/map-generator/wiki/125-background-relief-of-small-icy-bodies)),
  hardly more on the finer cells. So the noise's cap no longer follows the
  grid (#1653), and on ice it is at most 3.5 km: 0.42 km times 8.3, the
  model's ratio of the span to the scatter. It gives an `enceladus-like` moon
  0.34 to 0.42 km on 2 km cells and 0.38 to 0.46 km on 15 km ones (eight
  seeds); one of them had 0.17 km on 2 km cells and 0.82 km on 15 km ones. It
  holds on ice under about 0.38 m/s², whose 60 km crater would be deeper. A
  law with gravity, age or heat was searched and not found: Charon scatters by
  2.5 km and Pluto by 1.0 to 1.1 km (Schenk et al. 2018, maps of 44 and 45 %
  of them). A cold old moon like Charon comes out too smooth. On cells finer
  than 15 km, the craters under 60 km are drawn on top of the noise that
  stands for them. On coarser cells, the craters from 60 km to the smallest
  one drawn, four cells wide, are in neither, so a coarse map of a rock body
  comes out too smooth. A rock body smaller than the Moon, which has finer cells
  by default (#1654), keeps the 60 km cap too.

#### W2 hypsometry departures

The Earth census prints these measures and asserts none of them; each
is a process W2 does not model, and has its follow-up issue. It runs in
tier 2 on reference 7's `earth-like` (ocean share 0.708, 60 km cells,
`crates/regression/tests/relief.rs`; printed with
`mise run test:tier2 -- --no-capture`). ETOPO 2022 and the published
target first.

| Measure | Target | Measured | Missing process |
| --- | --- | --- | --- |
| Land under 500 m | 45-75 % (56 %) | 27.3 % | erosion and sedimentation |
| Land above 2 km | 4-15 % (10.85 %) | 19.8 % | erosion |
| Land above 4 km | 0.5-4 % (1.77 %) | 7.2 % | erosion |
| Sea floor deeper than 6 km | under 3 % (1.02 %) | 17.6 % | sea-floor age-depth |

- **Lowlands and high land.** Coastal plains, deltas and basins pile up
  near sea level because erosion carries the relief down and
  sedimentation fills the low ground; the same erosion wears the high
  land down. The relief has neither: its land is the upper part of a
  continental noise cut by the sea, with the orogens lifted on top. The
  table measures W2's relief alone; the map erodes it afterwards by its
  rivers ([how rivers wear the land down](erosion.md#in-the-app),
  #635), which moves it only a little towards Earth's (#1340).
- **Deep sea floor.** Oceanic crust deepens with its age (Parsons &
  Sclater 1977: 2.5 km at the ridge to 5.43 km at 70 Ma, flattening
  beyond). W2 has the age only near ridges; elsewhere the floor is noise
  at the Airy step under a sea level that sits on the continental
  platform, and 15-20 % of it is deeper than 6 km. A sea-floor age-depth
  law (an age field for the oceanic crust) is the follow-up. A cutoff of
  the noise's large scales at the measured outer scale was tried and
  dropped: it lowered the deep floor from 17-20 % to only 15-17.5 % and
  broke Earth's H (0.36-0.41 against 0.479), see the study's
  `topography.md`.
- **Closed depressions.** The continental noise makes closed hollows
  hundreds of metres deep: before any correction, on the oracle's
  `earth-like` worlds (world engine 37), it alone fills 21.7 % of the land at 356 m on average at 15 km, and 11.9 % at
  257 m at 60 km; ETOPO 2022 on the same grids, 12.1 % at 103 m
  and 9.6 % at 115 m (study
  [92](https://github.com/cyboooooorg/map-generator/wiki/92-breaching-the-reliefs-open-depressions),
  §§ 2 and 3). The erosion cuts the outlets of the ones whose lakes overflow
  ([how depressions end](erosion.md#how-depressions-end), #1420, #1468).
  Uncorrected, those left after the erosion were over 4 times deeper
  than Earth's at 60 km: 512 m against 115 m (world engine 37). About
  60 % of their volume lay on ocean floor enclosed by the continents, the
  rest about 250 m deep on the noise (study
  [104](https://github.com/cyboooooorg/map-generator/wiki/104-rock-of-the-breach-and-closed-basins),
  § 5). On these worlds the drawn hollows now keep a fifth of their
  depth, before the erosion ([below](#depth-of-the-closed-hollows), #1433).
- **Mars.** The southern highlands are one hemispheric province; the
  area quantile of a noise places the thick crust in several (#844). Its
  share and H are asserted in tier 3 (below). A dry world has no step
  between its crusts, Mars included (#843).

Asserted and met, in tier 2 on the reference planets: the connected
sea's share, equal to the ocean share (#773), over 70 % of the sea floor deeper than 1 km
(83 %) and Earth's H within 0.08 of 0.479 (0.445) on reference 7's
`earth-like`; over 80 % within 1 km of the mean, the band scaled to the
planet's gravity by the relief scale, on the dry, solid, episodic
reference 5 b (99 % within 1.2 km); every reference relief within the
storage range; and the same seed giving the same relief. In tier 3, on
hand-built worlds: no saturation at 3 g and 0.2 g, and on a wet
Mars-like world (seeds 1 to 3) the highland share counted by height,
above the col of the hypsometry, within 0.55-0.61 (0.580 on each seed)
and H within 0.08 of 0.53 (0.475, 0.500, 0.499).

**`COLLISION_SIGMA` does not set the land above 2 km.** The orogen width
is bounded by the Altiplano (350-400 km) and Tibet (about 1000 km), that
is sigma 210-600 km. Land above 2 km, mean of seeds 1 to 3, target
10.85 %:

| sigma (km) | Seed 1 | Seed 2 | Seed 3 | Mean | Above 4 km, mean |
| --- | --- | --- | --- | --- | --- |
| 600 (upper bound) | 36.9 % | 32.1 % | 34.2 % | 34.4 % | 12.9 % |
| 350 (kept) | 28.8 % | 23.1 % | 24.9 % | 25.6 % | 8.9 % |
| 210 (lower bound) | 24.8 % | 18.9 % | 20.8 % | 21.5 % | 6.4 % |
| 100 (out of bounds, probe) | 21.9 % | 15.8 % | 17.7 % | 18.5 % | 4.1 % |

Even at 100 km the land above 2 km is 18.5 %: the width of the collision
ranges is not what sets that share, the Andean plateaus, the continental
noise and the continental margins carry it. The fit was dropped and
`COLLISION_SIGMA` stays at 350 km (the table was measured before the
noise's cutoff was dropped, with the cutoff on; the seeds' land above 2 km
without it is 24-29 % at 350 km).

#### Depth of the closed hollows

On a plate world whose ocean share, of water, is 59 % of the sphere or
more, each hollow of the drawn land keeps 0.2 of its depth under its spill level,
before the erosion (`relief::hollows`, #1433). The factor is a calibration on ETOPO 2022's
depressions, measured on the same grids by the same fill. It was first
0.25, fitted on all of them (study
[106](https://github.com/cyboooooorg/map-generator/wiki/106-depth-of-the-closed-basins)),
the user's choice (2026-12-29). Medians of the oracle's seeds 1 to 16
after the erosion (a probe of world engine 37, before the erodibility was
refitted), share of the land and area-weighted mean depth:

| | 60 km | 15 km |
| --- | --- | --- |
| ETOPO 2022 | 9.6 %, 115 m | 12.1 %, 103 m |
| `earth-like`, full depth | 10.3 %, 512 m | 14.1 %, 531 m |
| `earth-like`, a quarter | 9.0 %, 112 m | 12.5 %, 116 m |
| `earth-like`, world engine 41 | not measured | 12.6 %, 112 m |
| `earth-like`, a fifth, world engine 59 | not measured | 5.6 %, 114 m |

**All the hollows, or those that hold their water.** The table counts
every hollow. The erosion pass breaches the worlds' hollows that
overflow, while ETOPO keeps its own: open lakes, and valleys closed by
gorges narrower than a cell. The two therefore agree partly by chance,
and since world engine 59 the erosion census compares only the hollows
that hold their water: 4.8 % of the land at 117 m on average on the
`earth-like` worlds (medians), against 4.4 % at 104 m on Earth, at
15 km ([orders of magnitude](erosion.md#how-depressions-end); study
[116](https://github.com/cyboooooorg/map-generator/wiki/116-closed-basins-share),
§§ 10 and 11; the user's decision, 2026-12-30, #1582).

**From a quarter to a fifth.** At 15 km the grid closes the Bosphorus and
the Danish straits, so ETOPO's Black Sea and Baltic counted as closed
hollows. They are seas, and count as sea since 2026-12-31 (the user's
decision): Earth's hollows that hold their water went from 176 m deep on
average to 104 m. A quarter left the worlds' 133 m deep, on 6.0 % of the
land; a fifth leaves them 102 m deep, but still on 5.8 %. The excess was
in basins the erosion had filled with sediment and still counted as
closed; they now open ([in the app](erosion.md#in-the-app)), which gives
the 4.8 % and 117 m above. The factor was not fitted at 60 km again.

**Why a factor.** On Earth sediment fills the closed basins: the Tarim
holds 1.36 million km³ of solid rock (Métivier & Gaudemer 1997). Laid
in the map's hollows with the Tarim's supply, the sediment halved their area
at 60 km (5.0 % of the land): every hollow got the same years, while
Earth's are of all ages. The ocean floor enclosed by the continents,
made thick crust, left the hollows about twice too deep. Lowering the
continents' noise would leave its measured spectrum, which the factor
keeps: H is 0.444 to 0.456 on reference 7's `earth-like` under the rules
tried, a quarter and a fifth among them, against 0.434 at full depth
(study 106, § 4).

**Searched and not found:** a law for the depth of a closed basin with
its age, its climate or the planet's gravity; the sediment volume of
Earth's closed basins together.

**Which worlds.** 59 % is what Earth's thin crust covers (one less
Cogley's 1984 share, above). Under it the sea leaves ocean floor dry: its
basins are oceans without water, not the closed basins of a continent,
and the factor would raise them into a plateau. The land of the
`super-earth` of seed 11, with a sea on 3 % of it, rose by 580 m on
average. The user kept those worlds out (2026-12-29): the hollows of the
`super-earth` seeds that erode stay 856 m deep at 15 km (median, world
engine 59). Worlds without plates, whose crusts are Mars's, dry worlds
and seas of other liquids are left out too.

**Limits.** The bound is sharp: two worlds with 58 % and 60 % of sea are
treated apart. The rock that fills the hollows is not taken from
anywhere: it is a choice of the drawn relief, not a flux. The craters of
these worlds lose their depth with the other hollows.

#### The legacy generator

- **The relief scale stops at 2.** Mars's size would give 2.9 by $1/g$, and
  Olympus Mons stands 2.5 times as high as Everest (Plescia 2004). The cap
  keeps the summits of light worlds inside the elevation range (one unit is
  25 km). The Moon, Io and Vesta are far under their $1/g$ ceiling anyway.
- **Mercury's gravity.** Mercury's size gives 0.23 g, where Mercury has
  0.38: its iron core is large, and the relation is fitted on Earth-like
  interiors. The relation is also extrapolated below one Earth mass, and
  past 8 Earth masses.
- **Heights in kilometres are a fixed unit.** One elevation unit is 25 km on
  every world (`ELEVATION_KM`, calibrated on Earth-like worlds). Relief
  scales with gravity; the unit does not.
- **Isostasy balances two crusts, read from the noise.** The thickness
  follows the continents' noise, not a history of the crust: two
  thicknesses per world, Earth's or Mars's, the profile between them
  (slope, shelf, the platform's rise) fitted on Earth's hypsometry. The
  ranges, plate boundaries and volcanoes are added on top, without a root
  of their own; there is no flexure of the crust under a volcano. The
  thick crust covers 41 % of every wet world with plates, Earth's share,
  and 58 % of every wet world without, Mars's (an episodic or heat-pipe
  world takes it too, no source giving theirs): a world's mean thickness
  and its thick share from its mass and heat are not modelled. Sea floor older than about 18 Ma lies at the old floor and
  below it by the noise, not by its age (about 3.25 to 5.65 km under
  Earth's ocean, against Parsons & Sclater's 4 to 6.4 km).
- **The water does not load the sea floor.** Airy's balance here weighs
  the crust alone: the floor stands at the same height whatever the
  water above it. Water presses a basin down by about $\rho_w/\rho_m$ of
  its depth (1.03/3.3, about a third), so a drier world's basins would
  rebound by that much where the water left them, about 1.4 km under
  Earth's 4.5 km deep abyssal plains, and a wetter world's sink. The sea
  of a world with less water than Earth's therefore lies a little lower
  on its continents than it would, its exposed ocean floors a little
  deeper.
- **Erosion ignores gravity.** The droplets of the hydraulic erosion run
  with a fixed `gravity` of 4 (a constant of the droplet method, not the
  planet's); a heavier world is not worn faster or slower. There is no
  glacial erosion capping ranges at a snowline.
- **Small bodies rest on weak numbers** (legacy's; the rewrite caps them
  another way, see The rewrite). The 8 % comes from one figure,
  Vesta's mound, in an EGU abstract that is not peer-reviewed. The 9 km cap
  of airless bodies without plates is a calibration on the Moon's 13 km
  span, the NASA fact sheet's (LOLA measures 19.9 km, Smith et al. 2010):
  it gives a Moon-sized moon 15.7 km with its craters. The 0.4 of ice
  extrapolates one crater depth ratio to all relief (1.1 km on Ganymede
  against 2.8 km on the Moon at 26 km across; Schenk 2002, see [How do
  impact craters form and fade?](impact-craters.md)).
  A Vesta-sized airless moon is therefore capped at 9 km where Vesta's mound
  alone is 22 km. An icy moon's simple craters are still rock's bowls under
  rock's transition, so its span is 0.75 of rock's, not 0.4. The cap's fall
  with gravity is fitted on one pair, the Moon and Mercury, and stands for
  infilling and relaxation together; no airless body without plates
  heavier than Mercury is known, so heavier ones keep Mercury's share.
- **Worlds without plates: provinces from noise.** Their highland
  provinces are noise blobs: real ones are tesserae and volcanic rises on
  Venus, the cratered southern highlands and Tharsis on Mars (58 % of the
  planet, not a tenth), impact-shaped terrain on Mercury and the Moon; the
  same share serves them all. On a wet world the thick crust beneath them
  does cover Mars's 58 % (see Floating crust). A dry world's rolling plains come
  from the continents' noise, not from mantle flow. `mars-like` spans
  30 km (Mars: about 30 km, Smith et al. 1999); `mercury-like` about
  Mercury's 9.9 km (Becker et al. 2016) on its old surfaces (4 to 4.5 km
  below its datum to 5 to 7 km above it; Mercury −5.4 to +4.5 km), less
  on the young surfaces some seeds draw.

## Sources

1. Weisskopf, V. F. 1975, "Of atoms, mountains, and stars: a study in
   qualitative physics", *Science* 187, 605–612,
   [doi:10.1126/science.187.4177.605](https://doi.org/10.1126/science.187.4177.605).
2. Airy, G. B. 1855, "On the computation of the effect of the attraction
   of mountain-masses, as disturbing the apparent astronomical latitude of
   stations in geodetic surveys", *Philosophical Transactions of the Royal
   Society of London* 145, 101–104,
   [doi:10.1098/rstl.1855.0003](https://doi.org/10.1098/rstl.1855.0003).
3. Plescia, J. B. 2004, "Morphometric properties of Martian volcanoes",
   *Journal of Geophysical Research: Planets* 109, E03003,
   [doi:10.1029/2002JE002031](https://doi.org/10.1029/2002JE002031).
4. Pettengill, G. H., Ford, P. G., Johnson, W. T. K. et al. 1991,
   "Magellan: radar performance and data products", *Science* 252,
   260–265,
   [doi:10.1126/science.252.5003.260](https://doi.org/10.1126/science.252.5003.260).
5. Ford, P. G. & Pettengill, G. H. 1992, "Venus topography and
   kilometer-scale slopes", *Journal of Geophysical Research* 97,
   13103–13114,
   [doi:10.1029/92JE01085](https://doi.org/10.1029/92JE01085).
6. Schenk, P., Hargitai, H., Wilson, R. et al. 2001, "The mountains of Io:
   global and geological perspectives from Voyager and Galileo", *Journal
   of Geophysical Research* 106, 33201–33222,
   [doi:10.1029/2000JE001408](https://doi.org/10.1029/2000JE001408).
7. Egholm, D. L., Nielsen, S. B., Pedersen, V. K. & Lesemann, J.-E. 2009,
   "Glacial effects limiting mountain height", *Nature* 460, 884–887,
   [doi:10.1038/nature08263](https://doi.org/10.1038/nature08263).
8. Yingst, R. A. et al. 2012, "Geologic mapping of the Av-15 Rheasilvia
   quadrangle of asteroid 4 Vesta", EGU General Assembly 2012, conference
   abstract, [DLR elib](https://elib.dlr.de/80581/). Not peer-reviewed;
   the mound's height is approximate.
9. NASA Space Science Data Coordinated Archive, [planetary fact
   sheets](https://nssdc.gsfc.nasa.gov/planetary/factsheet/) (gravity,
   radii, topographic ranges, Venus's temperature), [Jovian satellite fact
   sheet](https://nssdc.gsfc.nasa.gov/planetary/factsheet/joviansatfact.html)
   (Io's mass and radius) and [asteroid fact
   sheet](https://nssdc.gsfc.nasa.gov/planetary/factsheet/asteroidfact.html)
   (Vesta's mass and size).
10. The height of Everest, 8,848.86 m, announced jointly by China and Nepal
    on 8 December 2020, as reported by
    [Al Jazeera](https://www.aljazeera.com/news/2020/12/8/mt-everest-nepal-china-announce-revised-height-at-8848-metres).
11. Pettengill, G. H., Eliason, E., Ford, P. G. et al. 1980, "Pioneer
    Venus radar results: altimetry and surface properties", *Journal of
    Geophysical Research* 85, 8261–8270,
    [doi:10.1029/JA085iA13p08261](https://doi.org/10.1029/JA085iA13p08261).
12. Smith, D. E., Zuber, M. T., Solomon, S. C. et al. 1999, "The global
    topography of Mars and implications for surface evolution", *Science*
    284, 1495–1503,
    [doi:10.1126/science.284.5419.1495](https://doi.org/10.1126/science.284.5419.1495).
13. Becker, K. J., Robinson, M. S., Becker, T. L. et al. 2016, "First
    global digital elevation model of Mercury", 47th Lunar and Planetary
    Science Conference, abstract 2959: highest point 4.48 km above the
    mean radius, lowest 5.38 km below.
14. Ivanov, M. A. & Head, J. W. 2011, "Global geological map of Venus",
    *Planetary and Space Science* 59, 1559–1600,
    [doi:10.1016/j.pss.2011.07.008](https://doi.org/10.1016/j.pss.2011.07.008).
15. Cogley, J. G. 1984, "Continental margins and the extent and number of
    the continents", *Reviews of Geophysics* 22, 101–122,
    [doi:10.1029/RG022i002p00101](https://doi.org/10.1029/RG022i002p00101).
16. Christensen, N. I. & Mooney, W. D. 1995, "Seismic velocity structure
    and composition of the continental crust: a global view", *Journal of
    Geophysical Research* 100, 9761–9788,
    [doi:10.1029/95JB00259](https://doi.org/10.1029/95JB00259).
17. White, R. S., McKenzie, D. & O'Nions, R. K. 1992, "Oceanic crustal
    thickness from seismic measurements and rare earth element
    inversions", *Journal of Geophysical Research* 97, 19683–19715,
    [doi:10.1029/92JB01749](https://doi.org/10.1029/92JB01749).
18. Neumann, G. A., Zuber, M. T., Wieczorek, M. A. et al. 2004, "Crustal
    structure of Mars from gravity and topography", *Journal of
    Geophysical Research* 109, E08002,
    [doi:10.1029/2004JE002262](https://doi.org/10.1029/2004JE002262).
19. Barnouin, O. S., Zuber, M. T., Smith, D. E. et al. 2012, "The
    morphology of craters on Mercury: Results from MESSENGER flybys",
    *Icarus* 219, 414–427,
    [doi:10.1016/j.icarus.2012.02.029](https://doi.org/10.1016/j.icarus.2012.02.029)
    (read): fresh simple and complex craters agree with Pike's (1988)
    depths; degraded ones are shallower, "primarily caused by in-filling".
20. Williams, K. K. & Zuber, M. T. 1998, "Measurement and analysis of
    lunar basin depths from Clementine altimetry", *Icarus* 131, 107–122,
    [doi:10.1006/icar.1997.5856](https://doi.org/10.1006/icar.1997.5856)
    (abstract read): lunar basins are shallower than the complex craters'
    law, most likely from "the increasing influence of gravity with
    diameter"; the rewrite's basins follow their fit (#984).
21. Marinova, M. M., Aharonson, O. & Asphaug, E. 2008, "Mega-impact
    formation of the Mars hemispheric dichotomy", *Nature* 453,
    1216–1219,
    [doi:10.1038/nature07070](https://doi.org/10.1038/nature07070)
    (abstract read): the northern lowlands "cover ∼42% of the surface".
22. Landais, F., Schmidt, F. & Lovejoy, S. 2019, "Multifractal topography
    of several planetary bodies in the Solar System", *Icarus* 319, 14–20,
    [doi:10.1016/j.icarus.2018.07.005](https://doi.org/10.1016/j.icarus.2018.07.005),
    preprint [arXiv:1805.11249](https://arxiv.org/abs/1805.11249) (read):
    Table 2, Hurst exponents above and below 10 km.
23. Aharonson, O., Zuber, M. T. & Rothman, D. H. 2001, "Statistics of
    Mars' topography from the Mars Orbiter Laser Altimeter", *Journal of
    Geophysical Research: Planets* 106, 23723–23735,
    [doi:10.1029/2000JE001403](https://doi.org/10.1029/2000JE001403).
24. NOAA National Centers for Environmental Information 2022, ETOPO 2022
    Global Relief Model,
    [doi:10.25921/fd45-gt74](https://doi.org/10.25921/fd45-gt74), and the
    MGS MOLA gridded data record (MEGDR), NASA Planetary Data System:
    hypsometry, Haar fluctuations and the continental slope, measured
    for the relief study below.
25. Wieczorek, M. A. 2007, "Gravity and topography of the terrestrial
    planets", *Treatise on Geophysics* 10, 165–206,
    [doi:10.1016/B978-044452748-6.00156-5](https://doi.org/10.1016/B978-044452748-6.00156-5):
    Mars's crust and mantle densities, 2900 and 3500 kg/m³.
26. Dziewonski, A. M. & Anderson, D. L. 1981, "Preliminary reference
    Earth model", *Physics of the Earth and Planetary Interiors* 25,
    297–356,
    [doi:10.1016/0031-9201(81)90046-7](https://doi.org/10.1016/0031-9201(81)90046-7)
    (read): Table I, the density of the mantle lid, 3.38 g/cm³ at its top.
27. Relief study of the rewrite, 2026-11-22:
    [`docs/superpowers/studies/2026-11-22-relief/`](https://github.com/cyboooooorg/map-generator/blob/main/docs/superpowers/studies/2026-11-22-relief/README.md),
    with its retained values, its scripts and its calibration list.
28. Smith, D. E., Zuber, M. T., Neumann, G. A. et al. 2010, "Initial
    observations from the Lunar Orbiter Laser Altimeter (LOLA)", *GRL* 37,
    L18204, [doi:10.1029/2010GL043751](https://doi.org/10.1029/2010GL043751)
    (read for #634): the Moon's range, 19.9 km.
29. Zuber, M. T. et al. 2012, "Topography of the northern hemisphere of
    Mercury from MESSENGER laser altimetry", *Science* 336, 217–220,
    [doi:10.1126/science.1218805](https://doi.org/10.1126/science.1218805)
    (read for #634): the northern hemisphere's range, 9.85 km.
30. Baker, D. M. H., Head, J. W., Prockter, L. M. et al. 2012, "New
    morphometric measurements of peak-ring basins on Mercury and the Moon:
    Results from the Mercury Laser Altimeter and Lunar
    Orbiter Laser Altimeter", LPSC 43, abstract 1238,
    [PDF](https://www.lpi.usra.edu/meetings/lpsc2012/pdf/1238.pdf)
    (read for #1051): the peak-ring basin depth fits of Mercury and the
    Moon whose ratio the basins keep.
31. Wiki study [92](https://github.com/cyboooooorg/map-generator/wiki/92-breaching-the-reliefs-open-depressions),
    "Breaching the relief's open depressions" (#1420): ETOPO 2022's
    closed depressions on the map's grid, and the relief's. Study
    [104](https://github.com/cyboooooorg/map-generator/wiki/104-rock-of-the-breach-and-closed-basins),
    "The rock of the breach, and the depth of the closed basins" (#1468,
    #1433): the hollows left after the erosion, by the crust under them. Study
    [106](https://github.com/cyboooooorg/map-generator/wiki/106-depth-of-the-closed-basins),
    "The depth of the closed basins" (#1433): the rules compared. Study
    [116](https://github.com/cyboooooorg/map-generator/wiki/116-closed-basins-share),
    §§ 10 and 11 (#1582): the hollows that hold their water, and the
    fifth of their depth.
32. Campbell, I. H. & Taylor, S. R. 1983, "No water, no granites - no
    oceans, no continents", *Geophysical Research Letters* 10,
    1061–1064,
    [doi:10.1029/GL010i011p01061](https://doi.org/10.1029/GL010i011p01061)
    (its abstract, at second hand): water makes granite, and granite the
    continents.
33. Lorenz, R. D., Turtle, E. P., Stiles, B. et al. 2011, "Hypsometry of
    Titan", *Icarus* 211, 699–706,
    [doi:10.1016/j.icarus.2010.10.002](https://doi.org/10.1016/j.icarus.2010.10.002)
    (abstract): Titan's hypsogram, unimodal and narrow.
34. Hayes, A. G. 2016, "The lakes and seas of Titan", *Annual Review of
    Earth and Planetary Sciences* 44, 57–83,
    [doi:10.1146/annurev-earth-060115-012247](https://doi.org/10.1146/annurev-earth-060115-012247):
    the areas of Titan's three seas.
35. Lemmon, E. W., Bell, I. H., Huber, M. L. & McLinden, M. O.,
    "Thermophysical properties of fluid systems", in *NIST Chemistry
    WebBook*, SRD 69, [doi:10.18434/T4D303](https://doi.org/10.18434/T4D303):
    the densities of liquid methane (after Setzmann & Wagner 1991) and
    nitrogen (after Span et al. 2000) at their triple points.
36. Métivier, F. & Gaudemer, Y. 1997, "Mass transfer between eastern
    Tien Shan and adjacent basins (central Asia): constraints on
    regional tectonics and topography", *Geophysical Journal
    International* 128, 1–17,
    [doi:10.1111/j.1365-246X.1997.tb04068.x](https://doi.org/10.1111/j.1365-246X.1997.tb04068.x)
    (its abstract): the solid volume of the Tarim's Cenozoic sediment.
37. Schenk, P. M. & McKinnon, W. B. 2024, "New global topography of
    Enceladus: Hypsometry, basins, spherical harmonics, shell thickness, and
    true polar wander revisited", *Icarus* 408, 115827,
    [doi:10.1016/j.icarus.2023.115827](https://doi.org/10.1016/j.icarus.2023.115827)
    (not read); its elevation map,
    [Enceladus Cassini Global DEM 200m](https://astrogeology.usgs.gov/search/map/enceladus-cassini-global-dem-200m-schenk),
    USGS Astropedia.
38. Schenk, P. M. et al. 2018, the elevation maps of
    [Charon](https://astrogeology.usgs.gov/search/map/charon_new_horizons_lorri_mvic_global_dem_300m)
    and
    [Pluto](https://astrogeology.usgs.gov/search/map/pluto_new_horizons_lorri_mvic_global_dem_300m),
    300 m, USGS Astropedia.

## See also

- [Relief study (W2) (Wiki)](https://github.com/cyboooooorg/map-generator/wiki/20-relief-study):
  where the relief's numbers come from, and how W2 departs.
- [95-sea-level-and-detached-basins (Wiki)](https://github.com/cyboooooorg/map-generator/wiki/95-sea-level-and-detached-basins):
  whose area the ocean share is, and the seas of other liquids (#773).
- [05-relief (Wiki)](https://github.com/cyboooooorg/map-generator/wiki/05-relief): the study of the
  relief, its noise and erosion.
- [08-geology (Wiki)](https://github.com/cyboooooorg/map-generator/wiki/08-geology): the geology
  study, with the craters' gravity scaling.
- The README's **Gravity modifier — landscape relief** (under
  Calculations) and **Elevation — continents, coasts and mountains**.
- [How tall do volcanoes grow, and how many are there?](volcanoes.md)
- [How do impact craters form and fade?](impact-craters.md),
  [Do all rocky planets have plate tectonics?](plate-tectonics.md) and
  [Why are small moons shaped like potatoes?](moon-shapes.md)
