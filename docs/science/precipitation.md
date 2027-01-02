# Where does the rain fall, and how much?

Seen from: the map's precipitation, cell by cell and season by season,
once W3b (issue #798) lays the engine's zonal water cycle out on the
relief. The study behind this page is
[Wiki study 44](https://github.com/cyboooooorg/map-generator/wiki/44-precipitation)
(issue #795). It starts from the temperature profile of
[How warm is each latitude?](energy-balance-climate.md) (study 42,
issue #796) and from the map's temperature of
[How cold is a mountaintop?](surface-temperature.md) (study 43). It
replaces the legacy rain that
[Why is one side of a mountain range dry?](rain-shadows.md) describes.
[In the app](#in-the-app) says what the map does with it.

## Short answer

Rain is the other half of evaporation. Over a year, as much water falls
as rises, so the study asks three questions in turn: how much water
rises, where it comes down, and what the relief and the distance from
the sea do to it.

**How much.** On Earth the whole globe evaporates, and rains, about
2.76 mm a day, or 80 W m⁻² of latent heat (Trenberth et al. 2009). For
another planet, no source gives a law. The map takes the part of the
absorbed sunlight that a warm, wet surface can spend on evaporation (the
Penman form), with the fraction set by the planet's own temperature and
air, and fits its size on Earth's 80 W m⁻². In thin air that share
grows without limit, so it is capped by what a wind can carry away
from a wet surface, with Earth's ocean wind and surface warmth.

**Where.** Rain follows the winds that carry the water. Rising air at
the equator and in the storm tracks rains, and sinking air in the
subtropics dries. The map splits the heat the engine already moves
poleward into a moist Hadley branch and eddies, which gives the pattern.
The width of the Hadley cell, and so of the trade-wind belt, follows the
planet's rotation, air pressure, tilt and year length.

**Relief and coast.** Wind forced up a range rains on the way up and
arrives dry on the way down. A cell rains more the higher it stands above
the lowest ground within 40 km, and less the higher the crest it lies
behind since the sea, which recharges the air. The air dries
over the land and recharges over the sea, along the same 2000 km, fitted on
the rain measured on Earth: there is less rain far from the sea, and a narrow
sea waters its shores less than an ocean does. In the subtropics the east
of a continent is wet and its west is dry, because the heated land makes
the air rise in the east and sink in the west.

## The science

### How much water rises

Earth's global mean is 2.63 mm a day in the satellite record (GPCP,
2000 to 2004), or 76.2 W m⁻² of latent heat. Trenberth, Fasullo & Kiehl
(2009) raise it by 5 % "somewhat arbitrarily" and adopt 80.0 W m⁻²
(2.76 mm a day).

No source gives the global rain of a planet as a law of its temperature,
sunlight and air pressure. The study searched three times. The pieces it
found:

- **A warm world rains more, up to a limit.** In an idealised climate
  model at a fixed pressure, rain "increases linearly with temperature
  at a rate of 0.12 mm day⁻¹ K⁻¹" in the cold and then saturates,
  "reaching 5.90 mm day⁻¹ in the warmest simulation"; near 288 K it
  grows by 2.5 % per kelvin (O'Gorman & Schneider 2008).
- **The ceiling.** In the hottest air, all the sunlight the ground
  absorbs could at most be spent evaporating water, which sets a cap
  (O'Gorman & Schneider 2008, Eq. 6). The cap is not exact: with a
  spectral window the maximum was "significantly lower".
- **The Penman form.** Evaporation is the fraction $\eta$ of the energy
  available at the surface, with $\eta = 1/(1 + \beta_0)$. The ratio
  $\beta_0$ compares the air's heat capacity with the latent heat the
  saturated air could carry: it is large in cold air, which holds little
  vapour, and small in hot air (Siler, Roe, Armour & Feldl 2018, Eqs. 10–13). Their
  global rain, $\eta(T_a) \times 197$ W m⁻², takes its 197 from one
  climate model, not from Earth.
- **The radiative constraint.** Rain is tied to how fast the free
  troposphere can cool by radiation (Allen & Ingram 2002; Jeevanjee &
  Romps 2018; O'Gorman et al. 2012). It gives a slope, about 3 % per
  kelvin at 300 K, not an absolute value, and "outside the 290 ≤ T_s ≤
  310 K range, additional physics must be invoked". Not used.

### The evaporation limit at low pressure

The Penman share has no limit in thin air
([Wiki study 51](https://github.com/cyboooooorg/map-generator/wiki/51-evaporation-limit-low-pressure),
issue #937). $\beta_0 = c_p / (\alpha L q^*)$ falls with the pressure,
since $q^* \propto e_s / p_s$, so $\eta$ tends to 1 as $p_s$ falls:
under 600 Pa of CO₂ at 210 K, with an illustrative $A$ = 55 W m⁻², the
Penman share alone evaporates 348 µm of water a sol. The air cannot
carry that much away. The flux a wind can carry is the bulk formula,
$\rho_a\,C_E\,U\,\Delta q$, and $\rho_a q^*$ is the density of
saturated vapour, which does not depend on the pressure: thin air
carries away as much vapour as thick air at the same wind, not more.
Mars climate models set the surface water flux with that bulk form
(Navarro et al. 2014, Eq. 1, $\rho C_d u_* (q_{sat} - q_w)$), and Naar
et al. (2026, p. 5) note that the latent heat of ice sublimation is
"usually neglected in PCM studies of the Martian global water cycle
because of the low temperatures of water ice frost on Mars,
corresponding to small energy fluxes": on Mars the energy is not what
limits evaporation.

**The law.** Per band and step, the evaporation is the smaller of the
Penman share and the bulk flux:

$$L E = \min\big(\eta(\bar T, p_s)\,A,\; L\,\rho_a\,V\,d\big),$$

$$d = q^*(\bar T + \Delta T) - \mathrm{RH}\,q^*(\bar T)$$

with $\rho_a = p_s M / (R \bar T)$ the density of the planet's dry air
($M$ its molar mass), $q^*$ the saturation specific humidity of the Penman
share at $p_s$, $\mathrm{RH}$ = 0.8 the relative humidity the cycle
already uses (Siler, Roe & Armour 2018), $V$ = 9.14 × 10⁻³ m s⁻¹ and
$\Delta T$ = 0.76 K. The deficit is the bulk formula's own: "$E =
[q^*(T_s) - r q^*(T_a)]\rho C_H u$ … where $q^*$ is the specific
humidity at saturation, $T_s$ and $T_a$ are the temperatures of the
ocean surface and near-surface atmosphere, $r$ is the near-surface
relative humidity" (Siler, Roe, Armour & Feldl 2018, Eq. 2, p. 3984);
Richter & Xie (2008, Eq. 2, p. 2) write the same, "$Q_E = L_v C_E
\rho_a W [q_s(T) - \mathrm{RH}\,q_s(T + S)]$ … where $T$ is sea surface
temperature (SST), $S = T_a - T$". The relative humidity is referenced
to the air, and Siler et al.'s $\eta$ is "a function of $T_a$ alone"
(p. 3985), so $\bar T$ plays $T_a$ and the surface is $\Delta T$ warmer:
"On long timescales, $T_s - T_a$ is generally positive over the ocean"
(footnote 1), and "over most parts of the global ocean, SSTs are higher
than the overlying air temperature" (Richter & Xie, pp. 4 and 6). With
$\Delta T = 0$ the deficit is $(1 - \mathrm{RH})\,q^*(\bar T)$, which
neither source gives a value for either. Where $e_s(\bar T + \Delta T)
\ge p_s$ while $e_s(\bar T) < p_s$, $q^*(\bar T + \Delta T)$ has no
value, but its form $q^* = \mu e_s / (p_s - (1 - \mu) e_s)$ tends to 1
as $e_s$ nears $p_s$: the bulk flux continues there with $q^*_s = 1$,
its own limit, $L E = \min\big(\eta A,\; L\,\rho_a\,V\,(1 -
\mathrm{RH}\,q^*(\bar T))\big)$, with no jump (study 51 § 7). Where
$e_s(\bar T) \ge p_s$ too, $\eta$ has no value and the cycle's rule
stays: $E = 0$ ([Departures](#departures)).

**Its edge value, for the map's PET.** The surface layers' potential
evaporation takes the same `min` at each cell's temperature
([Plants against drought](surface-layers.md#plants-against-drought)),
but keeps a value above $T_e$, where $e_s(T_e) = p_s$. There the
limit holds its value at the edge, its limit from below: both
humidities reach $q^* = 1$, so $E_e = \rho_a(T_e)\,V\,(1 -
\mathrm{RH})$ (`evaporation_limit_at_edge`; the user's decision of
2026-12-05, study 50). The water cycle never reads it.

**$V$, from Earth's ocean.** $V = C_E U$ is a transfer coefficient
times a wind. Large & Yeager (2004) give the neutral 10 m coefficients
over the ocean, $1000\,C_D = 2.70/U_{10N} + 0.142 + U_{10N}/13.09$
and $1000\,C_E = 34.6\,\sqrt{C_D}$ (Eqs. 6a–b, p. 7, with $U_{10N}$
in m s⁻¹; "the dependence of $C_E$ and $C_H$ on the square root of
$C_D$ is also theoretical", p. 8).
The global ocean's mean wind follows from Wentz et al. (2007, p. 234):
"over all oceans the increase was 0.08 m s⁻¹ (1.0%) decade⁻¹", so the
mean SSM/I wind is 0.08 / 0.010 = 8 m s⁻¹ (derived). At 8 m s⁻¹,
$C_D$ = 1.091 × 10⁻³, $C_E$ = 1.143 × 10⁻³ and $V$ = 9.14 × 10⁻³
m s⁻¹ (derived). The "1.0 %" is rounded: 0.95 to 1.05 % puts the mean
wind between 7.62 and 8.42 m s⁻¹, and $V$ within −5 % and +6 % (derived);
on Earth the refit share absorbs it, on Mars nothing does. Kent et al.
(2013) warn that "we cannot presently be
confident that the mean wind speed over the ocean is known to the
accuracy required for the calculation of air–sea heat fluxes"; no
global mean of $C_E U$ was found. No source gives a transfer velocity
without a wind:
every low-pressure limit found needs a wind, a boundary-layer height
or a surface–air temperature difference (study 51 § 2).

**$\Delta T$, from ICOADS.** No published global-ocean mean of $T_s -
T_a$ was found: Siler et al. give none (their $\kappa$ is a residual),
Richter & Xie none, Large & Yeager none. Study 51 computes it from the
International Comprehensive Ocean-Atmosphere Data Set, Release 3, the
1° enhanced monthly summaries (Freeman et al. 2017; NOAA PSL ERDDAP
dataset `esrlIcoads1ge`): the variable `smina` ("Sea-air Temperature
Difference"), with `qsminq`, `rhum` and `shum`, every month from 2005
to 2014, on every third degree of latitude and longitude (89.5° N to
87.5° S, 0.5° E to 357.5° E). A month-cell counts when `smina`,
`qsminq`, `rhum` and `shum` are all reported; each latitude row is
averaged over its month-cells (a row needs at least 30), and the rows
are then weighted by the cosine of their latitude, which removes the
weight the shipping lanes give some latitudes. The result (derived):

| $T_s - T_a$ | $q_s - q$ | RH of the air | $q / q_s(T_s)$ | SST |
| --- | --- | --- | --- | --- |
| 0.76 K | 3.86 g/kg | 80.1 % | 0.769 | 19.1 °C |

Each 30° belt from 60° S to 60° N lies between 0.69 and 0.85 K; the
plain mean over month-cells, which the shipping lanes weight, gives
0.81 K. The air's 80.1 % confirms the 0.8 of Siler et al. as a humidity
of the air, not of the surface. The script and the download are in
study 51, so the number can be reproduced.

**On Earth.** On the energy balance's Earth profile (that of
`available_share_gives_earth_80`), the limit binds in 132 of the 432
band-steps and lowers $L\langle E\rangle$ from 80.009 to 74.40 W m⁻² at
`AVAILABLE_SHARE` 0.500 (study 51, before the ocean's share of study
53). On the engine with the ocean's share (engine 19), it binds in 158
band-steps and lowers 79.999 to 73.19 W m⁻² at 0.5015; the share refit
to 0.579 gives back 80.024 W m⁻², with the limit binding in 204
band-steps, and on
[the CIPM air](radiative-transfer.md#earths-reference-air) of #1229
the refit to 0.578 gives 79.983 W m⁻², binding in 204
([Calibrations](#calibrations)). The gap is not a missing term: the
engine's mean deficit at sea is 3.48 g/kg with $\Delta T$ (2.94
without), against ICOADS's 3.86. A band and season step averages the
temperature over longitude and over the month, and $q^*$ is convex, so
the deficit of the mean is smaller than the mean deficit.

**Earth's zonal shape.** The refit keeps the global mean; where it
moves $E$ is checked against the ocean's latent heat from ICOADS (study
51 § 6.1, derived): the "Latent Heat Parameter" `lflx`, the mean of
$U(q_s - q)$, of the same 1° enhanced monthly summaries, 2005–2014,
averaged per latitude row and calendar month, then into the 36 bands
with a cosine weight, times $L\,\rho\,C_E$ (Large & Yeager's 2.5 × 10⁶
J kg⁻¹, 1.22 kg m⁻³, and $C_E$ at 8 m s⁻¹). ICOADS is the sea only and
the engine land and sea, so the shape divides each by its own mean over
44° S–59° N, the bands ICOADS reports every month. Annual $L E$, W m⁻²,
northern bands (the profile is symmetric), on the engine with the ocean's
share of study 53, on legacy's air (before #1229):

| Band | No limit, 0.5015 | Limit, 0.579 | ICOADS | Shape: no limit / limit / ICOADS |
| --- | --- | --- | --- | --- |
| 1.6° | 90.4 | 108.2 | 117.5 | 0.98 / 1.15 / 1.00 |
| 17.8° | 113.3 | 123.6 | 152.3 | 1.23 / 1.32 / 1.29 |
| 31.9° | 86.8 | 84.2 | 123.3 | 0.94 / 0.90 / 1.05 |
| 44.0° | 64.3 | 51.9 | 64.1 | 0.70 / 0.55 / 0.54 |
| 53.7° | 47.4 | 33.1 | 46.3 | 0.52 / 0.35 / 0.39 |
| 59.4° | 38.5 | 24.6 | 48.4 | 0.42 / 0.26 / 0.41 |
| 66.4° | 20.4 | 16.5 | 51.2 | 0.22 / 0.18 / 0.43 |

In study 51 § 6.1 (before the ocean's share) the limit never bound
equatorward of 16°; poleward it binds in the
local spring and summer (study 51 § 6.1 gives the steps). There it
brings the mid-latitudes onto ICOADS's shape (44.0°: 0.55 against 0.54)
and every summer value nearer to ICOADS's (59.4° N, 20 May to 20
August: 84 to 45 W m⁻², ICOADS's June to August 26). The engine's $E$
follows the sunlight and peaks in summer, ICOADS's peaks in winter:
poleward of 55° the annual deficit is the winter's (59.4° N, 20
November to 20 February: 5 W m⁻², ICOADS's December to February 68),
which the limit does not touch (A polar night evaporates nothing, in
[Departures](#departures)). The annual agreement of the mid-latitudes
is therefore in part a compensation: at 44.0° N the summer stays twice
ICOADS's (73 against 36) and the winter a third of it (29 against 85),
not a seasonal cycle that matches. The tropics get worse: the ocean's
share had brought the equator onto ICOADS's (0.98 against 1.00), and
the share's rise lifts it by 20 %; over 44° S–59° N the shape's RMS
deviation goes from 0.079 to 0.103 (before the ocean's share, study 51
found 0.13 to 0.16). $P - E$ does not change (the transport sets it),
so $P$ moves with $E$: the ITCZ stays at the equator, wetter (1370 to
1600 mm a year), and the mid-latitude maximum of $P$ flattens from
44° (1000 mm) to a plateau from 32° to 40° (867 to 876 mm).

**On Mars.** Under 600 Pa of CO₂, with the illustrative $A$ = 55 W m⁻²
(derived, µm of water a sol):

| $\bar T$ | Penman share | Limited | With $\Delta T$ = 20 K |
| --- | --- | --- | --- |
| 200 K | 106 | 0.46 | 22 |
| 210 K | 348 | 1.8 | 71 |
| 220 K | 798 | 6.4 | 207 |
| 240 K | 1516 | 59 | 1516 |

For scale, Naar et al. (2026, p. 16) find that "the 10 milimeters of
ice are sublimated after 162 sols" of a Martian summer, and Dundas &
Byrne (2010) "a total of 6.9 millimeters in their most extreme scenario
for the same duration", 43 to 62 µm of ice a sol (derived). The limit
reaches that only near 240 K: Earth's $\Delta T$ is far below Mars's,
where Kling et al. (2020, Appendix) find "a noontime temperature
difference $T_{surf} - T_{atm} \sim 24$ K", from $T_{atm} =
T_{min}^b\,T_{surf}^{1-b}$, which is 0 when the surface is at its
minimum. No daily or band mean was found.

**Set aside.** Free convection (Ingersoll 1971, Eqs. 1–3; Kling et al.
2020, Eq. 31) needs no wind and is fully sourced, but Ingersoll calls
it "a lower bound on the evaporation rate" (p. 247): on a seasonal
stand-in of Earth it gives 10.2 W m⁻², 88 % below the Penman share's
83.2. A calibrated $V$ keeping
Earth at 80 W m⁻² with the share at 0.500 would need $V \ge$ 0.0238
m s⁻¹ (2.6 times Large & Yeager's), or $\Delta T \approx$ 4 K (5 times
ICOADS's): a value made up against the data. Schneider, O'Gorman &
Levine's form, "$q^*_s - q \approx (1 - H)\,q^*_s$" (2010, p. 3), folds
$\Delta T$ into $H$ referenced to the surface (ICOADS: $1 - 0.769$): it
gives 72.7 W m⁻² at share 0.500, within 2 W m⁻² of the law, but hides
$\Delta T$ in a humidity the cycle uses elsewhere at 0.8 of the air.
Monteith's radiatively coupled Penman (1981, Eqs. 8–9) is the more
physical follow-up: at low pressure it tends to a limit set by the
sensible-heat conductance $g_H$, which still needs a wind.

### Where it comes down: the zonal pattern

A moist energy balance model (Siler, Roe & Armour 2018) explains the
Earth's pattern from the heat transport alone. Air moves heat poleward
in two ways. Near the equator the **Hadley cell** does most of it,
carrying the heat in rising air and its moisture in a low, moist branch
that flows back toward the equator. From about 45° poleward, the
**eddies** (storms) do nearly all of it, mixing heat and vapour along
the temperature gradient. The model assumes the air near the surface
holds 80 % of what it could hold, which is close to the ocean's
observed value (Hwang & Frierson 2010; Frierson, Held & Zurita-Gotor
2007).

Where the flux of moisture diverges, evaporation exceeds rain; where it
converges, rain exceeds evaporation. The model reproduces the wet
equator (the ITCZ, the Intertropical Convergence Zone), the dry
subtropics and the wet storm tracks, and the latitudes where
evaporation equals rain, against reanalysis data. It does not give the
evaporation itself: "if E′ can be determined independently, the
solution for P′ can then be found as the difference". The first section's
evaporation is that $E$.

### How wide is the tropical belt

The Hadley cell ends where its sinking branch ends. The simplest theory
makes its width fall as the inverse of the rotation rate. Climate
models find weaker dependences: roughly $\Omega^{-1/5}$ to
$\Omega^{-1/3}$ (Walker & Schneider 2006), $\Omega^{-1/3}$ for the
downdraft (Mitchell & Hill 2021). At slow rotation "the Hadley cells
are nearly global" (Kaspi & Showman 2015). The cell also widens, about
0.2 to 0.25° per kelvin of warming in an Earth-like model (Frierson, Lu
& Chen 2007).

Guendelman & Kaspi (2019) fitted power laws on a sweep of an idealised
moist planet: rotation from 1/16 of Earth's to Earth's, surface pressure
from 0.5 to 30 bar (in units of their Earth-like 1 bar), tilt from 10°
to 90°, year from 1/8 to 4 times 360 days. The width of the descending
branch fell with rotation and with pressure, and rose, weakly, with tilt
and with the length of the year. They give no absolute latitude, so the
study anchors it to Earth's 30°. "Although this fit is for a specific
model in a specific configuration, it gives a first order
approximation."

The map puts the trade easterlies equatorward of the cell's edge and the
westerlies poleward. That is the qualitative picture of every source
read, but tying the edge of the descending branch to the boundary
between the two is an inference: no source read states it, and none
gives the latitude of the boundary against rotation.

The map does not switch the wind at the edge itself. Over one zonal band
of $x = \sin\varphi$ centred on it (2/36, about 3.7° of latitude at
Earth's 30° edge, wider toward the poles) a cell's shadow mixes the two
winds', linearly in $x$: the westerlies' share is
$\mathrm{clamp}((|x| - \sin\Phi_w)/\Delta x + 1/2, 0, 1)$. Before world
engine 18 the wind turned at a single parallel, so
on a range the windward and the lee sides swapped between two rows of
cells, and the rain, and the snow and ice that follow it, stepped along
that parallel (issue #997). NOAA puts the trades to about 30° and the
westerlies from 35° (see
[rain shadows](rain-shadows.md#which-side-is-windward-the-wind-belts));
the band's width is the climate's own zonal band, a definition, not a
measured width of the transition between them.

### Where the ITCZ is

The zonal-mean ITCZ lies close to the latitude where the atmosphere's
energy flux changes sign, "to within 1–2 degrees accuracy" in the annual
mean, "as long as the ITCZ remains close to the equator" (Bischoff &
Schneider 2014). The two need not coincide, and their separation can
change with the climate or the season. At slow rotation the predictors
"overestimate off-equatorial ITCZ locations" (Faulk et al. 2017). On
Earth the observed zonal ITCZ "varies from 5.3 S in the boreal winter to
7.2 N in the boreal summer" (Donohoe et al. 2013). How far it wanders
depends on the heat capacity of the surface: with a 50 m slab ocean "the
maximum precipitation remains within 3 degrees of the equator during all
seasons"; with 2.4 m it "extends to approximately 30 degrees" (Donohoe,
Frierson & Battisti 2014).

### How much of the heat the ocean carries

Near the equator the ocean, not the air, carries most of the heat
poleward. Trenberth & Caron (2001) find that "poleward ocean heat
transports are dominant only between 0 and 17°N" (p. 3433); at 35°,
near the peak of the total transport, the atmosphere carries 78 % of
it in the north and 92 % in the south (pp. 3433 and 3441). Their world-ocean
estimates at 24° N range "from 1.5 ± 0.3 PW … to 2.0 ± 0.3 PW"
(p. 3439); the total peaks near 5.5 PW at 35° (Enderton & Marshall
2009, p. 1593). Held (2001, p. 943) quotes Trenberth & Solomon (1994):
"no more than 20 W m⁻² being transported out of the equatorial belt
(10°N–10°S) by the atmosphere".

Held (2001) explains why. The trade winds push the surface air toward
the equator and the surface water away from it, by the same stress:
"the near-surface branches of both the atmospheric and oceanic
overturnings can be thought of as the Ekman drift associated with the
same surface stress" (p. 943). The two cells then move the same mass
(times $\beta$, "the fraction of the total stress that is exerted on
the ocean", p. 944; 70 % in a GCM he examined, p. 943), and each carries its
energy by its own gross stability: the atmosphere's grows from 0 at
the ITCZ to its largest at the Hadley edge, the ocean's is largest at
the equator and small at the subtropical subduction latitudes. With
$y$ the latitude over the Hadley edge, a quadratic surface temperature
and uniform subsidence, the atmosphere's share of the transport is his
Eq. 12:

$$
f_A(y) = \frac{3\gamma y^2}{1 + y + (3\gamma - 2)\,y^2},
\qquad \gamma = \frac{c_p\,\Gamma_d}{\beta\,c_O\,\Gamma_m}
$$

(Eq. 11 for $\gamma$). "Since $c_O \approx 4c_p$ and $\Gamma_d \approx
3\Gamma_m$, and given the estimate $\beta \approx 0.7$, one has $\gamma
\approx 1$", and "at $y = 1/3$ (corresponding to 10° latitude), the
prediction is that the atmosphere transports 3/13 ≈ 23% and the oceans
10/13 ≈ 77% of the energy" (p. 946). The extracted text of the paper
lost the symbols of its equations: they were reconstructed from his
steps ($S_A = c_p (\Gamma_d/\Gamma_m)\,\Delta T\,y^2$, Eq. 6; $S_O =
c_O \Delta T\,(1 + y - 2y^2)/3$, Eq. 9; $f_A = S_A/(S_A + \beta S_O)$)
and checked against his 3/13 at $y = 1/3$ with $\gamma = 1$; an
independent derivation from his assumptions (uniform subsidence $V = 1 -
y$, subducted water returning at the mean temperature poleward of $y$,
$T_s = T_0 - \Delta T\,y^2$) gives the same $S_O$ and Eq. 12 exactly
(review of study 53, 2026-12-04). He calls
it "a framework for discussion and analysis rather than … a convincing
theory for the partitioning of the flux" (p. 947), and it is an annual
mean: "the partitioning of the seasonally or interannually varying
energy transports in the two media will generally be different"
(p. 944).

Under sea ice the ocean is cut off from the air. In Rose & Marshall's
energy balance model, with the ice a perfect insulator and the water
beneath at freezing, "the ocean heat transport goes to zero at the ice
edge" (2009, p. 2835).

Poleward of the Hadley cell the ocean's heat goes by gyres. Rose &
Marshall drive them with the wind's curl, through a constant $m^{\ast}$
that "is an adjustable parameter that sets the magnitude of the ocean
heat transport (the shape being set by the wind)" (p. 2836).

### Mountains: a wet side and a dry side

Air forced up a slope cools and its vapour condenses. In the simplest
"upslope" model the condensation rate is the wind along the slope times
the vapour density, which falls with height over a scale height $H_m$
of about 4 km in the tropics and 2 km at high latitudes (Roe 2005). For
a 10 m s⁻¹ wind on a 2/50 slope that gives 14 mm an hour, "very heavy
precipitation". Real rain is much less than the upslope rate, because
the same water condenses over and over: in the Alps the upslope
estimate of cloud water is "roughly double the incoming water vapor
flux" (Smith et al. 2003). Above about 40 km in width and about 1.5 km in
height, the forced upslope ascent model "generally gives a good basic
description" (Roe 2005).

What fraction of the incoming vapour a range wrings out is its *drying
ratio*. Measured on large ranges it is 0.43 in the Oregon Cascades,
near 50 % in the southern Andes, 0.45 in Patagonia and 48 % in the
Sierra Nevada and the Cascades (Smith, Barstad & Bonneau; Smith &
Evans; Mayr et al. 2018; Smith 2020), but only 0.03 to 0.12 on narrow
Colorado ranges (Eidhammer et al. 2018). These are storm-time numbers:
the share of the time that saturated air really flows upslope is not
given by any source.

Two facts shape the map's rule:

- **Windward rain grows with height.** In Patagonia, precipitation on
  the western slopes rises by about 0.056 % per metre (Sauter 2020),
  close to Schaefer et al.'s 0.05 % (through Sauter 2020). Daly et al.
  (2008) find 50 to 75 % per kilometre of height across the United
  States, but relative to each cell's own value.
- **The lee is dry, by an amount nobody has a law for.** Smith (2020)
  gives a drying ratio $1 - e^{-h/H}$ for a range of height $h$ and
  saturation scale height $H$ (abstract only). The observed lee-to-
  windward ratios are 0.13 for the Olympics (Forks 3.0 m, Sequim 0.4 m;
  Minder et al. 2008), under 0.09 for New Zealand's Southern Alps (11 to
  12 m a year near the divide, under 1 m on the eastern plains; Wratt et
  al. 2000, through Roe 2005) and under 0.05 for the southern Andes
  (6000 mm on the Chilean coast, under 300 mm in Argentina; Smith &
  Evans).

A warning against the simplest rule: "schemes that automatically make
mean climatological precipitation amount proportional to terrain height
are likely to be in error in regions of high terrain" (Houze 2012). The
Alps' mean maximum lies "midway up the slope".

### How rain fades inland

Makarieva & Gorshkov (2007) fitted an exponential fall of rain with
distance on non-forested transects: North Australia 650 km, NE China
800, West Africa 400, North America 870, Argentina 93 (the Andes) and
220 km, a mean of about 600 km. Forests show no decay. The source is
weak: an advocacy paper for the biotic pump, five or six transects,
distances measured from chosen isohyets rather than the coast, mixing
mountains, monsoon and forest. Hergarten & Robl (2022) quote a "decay
length of about 600 km" from Makarieva et al. (2009, not reached), and
choose 500 km for their own model. The 500 to 7000 km of van der Ent &
Savenije (2011) are recycling scales, not a decay of rain.

Measured over all of Earth's land, the fall from the nearest sea is much
slower ([Wiki study 116](https://github.com/cyboooooorg/map-generator/wiki/116-closed-basins-share),
§ 6, #1582). On CRU CL 2.0's rain (New et al. 2002), averaged on 60 km
cells north of 60° S, the land between 1000 and 1500 km from the sea gets
0.67 of the rain of its own latitude's coast; a fall over 600 km gives
0.16 of it on Earth's relief. The fit is
$P = c(\text{latitude})\,e^{-d/L}$, with a free factor per band of
latitude and $L$ among 200, 300, 400, 600, 800, 1000, 1500, 2000 and
3000 km. "Explained" is the share of the rain's variance inside each band
of latitude; a negative one is worse than no fall at all:

| Latitudes | $L$ = 600 km | Best $L$ | Explained by the best |
| --- | --- | --- | --- |
| All | −0.44 | 3000 km | 0.045 |
| 0–15° | −1.05 | no fall | 0 |
| 15–35° | −0.01 | 1500 km | 0.057 |
| 35–70° | −0.01 | 1500 km | 0.273 |

The distance to the sea explains little: monsoons, sinking air and the
side the wind comes from place Earth's deserts, and no law of distance
gives them. What slows the fall is the water the land itself evaporates,
which rains again: 40 % of the land's rain comes from the land (van der
Ent et al. 2010).

The nearest sea is a poor measure, because it may be a small one. Counted so,
Arabia, between the Red Sea and the Gulf, gets more rain than the Sahara (#1649,
[Wiki study 130](https://github.com/cyboooooorg/map-generator/wiki/130-seas-recharge-the-air)).
The vapour budget of the air does better. Let $m$ be the moisture of
the air, 1 over a sea without shores. The air is mixed in all directions, the
rain empties it everywhere, and only the sea ($S$ = 1, and 0 on land) fills it:

$$
L^2\,\nabla^2 m = m - S
$$

This is the steady budget, without wind and in two dimensions, of Chéry et al.
(2025, Eqs. 12 to 14,
a preprint), with $L = \sqrt{D\,t}$, $D$ the horizontal dispersion and $t$ the
time the rain takes to empty the air.

**In words.** Over the land the air dries over the length $L$; over the sea it
recharges over the same length. On a straight coast between a wide land and a
wide sea, $m$ is 1/2, and it falls by $e$ every $L$ inland. A narrow sea hardly
recharges the air. The bottom of a bay gets less than a cape.

**Against the measured rain**, on the same cells, with a free factor per band of
5° and the wave of [the next section](#the-dry-west-of-the-continents):

| Explained by | 0–15° | 15–35° | 35–60° | 0–60° |
| --- | --- | --- | --- | --- |
| $e^{-d/L}$ from the nearest sea, $L$ = 1500 km | −0.22 | 0.31 | 0.29 | 0.08 |
| The recharge, $L$ = 1500 km | 0.18 | 0.35 | 0.35 | 0.28 |
| The recharge, $L$ = 2000 km | 0.27 | 0.35 | 0.30 | 0.31 |
| The recharge, $L$ = 2500 km | 0.28 | 0.35 | 0.24 | 0.30 |

### How a shadow fades downwind

A rain shadow has two parts with different physics (Wiki study 44,
§ 12):

- **The near lee: descent, drift and lee evaporation.** Deep and short.
  In Smith & Barstad's linear model "lee-side descent, drift and
  evaporation prevent precipitation" past the crest (the conference
  paper of 2003, p. 2; the journal paper of 2004 was not reached); their
  Olympics example (p. 3) takes "a southwest wind with speed 15m/s" and
  cloud time delays that "are each 1000 seconds", so a drift
  $U(\tau_c + \tau_f)$ of about 30 km (derived by study 44, not given
  by the paper). Roe & Baker (2006, p. 866) find
  the lee rain of their standard ridge "negligible for
  $x_s \gtrsim 20$ km".
- **The far field: the vapour the crossing removed.** Air that crossed
  a range of height $h$ has lost the share $1 - e^{-h/H}$ of its vapour
  (Smith 2020's drying ratio). Over land nothing in the sources read
  recharges it: Hergarten & Robl's long-range length $L_l$ is a
  transport length, the distance over which moisture is carried (119 to
  1191 km for their $\beta = 10$ at 50 m s⁻¹, p. 2068; 500 km chosen),
  not a recovery of a shadow, and their model without transverse
  dispersion "causes an infinite precipitation shadow" (p. 2070,
  Fig. 3). Over the sea it is recharged at once: their model takes
  "ocean areas" as "boundaries, where a uniform influx was assumed"
  (p. 2074), as the map does for the shadow; the
  moisture itself recharges over $L$.

The map keeps one lee factor, $\exp(-h_r / (k H_m))$, and takes the
second fact only: the sea resets the shadow. $h_r$ is the height of the
highest ground upwind above the cell, over the land the air crossed
since the sea: the walk upwind stops at the first sea sample, within
the 600 km window, and a sea cell has no shadow. The near lee's fading
and the drying-ratio limit were examined and not taken (see
[Departures](#departures)).

*Searched and not found:* a measured e-folding length for the recovery
of a shadow over the sea (the Hawaiian lee: Xie et al. 2001 describe a
wind wake of 3000 km, not a rain deficit; Kidd & McGregor 2007's TRMM
figures were not reached) or over land downstream of a range; a
climatology of the steadiness of the wind's direction by belt, which
would set how far a shadow spreads across latitude (issue #883).

### The dry west of the continents

The great deserts lie in the west of the subtropical continents. From 15
to 35° of latitude, on land more than 1000 km wide, the measured rain
falls from 844 mm a year on the eastern fifth to 343 mm on the western
one (CRU CL 2.0; [Wiki study 123](https://github.com/cyboooooorg/map-generator/wiki/123-dry-west-of-the-continents)).

- **The heated land splits the air in two.** On a planet that turns, the
  air heated over a continent rises over its east and sinks over its west
  (Wu et al. 2009). Rodwell & Hoskins (1996) explain so the sinking air
  over the eastern Sahara, by the heating of the Asian monsoon.
- **The signal is a wave that goes west.** Heating away from the equator
  sends a long planetary wave westward, damped on its way (Gill 1980).
- **The spin picks the side.** In a climate model of an Earth that turns
  backwards, the Sahara and Arabia turn green, and southern Brazil and
  Argentina become the largest deserts (Mikolajewicz et al. 2018).

No source gives the rain from this. The law is built here from Gill's
wave. Along a parallel, with $Q$ = 1 on land and 0 at sea, $T$ the warmth
the wave brings and $x$ eastward:

$$
-\Lambda \frac{\partial T}{\partial x} = Q - T, \qquad
\Lambda = \frac{c^2 \beta}{f^2}\,\tau, \qquad
w = Q - T
$$

with $c$ = 60 m s⁻¹ the speed of the wave without rotation (Gill 1980),
$\tau$ = 3.5 days the time that damps it, $\beta = 2\Omega\cos\varphi/R$ and
$f = 2\Omega\sin\varphi$. $T$ is averaged over 5° of latitude on each side, since
the wave is wide. $w$ is the rising of the air, and the continent's rain is
multiplied by $e^{s w}$, $s$ = 3. Islands, under 3 million km², neither heat
the air nor take the factor.

**In words.** Going west from the east coast, the warmth builds up and the
air rises less and less. A wide continent is drier in its west than a
narrow one, and a heated land dries the next one to its west, as Asia does
the Sahara.

**Orders of magnitude.** On Earth the wave reaches $\Lambda$ = 5900 km at
25°: 3000 km from the east coast of a land alone on its parallel, $w$ has
gone from about 1 to 0.6 and the factor from 20 to 6, before the scaling
that gives the parallel's land its own rain back. A planet that turns four
times slower has a reach four times longer; when it is much longer than the
parallel, the warmth is the same all round and no side is dry.

### Land against sea

Over 1979–2013, the global mean is 2.69 mm a day, 2.25 over land and
2.89 over the ocean (Adler et al. 2018, Table 1); between 40° N and
40° S it is 2.95, 2.81 and 3.00. Land receives 0.779 of the ocean's rain
globally and 0.937 between 40° N and 40° S (derived). The paper gives no values
per latitude band.

Over land, evaporation is limited by the water the soil can supply, not
only by energy: the Penman form is for "a saturated surface". The Budyko
curves give the long-term evaporation of a catchment from its aridity,
with a shape parameter that "varies with catchment characteristics and
vegetation dynamics" (Moussa & Lhomme 2016), but they are annual and for
catchments, not for bands or seasons. The ocean's scaling of rain minus
evaporation "does not hold over land" (Byrne & O'Gorman 2015).

### What we do not know

- **A law for the global rain** of another planet. No climate model
  with precipitation against surface pressure was found (Chemke, Kaspi &
  Halevy 2016 and Guendelman & Kaspi 2019 vary the atmospheric mass and
  report none).
- **Evaporation in thin air.** On a Mars-like surface the vapour
  pressure at the triple point exceeds the air pressure: the Penman
  form has no value there. Below it, the map caps the Penman share with
  Earth's bulk flux ([The evaporation limit at low
  pressure](#the-evaporation-limit-at-low-pressure)); free convection
  (Ingersoll 1971) is only a lower bound. Not found: a planet's mean
  wind or surface–air temperature difference from its climate, Mars's
  daily or band mean $T_s - T_a$.
- **The latitude of the surface wind reversal** against rotation.
- **The share of the time that moist air flows upslope**, which turns
  a storm's drying ratio into a climate's.
- **The supply limit over land**, in a form for bands and seasons.
- **A law for the ocean's heat transport past the Hadley cell.** The
  gyres' magnitude is a tuned constant in every model read (Rose &
  Marshall 2009's $m^{\ast}$); no zonal law for another planet was found.

## In the app

W3b (#798) runs: the system engine solves the zonal water cycle
described below and the timeline publishes it (PR 1), and `world` lays
it on the cells as the precipitation fields (PR 2). What follows is what
study 44 decided, with what the engine and the map settled. What is
left is in the departures at the end: the energy-flux equator against
Donohoe et al. is issue #854.

### Where it runs

The study changed the design's split. The system engine computes the
evaporation $E$ and $P - E$ per latitude band and season step, next to
the temperature profile and from the same energy transport, and the
timeline publishes them, with the latitude of the Hadley cell's
descending branch $\Phi_w$. It also publishes the available energy
$A$ per band and step, before the global evaporation cap (Siler et al.
2018 Eq. 10): $A$ bounds the potential evaporation $\eta A / L$, which
the surface layers read as the potential evapotranspiration
(W4b, issue 862;
[Plants against drought](surface-layers.md#plants-against-drought)),
`min(η A / L, the bulk limit)`, the `evaporation_limit` of `science`.
$A$ is the calibrated share (`AVAILABLE_SHARE`, 0.578) of the
band's sunlight absorbed at the top of the atmosphere, standing for
$R_s - G + \kappa$ (study 44 § 1), not the net surface radiation.
The energy-flux equator $x_0$,
where the energy flux $F$ changes sign (step 2 below), is not a timeline
value: it
is a node of the cause trace (`planet.surface.zonal.water.flux-equator`),
which holds its annual mean, the latitude $\arcsin$ of the mean of the
twelve monthly $x_0 = \sin\varphi$ (the trace has no list value, so the
monthly $x_0$ is not visible there; a list value would be a contract
change for later). In the Hadley law $p_E$ is 1 atm, Earth's standard
surface pressure: the study takes each ratio against Earth's own value.
Guendelman & Kaspi (2019) give $p_s$ in units of their Earth-like
1 bar (their Table 1 and Fig. 9), 1.3 % lower: that unit sets only
their tested range, so the pressure is clamped in bar, from 0.5 to
30 bar, before it is divided by $p_E$, as the year is clamped in days
(45 to 1440) before it is divided by the Julian year. Study 44's table
clamped $p_s/p_E$ instead: its Mars-like and Venus-like rows, which sit
at the clamp, come out 0.17 % wider here.
`world` only spreads them over the cells with the relief and the coast.
The reason is one code path per value: the water cycle is a partition
of the energy flux the engine's balance already computes, and a second
model of that flux in `world` would be a second code path. The timeline
still publishes no winds and no humidity.

`world` publishes $P$ per cell only. The engine's $E$ and $P - E$ are band
values; a land cell evaporates as its band's sea does while the inland
decay lowers its rain, so a per-cell $P - E$ would be negative inland,
which is not a water budget of the cell.

Where the water cycle does not run, the study says: evaporation is 0
where $e_s \ge p_s$ (the engine publishes no surface liquid there
either); a tidally locked planet has no zonal profile (`Surface.zonal`
is `None`, issue #604) and so no water cycle, nor has a planet whose
profile leaves the energy balance's domain (issue #1145); a body without air has
$p_s = 0$, outside the domain of $\eta$. The engine runs the cycle only
over a water sea, liquid or frozen (an ocean share above 0), under air;
a planet with air but no water sea has no water cycle (`None`),
until #855 (a dry world or another liquid's sea). It is also `None`
when nothing can evaporate, $e_s \ge p_s$ in every band and step.

Below water's triple-point pressure (611.657 Pa, IAPWS R10-06(2009))
the cycle still runs over a frozen sea: no liquid can stand there, and
the cycle stands for sublimation and deposition. Mars has such a cycle:
a GCM fitted to Viking moves "roughly 1.5 10^15 g of water ... backward
and forward between the hemispheres each year" (Richardson & Wilson
2002, p. 7-11), and "Fall streaks in the cloud structure traced the
precipitation of ice crystals toward the ground" (Whiteway et al. 2009,
abstract). Whatever the map counts as rain there sublimates with the
pack, and the map lays no soil and no salt where liquid water cannot stand
([Material](surface-layers.md#material), issue #1011). Cutting the cycle
there instead, as legacy did under 0.01 bar, was measured to cover a
Mars-like at 461 Pa with ice (study 50 § 3.7, #1018).

### What the map does

**The engine, per band and step.**

1. *Evaporation.* With $\bar T = f_L T_L + f_W T_W$ the band's mean
   temperature (NCC81, eq. 56; North, Cahalan & Coakley 1981, source 42):

   $$L E = \eta(\bar T, p_s)\, A, \qquad
   A = A_E\,\frac{Q \hat H\, a}{\langle Q \hat H\, a \rangle_\text{Earth}}$$

   $\eta = 1/(1 + \beta_0)$ is evaluated with the planet's own air: the
   saturation specific humidity $q^*$ at the surface pressure, the heat
   capacity of the dry air from the published gas weights, and the
   saturation curve and latent heat of `science::water`. $A$ follows the
   band's absorbed sunlight at the top of the atmosphere, the energy
   balance's own insolation times its co-albedo, less the divergence of
   the ocean's share of the transport inside the Hadley cell and bounded
   at 0, $A = \max(s \cdot \text{absorbed} - \nabla\!\cdot\!F_O, 0)$ (see
   [The ocean's share of the transport](#the-oceans-share-of-the-transport));
   a band in polar night has no absorbed sunlight and, on Earth, $A = 0$
   and no evaporation. Where water cannot stay liquid at the
   surface ($e_s \ge p_s$, where $q^*$ has no value) there is no
   evaporation. Then the limit at low pressure (#937): $L E$ is at most
   $L\,\rho_a\,V\,[q^*(\bar T + \Delta T) - \mathrm{RH}\,q^*(\bar T)]$,
   with $V$ = 9.14 × 10⁻³ m s⁻¹ and $\Delta T$ = 0.76 K; where
   $q^*(\bar T + \Delta T)$ has no value the limit takes $q^*_s = 1$ (no
   jump), and only where $q^*(\bar T)$ has none does $E$ fall to 0
   ([The evaporation limit at low pressure](#the-evaporation-limit-at-low-pressure)).
   The global rain is then capped at $(1 - a) S_\text{sfc} / L$,
   with the engine's own surface share of the light.
2. *The Hadley share of the flux.* The engine's flux $F$ is split into a
   Hadley part $w F$ and an eddy part $(1 - w) F$, with
   $w(x) = \exp(-(x - x_0)^2 / \sigma_x^2)$ and $x = \sin\varphi$. The
   centre $x_0(t)$ is the energy-flux equator, so that the share follows
   the seasons: the global $\arg\max \bar T$ (study 44 § 4). The Hadley
   branch's gross moist stability is $h_T - h$, with $h_T = 1.06\,h(x_0)$
   and $h = c_p T + L_v\,\mathrm{RH}\,q^*$ the moist static energy at
   80 % relative humidity; since $h$ grows with $T$, it is positive by
   construction. $\bar T = \sum a_n P_n(x)$ is a polynomial in $x$ (the
   step's Legendre modes), so the engine finds its global maximum
   exactly: the warmest of the two poles and of every real root of
   $d\bar T/dx$ in $[-1, 1]$. The roots are found without the band
   edges: the roots of the next derivative split $[-1, 1]$ into pieces
   where the polynomial is monotone, each bisected for its root (to the
   resolution of $x$), from the highest derivative down. $\bar T(x_0)$
   is read from the modes at $x_0$ itself. The engine's own choice,
   where the study is silent: the north wins a tie (a flat $\bar T$:
   the north pole).
   Where $\bar T(x_0)$ is past boiling ($e_s \ge p_s$), $h_T$ is read at
   the boiling point of $p_s$, the limit of $1.06\,h(x_0)$; an edge past
   boiling carries no water and reads no $h$, so every edge that does is
   colder and keeps $h_T - h > 0.06\,h_b$. The engine still checks the
   stability at every edge and publishes no water cycle should it fail,
   which the construction makes unreachable (a debug assertion).

   The latent heat in $h$ is that of vaporisation, $L_v$, over ice as
   over liquid (the usual definition, AMS Glossary of Meteorology,
   "moist static energy"; study 44 does not say which $L$ enters $h$):
   with sublimation's below the triple point, $h$ would drop by
   $(L_s - L_v)\,\mathrm{RH}\,q^*$ going warmer through 273.16 K,
   0.4 % of $h$ at 1 atm but past the 6 % margin of $h_T$ under air
   thinner than about 0.04 bar, where $q^*$ is large. Below the triple
   point $L_v$ is the liquid curve's latent heat read past its end. The
   evaporation keeps the latent heat of the condensate at the surface,
   sublimation's over ice (step 1, as the study takes it from
   `science::water`).
3. *The water flux.* The latent flux and its divergence give
   $E - P$:

   $$F_q = (1 - w)\,F\,\frac{L\,\mathrm{RH}\,dq^*/dT}{dh/dT} -
   w\,F\,\frac{L\,q}{h_T - h}$$

   $$E - P = \frac{1}{2\pi a^2 L}\,\frac{dF_q}{dx}$$

   No diffusion coefficient of its own appears: Siler, Roe & Armour's $D_S$
   cancels in the eddy latent share (0.571 at 288 K), so the water
   cycle only partitions the engine's $F$ (one code path, from the
   engine's $D$). Then $P = E - (E - P)$.
4. *The width.* $\sigma_x = 0.6 \sin\Phi_w$, with $\Phi_w$ capped at 90°
   and
   $$\Phi_w = 30° \left(\tfrac{p_s}{p_E}\right)^{-0.13}
   \left(\tfrac{\varepsilon}{\varepsilon_E}\right)^{0.14}
   \left(\tfrac{\Omega}{\Omega_E}\right)^{-0.44}
   \left(\tfrac{P_\text{orb}}{P_{\text{orb},E}}\right)^{0.13}$$
   Each ratio is against Earth's own value and each input is first
   clamped to Guendelman & Kaspi's tested range: $\Omega/\Omega_E$ from
   1/16 to 1, $p_s$ from 0.5 to 30 bar, $\varepsilon$ from 10° to 90°,
   $P_\text{orb}$ from 1/8 to 4 times 360 days. The exponents are those
   of the descending branch (Eq. 21, $R^2 = 0.93$): it is the cell's
   poleward edge, and its weak tilt exponent keeps a planet's width from
   riding on a parameter that mostly moves the ITCZ.
5. *No negative rain.* Where $E - P$ would exceed $E$, the band's $P$ is
   set to 0 and its $E$ is raised by the same amount. The band's $E - P$
   and the global balance $\langle E \rangle = \langle P \rangle$ hold.

**The map, per cell and step.**

1. *The band's value.* The cell's latitude picks the band's $P$,
   interpolated between bands as study 43's temperature is.
2. *The wind.* Easterlies equatorward of $\Phi_w$, westerlies poleward,
   mixed over one band round $\Phi_w$ (above).
   "Upwind" is east or west along the band.
3. *Inland decay.* The weight is the moisture $m$ of
   [How rain fades inland](#how-rain-fades-inland), with $L$ = 2000 km, on the
   land and on the sea (`climate::recharge`). It is solved by finite volumes on
   a grid of its own, of 16 cells per $L$ (or the map's, when coarser), from the
   share of sea of each cell, and read linearly. It is multiplied by the loss
   of rain on and beside a sea colder than its latitude, which fades around the
   Hadley cell's edge
   ([ocean currents](ocean-currents.md#the-rain-and-the-air-of-the-coast)),
   and on the continents by the wave's $e^{s w}$, which fades in the same
   way round the edge and round half of it ([The dry west of the continents](#the-dry-west-of-the-continents),
   `science::energy_balance::land_wave`). The wave's factor is divided by
   its mean over the continents within 5° of each parallel, before the fades
   and the relief: but for those two, it moves rain along the parallel and
   takes none from the sea.
4. *Relief.* A weight on every cell, with no windward or lee test:

   $$W = (1 + g\, h_w)\,\exp\!\left(-\frac{h_r}{k\,H_m(T_c)}\right)$$

   $$g = 0.56\ \text{km}^{-1}, \qquad k = 0.574$$

   $h_w$ is the cell's height above the lowest cell within 40 km of it
   (the local base, `BASE_RADIUS`, whatever the wind's direction), and
   $h_r$ the height of the highest cell upwind within 600 km above the
   cell, over the land only: the walk upwind stops at the first sea
   sample, and a sea cell has none ("How a shadow fades downwind").
   The window and the disc include the cell itself, so both are at
   least 0. $H_m(T_c)$ is the saturation scale height
   $1 / ((\alpha - 1/T)\,\Gamma_m)$ at the crest's temperature $T_c$: the
   band's sea row at the step, the air saturated there at the surface
   pressure, followed up the saturated adiabat $\Gamma_m$ from the datum
   to the crest (the engine's `radiation::column`, one code path). The
   crest is the one that casts the shadow, the top of the land run,
   $h + h_r$: a crest across the sea does not count. The
   reach $k\,H_m$ is tabulated every 100 m of height and interpolated
   between those levels and between band centres; a sea row at or above
   the boiling point at the surface pressure has no saturated column
   and casts no shadow. The band rain is clamped at 0 before the
   weights (the poleward extrapolation can go negative). Where a band's
   weights all vanish, the weights fall back in this order: first the
   weight of step 3 is dropped, then the band rain, then the relief, down
   to the cell's area alone, so the band still keeps the engine's rain.
   $\alpha = L / (R_v T^2)$, with $L$ the latent heat over the
   condensate stable at $T$, sublimation's below the triple point
   (`science::energy_balance::orography`). At 1 atm and the surface, on
   Earth's air (the CIPM-2007 air, #1229), the engine's $\Gamma_m$ is
   5.918 (on the ice curve), 5.656, 5.309, 4.771 and 3.739 K km⁻¹ at
   273, 280, 283, 288 and 300 K, and its $H_m$ 2.145, 2.714, 2.964,
   3.435 and 4.823 km, against the study's 2.15, 2.70, 2.94, 3.40 and
   4.71 km with its own $\Gamma_m$ (see "What the engine settled"). $k$
   is refit on the engine's $H_m$: 0.574, against the study's 0.578.
5. *Renormalisation.* The weights of step 3 and of the relief are
   applied over all the band's cells, sea included, and the cells'
   precipitation is renormalised so that the band keeps the engine's
   $P$. Neither weight adds or removes water; they only move it.
   The scale is continuous in $x$, so the rain does not step at the
   band edges. At each step the bands split into runs: maximal runs of
   consecutive bands that have rain ($P_b > 0$) and their full weight
   (no fallback above). On a run the scale is linear between the band
   centres $m_b$, held constant at the outermost node beyond the run's
   outermost centres (towards its edge bands' outer edges, the poles
   included: no extrapolation, so non-negative nodes give a
   non-negative scale), with node values $c_b$ chosen so that every
   band of the run keeps its rain exactly,

   $$\sum_{k \in b} a_k\, q_k\, s(x_k) = P_b\, A_b \quad \text{for each } b,$$

   with $q_k$ the cell's weight (band rain, step 3 and relief) and
   $a_k$ its area. A cell reads the centres of its own band and of the
   neighbour beyond its nearer edge, so each run's equations form a
   tridiagonal system, solved exactly (Thomas algorithm; each row is
   diagonally dominant, since a cell puts at least half its weight on
   its own centre). One factor per band, $c_b = P_b A_b / \sum a_k q_k$,
   would keep the bands too, but a sea cell's weight is continuous in
   $x$, so its rain would step at every edge (37 mm/yr on average
   across an edge against 0.4 mm/yr elsewhere, in the measurement
   below). A band outside the runs keeps one factor of its own. When
   a run's solve meets a zero or non-finite pivot, or gives a negative
   or non-finite node (a nearly dry band between wet ones would need
   one to keep its little rain), only that band is peeled off: it keeps
   one factor of its own, as a dry band does, and the sub-runs on each
   side are solved again with the same end rule, until every node is
   valid (each failing pass peels a band of 36, so at most 37 passes:
   36 peels and a final one). A one-off measurement on seed 15, body c,
   at commit 2dec7a99 (no script in the repository): the engine's polar
   night dries bands 0-1 or 34-35 at eight of the twelve steps, which
   split them off, and one band is peeled over the twelve steps (band
   33 at step 10, $6 \times 10^{-9}$ kg m⁻² s⁻¹ beside the dry ones),
   read from a temporary trace of the runs. An analysis of the stored
   annual mean field (the mean of the sea cells in 40 rows of $x$ per
   band) gives steps of 1.2 mm/yr on average at the edges against
   1.0 mm/yr elsewhere (the scale's slope inside the bands), against
   37.0 and 0.4 with one factor per band (the same analysis on the
   branch before this scale).

The lee factor borrows the shape of Smith's drying ratio but is not his
law: $k$ turns the vapour left after the crossing into a ratio of lee
rain to windward rain. With $k = 0.574$ the factor would read as a
drying ratio of 0.87, against the measured 0.43 to 0.50 on large ranges.
A plateau behind a range 3.5 km higher gets
$\exp(-3.5/1.2) \approx 0.05$; with nothing higher upwind, a plateau's
weight is uniform. An earlier version split the cells into windward and
lee by the local slope; on noisy 15 km relief the slope's sign flips from
cell to cell and a plateau became a checkerboard, so it was dropped for
this continuous weight.

**Why the windward rise starts from a local base** (Wiki study 44,
§ 11; issue #869 records the decision). A rise
measured from the lowest cell within 600 km upwind counted a high
plateau as one long slope, and gave every one of its cells the windward
gain: on the first generated Earth-like planet the land's mean gain was
1.52 and its mean rise 922 m, and its land came out wetter than its sea
at the same latitude. The sources that measure the enhancement tie it to
local relief or slope, not to the height above the sea:

- PRISM fits the precipitation-elevation slope locally, from an
  "effective terrain height" above a base, the lowest height within
  about 40 km, and switches the slope off where the terrain does not
  rise above it (Daly et al. 2002, Daly 2002's white paper, Daly et al.
  2008).
- On the eastern Andes the rainfall peak's elevation "is controlled by
  base-level conditions (or minimum elevation)" (Bookhagen & Strecker
  2008); on the Himalaya the rain tracks the relief within a few
  kilometres, not the height (Bookhagen & Burbank 2006).
- The upslope and linear models put the rain on the slope, $U\,\partial
  h/\partial x$, with less vapour higher up (Roe 2005; Smith & Barstad
  2004; Anders et al. 2006).
- High plateaus are dry, not wet: the Tibetan Plateau gets about 20 mm
  in the northwest to about 1900 mm in the southeast, the Altiplano 100
  to 400 mm (Ding et al. 2021; Garreaud et al. 2010), and the Ethiopian
  highlands' rain is "almost independent from elevation" (Nyssen et al.
  2005). PRISM's own gradient over the central plains is 7 % per
  kilometre (Daly et al. 2008).

This answers Houze's warning: a weight proportional to the height above
the sea is wrong on high terrain, and a weight proportional to the rise
above the local base is 0 on the interior of a plateau wider than 40 km,
where only its slopes rise. Sauter's gradient is kept: his slopes start
at the sea, where a local base and the sea base are the same. Whether
they lie within 40 km of the sea in his domain was not measured. The
lee's shadow and its crest keep the 600 km upwind window, because the
lee is what the air has crossed, not what surrounds the cell; both stop
at the sea, which recharges the air, so the reach is read at the top of
the land run. PRISM's gating
(a threshold of 75 m and 250 m on the effective height, after which the
slope applies) was not taken: the thresholds are its own empirical
choices for a 2.5 arc-minute grid, and the base alone already removes
the plateau's gain.

**Checks, not fits.** The tier-3 census (`the_precipitation_census`,
heavy) generates the 15 km worlds of the reference planets that have a
water cycle and asserts, per band and step, that the area mean of the
cells is the engine's $P$, and that every value is finite and not
negative. It prints the land and sea means of each band, the clamped
count, and four land-to-sea ratios. It asserts the ratio **at equal
latitude** below 1, globally and between 40° S and 40° N (criterion B
of the user), with Earth's as the reference: 0.783 and 0.916.

The raw ratio mixes the model with the geography, so it is printed
beside Adler et al.'s (0.779 globally, 0.937 between 40° N and 40° S)
but not asserted: a planet whose land lies in the wet latitudes fails
for that reason alone. The first generated planet's raw land-to-ocean
ratio was 1.165 globally with the windward rise from the lowest cell
upwind, with nothing but the band rain (no weight) giving 1.186. The
equal-latitude ratio is, per band with both land and sea, the land mean
over the sea mean, weighted by the band's land area (the planet's way
of sampling the ocean at the land's latitudes). Earth's values were
derived for Wiki study 44, § 11 (issue #869) from GPCP v2.3 (monthly long-term mean
1991–2020, 2.5°) and the land share of each cell from the NOAA OISST
0.25° land mask: per 2.5° row, the ocean row mean weighted by the row's
land area, rows without ocean excluded. Earth's equal-latitude ratio is
0.783 over the globe, 0.803 between 60° S and 60° N, 0.916 between 40° S
and 40° N and 1.038 between 30° S and 30° N (the plain ratios: 0.745,
0.893 and 0.989). No published per-band table was found (Adler et al.
2012 give only 25° S to 25° N: 3.28 over land, 3.13 over ocean, a ratio
of 1.048). The ratio of a band ranges on Earth from 0.47 to 1.57, so no
source sets a tolerance; what the criterion keeps is the sign: Earth's
land is drier than its ocean beyond about 30°, and wetter in the deep
tropics, where the census does not ask for it.

With the windward rise from the local base and the shadow reset at the
sea ("How a shadow fades downwind") the census gives, for the first
Earth-like planet (MGS 20230 b, the only reference with a water cycle),
at system engine 133 and world engine 66:

| Ratio | Planet | Reference |
| --- | --- | --- |
| Equal latitude, global | 0.771 | Earth 0.783 |
| Equal latitude, 40° S–40° N | 0.788 | Earth 0.916 |
| Raw, global | 0.847 | Adler 0.779 |
| Raw, 40° S–40° N | 0.826 | Adler 0.937 |

At equal latitude the land gets about Earth's share of its sea's rain, less
between 40° S and 40° N. This ratio was not used to fit the 2000 km.

Both asserted ratios are under 1; the raw ones are too. For scale, the
first 2000 km of a wide land keep 0.63 of the coast's weight on average.
Wider continents get less from the decay alone; the relief wets the
windward slopes again and dries the lee further. Nothing was tuned to
pass.

### The Earth check

The structure of the zonal pattern, on Earth's annual observed
temperature profile as $\bar T$, the engine's $D_E = 0.494$, 1 atm, 80 %
relative humidity, $\sigma_x = 0.3$, $x_0 = 0$, $h_T = 1.06\,h(0)$ and
$A_E = 122.1$ W m⁻², with 36 bands (derived, mm a day):

| Latitude | $E$ | $E - P$ | $P$ |
| --- | --- | --- | --- |
| 1.6° | 4.13 | −2.01 | 6.14 |
| 8.0° | 4.06 | −0.12 | 4.18 |
| 17.8° | 3.78 | 1.81 | 1.97 |
| 21.2° | 3.63 | 1.64 | 1.98 |
| 28.2° | 3.25 | 0.87 | 2.38 |
| 39.7° | 2.48 | −0.22 | 2.71 |
| 48.6° | 1.84 | −0.79 | 2.63 |
| 66.4° | 0.63 | −1.16 | 1.80 |
| 76.5° | 0.38 | −0.85 | 1.22 |

It has Earth's structure: a wet equator, a dry subtropical band where
$E > P$, a wet storm track. $E - P$ changes sign near 9.6° and 37.7°
(band edges); the subtropical minimum of $P$ is near 18–21°, the
storm-track maximum near 40°. No band has $P < 0$ before the clamp (the
smallest $P$ is 1.22 mm a day, at 76.5°), so the clamp does not act.
The global means of $E$ and $P$ are 80.00 W m⁻² and $E - P$ integrates
to zero (the study's figures; the engine gives 80.015 W m⁻² on these
inputs, see "What the engine settled"). $F$ peaks at 3.97 PW at 42.3°.
At 15° N the latent flux is
−0.58 PW (eddies +0.70, the Hadley branch −1.28, equatorward); at 45° N
it is +1.93 PW, all eddies. The gross moist stability stays at or above
20.8 kJ kg⁻¹. No observed zonal profile of $P$ was read, so this is a
check of structure, not of values.

Other checks (derived):

- $\eta(288\ \text{K}, 1000\ \text{hPa}) = 0.626$ against Siler, Roe, Armour & Feldl's
  "$\eta \approx 0.63$ at $T_a = 288$ K"; 0.623 at 1013.25 hPa.
- $\eta$ falls with pressure at a fixed temperature: at 288 K it is
  0.771 at 0.5 bar, 0.623 at 1.013 bar, 0.455 at 2 bar and 0.143 at
  10 bar.
- Its slope at a fixed $A$ is 2.9 % per kelvin at 280 K, 2.1 % at 288 K
  and 1.2 % at 300 K, inside the 1.4 to 3.4 % per kelvin of climate
  models near Earth (O'Gorman et al. 2012) at 280 and 288 K; not fitted
  on.
- The cap does not bind on Earth as long as the engine's surface share of
  the light is at least 80 / 340.25 = 0.235.
- The Hadley width, for $\sigma_x$: Earth 0.300; Mars-like 0.357 with
  $\Phi_w$ = 36.5°; Venus-like 0.488, 54.4°; Earth at a quarter of its
  rotation 0.493, 55.2°; at a sixteenth, $\Phi_w$ = 101.6° capped at
  90°, 0.600; Earth at twice its rotation 0.300 (clamped); Earth at
  10 bar 0.227, 22.3°. The Mars-like and Venus-like inputs are round,
  illustrative values (0.006 bar, 1.03 d rotation, 25° tilt, 687 d year;
  92 bar, 243 d, 3°, 225 d), not data of the engine.

### What the engine settled

- **The moist lapse rate is the engine's.** The column's saturated
  adiabat $\Gamma_m$ (`science::radiation::column`, with the moist mean
  molar mass the column uses for its level heights) is 5.918, 5.656, 5.309,
  4.771 and 3.739 K km⁻¹ at 273, 280, 283, 288 and 300 K, at 1 atm on
  Earth's CIPM-2007 air (5.889, 5.629, 5.285, 4.750 and 3.724 on
  legacy's air without argon, before #1229; the 273 K value on the ice
  curve, below the triple point). It
  replaces the study's 5.92, 5.69, 5.35, 4.82 and 3.83, which came from a
  script that is lost and cannot be reproduced. The AMS Glossary's closed
  form, $\Gamma_m = g\,(1 + L r_s / (R_d T)) / (c_{pd} + L^2 r_s
  \varepsilon / (R_d T^2))$ with the engine's own $L$, $e_s$ and dry
  $c_p$, gives 4.806 K km⁻¹ at 288 K, near the engine (the test prints the
  three side by side; no source gives a tolerance, so none is
  asserted). The gap with the study
  grows with temperature (0.002 K km⁻¹ at 273 K, 0.09 at 300 K): a vapour
  term; the CIPM air's argon closed 0.015 to 0.03 of it.
- **The scale heights follow from the study's formula.** $H_m = 1/((\alpha
  - 1/T)\,\Gamma_m)$ with $\alpha = L/(R_v T^2)$ and $L$ the latent heat
  of the condensate (sublimation's at 273 K, on the ice curve as the
  study's $\Gamma_m$ there) gives back the study's 2.15, 2.70, 2.94, 3.40
  and 4.71 km from its own $\Gamma_m$ within 0.006 km, its rounding (the
  test asserts 0.01 km). PR 1 found the 273 K value "about 2.45 km" and
  concluded that the study's $H_m$ did not follow from its formula: that
  computation took $L_v$ at 273 K, and was wrong. The engine's $H_m$
  (2.145, 2.714, 2.964, 3.435 and 4.823 km at 273, 280, 283, 288 and
  300 K, at 1 atm) and $k$ (0.574 against the study's 0.578) move only
  through the engine's $\Gamma_m$. The page keeps the study's values
  beside the engine's.
- **$A_E$ is refit in the model that runs.** `AVAILABLE_SHARE` is 0.5015
  in the engine (the share of the absorbed sunlight that is available at
  the surface, fitted with the ocean's share of the transport; see
  [Calibrations](#calibrations)), against the study's 0.510, which
  gives 81.6 W m⁻² in the model without the ocean's share or the limit,
  and not 80. In the engine `AVAILABLE_SHARE` is 0.578, fitted with the
  ocean's share and the evaporation limit (see
  [Calibrations](#calibrations)). The engine's 80 W m⁻² is asserted.
- **The Earth check, in the engine.** The study's script is lost. The
  engine reproduces the structure (the signs, the minima, no clamp) and,
  with $E$ converted at $L$(288 K) as the study did, the rows of the table
  above within 0.017 mm a day, except $E - P$ and $P$ at 66.4°
  (−1.220 and 1.844 against −1.16 and 1.80) and $P$ at 76.5° (1.242
  against 1.22). Those two bands are below the triple point: with
  sublimation's latent heat in $h$ instead of $L_v$ they come within
  0.014 of the table, like the other rows (the largest gap, $P$ at
  66.4°: 1.786 against 1.80), so the study's lost
  script likely took it (measured on legacy's air); the engine keeps
  $L_v$ so that $h$ grows with $T$ (step 2). On these inputs ($A_E$ =
  122.1 W m⁻²) its global latent heat is 80.015 W m⁻², the study's own
  on its air with argon: legacy's air without argon gave 79.945, its
  $\eta$ 0.2 % lower, until the CIPM air of #1229. The engine's 80 W m⁻² is asserted
  on Earth's seasonal profile, with `AVAILABLE_SHARE`. The engine keeps
  $E$ as a mass flux at the local latent heat: over ice, sublimation's,
  2.837 / 2.469 = 1.149 times $L$(288 K) at those bands' 266 and 260 K,
  so $E$ is 13 % lower from that alone; at 66.4° and 76.5° it is 14 % and
  15 % below the table, the rest being the rows' own gap (0.623 against
  0.63 and 0.373 against 0.38 mm a day at $L$(288 K)). $\eta$ at 2 and
  10 bar differs from the study's by 0.0005
  through the study's air convention ($M$ = 28.97, $c_p$ = 1004), so
  those rows are printed, not asserted. On the reference Earth-like
  system the engine gives $\eta$ 0.719, $A$ 109.35 W m⁻² and 78.59 W m⁻²
  of evaporation (2.81 mm a day), a surface share of the light of 0.4966
  (the cap does not bind), $\Phi_w$ = 29.70° (the rotation clamp) and an
  annual $x_0$ of 0.07°. These figures are those of engine 12, from
  before #937 and #943 (not re-measured: the page has no way to keep
  them current), with #851's
  per-level sunlight (0.718, 109.29 W m⁻², 78.52 W m⁻² and 0.4962 before
  it); #852 will move them again, through the Bond albedo and the air's
  absorbed share of the light.

### The ocean's share of the transport

Decided on 2026-12-04 (issue #943,
[Wiki study 53](https://github.com/cyboooooorg/map-generator/wiki/53-ocean-heat-transport)),
in the engine since engine 19. The figures below are the engine's own
tests' (`available_share_gives_earth_80`,
`the_equatorial_evaporation_minimum`) on the Earth profile of
`available_share_gives_earth_80`.

**Why.** The engine's $F$ is the whole transport, air and sea: $D_E$
is fitted to Earth's observed temperatures, which both media shape
(Earth's annual $F$ is 3.50 PW at 30° and peaks at 3.85 PW near 42°,
against an observed 5.5 PW at 35°). The available energy $A$ follows
the absorbed sunlight, so it peaks at the equator, and so does $E$:
114.7 W m⁻² at 1.6° against 105.7 at 17.8°. The ocean's latent heat
in ICOADS (the column of the evaporation limit's study, Wiki study 51)
has a minimum there instead: 117.5 against 152.3 W m⁻², a ratio of
0.77. The minimum comes from the wind (5.89 against 7.61 m s⁻¹, 0.77),
not from the humidity deficit (5.74 against 5.68 g kg⁻¹; ICOADS
Release 3, 2005–2014, this study's own computation). The engine has no
wind, but the heat the ocean exports from the equator is energy the
surface there does not spend on evaporation.

**The law.** At a band edge of latitude $\varphi$, with $y =
|\varphi|/\Phi_w$ and $\Phi_w$ the engine's Hadley edge, the ocean's
northward transport is

$$
F_O = \left(1 - f_A(y)\right) F \quad (y < 1), \qquad F_O = 0 \quad
(y \ge 1)
$$

with $f_A$ Held's Eq. 12 and $F$ the annual mean of the edge flux.
$\gamma$ comes from the engine: Held's $c_p\,\Gamma_d/\Gamma_m$ is
$c_p + L\,dq_s/dT$ at saturation (his Eq. 3), so the engine takes
$dh/dT = c_p + L_v\,\mathrm{RH}\,dq^*/dT$ (`Saturation::energy_slope`, at the
annual mean edge temperature, with the 80 % of $h$) over $\beta$ times
`SEAWATER_HEAT_CAPACITY`. On Earth $\gamma$ is 1.33 at the equator,
1.21 at 16° and 1.10 at 23° (Held's estimate: about 1). $\beta$ is the
share of the band edge's surface that is open sea: the ocean share
where the edge is free of ice, 0 inside the profile's ice line (Rose &
Marshall's rule; the line, not the sheets, since #1018) or where the
planet has no sea.

**Where it enters.** Only the available energy changes: per band and
step, $A = s \cdot \text{absorbed} - \nabla\cdot F_O$, the divergence
taken over the band in $x$ like the water flux's, bounded below at 0
(user's decision, 2026-12-04; no source covers it): where the ocean
would bring more heat than the band's share of the sunlight, the band
evaporates nothing from energy and the existing clamp keeps $P \ge 0$.
It never binds on Earth. $P - E$ does not change, a departure from
Held: in his model the two cells share one mass flux, $V = F/(S_A +
\beta S_O)$, so the air's moisture transport falls with its share
$f_A$; in the engine that dries the ITCZ ($P - E$ at 2° from +0.54 to
−1.67 mm a day), the wrong sign. The engine keeps its $P - E$ because
its total $F$ is low (3.50 PW at 30° against 5.5 PW observed at 35°)
and its $P - E$ is what study 44 calibrated. The band temperatures do
not change either: they already come from the fitted total $F$.

**On Earth** ($\Phi_w$ = 30°, sea 0.7, the ice edge at $x_s$ = 0.893,
so no ice inside the cell; derived):

| Edge | $F$ (PW) | Ocean's share | $F_O$ (PW) |
| --- | --- | --- | --- |
| 3.2° | 0.47 | 0.960 | 0.45 |
| 6.4° | 0.94 | 0.863 | 0.81 |
| 9.6° | 1.39 | 0.739 | 1.03 |
| 12.8° | 1.83 | 0.607 | 1.11 |
| 16.1° | 2.23 | 0.478 | 1.07 |
| 19.5° | 2.61 | 0.356 | 0.93 |
| 22.9° | 2.95 | 0.238 | 0.70 |
| 26.4° | 3.25 | 0.121 | 0.39 |
| 30.0° | 3.50 | 0 | 0 |

The ocean dominates up to about 15.5°, against Trenberth & Caron's
17° N. $F_O$ peaks at 1.11 PW at 12.8°; the observed world ocean
carries 1.5 to 2.0 PW at 24° N, where the engine gives 0.70 to 0.39:
the engine's total is low too, and its ocean has no gyre (below). At
35° the engine's ocean carries nothing, the observed one 22 % of the
total in the north.

The evaporation's zonal shape (annual band means over their mean
across 44° S–59° N, at the refit share; the bands ICOADS reports in
every month):

| Band | No ocean | With $F_O$ | ICOADS |
| --- | --- | --- | --- |
| 1.6° | 1.25 | 0.98 | 1.00 |
| 8.0° | 1.23 | 1.11 | 1.14 |
| 14.5° | 1.18 | 1.21 | 1.26 |
| 17.8° | 1.15 | 1.23 | 1.29 |
| 21.2° | 1.11 | 1.24 | 1.26 |
| 24.6° | 1.06 | 1.23 | 1.19 |
| 28.2° | 1.01 | 1.22 | 1.11 |
| 31.9° | 0.94 | 0.94 | 1.05 |
| 44.0° | 0.70 | 0.70 | 0.54 |
| 59.4° | 0.42 | 0.42 | 0.41 |

The RMS deviation over those bands falls from 0.129 to 0.079, and the
equatorial minimum appears: $E$ at 1.6° over $E$ at 17.8° goes from
1.09 to 0.80 (ICOADS 0.77). The ocean's heat converges poleward of
12.8°, most strongly near the Hadley edge, which lifts the 24.6° and
28.2° bands past ICOADS. With the
evaporation limit of issue #937 (in the engine since engine 22) the RMS goes
from 0.160 to 0.103 and the ratio to 0.88.

**What it does not do.**

- **No gyres or deep overturning.** Nothing past the Hadley edge,
  where the observed ocean still carries 22 % of the total at 35° N.
- **An annual mean.** $F_O$ is the same in every step, as Held's
  argument is.
- **$\gamma$ takes $dh/dT$ at RH 0.8** (the engine's $h$), where Held's
  Eq. 3 is at saturation.
- **$\beta$ is an area share.** Held's $\beta$ is the share of the
  surface stress the ocean feels (70 % in his GCM, close to Earth's sea
  share of 0.7); the engine has no surface stress. At the equator's
  edge $y = 0$, so $f_A = 0$ whatever $\beta$: any open sea, however
  small, takes the whole annual $\bar F$ there, and the next edge
  little of it. On a planet with a few per cent of sea and an annual
  flux across the equator (an eccentric orbit), the two equatorial
  bands get a large divergence, and $A$ there is bounded at 0 or
  raised. That is Held's form, not a defect of the code.
- **Held's own caveat:** a framework rather than a theory (p. 947).
- **The ocean's heat is not fed back** into the sea's column or its
  temperatures: only $A$ moves.
- **$P - E$ keeps the whole $F$** where Held's shared mass flux would
  scale the air's moisture transport by $f_A$ (above).
- **$A$ is bounded at 0** where the divergence exceeds $s$ times the
  absorbed sunlight (user's decision, no source). Not on Earth (no
  band-step does).

**Not taken.** Held's share applied to the Hadley part $w F$ alone
(he works in the tropics, where the eddies carry little): a weaker
ocean, RMS 0.093 (0.083 for the annual Held share on the flux's
$w F$). The sensitivity runs of $\beta$ (study 53 § 4): $\beta$ = 0.3
gives an Earth RMS of 0.069, $\beta$ = 0.1 gives 0.092, and a $\beta$
recomputed at every step 0.081. The user decided that $\beta$ is the
open-sea (area) share (2026-12-04): a better Earth RMS at $\beta$ = 0.3
is no reason to take a value with no source. Merlis et al.'s ocean flux
divergence (2013, Part II, Eq. 2, with $Q_0$ = 50 W m⁻² and
$\varphi_0$ = 16°, p. 756–757), which "is inspired by reanalysis
estimates": Earth's, prescribed, so not a law for another planet; kept as
a check (RMS 0.080, ratio 0.64). Rose & Marshall's gyre law: its
$m^{\ast}$ is tuned on Earth.

### Calibrations

Every value below is a calibration or a model assumption; the other
numbers of the page are sourced, derived or definitions.

- **$A_E$ = 122.1 W m⁻².** Fitted so that Earth's global mean is
  80 W m⁻² (Trenberth et al. 2009), with $A$ following each band's
  absorbed sunlight. It folds Siler, Roe, Armour & Feldl's $R_s - G + \kappa$ into
  one value, as their 197 W m⁻² does. The three ways of fitting it, on Earth's
  annual profile: one global $\eta(288\ \text{K}, 1\ \text{atm})$ gives
  128.4, a uniform $A$ with $\eta$ per band gives 130.4, and $A$ per band
  in proportion to the annual absorbed sunlight (239.6 W m⁻² globally)
  gives 122.1, the one taken. The engine refits it in the model that
  runs: before the ocean's share it was 0.500 (fitted 0.499946, kept to
  three decimals like the study's 0.510; 80.009 W m⁻²), against the
  study's 0.510 (81.6 W m⁻² in that model). With the ocean's share of
  study 53 (issue #943) the same fit gives 0.501507: neither 0.501 nor
  0.502 is within the test's 0.05 W m⁻² (79.919 and 80.079), so it is
  kept to four decimals, 0.5015 (79.999 W m⁻²), the engine's
  `AVAILABLE_SHARE` in engine 19. With the evaporation limit of
  issue #937 as well (study 51 § 6.2), the fit gives 0.578693, kept to
  three decimals, 0.579 (80.024 W m⁻², the limit binding in 204 of
  the 432 band-steps). On the CIPM-2007 air of #1229 (Wiki study 77),
  0.579 gives 80.061 W m⁻², out of the 0.05; the fit gives 0.578222,
  kept to three decimals, **0.578** (79.983 W m⁻², binding in 204). The
  share now
  also absorbs the deficit the band-step's averaging loses (3.48 g/kg
  against ICOADS's 3.86). It keeps Earth's ratio of surface
  available energy to absorbed sunlight for every planet. *Searched and
  not found:* a law
  $P(T_s, S, p_s)$, in three passes; whether $R_s$ and $\kappa$ scale
  with the surface pressure is "not in any source read".
- **$\sigma_x = 0.3$ and its 30° anchor; $h_T = 1.06\,h$.** Chosen or
  fitted on Earth by Siler, Roe & Armour, and kept as such; the width
  law's own prefactor is Earth's 30°. *Searched and not found:* an
  absolute latitude in Guendelman & Kaspi (2019), and a seasonal form of
  the Hadley share in any source. The relative humidity of 80 % is a
  model assumption of the sources, not a fit.
- **The windward gradient $g$ = 0.56 km⁻¹.** Sauter's 0.056 % per metre,
  a gradient relative to the precipitation at the base. A calibration
  only in that it is applied off the region where it was measured
  (Patagonia), to every planet and temperature. At 2.5 km the linear
  form gives 2.40 where Daly et al.'s rates compounded would give 2.80
  to 4.08.
- **The lee factor $k$ = 0.574.** Fitted on the Olympics' rain shadow,
  the only measured equality, as study 43 fits its coastal reach, with
  the engine's $H_m$ (the study's 0.578 was fitted on its own $H_m$).
  *Searched and not found:* a sourced law for the lee's rain and any
  source for the duty factor of upslope flow.
- **The 40 km radius of the local base.** `BASE_RADIUS`, from Daly et
  al. 2002's effective terrain, which takes the lowest height "within
  about 40 km". PRISM calls its radii "subjectively chosen" and warns
  they "might not be transferable": Daly et al. 2002 use 40 km on a grid
  of 2.5 arc-minutes (about 4 km), Daly et al. 2008 use 22, 11 and 15 km
  on an 800 m grid, so the radius depends on the grid, and the 15 km
  cell of the census is neither. The 40 km (about 2.7 cells) is the one
  that matches the coarser grid; the 2008 radii are about one cell here,
  too close to the grid scale. *Searched and not found:* a radius that does not
  depend on the resolution, a threshold at which a range counts as a
  barrier (PRISM's 75 m and 250 m are empirical by its own statement),
  and the distance from coast to crest in Sauter's domain.
- **The length of the recharge, 2000 km** (#1649). Fitted on CRU CL 2.0's
  yearly rain from 0 to 60° of latitude, on 60 km cells, with a free factor
  per band of 5° ("How rain fades inland"): 2000 and 2250 km explain it best
  (0.31), 1500 and 3000 km a little less (0.28 and 0.29). The arid land
  of Earth's relief decided between the two: 18.6 % with 2000 km and 16.7
  with 2250, against 30.8 % with the measured climate. The land that drains to
  closed basins does not tell them apart (23.3 and 19.6 %, against 21.5), and
  the land's mean rain over the sea's would ask for more (0.58 and 0.61,
  against 0.75 in GPCP v2.3). With one continent left out of
  the fit, the prediction is much better than that of the nearest sea on South
  America and on Africa with Arabia, the same on Australia, a little worse on
  North America and Eurasia. Chéry et al.'s own dispersions, $10^3$ to
  $10^5$ m² s⁻¹, give 16 to 161 km: the length stands here for the winds that
  carry the vapour and for the water the land gives back. Before, the weight
  was $e^{-d/L}$ from the nearest sea, over 1500 km (#1582, Wiki study 116), and
  over 600 km, the mean of Makarieva & Gorshkov's transects, before that. At
  15 km the closed basins take 25.3 % (median of three climates; 26.1 %
  before), against 23.7 % with the
  measured rain. *Searched and not found:* a measured length of the
  recharge of the air over the sea, and a published fall of the rain with the
  distance to the sea over the world's land (Hergarten & Robl choose 500 km, "a
  formal fit would not be very useful"; van der Ent & Savenije measure
  recycling, not a decay).
- **The wave's damping, 3.5 days, and its gain, $s$ = 3** (#1645). Fitted
  on CRU CL 2.0's yearly rain from 15 to 35° of latitude, on 60 km cells,
  with a free factor per band of 5°: the rule, with its fades, takes the
  share of the rain's variance explained inside the bands from 0.06 to 0.29.
  With $s$ = 3, 3 to 4 days fit best (0.28 to 0.29; 0.25 for 2 days, 0.24
  for 7), inside the published range ("approximately two days" in Gill 1980,
  "from O(1) to O(10) days" for the atmosphere, both in Shamir et al. 2023);
  $s$ = 3.5 fits as well. Sent eastward instead, the wave explains −0.25.
  With $s$ fitted on the other continents, the prediction is better on South
  America, Australia and Eurasia, the same on Africa with Arabia, and worse
  on North America. *Searched and not found:* a
  published law or value of $s$, a measured damping time. These figures, and
  those of the next two items, date from the rain that faded from the nearest
  sea (Wiki study 123, § 8). Checked again with the recharge (Wiki study 130),
  the wave takes the share explained from 15 to 35° from 0.12 to 0.35, and
  changes nothing under 15° (0.27); $s$ = 4 explains hardly more than 3
  (0.309 against 0.307 from 0 to 60°), so 3 is kept. The damping, the width and
  the stops were not fitted again.
- **The wave stops round the Hadley edge and round half of it**, 30 and 15°
  on Earth, by the fade of the cold seas' rule. From 35 to 60° the fit is no
  better with it. Under 15° it is worse: −0.32 of the variance explained
  without the stop and −0.25 with it, against −0.22 without the wave. That
  both limits follow the edge on other planets is an assumption.
- **The wave's width, 5° of latitude on each side** (#1645). Gill's scale is
  "about 10° of latitude" (1980, p. 449); the measured rain hardly tells
  half-widths of 0 to 10° apart (0.26 to 0.28). Without it, a straight coast
  that runs east to west draws a line in the rain of the next continent.
- **The 600 km window of the upwind search.** The decay's old length,
  which study 44 reused as the radius of the search for the crest, a use
  no source makes. It was kept when the decay was refitted: the window is
  about the crest the air crossed, not about how the rain fades. It
  bounds the shadow's run over land only, since the sea stops it.
  Hergarten & Robl's transport length $L_l$, 119 to 1191 km at 50 m s⁻¹
  (p. 2068), brackets it.

The fit of $k$, and what it was checked against (derived; the crests of
the Olympics and the southern Andes are measured, the Southern Alps' 2.5
km is illustrative, as are the base temperatures and the lowlands at
sea level):

| Range | Observed lee/windward | Crest | Base $T$ | $T_c$ | $H_m(T_c)$ | Windward weight | Model | Holds |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Olympics | 0.133 | 2.43 km | 283 K | 269.2 K | 2.10 km | 1 | 0.133 | by the fit |
| Southern Alps | < 0.091 | 2.5 km | 283 K | 268.8 K | 2.07 km | 2.40 | 0.051 | yes |
| Southern Andes | < 0.050 | 2.0 km | 280 K | 268.2 K | 1.99 km | 1 | 0.174 | **no** |

The Southern Alps' windward maximum is taken at the crest, where the
model's weight peaks ($h_w$ = 2.5 km, $h_r$ = 0, so $1 + g h_w$ = 2.40);
the lowlands have $h_w$ = 0 and the lee lowlands $h_r$ equal to the
crest. The model's ratio is the lee factor over the windward weight:
$0.051 = \exp(-2.5 / (0.574 \cdot 2.07)) / 2.40$. The observed maximum
lies "approximately 20 km upwind of the divide".

The table is the engine's: $T_c$ is the base's saturated air lifted to
the crest up the column's moist adiabat
(`radiation::column::moist_ascent`, Earth's CIPM-2007 air at 1 atm), and
$H_m(T_c)$ the engine's scale height there, at the crest's pressure
(0.751 bar over the Olympics). On legacy's air, before #1229, they were
269.3, 268.9 and 268.3 K and 2.11, 2.09 and 2.00 km. The study's table
had 269.2, 268.7 and
268.2 K and 2.09, 2.06 and 1.98 km, with its own $\Gamma_m$.

The Olympics give $\exp(-2.43 / (k \cdot 2.097)) = 0.133$, so
$k = 0.574$ (fitted 0.5743; 0.570, fitted 0.5704 on 2.112 km, on legacy's
air) and $k\,H_m = 1.20$ km there, the reach the
fit sets whatever $H_m$ (the study's 0.578 and 2.09 km gave 1.21 by its
rounding). The Southern Alps hold for any $k \le 0.792$ (0.066 with the
eastern plains at an illustrative 0.3 km). The southern Andes need
$k \le 0.336$. With $k = 1$, uncalibrated, and $H_m$ at the crest's
temperature as in the table, the Olympics and the Southern Alps come out
at 0.314 and 0.125. The study's values were $k = 0.578$, $k \le 0.796$
and $k \le 0.337$.

### Departures

- **The two winds meet over one band, a definition.** The easterlies
  and the westerlies mix over one zonal band round the Hadley edge
  (*How wide is the tropical belt*, above; #997). The band's width is the
  climate's zonal resolution, not a sourced width of the calm between
  the belts.
- **The southern Andes' lee bound fails.** With $k = 0.574$ the model's
  lee is 0.174 of the windward rain against an observed bound of 0.050:
  the real shadow is 3.5 times deeper (0.269 with the Argentine lee at an
  illustrative 0.5 km). The refit on the engine's $H_m$ does not change
  it (0.175 with the study's). No single $k$ satisfies the three ranges:
  $k$ = 0.336 would hold every bound but make the Olympics' lee about four
  times too dry, and was set aside. The Andes' crest is the lowest of the
  three and its shadow the deepest; the range's width, the wind's
  strength and its constancy are not in the law. The tier-3 census does
  not check it: it is a check of the ratios of land to sea; the Andes'
  bound stands as a departure of the model, read from the table above.
- **No decay of the shadow with distance over land.** Behind a crest,
  the shadow keeps its full depth over the land up to the sea or the
  600 km window. Three ways to fade it were examined and not taken:
  Smith & Barstad's near lee of about 30 km ($U(\tau_c + \tau_f)$, 15 m
  s⁻¹ and two delays of 1000 s), Roe & Baker's lee rain "negligible
  for $x_s \gtrsim 20$ km", and a far limit at Smith's drying ratio
  $e^{-h/H}$. The single lee factor is fitted at Sequim, which lies
  58 km downwind of the Olympics' crest (read on Minder et al. 2008's
  Figure 1a: Sequim at 48.08° N, 123.04° W, the map's highest terrain,
  2.43 km, at 47.80° N, 123.70° W), so it already carries the shadow
  there. Adding a near term forced $k$ down to 0.161, a lee of 0.0008
  of the windward rain just behind the crest, and the fit moved from
  0.140 to 0.185 for 5 km either way of Sequim's distance (Wiki study
  44, § 12). Hergarten & Robl's model, without transverse dispersion,
  also keeps a shadow with no end (p. 2070, Fig. 3). Over the sea the
  shadow is reset at the coast instead.
- **No spread of a shadow across latitude** (issue #883). Each parallel
  is independent, so a land shadow keeps straight edges along the
  parallels. Hergarten & Robl's transverse dispersion ($L_d$ = 25 km,
  chosen) was not taken: no source gives a fan of wind directions by
  belt. Over the sea the reset removes the streaks.
- **The inland decay is a fit, not a process.** One length for every
  latitude and planet, fitted on Earth's land with its forests, the same
  in every direction (no wind). The land's own evaporation, which slows
  the fall on Earth, is not followed (#824), so a world whose land is
  bare or frozen gets Earth's fall too.
- **The rain over the sea grows away from the coasts.** The moisture is about
  1/2 on a straight coast and 1 far offshore, so the sea's rain follows it: on
  Earth's relief (one seed, up to 60° of latitude) the sea within 200 km of the
  land gets 0.86 of the mean rain of its latitude's sea, and the sea beyond
  2000 km 1.13. GPCP v2.3 measures 1.12 and 0.92. An even weight over the sea
  gives 1.03 and 1.02 and leaves the pattern of the land's rain as it is, but
  the land's mean rain then follows that weight, one more number to calibrate.
- **The heart of the wet continents is too dry, and Europe too.** On Earth's
  relief (60 km cells, one seed), the Congo gets 763 mm a year against 1670
  measured, the Amazon 1190 against 2364 and Western Europe 600 against 816.
  The land's mean rain over the sea's is 0.57, against 0.75 measured (GPCP
  v2.3, same cells); with the nearest sea it was 0.61.
- **The deserts are too small.** On Earth's relief (60 km cells, median of
  16 seeds' climates) 18.3 % of the land is arid and 5.6 % desert, against
  30.8 and 18.7 % with the measured climate; it was 18.2 and 4.8 % with the
  nearest sea, 11.9 and 2.8 % before the wave. They lie in better places: on one
  of the seeds, 58 % of Arabia is arid instead of 3 %, but 23 % of inland
  Australia instead of 35 %, where all is. The land from 15 to 35° gets too
  much rain as a whole (701 mm a year, against 610).
- **The wave is Earth's on every planet.** Its speed holds for the layers of
  Earth's air and its damping is fitted on Earth: only the spin and the size
  of the planet change its reach. No law was sought for another air.
- **The heating is the same over all land, all year.** High plateaux add
  their own (Wu et al. 2009), and the effect is a summer one. Both were tried
  on the measured rain from 15 to 35° (Wiki study 130, § 3): a heating that
  follows the season explains no more (0.30), one that grows with the height
  explains less (0.04 to 0.17).
- **No law for the global rain off Earth.** The Penman share carries the
  pressure by definition only, and nothing checks it off Earth. $A$ keeps
  Earth's ratio of available energy to sunlight; the downward longwave
  and the ocean's storage are not modelled.
- **One ocean $V$ and $\Delta T$ for every planet** (#937). The limit at
  low pressure takes Earth's mean ocean wind and coefficient (Large &
  Yeager 2004; Wentz et al. 2007) and ICOADS's mean sea–air difference
  for every planet, and for land and ice as for the sea: no source gives
  a planet's wind or its surface–air difference from what the engine
  has. On Mars $\Delta T$ follows the day, about 24 K at noon (Kling et
  al. 2020) and 0 at the surface's minimum; at 210 K a $\Delta T$ of
  20 K would raise the limit from 1.8 to 71 µm a sol. The relative
  humidity of 0.8 is Earth's: Mars's air is much drier, so its deficit
  is larger than the law's (with RH = 0, 5.9 µm a sol at 210 K).
- **The band-step deficit is smaller than the mean one.** The engine's
  mean deficit at sea is 3.48 g/kg against ICOADS's 3.86: the variance
  within a band and step (longitude, weather, the day) is lost, and
  `AVAILABLE_SHARE` absorbs it on Earth (0.578 instead of 0.5015).
  Monteith's (1981) radiatively coupled Penman, with a sensible-heat
  conductance, would be the more physical limit; it still needs a wind.
- **Earth's surface–air difference is the ocean's.** ICOADS is ships
  and buoys; no land or ice climatology of $T_s - T_a$ was found.
- **The transport is the engine's dry-diffusive $F$,** a diffusion of
  the temperature fitted on $T_2$, not of the moist static energy: they
  differ most in the tropics, where the Hadley partition carries the flux
  anyway. It includes the ocean's share: since engine 19 (issue #943,
  study 53) the divergence of the ocean's part leaves the available
  energy inside the Hadley cell, bounded at $A = 0$, and none past it;
  $P - E$ still partitions the whole $F$ (see
  [The ocean's share of the transport](#the-oceans-share-of-the-transport)).
- **Two gross stabilities for one Hadley cell.** The ocean's share
  takes Held's atmospheric stability $S_A = (dh/dT)\,\Delta T\,y^2$,
  zero at the ITCZ, while the moisture flux takes the engine's own
  $h_T - h$ (Siler et al.), 23.4 kJ/kg at the ITCZ and 50.8 kJ/kg at
  30°, about twice Held's 0 and 23.9. With the engine's $h_T - h$ in
  the partition the ocean never carries more than 27 %, never dominates
  (observed: up to 17° N, Trenberth & Caron 2001), and the equatorial
  minimum of $E$ is lost (shape RMS 0.101 against 0.079). The user kept
  Held's form (2026-12-04, mapgen1's review); why the engine's
  stability is so large at the equator is left to issue #947.
- **Where $P$ is clamped to 0, the band's $E$ is raised** past the Penman
  share of its energy, and past the limit at low pressure. It does not
  act on Earth's check, but it can lift the global rain past the cap on
  another planet. It also acts in a band and step where nothing may
  evaporate, in polar night ($A = 0$) or past boiling ($e_s \ge p_s$, no
  $\eta$): there $E$ is raised from 0 to $-(P - E)$ (`water_cycle` in
  `science::energy_balance::moisture`). It is kept because it conserves
  the water: the band's $E - P$, which the transport fixes, and $\langle
  E \rangle = \langle P \rangle$ both hold; dropping the clamp there
  would leave a negative rain.
- **The surface share of the light moves with T11.** The engine's
  share of the light that reaches the surface (0.4966 on the reference
  Earth-like system, 0.4962 before #851) changes when the upper
  atmosphere of T11 (#852 remains) does, as `absorbed_by_air` does; the
  cap's margin (0.235) moves with it.
- **The energy-flux equator swings too far on Earth.** On symmetric
  Earth inputs the engine's $x_0$ swings to about $\pm$9.9° through the
  year, against Donohoe et al.'s observed 5.3° S to 7.2° N: a departure
  of the transport (issue #854).
- **The moist static energy takes $L_v$ below the triple point.** So
  that $h$ grows with $T$ and $h_T - h > 0$ by construction, $h$ uses
  the latent heat of vaporisation over ice too (step 2). The cost, on
  the study's Earth check: at 66.4°, below the triple point, $E - P$ is
  −1.218 mm a day against the table's −1.16 and $P$ 1.841 against 1.80
  (and $P$ 1.240 against 1.22 at 76.5°); with sublimation's latent heat
  in $h$ those rows match the table within 0.014, so the study's lost
  script likely took it.
- **$E$ jumps to 0** where $e_s(\bar T)$ reaches $p_s$, from the
  smaller of a Penman value near 1 of $\eta$ and the limit at low
  pressure, which tends to $L\,\rho_a\,V\,(1 - \mathrm{RH})$ there: a
  band or step that crosses it is discontinuous by design.
  The boiled and runaway planets have no sea anyway.
- **Land evaporates as the sea does.** No supply limit: the land's lower
  rain comes from the inland decay, the cold seas beside it and the
  relief only (the wave moves it from one side of a continent to the other),
  checked (not fitted) against Adler et al. A Budyko supply
  limit was set aside because its shape parameter has no source; it is
  left to a later issue (#824).
- **A polar night evaporates nothing on Earth,** though the sea's stored
  heat does; no source sets how much. On a planet whose Hadley cell
  (`HADLEY_CAP`, 90°) reaches an ice-free polar-night band, $F_O$ can
  converge there and give $A > 0$.
- **The width law is one GCM's fit,** clamped to its range. Faster
  rotators than Earth get Earth's width, a Mars-like and a Venus-like
  planet sit at or past the clamps (the Mars-like case hits the pressure
  clamp only, the Venus-like case several), and at 1/16 of Earth's rotation the
  fit passes the pole (the points Guendelman & Kaspi left out): the cap
  at 90° is the model's choice.
- **The ITCZ is the energy-flux equator;** slow rotators break it
  (Faulk et al. 2017). When the summer pole is the warmest, the Hadley
  share is half a Gaussian reaching from that pole, which no source
  checks.
- **Belts of easterlies and westerlies only.** No polar easterlies, no
  monsoon reversal, no storms. At high tilt the westerlies are "confined
  to the summer hemisphere" (Ferreira et al. 2014).
- **The orographic weight.** One region's linear gradient everywhere;
  the maximum at the crest, not midway up (Houze 2012; Roe 2005's
  Southern Alps maximum is "approximately 20 km upwind of the divide");
  no spillover over the crest; the windward rise is the height above the
  lowest cell within 40 km, so a plateau wider than that gets no
  windward gain in its interior, and on a long gentle ramp (the eastern
  Andean flank, 150 km) every cell more than 40 km up gets the same
  rise, the slope times 40 km, a flat gain, where the observed maximum
  lies on the lower or middle slope (Bookhagen & Strecker 2008);
  PRISM's 2D and 3D gating is not taken;
  the wind is zonal only, so a range running east-west is never crossed
  and gets no orographic rain (issue #825); one wind direction per belt, so the
  Alps' maxima on both flanks are not reproduced. The drying ratio falls
  about 4 % per kelvin and depends on the range's width (Eidhammer et
  al. 2018): not in the law. Cells of 15 km are under Roe's 40 km scale
  of the upslope description.

## Sources

Read levels are in the study's own list (study 44, Sources).

1. Trenberth, K. E., Fasullo, J. T. & Kiehl, J. 2009, "Earth's global
   energy budget", *Bulletin of the American Meteorological Society* 90,
   311–324,
   [doi:10.1175/2008BAMS2634.1](https://doi.org/10.1175/2008BAMS2634.1).
   Earth's 80 W m⁻² and the latent heat.
2. O'Gorman, P. A. & Schneider, T. 2008, "The hydrological cycle over a
   wide range of climates simulated with an idealized GCM", *Journal of
   Climate* 21, 3815–3832,
   [doi:10.1175/2007JCLI2065.1](https://doi.org/10.1175/2007JCLI2065.1).
   The shape of rain against temperature and the cap (Eq. 6).
3. Siler, N., Roe, G. H. & Armour, K. C. 2018, "Insights into the
   zonal-mean response of the hydrologic cycle to global warming from a
   diffusive energy balance model", *Journal of Climate* 31, 7481–7493,
   [doi:10.1175/JCLI-D-18-0081.1](https://doi.org/10.1175/JCLI-D-18-0081.1).
   The partition of the flux, 80 % humidity, $\sigma_x$ and $h_T$.
4. Siler, N., Roe, G. H., Armour, K. C. & Feldl, N. 2018, "Revisiting the
   surface-energy-flux perspective on the sensitivity of global
   precipitation to climate change", *Climate Dynamics* 52, 3983–3995,
   [doi:10.1007/s00382-018-4359-0](https://doi.org/10.1007/s00382-018-4359-0).
   The Penman form (Eqs. 10–13) and the 197 W m⁻².
5. O'Gorman, P. A., Allan, R. P., Byrne, M. P. & Previdi, M. 2012,
   "Energetic constraints on precipitation under climate change",
   *Surveys in Geophysics* 33, 585–608,
   [doi:10.1007/s10712-011-9159-6](https://doi.org/10.1007/s10712-011-9159-6).
6. Allen, M. R. & Ingram, W. J. 2002, "Constraints on future changes in
   climate and the hydrologic cycle", *Nature* 419, 224–232,
   [doi:10.1038/nature01092](https://doi.org/10.1038/nature01092).
7. Jeevanjee, N. & Romps, D. M. 2018, "Mean precipitation change from a
   deepening troposphere", *Proceedings of the National Academy of
   Sciences* 115, 11465–11470,
   [doi:10.1073/pnas.1720683115](https://doi.org/10.1073/pnas.1720683115).
8. Hwang, Y.-T. & Frierson, D. M. W. 2010, "Increasing atmospheric
   poleward energy transport with global warming", *Geophysical Research
   Letters* 37, L24807,
   [doi:10.1029/2010GL045440](https://doi.org/10.1029/2010GL045440).
9. Frierson, D. M. W., Held, I. M. & Zurita-Gotor, P. 2007, "A
   gray-radiation aquaplanet moist GCM. Part II: energy transports in
   altered climates", *Journal of the Atmospheric Sciences* 64,
   1680–1693,
   [doi:10.1175/JAS3913.1](https://doi.org/10.1175/JAS3913.1).
10. Bischoff, T. & Schneider, T. 2014, "Energetic constraints on the
    position of the intertropical convergence zone", *Journal of
    Climate* 27, 4937–4951,
    [doi:10.1175/JCLI-D-13-00650.1](https://doi.org/10.1175/JCLI-D-13-00650.1).
    The ITCZ at the sign change of the energy flux.
11. Donohoe, A. et al. 2013, *Journal of Climate* 26, 3597–3618,
    [doi:10.1175/JCLI-D-12-00467.1](https://doi.org/10.1175/JCLI-D-12-00467.1).
    Earth's ITCZ from 5.3° S to 7.2° N (abstract only).
12. Donohoe, A., Frierson, D. M. W. & Battisti, D. S. 2014, "The effect of
    ocean mixed layer depth on climate in slab ocean aquaplanet
    experiments", *Climate Dynamics* 43, 1041–1055,
    [doi:10.1007/s00382-013-1843-4](https://doi.org/10.1007/s00382-013-1843-4).
13. Faulk, S., Mitchell, J. & Bordoni, S. 2017, "Effects of rotation rate
    and seasonal forcing on the ITCZ extent in planetary atmospheres",
    *Journal of the Atmospheric Sciences* 74, 665–678,
    [doi:10.1175/JAS-D-16-0014.1](https://doi.org/10.1175/JAS-D-16-0014.1).
14. Guendelman, I. & Kaspi, Y. 2019, "Atmospheric dynamics on terrestrial
    planets: the seasonal response to changes in orbital, rotational, and
    radiative timescales", *The Astrophysical Journal* 881, 67,
    [doi:10.3847/1538-4357/ab2a06](https://doi.org/10.3847/1538-4357/ab2a06),
    preprint [arXiv:1906.05748](https://arxiv.org/abs/1906.05748). The
    power laws (Eqs. 20–21).
15. Guendelman, I. & Kaspi, Y. 2018, "An axisymmetric limit for the width
    of the Hadley cell on planets with large obliquity and long
    seasonality", *Geophysical Research Letters* 45,
    [doi:10.1029/2018GL080752](https://doi.org/10.1029/2018GL080752),
    preprint [arXiv:1903.11656](https://arxiv.org/abs/1903.11656).
16. Walker, C. C. & Schneider, T. 2006, "Eddy influences on Hadley
    circulations: simulations with an idealized GCM", *Journal of the
    Atmospheric Sciences* 63, 3333–3350,
    [doi:10.1175/JAS3821.1](https://doi.org/10.1175/JAS3821.1).
17. Mitchell, J. L. & Hill, S. A. 2021, *Journal of the Atmospheric
    Sciences* 78, 1445–1463,
    [doi:10.1175/JAS-D-20-0191.1](https://doi.org/10.1175/JAS-D-20-0191.1),
    preprint [arXiv:1911.05860](https://arxiv.org/abs/1911.05860).
18. Kaspi, Y. & Showman, A. P. 2015, "Atmospheric dynamics of terrestrial
    exoplanets over a wide range of orbital and atmospheric parameters",
    *The Astrophysical Journal* 804, 60,
    [doi:10.1088/0004-637X/804/1/60](https://doi.org/10.1088/0004-637X/804/1/60),
    preprint [arXiv:1407.6349](https://arxiv.org/abs/1407.6349).
19. Frierson, D. M. W., Lu, J. & Chen, G. 2007, "Width of the Hadley cell
    in simple and comprehensive general circulation models", *Geophysical
    Research Letters* 34, L18804,
    [doi:10.1029/2007GL031115](https://doi.org/10.1029/2007GL031115).
20. Ferreira, D., Marshall, J., O'Gorman, P. A. & Seager, S. 2014,
    "Climate at high-obliquity", *Icarus* 243, 236–248,
    [doi:10.1016/j.icarus.2014.09.015](https://doi.org/10.1016/j.icarus.2014.09.015).
21. Chemke, R., Kaspi, Y. & Halevy, I. 2016, "The thermodynamic effect of
    atmospheric mass on early Earth's temperature", *Geophysical Research
    Letters* 43,
    [doi:10.1002/2016GL071279](https://doi.org/10.1002/2016GL071279).
    Searched; no precipitation.
22. Roe, G. H. 2005, "Orographic precipitation", *Annual Review of Earth
    and Planetary Sciences* 33, 645–671,
    [doi:10.1146/annurev.earth.33.092203.122541](https://doi.org/10.1146/annurev.earth.33.092203.122541).
    The upslope model, the scale height $H_m$, the Southern Alps (Wratt
    et al. 2000 through it).
23. Smith, R. B. & Barstad, I. 2003, "A linear theory of orographic
    precipitation", 10th AMS Conference on Mesoscale Processes, paper
    6.4, [pdf](https://ams.confex.com/ams/pdfpapers/62756.pdf). The lee
    (p. 2), the Olympics example's wind and cloud delays (p. 3), the
    near lee not taken. The
    journal paper (*Journal of the Atmospheric Sciences* 61,
    1377–1391, 2004) was not reached.
24. Smith, R. B., Barstad, I. & Bonneau, L., "Orographic precipitation
    and Oregon's climate transition", AMS 11th Conference on Mountain
    Meteorology, J14.2,
    [pdf](https://ams.confex.com/ams/pdfpapers/76934.pdf). The Oregon
    Cascades' drying ratio.
25. Smith, R. B., Jiang, Q., Fearon, M. G. et al., "Orographic
    precipitation and airmass transformation: an Alpine example", AMS
    conference paper 8.1. The upslope estimate against the vapour flux.
26. Smith, R. B. & Evans, J. P. 2007, the southern Andes, *Journal of
    Hydrometeorology* 8, 3,
    [doi:10.1175/JHM555.1](https://doi.org/10.1175/JHM555.1)
    (the conference paper of 2006 was read, not the journal paper).
27. Smith, R. B. 2020, "Orographic precipitation, drying ratio and
    isotope fractionation", 19th AMS Conference on Mountain Meteorology.
    Abstract only; no paper found.
28. Mayr, C. et al. 2018, "Atmospheric controls on hydrogen and oxygen
    isotope composition of meteoric and surface waters in Patagonia",
    *Hydrology and Earth System Sciences Discussions*,
    [doi:10.5194/hess-2018-431](https://doi.org/10.5194/hess-2018-431).
29. Eidhammer, T., Grubišić, V., Rasmussen, R. et al. 2018, "Winter
    precipitation efficiency of mountain ranges in the Colorado Rockies
    under climate change", *Journal of Geophysical Research:
    Atmospheres* 123, 2573–2590,
    [doi:10.1002/2017JD027995](https://doi.org/10.1002/2017JD027995).
30. Minder, J. R., Durran, D. R., Roe, G. H. & Anders, A. M. 2008, "The
    climatology of small-scale orographic precipitation over the Olympic
    Mountains: patterns and processes", *Quarterly Journal of the Royal
    Meteorological Society* 134, 817–839,
    [doi:10.1002/qj.258](https://doi.org/10.1002/qj.258). The
    Olympics' rain shadow and crest (the fit of $k$), and Sequim's
    distance from the crest, read on its Figure 1a.
31. Houze, R. A. 2012, "Orographic effects on precipitating clouds",
    *Reviews of Geophysics* 50, RG1001,
    [doi:10.1029/2011RG000365](https://doi.org/10.1029/2011RG000365).
32. Sauter, T. 2020, "Revisiting extreme precipitation amounts over
    southern South America and implications for the Patagonian
    Icefields", *Hydrology and Earth System Sciences* 24, 2003–2016,
    [doi:10.5194/hess-24-2003-2020](https://doi.org/10.5194/hess-24-2003-2020).
    The windward gradient $g$.
33. Daly, C. et al. 2008, "Physiographically sensitive mapping of
    climatological temperature and precipitation across the
    conterminous United States", *International Journal of Climatology*
    28, 2031,
    [doi:10.1002/joc.1688](https://doi.org/10.1002/joc.1688).
    A comparison for the gradient; the central plains' 7 % per
    kilometre and the 22, 11 and 15 km radii of the base (see 45).
34. Makarieva, A. M. & Gorshkov, V. G. 2007, "Biotic pump of atmospheric
    moisture as driver of the hydrological cycle on land", *Hydrology
    and Earth System Sciences* 11, 1013–1033,
    [doi:10.5194/hess-11-1013-2007](https://doi.org/10.5194/hess-11-1013-2007).
    The inland decay length before #1582; a weak source.
35. Hergarten, S. & Robl, J. 2022, "The linear feedback precipitation
    model (LFPM 1.0)", *Geoscientific Model Development* 15, 2063,
    [doi:10.5194/gmd-15-2063-2022](https://doi.org/10.5194/gmd-15-2063-2022).
    p. 2068: the cloud delays of 200 to 2000 s and the transport length
    $L_l$ (119 to 1191 km); p. 2070, Fig. 3: an infinite shadow without
    transverse dispersion; p. 2074: the sea as a boundary of uniform
    influx (the shadow's reset) and the chosen lengths.
36. van der Ent, R. J. & Savenije, H. H. G. 2011, "Length and time scales
    of atmospheric moisture recycling", *Atmospheric Chemistry and
    Physics* 11, 1853–1863,
    [doi:10.5194/acp-11-1853-2011](https://doi.org/10.5194/acp-11-1853-2011).
37. Adler, R. F. et al. 2018, "The Global Precipitation Climatology
    Project (GPCP) monthly analysis (new version 2.3) and a review of
    2017 global precipitation", *Atmosphere* 9, 138,
    [doi:10.3390/atmos9040138](https://doi.org/10.3390/atmos9040138).
    Tables 1 to 7: the land and ocean means.
38. Byrne, M. P. & O'Gorman, P. A. 2015, *Journal of Climate* 28,
    8078–8092,
    [doi:10.1175/JCLI-D-15-0369.1](https://doi.org/10.1175/JCLI-D-15-0369.1).
39. Moussa, R. & Lhomme, J.-P. 2016, "The Budyko functions under
    non-steady-state conditions", *Hydrology and Earth System Sciences*
    20, 4867–4879,
    [doi:10.5194/hess-20-4867-2016](https://doi.org/10.5194/hess-20-4867-2016).
40. Kling, A. M. et al. 2020, *Icarus* 339, 113495,
    [doi:10.1016/j.icarus.2019.113495](https://doi.org/10.1016/j.icarus.2019.113495).
    Secondary for Ingersoll's Mars evaporation. Read in the arXiv copy
    ([arXiv:1910.07014](https://arxiv.org/abs/1910.07014), 2019):
    Appendix, Eq. 31 and the noon $T_{surf} - T_{atm} \sim 24$ K.
41. Studies 42 ([seasonal energy
    balance](https://github.com/cyboooooorg/map-generator/wiki/42-seasonal-energy-balance))
    and 43 ([spatial
    temperature](https://github.com/cyboooooorg/map-generator/wiki/43-spatial-temperature)):
    the temperature profile, NCC81's units and the coast.
42. North, G. R., Cahalan, R. F. & Coakley, J. A. 1981, "Energy balance
    climate models", *Reviews of Geophysics* 19, 91–121,
    [doi:10.1029/RG019i001p00091](https://doi.org/10.1029/RG019i001p00091).
    "NCC81": the band's mean temperature (eq. 56) and the units of $D$.
43. Capitaine, N., Wallace, P. T. & Chapront, J. 2003, "Expressions for
    IAU 2000 precession quantities", *Astronomy & Astrophysics* 412,
    567–586,
    [doi:10.1051/0004-6361:20031539](https://doi.org/10.1051/0004-6361:20031539).
    Earth's mean obliquity at J2000, 84 381.406″ (adopted by the IAU 2006
    precession), the width law's $\varepsilon_E$.
44. American Meteorological Society, *Glossary of Meteorology*,
    ["Saturation-adiabatic lapse
    rate"](https://glossary.ametsoc.org/wiki/Saturation-adiabatic_lapse_rate).
    The closed form of $\Gamma_m$, 4.806 K km⁻¹ at 288 K and 1 atm with
    the engine's $L$, $e_s$ and $c_p$; the saturated adiabat is shallower
    than the dry one and shallows as the air warms.
45. Daly, C., Gibson, W. P., Taylor, G. H., Johnson, G. L. & Pasteris, P.
    2002, "A knowledge-based approach to the statistical mapping of
    climate", *Climate Research* 22, 99–113,
    [doi:10.3354/cr022099](https://doi.org/10.3354/cr022099). The effective terrain
    height above the lowest height within about 40 km, "subjectively
    chosen" radii (`BASE_RADIUS`). Daly, C. 2002 (written 1998),
    "Variable influence of terrain on precipitation patterns:
    delineation and use of effective terrain height in PRISM", Oregon
    State University white paper, gives the same procedure.
46. Bookhagen, B. & Strecker, M. R. 2008, "Orographic barriers,
    high-resolution TRMM rainfall, and relief variations along the
    eastern Andes", *Geophysical Research Letters* 35, L06403,
    [doi:10.1029/2007GL032011](https://doi.org/10.1029/2007GL032011).
    The rainfall peak's elevation "is controlled by base-level
    conditions (or minimum elevation)".
47. Bookhagen, B. & Burbank, D. W. 2006, "Topography, relief, and
    TRMM-derived rainfall variations along the Himalaya", *Geophysical
    Research Letters* 33, L08405,
    [doi:10.1029/2006GL026037](https://doi.org/10.1029/2006GL026037).
    The rain follows the relief, not the height.
48. Anders, A. M., Roe, G. H., Hallet, B., Montgomery, D. R., Finnegan,
    N. J. & Putkonen, J. 2006, "Spatial patterns of precipitation and
    topography in the Himalaya", *GSA Special Paper* 398, 39–53,
    [doi:10.1130/2006.2398(03)](https://doi.org/10.1130/2006.2398(03)).
    The rain on the slope, not on the height.
49. Ding, Z. et al. 2021, "Annual and seasonal precipitation and their
    extremes over the Tibetan Plateau and its surroundings in
    1963–2015", *Atmosphere* 12, 620,
    [doi:10.3390/atmos12050620](https://doi.org/10.3390/atmos12050620).
    The Tibetan Plateau's 20 to 1900 mm.
50. Garreaud, R. D., Molina, A. & Farias, M. 2010, "Andean uplift, ocean
    cooling and Atacama hyperaridity: a climate modeling perspective",
    *Earth and Planetary Science Letters* 292, 39–50,
    [doi:10.1016/j.epsl.2010.01.017](https://doi.org/10.1016/j.epsl.2010.01.017).
    The Altiplano's
    100 to 400 mm.
51. Nyssen, J. et al. 2005, "Rainfall erosivity and variability in the
    Northern Ethiopian Highlands", *Journal of Hydrology* 311, 172–187,
    [doi:10.1016/j.jhydrol.2004.12.016](https://doi.org/10.1016/j.jhydrol.2004.12.016).
    The highlands' rain "almost independent from elevation".
52. Adler, R. F., Gu, G. & Huffman, G. J. 2012, "Estimating
    climatological bias errors for the Global Precipitation Climatology
    Project (GPCP)", *Journal of Applied Meteorology and Climatology*
    51, 84–99,
    [doi:10.1175/JAMC-D-11-052.1](https://doi.org/10.1175/JAMC-D-11-052.1).
    Tables 1–2: 25° S to 25° N, land 3.28 and ocean 3.13 mm a day.
53. GPCP v2.3 monthly long-term mean 1991–2020 (NOAA Physical Sciences
    Laboratory, `precip.mon.ltm.1991-2020.nc`) and the NOAA OISST v2
    0.25° land-sea mask (`lsmask.oisst.nc`). Earth's equal-latitude
    ratios of land to ocean (Wiki study 44, § 11, issue #869; the
    script is in study 44 of the Wiki).
54. Roe, G. H. & Baker, M. B. 2006, "Microphysical and geometrical
    controls on the pattern of orographic precipitation", *Journal of
    the Atmospheric Sciences* 63, 861–880,
    [doi:10.1175/JAS3619.1](https://doi.org/10.1175/JAS3619.1). The lee
    rain negligible past about 20 km (not taken).
55. Xie, S.-P., Liu, W. T., Liu, Q. & Nonaka, M. 2001, "Far-reaching
    effects of the Hawaiian Islands on the Pacific ocean-atmosphere
    system", *Science* 292, 2057–2060,
    [doi:10.1126/science.1059781](https://doi.org/10.1126/science.1059781).
    Abstract only: a wind wake, no rain deficit length.
56. Kidd, C. & McGregor, G. 2007, "Observation and characterisation of
    rainfall over Hawaii and surrounding region from the Tropical
    Rainfall Measuring Mission", *International Journal of Climatology*
    27, 541–553,
    [doi:10.1002/joc.1414](https://doi.org/10.1002/joc.1414). Searched,
    full text not reached.
57. Held, I. M. 2001, "The partitioning of the poleward energy transport
    between the tropical ocean and atmosphere", *Journal of the
    Atmospheric Sciences* 58, 943–948,
    [doi:10.1175/1520-0469(2001)058<0943:TPOTPE>2.0.CO;2](https://doi.org/10.1175/1520-0469(2001)058%3C0943:TPOTPE%3E2.0.CO;2).
    pp. 943–947: the shared Ekman mass flux, $\gamma$ (Eq. 11), the
    atmosphere's share (Eq. 12), 3/13 at $y = 1/3$, the "framework"
    caveat. The equations were reconstructed (their symbols were lost
    in extraction) and checked against 3/13.
58. Trenberth, K. E. & Caron, J. M. 2001, "Estimates of meridional
    atmosphere and ocean heat transports", *Journal of Climate* 14,
    3433–3443,
    [doi:10.1175/1520-0442(2001)014<3433:EOMAAO>2.0.CO;2](https://doi.org/10.1175/1520-0442(2001)014%3C3433:EOMAAO%3E2.0.CO;2).
    p. 3433: the ocean dominant from 0 to 17° N; p. 3439: the world
    ocean at 24° N, 1.5–2.0 PW; pp. 3433 (abstract) and 3441: 78 % and 92 %
    atmospheric at 35°.
59. Enderton, D. & Marshall, J. 2009, "Explorations of
    atmosphere–ocean–ice climates on an aquaplanet and their meridional
    energy transports", *Journal of the Atmospheric Sciences* 66,
    1593–1611,
    [doi:10.1175/2008JAS2680.1](https://doi.org/10.1175/2008JAS2680.1).
    p. 1593: the observed total peaks near 5.5 PW at 35°.
60. Rose, B. E. J. & Marshall, J. 2009, "Ocean heat transport, sea ice,
    and multiple climate states: insights from energy balance models",
    *Journal of the Atmospheric Sciences* 66, 2828–2843,
    [doi:10.1175/2009JAS3039.1](https://doi.org/10.1175/2009JAS3039.1).
    p. 2835: the ocean's transport goes to zero at the ice edge;
    p. 2836: the gyres' $m^{\ast}$, an adjustable parameter.
61. Merlis, T. M., Schneider, T., Bordoni, S. & Eisenman, I. 2013,
    "Hadley circulation response to orbital precession. Part I:
    Aquaplanets", *Journal of Climate* 26, 740–753,
    [doi:10.1175/JCLI-D-11-00716.1](https://doi.org/10.1175/JCLI-D-11-00716.1).
    p. 741: a prescribed ocean flux divergence, "similar to the zonal
    mean of estimates based on reanalyses".
62. Merlis, T. M., Schneider, T., Bordoni, S. & Eisenman, I. 2013,
    "Hadley circulation response to orbital precession. Part II:
    Subtropical continent", *Journal of Climate* 26, 754–771,
    [doi:10.1175/JCLI-D-12-00149.1](https://doi.org/10.1175/JCLI-D-12-00149.1).
    pp. 756–757, Eqs. 2–3: the ocean flux divergence, 50 W m⁻² and 16°
    over the ocean hemisphere (not taken, a check).
63. Freeman, E., Woodruff, S. D., Worley, S. J., Lubker, S. J., Kent,
    E. C., Angel, W. E., Berry, D. I., Brohan, P., Eastman, R., Gates,
    L., Gloeden, W., Ji, Z., Lawrimore, J., Rayner, N. A., Rosenhagen,
    G. & Smith, S. R. 2017, "ICOADS Release 3.0: a major update to the
    historical marine climate record", *International Journal of
    Climatology* 37, 2211–2232,
    [doi:10.1002/joc.4775](https://doi.org/10.1002/joc.4775). The data
    of the zonal latent heat, wind and humidity deficit, 2005–2014
    (computed for study 53); the 1° enhanced monthly summaries read
    through NOAA's ERDDAP: the CoastWatch dataset `esrlIcoads1ge`, 2005–2014,
    for $T_s - T_a$ = 0.76 K (derived, study 51 § 4), and PSL's copy
    `noaa_psl_4b78_4d1d_ecdd` for the latent heat parameter `lflx`, Earth's
    zonal shape (derived, study 51 § 6.1).

64. Large, W. G. & Yeager, S. G. 2004, "Diurnal to decadal global
    forcing for ocean and sea-ice models: the data sets and flux
    climatologies", NCAR Technical Note NCAR/TN-460+STR,
    [doi:10.5065/D6KK98Q6](https://doi.org/10.5065/D6KK98Q6). The bulk
    formulae (Eqs. 4a, 5) and the ocean's $C_D$ and $C_E$ (Eqs. 6a–b).
65. Wentz, F. J., Ricciardulli, L., Hilburn, K. & Mears, C. 2007, "How
    much more rain will global warming bring?", *Science* 317, 233–235,
    [doi:10.1126/science.1140746](https://doi.org/10.1126/science.1140746).
    The ocean wind's trend, 0.08 m s⁻¹ or 1.0 % a decade (p. 234).
66. Richter, I. & Xie, S.-P. 2008, "Muted precipitation increase in
    global warming simulations: a surface evaporation perspective",
    *Journal of Geophysical Research* 113, D24118,
    [doi:10.1029/2008JD010561](https://doi.org/10.1029/2008JD010561).
    The deficit with the sea–air difference (Eq. 2).
67. Schneider, T., O'Gorman, P. A. & Levine, X. J. 2010, "Water vapor
    and the dynamics of climate changes", *Reviews of Geophysics* 48,
    RG3001,
    [doi:10.1029/2009RG000302](https://doi.org/10.1029/2009RG000302).
    The deficit folded into $H$ (p. 3; not taken).
68. Navarro, T. et al. 2014, "Global climate modeling of the Martian
    water cycle with improved microphysics and radiatively active water
    ice clouds", *Journal of Geophysical Research: Planets* 119,
    1479–1495,
    [doi:10.1002/2013JE004550](https://doi.org/10.1002/2013JE004550).
    Mars's surface water flux in bulk form (Eq. 1).
69. Naar, J. et al. 2026, "Global climate modeling of the Martian water
    cycle. I) Improved parameterizations of physical processes",
    [arXiv:2611.16760](https://arxiv.org/abs/2611.16760). The latent heat
    of sublimation neglected (p. 5); summer sublimation of exposed ice
    (p. 16).
70. Ingersoll, A. P. 1971, "Mars: occurrence of liquid water", in Sagan,
    C. et al. (eds.), *Planetary Atmospheres* (IAU Symposium 40),
    247–250,
    [doi:10.1017/S0074180900102840](https://doi.org/10.1017/S0074180900102840).
    Free convection, "a lower bound" (p. 247; not taken).
71. Monteith, J. L. 1981, "Evaporation and surface temperature",
    *Quarterly Journal of the Royal Meteorological Society* 107, 1–27,
    [doi:10.1002/qj.49710745102](https://doi.org/10.1002/qj.49710745102).
    The radiatively coupled Penman, the follow-up.

72. Kent, E. C., Fangohr, S. & Berry, D. I. 2013, "A comparative
    assessment of monthly mean wind speed products over the global
    ocean", *International Journal of Climatology* 33, 2520–2541,
    [doi:10.1002/joc.3606](https://doi.org/10.1002/joc.3606). The ocean's
    mean wind, not known to the accuracy fluxes need.
73. Dundas, C. M. & Byrne, S. 2010, "Modeling sublimation of ice exposed
    by new impacts in the martian mid-latitudes", *Icarus* 206, 716–728,
    [doi:10.1016/j.icarus.2009.09.007](https://doi.org/10.1016/j.icarus.2009.09.007).
    Its 6.9 mm, through Naar et al. (2026, p. 16); the paper not read,
    its EPSC 2009 abstract read.
74. Richardson, M. I. & Wilson, R. J. 2002, *Journal of Geophysical
    Research* 107(E5), 5031, doi:10.1029/2001JE001536,
    [PDF](https://www.gfdl.noaa.gov/bibliography/related_files/richardson0202.pdf).
    Read for study 50: p. 7-11, the water exchanged between the
    hemispheres in a year.
75. Whiteway, J. A. et al. 2009, "Mars water-ice clouds and
    precipitation", *Science* 325, 68, doi:10.1126/science.1172344.
    Abstract read: the fall streaks of ice crystals toward the ground.
76. IAPWS R10-06(2009), Revised Release on the Equation of State 2006
    for H₂O Ice Ih, Table 1: the triple point, 611.657 Pa, as
    `science::water` takes it.
77. New, M., Lister, D., Hulme, M. & Makin, I. 2002, "A high-resolution
    data set of surface climate over global land areas" (CRU CL 2.0),
    *Climate Research* 21, 1–25. The data, fitted in Wiki study 116.
78. van der Ent, R. J., Savenije, H. H. G., Schaefli, B. & Steele-Dunne,
    S. C. 2010, "Origin and fate of atmospheric moisture over
    continents", *Water Resources Research* 46, W09525,
    [doi:10.1029/2010WR009127](https://doi.org/10.1029/2010WR009127).
    Abstract and § 33 read: the land's share of its own rain.
79. Gill, A. E. 1980, "Some simple solutions for heat-induced tropical
    circulation", *Quarterly Journal of the Royal Meteorological Society*
    106, 447–462. §§ 1–4 read: the wave, its 60 m s⁻¹ and its width (p. 449).
80. Wu, G. X., Liu, Y., Zhu, X., Li, W., Ren, R., Duan, A. & Liang, X.
    2009, "Multi-scale forcing and the formation of subtropical desert and
    monsoon", *Annales Geophysicae* 27, 3631–3644. Abstract and §§ 3–5
    read: the rising east and the sinking west of a heated continent.
81. Mikolajewicz, U. et al. 2018, "The climate of a retrograde rotating
    Earth", *Earth System Dynamics* 9, 1191–1215,
    [doi:10.5194/esd-9-1191-2018](https://doi.org/10.5194/esd-9-1191-2018).
    Abstract, climate zones and conclusion read.
82. Shamir, O., Garfinkel, C. I., Gerber, E. P. & Paldor, N. 2023, "The
    Matsuno–Gill model on the sphere", *Journal of Fluid Mechanics* 964, A32,
    [doi:10.1017/jfm.2023.369](https://doi.org/10.1017/jfm.2023.369).
    § 1 read: the range of the atmosphere's damping time.
83. Rodwell, M. J. & Hoskins, B. J. 1996, "Monsoons and the dynamics of
    deserts", *Quarterly Journal of the Royal Meteorological Society* 122,
    1385–1404,
    [doi:10.1002/qj.49712253408](https://doi.org/10.1002/qj.49712253408).
    Search extracts read.
84. Chéry, J., Peyret, M., Champollion, C. & Mohammadi, B. 2025, "More
    trees, more rain? The unexpected role of forest and aquifers on the
    global water cycle", *EGUsphere* preprint, not peer-reviewed when read,
    [doi:10.5194/egusphere-2025-3421](https://doi.org/10.5194/egusphere-2025-3421).
    Abstract, Eq. 1 and § 5.2 read: the budget of the vapour and its length.

The values marked "derived" were computed for study 44 from these
sources (`precip_check.py`, not committed). The values of
[Calibrations](#calibrations) are calibrations. Study 44's sources
list says how far each source was read, and which were searched and
not reached (among them Held & Hou 1980, Smith 1979 and Smith & Barstad
2004); Trenberth & Caron 2001 was read for study 53.

## See also

- [44-precipitation (Wiki)](https://github.com/cyboooooorg/map-generator/wiki/44-precipitation):
  the study, with every number's derivation and what was not found.
- [116-closed-basins-share (Wiki)](https://github.com/cyboooooorg/map-generator/wiki/116-closed-basins-share):
  the inland decay against the measured rain, and what it does to the
  closed basins.
- [123-dry-west-of-the-continents (Wiki)](https://github.com/cyboooooorg/map-generator/wiki/123-dry-west-of-the-continents):
  the wave of the heated land, its fit and what it does to the deserts.
- [130-seas-recharge-the-air (Wiki)](https://github.com/cyboooooorg/map-generator/wiki/130-seas-recharge-the-air):
  the recharge of the air over the sea, its fit, and the heating by height and
  season that the rain refuses.
- [51-evaporation-limit-low-pressure (Wiki)](https://github.com/cyboooooorg/map-generator/wiki/51-evaporation-limit-low-pressure):
  the limit at low pressure, its three research passes, the ICOADS
  computation and the refit.
- [53-ocean-heat-transport (Wiki)](https://github.com/cyboooooorg/map-generator/wiki/53-ocean-heat-transport):
  the ocean's share of the heat transport, its options and the probe.
- [How warm is each latitude, and how much do the seasons
  swing?](energy-balance-climate.md): the energy flux and the
  temperature the water cycle partitions.
- [How cold is a mountaintop, and how far inland do the seasons
  grow?](surface-temperature.md): the map's temperature, which reads the
  distance to the coast.
- [Why is one side of a mountain range dry?](rain-shadows.md): the
  physics of the rain shadow, and the legacy rain this page replaces.
- [How does axial tilt make climate zones and
  seasons?](axial-tilt-climate.md): where the light falls.
