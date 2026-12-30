# How cold is a mountaintop, and how far inland do the seasons grow?

Seen from: the map's temperature, cell by cell and season by season,
as W3a (issue #797) lays the engine's zonal climate out on the relief.
The study behind this page is
[Wiki study 43](https://github.com/cyboooooorg/map-generator/wiki/43-spatial-temperature)
(issue #795). The profile it starts from, by latitude and season, over
land and over sea, is the one of
[How warm is each latitude?](energy-balance-climate.md) (study 42,
issue #796). [In the app](#in-the-app) says what the map does with
it.

## Short answer

The engine gives each latitude band a temperature over land and over
sea, month by month, at the datum: sea level, or the relief's mean on a
world without a sea of water. The map has to say two more things: how
much colder a high cell is, and how much less a coastal cell swings with
the seasons than an inland one.

**Height.** The ground of a mountain is colder than the ground of a
plain, but by less than the air's 6.5 °C per kilometre: on Earth the
ground cools by about 4 to 5 °C per km in the annual mean. How much
depends on the air. On today's Mars, whose air is too thin to warm the
ground, a high plateau is as warm as a low plain. Above about 2 bar of
CO₂, a model of early Mars cools its ground by half the dry adiabat. The
map takes that share, set by the surface pressure, times the dry adiabat
of the planet's own air.

**Coast.** Land heats and cools faster than the sea, and the wind carries
the sea's mild seasons inland. No source gives the distance over which
this fades, so it was fitted on twenty stations from the Atlantic to
Lake Baikal: the seasons reach their inland size over about 680 km
(e-folding) from the nearest sea.

## The science

### The ground is not the air

A lapse rate usually means how fast the *air* cools with height: 9.8 °C
per km for dry air rising, 6.5 °C per km in the standard atmosphere's
troposphere (U.S. Standard Atmosphere 1976). The map needs another
number: how much colder the time-mean temperature of the *ground* is on
a high cell than on a low one. Fan et al. (2023) call it the surface
lapse rate, the slope of the mean surface temperature $T_s$ against the
elevation $Z_s$, and compare it with the dry adiabat $g / c_p$ ($g$ the
gravity, $c_p$ the air's heat capacity per kilogram):

$$
\Gamma_s = -\frac{dT_s}{dZ_s}, \qquad
\gamma = \frac{\Gamma_s}{g / c_p}
$$

The ground's temperature comes from its own energy budget: the sunlight
it absorbs, the longwave the air sends down, and the heat the air
exchanges with it by contact. Where the air is thin and transparent,
"the major balance is between surface emission ... and shortwave
absorption", so "γ is close to zero" (Fan et al. 2023): a summit gets
the same sunlight as a plain and is as warm. Where the air is thick or
opaque, it warms the ground by radiation and contact, and since there is
less air above a summit, the summit is colder. Wordsworth (2016) gives
the same mechanism: in a thick atmosphere "sensible and radiative
atmospheric heat exchange are significant and drive Ts towards the local
air temperature Ta".

### Earth: about half the dry adiabat

Minder, Mote & Lundquist (2010), with several data sets over the
Cascades, find "annual mean lapse rates of 3.9–5.2 °C km⁻¹,
substantially smaller than the often-assumed 6.5 °C km⁻¹". The rate
swings with the season and the hour: "smallest (2.5–3.5 °C km⁻¹) in
late-summer minimum temperatures, and largest (6.5–7.5 °C km⁻¹) in
spring maximum temperatures". On the lee side it varies by about 4 °C
per km through the year, where cold air pools in the basins, against
about 1 °C per km on the windward side. The 6.5 °C per km is a free-air
value, and "using free atmosphere lapse rates for estimating surface
conditions implicitly assumes that terrain and surface processes are
unimportant ... which is only occasionally a good approximation".

Forget et al. (2013) sum it up: on Earth, "surface temperature lapse
rates ranging between around −3 and −6.5 K/km have been reported",
against a dry adiabat of 9.8 K/km. So γ is about 0.3 to 0.66 on Earth,
and 0.40 to 0.53 for Minder et al.'s annual means (derived).

### Mars, and what the pressure does

On today's Mars, at about 6 mbar, "the atmosphere is too thin to affect
the surface temperature. The local topography has no significant effect
on surface temperature" (Forget et al. 2013). Spiga et al. observe that
the ground is about as warm on the low plains of Amazonis as on the high
plateau of Tharsis. The free air of Mars does cool with height (2.5 K/km
over its lowest scale height, against a dry adiabat of 4.3 K/km, Leovy
2001; about 1.6 K/km above the boundary layer, Seiff & Kirk 1977), but
the ground does not follow it. Leovy's round $c_p$ of 860 J kg⁻¹ K⁻¹
is close to CO₂'s at 298 K, not at Mars's 200 K
([gas heat capacity](gas-heat-capacity.md)).

Forget et al. (2013) measured the transition in a 3D climate model of a
dense CO₂ early Mars, at surface pressures from 0.1 to 7 bar: "the
surface temperature lapse rate quickly decreases with increasing
pressure. The effect is already significant (−1.5 K/km) for Ps = 0.5
bar, and reaches an asymptotic value (−2.5 K/km) above about 2 bars.
This is half the theoretical dry atmospheric lapse rate equal to
−5.05 K/km in our model." That is γ = 0.30 at 0.5 bar and 0.50 above
2 bar (derived).

Fan et al. (2023) mapped γ over the pressure and the air's infrared
opacity τ on dry planets. "γ increases with τ and ps ... When τ ≤ 0.01,
we find γ ≈ 0 for all values of ps. When τ > 1, γ is close to
saturation", up to 100 % at 5 bar and τ = 5; "the greenhouse effect
dominates and is more robust" than the pressure. These are points of a
climate model, not a law: no closed form was found.

### Why not the moist adiabat

Saturated air cools more slowly as it rises, typically 4 to 7 K per km
(Cassano, ATOC 3050 notes), because its condensing water releases heat.
That is the rate of the free air where it is saturated, not of the
ground: Forget et al. (2013) find the same half of the dry adiabat on a
dry CO₂ planet as on Earth, where "water condensation can decrease the
lapse rate by a factor of two". Both effects give about the same number
on Earth. A moist law would also tie the ground's rate to its
temperature, which no source read does for the ground.

### The coast damps the seasons

The seasons swing "much stronger over land and sea ice" (Dwyer et al.
2012) than over the sea. Stine, Huybers & Fung (2009) measure the swing
per unit of sunlight: "Ocean points have a mean gain of
28 °C (kW m⁻²)⁻¹ ...; in comparison, the more rapidly adjusting land has
a mean gain of 74 °C (kW m⁻²)⁻¹". Over land, "75% of the variance in
this index is explained by the distance between a grid point and the
coast to its west", the response growing over thousands of kilometres;
the relation "holds best in Eurasia". The mechanism: "temperature over
land responds more quickly than over ocean, and this effect is
propagated downwind" (Dwyer et al. 2012).

None of these sources, nor the continentality indices (Stonevicius et
al. 2018; Mikolášková 2009), gives the distance in kilometres over which
the sea's influence fades. Study 43 fitted it (see
[Calibrations](#calibrations)).

### What we do not know

- **A law for γ.** Only model points are published, and they say the
  air's opacity matters more than its pressure (Fan et al. 2023). Thick,
  opaque airs like Venus's or Titan's may cool their ground at nearly
  the full dry adiabat: Titan's lowest 2 km follow it (Griffith et al.
  2008, through Hörst 2017).
- **The coastal distance.** No published e-folding distance; one fit on
  one transect, in Eurasia, where the relation holds best.

## In the app

W3a (#797) builds the map's temperature from this page: what follows is
what study 43 decided for it and what the code does. The code is
`world::climate` (the step temperatures, the fields) and
`science::energy_balance::spatial` (the lapse rate and the coast weight).

### What the map does

**What it reads.** The timeline's `Surface.zonal` profile (#796): 36
bands of equal area (equal steps of $x = \sin\varphi$) from south to
north, 12 equal-time steps from the northern spring equinox, one row
over land and one over sea. Each value is the band's mean over $x$ and
the step's mean over time, not a value at the band's centre. The land
row and the sea row have the same annual mean in each band, because
both use the band's co-albedo (study 42, § 7); a tier-2 test checks it
on the reference planets. The map reads the land and sea seasons from
those two rows and adds no ratio of its own. It never feeds anything
back into the system: nothing on this page moves the planet's mean or
its ice line.

**Each cell, each step:**

1. *The band's value.* The cell's $x = \sin\varphi$ picks its value in
   the profile by linear interpolation in $x$ between band centres (the
   bands are equal in $x$, so the weights are exact in area; each band's
   value is its mean, taken as the value at its centre). Poleward of the
   outermost centres ($|x| > 1 - 1/36$) the line through the two
   outermost centres is continued. The row is the land row or the sea
   row by the sea mask (`relief.sea`, the authority).
2. *The coast.* On land, the swing $T_\text{land} - T_\text{sea}$ of the
   step is weighted by the distance $d$ to the nearest sea cell
   (`stats::distance_to`):

   $$T = T_\text{sea} + (T_\text{land} - T_\text{sea})\,w(d) / \langle w \rangle$$

   $$w(d) = 1 - e^{-d/L}, \qquad L = 680 \text{ km}$$

   $\langle w \rangle$ is the mean of $w$ over the band's land cells.
   The engine's land row is the mean over all the band's land, coasts
   included (as Stine et al.'s 74 is), so the division keeps the band's
   land mean equal to the engine's when the swing is uniform across the
   band: the swing is interpolated across bands, so it is only
   approximately equal otherwise: coasts swing less than the row,
   interiors more. The annual mean is not affected. At 50 km from the sea
   $w$ is 0.07, at 680 km 0.63, at 1360 km 0.86 (derived). With Stine et
   al.'s mean over all land, $\langle w \rangle$ would be
   (74 − 24.5)/(89.2 − 24.5) = 0.77, so far inland the land–sea
   difference would be 1/0.77 = 1.3 times the row's (derived).
   The swing has a zero annual mean, so this moves no annual mean.
3. *The height.* The cell cools by $\Gamma_s$ times its height above the
   datum, in every step. A sea cell takes the sea's value at the sea's
   surface, not cooled with the sea floor's depth, then the warm or
   cold anomaly of its side of the ocean, which the land beside it takes
   too, fading over 50 km
   ([ocean currents](ocean-currents.md)). Under a sea of
   methane or nitrogen the datum is the mean height of the surface, as
   on a dry world: the timeline's climate knows no such sea, and its mean
   is the whole body's. Measured from the sea, which can lie kilometres
   below that mean, the lapse rate would cool the whole body (#773). The
   sea's surface is then warmer than the datum by $\Gamma_s$ times its
   depth under it.

**The lapse rate** is

$$
\Gamma_s = \gamma(p_s)\,\frac{g}{c_p}
$$

with $p_s$ the timeline's surface pressure and $c_p$ the heat capacity
of the planet's own air at the datum, read at the planet's global mean
surface temperature: one lapse rate per planet
([gas heat capacity](gas-heat-capacity.md), issue #828). Forget et
al.'s −5.05 K/km, which γ is a ratio to, is $g / c_p$ with their
735.9 J kg⁻¹ K⁻¹ (eq. 3), which they give without a temperature: it is
CO₂'s heat capacity near 200 K in the tables (derived); the 298 K
value would give 4.4 (derived). The
timeline publishes each gas as a weight (its mass times the gravity
over the planet's area, in bar), not as a partial pressure; `science`
converts the whole air to partial pressures
(`Weights::partial_pressures`) and takes its dry heat capacity from
them, as it already does for its radiative column. γ is
interpolated linearly in $\log p_s$ between three points:

| $p_s$ | γ | From |
| --- | --- | --- |
| ≤ 0.01 bar | 0 | Today's Mars: "no significant effect" (Forget et al. 2013; Fan et al. 2023) |
| 0.5 bar | 0.30 | Forget et al. 2013: −1.5 over −5.05 K/km |
| ≥ 2 bar | 0.50 | Forget et al. 2013: −2.5 over −5.05 K/km |

A check it was not fitted on: at 1 bar the interpolation gives
γ = 0.40. With the heat capacity of the reference Earth's air (study
37's gases, argon included, converted to partial pressures), about
1004.7 J kg⁻¹ K⁻¹ at 298 K and 1004.4 at Earth's 288 K, $g / c_p$ is
9.76 K/km and $\Gamma_s$ = 3.90 K/km at 298 K and 3.91 K/km at 288 K
(derived): at the lower edge of Minder et al.'s 3.9 to 5.2, and inside the
−3 to −6.5 K/km Forget et al. quote for Earth. A body without air
publishes a surface pressure of 0. The map sets γ = 0 for any
$p_s \le$ 0.01 bar before it takes a logarithm, so the first row covers
it.

**Ice.** Sea ice on the map is the timeline's published ice line
(`ice_edge`), and the land ice of a world with no water cycle the
published edge of the ice sheets its albedo used (`ice_sheet_edge`, issue
1018); the map does not choose its own. That line is water's: a sea of
methane or nitrogen gets no sea ice, since the timeline publishes it only
where it is liquid.

**What it stores.** The mean, warmest and coldest step temperature of
each cell (`climate.temperature.mean`, `.warmest`, `.coldest`, K) and
the sea ice (`climate.sea-ice`: 1 on a sea cell inside the ice line, 0
elsewhere), then `climate.summer` and `climate.warm-season` (see
[climate-classes.md](climate-classes.md#in-the-map)). The twelve step
temperatures are computed once, in one place, and the fields are read
from them. A tidally locked planet has no zonal profile (issue #604),
nor has a planet whose profile leaves the energy balance's domain
(issue #1145), so it has no climate fields.

### The check of the map's mean

A tier-2 test (`the_map_mean_matches_the_global_mean`) brings the map's
annual mean back to the datum by $\Gamma_s$ and compares it with the
timeline's global mean, before the ocean currents are added. It checks
the code, not the physics: neither
the mask nor the coast moves an annual mean, so only the numerics can.
The tolerance is derived, not calibrated: the test computes, on the
profile it checks, the sum of

1. the error of the interpolation between bands: at most
   $h^2 \max|T''| / 8$ for a linear interpolation between points $h$
   apart (the error theorem of polynomial interpolation, Burden, Faires
   & Burden 2016, § 3.1, with $\max|(x - a)(x - b)| = h^2/4$);
2. the gap between a band's mean and the profile's value at the band's
   centre, if the scheme treats the band means as point values: at most
   $h^2 \max|T''| / 24$ (derived: the mean of a quadratic over an
   interval of width $h$ exceeds its centre value by $h^2 T'' / 24$);
3. the quadrature error of the map's grid, its area-weighted sum against
   the profile's exact mean, computed on the profile itself.

Here $h = 2/36 = 1/18$ in $x = \sin\varphi$, the variable the bands
are equal in, and $T'' = d^2T/dx^2$. $\max|T''|$ is estimated by the
second differences of the band means over $h^2$; near a kink (the ice
edge, the sea-ice step) that is an estimate, not a bound. The map interpolates in
$x$, not in latitude, where the bands would be unequal (about 3.2° at
the equator, 19.2° for the polar band); that option was not taken.
Poleward of the outermost band centres ($|x| > 1 - 1/36$, an area
share of 1/36) the map extrapolates and the first bound does not
hold. The line through the two outermost centres $a$ and $b$ errs by
$\tfrac12 T'' (x - a)(x - b)$ at most, and over the half-band beyond
the last centre $|(x - a)(x - b)| \le (h/2)(3h/2) = 3h^2/4$, so the
first term becomes $3h^2 \max|T''| / 8$ there; the second term is
unchanged. The area-weighted tolerance is therefore

$$
\tfrac{35}{36}\left(\frac{h^2 M}{8} + \frac{h^2 M}{24}\right) +
\tfrac{1}{36}\left(\frac{3 h^2 M}{8} + \frac{h^2 M}{24}\right) +
\varepsilon_\text{grid}
$$

with $M$ the largest second difference of the annual band means over
$h^2$ and $\varepsilon_\text{grid}$ the quadrature term (3). On the
reference planets (a 16-cell grid, 1 536 cells) the map's mean stays
within 0.19 K of the timeline's: the largest gap, 0.19 K on MGS 43177 e,
is under its own 0.96 K tolerance, and each body has its own, from
0.12 to 1.3 K.
`the_sea_ice_bounds_its_zone` checks the sea ice's geometry on the same
grid: the area share of all cells inside a cap's or a belt's edge
against $1 - x$ or $x$, within the area of the cells the edge's latitude
crosses (the published `ice_share` is the ice sheets', capped by the
water's reach and counting land ice, so it is not the sea ice's area;
the sea ice follows the ice line, `ice_edge`).

The second term came from checking study 43 against what #796
publishes: the profile holds band means, not point values.

### The stored range

The three temperature fields (`climate.temperature.mean`, `.warmest`,
`.coldest`) are stored as 16-bit integers over a fixed range. A cell
whose step temperature falls outside it, or is not a number, is never
clamped: the world keeps its relief, gets no climate fields, and the
CLI reports the note `world.climate.temperature-out-of-range` (#837).

**The top: 4300 K, the hottest published surface.** The system
engine's search for a surface temperature stops at the effective
temperature of the hottest star that lights the body (the second law;
study 41, issue #775), save a lower bound it keeps above that ceiling
and the internal heat a greenhouse amplifies; a body without a star
searches to 10⁶ K. That is far past any column the engine can model.
The published profiles stop lower. Turbet et al. 2020 ran their
"inverse radiative-convective" steam columns, convective from the
ground, over surface temperatures "from 300 to 4300 K" and hold their
fit valid "as far as surface temperature remains between 300 and
4300 K" (§ 2.1, § 2.2); no published steam or CO₂ profile reaches
5000 K, and the radiative-convective ones, which let the air settle its
own structure, stop near 2200 K at an equilibrium temperature near
1000 K (study 41, in
[planet atmospheres](planet-atmospheres.md)). The 4300 K top is the
hottest surface of any published profile, the convective family's. The
engine holds that value, `science::steam::PUBLISHED_SURFACE_TOP`, and
marks a planet whose global mean lies past it with
`planet.climate.past-published-profiles`. The map reads the same
constant (`world::climate::TEMPERATURE_RANGE`, world engine 5, #841),
so the bound has one source and one code path. Before #841 the range was
20 to 3000 K, the acceptance range of #450, which no physics sets. The
map tests each cell's step, not the global mean, so a planet under
4300 K on average with a hotter step gets the map's note without the
engine's mark.

**What it covers.** On the tier-2 check grid, with the synthetic
±4 km height ramp of `the_map_mean_matches_the_global_mean` (a dry
runaway is all land, so its lowest cells are warmed by the lapse
term), the hottest steps of the reference planets are 3804.8 K
(MGS 43177 c, global mean 3701.8 K), 3568.9 K (MGS 65909 d) and
3455.7 K (MGS 43177 b), measured on `main`
29728fb2 with a scratch probe, not committed. All three lie between
3000 and 4300 K: they lost their climate fields under the old range
and keep them under the new one; a tier-2 test pinned all three until
system engine 48, which gave reference 8 an F host (#1100): MGS 65909 d
is now about 1470 K, and the test pins the two of seed 6.

**The resolution.** A 16-bit integer holds 65 535 steps, so the range
gives (4300 − 20) / 65 535 = 0.065 K a step (0.045 K over 20 to
3000 K), far finer than any contrast a map shows.

**The bounds not taken.**

- *One range per body* (its own steps' minimum and maximum; the world
  file already stores a range per field): the finest steps and no bound
  to justify, but it maps columns the engine marks as extrapolated, and
  gives each world its own step.
- *The second-law ceiling*: no body ever refused, but one range must
  then reach the hottest star the engine draws (already 11 313 K for
  seed 25 in study 41, so 0.17 K a step or coarser), and it maps
  surfaces no published profile reaches.
- *The rock's boiling point*: silicate surfaces boil at 1 bar near
  3127 K (silica) and 3300 ± 300 K (forsterite) (Davies et al. 2020).
  Both lie under MGS 43177 c's 3805 K step, and that body's air held
  about 1400 bar of steam and CO₂ in study 41's dump (engine 2d-4
  inputs, not its air today): a 1-bar boiling
  point bounds no column the engine makes.

**The bottom: 20 K** stays #450's definition, not studied here. The
Earth-like reference planet stays far from it: its coldest step on the
tier-2 check grid is 236.5 K (MGS 20230 b; 154.3 K before it had Earth's
day, #1533).

### Calibrations

- **γ below 0.5 bar and between the points.** Where γ leaves 0
  (0.01 bar) and the interpolation in $\log p_s$ between Forget et al.'s
  points are a calibration: the points of their Figure 7 are not
  tabulated. Fan et al.'s 7 % at τ = 0.01 and 1 bar, and γ ≈ 0 for
  τ ≤ 0.01, support a γ near 0 in thin air.
- **The coastal distance, $L$ = 680 km (560–850).** Fitted on the
  monthly normals of twenty low stations (below 500 m), 48 to 57 °N,
  from Valentia to Irkutsk, all from NOAA NCEI's *WMO Climatological
  Standard Normals 1991–2020*. The distance is the great-circle distance
  to the nearest coast of any sea (Natural Earth 10 m land; the Caspian
  and the Aral counted as lakes), the one the map computes. The fit uses
  Stine et al.'s gain, so that the stations' latitudes do not matter:
  the amplitude of the first annual harmonic of the twelve monthly
  means, over that of the daily-mean sunlight at the station's latitude.
  The model is the map's,
  $G(d) = G_\text{sea} + (G_\text{land} - G_\text{sea})(1 - e^{-d/L})$,
  fitted by least squares. The range of $L$ is where the residual stays
  within about one standard error of its minimum.

  | Distance | $L$ (km) | $G_\text{sea}$ | $G_\text{land}$ | R² |
  | --- | --- | --- | --- | --- |
  | Nearest sea (the map's) | 680 (560–850) | 24.5 | 89.2 | 0.94 |
  | Atlantic, along the parallel | 3300 (2650–4250) | 26.2 | 93.0 | 0.94 |

  Gains in °C (kW m⁻²)⁻¹. $L$ holds when Paris (urban), Tomsk (56.5 °N)
  and Irkutsk (467 m, by Lake Baikal) are dropped: 680 km (540–900).
  Checks it was not fitted on: the sea gain, 24.5, is within the spread
  of Stine et al.'s ocean mean, 28 (sd 15), and fixing it at 28 gives
  $L$ = 800 km; the inland gain, 89, is above their mean over all land,
  74, as it should be, since that mean counts the coasts. The legacy
  app's 400 km is below the fitted range. The twenty stations, their
  ranges and distances are in study 43, § 2.

### Where it departs from the science

- **The stored range holds the temperature axis only.** Turbet et
  al. 2020's 4300 K is the top of fits made for 1 to 30 S⊕ and 2.7 bar
  to 27 kbar of pure steam; the hot reference planets lie at 51 to
  1315 S⊕ with up to about 1200 bar of CO₂ in study 41's dump. Their
  maps are drawn from a column outside the sources on those axes,
  which the engine does not mark. A map with a step past 4300 K gets no
  climate fields at all.
- **γ depends on the pressure only.** The air's opacity is the stronger
  control (Fan et al. 2023), and γ is capped at Forget et al.'s 0.50:
  Venus and Titan get mountaintops warmer than they should.
- **One lapse rate for the whole year and everywhere.** No seasonal or
  daily cycle of the rate, no cold air pooling in basins, no contrast
  between windward and lee slopes (Minder et al. 2010).
- **Venus's air is not an ideal gas.** At about 90 bar, $g / c_p$ of an
  ideal gas is not exact (Dutt & Limaye 2018): VIRA's air holds 3 %
  more heat than pure CO₂ in the ideal-gas tables (derived,
  [gas heat capacity](gas-heat-capacity.md)).
- **The coast acts in every direction.** There is no prevailing wind
  yet, so a west coast and an east coast damp alike; Stine et al. find
  the distance to the west coast the control. The distance comes from
  one transect.
- **A band with little land.** The division by $\langle w \rangle$
  assumes the band's land cells sample the distances; a band holding one
  small island has $\langle w \rangle$ near 0 and keeps the row's swing
  as it is. A band that is mostly coastal has the opposite problem: its
  $\langle w \rangle$ is small, so the few interior cells it holds take
  a large factor $w / \langle w \rangle$. The factor has no cap (a cap
  would break the band's land mean, which the division keeps equal to the
  engine's), and the tier-3 census (`climate_census.rs`, 15 km worlds of
  the reference planets, in the pull request of #797) measures the
  largest factor per band. On the one reference planet with a sea (the
  earth-like body of seed 7, 29.2 % land) it is 1.9 to 3.4 over the
  bands, the largest in band 2 (near the south pole); the other
  reference planets are dry and every factor is 1.
- **Linear in $x$.** The map is piecewise linear between band centres,
  so a kink of the profile (the ice edge) is smoothed over a band and
  the map has a kink at every centre; the tolerance above bounds the
  error where the profile is smooth.

## Sources

1. Fan, S., Jansen, M. F., Mischna, M. A. & Kite, E. S. 2023, "Why are
   mountaintops cold? The transition of surface lapse rate on dry
   planets", *Geophysical Research Letters* 50, e2023GL106683,
   [doi:10.1029/2023GL106683](https://doi.org/10.1029/2023GL106683).
   The surface lapse rate and γ (eqs. 1, 4, 5), the energy budget of the
   ground, γ over pressure and opacity.
2. Forget, F., Wordsworth, R., Millour, E., Madeleine, J.-B., Kerber,
   L., Leconte, J., Marcq, E. & Haberle, R. M. 2013, "3D modelling of
   the early martian climate under a denser CO₂ atmosphere: Temperatures
   and CO₂ ice clouds", *Icarus* 222, 81–99,
   [doi:10.1016/j.icarus.2012.10.019](https://doi.org/10.1016/j.icarus.2012.10.019),
   preprint [arXiv:1210.4216](https://arxiv.org/abs/1210.4216). The
   surface lapse rate from 0.5 to 2 bar and on Earth (p. 11 of the
   preprint).
3. Minder, J. R., Mote, P. W. & Lundquist, J. D. 2010, "Surface
   temperature lapse rates over complex terrain: Lessons from the
   Cascade Mountains", *Journal of Geophysical Research* 115, D14122,
   [doi:10.1029/2009JD013493](https://doi.org/10.1029/2009JD013493).
   Earth's annual and seasonal surface lapse rates.
4. Wordsworth, R. D. 2016, "The climate of early Mars", *Annual Review
   of Earth and Planetary Sciences* 44, 381–408,
   [doi:10.1146/annurev-earth-060115-012355](https://doi.org/10.1146/annurev-earth-060115-012355),
   preprint [arXiv:1606.02813](https://arxiv.org/abs/1606.02813).
5. Spiga, A., Forget, F., Lewis, S. R. & Hinson, D. P. 2010, the
   structure and dynamics of the Martian boundary layer, 19th AMS
   Symposium on Boundary Layers and Turbulence, Keystone, paper 4A.6,
   [extended abstract](https://ams.confex.com/ams/pdfpapers/173485.pdf).
   Amazonis (about −3.6 km) and Tharsis (about +2.5 km) have similar
   surface temperatures.
6. Leovy, C. 2001, "Weather and climate on Mars", *Nature* 412, 245–249,
   [doi:10.1038/35084192](https://doi.org/10.1038/35084192). Table 1.
7. Seiff, A. & Kirk, D. B. 1977, "Structure of the atmosphere of Mars
   in summer at mid-latitudes", *Journal of Geophysical Research* 82,
   4364–4378,
   [doi:10.1029/JS082i028p04364](https://doi.org/10.1029/JS082i028p04364).
8. Cassano, J., ATOC 3050 lecture notes, ch. 4, "Water vapor",
   University of Colorado Boulder. The moist adiabat (pp. 11–13).
9. Stine, A. R., Huybers, P. & Fung, I. Y. 2009, "Changes in the phase
   of the annual cycle of surface temperature", *Nature* 457, 435–440,
   [doi:10.1038/nature07675](https://doi.org/10.1038/nature07675), and
   its supplement. The gains over land and sea, the distance to the
   coast.
10. Dwyer, J. G., Biasutti, M. & Sobel, A. H. 2012, "Projected changes
    in the seasonal cycle of surface temperature", *Journal of Climate*
    25, 6359–6374,
    [doi:10.1175/JCLI-D-11-00741.1](https://doi.org/10.1175/JCLI-D-11-00741.1).
11. McKinnon, K. A., Stine, A. R. & Huybers, P. 2013, "The spatial
    structure of the annual cycle in surface temperature: Amplitude,
    phase, and Lagrangian history", *Journal of
    Climate* 26, 7852–7862,
    [doi:10.1175/JCLI-D-13-00021.1](https://doi.org/10.1175/JCLI-D-13-00021.1).
    Searched; no distance scale.
12. Stonevicius, E. et al. 2018, "Continentality and oceanity in the mid
    and high latitudes of the Northern Hemisphere and their links to
    atmospheric circulation", *Advances in
    Meteorology* 2018, 5746191,
    [doi:10.1155/2018/5746191](https://doi.org/10.1155/2018/5746191).
13. Mikolášková, K. 2009, "A regression evaluation of thermal
    continentality", *Geografie* 114(4), 350–362,
    [doi:10.37040/geografie2009114040350](https://doi.org/10.37040/geografie2009114040350).
14. Hijmans, R. J., Cameron, S. E., Parra, J. L., Jones, P. G. &
    Jarvis, A. 2005, "Very high resolution interpolated climate surfaces
    for global land areas", *International Journal of Climatology* 25,
    1965–1978, [doi:10.1002/joc.1276](https://doi.org/10.1002/joc.1276).
    Its interpolation error is a different quantity from the map's
    tolerance, and is not used.
15. Dutt, A. & Limaye, S. S. 2018, "Adiabatic lapse rate and static
    stability in the Venus atmosphere calculated from real gas mixture
    models", [arXiv:1806.06835](https://arxiv.org/abs/1806.06835).
16. Hörst, S. M. 2017, "Titan's atmosphere and climate",
    [arXiv:1702.08611](https://arxiv.org/abs/1702.08611) (Griffith et
    al. 2008 through it).
17. NOAA NCEI, [WMO Climatological Standard Normals
    1991–2020](https://www.ncei.noaa.gov/products/wmo-climate-normals),
    accession 0253808, v3.3, `wmo_normals_9120_TAVG.csv`. The twenty
    stations of the coastal fit.
18. Natural Earth, 10 m land polygons (`ne_10m_land`), for the stations'
    distances to the sea.
19. NOAA, NASA & U.S. Air Force 1976, *U.S. Standard Atmosphere, 1976*,
    NOAA-S/T 76-1562, Washington. The tropospheric lapse rate of
    6.5 K/km.
20. Burden, R. L., Faires, J. D. & Burden, A. M. 2016, *Numerical
    Analysis*, 10th ed., Cengage, § 3.1 (the error of Lagrange
    interpolation).
21. Turbet, M., Bolmont, E., Ehrenreich, D. et al. 2020, "Revised
    mass-radius relationships for water-rich rocky planets more
    irradiated than the runaway greenhouse limit", *A&A* 638, A41,
    [doi:10.1051/0004-6361/201937151](https://doi.org/10.1051/0004-6361/201937151),
    [arXiv:1911.08878](https://arxiv.org/abs/1911.08878) (v3, § 2.1 and
    § 2.2). The 300 to 4300 K range of their steam profiles, the stored
    range's top.
22. Davies, E. J., Carter, P. J., Root, S., Kraus, R. G., Spaulding,
    D. K., Stewart, S. T. & Jacobsen, S. B. 2020, "Silicate melting and
    vaporization during rocky planet formation", *J. Geophys. Res.
    Planets* 125, e2019JE006227,
    [doi:10.1029/2019JE006227](https://doi.org/10.1029/2019JE006227),
    [arXiv:2002.00998](https://arxiv.org/abs/2002.00998) (§ 3.1, read
    for study 41). The 1-bar boiling points of forsterite (3300 ± 300 K)
    and silica (3127 K, Chase 1998 as they quote it).

The values marked "derived" were computed for study 43 from these
sources. γ's lower bound and interpolation, and $L$, are calibrations
(see [Calibrations](#calibrations)). Study 43's sources list says how
far each source was read, and which were searched and not reached.

## See also

- [43-spatial-temperature (Wiki)](https://github.com/cyboooooorg/map-generator/wiki/43-spatial-temperature):
  the study, with the stations' table and the fit.
- [How warm is each latitude, and how much do the seasons
  swing?](energy-balance-climate.md): the profile the map lays out.
- [How does axial tilt make climate zones and seasons?](axial-tilt-climate.md):
  the legacy app's map temperature, which W3a replaces.
- [Why is one side of a mountain range dry?](rain-shadows.md): the
  free air's lapse rates, dry and moist.
- [Where does the rain fall, and how much?](precipitation.md): the
  rain the map lays out with the same coast distance.
- [Why are mountains lower on heavier planets?](mountains-and-gravity.md):
  the relief the map cools.
- [How much heat does a gas hold?](gas-heat-capacity.md): the air's
  heat capacity the lapse rate divides by.
