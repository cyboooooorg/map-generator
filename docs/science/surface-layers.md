# What covers the ground: rock, soil, ice, snow or plants?

Seen from: the map's surface layers, cell by cell, once W4b (issue #862)
lays them on the relief of W2 and the climate of W3 and W4a. The study
behind this page is
[Wiki study 50](https://github.com/cyboooooorg/map-generator/wiki/50-surface-layers).
It starts from the season steps of
[How warm is each latitude?](energy-balance-climate.md), the map's
temperature of [How cold is a mountaintop?](surface-temperature.md),
its precipitation of [Where does the rain fall?](precipitation.md) and
the statistics of
[What climate class is it?](climate-classes.md).
[In the app](#in-the-app) says what the map will do with it.

## Short answer

A reader looking at a world wants to know what its ground is made of
and what grows on it. The map answers with four layers: what liquid
fills the sea, how many days a year snow lies, the ground's dominant
material (ice, regolith, bare rock, soil or salt) and the share of the
ground plants cover.

Each rule reads what the map already has: the height, the temperature
and the precipitation of twelve season steps, and the planet's state.
Snow piles up when the air is below freezing and melts with the square
of the warmth (Bartolini et al. 2011). Airless or dry rocky worlds are covered
in regolith, the rubble that impacts make of fresh rock (Bart 2025), and
so is land too cold for liquid water to weather it: soil needs liquid
water (Levy 2021), which the map reads as one season step above 0 °C,
a calibration, and none stands below water's triple-point pressure.
Salt lies in closed basins where the lake dries up. Plants stop where it
is too cold (the Arctic vegetation map of Walker et al. 2005) or too dry
(a law fitted by the project on satellite land cover, since no published
one was found). Sand waits for a wind field (#924).

## The science

### Snow on a monthly climate

The map's climate has twelve steps, so the snowpack is a running total
from step to step. Bartolini et al. (2011) built such a monthly model
for Alpine catchments. The pack $S$ after step $j$ is

$$
S_j = S_{j-1} - M_j + N_j P_j
$$

with $P_j$ the step's precipitation, $N_j$ the share of the step whose
temperature is below 0 °C, and $M_j$ the melt. Their model is explicit
about the spread: "a constant temperature within the month is
inappropriate to describe the processes of snow accumulation and
melting", so "the average daily temperature T is assumed to follow a
logistic distribution" (Sect. 2, Eq. 2) of mean $\mu_j$ and scale
$s_j$, "directly related to the standard deviation of the daily
temperature within the month, $\sigma_j$" by $s_j = \sqrt{3}\,\sigma_j/\pi$
(Eq. 3). "The standard deviation ... is assumed to be constant across
different months" and "will be treated as a model parameter to be
calibrated". The cold share is "the probability to have T < 0 °C"
(Eq. 4):

$$
N_j = \frac{1}{1 + e^{\mu_j / s}}, \qquad PT_j = 1 - N_j
$$

and "During this time, precipitation falls as snow". The potential melt
"is modelled as a parabolic function of temperature" (Eq. 6):

$$
M^{pot}_j = c \, \overline{(T^+_j)^2} \, PT_j
$$

"where c is a coefficient expressing the melting rate ... $(T^+_j)^2$,
which is used as a proxy for melting energy, is the squared average
temperature (conditional above zero)", defined by Eq. 7 as the ratio
$\int_0^\infty T^2 p\,dT \big/ \int_0^\infty p\,dT$: the mean of $T^2$
over the positive part of the distribution, not the square of the mean.
Times $PT_j$ it is the expectation $\mathrm{E}[(T^+)^2]$ of the whole
distribution. "The actual monthly snowmelt ... is equal to its
corresponding potential value when the amount of the stored SWE is
sufficient ...; otherwise it equals SWE" (Eq. 8). The paper has no other
melt threshold than the 0 °C of the distribution. Its reference case
fixes "the standard deviation of daily temperature σ ... to be 3 °C and
the melting rate c ... 0.7 mm/°C² day, corresponding, for $T^+_j$ = 5 °C,
to a melt factor of 3.5 mm/°C day" (Sect. 3.1); its regional calibration
over 39 basins gives "σ = 3 °C and c = 0.22 mm/°C² day". Eq. 6 has no
days: with c in mm/°C² day it is a rate per day, and a step's melt is
the rate times its days $\Delta t_j$ (the page's reading; the paper is
monthly).

**A check.** At $\mu = 0$ the distribution is symmetric, so $N = 1/2$
and $\overline{(T^+)^2} = \sigma^2$; with σ = 3 °C, c = 0.7 and 30 days,
half the precipitation falls as snow and the potential melt is
0.7 × 9 × 0.5 × 30 = 94.5 mm. At $\mu$ = 5 °C it is 708 mm
(numerical integral of Eq. 2, not a figure of the paper); the paper
gives no worked number of its own. With the map's c = 0.22 the same
checks give 0.22 × 9 × 0.5 × 30 = 29.7 mm at $\mu = 0$ and about
222.7 mm at $\mu$ = 5 °C (708.48 × 0.22 / 0.7).

**In words.** Snow falls in the cold part of a step; the warm part melts
it, faster and faster as it warms. Because the step's temperatures are
spread around the mean, a step whose mean is just above freezing still
snows a little, and one just below still melts a little.

**Orders of magnitude.** At c = 0.7 mm °C⁻² day⁻¹ and σ = 3 °C, a
month with a mean of 5 °C melts about 708 mm of water; without the
spread (all days at 5 °C) 0.7 × 25 × 30 = 525 mm. The authors call it "a
variant of the classical degree-day approach"; they validated it on the
runoff of 40 Alpine catchments, not on how long the snow lies.

A simpler model, McCabe & Markstrom (2007), melts a share of the pack
each month (at most half): a pack then never quite empties, so it
cannot count snow-free days.

### Ice that lasts

A place where more snow falls each year than can melt keeps it: that is
a glacier or an ice sheet. Ohmura, Kasser & Funk (1992) measured where
the balance tips on 70 glaciers: at the equilibrium line, the annual
precipitation P and the summer temperature T of the free air follow
"P = a + bT + cT2, whereby a = 645, b = 296 and c = 9, and P and T are
in mm w.e. and C, respectively", with a standard error of 200 mm.

**In words.** The warmer the summer, the more snow a glacier needs to
survive: about 645 mm a year at 0 °C, about 2.35 m at 5 °C.

On Earth, "Ice sheets and glaciers currently cover 12.5% of Earth's
land surface" (Bamber et al. 2018, as cited on a Cambridge Core page).

### Snow that turns to vapour

Below 0 °C snow does not melt, but it still goes: it sublimates. On
Mars that is the only way out. The seasonal frost Viking Lander 2 saw
at 48° N, "almost continuous early frost 10–20 µm thick, and later
patchy frost probably 100–200 µm thick" (Svitek & Murray 1990, as
quoted by Schorghofer 2020), was gone each spring, and "ice is unstable
outside polar regions" (Naar et al. 2023). The whole atmosphere holds
13 µm of water on average (Smith 2002).

In still air, vapour leaves an ice surface by free convection: air
laden with vapour is lighter than dry CO₂ or N₂, so it rises and drier
air replaces it. Schorghofer (2020) writes the flux as

$$
E = C\, D \left(\frac{\Delta\rho}{\rho}\,\frac{g}{\nu^2}\right)^{1/3}
\left(\frac{\nu}{D}\right)^{1/3} \rho_w,
\qquad
\frac{\Delta\rho}{\rho} = \frac{p_w}{p_0 - p_w}
\left(1 - \frac{M_w}{M}\right)
$$

(his Eq. 30 on a flat surface into a dry air, with the buoyancy of his
Eq. 29), with $D$ the diffusivity of vapour in the air, $\nu$ its
kinematic viscosity, $g$ the gravity, $\rho_w$ and $p_w$ the vapour's
density and pressure over the ice, $p_0$ the surface pressure and $M$,
$M_w$ the molar masses of the air and of water. The size of the surface
cancels. Eq. 29 replaces his Eq. 18,
$(M - M_w)\, p_w / (M p_0 - (M - M_w)\, p_w)$: "which gives almost
identical results for small $p_w$, but diverges at $p_w = p_0$, as
desired", since "in the limit $p_w \to p_0$, the sublimation rate must
diverge" (his § 2.3, his adopted
parameterisation). At and beyond $p_w \geq p_0$ the ice boils: the loss
is unbounded. An air lighter than vapour ($M < M_w$) has no free
convection and no loss; an air with no dry gas has none either, its
vapour above $p_w$ being supersaturated over the ice. Of the prefactors
in his Table 2 (Ingersoll 1970, 0.17; Mills 2001, 0.14; Hecht 2002, 0.15
Sc^(1/3)), "in this work we adopt C = 0.14"; he finds Ingersoll's 0.17
unexplained. Far from the ice the air is taken as dry, as Ingersoll
does.

The viscosity of each gas is the Chapman-Enskog one, η × 10⁶ =
26.693 √(MT) / (σ² Ω) in micropoise (Svehla 1962, Eq. 1), with Neufeld
et al.'s collision integral (Poling et al. 2001, Eq. 9-4.3) and
Svehla's Lennard-Jones σ and ε/k, fitted on measured viscosities; the
air's is Wilke's (1950) mixture. The diffusivity of vapour is Burgess's
(2024) fit to first-principles values for N₂ and CO₂; O₂ and Ar take
N₂'s fit as it is; CH₄ and NH₃ take N₂'s, and SO₂ CO₂'s, times the
ratio of Fuller et al.'s (1966) correlation; Blanc's law gives the
mixture (Poling et al., Eq. 11-7.4). Against references the
viscosities are within about 1 % at 300 K (study 50, § 2.5): the code
(`science::transport`) gives 17.70 µPa s for N₂ against 17.88 (Lemmon
& Jacobsen 2004, Table V), 18.35 for air against 18.52 (same table),
15.18 for CO₂ against 15.02 at 0.1 MPa (Fenghour et al. 1998, Appendix
IV), and stays within 0.5 % of Svehla's own Table III at 200 and
300 K, computed with tabulated collision integrals. The diffusivity of
vapour in CO₂ is within 1.4 % of Hellmann's (2019) first-principles
values at 250, 273.15 and 298.15 K (his Table 4, vapour dilute), and in
N₂ within 0.7 % of the 0.254 cm² s⁻¹ Burgess prints at 298 K; the note
prints no other value of that pair. Below 250 K, the low end of
Hellmann's H₂O-CO₂ table, Burgess's fit is extrapolated.

**In words.** Vapour-laden air is light, so it rises off the ice and
dry air takes its place. The warmer the ice, the more vapour, and the
faster it goes: at Mars's pressure, about six times faster from 210 K
to 220 K.

**Orders of magnitude.** At 610 Pa of Mars's air, ice at 210 K loses
about 1 mm of water a Mars year, at 220 K about 6 mm (computed, study
50 § 2.5). In Earth's air at −10 °C it loses about 0.17 mm a day; the
measured rate on Alaska's snow is "0.08–0.15 mm d−1" (Stockert et al.
2025), with wind and humid air. Without wind and the diurnal cycle the
law is low: the few measurements on pure ice in still air, in a Mars
chamber (Chittenden et al. 2008) and in a permafrost tunnel (Douglas &
Mellon 2019), are about 4 to 6 times higher. Its dry far field errs the
other way near the frost point: Mars's air holds about 0.13 Pa of
vapour, so at 210 K the law overstates the loss by about a fifth, and
it still sublimates near 198 K, where real ice is in balance (study 50
§ 2.5). It is a bound neither way.

**Over a step.** The pack's steps have a logistic spread of daily
temperatures (Bartolini et al. 2011, above), so a step sublimates the
expectation of $E(T)$ over its days below 0 °C, times its length:
$\Delta t \int_{-\infty}^{0} E(T)\, p(T)\, dT$, and the pack's loss
in the step is its melt plus that sublimation, at most the pack (the
code's `snow_year`). As the vapour pressure over the ice nears the
surface pressure $E$ grows without bound; where it reaches it the ice
boils and the loss is unbounded: a step with such days loses its whole
pack. The
integral is taken over the mean ± 22.8 °C, where the logistic leaves a
millionth of the days on each side (a choice of the code, not of a
source): on an air of 610 Pa, just under ice's 611 Pa at 0 °C, every
step warmer than about −23 °C is unbounded, and every step colder keeps
a finite loss. The cut does not matter in practice: at 610 Pa of Mars's
air a Mars-month step (57.2 days) without spread loses about 11.6 mm at
240 K, 24 mm at 245 K and 47 mm at 250 K (computed), and the engine's
largest Mars-like mean precipitation, 4.7e-6 kg m⁻² s⁻¹ (issue #979), is
about 23 mm a step. The finite loss takes such a pack from about 245 K,
before the cut makes it unbounded from about 250 K. For one planet the
flux depends on the temperature alone, so the code tabulates the
step's expectation by its mean, every 0.5 °C from −150 °C, and
interpolates (within 1 % of the integral, tested).
At 610 Pa of Mars's air, a step at −60 °C loses about 0.003 mm a day,
one at −30 °C about 0.3 mm (computed).

### Ground of ice

Many moons of the giant planets have a crust of ice, and their ground
shows it. Water ice makes more than half of Europa's surface at
high latitudes (King et al. 2022) and dominates Ganymede's bright
terrain (King & Fletcher 2022). Small impacts grind that ice too, but
grinding changes its texture, not what it is made of.

Old ice can hide under a dark cover. Ganymede's dark terrain is
dominated by a grey material that shows no ice, and Callisto has the
highest share of dark material of Jupiter's four large moons. In sunlight,
dirty ice at Jupiter splits "into high-albedo ice-rich cold spots and ice-free
regions covered in lag deposits, on decade timescales" (Spencer 1987): the ice
leaves the dark, warm spots and settles on the bright, cold ones. Cold stops
it: at Saturn the same dirty ice would need about 100 million years, and at
Uranus the process does not matter (Spencer 1987, chapter 8). On Callisto dust
from the small outer moons may add to the cover, in a share nobody knows
(Davis et al. 2025).

### Regolith and rock

On a body without weather, meteorites grind its surface. "A fresh basalt
unit or other new solid surface will have no regolith atop it. But a
regolith will immediately start to develop as meteorites bombard the
solid surface" (Bart 2025). On the Moon "both younger and older lunar
surfaces have median regolith depths ranging from about 3 to 9 m", and
a line of depth against age explains almost none of the scatter
($R^2$ = 0.082). On Mercury "No correlation between regolith thickness
and surface age can be established" (Joulaud et al., CRPG). On Mars,
bare bedrock is "more common on Mars than the Moon" and the regolith is
in places "weathering-limited": the wind carries the fines away (Fassett
et al., a poster, not peer reviewed).

On Venus, resurfacing sets the age: "only ~1000 impact craters are
preserved on the surface of Venus, yielding a remarkably young average
age for the planet of ~750 Ma (Schaber et al., 1992; McKinnon et al.,
1997)" (Kane et al. 2019). That mean surface age, 0.75 Gyr, is the
anchor for the age below which a lava surface is bare rock.

**Orders of magnitude.** A few metres of rubble over billions of years
on the Moon; the map's cells are 2 to 15 km wide or more, so any surface that
has had time to be hit is regolith, and only a young lava surface shows
bare rock.

On Earth, soil is made by water and life: global soil production rates
"range from 1 to 1300 t km-2 yr-1 ... median of 70 t km-2 yr-1
(equivalent to 27 mm ky-1)" (Dixon & von Blanckenburg 2012). Bare
bedrock there comes with steep slopes and fast erosion: "the percentage
of outcropping bedrock increases with catchment erosion rate" (same
paper), on hillslopes of more than about 35° in southern California
(Neely, DiBiase et al., preprint), measured over square kilometres, far
below the map's cells.

What turns rubble into soil is liquid water. In the McMurdo Dry Valleys
"the presence of liquid water is considered to be a primary limiting
resource in biological and geochemical processes", and soil moisture
"controls geological and physical processes such as chemical
weathering" (Levy 2021, p. 533); there "only during the short summer do
the air and ground temperatures rise above 0 °C" (Hopkins et al.
2006). The word is a matter of definition, not of a measured line:
Certini et al. (2020) call the altered sediment of Mars soil, while the
planetary usage, and legacy, call it regolith.

Cold ground that never thaws is still called soil. University Valley
has a "mean temperature −23 °C; no degree days above freezing"; its
ground surface rises above 0 °C "only for a few hours during clear
summer days [...] (<80 total h per year)", and "the soils are
perennially cryotic lacking a seasonal thaw layer" (Goordial et al.
2016). There "Thin films of water do not appear to be a relevant source
of water" (same paper); bulk water ("temperature > −15 °C, RH >95%") is
present "for ∼0.84% of the year (74 h per year)", and the ground ice
comes "from vapour deposition rather than liquid water". The upper Dry
Valleys, at "about −33 °C" a year, are described by "soil horizons" in
their ultraxerous zone (Kounaves et al. 2010). The only temperature
zonation found sorts landforms, not soil: a Stable Upland Zone where
summer "temperatures are <−10° C" (Marchant & Head 2007, as quoted by
Salvatore & Levy 2021). No source gives the amount of liquid water, the
number of thawed days or hours, the temperature or the age below which
the ground stays regolith (study 50 § 3.4, #1005).

### Salt in closed basins

Where a basin has no outlet to the sea, its water leaves only by
evaporation and leaves its salts behind. "Global endorheic basins ...
cover a fifth of the Earth's land surface" (Wang et al. 2018), 32.67
million km². Barnes, Lehman & Mulla (2014) find such basins on a
height grid by flooding it "inwards from their edges using a priority
queue": what fills without reaching the edge (here, the sea) is closed.

Whether the basin holds a lake or a dry salt flat (a playa) is a water
balance. Huybers, Rupper & Roe (2015) feed a closed lake with the rain
on its basin, of which a share α runs in ("For the GSL an alpha of
0.13"), and drain it by evaporation E from its surface. With $A_L$ the
lake's area, $A_B$ the basin's and P the precipitation, a steady lake
balances inflow, its own rain and its evaporation (derived in study 50
from Huybers et al.'s balance):

$$
\alpha P (A_B - A_L) + P A_L = E A_L
$$

The map knows the inflow without α: the runoff of Budyko's curve,
routed down to the basin's floor ([How does water find its way to the
sea?](rivers-and-lakes.md)), less the runoff of the cells the lake
covers, whose rain the balance counts as $P A_L$. With $Q_{in}$ that
inflow in place of $\alpha P (A_B - A_L)$, and $P$ and $E$ those of the
lake's cells, the balance $Q_{in} + P A_L = E A_L$ gives the lake

$$
A_L = \frac{Q_{in}}{E - P}
$$

**In words.** The more water flows in, the larger the lake; the
stronger the evaporation against the rain on the lake, the smaller.
When evaporation is no more than the rain ($E \le P$) no lake can
balance its inflow: the water spills over the rim and the basin is not
closed after all. Past that, the lake shrinks towards a salt flat as
evaporation grows.

**Orders of magnitude.** In the western United States, salt pans and
playas cover 10 400 km² of an endorheic region of 699 000 km², 1.5 %
(measured in study 101 on the map of Safaee & Wang 2020).

**Where a playa stands.** A playa is "dry for over 75% of the time"
(Briere 2000, quoted by Arche 2008): the floor of a basin too dry for a
lake, not the shore of one. Crossed with 38 years of satellite water
maps (Pekel et al. 2016), 73 of the 85 playas of 10 km² or more in that
region lie more than 5 km from any lake of 10 km² or more. A closed
lake also bares salt when it shrinks: the Great Salt Lake covered
2 500 km² in 1963 and 6 200 km² in 1987 (Huybers, Rupper & Roe 2015),
and most of the salt found on such shores is around that one
lake (study 101).

### Sand

Dunes need sand-sized grains, wind strong enough to lift them, and a
dry, bare surface (Kok et al. 2012; Lancaster 2023). "The majority of
desert dunes (>95%) occur in accumulations known as sand seas or ergs"
(Lancaster 2023). Without a wind field the map cannot place them; the
climatic index of dune mobility also needs the wind, and its test found
it "a relatively poor predictor of the magnitude of actual sand
transport on a year-to-year basis" (Lancaster & Helm 2000).
Sand is issue #924.

### Plants against cold

The Circumpolar Arctic Vegetation Map (Walker et al. 2005, Table 1)
sorts the tundra into five subzones by the summer warmth index (SWI), the
"Sum of mean monthly temperatures greater than 0°C":

| Subzone | SWI (°C month) | Cover of vascular plants (Table 1) |
| --- | --- | --- |
| A | < 6 | "<5%", mosses and lichens up to 40 % |
| B | 6-9 | "5-25%" |
| C | 9-12 | "5-50%" |
| D | 12-20 | "50-80%" |
| E | 20-35 | "80-100%", "closed canopy" |

**In words.** Below about 6 °C months of summer warmth, the ground is
almost bare; above 35, cold no longer limits the cover.

### Plants against drought

Aridity is measured by the aridity index $AI = P / PET$, the year's
precipitation over the year's potential evaporation, the water the air
could take from a wet surface. The map computes PET with the climate
engine's own evaporation law
([Where does the rain fall?](precipitation.md), study 44 § 1; Siler,
Roe, Armour & Feldl 2018, Eqs. 10–13), at each cell and season step:

$$
PET = \sum_{\text{12 steps}} \min\!\Big(\eta(T, p_s)\,\frac{A}{L(T)},\;
E_{max}(T)\Big)\,\Delta t,
\qquad \eta = \frac{1}{1 + \beta_0},\quad
\beta_0 = \frac{c_p}{\alpha L q^*}
$$

with $T$ the cell's step temperature, $p_s$ the surface pressure and
the planet's dry air, $L$ the latent heat of vapour over the stable
condensate, $\Delta t$ the step's length, and $A$ the energy available
at the surface that the timeline publishes per band and step
(`ZonalWater::available`), read between band centres as the rain is.
$\eta A$ is already a Penman-type potential: $A$ carries Siler's wind
term $\kappa$, so no Priestley–Taylor factor goes on top (issue 933).
1 kg m⁻² of water is 1 mm.

**The cap.** $E_{max}$ is the bulk formula of the wind,
$\rho_a V [q^*(T + \Delta T) - RH\,q^*(T)]$ (Siler, Roe, Armour &
Feldl 2018, Eq. 2; `evaporation_limit`), the limit the water cycle puts
on its own $E$ since issue 937 ([The evaporation limit at low
pressure](precipitation.md#the-evaporation-limit-at-low-pressure)): the
same function and constants, so the map's PET and the engine's $E$ take
the same `min`. It binds where the air is cold for its $A$, on Earth
too: at 1 atm of Earth's dry air, $E_{max}$ is under $\eta A / L$ up to
261 K at $A$ = 50 W m⁻², 283.5 K at 100 and 301.5 K at 200 (never at
10); at 600 Pa, up to the frost point from $A$ = 50 W m⁻². In the last
kelvin under the edge $T_e$ (below) it falls with $T$, as $RH\,q^*(T)$
nears 1: 1.61 then 1.21 mm a day at 600 Pa, the bulk formula's own
shape.

**Why not Thornthwaite.** The map first used Thornthwaite's (1948)
temperature formula with Willmott et al.'s (1985) hot branch. That
branch leaves its data: Thornthwaite & Mather's (1957, Table 5) hot
relation stops at 38.0 °C, and Willmott's quadratic (32.24 in the 1984
manuscript) peaks at 37.49 °C and turns negative at 58.4 °C, which hot
water worlds reach. Thornthwaite also underestimates PET in arid
climates: its aridity index is 0.169 too high at non-humid stations
against the ASCE-standardized Penman–Monteith (formerly FAO-56)
(Aschonitis et al. 2022, Table 2). The
engine law rises with temperature, is capped by the energy, and reads
the pressure.

**Domain.** $\eta$ is defined while water can stay at the surface,
$e_s < p_s$. Its edge is the temperature $T_e(p_s)$ where the engine's
own saturation curve reaches $p_s$: the boiling point at and above
water's triple-point pressure (611.657 Pa), the frost point under it
(the curve over ice). At the edge $q^* = \mu e_s / (p_s - (1 - \mu)
e_s)$ tends to 1, not to infinity, so $\eta$ tends to $\eta_e = 1/(1 +
c_p / (\alpha L))$ with $\alpha$, $L$, $c_p$ at $T_e$ ($L$ of
sublimation on the frost branch): about 0.9877 at 1 atm of Earth's dry
air, the closed form with IAPWS's slope of the saturation curve at the
normal boiling point. Above $T_e$, $\eta$ holds $\eta_e$ and $L$ stays
$L(T)$. This rule is a choice made by the main
session on 2026-12-04, not a decision of the user (study 50, decision
11). $E_{max}$ has no value above $T_e$ either: it holds its edge value
$E_e = \rho_a(T_e)\,V\,(1 - RH)$, its limit from below (both
humidities reach $q^* = 1$; `evaporation_limit_at_edge`), so PET is
continuous. Without it PET would jump at $T_e$ wherever the cap binds
under it: ×2.5 at 600 Pa (1.21 to 3.03 mm a day at $A$ = 100 W m⁻²).
This rule is the user's decision of 2026-12-05 (study 50). Both rules
depart from the engine's own $E$, which stops at $e_s \ge p_s$ (study
44, O6): a thin air over a frozen sea still has a PET. Both edge values
are computed once per world, as one `Edge`. Only a step temperature
that is not finite is an error (`world.surface.not-finite`).

**$A$ at the poles.** Poleward of the outermost band centres the
interpolation extrapolates linearly and can dip below 0 in polar night;
$A$ is held at 0 there (a definition: the timeline's $A$ is never
negative), as the fit below did.

No published global law of vegetation cover against aridity was found.
Berdugo et al. (2020) report "abrupt decays in ... plant cover ... at
aridity values of ... 0.8", an AI of 0.2, without cover values;
Sankaran et al. (2005) bound the woody cover of African savannas only.
So the project fitted one (study 50, § 4.2): on 359 881 cells of
10′ (crops under 20 %, warm enough that cold does not limit), the
vegetated share of the dry, snow-free, unbuilt ground from the
Copernicus 100 m land cover of 2019 (Buchhorn et al. 2020), against AI
from WorldClim 2.1's monthly normals (Fick & Hijmans 2017) and the
engine's PET above, capped. Earth's $A$ for the fit is the engine's
share 0.579 (`AVAILABLE_SHARE` since issue 937) of the sunlight
absorbed at the top of the atmosphere observed by CERES EBAF-TOA
Ed4.2.1 (Loeb et al. 2018), 2001–2024, per band of the
engine's 36 and calendar month; $p_s$ is 1 atm everywhere. The median
of each of 26 log bins of AI follows

$$
f_w = \frac{1}{1 + (AI / 0.135)^{-4.23}}
$$

with a root-mean-square error of 0.039 over the bins ($R^2$ = 0.991),
refit on 2026-12-05 when the PET took the bulk limit and the share
0.579. It was not refitted when the share became 0.578 on
[the CIPM air](radiative-transfer.md#earths-reference-air)
of #1229: Earth's $A$ fell by 0.17 % and $\eta$ rose by under 0.15 %,
so every AI moves by under 0.32 %, inside half the last digit of 0.135
(0.37 %), and a common factor leaves the slope as it is. The same data
gave the earlier fits:

| PET | AI at half cover | Slope | RMSE | $R^2$ | Bin medians cross 0.05 / 0.5 / 0.9 at AI |
| --- | --- | --- | --- | --- | --- |
| Engine, $\min(\eta A / L, E_{max})$, share 0.579 | 0.135 | 4.23 | 0.039 | 0.991 | 0.075 / 0.132 / 0.253 |
| Engine, $\eta A / L$, share 0.579 | 0.1285 | 4.35 | 0.046 | 0.987 | 0.071 / 0.128 / 0.237 |
| Engine, $\eta A / L$, share 0.500 | 0.148 | 4.19 | 0.046 | 0.988 | 0.081 / 0.147 / 0.274 |
| Thornthwaite–Willmott | 0.157 | 4.06 | 0.051 | 0.985 | 0.083 / 0.160 / 0.306 |

The annual PET of the fit's cells is 304, 432, 987, 1562 and 1767 mm
at the 5th, 25th, 50th, 75th and 95th percentiles (uncapped at the
share 0.500: 365, 519, 1060, 1444 and 1548; Thornthwaite: 420, 500,
799, 1306 and 1653). The limit is under $\eta A / L$ in 58 % of the
month-cells of the land, mostly cold ones.

**In words.** Half the ground is covered at AI ≈ 0.13, nine tenths at
AI ≈ 0.25; below AI ≈ 0.075 hardly anything grows. These are where the
bin medians cross (study 50, § 4.2); the law itself gives 0.48 at
AI 0.132, 0.93 at AI 0.253 and 0.08 at AI 0.075.

**Orders of magnitude.** The transition is sharp: the median goes from
near 0 at AI 0.075 to 0.9 at AI 0.25. Within one bin the cells still
differ a lot: the law is the typical land, not one place. The fit, its
figure and the scripts that reproduce it are in study 50.

**Limits of the PET.** No advection or vapour-pressure-deficit term:
the dry air of a hot desert adds nothing, so hot deserts are capped near
1770 mm a year, the 95th percentile of the fit's cells (they stay in the
bins where $f_w \approx 0$). The fit used CERES's observed $A$, not the
engine's own $A$ for a reference Earth: they agree in the global mean
but not band by band ("Earth's A against CERES" below). CERES covers
2001–2024 and WorldClim 1970–2000. A cell whose PET is 0 reads as
fully watered ($AI = \infty$, $f_w = 1$): with the bulk limit above 0
this does not happen, and no Earth cell of the fit had it.
$p_s$ is uniform over the map: the pressure does not fall with height.

### When land turned green

Plants came onto land late: "the origin of crown embryophytes is dated
to 515.1 Ma to 470.0 Ma", and the first certain land-plant fossil,
Cooksonia, has a "minimum age of 426.9 Ma" (Morris et al. 2018). Before
them, life on land was microbial; eukaryotes lived in "freshwater
aquatic and subaerially exposed habitats" 1.2 to 1.0 billion years ago
(Strother et al. 2011). Today crusts of lichens and algae "cover 12% of
Earth's land surface" (Rodriguez-Caballero et al. 2018). No source was
found for how much land the early crusts covered.

### What we do not know

- **How long snow lies, on a monthly model.** No monthly snow model
  validated on the duration of cover was found.
- **How fast ice sublimates in still air.** The few measurements on
  pure ice are 4 to 6 times above the free-convection law; no annual
  snowfall per m² on Mars was found.
- **When bare rock turns to regolith.** No age below which bare rock
  dominates was found, on any body.
- **How much liquid water makes soil.** No amount of water, number of
  thawed days or hours, temperature or age was found that turns
  regolith into soil; ground that never thaws for a day is still
  called soil.
- **How much of a closed basin is salt.** No global area of playas, and
  no general factor from a closed lake's mean area to its largest.
- **Whether other life follows Earth's limits.** Both vegetation limits
  are Earth's plants.

## Calibrations

Each value below was fitted or chosen by the project because no
published value was found; its `Calibration:` doc comment points here
(study 50, § 6).

1. **Young lava age, 0.75 Gyr** (`science::surface::YOUNG_LAVA`).
   Fitted against nothing: it is Venus's mean surface age (Schaber et
   al. 1992, McKinnon et al. 1997, quoted by Kane et al. 2019), the one
   resurfacing age found. Searched: Bart 2025 (no law, no data under
   2 Gyr), Joulaud et al. (no age correlation on Mercury), Fassett et
   al. (a poster), lunar growth rates (search summaries only); Shoemaker,
   Hörz, Quaide & Oberbeck and McKay were not obtained. Not found: an
   age below which bare rock dominates, on any body.
2. **The rock placement order** (`world::surface::rock`). Where young
   lava lies on a body is chosen, not measured: nearest the cones, the
   highest cone first, then the highest ground. No study was made of
   where young flows lie on a body: the order is a choice that puts the
   lava next to the cones W2 raised.
3. **The young-lava share of the land** (`world::surface::rock`). The
   planet gives the share of its *surface* that is young lava (the
   units younger than the age above); the map applies it to the land
   cells, as if the unit spread evenly between land and sea. Nothing
   was found on how lava splits between land and sea.
4. **Withdrawn: the runoff share, α = 0.13** (world engine 21, #408).
   It was the Great Salt Lake's value in Huybers, Rupper & Roe (2015),
   used for every basin; the lake's inflow is now the routed runoff of
   Fu's curve ([Salt in closed basins](#salt-in-closed-basins)).
5. **The CAVM midpoints** (`science::surface::COLD_POINTS`), chosen by us: the middle
   of each subzone's SWI range (3, 7.5, 10.5, 16, 27.5) against the
   middle of its vascular cover range (0.025, 0.15, 0.275, 0.65, 0.9),
   with 0 at SWI 0 and 1 at 35. Searched: Walker et al. 2003 (LAI,
   NDVI and phytomass against SWI, no cover), Raynolds et al. 2006
   (NDVI per subzone, phytomass), Raynolds et al. 2008 (paywalled, not
   read). Not found: a continuous relation of vascular cover to SWI.
6. **The water-limit law** ($f_w$: `AI_HALF` = 0.135 and `AI_SLOPE` =
   4.23 in `science::surface::vegetation`): fitted by the project on the
   Copernicus land cover and WorldClim, with AI from the engine's PET
   capped by the bulk limit and Earth's $A$ from CERES EBAF-TOA Ed4.2.1
   × 0.579, least squares on the medians of 26 log bins, as described
   in [Plants against drought](#plants-against-drought) (refit on
   2026-12-05, the user's decision, from 0.148 and 4.19 uncapped at the
   share 0.500; on 2026-12-04, issue 933, from 0.157 and 4.06 with
   Thornthwaite's PET).
   Searched: Berdugo
   et al. 2020 and 2022, Sankaran et al. 2005, Good & Caylor 2011,
   Hirota et al. 2011, Staver et al. 2011, Donohue's foliage-cover
   equation, Eagleson. Not found: a global law of cover against
   aridity.

7. **Soil at a season step's mean** (`world::surface::layers`, #992).
   Soil needs one season step whose mean is above 0 °C (the melting
   point, a definition); taking it on the step's mean rather than on
   warm days is chosen. Searched: Levy 2021, Hopkins et al. 2006,
   Goordial et al. 2016 (University Valley, no degree day above 0 °C,
   is soil), Kounaves et al. 2010, Salvatore & Levy 2021, Amundson et
   al. 2008 and Certini et al. 2020 (abstracts). Not found: an amount
   of liquid water, a number of thawed days, a temperature or an age
   that turns regolith into soil (#1005 kept this calibration: no line
   the engine can read was found).

The melt rate, c = 0.22 mm °C⁻² day⁻¹ (`science::surface::MELT_RATE`),
is not in this list: it is a published value, the regional calibration
of Bartolini et al. (2011) over 39 basins, chosen by the user on
2026-12-03 over the reference case's 0.7 (the paper's calibration is
smaller because its time scale is monthly). The paper validates on
runoff, not on how long the snow lies.

## In the app

The rules W4b (#862) implements, decided on 2026-12-02 to 2026-12-05
(study 50, § 8; the edge rule of $\eta$ in "Plants against drought" is
the main session's choice, the edge value of the limit the user's).
The map stores four fields, laid by `world::surface::layers` (world
engine 13):

| Field | Code | Values | Stored |
| --- | --- | --- | --- |
| Surface liquid | `surface.liquid` | 0 land, 1 water, 2 hydrocarbons, 3 nitrogen, 4 lava, on the sea and the lakes | exact |
| Seasonal snow | `surface.snow-season` | days a year | exact |
| Surface material | `surface.material` | 0 liquid (the sea, a lake without salt), 1 ice, 2 regolith, 3 rock, 4 soil, 5 salt, 6 sand | exact |
| Terrain | `surface.terrain` | how the ground was last renewed: 1 formation, 2 plates, 3 episodic, 4 heat-pipe, 5 ice-lid, 6 liquid-cycle, 7 volatile-ice, 8 tidal-episode; only with a past tidal episode, so 5 and 8 (see [impact-craters.md](impact-craters.md)) | exact |
| Vegetation | `surface.vegetation` | cover, 0 to 1 | 16 bits over 0 to 1 |

The notes (`world.surface.no-plants`, `world.surface.no-outlet`) are in
the world crate's error codes.
Sea cells hold 0 in the snow and vegetation fields and 0 in the
material. Lake cells hold 0 in the vegetation; they keep the snow days
of their climate, as lake ice holds snow. The layers read the map's
season steps, which the map still has when a step temperature leaves
the stored range (a Venus-like world): the climate fields are then
dropped, and the liquid and the
material are still stored, with the snow and the vegetation when the
keyframe has a water cycle. A body with no zonal climate has no steps:
it stores the liquid only.

### Surface liquid

The map stores, on each sea and lake cell, what fills the sea: water,
hydrocarbons, nitrogen or lava, the planet's `SurfaceLiquid.kind`; land
cells store 0. The lakes are those of [Where a lake
stands](rivers-and-lakes.md#where-a-lake-stands) (#1298).

### Seasonal snow

The map stores the number of days the ground holds snow over the window
max(year, 365.25 days), as W4a's warm season: a short year is repeated
over one Earth year, a long year counted whole, so a long orbit's
snow season counts its days over the orbit. The pack is stepped through the
twelve steps with Bartolini et al.'s equations (the logistic spread of
daily temperature within a step), c = 0.22 mm °C⁻² day⁻¹ and σ = 3 °C
(their regional calibration, decided by the user on 2026-12-03 over the
reference case's 0.7), over a two-year spin-up. The pack loses its
melt plus its sublimation in a step (study 50 § 2.5, "Snow that turns to
vapour" above), at most the pack. A step counts as under snow for
its whole length while a pack remains at its end; when the pack empties
within it, for the share min(1, (pack at its start + its snowfall) / its
loss), the loss being its potential melt plus its sublimation, and 0
when the sublimation is unbounded (the page's rule, a definition).
Only water snow is counted, so a world without a water cycle has no
snow layer. A cell whose pack is never emptied by melt and sublimation
is not seasonal snow: its material is ice. Ohmura et al. (1992)'s
equilibrium line is the check of where that ice begins, not a second
rule. CO₂ frost, as on Mars, waits for #818.

### Material

The map stores one material per cell, the dominant one:

- **ice** where the snowpack is never emptied by its melt and its
  sublimation (world engine 12), and on all the bare land of a body
  whose crust is ice, an icy moon's or an ice world's (world engine 47,
  #1604, study 115 of the Wiki), unless a liquid cycle renews its surface,
  as Titan's: its ice is then the climate's;
- **rock** where lava renewed the ground more recently than 0.75 Gyr,
  Venus's mean surface age, a calibration (no source gives one). The
  share of the surface that is young lava comes from the planet and is
  applied to the land cells, and the
  rock is placed on the cells nearest the volcanic cones, highest cone
  first (on a body with no cone, the highest ground): a calibration
  too;
- **regolith** on a rocky body with no atmosphere, or an atmosphere without a
  water cycle (a world whose only liquid cycle is another liquid's, as
  a methane one, gets regolith too), and under a water cycle on land
  whose every season step is at or below 0 °C (its summer warmth index is 0,
  world engine 13);
- **salt** in closed basins: the basins are found by priority-flood
  filling of the height grid with the sea as sink (Barnes et al. 2014).
  Each hollow of a floor holds its own lake, which floods from its pit
  through its neighbours, lowest first, and a cell joins while the lake
  of area $A_L = Q_{in}/(E - P)$ given above still covers the cells
  flooded so far, or while $E \le P$ over them (the lake must still
  grow). A hollow whose flood reaches its outlet is full: it spills into
  its neighbours and gets no salt, and full neighbours merge into one
  lake; a basin whose top is full overflows and gets no salt. The other
  lakes are closed: their cells are salt, the lake's bed, with the
  lake's liquid over them in `surface.liquid` (world engines 22, 23 and
  27, #1298, #1302, #1313; [Where a lake
  stands](rivers-and-lakes.md#where-a-lake-stands)). A hollow that
  receives water, but too little for its lake to cover even its lowest
  cell, has a playa on that cell: salt with no liquid over it, the
  `salt flat` of the [biomes](biomes.md#in-the-app) (#1317, world
  engine 34, study 101). $Q_{in}$ is the runoff of Fu's curve routed to
  the lake, the overflow of the basins and hollows above included, by
  the routing of [How does water find its way to the
  sea?](rivers-and-lakes.md) (world engine 21), less the runoff of the
  cells flooded; E is the potential evaporation of [Plants against
  drought](#plants-against-drought) (the vegetation's, the same annual
  value per cell) and P the precipitation, both averaged over the
  cells flooded by area;
- **soil** on the rest of the land of a world with a water cycle: land
  with at least one season step above 0 °C, where liquid water can
  weather the ground. It reads the summer warmth index the vegetation
  reads, so the cold limit of the plants is 0 wherever the ground is
  regolith for want of a thawed step (where it is for want of liquid
  water, there are no plants: a modern biosphere needs a water sea).

Ice has the first claim, then salt, then rock, except on a lake
without salt (an overflowing depression, a full hollow spilling into
its neighbour, or a lake of a world without a balance), whose material
is 0 like the sea's, ice or not; a world with no water
cycle has neither salt nor snow, and its ice, unless its crust is ice,
is the land inside the
edge of the climate's ice sheets: as far as its water reaches, at the
coldest end of the profile, not the whole region under the ice line
(world engine 15, #1018; "Where the reach puts the ice" in
[planet-atmospheres.md](planet-atmospheres.md), study 60 of the Wiki).

Soil and salt need liquid water at the surface. Below water's
triple-point pressure, 611.657 Pa (IAPWS R10-06(2009), Table 1;
`science::water::TRIPLE_POINT_PRESSURE`), there is none at any
temperature: ice turns straight to vapour. The system engine publishes
whether liquid water can stand at the surface
(`planet.water.can-be-liquid`, from the same law as the surface liquid:
the boiling point exists at that pressure), and where it cannot the map
lays neither soil nor salt and finds no closed lake: the ground is
ice where the crust is ice, else regolith, or rock where young lava claims it
(world engine 14, issue #1011; study 50 § 3.7). The snowpack, the ice and the
water cycle stay: on such a world the cycle stands for sublimation and
deposition, as on Mars ([Where it runs](precipitation.md#where-it-runs)), and
the pack's melt has no effect of its own, since its sublimation is unbounded
from the frost point, under 0 °C there ([Snow that turns to
vapour](#snow-that-turns-to-vapour)).

A code is reserved for sand (#924).

### Vegetation

Only on a world whose biosphere has reached the Modern stage (from
4.0 Gyr, `science::life::MODERN_OXYGEN_AFTER_GYR`), the map stores the
share of each land cell plants cover, 0 to 1 (`vegetation_cover`):

$$
f = \min(f_w, f_c)
$$

- $f_w$ is the fitted law above, AI from the engine's PET as in the
  fit. Above
  AI ≈ 3 the Earth data dip (cold, high cells) but the law keeps rising
  to 1.
- $f_c$ runs straight between the middles of the CAVM subzones:

| SWI (°C month) | 0 | 3 | 7.5 | 10.5 | 16 | 27.5 | 35 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| $f_c$ | 0 | 0.025 | 0.15 | 0.275 | 0.65 | 0.9 | 1 |

and is 1 beyond SWI = 35. The middles are a calibration. Vegetation is
0 on the sea, on the lakes, on ice and on salt, and is kept on bare rock (the cover
is the climate's limit, not a reading of the material). On a year that
is not Earth's, SWI is counted like W4a's warm season
([The growing season as a duration](climate-classes.md#the-growing-season-as-a-duration)):
over a window of max(P, 365.25 days), so each step's warmth counts for
max(P, 365.25 d)/12 of time, in months of 30.4375 days. A short year is
repeated over one Earth year; a long year is counted whole; on Earth
nothing changes.

### Where it departs from the science

- **No dark ice.** A crust of ice shows as ice everywhere. Callisto and
  Ganymede's dark third, whose ice hides under a dark cover, come out too
  bright. Spencer (1987) models how fast the cover forms, and the climate has a
  calibrated law of its share ([Icy albedo from surface
  age](planet-atmospheres.md), #560). Neither is in the map, which
  places Ganymede's two terrains (`surface.terrain`) but lays both as ice
  (#1607).
- **Plants arrive early.** Modern starts at 4.0 Gyr, about 570 million
  years ago on Earth's clock, while land plants came 515 to 470 million
  years ago. A world just past 4.0 Gyr is green before Earth was.
- **Earth's PET on another planet.** A year is read as 12 steps of
  P/12, and $A$ keeps Earth's ratio of available energy to absorbed
  sunlight (study 44 § 1); $f_w$ is fitted on Earth's $A$ from CERES,
  not on the engine's own reference Earth, whose $A$ is 23 % lower at
  the equator and up to 32 % higher in the middle latitudes ("Earth's
  A against CERES").
- **No crusts.** Microbial and lichen crusts are not mapped, at any
  stage.
- **Evaporation of a basin.** The map has no evaporation of open water
  per cell, so a basin's E is its potential evaporation, without the
  advection a desert lake gets: hot basins evaporate less than a real
  lake would, which gives larger lakes and fewer playas.
- **Playas are single cells, never beside a lake.** A playa is the
  lowest cell of its hollow, whatever its water: no flat spreads over
  several cells, a hollow with very little water still marks a whole
  cell, and about a third of them hold water over more than a quarter of
  their cell, too wet for Briere's playa (his playa lake). The salt a
  closed lake bares in its dry years is not drawn: how far a lake moves
  depends on the shape of its shores, finer than a cell. On the oracle's `earth-like`
  worlds at 15 km (seeds 1 to 8, world engine 33's lakes) playas cover
  0.64 % of the closed catchments in the median, and 1.5 to 2.1 % on
  three dry `super-earth` ones; in the western United States 0.24 to
  0.46 % of cells of that size are mostly salt (study 101).
- **Moss counts on one side.** The land cover behind $f_w$ counts moss
  and lichen as vegetation; CAVM's cover is vascular plants. The fit
  keeps only cells too warm for that to matter.
- **Sublimation in still, dry air.** The table has no wind and no
  diurnal cycle, which make a real pack lose more, and a dry far field,
  which makes it lose more than a real pack near the frost point (about
  a fifth at 210 K on Mars, and a loss near 198 K where real ice is in
  balance; study 50 § 2.5). So a cold dry world's ice share is bounded
  neither way.
- **Sublimation outside its data.** Burgess's H₂O-N₂ fit covers 150 to
  2000 K and his H₂O-CO₂ fit 250 to 2000 K; the table reaches −150 °C
  (123 K), so both are extrapolated below them. Neufeld et al.'s
  collision integral is fitted for 0.3 ≤ T\* ≤ 100 and used beyond it
  (NH₃ at 123 K has T\* ≈ 0.22). Below about 10 Pa the mean free path
  nears the boundary layer's scale and the continuum laws fail; above a
  few tens of bars the gases are dense and the dilute-gas viscosity and
  diffusivity no longer hold. The table uses the laws there as they
  are.
- **Soil at the monthly mean.** Soil needs one season step whose mean
  is above 0 °C, a calibration: a cell whose monthly mean stays below
  0 °C can still thaw on warm days (Hopkins et al. 2006), and University
  Valley, with no degree day above 0 °C and its ground above 0 °C for
  under 80 hours a year, is soil (Goordial et al. 2016). Such cells are
  regolith on the map: the engine has no diurnal range to see those
  hours, and no source gives a colder line to read instead.
- **Earth's present.** $f_w$ is fitted on today's vegetation, under
  1970-2000 climate normals, with some farmland left in.
- **No variability under the cell.** A cell's pack has one climate
  year, with no year-to-year spread and no wind or relief below the
  cell, which blur a real snow line. Where the yearly snowfall nearly
  balances the loss, as on cold dry worlds whose pack only sublimates
  slowly, a small change of the rain moves the snow season by weeks,
  and a cell whose pack gains a trace each year turns to perennial ice
  (the whole year). This is the balance's own sensitivity, not a step
  of the method: when the wind band round the Hadley edge changed
  (#997), the rain of the two bands it touches moved slightly and a
  Mars-like's snow season moved by a median of 0.04 day, at most
  33 days, outside the band itself.

### The Earth check

The tier-3 census prints the reference earth-like worlds' values next to
Earth's, with no tolerance:

| Quantity | Earth | Source |
| --- | --- | --- |
| Perennial ice, share of land | 12.5 % | Bamber et al. 2018, as cited |
| Northern Hemisphere snow extent in January | 46.6 million km² (47.24 for 1991-2020) | Robinson (1993); Rutgers Global Snow Lab, the study's mean |
| Vegetated share of dry ground, SWI > 35, crops ≤ 20 % | 0.786 | study 50, § 7 |
| Vegetated share of dry ground, SWI ≤ 35 | 0.736 | study 50, § 7 |
| Closed basins, share of land (basins that overflow or spill excluded; the census prints the share of all depressions apart) | a fifth (32.67 million km²); 23.7 % by the map's own measure on Earth's relief at 15 km, the Black Sea and the Baltic as sea, the figure the census prints | Wang et al. 2018; Wiki study 116, § 11 |
| Natural lakes of 10 ha and more, share of land | 1.8 % (2.67 million km²) | Messager et al. 2016 (HydroLAKES) |
| Global mean annual available energy $A$ | 139.6 W m⁻² (0.578 × 241.6) | CERES EBAF-TOA Ed4.2.1, Loeb et al. 2018 |

### Earth's A against CERES

The earth-like worlds of the census are generated planets, not Earth.
The tier-3 test `the_reference_earth_available_energy_against_ceres`
(`crates/system/src/planet/ceres_tests.rs`, issue 935) runs
the living reference Earth instead (1 au, $e$ = 0.0167, 23.44° of
tilt, its perihelion at Earth's 282.9° from the spring equinox,
the NASA Earth fact sheet's 102.947° seen from the Sun) and
prints its $A$ and its absorbed sunlight per band and season step next
to CERES EBAF-TOA Ed4.2.1, 2001–2024, taken per band and step as
study 50 takes it per band and month. It gates only the global annual
$A$, within 2 %.

| | Engine | CERES |
| --- | --- | --- |
| Global annual absorbed sunlight | 240.2 W m⁻² | 241.6 W m⁻² |
| Global annual $A$ (share 0.578) | 138.8 W m⁻² | 139.6 W m⁻² |
| Absorbed, tropics (to 14.5°) | 290–299 W m⁻² | 306–322 W m⁻² |
| Absorbed, bands centred 44° to 59° | 172–224 W m⁻² | 130–206 W m⁻² |
| $A$ at the equator | 142 W m⁻² | 185–187 W m⁻² |
| $A$, band inside the Hadley edge (28°) | 182 W m⁻² | 158–163 W m⁻² |

The global means agree within 1 %, and so does each step's global mean
(within 5.3 W m⁻² of absorbed sunlight): the year and its phase are right.
Two things move the bands:

- **The albedo has no latitude shape** but the ice step (issue 801).
  The engine's tropics are brighter than Earth's, by 9 to 24 W m⁻² of
  absorbed sunlight, and its middle latitudes darker, by 18 to 42 W m⁻²
  in the bands centred 44° to 59°, where Earth's storm-track clouds
  sit. The engine's
  two hemispheres are the same; CERES's south is brighter to about
  40° and its north poleward of about 50°.
- **The ocean's transport inside the Hadley cell** (study 53) takes
  31 W m⁻² from $A$ at the equator and gives 27 W m⁻² in the band just
  inside the cell's edge (28°; the edge is at 30.1°). The fit's $A$
  from CERES has no such term.

So $f_w$, fitted on CERES's $A$, reads an $A$ about 23 % lower at the
equator and 11 to 15 % higher at the cell's edge on a generated
Earth, and 9 to 32 % higher in the bands centred 44° to 59°.

Decision (issue 935, 2026-12-07): $f_w$ stays fitted on CERES's $A$.
The band gaps of the absorbed sunlight are the energy balance's to
close, through the albedo's latitude shape (issue 801); the ocean term
the fit's $A$ lacks is left to issue 1067.

### The Mars-like check

The Mars-like bodies snow 0.2 to 150 mm of water a year, which is 20 to
10⁴ times the seasonal frost of tens to hundreds of µm on Mars
(issue #983). Measured seed by seed in
[study 50 § 2.6](https://github.com/cyboooooorg/map-generator/wiki/50-surface-layers#26-snowfall-on-the-mars-like-bodies-issue-983),
that excess comes from comparing them with the wrong planet:

- **They are not Mars.** The archetype spans 0.7 kPa to 2.9 bar and
  188 to 263 K. Most of them are covered by sea or ice, while Mars's
  surface is dry, with ice exposed only on its caps. A GCM fitted to
  Viking moves 1.5 × 10¹⁵ g of water a year between the hemispheres,
  out of a vapour load of 1 to 2 × 10¹⁵ g (Richardson & Wilson 2002,
  pp. 7-11 and 7-2): about 10 µm over the globe (derived).
- **Their snow is their own evaporation.** In every band P/E is 1.00
  within 2 %. The meridional transport was almost nil because the
  planets kept a primordial spin of 1.4 to 7 h (#953). The same lack of
  transport left the coldest band of the thick, mild seeds (5 and 6)
  and of seed 1 with a quarter of the law or less; seed 6, the wettest,
  got a hundredth.
- **Against Earth's cold end, they are not too snowy.** The
  accumulation of the Antarctic interior follows the ice saturation
  pressure at the top of the inversion, $T_f = 0.67\,T_s + 88.9$ K
  (Jouzel & Merlivat 1984, as quoted by Fortuin & Oerlemans 1990,
  p. 80). Anchored on Dome C's 25 mm a year at −54.5 °C (Stenni et al.
  2016) and scaled by the ice saturation pressure of IAPWS R14-08
  (`science::water::sublimation_pressure`), on the twelve seeds of the
  #979 oracle the engine's snowfall is 0.09 to 1.4 times the law in the
  band containing 47.5°, and 0.01 to 6.7 times in the coldest band.

These numbers date from the study. Since then an asked Mars aims at Mars's
pressure (#1079) and has its measured day (#1533): on the same twelve
seeds, at system engine 117, it has 0.006 bar and 215 K, snows 12 to
21 mm a year at 47.5° (1.03 to 1.86 times the law) and 0.9 to 9.7 mm a
year in its coldest band, at 186 K (0.50 to 5.8 times the law): no seed
is starved any more.

The tier-3 census `the_mars_like_snowfall_census` prints that ratio for
each seed, without asserting it: the law is Earth's, for air fed by an
ocean. A supply limit on land evaporation (#824) would lower the
snowfall of the dry seeds 2 to 5 times; it is left to its own issue.

The land those bodies keep free of ice was soil on every seed until
world engine 13. It is now regolith where no season step is above 0 °C.
With their composition pinned (#985, system engine 28; core 0.21
since #1008, engine 29), the twelve seeds have regolith on 76 to 100 % of
their land and soil on 1.8 % at most (seed 9; engine 28: 74 to 100 %,
2.1 %); before #985, seeds 2 and 6 kept soil on about 31 % and 60 %
(study 50 § 3.4). With its measured day (#1533, system engine 117) an
asked Mars has regolith on 96 to 100 % of its land, ice on the rest and
no soil. Legacy has no soil there either: DustPlain and
RockyWaste on 62 to 91 % of the land, Mountain on the rest. The tier-3
census `the_mars_like_material_census` prints each seed's shares of ice,
soil, regolith, rock and salt.

## Sources

- [Wiki study 50: surface layers of the map](https://github.com/cyboooooorg/map-generator/wiki/50-surface-layers).
- [Wiki study 115: the bare ground of icy
  bodies](https://github.com/cyboooooorg/map-generator/wiki/115-bare-ground-of-icy-bodies).
- [Wiki study 101: where the salt flats stand against the closed
  lakes](https://github.com/cyboooooorg/map-generator/wiki/101-playas-and-closed-lakes).
- Amundson, R., et al. (2008). "On the in situ aqueous alteration of
  soils on Mars". *Geochimica et Cosmochimica Acta* 72, 3845.
  [USGS record](https://www.usgs.gov/publications/situ-aqueous-alteration-soils-mars).
  Abstract only.
- Arche, A. (2008). "Some precisions on the use of the term playa in the
  geologic literature". *Journal of Iberian Geology* 34(1), 5-9.
  [Article](https://revistas.ucm.es/index.php/JIGE/article/download/JIGE0808120005A/32753/33914).
- Aschonitis, V., et al. (2022). *Earth System Science Data* 14, 163.
  [Article](https://essd.copernicus.org/articles/14/163/2022/essd-14-163-2022.html).
- Bamber, J. L., et al. (2018), as cited on a page of Cambridge Core.
  [Page](https://www.cambridge.org/core/product/202DD32784F5798505B1CCAB279225E4).
- Barnes, R., Lehman, C., Mulla, D. (2014). *Computers & Geosciences*
  62, 117. [arXiv:1511.04463](https://arxiv.org/abs/1511.04463).
- Bart, G. D. (2025). *The Planetary Science Journal* 6, 36.
  [doi:10.3847/PSJ/ada24e](https://doi.org/10.3847/PSJ/ada24e).
- Bartolini, E., Allamano, P., Laio, F., Claps, P. (2011). *Hydrology
  and Earth System Sciences* 15, 1661.
  [PDF](https://hess.copernicus.org/articles/15/1661/2011/hess-15-1661-2011.pdf).
- Berdugo, M., et al. (2020). *Science*.
  [doi:10.1126/science.aay5958](https://doi.org/10.1126/science.aay5958).
- Blanc, A. (1908). *Journal de Physique Théorique et Appliquée* 7,
  825.
- Briere, P. R. (2000). *Journal of Arid Environments* 45, 1.
  [doi:10.1006/jare.2000.0633](https://doi.org/10.1006/jare.2000.0633).
  Quoted by Arche (2008).
- Buchhorn, M., et al. (2020). Copernicus Global Land Service: Land
  Cover 100m: collection 3: epoch 2019: Globe, V3.0.1.
  [doi:10.5281/zenodo.3939050](https://doi.org/10.5281/zenodo.3939050).
- Burgess, D. R. (2024). NIST Technical Note 2279.
  [doi:10.6028/NIST.TN.2279](https://doi.org/10.6028/NIST.TN.2279).
- Certini, G., et al. (2020). "Disambiguating the soils of Mars".
  *Planetary and Space Science* 186, 104922.
  [doi:10.1016/j.pss.2020.104922](https://doi.org/10.1016/j.pss.2020.104922).
  Abstract only.
- Chittenden, J. D., et al. (2008). *Icarus* 196, 477.
- Dixon, J. L., von Blanckenburg, F. (2012). *Comptes Rendus
  Geoscience* 344, 597.
  [doi:10.1016/j.crte.2012.10.012](https://doi.org/10.1016/j.crte.2012.10.012).
- Douglas, T. A., Mellon, M. T. (2019). *Nature Communications* 10,
  1716. [Article](https://pmc.ncbi.nlm.nih.gov/articles/PMC6461685).
- Fassett, C. I., et al. Conference poster on the depth to bedrock on
  Mars, not peer reviewed.
  [NTRS PDF](https://ntrs.nasa.gov/api/citations/20170012357/downloads/20170012357.pdf).
- Fenghour, A., Wakeham, W. A., Vesovic, V. (1998). *Journal of
  Physical and Chemical Reference Data* 27, 31.
  [doi:10.1063/1.556013](https://doi.org/10.1063/1.556013).
- Fick, S. E., Hijmans, R. J. (2017). *International Journal of
  Climatology*. [doi:10.1002/joc.5086](https://doi.org/10.1002/joc.5086).
- Fortuin, J. P. F., Oerlemans, J. (1990). *Annals of Glaciology* 14,
  78. Read: p. 80, Eq. 1, the inversion temperature after Jouzel &
  Merlivat 1984, and its saturation pressure as the limit of the vapour
  available, after Robin 1977.
- Fuller, E. N., Schettler, P. D., Giddings, J. C. (1966). *Industrial
  & Engineering Chemistry* 58(5), 18.
- Goordial, J., et al. (2016). *The ISME Journal* 10, 1613.
  [PMC4918446](https://pmc.ncbi.nlm.nih.gov/articles/PMC4918446/).
- Hellmann, R. (2019). *Fluid Phase Equilibria* 485, 251.
  [doi:10.1016/j.fluid.2018.11.033](https://doi.org/10.1016/j.fluid.2018.11.033).
- Hopkins, D. W., et al. (2006). *Proceedings of the Royal Society B*
  273, 2687. [PMC1635502](https://pmc.ncbi.nlm.nih.gov/articles/PMC1635502).
- Huybers, K., Rupper, S., Roe, G. H. (2015). *Climate Dynamics*.
  [PDF](https://earthweb.ess.washington.edu/roe/GerardWeb/Publications_files/HuybersRupperRoe_Lakes_ClimDyn15.pdf).
- Ingersoll, A. P. (1970). *Science* 168, 972.
- IAPWS R10-06(2009), Revised Release on the Equation of State 2006
  for H₂O Ice Ih, Table 1: the triple point, 611.657 Pa, as
  `science::water` takes it (`TRIPLE_POINT_PRESSURE`).
- Joulaud, et al. Regolith thickness across the Borealis Planitia
  region of Mercury, CRPG.
  [Page](https://crpg.univ-lorraine.fr/regolith-thickness-across-the-borealis-planitia-region-of-mercury/).
- Kane, S. R., et al. (2019). Venus as a Laboratory for Exoplanetary
  Science. *Journal of Geophysical Research: Planets*.
  [arXiv:1908.02783](https://arxiv.org/abs/1908.02783).
- Kok, J. F., Parteli, E. J. R., Michaels, T. I., Karam, D. B. (2012).
  *Reports on Progress in Physics*.
  [arXiv:1201.4353](https://arxiv.org/abs/1201.4353).
- King, O., Fletcher, L. N. (2022). "Global modelling of Ganymede's
  surface composition: near-IR mapping from VLT/SPHERE".
  [arXiv:2209.01976](https://arxiv.org/abs/2209.01976).
- King, O., Fletcher, L. N., Ligier, N. (2022). "Compositional mapping of
  Europa using MCMC modelling of near-IR VLT/SPHERE and Galileo/NIMS
  observations". [doi:10.3847/PSJ/ac596d](https://doi.org/10.3847/PSJ/ac596d).
- Kounaves, S. P., et al. (2010). *Environmental Science &
  Technology* 44, 2360.
  [doi:10.1021/es9033606](https://doi.org/10.1021/es9033606).
- Lancaster, N. (2023). *Geomorphology of Desert Dunes*. Cambridge
  University Press, ch. 1.
  [Excerpt](https://assets.cambridge.org/97811084/20884/excerpt/9781108420884_excerpt.pdf).
- Lancaster, N., Helm, P. (2000). *Earth Surface Processes and
  Landforms*. [USGS record](https://pubs.usgs.gov/publication/70022901).
- Lemmon, E. W., Jacobsen, R. T. (2004). *International Journal of
  Thermophysics* 25, 21.
  [doi:10.1023/B:IJOT.0000022327.04529.f3](https://doi.org/10.1023/B:IJOT.0000022327.04529.f3).
- Levy, J. (2021). *Antarctic Science* 33, 533.
  [doi:10.1017/S0954102021000341](https://doi.org/10.1017/S0954102021000341).
- Loeb, N. G., et al. (2018). *Journal of Climate* 31, 895.
  [doi:10.1175/JCLI-D-17-0208.1](https://doi.org/10.1175/JCLI-D-17-0208.1).
  Data: CERES EBAF-TOA Ed4.2.1,
  [doi:10.5067/TERRA-AQUA-NOAA20/CERES/EBAF_L3B004.2.1](https://doi.org/10.5067/TERRA-AQUA-NOAA20/CERES/EBAF_L3B004.2.1),
  the obs4MIPs copy (rsdt, rsut).
- Marchant, D. R., Head, J. W. (2007). *Icarus* 192, 187. Not read:
  its zones as quoted by Salvatore & Levy (2021).
- McCabe, G. J., Markstrom, S. L. (2007). USGS Open-File Report
  2007-1088.
  [PDF](https://pubs.usgs.gov/of/2007/1088/pdf/of07-1088_508.pdf).
- Messager, M. L., et al. (2016). *Nature Communications* 7, 13603
  (abstract): HydroLAKES, the lakes' share of the land.
- Morris, J. L., et al. (2018). *PNAS* 115, E2274.
  [doi:10.1073/pnas.1719588115](https://doi.org/10.1073/pnas.1719588115).
- NASA Goddard Space Flight Center. *Earth Fact Sheet*: longitude of
  perihelion 102.947°.
  [nssdc.gsfc.nasa.gov](https://nssdc.gsfc.nasa.gov/planetary/factsheet/earthfact.html).
- Naar, J., et al. (2023). SF2A 2023, 387.
- Neely, A. B., DiBiase, R. A., et al. "Bedrock fracture density
  controls on hillslope erodibility in steep, rocky landscapes".
  Preprint. [NSF PAR](https://par.nsf.gov/servlets/purl/10133074).
- Ohmura, A., Kasser, P., Funk, M. (1992). "Climate at the equilibrium
  line of glaciers". *Journal of Glaciology* 38(130), 397.
  [PDF](https://www.cambridge.org/core/services/aop-cambridge-core/content/view/8DCF1C24E32A6781CC365853535CD16F/S0022143000002276a.pdf/climate-at-the-equilibrium-line-of-glaciers.pdf).
- Pekel, J.-F., et al. (2016). *Nature* 540, 418.
  [doi:10.1038/nature20584](https://doi.org/10.1038/nature20584). Data:
  Global Surface Water 1984-2021, version 1.4.
- Poling, B. E., Prausnitz, J. M., O'Connell, J. P. (2001). *The
  Properties of Gases and Liquids*, 5th ed. McGraw-Hill.
- Richardson, M. I., Wilson, R. J. (2002). *Journal of Geophysical
  Research* 107(E5), 5031.
  [PDF](https://www.gfdl.noaa.gov/bibliography/related_files/richardson0202.pdf).
  Read: pp. 7-2 and 7-11, the vapour load and the water exchanged
  between the hemispheres in a year.
- Robinson, D. A. (1993). *Annals of Glaciology* 17.
  [PDF](https://climate.rutgers.edu/stateclim_v1/robinson_pubs/refereed/Robinson_1993_hemispheric.pdf).
- Rodriguez-Caballero, E., et al. (2018). *Nature Geoscience* 11, 185.
  [doi:10.1038/s41561-018-0072-1](https://doi.org/10.1038/s41561-018-0072-1).
- Rutgers University Global Snow Lab. Monthly area of snow extent.
  [Table](https://climate.rutgers.edu/snowcover/table_area.php?ui_set=1&ui_sort=0).
- Safaee, S., Wang, J. (2020). PANGAEA.
  [doi:10.1594/PANGAEA.913152](https://doi.org/10.1594/PANGAEA.913152).
- Salvatore, M. R., Levy, J. S. (2021). The McMurdo Dry Valleys of
  Antarctica: a geological, environmental, and ecological analog to the
  Martian surface and near surface. Chapter 11, Elsevier.
  [doi:10.1016/B978-0-12-820245-6.00011-2](https://doi.org/10.1016/B978-0-12-820245-6.00011-2).
- Sankaran, M., et al. (2005). *Nature* 438, 846.
  [PDF](https://researchspace.csir.co.za/bitstream/handle/10204/2072/sankaran_2005.pdf).
- Schorghofer, N. (2020). *The Astrophysical Journal* 890, 49.
  [doi:10.3847/1538-4357/ab612f](https://doi.org/10.3847/1538-4357/ab612f).
- Siler, N., Roe, G. H., Armour, K. C., Feldl, N. (2018). *Climate
  Dynamics* 52, 3983.
  [doi:10.1007/s00382-018-4359-0](https://doi.org/10.1007/s00382-018-4359-0).
- Smith, M. D. (2002). *Journal of Geophysical Research* 107(E11).
- Stenni, B., et al. (2016). *The Cryosphere* 10, 2415. Read: § 1,
  p. 2418, Dome C's temperature at 10 m and its accumulation.
- Davis, M. R., Trumbo, S. K., Brown, M. E., Belyakov, M. (2025).
  "Spectroscopic mapping of Callisto with HST/STIS and implications for
  its surface composition".
  [arXiv:2506.00151](https://arxiv.org/abs/2506.00151). Introduction and
  discussion read: Callisto's dark material and where it may come from.
- Spencer, J. R. (1987). *The surfaces of Europa, Ganymede, and
  Callisto*. Dissertation, University of Arizona.
  [Abstract](https://www.boulder.swri.edu/~spencer/dissn/specabst.html);
  abstract, [chapter
  8](https://boulder.swri.edu/~spencer/dissn/segndis.html) and chapter 12 read.
- Stockert, F., Euskirchen, E. S., Stuefer, S. L. (2025). *The
  Cryosphere* 19, 1739.
- Strother, P. K., et al. (2011). *Nature* 473, 505.
  [doi:10.1038/nature09943](https://doi.org/10.1038/nature09943).
- Svehla, R. A. (1962). NASA Technical Report R-132.
- Thornthwaite, C. W. (1948). *Geographical Review* 38, 55.
  [doi:10.2307/210739](https://doi.org/10.2307/210739); not read.
- Thornthwaite, C. W., Mather, J. R. (1957). *Publications in
  Climatology* 10(3), Table 5. University of Delaware.
- Walker, D. A., et al. (2005). *Journal of Vegetation Science* 16, 267.
  [PDF](https://www.geobotany.uaf.edu/library/pubs/WalkerDA2005_jvs16_267.pdf).
- Wang, J., et al. (2018). *Nature Geoscience* 11, 926.
  [PMC6267997](https://pmc.ncbi.nlm.nih.gov/articles/PMC6267997/).
- Wilke, C. R. (1950). *Journal of Chemical Physics* 18, 517.
  [doi:10.1063/1.1747673](https://doi.org/10.1063/1.1747673).
- Willmott, C. J., Rowe, C. M., Mintz, Y. (1985). *Journal of
  Climatology* 5, 589.
  [doi:10.1002/joc.3370050602](https://doi.org/10.1002/joc.3370050602);
  read in the 1984 manuscript, NASA-CR-173289.

## See also

- [What climate class is it, on a year that is not Earth's?](climate-classes.md),
  the season statistics the layers share.
- [Where does the rain fall, and how much?](precipitation.md), the
  precipitation the snow, salt and vegetation rules read.
- [What colour would plants be under another star?](plant-colours.md).
