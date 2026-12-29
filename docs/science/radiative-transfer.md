# How does a planet's air set its outgoing heat and its albedo?

Seen from: the planet card (the mean surface temperature, the Bond albedo
and the cause trees that explain them), and every body whose temperature
depends on its air.

## Short answer

A planet warms until it sends out as much infrared as it absorbs of its
star's light. Its air decides both halves. In the infrared, gases such as
water vapour and carbon dioxide are opaque in some colours and clear in
others, so the heat leaves from high, cold layers instead of from the warm
ground: that is the greenhouse effect. In starlight, the air scatters part
of the light back to space (the Rayleigh scattering of the gas, the
clouds, a haze or an acid deck) and absorbs another part (mostly near
infrared), which fixes how much the planet absorbs: its Bond albedo. The
app computes both halves colour by colour, from the gases a planet holds.
Water adds a limit of its own: a wet planet cannot radiate more than about
280 W/m², however hot it gets.

## The science

### A planet is a balance

A planet at the distance where its star gives the flux $S$ (W/m²) reflects
the share $A$ of it, its Bond albedo, and has an internal heat flux $q$
(W/m²). It settles at the surface temperature for which the outgoing
longwave radiation (OLR) of its column of air matches what it absorbs.
With $\sigma$ the Stefan–Boltzmann constant:

$$
\text{OLR}(T_s) = \frac{S\,(1-A)}{4} + q
$$

The 4 is the ratio of the planet's surface to the disc it shows its star.
A haze widens that disc (*The light a hazy disc intercepts*, below).
The equilibrium temperature $T_\text{eq}$ is the one a black body would
have for the same right-hand side, $\sigma T_\text{eq}^4 = S(1-A)/4$. The
article on the [habitable zone](habitable-zone.md) uses $T_\text{eq}$ and
the albedo as given. Here they come from the air.

**In words.** Without air, the OLR is $\sigma T_s^4$ and the surface sits
at $T_\text{eq}$. Air changes the OLR function (the greenhouse effect,
which pushes $T_s$ above $T_\text{eq}$) and the albedo (which moves
$T_\text{eq}$).

**Orders of magnitude.** Earth absorbs about 240 W/m² and radiates it at
$T_\text{eq}$ = 254 K, but its surface is at 288 K. Its Bond albedo is
0.293 from CERES: 99.7 W/m² reflected of 340.2 (Stephens et al. 2015),
or 99.1 of 340.0 (0.2915; Kato et al. 2018).

```mermaid
flowchart LR
  A["Gases, pressure,<br/>gravity, water"] --> B["Infrared:<br/>outgoing radiation<br/>of the column"]
  A --> C["Starlight:<br/>scattered and<br/>absorbed"]
  C --> D["Bond albedo"]
  D --> E["Absorbed light<br/>+ internal heat"]
  B --> F["Balance:<br/>surface temperature"]
  E --> F
  F -->|"sets the column"| B
```

### The outgoing infrared of a column

Take a column of air, from the surface up. In one narrow band of
wavenumbers, a layer of optical depth $\tau$ lets through the share
$e^{-D\tau}$ of the radiation that crosses it, where $D$ = 1.66 is the
diffusivity factor: light crosses the layer along slanted paths, not
straight up, and 1.66 (the inverse of a mean cosine of 3/5) stands for the
average of them (Elsasser 1942; Koll et al. 2023, who take the same 3/5).
Each layer sends out its own Planck flux, and the layers above it dim that
flux. Summed over the layers and over all the bands, this is the OLR.

$$
\text{OLR} = \sum_\text{bands} \left[\pi B_\nu(T_s)\,\mathcal{T}_{s} +
  \sum_\text{layers}\pi B_\nu(T_i)\,\left(\mathcal{T}_{i-1}-\mathcal{T}_{i}\right)
  \right]
$$

Here $B_\nu(T)$ is the Planck function, $\mathcal{T}_i$ the transmission
to space from the top of layer $i$ (and $\mathcal{T}_s$ from the ground),
so $\mathcal{T}_{i-1}-\mathcal{T}_i$ is the share of the radiation that
layer $i$ lets out.

**In words.** In a band where the air is clear, the ground's heat goes
straight to space. In a band where it is opaque, the heat that escapes
comes from a layer high enough to be clear above it, which is colder, so
less of it escapes. A greenhouse gas lowers the OLR for a given surface
temperature.

**Orders of magnitude.** Earth's clear-sky OLR is 264 W/m² in the CERES
EBAF Ed2.8 technical note and 267.9 W/m² in Ed4, July 2005 to June 2015
(Kato et al. 2018, Table 5; 265.4 in Ed2.8 over the same years). The
Ed4.0 data quality summary gives 268.1 W/m² clear-sky, 240.1 W/m²
all-sky and a longwave cloud effect of 28.0 W/m² over the same years
(its Table 6-1), with a calibration uncertainty of 0.75 % (1σ), about
2 W/m², and about 2.75 W/m² more from thin cirrus that the imager takes
for clear sky (§4.4). That clear sky is the one of cloud-free scenes. A
column model's clear sky is the same air with its clouds removed, which
Loeb et al. (2020, Table 3) put at 265.9 W/m², 2.2 W/m² lower, because
cloudy scenes hold moister upper air; the cloud effect is then
25.7 W/m². The observed air also holds ozone, methane, nitrous oxide
and halocarbons, which the app's column does not: see *Earth's outgoing
longwave against CERES (study 32)* below.

### The temperature of the column

The temperature of the layers is not free: the lower air is mixed by
convection, so it follows an adiabat. Without condensation, a parcel
that rises cools along the dry adiabat of its gas mixture, set by the heat
capacities of its gases (NIST-JANAF tables, Chase 1998), each at the
local temperature (issue #828,
[gas heat capacity](gas-heat-capacity.md)). When the water
vapour of the parcel saturates, it condenses and releases its latent heat,
and the parcel follows the moist adiabat instead
(Pierrehumbert 2010, §2.7). With $r$ the vapour's mass mixing ratio, $L$
its latent heat, $R_a$ and $c_{pa}$ the gas constant and the heat capacity
of the dry air, and $R_v$ the vapour's gas constant, the slope of
temperature against the dry air's pressure $p_a$ is:

$$
\frac{d\ln T}{d\ln p_a} = \frac{R_a}{c_{pa}}\,
  \frac{1 + \dfrac{L\,r}{R_a T}}
       {1 + \left(\dfrac{c_{pv}}{c_{pa}} +
          \left(\dfrac{L}{R_v T} - 1\right)\dfrac{L}{c_{pa}T}\right) r}
$$

Pierrehumbert's equation number for it (2.33) is quoted from a secondary
source: the book itself was not opened for this article. The app writes the
slope per mole, so that it holds down to pure steam, where the column
follows the saturation curve $dT/d\ln p = R_v T^2/L$. Carbon dioxide does
the same in a cold, thick CO₂ air: where it reaches its own saturation (its
frost below its triple point, its liquid above), it condenses and the air
follows CO₂'s pseudo-adiabat (Kasting 1991, Appendix B, which
Kopparapu et al. 2013 follow "in the upper troposphere": the Appendix
itself is paywalled and was not read, only Kopparapu's statement of it).
The pseudo-adiabat counts as non-condensing what lies over the
saturation, `p − e_s(T)`, as Kasting 1988 (App. A) and the Kasting
group's CLIMA code do: it holds for an air saturated at most. An air
whose CO₂ is over its saturation at the ground, or that cools through
CO₂'s critical temperature above its critical pressure, keeps the
excess as a gas near a dry adiabat (Wiki study 85, § 2), so no climate
settles on such an air: a surface keeps at most the CO₂
`column::co2_kept` gives (von Paris et al. 2013, §2.2 eq. 5; planetary
atmospheres page, *The CO₂ a surface keeps*, #1368), though the
collapse's searches weigh supersaturated airs on their way to it.
Nitrogen condenses as CO₂ does in a cold N₂ air (issue #741): where it reaches
its saturation (its frost below 63.14 K, its liquid above), the air
follows N₂'s pseudo-adiabat, as Charnay et al. 2014 condense nitrogen
wherever their air falls under its saturation temperature. A pure N₂ air
over its frost or its liquid then cools 4.8 K per e-fold of pressure at
62 K, its saturation curve, against 17.7 K on the dry adiabat
([Nitrogen phases](nitrogen-phases.md)).

Methane condenses the same way (issues #744 and #750, Wiki
[study 91](https://github.com/cyboooooorg/map-generator/wiki/91-methane-moist-adiabat)):
where it reaches its saturation (its frost below its triple point,
90.6941 K, its liquid above, up to its critical point, 190.564 K;
Setzmann & Wagner 1991), the air follows methane's pseudo-adiabat
(`column::ch4_lapse`), the same construction with methane the
condensable, its latent heat the slope of the same curve
(`volatiles::methane_latent_j_mol_over`), and the other gases the air it
condenses out of. On Titan that adiabat is about 0.6 to 0.7 K/km, against
the dry adiabat's 1.3 K/km (Mitchell et al. 2006, Discussion; Charnay et
al. 2012, citing Griffith et al. 2008; Vallis 2020's estimate); Huygens
measured 1.0 to 0.9 K/km up to 8 km and 0.76 to 0.63 K/km from 8 to
20 km (study 39, [Nitrogen
phases](nitrogen-phases.md#titans-column-against-huygens)). Without an
upper profile (with one, *The methane under an upper profile*, below), the
methane of each level is its parcel's: the ground's mixing ratio up to where it
saturates, as Titan's is uniform from the ground to about 7 km, where it
reaches saturation (Niemann et al. 2010, §4.1); above, what saturation
leaves, with no supersaturation (Firanescu et al. 2011: 100 ± 6 % of
saturation up to about 20 km); above the cold trap, where the air reaches
the skin, every level keeps the share the parcel has there, as the CO₂
and the N₂ do (issue #1451). The trap sits between two levels, where the
air's temperature, taken linear in $\ln p$ across its step, reaches the
skin, so that the column's methane does not jump as the trap crosses a
level. The column has no radiative upper troposphere (issue #750), so its
trap sits deeper than Titan's, near 0.23 bar against 0.1 bar, and lets
less methane through: 0.85 % on Titan's measured air, against the 1.48 %
Huygens measured in its stratosphere (Niemann et al. 2010). Where N₂ and
methane both saturate, N₂'s pseudo-adiabat sets the temperature and
methane's share only follows its own saturation (a declared choice:
no source read treats both condensing at once). The condensate is pure
methane, without the N₂ a real Titan's drops dissolve (issue #1422; see
*Where it departs from the science*).

A monatomic gas stores no heat in rotation: argon's heat capacity is
20.786 J/(mol·K) on every row of its table from 100 to 6000 K (Chase
1998, NIST-JANAF table Ar-001), $\tfrac52 R$, where N₂'s is 29.124 at
298.15 K. With the slope written per mole, $d\ln T/d\ln p =
R/c_p$ is 2/5 for pure argon against 0.286 for N₂; Earth's argon, 0.93 %
of the moles, lowers the dry air's heat capacity from 29.18 to 29.10
J/(mol·K) at 298.15 K and steepens the dry slope by 0.3 % (derived from
the tables' N₂, O₂ and Ar at their volume shares). The column's dry air
counts it so (`AR_HEAT_CAPACITY`), with the other gases' heat capacities
at their partial pressures, each at the step's temperature.

**In words.** Condensation warms the rising air, so a moist air cools more
slowly with height than a dry one. Where the vapour is a large share of
the air, it cools hardly faster than the saturation curve itself.

Far above, the air stops cooling. A thin atmosphere that absorbs in the
infrared is, high enough, at the skin temperature, where it radiates as
much as it receives:

$$
T_\text{skin} = T_\text{eq}\,2^{-1/4} \approx 0.84\,T_\text{eq}
$$

(Pierrehumbert 2010, §3.6). On Earth, the real tropopause sits at about
0.1 bar, the pressure where the air turns transparent to the heat that
the ground sends up; the same 0.1 bar is found on Titan and on the giant
planets (Robinson & Catling 2014).

### Water: saturation, humidity and the limit

The partial pressure of the vapour above liquid water cannot exceed the
saturation pressure $e_s(T)$. It follows the Clausius–Clapeyron law
(Pierrehumbert 2010, §2.6) at moderate temperatures, and the exact
saturation curve of IAPWS (Wagner & Pruß 1993, IAPWS SR1-86(1992)) over
the whole range up to the critical point, 647.096 K and 220.64 bar (IAPWS
SR1-86(1992)); below the triple point, the sublimation curve of ice Ih (Wagner
et al. 2011, IAPWS R14-08(2011)).

The moist adiabat takes its latent heat from the slope of the same curve,
$L = R T^2\,d\ln e_s/dT$ (Clausius–Clapeyron for an ideal vapour over a
condensate of negligible volume), so that the two always agree, as the
legacy single latent heat made them. Against the tables it is within
0.2 %: 43.99 kJ/mol at 300 K against 43.91 from IAPWS-95, and 51.14 kJ/mol
at 250 K against 51.13 for ice (Murphy & Koop 2005, *Q. J. R. Meteorol.
Soc.* 131, 1539, doi:10.1256/qj.04.94, their eq. 5). The ideal-vapour form
does not fall to zero at the critical point as the real latent heat does:
it holds 42.3 kJ/mol there and above.

A real troposphere is not saturated up to its top. Manabe & Wetherald
(1967) set the relative humidity to fall with the pressure $p$, from
its surface value $RH_s$, with $Q = p/p_s$ (their eq. 2):

$$
RH = RH_s\,\frac{Q - 0.02}{1 - 0.02}
$$

They chose the line to fit observed hemispheric means of relative
humidity, Telegadas & London (1954) in the upper troposphere and
Murgatroyd (1960) in the lower one, with Mastenbrook's (1963)
stratospheric soundings (their Fig. 3), and took $RH_s$ = 0.77, "the
relative humidity at the earth's surface". Below $Q$ = 0.02 the line
turns negative; they floor the mixing ratio at 3 × 10⁻⁶ g/g, the dry
stratosphere of Mastenbrook (1963) and Houghton (1963) (their eq. 3).
Their troposphere follows a critical lapse rate of 6.5 K/km, and their
$e_s(T)$ is "the saturation vapor pressure of water vapor", with no word
on ice. (Read in the scan GFDL hosts, `sm6701.pdf`, by optical character
recognition, study 33; earlier pages quoted the formula from `climlab`
and arXiv:2006.03098.) The app's column keeps the line and follows the
moist adiabat instead of 6.5 K/km. Under its skin it ends the line at
its cold trap instead of the 3 × 10⁻⁶ floor; under an upper profile it
keeps the floor, bounded by the saturation, from the ground up ("The
upper atmosphere's equilibrium", the cold trap).

Kluft et al. (2019, §2b) give the same profile as Manabe & Wetherald's
"Eq. (3)", a numbering the page followed for a while after study 32
(the paper's eq. 3 is the floor above), and note that it "differs from
the observed mean state of humidity mostly through the lack of a
secondary peak in the upper troposphere".

Below 0 °C the relative humidity needs a saturation curve, and the
implementations of the profile do not take the same one: `climlab`
takes Bolton's formula over liquid water at every temperature
(`climlab/utils/thermo.py`, `clausius_clapeyron`); konrad takes water
above 0 °C, ice below −23 °C and a mix between (Kluft et al. 2019, §2b,
after the IFS, with Murphy & Koop 2005's curves); the AIRS climatology
takes water above 273 K, ice below 253 K and a mix between (Gettelman
et al. 2006, §2). The app takes ice below the triple point (IAPWS), the
driest of the three. Which one the 1967 profile was fitted with was not
found.

**Orders of magnitude.** Water's saturation pressure is about 1.7 kPa at
288 K, so Earth's surface air at 77 % relative humidity holds 1.3e-2 bar
of vapour (the legacy value, derived here; it is not a measured mean).

The key result for a wet planet is the **radiation limit**. In a saturated
column, the layers that radiate to space sit on the saturation curve, so
their temperature, and the heat they send out, hardly depend on how hot
the ground is. The OLR climbs with the surface temperature, then flattens
at a plateau, the Simpson–Nakajima limit (Nakajima et al. 1992): 282 W/m²
in the line-by-line model of Goldblatt et al. (2013), 283 W/m² in
Boukrouche et al. (2021, §III.1) and 280 W/m² in Hamano et al. (2015). A
planet that absorbs more than the plateau cannot balance until its steam
has lifted the radiating level well above its surface: it enters a
runaway greenhouse (see the
[habitable zone](habitable-zone.md)). The plateau is flat "between 300 and
1800 K in the 260 bar case, and between 300 and 1050 K in the 10 bar
case", and rises again past about 1500 K through the 4 µm window
(Boukrouche et al. 2021; Goldblatt 2015). Goldblatt et al.'s 282 W/m²
is that of "a pure water atmosphere: neither any background gas nor any
greenhouse gas other than water", and they add that it "depends on the
minimum absorption cross section in the 10 µm water vapour window; any
additional opacity here would raise the τλ = 1 surface to a higher
altitude that radiates at a lower temperature": 1 % of CO₂ lowers it by
2 W/m², 1 % of NH₃ by 6 (accepted manuscript, pp. 4 and 6).

**Orders of magnitude.** An Earth that absorbs 240 W/m² is about 40 W/m²
below the plateau. It would need to absorb about 282 W/m², 17 % more light than
Earth gets, to start running away.

### How much water one column holds

**The observed column.** Earth's precipitable water, the vapour of the
whole column (1 kg/m² is 1 mm), averaged over the globe and all skies:

| Data | Period | Global mean | Source |
| --- | --- | --- | --- |
| NVAP (heritage) | 1988-2001 | 24.5 mm | Forsythe et al. 2014 |
| NVAP-M Climate | 1988-2009 | 25.3 mm | Forsythe et al. 2014 |
| ERA-40 | 1979-2001 analyses | 24.9 mm (derived) | Trenberth & Smith 2005 |
| ERA-Interim, RFMIP's 100 profiles weighted to the globe | 2014 | 24.6 mm (derived) | Pincus et al. 2016 |

Trenberth & Smith give the mass of the vapour, 1.27 × 10¹⁶ kg, over a
globe of 5.10 × 10¹⁴ m² (derived: 24.9 kg/m²); its share of the surface
pressure runs from 2.33 hPa in December to 2.62 hPa in July. The RFMIP
value is the profiles' weighted mean, computed here from the files of
Pincus et al. 2016. The GEWEX water vapour assessment compares 28
records (Trent et al. 2024): those built on microwave sounders lie
within −2.8 % to +4.3 % of the ensemble mean, the infrared and
near-infrared ones are the driest. A record made only in clear skies
misses the moister air of cloudy scenes: a clear-sky bias of about 10 %
(Sohn & Bennartz 2008), −0.9 kg/m² on average from ERA5 (Falk et al.
2022; both as Trent et al. 2024, §5, summarise them). The observed all-sky
mean is 2.45 to 2.53 cm; a clear-sky mean about 0.1 to 0.25 cm less.

Kim & Ramanathan's (2008) 3.0 ± 0.3 cm is not an observed mean. It is a
line of their Table 2, the inputs of a sensitivity test on one standard
case (clear sky, ozone 300 DU, ground 0.15, aerosol depth 0.18); their
global runs read the NVAP-NG fields of 2000 and 2001 (§[25]), whose
mean they do not print.

**One column is not the mean of the columns.** The saturation pressure
grows exponentially with temperature, so the warm, wet tropics hold far
more water than a column at the mean temperature does. Measured on the
100 RFMIP profiles (study 33; the app's code for the radiation, H₂O and
CO₂ only, a ground of 0.122 and the app's one solar geometry):

| Column | Water | Clear-sky OLR | Sunlight the air absorbs |
| --- | --- | --- | --- |
| The 100 profiles, each radiated, weighted by area | 2.47 cm | 274.95 W/m² | 49.45 W/m² |
| The same, weighted by the sunlight each receives | 2.75 cm | | 52.19 W/m² |
| Mean temperature and mean vapour on $p/p_s$, radiated once | 2.43-2.46 cm | 268.91 | 52.50 |
| Mean temperature and mean relative humidity | 2.00-2.02 cm | 272.12 | 49.83 |
| Manabe & Wetherald's humidity on that mean temperature | 1.94 cm | | |

(The OLR at RFMIP's 397.5 ppm of CO₂, the absorption at 400 ppm; the
sunlight each profile receives is RFMIP's solar constant times the
cosine of its zenith angle, 335.2 W/m² on average.) Scaling the mean
column's vapour, one column gives the profiles' mean OLR at about
1.76 cm, and their sunlight-weighted absorption at about 2.38 cm
(interpolated between 0.6, 0.8 and 1.0 times its vapour). The outgoing
radiation is weighted by area and is convex in the water (the dry
subtropics send out the most, study 32); the absorbed sunlight is
concave in the water but weighted by the light, which falls mostly on
the wet tropics. **No single humidity carries both**: about 1.76 cm for
the longwave, about 2.4 cm for the absorbed sunlight. The app's Earth
column, 1.67 cm converged (1.735 cm on the shortwave's grid), sits on
the longwave's value. Applied to the observed field, the app's optics
absorb 52.19 W/m², 0.8 to 1.4 W/m² over Kim & Ramanathan's 50 W/m² of
water plus CO₂'s 1.0 to 1.6 (*Window of the H₂O and CO₂ absorption*,
below), inside its 48 to 54.

**What the profile does and does not set.** On the mean temperature
profile, Manabe & Wetherald's line and the observed mean humidity hold
nearly the same water (1.94 against 2.00 cm). They differ aloft: the
RFMIP mean relative humidity (over liquid above 273.16 K and over ice
below, on Murphy & Koop 2005's eqs. 10 and 7) is 0.75 to 0.79 from
$Q$ = 0.9 to 1, 0.52 at 0.75, 0.43 to 0.45
from 0.65 to 0.35, 0.45 to 0.48 at 0.25 to 0.3; the line gives 0.69 to
0.77, 0.57, 0.50 down to 0.26, then 0.22 to 0.18. The observed humidity
on the app's own column at 288 K holds 1.744 cm on the climate's grid
(20 levels per decade), 0.03 cm more than the line's 1.712 (1.814
against 1.735 on the shortwave's grid), and sends out 3.2 W/m² less in
clear skies (measured). The rest of the gap between 2.00 and 1.74 cm is
the temperature: the
moist adiabat from 288 K reaches 253.6 K at half the surface pressure,
the mean of the RFMIP profiles 257.9 K, which averages warm tropical
and cold polar columns. The water's scale height says the same: 2.1 to
2.5 km in the AFGL reference atmospheres but the sub-arctic winter's
3.51 km (Anderson et al. 1986; the
U.S. Standard holds 1.44 cm over 288.2 K), 2.2 km for the RFMIP
profiles, 1.7 km for the app's column (all derived: the column's water
over its surface vapour density).

**At other temperatures.** At fixed relative humidity the column's
water follows the saturation pressure, about 7 % per kelvin in the
lower troposphere; the global column water of the AR4 models rises
7.5 % per kelvin of surface warming (Held & Soden 2006, Fig. 2a), and
"climate models tend to maintain a fixed tropospheric relative humidity
as they warm". The app's column holds 0.35 cm at 270 K, 0.88 at 280 K,
1.71 at 288 K, 2.95 at 295 K and 4.32 at 300 K (measured): 8.3 % per
kelvin from 280 to 288 K and 7.8 % from 288 to 295 K (derived). The
convexity above was measured on today's Earth only: no source gives
how a single column's effective water departs from a field's mean in
another climate.

### Carbon dioxide and methane: saturation

CO₂ condenses in the column of a thick, cold CO₂ air (the moist adiabat
then follows CO₂, as water's does in a warm one) and on the ground of a
cold body; methane condenses in Titan's air (its moist adiabat then
follows methane, issue #744) and is cold-trapped where that air reaches
the skin. Both follow the same construction as water
(`science::volatiles`):

- **From the triple to the critical point,** the vapour pressure
  $p = p_c \exp\big(\tfrac{T_c}{T}\sum_i n_i\,\theta^{t_i}\big)$,
  $\theta = 1 - T/T_c$, with the coefficients of CoolProp's saturation
  ancillaries (Bell et al. 2014, read in CoolProp v6.6.0's fluid files):
  six-term fits CoolProp made to the reference equations of state, Span &
  Wagner 1996 for CO₂ (triple point 216.592 K, critical point 304.1282 K
  and 73.773 bar) and Setzmann & Wagner 1991 for methane (triple point
  90.6941 K and 0.11696 bar, critical point 190.564 K and 45.992 bar),
  within 0.001 % and 0.004 % of them. They are not the papers' own
  four-term ancillaries. Against the NIST WebBook's tables, which use the
  same equations of state, the curves hold within 0.1 % (CO₂, 220 to
  300 K) and 0.5 % (methane, 100 to 180 K). Past the critical point the
  gas does not condense: the saturation is infinite.
- **Below the triple point, CO₂** follows the sublimation equation of
  Span & Wagner 1996 (their eq. 3.12),
  $\ln(p/p_t) = \tfrac{T_t}{T}\,(a_1 x + a_2 x^{1.9} + a_3 x^{2.9})$,
  $x = 1 - T/T_t$, $p_t$ = 0.51795 MPa, $a$ = −14.740846, 2.4327015,
  −5.3061778. The paper is paywalled; the equation was read in two open
  implementations that cite it, thermopack and MOOSE, which agree. It
  gives 1.01325 bar at 194.6855 K, CO₂'s sublimation at 1 atm.
- **Below the triple point, methane** follows Clausius–Clapeyron from its
  triple point with a constant sublimation enthalpy, 9.7 kJ/mol
  (Stephenson & Malanowski 1987 at 72 K, through the NIST WebBook):
  neither CoolProp nor Setzmann & Wagner give a sublimation curve.

The CO₂ moist adiabat takes its latent heat from the slope of the same
curve, $L = R T^2\,d\ln p/dT$, as water's does. Below the triple point
it is 26.13 kJ/mol at 207 K, against the 26.1 measured there
(Stephenson & Malanowski 1987). Above it, the ideal-vapour form is a
declared simplification (see below): 16.45 kJ/mol at 250 K, 29 % above
the real enthalpy of vaporisation, 12.73 kJ/mol (NIST WebBook, Span &
Wagner 1996).

Methane's moist adiabat does the same (issue #744). Over its liquid the
slope of the vapour curve gives 8.80 kJ/mol at the triple point,
8.67 kJ/mol at 99.54 K and 8.54 kJ/mol at 111.7 K, 1.8 % and 4.5 % over
the 8.519 and 8.17 kJ/mol measured there (Vogt & Pitzer 1976; Majer &
Svoboda 1985; both as the NIST WebBook lists them): the ideal-vapour
excess grows with the vapour's pressure, as N₂'s does (1.0 % at its
triple point, 4.9 % at 77 K). Over its frost it is the constant
9.7 kJ/mol of the sublimation line, 0.8 % over the 9.62 kJ/mol measured
at 77 K (Stull 1947, through the NIST WebBook). The heat jumps at the
triple point by 0.90 kJ/mol, against the 0.9392 kJ/mol fusion measured
there (Vogt & Pitzer 1976), so the step that crosses it is split there,
as N₂'s (`column::ch4_step`). Values derived from the code's curve.

**Orders of magnitude.** CO₂ frost holds 8.4e-3 bar at 150 K, 3.7e-5 bar
at 120 K and 1.3e-7 bar at 100 K. Methane ice at the 69 K skin of a body
in equilibrium at 82 K, Titan's, holds 2.0e-3 bar.

### Which gases absorb, and where

A grey gas, equally opaque in all colours, cannot hold Earth at 280 ppm,
the outer edge of the habitable zone, the moist plateau, Mars and Venus
together (three refits failed in the app's history). Real gases absorb in
bands:

- **Spectral lines.** Carbon dioxide and water vapour absorb in thousands
  of narrow lines, whose shape (Voigt: a Doppler core and Lorentz wings),
  strength and width depend on pressure and temperature. The line lists
  are those of HITRAN (Gordon et al. 2022; the app uses the HITRAN2024
  release). The opaque part of a CO₂ band widens only with the logarithm
  of the gas amount, which is why doubling CO₂ always adds about the same
  forcing (Romps et al. 2022).
- **Continua.** Far from the line centres, the lines' wings are weaker
  than a Lorentz profile ("sub-Lorentzian") and water vapour adds a
  continuum, whose self part grows with the square of the vapour's
  pressure and whose foreign part with the vapour times the other gases.
  The MT_CKD 4.3 model gives them (Mlawer et al. 2012), for lines cut off
  25 cm⁻¹ from their centre, as in the LBLRTM code. Without CO₂'s
  continuum, the app's column gave 94 W/m² instead of 73.5 for 8 bar of CO₂ at
  1.70 AU (Kopparapu et al. 2013: 67.4).
- **Collision-induced absorption (CIA).** Two molecules that collide form
  a brief dipole that absorbs where neither would alone. For CO₂ pairs,
  HITRAN's file `CO2-CO2_2024.cia` covers 1-4500 cm⁻¹ and belongs to
  HITRAN2024 (Terragni et al., in the HITRAN2024 CIA readme). It joins
  several sources: the roto-translational band, 1-750 cm⁻¹ (Gruszka &
  Borysow 1997), the dimer bands near 1150-1850 cm⁻¹ (Baranov et al. 2004;
  Terragni et al. 2025) and the overtone bands near 2500-4500 cm⁻¹
  (Baranov 2018; Tran et al. 2024). Its absorption goes with the square
  of the density.
- **Nitrogen, oxygen and methane pairs.** Methane and nitrogen make
  cold, thick air whose absorption is dominated by CIA over 0-650 cm⁻¹
  (Courtin et al. 1995; McKay et al. 1991). Since study 36 (issue #703)
  the column takes HITRAN's N₂–N₂, O₂–O₂, O₂–N₂, N₂–CH₄ and CH₄–CH₄
  files with the CO₂ pairs (`spectrum::PAIRS`, `pairs-cia.tsv`; sources
  in `crates/science/data/OPACITY.md` and
  [longwave-absorbers.md](longwave-absorbers.md)). Methane absorbs
  through its HITRAN lines too since #704 (below).
- **A hazy air's ethane, acetylene and haze.** Titan's stratosphere
  cools mainly through ethane's ν₉ band near 821 cm⁻¹, acetylene's ν₅
  near 729 cm⁻¹ and methane's band at 1300 cm⁻¹, and through its haze's
  infrared continuum, of the same order (Bézard, Vinatier & Achterberg
  2018, § 4.1). Since #750 the column holds ethane's and acetylene's
  HITRAN lines (their sets in `opacity.bin`) and the haze's absorption,
  on every air with a haze ("Titan's stratospheric coolers", below).
- **A hazy air's hydrogen.** Titan's hydrogen, times the haze's strength,
  absorbs through its collisions with N₂ and methane since #720
  ([longwave-absorbers.md](longwave-absorbers.md), *Titan's hydrogen*).
- **Gases that only broaden.** Argon absorbs nothing the column counts,
  and N₂ and O₂ nothing but their pairs, but their collisions widen the
  lines of CO₂ and water. HITRAN's
  "air" width is that of N₂ and O₂; argon is a weaker broadener. For CO₂,
  the band-averaged broadening of argon relative to N₂ is 0.78 in the
  15 µm band (Reichle 1969, § 6.7 and § 7.6.2, pp. 70-72 and 96-97, read
  in the NASA report) and 0.78 in the 4.3 µm band (Burch, Singleton,
  France & Williams 1962, as Reichle tabulates it); a single line measured
  at low pressure gave 1.10 (McCubbin & Mooney 1968, as Reichle quotes
  it, who leaves it unexplained). For water, the argon widths of 22 lines
  of the ν₂ band (Claveau & Valentin 2009, Table 3, soft-collision fit, at
  297.6 K, read in the HAL copy) are 0.29 to 0.51 of HITRAN's air widths of
  the same lines, 0.37 on average (derived; the air widths from HITRAN's
  line-by-line service, read 2026-11-25). Argon, 0.9 % of Earth's air by
  volume, is in the column since study 29 (see
  [planet atmospheres](planet-atmospheres.md#argon-study-29)): it counts
  as air in the broadening and in the water's foreign continuum (the
  level's pressure less its water), which overstates its broadening by
  about 0.2 of its share for CO₂ and 0.6 of it for water (see the
  departures).

### The correlated-k method

Summing millions of lines band by band is too slow. Inside a narrow band,
what matters for the transmission is not where the lines are, but how
many wavenumbers have each absorption coefficient $k$. Sort the
coefficients of the band from the weakest to the strongest: the sorted
curve $k(g)$, with $g$ the cumulative share of the band, is smooth, and
a few intervals of $g$ describe it. The transmission of an absorber
amount $u$ then becomes a short sum:

$$
\mathcal{T}(u) = \int_0^1 e^{-k(g)\,u}\,dg \approx \sum_{i=1}^{G} w_i\,e^{-k_i u}
$$

where $w_i$ is the weight (the width in $g$) of the $i$-th interval. When
the sorted spectra of two gases overlap in a band, the app combines their
$k$ sets as if the lines of one fell at random among those of the other:
the transmissions multiply, for each pair of $g$-points (Lacis & Oinas
1991, who describe the correlated-k method and the random overlap).

**In words.** Instead of a hundred thousand lines, each band keeps eight
numbers per pressure and temperature, and the transmission is eight
exponentials.

### Clouds in the infrared

A cloud layer radiates as a grey body from its top. For a share $f$ of the
sky covered by clouds whose top is at pressure $p_c$ and whose emissivity
is $\varepsilon$:

$$
\text{OLR} = (1-f)\,\text{OLR}_\text{clear} + f\,\text{OLR}_\text{cloudy}
$$

The clouds' top sits at 580 hPa, the global annual mean of the ISCCP
cloud-top pressure (Rossow & Schiffer 1999, §6a and Table 4), that is
0.589 of Earth's mean surface pressure, 985.50 hPa (Trenberth & Smith
2005). ISCCP's mean visible optical thickness 3.8 and its empirical
$\tau_{ir} = \tau/2$ (same paper, §5) give the emissivity of the mean
depth, $\varepsilon = 1 - e^{-1.66\,\tau_{ir}}$ = 0.957. The column
takes 0.845 instead (`CLOUD_EMISSIVITY`), a calibration on CERES's
longwave cloud effect (issues #705, #916 and #878, "Where it departs", *Cloud
emissivity*): with 0.957 its clouds took 29.03 W/m² from the air of
CERES's years against CERES's 25.7.

The same Table 4 splits the 68.6 % of cloud of 1986 by type, each by
the topmost cloud a pixel shows, so the shares add up: cirrus and
cirrostratus 19.6 % (top 267 mb, 227.5 K, $\tau$ 2.2), deep convection
2.6 % (326 mb, 234.8 K, $\tau$ 35.6), middle clouds 19.0 % (557 mb,
262.8 K, $\tau$ 4.8) and low clouds 27.5 % (826 mb, 281.1 K, $\tau$ 4.7);
the mean top temperature is 261.5 K. CERES measures the longwave effect
of all of them: 28.0 W/m² against the cloud-free scenes, 25.7 W/m²
against the same air without its clouds (above).

### The upper atmosphere's equilibrium

Above its troposphere, the column's temperatures are the ones a
radiative–convective equilibrium (RCE) gives. The equilibrium is solved in
`science` (`radiation::rce`, `radiation::upper`, `radiation::column_sweep`,
issue #852, Wiki study
[46](https://github.com/cyboooooorg/map-generator/wiki/46-column-upper-atmosphere));
the climate's loop that calls it is part 2 of #852. Since Wiki study 83
the equilibrium sets the surface temperature itself (`radiation::rce_free`,
"The equilibrium with a free surface" below), and the climate's loop
calls that one.

- *The sweep* (`column_sweep`). Every level's up and down infrared flux
  comes from one upward and one downward pass per band and g-point,
  $F_\uparrow(i+1) = F_\uparrow(i)\,t + \bar B\,(1 - t)$ with each
  layer's transmission $t$ and its mean Planck flux
  $\bar B = \tfrac12 (B_i + B_{i+1})$ (study 46 § 2 calls it "linear in
  level"), the diffusivity 1.66 and the random
  overlap of `radiate`, with each bin's gases expanded as the product of
  their g-points. To stay cheap (16 ms rather than 1.5 s for Earth's
  air) the product keeps at most `KEY_GASES` = 3 gases per bin, takes
  the weaker ones as a layer-mean overlap and drops the weakest.
  - The error of that choice, measured on Earth's air. Under a clear
    sky the sweep misses `radiate`'s outgoing flux by 3.41e-4 W/m² and
    the full expansion of every gas by up to 3.26e-4 W/m² at a level,
    so the tests hold 4e-4 W/m². Under the cloud screen it is within
    2.5e-4 W/m². Study 46 § 2 first reported "within 0.0003"; the port's
    unrounded figures are the ones above, and the user decided on
    2026-12-01 to keep three key gases and the 4e-4 threshold rather
    than pay the 91 ms of four.
  - The cloud is the climate's: a grey screen at the cloud top, weighted
    by the cover times the emissivity, in the light going up and in the
    light going down (study 46 § 9). Without it the clear sweep sent
    out 264.36 W/m² where `radiate` sends 237.58.
- *The heating* (`upper_shortwave`) is the shortwave column's fluxes at
  every level, lit by the sunlit hemisphere's four beams, total and shape
  alike, as the albedo is (#989 and #727; below, "The shortwave half",
  the light at the top), with the ozone at eleven temperatures
  (`ozone.md`). It
  reflects `cover × CLOUD_ALBEDO` of the light at the cloud tops, as the
  albedo does. It costs 62.1 ms in a release build and 79.0 ms in the
  test build: five sweeps of the column, the diffuse light and the
  hemisphere's four beams (#954; 12.8 and 15.8 ms with the diffuse light
  alone, measured on Earth's clear column of `albedo_tests`). With O₂'s,
  methane's and ozone's lines on 9 $g$-points (#955) one heating costs
  119 ms in a release build, on the probe of #955. Since #989 the
  diffuse sweep is gone and each path's depths and diffuse pairs are
  made once for the four beams: tier 2 runs in 32.8 s against main's
  32.6 s.
  - *The haze heats the layers it lies in* (#750, Wiki study 87; from
    the user's option G of 2026-12-02 until then, the haze was one slab
    on top of the column whose absorption the heating left out). Titan's
    haze is laid by height in the shortwave column (see "The haze by
    height" below), so each layer takes what its share of the haze
    absorbs, and the equilibrium sees the stratosphere's main heater.
    Its infrared absorption cools the same layers, with ethane's and
    acetylene's lines ("Titan's stratospheric coolers", below).
- *The solve* (`rce`). Each level owns half of each layer around it: its
  infrared gain is the net flux through the middle of the layer under it less
  the one through the middle of the layer over it. A stream reaches a middle
  through half of the layer's depth, a slab at the mean Planck flux of that
  half; in the cloud's own layer, the screen hides what lies beyond it, on the
  side of the middle it is on. The step still divides the gain by the diagonal
  of the two layers' own emission: for this gain that diagonal is up to 1.5
  times too small where the layers are thin, and exact where they are opaque
  (derived), which changes the length of the steps and loosens what the solve
  says it resolves, not the equilibrium. Until #1505 a level took the mean of
  the gains of its two layers, and each layer sent out one mean Planck flux:
  both cancel an error alternating from level to level, and the solve could
  stop on one. The reference Titan did, its temperature falling by 2.9 K and
  0.3 K in turn over a ground 1.3 K too cold (Wiki study 107, section 3).
  Convection holds the ground's block on the adiabat, the column's own
  continued without the skin ("The equilibrium with a free surface", below;
  until Wiki study 83 it was Manabe & Wetherald's (1967) adjustment at a fixed
  surface temperature). The Λ-iteration of study 40 takes a step per level,
  mixed with its `ANDERSON_DEPTH` past steps (Anderson mixing, after Anderson
  1965, not read; restarted when the gain grows) and capped at `STEP_CAP_K`. A
  full Jacobian costs a sweep per level and a banded one is wrong where the
  coupling is not local (study 46 § 2).
- *The tropopause and the pockets* (rule C, study 46 § 9, decided with
  the user on 2026-12-01). The tropopause is the base of the topmost
  unbroken radiative region. Above it the column takes the equilibrium's
  temperatures. Under it the column keeps the equilibrium's excess over
  its own adiabat, zero where convective, as Manabe & Wetherald's
  requirement 4 asks ("whenever the lapse rate is subcritical, the
  condition of local radiative equilibrium is satisfied"), so that the
  troposphere still follows the surface.
  - *The cloud in the heating.* The cloud reflects sunlight at its top,
    which cuts the heating of each layer under it by 21 % (1.3 to
    1.8 W/m² per layer from 0.65 to 1.03 bar on Earth with 300 DU). The
    screen's back-radiation adds 7.6 to 9.7 W/m² of infrared to each
    level under it against a clear sky, but on the adiabat each of those
    levels still loses more to the infrared than the shaded Sun gives
    it: the closest, 0.648 bar, is 0.62 W/m² short of a pocket since
    #1505 (before it 0.816 bar, 0.34 W/m² short, 0.39 before #877).
    **The mean Earth has no stable pocket under its
    cloud.** Study 46's probe had one (+0.84 K at 0.78 bar)
    only because it left the clouds out of the sunlight; it is a
    correction of § 9, made when the code was ported. Since Wiki study 83
    the ground's block reaches the highest level on the adiabat, so an
    equilibrium leaves no pocket and rule C's excess is zero. Before it,
    with the loop of Wiki study 49 (§§ 4 and 5), seed 7's earth-like kept
    0.28 K at 0.854 bar and the fixture Earth 0.33 K at 0.615 bar,
    Titan 3 K (its largest gain at 0.44 to 0.70 bar) and the M-dwarf
    Earth 2.2 K; the Earth with O₂ and Mars kept none (largest 0.00 K).
    The regulated Earth at 0.96 and 0.97 au kept 0.33 K at 1.049 bar
    after pass 2, and the dry Earth at 0.4 au 9.9e-3 K at 8.04 bar, in
    the equilibrium's own solution. The probe's M-dwarf Earth (5.41 K),
    Earth without O₂ (1.34 K) and Titan (3.04 K) are not the loop's;
    study 49 did not measure the Earth without O₂'s again.
- *The switch.* Under an upper profile the column climbs its own
  adiabat, each level warmed by the profile's excess, up to the first
  level at or above the tropopause where the adiabat plus the excess is
  no warmer than the profile; from there it takes the profile's
  temperatures. "At or above the tropopause" is decided in
  $\sigma = p / p_s$ against the ground the profile was solved over, not
  in pressure: where the vapour lifts the surface pressure, a level on
  the tropopause would otherwise slide under it and take the adiabat, a
  step in the outgoing flux (`UpperProfile::reaches_tropopause`). The
  excess is read in $\sigma$ too (`UpperProfile::excess_in_sigma`, Wiki
  study 49 § 4, the user's decision of 2026-12-02): read in pressure,
  the thermostat's move of the surface pressure, about 2 × 10⁻⁶ bar a
  pass, made the first level read a sliver of the pocket above it
  (3.5 × 10⁻⁶ to 4.7 × 10⁻⁴ K, over the equilibrium's radiative margin
  of 10⁻⁶ K), which
  forced one step of the equilibrium every pass and slowed the loop to
  nine passes on seed 7 and the Earth without O₂; in $\sigma$ they
  settle in five and six. The profile's own temperatures above the
  switch are still read in pressure.
- *The cold trap* (study 46 § 5, the user's decision of 2026-11-30 as
  the study's review corrected it). Above the switch the water is

  ```text
  min(saturation over ice, max(humidity law, r_min))
  ```

  read at each level, the least kept up to the profile's cold point and
  held above it. Under the switch each level takes the same rule at its
  own temperature (the adiabat plus the profile's excess), so the water
  is continuous across the switch (Wiki study 49 § 1, the user's
  decision of 2026-12-02; a departure, below; study 46 § 5, written for
  the floor above the switch, points to study 49 for it). `r_min` is
  `R_MIN_MASS_SHARE`, 3 × 10⁻⁶ g/g, Manabe & Wetherald's (1967, eq. 3)
  floor (above, "Water: saturation, humidity and the limit"), converted
  to a volume share by the air's molar mass: 4.82 ppmv in Earth's air
  with its argon. On Earth-like airs the floor
  binds (the humidity law is zero above 2 % of the surface pressure), so
  the rule amounts to 4.82 ppmv wherever the cold point is warm enough
  to hold it; at a cold point of 146 K (the Earth without O₂) the ice
  saturates under 0.005 ppmv and the saturation binds. CO₂ and N₂ keep
  the least share their saturation leaves, as under the skin. Without an
  upper profile the column still traps its water at the skin.
- *The methane under an upper profile* follows one rule on both sides of
  the switch too (issue #1496, Wiki study 49 § 9): each level radiates the
  least share that saturation leaves on the way up, read at the level's
  own temperature. It was read on the adiabat under the switch and on the
  profile above it, so that a level kept near its adiabat jumped in
  methane, and the outgoing flux with it, whenever the tropopause crossed
  it. The parcel that sets the adiabat still saturates on the adiabat. A
  departure: CO₂ and N₂ still change temperature at the switch; whether
  that keeps a loop from settling was not measured.
- *The cold point* is the first local minimum of the profile walking up
  from the tropopause, not its lowest point: the column traps its water
  where the air first stops cooling. Study 46 § 5 says only "the
  profile's cold point"; the first local minimum is the probe's (§ 2,
  "numerical settings"), taken by the port in a fix of this branch.
- *The loop's stop* (`system`'s outer loop, Wiki study 49 § 6, the
  user's option "2f" of 2026-12-03, and Wiki study 83, decision 5). The
  loop settles when the surface moves under
  $\max(0.01\ \mathrm{K}, \varepsilon_{T_s})$, $\varepsilon_{T_s}$ what
  the pass's equilibrium resolves of its surface (its search's tolerance
  over $|dN/dT_s|$ at its root, `FreeEquilibrium::surface_resolved_k`), on
  a pass whose ground balances (`FreeEquilibrium::balanced`), a regulated
  surface lies within the same of 288 K, and every level of the profile
  (the excess under the tropopause, the temperature above it, read at the
  same $\sigma$; a level that changed side of the tropopause between two
  passes is compared too, by the temperature each profile holds at that
  very level, `UpperProfile::moves`) moves between two passes by at most

  $$\max\left(\frac{\tau}{\max(\lambda_i, \Lambda_{floor})},\ 0.05\ \mathrm{K}\right)$$

  with $\tau$ the pass's held equilibrium's tolerance (`TOLERANCE_SHARE`
  of its outgoing flux at the start, floored) and $\lambda_i$ its Λ diagonal at
  level $i$ at its last iterate, floored as a step divides by it
  (`LAMBDA_FLOOR_W_M2_K`). The first term is the step the solve declines
  to take where a level gains under $\tau$: what it resolves there
  (`rce::resolved`). It runs from a few thousandths of a kelvin at thick
  levels to kelvins near the top of a thin air, where the 0.05 K stop
  alone asked the top level for fifty times what the solve resolves
  (study 49 §§ 5 and 6: at 0.4 au it runs from 2.7e-3 K at the deep
  levels to 2.35 K at the top, and up to 7.2 K); the 0.05 K
  (`RCE_PROFILE_TOLERANCE_K`, the design's "Stops": study 46 § 9's probe
  stop, extended by the design to every level) is kept as the floor, so
  the stop is never stricter than it was at the thin levels, and
  without it the deep levels (2.7e-3 K) would bind. A departure: the first term
  is a diagonal (Jacobi) estimate that
  ignores the coupling of the levels through Λ's other terms, not a
  strict bound (study 49 § 6). Open: at 0.96 au, regulated, with 5e-5 bar
  of CO₂, ε reaches 120 to 430 K in the upper levels (the air barely
  radiates, so the equilibrium's temperatures are practically
  undetermined there), and the stops of study 49's options end 5.4 K
  apart at 0.01 $p_s$ (156.07, 153.87, 153.07 and 150.67 K); where the
  true equilibrium lies there, and how far ε over- or under-states the
  equilibrium's error where Λ's off-diagonal terms are large, is not
  known. Measured with it in study 49 § 6, before Titan's haze by height
  and methane's moist adiabat, on study 49's loop: the census settled the
  Earth without O₂ in 4 passes, Earth in 4, the M-dwarf Earth in 3, Mars
  in 4 and Titan in 5, and seed 7 in 5.
- *Where the loop runs and how it ends* (`system`'s `rce_loop`, Wiki studies
  49 and 83). It runs on every settled climate except a body without air or
  whose ground lies above its exobase (`transport::collisionless`: a molecule
  leaving the ground upward meets less than one other, so the air neither
  convects nor has a profile, Gronoff et al. 2020, §§ 2.1.1.1 and 3.3.3;
  #1374), a runaway that keeps its water, a surface above water's critical
  point (647.096 K, `Source:` IAPWS R6-95) and a climate that did not
  converge: those end `skipped`. The climate found before it, on the column
  held at its skin, is its start. Each pass (study 83, decision 2, the
  coupling "K2" with "K3" for the collapse):
  - lights the current profile (the albedo and the heating,
    `upper_light`), the air holding what the last surface leaves it;
  - solves the equilibrium that sets the surface (`solve_rce_free`)
    from the current profile, the vapour, N₂, CH₄ and Ar following each
    surface its search tries (study 83 § 14, decision 1, extended from
    the vapour to every gas that condenses at the ground by the user's
    decision of 2026-12-28), its planet absorbing all the light its
    haze's disc intercepts, plus the internal heat: the equilibrium lays
    on its layers the light the stratosphere's methane and haze take, so
    no share is taken off (#1331, Wiki study 87). Its surface is the new
    $T_s$ and its profile the next one, with no relaxation;
  - finds the air's CO₂ within the pass, each CO₂ tried an equilibrium
    under the pass's light, heating and start. A regulated air (the
    carbonate thermostat) starts from its own CO₂, then the skin's
    thermostat retargeted on $288\ \mathrm{K} - (T_s - 288\ \mathrm{K})$
    (half or twice the CO₂ where the skin does not reach that target),
    then the secant in $\ln \mathrm{CO_2}$ until the root is bracketed and
    the Illinois rule (`root_within`), within the thermostat's own range,
    stopping at the first equilibrium whose surface lies within
    $\max(0.01\ \mathrm{K}, \varepsilon_{T_s})$ of 288 K. A thermostat
    followed by passes overshot on every regulated Earth of the census:
    its first surfaces carried the start's water, about 0.6 K (study 83
    § 14). Past a bound of its range the air keeps the bound's CO₂, and is
    regulated again once the equilibrium's surface crosses 288 K: the
    path the skin climate took is only the first one. A fixed amount of
    CO₂ (an inventory's, a frozen branch's, a thermostat's most) is not
    followed by passes either, its gain being over one (study 83 § 10):
    each pass runs the collapse's bracketed search (`collapse_search`),
    what the surface keeps being the CO₂ saturated at the equilibrium's
    surface;
  - rebuilds the settled climate at the pass's albedo and the settled
    emissivity, that of the equilibrium's grey ground (Wiki study 86).
    The slope of the outgoing flux with the surface's temperature, which
    sets the contrast between the equator and the poles and so the ice,
    is read on the column under the pass's profile.

  The loop ends `settled` (the stop above), `capped` after 30 passes
  (`RCE_PASS_CAP`, `Calibration:` "Calibrations of the equilibrium"
  below) or failed, by its reason (#925): `failed-rce` where the
  equilibrium finds none (a held solve of its search runs out of steps,
  or the search out of evaluations),
  `failed-collapse` where the collapse's search does not hold, and
  `failed-light` where no light heats the air, as under a whole sulphuric
  deck, or the column never reaches its skin on the first pass. Any end
  but `settled` and `skipped` restores the climate found before the loop,
  so a planet the loop cannot settle keeps the skin's temperature rather
  than a half-settled profile. The passes and the end are recorded, for
  every end, as `planet.climate.upper.passes` and
  `planet.climate.upper.end`. On a settled end the state (temperate,
  runaway, snowball...) is derived again on the climate the loop settles
  (`state_of`), and the frozen branch keeps the CO₂ of the branch solved
  (not the one its state would suggest). The boil's verdict reads the
  column held at its skin, never the loop's profile: the moist limit is
  the saturated troposphere's (Kasting 1988; study 83, decision 7,
  #1326).

  Measured before #1505 on the oracle's 16 archetypes, seeds 1 to 16 (1,194
  loops, against the loop that balanced the ground under a relaxed profile):
  722 settle, 366 are skipped (202 of them settled before, on airs under
  1.2e-12 bar, within 0.08 K of the skin's temperature), 89 fail for want of
  light, and 17 otherwise, 59 before. Three that settled no longer do. The six
  planets of `the_upper_air_census` settle in 3 to 5 passes,
  #850's 52 bar of CO₂ included, at 445.73 K. The reference Titan settles
  at 90.46 K, 90.44 K before, 91.74 K since #1505, and 94.66 K since
  #1550.

  Limitations:
  - *Two states of one Titan* (#1510), measured over its clean ice, before
    #1550. Over the ground of 0.2, on 80 levels a decade, Titan's own light
    gives one state and 1.3 times it two, 101.6 and 104.6 K (Wiki study
    107, section 3, before #1505). Over clean ice, under one light the loop can
    settle on a shallow convective layer (its top at 0.89 of the surface's
    pressure) or a deep one (0.22 to 0.32), by the profile it starts from.
    Under its own light Titan has only the deep one, at 91.74 K: the shallow
    one it had there, at 90.46 K, was the alternation of #1505. From 1.2 to
    1.35 times that light both stand: at 1.30, 100.4 K on the deep one and 97.1
    K on the shallow one. A grid of 80 levels a decade keeps both (100.5 and
    97.9 K), so they do not come from the grid, and raising the light can still
    cool the ground: 101.7 K at 1.35, 98.2 K at 1.40. Between the two, the
    ground's budget $N$ steps as the block changes depth, and a search can
    close its bracket on the step: the loop then follows that equilibrium's
    profile, and settles only on a later pass that balances. Which state a body
    takes follows from its start, the skin's climate.
  - *The most CO₂ of a thermostat* is still the maximum greenhouse of the
    column held at its skin. A cool star's ocean world (0.229 bar at most)
    stays at 285.04 K where the equilibrium would reach 288 K at 0.28 bar
    (#1532).

Earth at 288 K, its heating shaped by the sunlit hemisphere's beams (#954), its
loop let settle (measured under `CLOUD_EMISSIVITY` 0.845, in `science`'s test,
which repeats the equilibrium from the last profile until one takes no step,
not `system`'s loop): the solve from the skin column takes seven iterations
(six before #1505), then each repeat starts from the last one's profile and
radiates its water, and the repeats take 4, 1 and 0 iterations. `system`'s
loop, with its own stop, settles Earth in 4 passes (census). Against the global
mean of RFMIP's 100 present-day sites (each site interpolated linearly in `ln
p`, then weighted by its `profile_weight`; Pincus et al. 2016; study 46 § 10 at
1 hPa, Wiki study 54 § 1 below) and the U.S. Standard Atmosphere (AFGL
`afglus.dat`), a 45° N profile:

| Pressure (bar) | Settled (K) | First pass (K) | RFMIP global mean (K) | U.S. Standard (K) | Departure from RFMIP, settled (K) |
| --- | --- | --- | --- | --- | --- |
| 0.001 | 263.77 | 261.94 | 262.18 | 270.6 | +1.6 |
| 0.010 | 227.57 | 225.11 | 228.49 | 227.9 | −0.9 |
| 0.100 | 205.56 | 202.82 | 205.59 | 216.7 | 0.0 |

Settled, the tropopause is at 0.258 bar, 211.90 K, and the cold point at 0.1152
bar, 205.50 K (first pass: 212.07 K, and 202.78 K at 0.1027 bar). Before the
levels' gains were taken between the middles of their layers (#1505) the
settled column gave 263.76, 227.62 and 205.97 K, the tropopause at 212.30 K and
the cold point at 205.89 K (first pass 262.03, 225.16 and 202.92 K). Before
PIFM's closure and the beams' total (issues #989 and #727) the settled column
gave 262.86, 226.43 and 205.33 K (Wiki study 59 § 6; first pass 261.13, 223.97
and 202.35 K); before O₂, CH₄ and ozone's lines entered the shortwave (#955),
262.17, 225.75 and 203.86 K, the tropopause at 211.07 K and the cold point at
0.1027 bar, 203.82 K (first pass 260.45, 223.32 and 201.06 K). Under diffuse
light (before #954, Wiki study 56) the settled column gave 262.58, 224.47 and
203.29 K, the tropopause at 210.91 K and the cold point at 203.26 K (first pass
260.80, 222.01 and 200.49 K). Before Earth's ozone took RFMIP's global-mean
shape (#878, Wiki study 55), the first pass took seven iterations and the
settled column gave 264.47, 220.50 and 205.52 K, the tropopause at 211.97 K and
the cold point at 0.0915 bar, 205.47 K. The first pass radiates the skin's
water, not its own profile's, and does not balance its heating (the balance
test settles the loop first). Before the model Sun took TSIS-1's ultraviolet
(#877), the first pass took six iterations and gave 275.32, 223.33 and 203.45
K, the tropopause at 213.06 K and the cold point at 0.1027 bar, 203.44 K.

The stratopause and the lower stratosphere are held to RFMIP's global
mean (`STRATOPAUSE_WINDOW_K` and `LOWER_STRATOSPHERE_WINDOW_K` below).
Read against the U.S. Standard, the lower stratosphere looked 11.2 K cold
at 0.1 bar (accepted by the user on 2026-12-01 and 2026-12-02); RFMIP's
global mean is 11.1 K colder than the 45° N profile there, and the
settled column lies 0.03 K under it (0.4 K over before #1505, 0.3 K under
before #989, 1.7 K
under before #955, 2.3 K
under diffuse light before issue #954; 0.1 K before #878; study 54 § 1;
study 40's RFMIP
mean, interpolated differently, gives 205.6 K at 0.102 bar, below). The
emission-weighted mean, `(mean of T⁴)^¼`, is 0.5 to 0.9 K warmer
(206.47 K at 0.1 bar); the tests keep the mean of T.

At 0.01 bar the settled column is 0.9 K under RFMIP (2.1 K before
issue #989, 2.7 K before #955, 4.0 K before issue #954, 8.0 K before
issue #878), a departure,
documented and not asserted. Wiki study 54 (§§ 2-3) settled it again
one change at a time:

- *Ozone's shape, +4.0 K, done by #878.* The column laid the U.S.
  Standard's ozone (`afglus`) scaled to 300 DU: 5.94 ppmv at 10.27 hPa,
  against RFMIP's global 7.69 ppmv there (RFMIP's own column is
  294.6 DU). RFMIP's weighted shape at 300 DU settles 0.01 bar at
  224.47 K, 0.1 bar 2.2 K colder (203.28 K) and 1 hPa 1.9 K colder
  (262.58 K): the column lays it since #878 (Wiki study 55,
  [ozone.md](ozone.md), calibration 5).
- *Diffuse light, +1.7 K, +1.3 K of it done by #954.* The sunlight
  integrated over the sunlit hemisphere (24 beam cosines) instead of
  diffuse light settles 0.01 bar 1.6 to 1.7 K warmer, 0.1 bar 0.8 K
  warmer, 1 hPa 0.25 K warmer: right at 1 hPa (study 46 § 10), it
  shades the layers deeper in the Hartley band. The heating takes the
  beams' shape since #954, scaled to the diffuse light's total so that
  the budget closes: +1.28 K at 0.01 bar, +0.57 K at 0.1 bar, −0.41 K
  at 1 hPa (Wiki study 56; "The direct beam", the light at the top).
- *O₂, CH₄ and ozone's lines, +0.7 K, done by #955.* More of the
  light taken in the stratosphere: 0.01 bar settles 0.68 K warmer,
  0.1 bar 1.47 K, 1 hPa 0.69 K.
- *PIFM under the beams, +1.2 K, done by #989.* The layers' closure
  and the beams' own total (Wiki study 59) bring the air's share of
  the light within 0.5 % of an exact column (2.3 % short before), and
  the layers' heating within 0.1 to 1.9 % (1.4 to 4.8 % short): 0.01
  bar settles 1.20 K warmer, 0.1 bar 0.66 K, 1 hPa 0.90 K (study 59
  § 6). The share study 56 § 4 put on the diffuse light's total
  (about +0.45 K) is in it.
- *About −2.3 K left before #955*, closed by two estimates at the settled column's
  damping of about 0.095 K/day per K at 10 hPa (measured in the probes):
  the code heats RFMIP's 8.8-10.9 hPa layer 4 % under LBLRTM (2.324
  against 2.419 K/day, about −1.0 K; issue #955), and LBLRTM's net on
  RFMIP's observed temperatures is −0.145 K/day at 9.84 hPa (about
  −1.5 K, the observed layer lying over its radiative equilibrium).
  #955 brought the code's heating there to 2.357 K/day, #989 to
  2.386, 1.4 % under LBLRTM; the column lies 0.9 K under RFMIP, within
  the observed layer's own imbalance.

The cloud screen is not a cause: the mean of a clear and an overcast
column, weighted by the cover (0.682), settles within 0.03 K of the
single column from 0.2 bar to 1 hPa (study 54 § 3).

#### The equilibrium with a free surface

`solve_rce_free` (`radiation::rce_free`, Wiki study
[83](https://github.com/cyboooooorg/map-generator/wiki/83-rce-sets-surface-temperature),
the user's decisions of 2026-12-13 recorded in its § 12 and of
2026-12-14 in its § 14; issues #757, #850 and #1310) solves the
equilibrium that sets the surface temperature $T_s$ itself; each
evaluation of its search solves the equilibrium at a held surface, which
`solve_rce` solved alone until Wiki study 83's PR 2b removed it.
It is Manabe &
Strickler's (1964) scheme as Wiki study 82 reads it (their § 2b), for
the region that touches the ground: a convective region touching the ground
changes by its radiative gains plus the ground's net gain (their eq. 4,
the ground without heat capacity), and a stable level is in radiative
equilibrium (eq. 5b). The ground's block reaches the highest level at
or under the ground's adiabat, as konrad's hard adjustment does (Kluft
et al. 2019; the user's decision of 2026-12-15, Wiki study 83 § 17), so
a convective region over a stable layer (eq. 5a) joins it rather than
being fed by a floor (limitations below; #1365). The climate's loop
calls it ("Where the loop runs and how it ends", above);
it takes any grid (`Profile::on`), for a report of what the climate's
resolves (#1310): on 160 levels a decade against its 20, Titan's surface
is 0.05 K warmer (1.26 K before #1505), Mars's 0.22 K, and the regulated
Earths' CO₂ 7 to 9 % lower (`the_loops_grid_against_160_levels`).

- *The ground's block closes its own energy (S1, study 83 §§ 2 and 9,
  restricted by § 12).* Each step of `radiation::rce`'s Λ-iteration (its
  Anderson mixing, `STEP_CAP_K` and tolerance) is followed by a weighted
  isotonic fit that finds the ground's block. Each level's virtual
  surface temperature

  $$T_v = T_s + \frac{T - A}{s} = T_s \frac{T}{A},\quad s = \frac{A}{T_s},$$

  with $A$ the column's adiabat from $T_s$ and $s$ its sensitivity to
  $T_s$, must not fall upward: adjacent levels that break it are pooled
  (pool-adjacent-violators) with weights $w_i = \lambda_i s_i$, each
  level's Λ diagonal times its sensitivity, the ground's value pinned at
  $T_s$. A step moves level $i$ to $T_i + g_i/\lambda_i$ (its gain
  $g_i$), so a pooled block moves to

  $$T_v' = \frac{\sum_i w_i T_{v,i} + \sum_i g_i}{\sum_i w_i}$$

  by its summed gain over its summed weight. A level within
  `RADIATIVE_MARGIN_K` of the block under it joins it.
- *The ground's block reaches the highest floored level* (konrad's
  `HardAdjustment`, Kluft et al. 2019; the user's decision of
  2026-12-15, Wiki study 83 § 17). Its top is the higher of the fit's
  and $k_c$, the highest level where
  $T_i \le A(p_i) + \delta$ ($\delta$ `RADIATIVE_MARGIN_K`), konrad's
  `contop`, the highest level where the adiabat from the surface is
  warmer than the radiative temperature. Every level up to it is set on
  $A(T_s)$, a warmer radiative level under $k_c$ too, as konrad sets
  it; every level over it is warmer than $A$ and balances alone
  (eq. 5b). The solve stops when no level over the ground's block gains
  or loses more than the tolerance; the ground's block is not counted,
  the ground supplies it (eq. 4). Before it, the levels over the block
  kept `solve_rce`'s rule, $T = \max(T_{radiative}, A)$: a run floored
  on $A$ over a radiative layer lost energy the floor made up with heat
  no budget counted, so $N$ stepped by 12 to 28 W/m² where the layout
  changed, and both layouts were fixed points of the held solve (study
  83 § 17: from 5772 K's 16.7 bar of CO₂, +13.98 to −19.88 W/m², the
  floored run at −34.96 W/m²; with its gains counted, the step is
  0.25 W/m²). Variants measured there: billing the floored gains to
  $N$ kept the bistable layouts; pooling every block on its own adiabat
  without a floor (Akmaev 1991's fit; Malik et al. 2019) agreed with
  this rule within 0.15 K where it converged, but its layers flipped in
  and out of blocks, which Mollière et al.'s (2015, App. C) limit of two
  layers an iteration did not cure.
- *The surface.* The search marches, then runs regula falsi with the
  Illinois rule (Dowell & Jarratt 1971) in the variant of
  `balance::regula_falsi`, the end kept halved from its second
  retention running, on $N(T_s)$, the ground's block's own budget, eq. 4
  taken literally, each evaluation a held solve at the surface $T_s$ it
  tries:

  $$N = F_{abs} - \sum_{i \ge 1} h_i - m_0 + \sum_{i=1}^{k} g_i,$$

  the light reaching the ground (what the planet absorbs, $F_{abs}$, less the
  air levels' heating $h_i$, so the lower half of the lowest layer's heating
  with it), the infrared that leaves the ground's half of the lowest layer
  ($m_0 = F_\uparrow - F_\downarrow$ in that layer's middle, the half the
  levels' gains leave it), and the gains of the block's air levels, up to its
  top level $k$.
  By conservation $F_{abs} - OLR$ is $N$ plus every other level's gain,
  exactly (the Earth test checks it to 4e-14 W/m²); each of those gains is
  only under the held tolerance, and their sum grows with the levels (+0.04
  W/m² on the grey column below at 20 levels a decade, +1.9 at 800, when
  cut-off blocks were still pooled), so $N$ leaves them out. It stops when
  $|N|$ falls under `TOLERANCE_SHARE` of the light absorbed (at least
  `TOLERANCE_FLOOR_W_M2`). The first step is $N / (4 F_{abs} / T_s)$, a grey
  body's $dOLR/dT_s$ where it sends out what it absorbs; it and each step of
  the march (which follows its secant, the grey slope where the secant does
  not fall) move $T_s$ at most `STEP_CAP_K`. It fails
  (`RceFailure::NoSurfaceRoot`) after `SURFACE_EVALUATIONS`. When the bracket
  closes under `SURFACE_BRACKET_K` with $|N|$ still over the tolerance (a step
  in $N$, no root), it returns its last evaluation and says that it does not
  balance (`FreeEquilibrium::balanced`). What it resolves of $T_s$ is the
  tolerance over $|dN/dT_s|$, the slope of its last secant (study 83 decision
  5). Stepping $T_s$ inside the Λ-iteration failed in the probe: the block
  layout changed at almost every step (§ 9).
- *Each held solve of a search starts from the search's start* (the
  user's decision of 2026-12-14, study 83 § 14): the profile the caller
  gives (`previous`, the last pass's) or, without one, the skin's
  profile at the surface it tries, never the last evaluation's. Started
  from a nearby settled profile, a held solve stops in 0 to 3 steps on
  a budget about 1.5 W/m² off the one its own start gives (60 times the
  search's tolerance on the ozone Earth of study 83 § 14): false sign
  changes, and a root that depends on the path. On the test's Earth,
  from 288 and 296 K, the chained searches ended 0.061 K apart against
  0.020 K resolved; from one start they end 1e-4 K apart. With the
  water following the surface too, the search from 288 K takes 24 Λ
  steps where main's, chained and its water held, took 11; chained
  with the water following, it took 13, so the start costs about twice
  the steps.
- *The gases follow the surface* (the user's decision of 2026-12-14,
  study 83 § 14): `solve_rce_free` takes them as a function of $T_s$,
  the caller's law (the climate's vapour), and each held solve radiates
  the gases at the surface it tries. Only the infrared column follows
  $T_s$: the light absorbed and the air's heating are the caller's,
  set once per pass with the albedo (limitations below). Held at one
  surface's (the pass's), the column takes any surface under their
  water's dew point as saturated (`column`'s `saturated`, the case of a
  boiling surface, Kopparapu et al. 2013): every level saturated, no
  cold trap, and $N$ jumps there by 14 to 15.5 W/m² on 20 to 160
  levels a decade (study 83 § 14, the Earth without O₂), a step the
  search cannot cross. On the test's Earth at 20 levels, from 296 K
  with that surface's water held, $N$ jumps to +16.0 W/m² (by 17.5 W/m²,
  measured before #1505) at its dew point, 291.76 K, and the search
  closes there without balancing; following $T_s$, it balances at
  290.89 K.
- *A grey ground* (#1369, Wiki study 86, the user's decisions of
  2026-12-17). `solve_rce_free` takes the ground's infrared emissivity
  $\varepsilon$, held within `LEAST_EMISSIVITY` to 1 as the skin balance
  holds it, and the sweep sends up from the ground, per stream,

  $$F_\uparrow(0) = \varepsilon B(T_s) + (1 - \varepsilon) F_\downarrow(0),$$

  what it emits and what it reflects of the light the air sends down to
  it (Kirchhoff's law for an opaque grey surface): RTE+RRTMGP's
  `lw_solver_noscat_oneangle` (Pincus et al. 2019) and RRTMG_LW's
  `rtrnmc` (Mlawer et al. 1997; Iacono et al. 2008) write it per g-point,
  CLM5 for its ground (Lawrence et al. 2018, eq. 2.4.12). The sweep
  therefore runs down first, then up. The ground's block budget $N$
  takes it through $m_0$, whose upward streams start from this
  $F_\uparrow(0)$. At
  $\varepsilon = 1$ the fluxes are a black ground's to the bit, so the
  held equilibrium and the engines do not move. Before it, the column's
  ground was black: in study 83 PR 2b's census, the 14 settled loops on
  N₂ frost ($\varepsilon$ 0.80 to 0.90) sat 0 to 3.3 K under the skin
  climate's, within 0.13 K of the skin climate at $\varepsilon = 1$.
- *Whether the ground convects*, a definition it returns
  (`ground_convective`): whether the ground's block holds a level of
  air. Since the block reaches the highest level on the adiabat, a
  stable layer on the ground under such a level counts too.
- *No region is cut off from the ground* (#1365). Until main b1fd6b97 a region
  over the ground's block was flagged cut off when one of its levels sat on
  its floor, the ground's adiabat, which then fed it (study 82's defect; the
  user's decisions of 2026-12-14, study 83 § 13). The block now reaches the
  highest level on the adiabat, so no level above it can sit there, and the
  flag and its detector are gone (study 83 § 17). Study 83's decision 3, which
  ended the climate's loop `Failed` when the ground does not convect under a
  cut-off region (#850), cannot fire under this rule and is superseded, the
  user's decision of 2026-12-15; a boundary placed between levels (#1365)
  would bring a detector back. The detector's criterion stays in `column`:
  Manabe & Strickler (1964, § 2b) call a layer convective where its lapse rate
  reaches the critical one, and study 83 § 2 reads it on the column's levels,
  level $i + 1$ belonging to the convective region of level $i$ when

  $$T_{i+1} \le C_i(p_{i+1}) + \delta,$$

  $C_i$ the column's adiabat continued from $(p_i, T_i)$
  (`column::continued_adiabat`, the step `column_temperatures` takes):
  the air lifted is the column's at level $i$, its water, CO₂ and N₂
  shares. A level no warmer than the ground's adiabat condenses what
  that adiabat condenses there; a warmer one has its condensation
  decided afresh at $T_i$ by the step's own onsets, so it rises dry
  until it saturates. From a level of the ground's adiabat, $C_i$ lands
  on its next level to the bit. Deciding afresh on the adiabat too
  would miss by up to 0.011 K on Titan's column, where N₂'s frost curve
  sits 0.27 % over its liquid's at the triple point.
- *Ported from the probe* of study 83 § 9 (`probe_s1`, `adjust`, `pav`,
  `probe_s1_secant`, never committed), with ten departures (Wiki
  study 83 §§ 12, 14 and 17):
  1. The pooling margin is `RADIATIVE_MARGIN_K`, 1e-6 K (the probe's
     1e-9 K), in the plan the user approved.
  2. The sensitivity is the dry adiabat's $A / T_s$, exact for the grey
     column below, where the probe took a central difference of the
     column's adiabat over 1 K (a span no source gives). Accepted by the
     user on 2026-12-13.
  3. The step cap applies to the fitted step, not to each level's step
     before the fit. Capped first, the top level of Earth's mesospheric
     block, while such blocks were pooled, asked −23 K and kept −15 K:
     the block lost the energy the fit pools and stalled at
     −0.0366 W/m² over 400 steps. Accepted by the user on 2026-12-13.
  4. A bracket that closes under `SURFACE_BRACKET_K` without balancing
     the ground's block returns its last evaluation, as the probe did, but
     says so (`FreeEquilibrium::balanced`): $N$ steps there, it has no
     root. The user's decision of 2026-12-28, which replaces a failure
     accepted on 2026-12-13.
  5. $N$ is the ground's block's budget above, where the probe took
     $F_{abs} - OLR$. The user's decision of 2026-12-13.
  6. Only the ground's block is pooled; the probe also pooled blocks
     away from the ground. On Earth the fit pooled the mesosphere from
     9.2e-4 bar up: there the column's adiabat from 288 K has reached
     CO₂'s frost line, about 40 K, and falls more slowly in $\ln p$ than
     the mesosphere's 235 to 265 K, so $T_v$ fell upward and the fit bent
     a layer that is stable against the dry lapse rate through its own
     temperatures. The user's decision of 2026-12-13; the cut-off
     regions went to #1333, superseded by #1365.
  7. The march steps at most `STEP_CAP_K`, where the probe took four
     times it (60 K): the largest march step the probe measured was
     7.4 K (#850 at 80 levels a decade, 439.23 to 431.84 K). The user's
     decision of 2026-12-13.
  8. Each held solve starts from the search's start, where the probe
     started it from the last evaluation's profile (above). The user's
     decision of 2026-12-14.
  9. The gases follow the surface each held solve tries, where the
     probe held them at the pass's (above). The user's decision of
     2026-12-14.
  10. The ground's block reaches the highest level at or under the
      adiabat (above), where the probe floored the levels over it on the
      adiabat. The user's decision of 2026-12-15.

Validation (`rce_free_tests`), first on *Robinson & Catling's grey
column* (2012, § 2.6, "the simplest radiative-convective model"): no
light absorbed in the air, all of it, $F$, at the ground;
$\tau = \tau_0 (p/p_0)^n$ (eq. 6); the dry adiabat
$T = T_0 (p/p_0)^\beta$, $\beta = 2/7$ for a diatomic air (eqs. 7 and
9). Above the boundary $\tau_{rc}$, $\sigma T^4 = (F/2)(1 + D\tau)$ and
$F_\uparrow = (F/2)(2 + D\tau)$ (eqs. 24, 25); under it the upward flux
from the ground at $T_0$ (eqs. 12, 13), with $a = 4\beta/n$:

$$
F_\uparrow(\tau) = \sigma T_0^4 \left[e^{-D(\tau_0 - \tau)} +
  \frac{e^{D\tau}}{(D\tau_0)^a}
  \left(\Gamma(1+a, D\tau) - \Gamma(1+a, D\tau_0)\right)\right].
$$

Temperature and upward flux continuous at $\tau_{rc}$ (eqs. 27, 28), one
divided by the other, give eq. 30, with $x = D\tau_{rc}$ and
$X = D\tau_0$:

$$
\left(\frac{X}{x}\right)^a e^{-(X-x)}
  \left[1 + \frac{e^X}{X^a}\left(\Gamma(1+a, x) - \Gamma(1+a, X)\right)\right] =
  \frac{2 + x}{1 + x}.
$$

With $n = 8/7$, $a = 1$ and $\Gamma(2, y) = e^{-y}(1 + y)$, the left side
is $(1+x)/x - e^{-(X-x)}/x$, so eq. 30 reads $e^{X-x} = 1 + x$,
$X = x + \ln(1 + x)$, and eq. 27 gives
$\sigma T_0^4 = (F/2)(1 + x)\,X/x$. Re-derived from eqs. 12, 24 and 25
(the PDF's own eq. 30 extracts garbled) and cross-checked: eq. 30 solved
by quadrature finds $x$ = 1 and 3 at $X = 1 + \ln 2$ and $3 + \ln 4$;
for $X \to \infty$ it tends to eq. 31, whose roots at $a$ = 0.3, 0.4 and
0.5 are $D\tau_{rc}$ = 0.097, 0.240 and 0.481, under one as § 3.1 says,
higher in the air than Sagan's boundary $x/(1+x) = a$ (0.43, 0.67, 1.0)
as § 3.1 says, with no root at $a = 1$, where the grey radiative
equilibrium is nowhere unstable (eq. 32): the convection of the test is
the ground's alone. The test takes $D\tau_{rc} = 1$ (§ 3.1's line
between deep and shallow tropospheres), so $D\tau_0 = 1 + \ln 2$
($\tau_0$ = 1.020 at the column's diffusivity 1.66; only $D\tau$
enters), and $F$ the flux of a 255 K body: $T_0$ = 290.880 K,
$\tau_{rc}$ at level 10.01 on 50 levels a decade. The discrete grey
column, swept as the climate's is, finds 290.885 K (+0.005 K), its
ground's block to level 10. Then:

- *Earth's column* (`earth_upper_air` at each surface tried, its water
  at 77 % relative humidity; its heating on the skin column at 288 K,
  absorbing `EARTH_Q` times the co-albedo 0.720, 245 W/m²): 290.890 K
  in 4 evaluations from 288 K and the skin's profile, the ground's
  block (to level 12) balanced to +0.002 W/m² against 0.0245 (eq. 4),
  $T_s$ resolved to 0.0102 K; every level over the ground's block is
  radiative and balances alone within the tolerance (eq. 5b), the top
  sends out 0.12 W/m² more than the planet absorbs, the sum of what those
  levels are left with, and $F_{abs} - OLR - N - \sum_{i>k} g_i$ is
  1e-14 W/m², conservation to rounding. Study 83 § 9's Earths land near
  288 K because the probe gave each the light its settled climate
  absorbs; the test absorbs `EARTH_Q` × 0.720 = 245 W/m², a sourced
  co-albedo rather than a settled climate's, hence 290.9 K. Its water
  held at 288 K's and each held solve started from the last one's, the
  search found 289.700 K in 3 evaluations (11 Λ steps against 24).
- *A floored run over a stable layer.* A deep grey column ($n = 2$,
  collision-induced or pressure-broadened, Robinson & Catling 2012
  under eq. 6; $D\tau_0 = 10$), its light warming its lowest five
  levels, is held at 365.586 K, its adiabat 2.9 % under eq. 24's
  radiative temperature at the top of that layer (that temperature 3 %
  over it): the radiative equilibrium falls
  under the ground's adiabat over levels 10 to 33. The ground's block
  reaches level 28 and every level over it is radiative and balances
  alone, so $F_{abs} - OLR$ (−23.838 W/m²) is $N$ (−23.842 W/m²)
  within the summed tolerance of the 122 levels above. Under the floor
  of `solve_rce`, the block was the ground alone and the floored run
  kept $F_{abs} - OLR$ at −27.30 W/m² against $N$ = +14.35 W/m²:
  41.65 W/m² counted nowhere.
- *The path.* From 288 and 296 K, either side of the root, the two
  searches end within what each resolves (290.8904 and 290.8923 K), and
  so do the two started under the first one's settled profile, as a
  pass after the first is (290.1892 and 290.1905 K). With chained
  starts both pairs end apart (0.061 K against 0.020 K resolved, and
  0.029 against 0.022 K).
- *The dew point.* From 296 K with that surface's water held, the
  search closes on the jump at the water's dew point, unbalanced;
  with the water following $T_s$ it crosses that dew point and
  balances under it.
- *The continued adiabat.* The column's adiabat continued from each level of
  its own adiabat lands on the next one to the bit, on Earth (water's
  onset and triple point, CO₂'s frost aloft; on the climate's grid and
  the plateau's), Mars, a CO₂-rich air
  condensing from its surface, Titan and a saturated N₂ air over its
  liquid. A parcel warmer than the adiabat rises dry: on Earth's
  column held at 250 K, each level above 0.01 bar reaches the next on
  the dry adiabat within 0.01 K, and a tropospheric parcel warmed 5 K
  over the adiabat cools, never faster than a dry step. On the grey
  column, a run of levels on the ground's dry adiabat over an
  isothermal layer over the ground joins the ground's block, which
  reaches the run's top; without the run, or with a run on the adiabat
  continued from its own base, warmer than the ground's, no level is on
  the adiabat. Earth's equilibrium convects from its ground and does
  not pool its mesosphere, although $T_v$ falls upward there from
  5.8e-4 bar. A start whose top level is on the adiabat over warmer
  levels does not settle until the ground's block is on the adiabat.

Limitations:

- *The held tolerance limits fine grids.* Each level of a held solve
  keeps a gain under the tolerance, a temperature error
  $\tau / \lambda_i$ that grows as the levels thin. On the grey column
  the surface strays from $T_0$ by −0.073, +0.005, +0.014, +0.059,
  +0.060 and −0.325 K on 20, 50, 100, 200, 400 and 800 levels a decade;
  at 800, the ground's block ends 2 levels off $\tau_{rc}$'s. Each held
  solve started from the last one's profile, they strayed by −0.077,
  −0.018, +0.006, −0.071, −0.059 and +0.264 K, the block 2 to 4 levels
  off from 400 on.
  With $N = F_{abs} - OLR$ and cut-off blocks pooled, the leftover gains
  also added up (−0.074, +0.007, +0.014, −0.075 and +0.337 K on 20, 50,
  100, 200 and 800 levels, no root on 400). In a run of the test with a
  held tolerance a hundred times finer (not kept, with cut-off blocks
  still pooled), 400 and 800 levels landed within 0.001 and 0.004 K of
  $T_0$, their block on $\tau_{rc}$'s level, but 20 to 200 levels found
  a step in $N$ under the 1e-3 K bracket: a finer grid needs a finer
  held tolerance, and the block's top moving one level makes $N$ step
  by more than that finer tolerance. It bears on #850's several
  equilibria at one $T_s$ (study 83 § 9, measured on 40 to 160 levels),
  not measured again.
- *A stable layer under a convective region is erased.* Where the
  radiative equilibrium falls under the ground's adiabat over a stable
  layer (#850: a convective layer from about 1.8 to 1.0 bar over a
  stable one, Wiki study 82 § 2), the ground's block reaches the top of
  that region and sets the stable layer on the adiabat too, as konrad
  does: the region is not closed by its own eq. 5a. On study 81's
  CO₂-rich cases it settles 36 to 120 K over the skin; Titan's surface
  falls by 1.8 K (99.075 to 97.252 K), a correction the user accepted on
  2026-12-15 (study 83 § 17). A boundary placed between two levels,
  where temperature and upwelling flux are continuous (Robinson &
  Catling 2012, p. 4 and eqs. 27, 28), would keep the stable layer:
  #1365.
- *The ground is grey in every band.* The body's emissivity is a
  bolometric value (`N2_ICE_EMISSIVITY`, `frost_emissivity`), and the
  column takes it in every band, as RRTMG and RTE take one value per
  band when given no more; N₂ ice's emissivity depends on its grain
  size (Stansberry et al. 1996, source 160: pure β-N₂ 0.85 at 1 cm,
  0.40 at 1 mm), and no per-band value of the model's frosts is
  sourced. The Λ diagonal
  does not count a level's own light reflected by the ground and taken
  back by the level: it is an approximate operator, the fluxes are
  exact. In the bins left out the column is clear and nothing comes
  down to reflect; the tail's scattering part holds no downward flux, so
  neither the light the air scatters back down nor the cloud's is
  reflected there, a part only a column that sums every bin reaches
  (hot ones, not the cold frosts this is for). The climate's loop gives
  the column the body's emissivity (Wiki study 86).
- *Only the infrared follows the surface.* Within one search the light
  absorbed and the air's heating stay the caller's, set once per pass
  with the albedo, while the skin balance (`system`'s
  `climate::wet::wet_balance`) recomputes the light absorbed at each
  surface it tries. Following them at each surface tried would cost
  about 40 % per evaluation on Earth's column at 20 levels a decade
  (37.5 ms an `albedo::upper_shortwave` against 96 ms a held solve,
  release). Kept, the user's decision of 2026-12-14.
- *A held solve keeps its start's water.* The column's water aloft is set by
  its start's cold trap. From the skin's profile, whose cold trap sits at the
  skin (214.4 K on the test's Earth, against 204.4 K under a settled profile),
  the stratosphere holds about 1.8 times the water: at 290.5 K the settled
  start's air is 1 to 3 K warmer from 0.2 to 2e-4 bar, up to 5 K at the top
  level, $N$ is 1.48 W/m² higher from the skin, and the root lands 0.6 K warm
  (290.81 against 290.18 K), sixty times what the search resolves. It is not a
  loose stop: with the held stop ten and a hundred times tighter the gap is
  0.598 and 0.597 K. Restarted from the last search's profile, as each pass of
  the climate's loop starts from the last one's, the root settles in 2 to 3
  searches, at 290.189 K (290.206 K with the held stop a hundred times
  tighter). These were measured before #1505. Kept, the user's decision of
  2026-12-14: the loop's passes make the water consistent. Measured by a probe
  never committed.

#### Calibrations of the equilibrium

No sourced law gives the constants of a numerical scheme: they are the
ones study 46's probe fitted, kept as measured, and the tests' windows.
For each, what was searched and not found. Study 46 § 2 lists the
probe's numerical settings ("numerical settings"), all of which the
port takes.

- **`KEY_GASES` = 3, `KEY_DEPTH` = 1e-2, `WEAK_DEPTH` = 1e-6**
  (`column_sweep`). Study 46 § 2 searched the radiative-transfer codes it
  reviews (PICASO, AGNI, HELIOS, petitCODE) and found no published count
  of key gases or depth threshold for a sweep that expands the overlap
  from the column's own slant depths, so the values are the probe's,
  fitted against the full expansion on Earth's air only: three
  key gases give a net flux within 3.26e-4 W/m² of it at every level
  in 16 ms, two give 1.14 W/m² and four are exact in 91 ms. The depth
  thresholds were checked on Earth's air only, not on the other
  planets.
- **`RCE_PASS_CAP` = 30, `RCE_PROFILE_TOLERANCE_K` = 0.05 K**
  (`system`'s `climate`, the outer loop; doc comments there link this
  page). Fitted on Wiki study 49's measurements (§§ 4, 5, 6 and 8), on
  that study's loop, which relaxed each new profile, and from #720 the
  ground, by 0.7 toward the last (`RCE_RELAXATION`, study 46 § 3). Since
  study 83 the equilibrium sets the surface with its profile, and the
  relaxation is gone (the user's decision of 2026-12-28): on
  the census above, just before two last corrections of the loop, 0.7
  settled two loops more of 1,194 for 36 % more passes, and
  with or without it Titan settles under the 14 lights tried, 0.9 to 1.5
  times its own (#1471).
  - The cap, 30: the user's choice on study 49 § 8's census (14
    archetypes, seeds 1 to 16, 959 distinct loops run up to 30 passes).
    807 settled, the slowest in 23 passes, 4 still moved at 30 and 148
    failed. The first cap, 8, was kept on the few planets of study 49 § 6,
    which took at most 6 passes: it dropped 14 loops of the 20 the old
    rules gave up on. Since study 83, of the 722 loops that settle the
    slowest takes 23 passes, and 4 still move at 30.
  - No stop on an oscillation. The loop used to end on two successive
    moves of the surface of opposite sign, the second no smaller. The
    profile still settles under such moves: 6 of the 20 were given up
    that way and settled in 6 to 18 passes (study 49 § 8). For 10 of the
    20 the surface kept was more than 1 K from the one the loop settles
    on, 26 K at most.
  - Searched and not found, for both: a cap on the iterations or a stop
    on oscillating corrections in PICASO 3.0 (Mukherjee et al. 2023,
    § 2.2.1: a tolerance alone) and in CLIMA as Windsor et al. (2023,
    §§ 2.1 and 2.5) use it (a flux tolerance, "100+ iterative timesteps"
    recommended); a source for the convergence of an RCE's outer loop
    over a surface balance or a carbonate thermostat (study 49 § 4, § 6,
    "The literature").
  - The tolerance, 0.05 K, now the floor of each level's stop: the loop
    probe's rule (study 46 § 9, "Cost"), the design's "Stops" extending
    it to every level. The probe took it at the profile as a whole; study
    49 § 4 found it finer than what the equilibrium resolves at the top
    levels (0.06 to 0.1 K) and § 6 kept it as a floor
    under ε_i = τ / max(λ_i, `LAMBDA_FLOOR_W_M2_K`), so that the stop is
    never stricter than at 0.05 K where the equilibrium resolves less;
    where it resolves finer (deep levels, 2.7e-3 K) the floor binds.
    Searched and not found: a stop criterion for an outer loop around an
    RCE, and the per-level precision of a Λ-iteration's flux tolerance
    (study 49 § 6, "The literature"); ε_i is derived from the solver's
    own step rule (study 46 § 2).
- **`ANDERSON_DEPTH` = 3, `STEP_CAP_K` = 15, `RESTART_GROWTH` = 1.5,
  `MAX_ITERATIONS` = 60** (`rce`). Study 46 § 2 reviewed the schemes of
  PICASO, AGNI, HELIOS and petitCODE (Newton, time marching, a limit on
  the layers turning convective): none gives an iteration count, a mixing
  depth or a step cap to take. It measured on Earth: 12 iterations
  with depth 3 against 26 for the plain accelerated Λ-iteration, both
  converged; Earth, the M-dwarf Earth, the Earth without O₂, Mars and
  Titan all converged under the probe's settings. The restart changes
  the path, not the equilibrium reached; 60 steps is five times Earth's.
  `STEP_CAP_K` also caps the free surface's first step and each step of
  its march (`rce_free`, the user's decision of 2026-12-13, Wiki study
  83 § 12): the largest march step its probe measured was 7.4 K (#850
  at 80 levels a decade).
- **`SURFACE_EVALUATIONS` = 40, `SURFACE_BRACKET_K` = 1e-3 K**
  (`rce_free`, the search for the surface temperature; the user's
  choice of 2026-12-13). The probe's settings (Wiki study 83 §§ 9 and
  12), kept as measured. The solvers study 83 read give none for a
  bracketed search on $T_s$ over held equilibria: Nicholls et al. (2024,
  § 2.3) solve Newton–Raphson with $T_s$ among the unknowns, with step
  caps and line searches, and Manabe & Strickler (1964) march in time.
  Measured in the probe: the most a search took was 20 evaluations, on
  #850 (52 bar of CO₂) at 80 levels a decade, a search that ended on the
  1e-3 K bracket with $N$ = −0.71 W/m²; the others took 2 to 6 on the
  Earths, 2 to 3 on Mars, 3 to 8 on Titan and 5 to 11 on #850 at 20, 40
  and 160 levels, so 40 leaves twice the worst. The bracket's 1e-3 K
  was reached once, in that #850 search; it is a hundred times under
  the climate loop's 0.01 K on the surface. The march's steps take
  `STEP_CAP_K` (below), the grey body's slope a definition.
- **`TOLERANCE_SHARE` = 1e-4** (`rce`). The stop at a share of the
  outgoing infrared flux was searched for in the same codes and not
  found stated as a share. A tolerance of 0.002 W/m² is 8e-6 of Earth's
  outgoing flux but 1e-3 of Titan's; 1e-4 of the flux (0.025 W/m² on
  Earth) moves Earth's levels by under 0.4 K and halves the sweeps.
  The free surface's search (`rce_free`) takes the same share of the
  light the planet absorbs as its tolerance on the ground's block's
  budget $N$ (Wiki study 83 § 12; 0.0245 W/m² on Earth's 245 W/m²).
- **`TOLERANCE_FLOOR_W_M2` = 1e-6** (`rce`). The least tolerance, so
  that an air sending out next to nothing still has one a step can
  meet: the probe's `(TOLERANCE_SHARE * olr).max(1e-6)`, the tolerance
  fixed on the start's outgoing flux (study 46 § 2's numerical
  settings). Far under Earth's 0.024 W/m²; nothing to search for, a
  guard of the scheme.
- **`ANDERSON_RIDGE_K2` = 1e-10, `LAMBDA_FLOOR_W_M2_K` = 1e-9**
  (`rce`), **`RADIATIVE_MARGIN_K` = 1e-6** (`upper`). Guards of the
  scheme, study 46 § 2's numerical settings: a ridge on the mixing's
  normal equations so that two equal past steps leave them solvable
  (far under the squared steps), a floor on the Λ diagonal so that a
  level that neither emits nor absorbs divides by no zero, and the
  margin over the adiabat by which a level counts as radiative (the
  solve holds convective levels on the adiabat exactly). The free
  surface's fit (`rce_free`) takes `RADIATIVE_MARGIN_K` as its margin
  on the virtual surface temperatures too, a level no more than it over
  the block under it joining it (in the plan the user approved, Wiki
  study 83 § 12; the probe's was 1e-9 K), as the margin by which a
  level counts as on the adiabat when the ground's block reaches the
  highest such level (`floored_top`, study 83 § 17), and as how close
  to the adiabat that block must be before a held solve may stop. No
  source gives such guards.
- **`PLANCK_STEP_K` = 1** (`column_sweep`). The span of the central
  difference `B(T + ½) − B(T − ½)` that gives each band's `dB/dT` for
  the Λ diagonal. The probe's (study 46 § 2's numerical settings).
  The diagonal only scales the steps; the equilibrium is
  where the gains vanish, whatever the span.
- **`SIGMA_ROUNDING` = 1e-9** (`upper`, a
  bound rather than a fit). The share by which a level's
  $\sigma = p / p_s$ may exceed the tropopause's and still count as at
  it (the switch, above). A column's levels are products of at most
  1280 steps from its surface, each rounded within $2^{-53}$, so one
  level of two columns over different surfaces differs by under
  3 × 10⁻¹³; 1e-9 is far over that and far under a level's 11 % step.
- **The tests' windows.**
  - `SWEEP_TOLERANCE_W_M2` = 4e-4 and `CLOUDY_TOLERANCE_W_M2` = 3e-4
    (`column_sweep_tests`): the sweep's error measured above (3.41e-4
    and 3.26e-4 clear, 2.5e-4 cloudy), clear sky raised from the
    study's 3e-4 by the user on 2026-12-01. No published error of a
    key-gas sweep was found to hold it to.
  - `SMOOTH_FACTOR` = 3 (`column_tests`): the largest change of the
    outgoing flux between neighbouring surfaces may be at most 3 times
    the median, where a step at the switch would stand far above a
    smooth curve's changes (the spec's tier-1 test, approved by the
    user on 2026-12-01). The switch's fix measured 1.02 times; the step
    it removed, 17.2 times.
  - `STRATOPAUSE_WINDOW_K` = 5 (`rce_tests`): how far Earth's 1 hPa may
    lie from RFMIP's global mean, 262.18 K, the target since 2026-12-02
    (it was the U.S. Standard Atmosphere's 270.6 K). The user's choice
    (2026-12-01, kept on 2026-12-02), on the scale of study 46 § 4's
    departure from the standard atmosphere, 5 to 10 K. That scale is the
    lower stratosphere's, applied here at 1 hPa, where § 4 found the
    upper stratosphere right: it is a choice, not a measured error of
    the column at 1 hPa. Earth's settled loop gives 263.77 K, 1.59 K
    over the target (its first pass 261.94 K; 263.76 K before #1505; 262.86 K
    before #989, 262.17 K before #955; 262.58 K under diffuse light,
    before #954; 264.47 K
    before #878 laid Earth's ozone in
    RFMIP's global shape); two open errors remain:
    methane's water #879 (+0.7 K) warms the column, and LBLRTM's net
    −0.72 K/day on
    ERA-Interim's temperatures (about −3 K) lies in the target (study 46
    § 10). The shortwave deficit § 10 also counted (#880) was the RFMIP
    field's, not the column's (Wiki study 52).
    Searched and not found: a stated accuracy for a single global-mean
    column's stratopause.
  - `LOWER_STRATOSPHERE_WINDOW_K` = 3.5 (`rce_tests`): how far Earth's 0.1 bar
    may lie from RFMIP's global mean, 205.59 K (study 54 § 1). Chosen on
    2026-12-04 (the user left the value to the session): it holds Earth on both
    loops with the largest change an open issue was measured to bring, RFMIP's
    ozone shape of #878 (study 54 § 3), now in the code (study 55 § 3, the
    0.845 refit included). On the test's loop, the heating fixed on the skin
    column: 205.56 K since #1505 (0.03 K under; 205.97 K before; 203.86 K since
    #954, 203.29 K under diffuse light, 205.52 K before #878). On `system`'s
    loop, the heating recomputed each pass, it was 203.15 K before #989 (2.44 K
    under; 202.49 K under diffuse light), measured on #878's probe; the upper
    air census's Earth (0.21 bar of O₂, its CO₂ under the thermostat) gives
    206.52 K since #989, 205.84 K before. A reference off by the 11.1 K of the
    45° N profile falls outside. Searched and not found: a stated accuracy for
    a single global-mean column's lower stratosphere (study 46 § 7's 5 to 10 K
    is an expectation, against the U.S. Standard).

### The shortwave half: the Bond albedo

Starlight is visible and near infrared. The air does three things to it:
Rayleigh scattering, absorption (by water vapour, CO₂, O₂ and methane,
from 0.6 µm redward) and the scattering of clouds, hazes and decks. A planet's Bond
albedo is the share of all the starlight it reflects, over all directions
and all phases. It is also the *spherical albedo* of the planet, the
reflectance under light that comes from every direction, which is the
disc-average of the plane reflectance weighted by the light received
(Sobolev 1975, eq. 1.87, as cited by Zuluaga et al. 2022; the book itself
was not opened).

**The two-stream solution.** In a homogeneous layer of optical depth
$\tau$ and single-scattering albedo $\omega$, the two-stream approximation
follows an upward and a downward diffuse flux. The shortwave takes the
PIFM closure of Zdunkowski et al. (1980), as ECMWF's `ecRad` writes it
in `calc_two_stream_gammas_sw` (`radiation_two_stream.F90`, read
2026-12-06; the article itself was not opened):
$\gamma_1 = 2 - \omega(1.25 + 0.75g)$, $\gamma_2 = \omega(0.75 - 0.75g)$,
that is $\gamma_1 = 2 - 1.25\omega$ and $\gamma_2 = 0.75\omega$ for
Rayleigh's $g = 0$. With $\lambda = \sqrt{\gamma_1^2 - \gamma_2^2} =
\sqrt{(1-\omega)(4-\omega)}$, the layer's reflectance and
transmittance are (Meador & Weaver 1980, eqs. 25 and 26, quoted from the
ECMWF `ecRad` code that implements them):

$$
R = \frac{\gamma_2\sinh\lambda\tau}
         {\lambda\cosh\lambda\tau + \gamma_1\sinh\lambda\tau},\qquad
T = \frac{\lambda}
         {\lambda\cosh\lambda\tau + \gamma_1\sinh\lambda\tau}
$$

Stacking the layers, each with its own absorption and scattering, gives
the reflectance of the whole air over a surface of albedo $A_g$.

**In words.** A layer that only absorbs ($\omega = 0$) transmits
$e^{-2\tau}$ and reflects nothing: in a thin layer, isotropic light's
exact slant, $2E_3(\tau) \approx 1 - 2\tau$. A layer that only scatters
($\omega = 1$) reflects $0.75\tau/(1+0.75\tau)$ and absorbs nothing.

**Why PIFM under the beams** (issues #989 and #727, Wiki study 59, the
user's decision of 2026-12-06). Until then the layers took the
hemispheric coefficients of Toon et al. (1989) at the longwave's
diffusivity, $\gamma_1 = 1.66(1-\omega/2)$, $\gamma_2 = 0.83\omega$, lit
by diffuse light at the top. Study 59 measured five published closures
(Heng et al. 2014, Table 3; PIFM from `ecRad`) against an exact column
(its own scalar adding-doubling, 16 Gauss streams per hemisphere,
Rayleigh's phase function, on the shortwave column's own layers for
Earth), under diffuse light and under the four beams below:

| Closure, light | Clear albedo | Clear air | Layers, 1 to 300 hPa |
| --- | --- | --- | --- |
| $D$ = 1.66, diffuse total, beams' shape (before) | −0.0020 | −2.3 % | −1.4 to −4.8 % |
| $D$ = 2 (hemispheric), diffuse total, beams' shape | +0.0034 | +3.8 % | +2.4 to +4.2 % |
| $D$ = 2 (hemispheric), beams | −0.0020 | −0.5 % | −0.1 to −1.8 % |
| Quadrature ($D = \sqrt3$), diffuse total, beams' shape | −0.0008 | −1.0 % | −0.2 to −3.1 % |
| Eddington, beams | −0.0004 | −0.5 % | −0.1 to −2.1 % |
| PIFM, beams (now) | −0.0010 | −0.5 % | −0.1 to −1.9 % |

The exact column gives 0.14179 of albedo and 0.19547 of air under a clear sky
(under Earth's cloud layer, 0.28292 and 0.18027: PIFM under the beams −0.0005
and −0.2 %). Setting the diffusivity to 2, as #989 first asked, overshoots under
diffuse light: the light that has crossed absorbing layers is no longer
isotropic. Under the beams its air and layers are as close as PIFM's, but its
albedo lies 0.0020 under the exact column's, twice PIFM's gap (study 59 § 4).
Eddington's albedo lies nearer, but its $\gamma_2$ is −1/4 in a layer that only
absorbs, which then reflects a negative share (Heng et al. 2014, § 5.1); PIFM is
`ecRad`'s closure and CKDMIP's reference's (Hogan & Matricardi 2020). The
longwave keeps $D$ = 1.66 (its own studies), and so does the scattering part of
the column's sum past the longwave table (`column::beyond`).

**The direct beam.** The diffuse layer above lights every layer from
every direction at once. A single Sun at a zenith angle is a beam
(the albedo and the heating are lit by four beams over the sunlit
hemisphere, below; one beam serves the tests and the RFMIP sites' own
angles):
starlight arriving at a cosine of zenith angle $\mu_0$ crosses a layer
unscattered with probability $e^{-\tau/\mu_0}$, and the part it scatters
feeds the two diffuse streams. With $\gamma_3$ the share of the beam's
scattered light sent upward and $\gamma_4 = 1 - \gamma_3$,
$\alpha_1 = \gamma_1\gamma_4 + \gamma_2\gamma_3$,
$\alpha_2 = \gamma_1\gamma_3 + \gamma_2\gamma_4$, $k = \lambda$ and
$E = e^{-k\tau}$, $E_0 = e^{-\tau/\mu_0}$, the layer reflects and
transmits into the diffuse streams, per unit of the beam's flux on a
horizontal plane (Meador & Weaver 1980, eqs. 14 to 18, quoted from
`calc_reflectance_transmittance_sw` of ECMWF's `ecRad`, which writes them
multiplied through by $E$ against overflow and per unit of flux on a
plane facing the Sun, i.e. times $\mu_0$; the article itself was not
opened):

$$
R_{dir} = \frac{\omega\left[(1 - k\mu_0)(\alpha_2 + k\gamma_3) -
  (1 + k\mu_0)(\alpha_2 - k\gamma_3)E^2 -
  2kE(\gamma_3 - \alpha_2\mu_0)E_0\right]}
  {(1 - k^2\mu_0^2)\left[k + \gamma_1 + (k - \gamma_1)E^2\right]}
$$

$$
T_{dir,diff} = \frac{\omega\left[2kE(\gamma_4 + \alpha_1\mu_0) -
  E_0\left((1 + k\mu_0)(\alpha_1 + k\gamma_4) -
  (1 - k\mu_0)(\alpha_1 - k\gamma_4)E^2\right)\right]}
  {(1 - k^2\mu_0^2)\left[k + \gamma_1 + (k - \gamma_1)E^2\right]}
$$

and the unscattered beam goes on as $T_{dir,dir} = E_0$. The diffuse $R$
and $T$ are the ones above. Rayleigh's phase function is symmetric
forward and backward ($g = 0$): it scatters as much of the beam into each
hemisphere, so $\gamma_3 = 1/2$. That is the value of the PIFM closure
`ecRad` writes in `calc_two_stream_gammas_sw`,
$\gamma_3 = 1/2 - \tfrac34 g\mu_0$ (Zdunkowski et al. 1980, as cited
there; the article itself was not opened), at $g = 0$, with PIFM's
$\gamma_1$ and $\gamma_2$ above.

- *Its limits, the tests:* a pure absorber ($\omega = 0$) sends nothing
  into the diffuse streams and transmits $E_0$; a layer that only
  scatters ($\omega = 1$, so $\gamma_1 = \gamma_2$) loses nothing,
  $R_{dir} + T_{dir,diff} + E_0 = 1$.
- *Its singularity:* both fractions are 0/0 where $k\mu_0 = 1$. `ecRad`
  moves $\mu_0$ by ten machine epsilons when $|1 - k\mu_0|$ is within a
  thousand of them, then clips $R_{dir}$ to $[0, 1]$ and $T_{dir,diff}$
  to $[0, 1 - R_{dir}]$. The app does the same: there the layer is the
  one of a $\mu_0$ a few machine epsilons off, continuous across the
  singularity but not its exact limit.
- *The layers together:* the adding method of `adding_ica_sw` in `ecRad`
  (after Lacis & Hansen 1974 and Shonk & Hogan 2008, as cited there).
  - The beam is carried down by the product of the $E_0$.
  - From the ground up, it carries the diffuse albedo of everything below
    each interface, $A_i = R + T^2 A_{i+1}/(1 - R A_{i+1})$, and the
    upward flux the beam makes below it,
    $S_i = R_{dir} F_{dir,i} + T\,(S_{i+1} + A_{i+1} T_{dir,diff}
    F_{dir,i})/(1 - R A_{i+1})$.
  - The ground reflects the beam and the diffuse light alike.
  - Then, from the top down, the diffuse downward flux is
    $(T F_{dn,i} + R S_{i+1} + T_{dir,diff} F_{dir,i})/(1 - R A_{i+1})$
    and the upward one $A_{i+1} F_{dn,i+1} + S_{i+1}$.
- *The angle:* a global-mean column has no Sun of its own. Cronin (2014)
  takes as reference the absorption-weighted angle, the one whose albedo
  is the planet's mean, and finds it "usually between the
  daytime-weighted and insolation-weighted zenith angles but much closer
  to the insolation-weighted" (abstract): 0.550 to 0.686 in his Table 1.
  The insolation-weighted cosine, $\mu_0 = 2/3$ with the beam set so that
  its flux times $\mu_0$ is $S_0/4$, biases the albedo by −1.40 to +0.37
  percentage points there (−0.53 for RRTM's clear U.S. Standard
  Atmosphere), the daytime-weighted $1/2$ by +0.56 to +7.77.
- *The light at the top* (#989 and #727, Wiki study 59, the user's
  decision of 2026-12-06; before, since #851, #852 and #954, the albedo
  and the heating's total were lit by diffuse light and the heating took
  the beams' shape scaled to it). The albedo (`Paths::budget`), the light
  the air absorbs (its haze's included) and the heating of each layer
  (`Paths::fluxes_lit`) are lit by the sunlit hemisphere's four beams
  (`Paths::fluxes_lit` over `HEMISPHERE_BEAMS`'s cosines, weighted),
  through the same layers and paths.
  - The global mean over the sunlit hemisphere is
    $2\int_0^1 \mu_0 F(\mu_0)\,d\mu_0$, $F$ the light under a beam at
    $\mu_0$. In an exact transfer that is diffuse light from every
    direction, the set-up of a Bond albedo: study 59's exact column gives
    the same albedo under both within 0.0001. The two-stream layers do
    not keep the identity: under diffuse light their closure carries the
    whole light, under the beams only what the air scatters, the beam
    itself crossing each layer exactly ($e^{-\tau/\mu_0}$). Lit by the
    beams, the old layers already came within 0.0002 of the exact
    clear-sky albedo where diffuse light gave −0.0020 (study 59 § 4).
  - One beam is not enough. A single beam at $\mu_0 = 2/3$ falls 0.0075
    below the exact column's clear-sky albedo of Earth (study 34, issue
    #727), and Cronin (2014, § 5) finds that, under clouds, "a single
    value of μ cannot simultaneously match both the planetary albedo and
    the partitioning of absorbed shortwave radiation". Cronin's
    $\mu_0 = 2/3$ is the one-point Gauss rule with the weight $\mu_0$
    (study 56 § 2).
  - The rule, `HEMISPHERE_BEAMS`: four Gauss-Legendre points on
    $[0, 1]$ of $2\mu_0 F(\mu_0)$ (Abramowitz & Stegun 1964,
    § 25.4.29), $\mu_0$ = 0.0694, 0.3300, 0.6700 and 0.9306, weighted
    0.0242, 0.2152, 0.4369 and 0.3237. Against 24 beams at the midpoints
    of $[0, 1]$ (within 0.11 % of 96), it held the heating's shape
    within 0.22 % at $10^{-3}$, $10^{-2}$ and $10^{-1}$ of the surface
    pressure on the census's columns (Earth with and without O₂, under
    a 3300 K host, Mars, a 52 bar CO₂ Earth), and Earth's equilibrium
    within 0.06 K from 0.2 bar to 1 hPa on both loops; the exact
    column's four beams give its diffuse light's albedo within 0.0001.
    Two points also met the user's criterion (0.1 K at 0.1 bar, 0.01 bar
    and 1 hPa, 2 % of heating) but moved the oxygenated Earth's cold
    point in the census from 0.117 to 0.147 bar; four were chosen for
    about the same cost (study 56 §§ 3, 6;
    `the_hemispheres_beams_shape_the_heating`).
  - The albedo's paths are walked under each beam: the layers' beam
    fractions depend on $\mu_0$, their depths do not.
- *The pair with no angle:* the water clouds' layer is one calibrated
  reflectance and transmission pair, which says nothing of angles. It
  reflects the beam into the diffuse stream at its $R$ and passes it on
  as a beam at its $T$, with no slant of its own. Turning all the light
  it passes diffuse instead would make the albedo jump as the cloud
  cover leaves zero (by about 0.0016 on Earth), a step the climate's root
  finders would meet. The water clouds' share is a cover times an
  albedo: most of what it passes is the clear sky's, still a beam. The
  haze was such a pair on top of the column until #750; it now lies in
  the layers ("The haze by height").
- *Ozone in every layer:* the ozone lies in the layers of the column, each
  piece taking its share of the molecules of the air's ozone profile,
  rather than above the air as one pure absorber. Each piece's column is
  the mean of its two levels' ozone times its span; the top piece also
  takes what lies above the top level, so that the pieces add up to the
  whole column. Ozone's lines in the shortwave table (#955), integrated
  between the levels, take the same column: the top piece adds the ozone
  above the top level at the top level's rate (`OzoneColumns::hold`;
  Earth's shortwave column stops at 1 % of the surface pressure, above
  which lies a large share of its ozone). Where the air's column is less
  than the levels lay out (the trapezoid's own error), every piece is
  scaled down by the same share instead. Its cross-sections are those of
  223 K in every layer for the albedo (`OZONE_LAYER_K`); under an upper
  profile each piece takes its own temperature, the mean of its two
  levels' (the top piece its lower level's), interpolated in the table's
  eleven temperatures and held at 193 and 293 K outside them (#852). They
  are merged with the CO₂ and the water under the same overlap as the
  gases'. Ozone at the top of the air alone would have heated the
  stratosphere's levels as if they sat under all of it.
- *The fluxes at every level* (`Paths::fluxes_lit`): the same layers, paths
  and weights as the albedo, lit by one beam at the top, give by the
  adding method the downward and the upward flux at each interface of
  the column, from which the heating of a layer follows; the heating
  sums them over the hemisphere's four beams, weighted. Under the same
  light, the light reflected at the top and the light the air absorbs
  (the net flux at the top less that at the ground) are the budget's,
  to rounding (the tests `the_fluxes_close_on_the_budget`, one beam,
  and `the_hemispheres_fluxes_close_on_the_budget`, the four).
  - The heating is checked against LBLRTM on RFMIP's field at present
    day, each site lit at its own zenith angle (study 46, § 1). The
    app's own figures, with ozone's cross-sections at each site's
    temperatures and the field's top piece cut (below): the mean
    absolute error above 200 hPa is 0.079 K/day, and the layer around 1
    hPa is 0.45 % over LBLRTM
    (`the_heating_above_200_hpa_follows_line_by_line` prints them).
  - *The field's top piece.* RFMIP's top level lies at 0.01 Pa and the
    next at 20 Pa, 3.3 decades apart. The shortwave lays a piece's ozone
    as the mean of its two levels' per unit `ln p` times its span, which
    across that one piece lays 7.4 times the ozone of RFMIP's top layer,
    1.46 times RFMIP's ozone above 0.956 hPa, and shaded the stratopause:
    the layer read 9.4 % under LBLRTM, and the mean error 0.223 K/day
    (Wiki study 52, issue #880). The test cuts that piece into
    `TOP_PIECE_LEVELS` more levels even in `ln p`, each row and its
    ozone interpolated linearly in `ln p`. The engine's columns are even
    in `ln p`: under an upper profile (20 levels per decade) the same
    rule errs by about 0.1 % per piece; the albedo's column (3 per
    decade) lays 4.9 % too much per piece, and its top piece takes the
    rest of the whole column, so its total is exact. No output of the
    engine changed (study 52 § 5).
  - The +15 % before #877 was the model Sun's 31 % more light in
    ozone's Hartley band (study 46 § 1) on top of that artefact.
  - The radiative-convective equilibrium of #852 reads the fluxes: its
    heating of each level and the albedo of the loop's passes.

**Rayleigh scattering.** Molecules much smaller than the wavelength scatter
light with a cross-section that falls as $\lambda^{-4}$, so the blue is
scattered more than the red. For a gas of refractive index $n$, with $N$
the number density and $F_K$ the King factor that corrects for the
molecule's shape (Sneep & Ubachs 2005; He et al. 2021):

$$
\sigma(\lambda) = \frac{24\pi^3}{\lambda^4 N^2}
  \left(\frac{n^2-1}{n^2+2}\right)^2 F_K
$$

The optical depth of a column of pressure $p$ is then $\tau_R = \sigma\,p /
(\mu\,m_u\,g)$, with $\mu$ the mean molecular mass of the gas, $m_u$ the
atomic mass unit and $g$ the gravity. On Earth, at 550 nm, this optical
depth is 0.0972 at sea level in the 1962 U.S. Standard Atmosphere, 0.0969
to 0.0977 in the five other models (Bucholtz 1995, Table 4).

**Per-gas data.** $N$ is the number density at which $n$ was measured: the
ratio $(n^2-1)/N$ does not depend on it, so neither does $\sigma$. At
1013.25 hPa, $N = p/(k_B T)$ is $2.546\,899 \times 10^{19}$ cm⁻³ at
288.15 K (He et al. 2021, Table 1 note) and the Loschmidt constant
$2.686\,780 \times 10^{19}$ cm⁻³ at 273.15 K (CODATA 2018, exact). The
older papers reduce their refractivities to "the density of hydrogen at
0° C. and 76 cm." times the molecular-weight ratio (Cuthbertson &
Cuthbertson 1914, p. 5), that is, to the Loschmidt density of an ideal
gas. In the formulas, $\nu$ is the wavenumber in cm⁻¹, $s$ the wavenumber
in µm⁻¹ and $f = c/\lambda$ the frequency in s⁻¹; $\sigma(550)$ is
computed from each row with the formula above, in $10^{-27}$ cm² per
molecule. Eight gases enter the Rayleigh sum, H₂O included (legacy left
it out), and argon with its partial pressure since study 29 (the test
`the_columns_sum_scatters_with_its_argon` checks the column's own sum on
Bucholtz's 0.0972). Argon's molar mass, 39.95 g/mol, also weighs the
levels of the column; it is the CIAAW abridged standard atomic weight (2024,
after the IUPAC Atomic Weights 2021, read 2026-11-23). Bucholtz's 0.0972
is for an air with its argon: without it, Earth's column scatters about
0.8 % less (0.93 % of the molecules at 0.86 of N₂'s cross-section,
derived).

| Gas | Refractive index | Valid | Measured at | $F_K$ | Source | $\sigma(550)$ |
| --- | --- | --- | --- | --- | --- | --- |
| N₂ | $10^8(n-1) = 6497.378 + 3\,073\,864.9/(144 - s^2)$ | 468-2059 nm | 15 °C, 760 Torr | $1.034 + 3.17\times10^{-12}\nu^2$ | $n$: Peck & Khanna 1966 (abstract); $F_K$: Bates 1984 in He et al. 2021, Table 1 | 4.633 |
| O₂ | $10^8(n-1) = 20\,564.8 + 2.480899\times10^{13}/(4.09\times10^9 - \nu^2)$ | 288-546 nm | 0 °C, 1013.25 hPa | $1.09 + 1.385\times10^{-11}\nu^2 + 1.448\times10^{-20}\nu^4$ | He et al. 2021, Table 1 (Bates 1984; Sneep & Ubachs 2005) | 4.049 |
| Ar | $10^7(n-1) = 643.2135 + 286\,060.21/(144 - s^2)$ | 468-2059 nm | 15 °C, 760 Torr | 1 (atom) | $n$: Peck & Fisher 1964 (abstract); $F_K$: He et al. 2021, §2.3 | 3.991 |
| CO₂ | $n-1 = 1.1427\times10^3\,[5799.25/(128\,908.9^2-\nu^2) + 120.05/(89\,223.8^2-\nu^2) + 5.3334/(75\,037.5^2-\nu^2) + 4.3244/(67\,837.7^2-\nu^2) + 1.218145\times10^{-5}/(2418.136^2-\nu^2)]$ | 181-254 nm as printed; measured 333-725 nm | 15 °C, 1013.25 hPa | $1.1364 + 2.53\times10^{-11}\nu^2$ | He et al. 2021, Table 1 (Bideau-Mehu et al. 1973; Alms et al. 1975) | 11.64 |
| CH₄ | $10^8(n-1) = 4869.8 + 4.1023\times10^{14}/(1.133\times10^{10} - \nu^2)$ | 250-650 nm | 15 °C, 1013.25 hPa | 1 | He et al. 2021, Table 1 (Sneep & Ubachs 2005; Wilmouth & Sayres 2020) | 9.905 |
| H₂O | IAPWS R9-97, eq. (1) and Table 1, low-density limit (below) | 200-1100 nm | any density | 1.0010 | $n$: IAPWS 1997; $F_K$: Murphy 1977 | 3.335 |
| NH₃ | $n-1 = 2.9658\times10^{27}/(8135.3\times10^{27} - f^2)$ | 480-671 nm | 0 °C, 760 mm, ideal | 1.0032 (ab initio) | $n$: Cuthbertson & Cuthbertson 1914, p. 22; $F_K$: Chong 2018, Table 4 | 7.191 |
| SO₂ | $n-1 = 5.728\times10^{27}/(8929\times10^{27} - f^2)$ | 500-670 nm | 0 °C, 760 mm, ideal | 1.062 (ab initio) | $n$: Cuthbertson & Cuthbertson 1910, p. 172; $F_K$: Chong 2018, Table 4 | 23.41 |

Notes on the rows:

- **N₂.** He et al. (2021) print the ultraviolet fit of Bates (1984),
  $10^8(n-1) = 5677.465 + 318.81874\times10^{12}/(1.44\times10^{10} -
  \nu^2)$, valid for 21 360-39 370 cm⁻¹ (254-468 nm). At 550 nm the
  visible fit of Peck & Khanna applies; the ultraviolet one, extrapolated,
  gives 4.631, 0.05 % lower. Peck & Khanna's abstract states 15 °C but
  not the pressure; 760 Torr is the refractiveindex.info transcription.
- **O₂.** 550 nm (18 182 cm⁻¹) lies 0.7 % below the printed range; He et
  al. use the same fit up to 725 nm, and it matches their measurement at
  660 nm within 1.3 % (below). The refractive index is at 273.15 K, so
  $N$ is the Loschmidt constant (He et al. 2021, Table 1 note).
- **CO₂.** He et al. print 39 417-55 340 cm⁻¹ as the range of the fit,
  but their measurements from 333 to 725 nm agree with it (below).
- **King factor from a depolarization ratio or an anisotropy.** With
  $\bar\alpha$ the mean polarizability and $\gamma$ its anisotropy
  ($\gamma = \alpha_\parallel - \alpha_\perp$ for a symmetric top; for
  any molecule $\gamma^2 = \tfrac12[(\alpha_{xx}-\alpha_{yy})^2 +
  (\alpha_{yy}-\alpha_{zz})^2 + (\alpha_{zz}-\alpha_{xx})^2]$, Chong
  2018, eq. 1), $\varepsilon = (\gamma/\bar\alpha)^2$. For unpolarized
  incident light the depolarization ratio at 90° is
  $\rho_n = 6\varepsilon/(45+7\varepsilon)$ (Chance 2012, §9), and
  $F_K = (6+3\rho_n)/(6-7\rho_n)$ (Bodhaine et al. 1999, eq. 2), that
  is $F_K = 1 + 2\varepsilon/9$. For vertically polarized incident light,
  the same table (Chance 2012, after Kattawar et al. 1981) gives the ratio
  of the horizontal to the vertical scattered intensity
  $\rho_l = 12\varepsilon/(180+16\varepsilon)$, so
  $F_K = (3+6\rho_l)/(3-4\rho_l)$. The two conventions differ by a
  factor of about 2 in $\rho$: a ratio must be converted with the
  formula of its own convention.
- **H₂O.** IAPWS gives the Lorentz–Lorenz function directly:
  $(n^2-1)/(n^2+2) = \bar\rho\,L(\bar\rho, \bar T, \bar\lambda)$, with
  $\bar\rho = \rho/(1000$ kg m⁻³$)$, $\bar T = T/273.15$ K,
  $\bar\lambda = \lambda/0.589$ µm and
  $L = a_0 + a_1\bar\rho + a_2\bar T + a_3\bar\lambda^2\bar T +
  a_4/\bar\lambda^2 + a_5/(\bar\lambda^2-\bar\lambda_{UV}^2) +
  a_6/(\bar\lambda^2-\bar\lambda_{IR}^2) + a_7\bar\rho^2$;
  $a_0 = 0.244\,257\,733$, $a_1 = 9.746\,344\,76\times10^{-3}$,
  $a_2 = -3.732\,349\,96\times10^{-3}$, $a_3 = 2.686\,784\,72\times10^{-4}$,
  $a_4 = 1.589\,205\,70\times10^{-3}$, $a_5 = 2.459\,342\,59\times10^{-3}$,
  $a_6 = 0.900\,704\,920$, $a_7 = -1.666\,262\,19\times10^{-2}$,
  $\bar\lambda_{UV} = 0.229\,202\,0$, $\bar\lambda_{IR} = 5.432\,937$
  (IAPWS 1997, Table 1; range −12 to 500 °C, 0 to 1060 kg/m³). In a
  vapour, $\bar\rho \to 0$ and $\bar\rho/N = m_{H_2O}/(1000$ kg m⁻³$)$,
  so $\sigma$ needs no density: 3.341 at 273.15 K, 3.335 at 288.15 K,
  3.330 at 300 K. IAPWS lists no vapour data at 0.4-0.7 µm below 100 °C
  (Table 2, "no supporting data"). Murphy (1977) measured a depolarization
  ratio of $(3.0 \pm 1.4)\times10^{-4}$ and gives the principal
  polarizabilities at 514.5 nm, 1.468, 1.415 and 1.528 Å³ (abstract).
  These give $\varepsilon = 0.00444$, hence $\rho_l = 2.96\times10^{-4}$
  and $\rho_n = 5.9\times10^{-4}$: Murphy's ratio is the polarized one,
  and $F_K = 1 + 2\varepsilon/9 = 1.0010$. Ranjan & Sasselov (2017,
  Appendix A.3) put it in the natural-light formula (1.0005), 0.05 % lower.
  Cuthbertson & Cuthbertson (1914, Table VIII), who
  measured steam at 480-671 nm, give $n-1 = 2.62707\times10^{27}/
  (10\,697\times10^{27} - f^2)$, that is $\sigma(550) = 3.198$, 4.1 %
  under IAPWS: $n-1$ at 546.1 nm and the Loschmidt density is
  $2.527\times10^{-4}$ against IAPWS's $2.583\times10^{-4}$.
- **NH₃ and SO₂.** No measured depolarization ratio of NH₃ was read
  (Bogaard et al. 1978 do not list it; Hohm 1994 is closed access), and
  none of SO₂ at first hand. Their $F_K$ come from the ab initio
  static polarizability tensors of Chong (2018, Table 4,
  CCSD(T)/daug-cc-pVTZ at the CCSD(T)/cc-pVQZ geometry, in bohr³): NH₃
  $\bar\alpha = 14.16$, $\gamma = 1.71$, so $\varepsilon = 0.0146$
  and $F_K = 1.0032$; SO₂ $\bar\alpha = 26.04$, $\gamma = 13.74$, so
  $\varepsilon = 0.278$ and $F_K = 1.062$. The same table's density
  functional (SAOP/et-QZ3P-3DIFFUSE) gives 1.0013 and 1.087. For H₂O,
  CCSD(T) gives 1.0007 against Murphy's measured 1.0010, so the method
  may underestimate $F_K - 1$; for SO₂ the spread between the two methods
  (2.4 % on $\sigma$) is the uncertainty to keep. Chong's values are
  static ($\omega = 0$), read in the submitted manuscript. A
  second-hand measured value agrees: Ranjan & Sasselov's code
  (`extract_cross_sections.py` in `sukritranjan/ranjansasselov2016b` on
  GitHub) quotes a depolarization ratio of 0.0185 for SO₂ at 514.5 nm
  "from Table 1 of Bogaard et al (1978)". Read as $\rho_l$ it gives
  $F_K = 1.063$; read as $\rho_n$, 1.032. Bogaard et al. (1978) is closed
  access and was not opened, so its convention is not confirmed.

**Checks.**

- He et al. (2021, Table 2) list, at 532 nm, their own values from these
  rows and their broadband cavity measurements (in $10^{-27}$ cm²): O₂
  4.642 computed (4.642 here) and 4.55 measured; CO₂ 13.32 (13.34 here)
  and 13.3; CH₄ 11.34 (11.36 here) and 11.3. At 660 nm: O₂ 1.924 and
  1.95, CO₂ 5.516 and 5.52, CH₄ 4.693 and 4.68. The 0.15 % gap for CO₂
  and CH₄ was not traced.
- Dry air of 78.08 % N₂, 20.95 % O₂, 9340 ppm Ar and 420 ppm CO₂ (NASA
  Earth fact sheet) gives $\sigma(550) = 4.508\times10^{-27}$ cm², against
  4.509 for standard air at 288.15 K and 1013.25 hPa (Bucholtz 1995,
  Table 2): −0.02 %. Its optical depth at 1013 hPa and $g = 9.80665$
  m/s² is 0.0968, against 0.0972 for the U.S. Standard Atmosphere
  (Bucholtz 1995, Table 4): −0.4 %.
- No measured cross-section of N₂, H₂O, NH₃ or SO₂ was read: Sneep &
  Ubachs (2005) and Thalman et al. (2014) are closed access.

**Orders of magnitude.** Per molecule, relative to N₂ at 550 nm: O₂ 0.874,
Ar 0.861, H₂O 0.720, NH₃ 1.55, CH₄ 2.14, CO₂ 2.51 (2.51 at 532 nm too),
SO₂ 5.05. A bar of pure gas at $g = 9.80665$ m/s² has a depth of 0.102
for N₂, 0.078 for O₂, 0.162 for CO₂, 0.379 for CH₄, 0.114 for H₂O, 0.259
for NH₃ and 0.224 for SO₂. Kopparapu et al. (2013, §2.2.1) write that CO₂ is "2.5
times better than air" (air scatters 2.7 % less than N₂ per molecule).
This makes a thick CO₂ air cool the planet by reflecting
its light, the cause of the maximum greenhouse.

**Absorption of the near infrared.** Past 0.6 µm, water vapour, CO₂, O₂
and methane absorb in bands, with the same ingredients as in the infrared: a
correlated-k table of lines (in the app's case, built from the same HITRAN
lists), the MT_CKD continua and, for CO₂ pairs, CIA. The light that the air
absorbs is absorbed by the planet, so it counts as absorbed, not reflected.
This is why a red star's planet, whose light is mostly near infrared, has
a lower albedo: Kopparapu et al. (2013, §4.1) credit it to "the minimal
amount of Rayleigh scattering and the high near-IR absorption". Blue light
is scattered here, and ultraviolet and visible light are absorbed by the
ozone an oxygen air holds, in every layer of the column
([ozone.md](ozone.md)); O₂'s bands (A, B, γ, 1.27 µm) and pairs are in
the shortwave table since #955 (below, "Oxygen, methane and ozone's lines
in the shortwave").

**Orders of magnitude.** Earth's clear-sky air absorbs 72 ± 3 W/m² of the
340 that reach it, with its ozone and aerosols (Kim & Ramanathan 2008);
CERES gives 73.0 W/m² clear-sky and 77.1 all-sky (Kato et al. 2018).

**Clear-sky absorption by absorber.** The app's shortwave absorbs only
in water vapour, CO₂, O₂, methane and ozone (cross-sections and lines),
but holds no aerosol; its Earth is checked against the share of the
gases, not against the whole observed absorption. What the sources read give:

- Kim & Ramanathan (2008), global annual clear skies under 341.8 W/m²
  (S₀ = 1367, Fig. 8 caption): the air absorbs 72.1 W/m², the top of the
  atmosphere reflects 51.4 and the surface absorbs 218.3 (Table 3b, case
  `MACR_BL`; §[53]: 72.1 ± 3). The aerosols add 4.8 W/m² to the
  absorption and 5.9 to the reflection (Table 3b, ARF columns; §[53]:
  aerosol absorption "4 to 5 W m⁻²"; §[54]: 5.9 ± 1 at the top). Water
  vapour "accounts for about 50 W m⁻²" of the absorption, against 43 in
  IPCC (2001) (§[53]), the gap put down to the HITRAN 2000 lines and the
  continuum. The paper gives no separate value for ozone, O₂ or CO₂. Its
  gases are water vapour, ozone, oxygen and CO₂ from HITRAN 2000 (§[21]);
  its inputs, with their errors, are a total ozone of 300 ± 30 DU, a
  precipitable water of 3.0 ± 0.3 cm and a surface albedo of 0.15 ± 0.02
  (Table 2). Table 2 also gives what ±0.3 cm of water moves: 0.2 W/m² of
  the flux at the top, 1.3 of the net flux at the surface.
- Kiehl & Trenberth (1997, Table 4), under 342 W/m², the U.S. Standard
  Atmosphere 1976 and 353 ppmv of CO₂, with no aerosol in the shortwave
  (they put the aerosols' absorption at under 1 W/m²): clear sky, water
  vapour 43 W/m², CO₂ 1, ozone 14, O₂ 2, overlap 0, total 60 (cloudy: 38,
  0, 15, 2, 12 and 67).
- Hogan & Matricardi (2020, Table 4): line-by-line, clear and
  aerosol-free, 50 profiles from the ECMWF model, a surface albedo of
  0.15, 1361 W/m² at five zenith cosines from 0.1 to 0.9 (a daytime
  mean), present-day gases (415 ppmv of CO₂). Taking out CO₂ moves the
  shortwave by +0.57 W/m² at the top and −2.7 at the surface, so CO₂
  absorbs 3.27 W/m² of the 680.5 of the daytime mean (0.48 %); O₂, +1.25
  and −4.3, absorbs 5.55 (0.82 %). The authors warn that the profiles are
  "not necessarily globally representative".
- Collins et al. (2006, Table 9, case 2b-1a): doubling CO₂ from 287 to
  574 ppmv under the mid-latitude summer profile, 1360 W/m² at 53° and a
  ground albedo of 0.1 changes the shortwave by +0.12 W/m² at the top and
  −0.96 at the surface (line-by-line mean; signs from §[23]): the
  doubling adds about 1.1 W/m² of absorption. It is a forcing, not CO₂'s
  whole share.

Scaled to the app's 340.25 W/m² as shares of each source's insolation:

| Absorber | Kim & Ramanathan | Kiehl & Trenberth | Hogan & Matricardi |
| --- | --- | --- | --- |
| Water vapour | 49.8 | 42.8 | not given |
| CO₂ | not given | 1.0 | 1.6 |
| O₂ | not given | 2.0 | 2.8 |
| Ozone | not given | 13.9 | not given |
| Aerosols | 4.8 | none | none |
| Total | 71.8 | 59.7 | not given |

The two estimates of water vapour differ by their lines: Kim &
Ramanathan's HITRAN 2000 adds 3 to 4 W/m² over the earlier lists and the
continuum 1 to 2 (§[53]).

**The app's Earth column.** `EARTH_AIR` (legacy's 0.78 bar of N₂, 0.21
of O₂ and 400 ppm of CO₂ when these were measured; the CIPM-2007 air,
argon included, at the weight of Earth's dry air since #1229, which
holds 0.4 % less water: 1.6623 to 1.6559 cm, measured on the albedo
tests' column at 77 % on the shortwave's grid, a set-up other than the
one that gave the 1.67 and 1.735 cm below, which were not measured
again) at 77 % relative humidity over
288 K, humidity falling as
in Manabe & Wetherald (1967), holds 1.67 cm of precipitable water
(converged on 300 levels per decade; 1.735 cm on the shortwave's own grid
of three levels per decade with the column's logarithmic layer mean).
Kim & Ramanathan's global run takes the NVAP field, 2.45 to 2.53 cm
(their 3.0 ± 0.3 cm of Table 2 is the input of their sensitivity case).
That field is not one column: a single column absorbs the field's
sunlight-weighted 52.19 W/m² at about 2.4 cm, and sends out its mean
OLR at about 1.76 cm (study 33, *How much water one column holds*).
The app's 1.735 cm absorbs 48.41 W/m² in clear skies (measured), 3.8
less than the field. Kiehl & Trenberth's U.S. Standard Atmosphere holds
1.44 cm in the AFGL file (derived; the paper does not give it).

**Window of the H₂O and CO₂ absorption** (decided by the user on
2026-11-23, retired on 2026-11-25 with issue #655). The window was 48 to
54 W/m² on 2.5 cm of water: Kim & Ramanathan's water vapour, "about" 50
of 341.8, is 49.8 W/m² at 340.25; CO₂ adds 1.0 (Kiehl & Trenberth) to 1.6
(Hogan & Matricardi); their ±3 W/m² on the total was the tolerance. It
rested on a rounded figure of one model, not on a line-by-line
reference. Under the table's Sun (#655) the column absorbs 55.63 W/m² at
2.5 cm, above it. Study 35 then searched a line-by-line reference on
water and CO₂ alone and found none that fits: RFMIP-IRF's (Pincus et al.
2016) experiments never remove water, ozone or O₂; CKDMIP (Hogan &
Matricardi 2020) gives each gas's spectra, not its absorbed flux; ICRCCM
(Fouquart et al. 1991) has water-only line-by-line cases, but with 1982
lines, at fixed zenith angles the column cannot take. So the total has
no test until the column holds O₂ too (ozone's shortwave is in, #653):
then it is compared with LBLRTM on RFMIP's field (#715). The column holds
O₂ since #955, and #715 is still open: the comparison is not made yet.
Meanwhile:

- Earth's Bond albedo test guards the shortwave budget, and the
  clear-sky albedo under the measured Sun (TSIS-1) holds the table's Sun;
- the column's responses to CO₂ and to water are tested on RFMIP's 51
  sunlit profiles against LBLRTM, differences of experiments that change
  only CO₂ or only water, so that the gases the column lacks cancel
  (`radiation::rfmip_tests`, profiles `crates/science/data/rfmip-profiles.tsv`,
  see `crates/science/data/RFMIP.md`; the references' six values are
  quoted, their files' licence keeping derived data out). Each site's
  column takes the beam at its own zenith angle, as LBLRTM does
  (`crates/science/data/rfmip-sun.tsv`): the light it absorbs at the
  site's own angle, where the global-mean albedo and heating are lit by
  the hemisphere's four beams ("The direct beam", the light at the
  top). Since #989 (PIFM's closure), from pre-industrial to present-day
  CO₂ the column gains 0.2135 W/m², LBLRTM 0.2008 and RRTMGP 0.1679:
  within RRTMGP's error (0.033, the tolerance). From 0.5 to 8 times
  present-day CO₂ it gains 2.2057, LBLRTM 2.0772 and RRTMGP 2.1394:
  0.1285 off, worse than RRTMGP's 0.062. From +4 K to +4 K at constant
  relative humidity, the water alone, it gains 4.1661, LBLRTM 4.2098
  and RRTMGP 4.1653: 0.044 (1.0 %) short, RRTMGP's own error. Before
  #989 they were 0.2130, 2.2004 and 4.1556 (and 0.212, 2.195 and 3.985
  before O₂, CH₄ and ozone's lines, #955). Both tolerances are
  calibrations (below). Under the diffuse slant alone,
  before the beam (#851), the column gained 0.208, 2.154 and 3.955.

Kim & Ramanathan's Table 2 stays a test for the light reflected at the
top: from 2.7 to 3.3 cm, −0.4 ± 0.2 W/m². Its absorbed half (+3.0 ± 1.0)
is no longer tested: the line-by-line response to water above replaces
it (decided by the user on 2026-11-25).

**Calibrations of the RFMIP tolerances** (study 35). The user's rule
is that the column does no worse than RRTMGP against LBLRTM. It holds
for present-day CO₂, whose tolerance is RRTMGP's error, a sourced value.
It does not hold for the two others, whose tolerances are calibrations:
the column's measured error plus RRTMGP's, so that the tests guard the
column against getting worse, at the scale of the best band model's own
error, without hiding its present departure:

- `CO2_RANGE_TOLERANCE_W_M2`, 0.14: 0.0763 + 0.0622 W/m², rounded up,
  set on study 35's measurement under the diffuse slant. Since #851 each
  site takes the beam at its own angle and the column's error was
  +0.1179 W/m² (2.1951 against 2.0772), 0.022 inside the tolerance,
  which the user kept (2026-12-01); +0.1285 since #989 (2.2057), 0.011
  inside it;
- `WATER_TOLERANCE_W_M2`, 0.30: 0.2550 + 0.0445 W/m², rounded up, set
  the same way. Since #851 the column's error was −0.2245 W/m² (3.9853
  against 4.2098, 5.3 % short; −0.0437 since #989, 4.1661), a known
  departure with an issue of its
  own.

Searched and not found: a published bound on a band model's shortwave
error against line-by-line for a 16-fold change of CO₂, and a
line-by-line reference on water alone that the column can take (the
reasons above).

**Calibration of the heating's bounds** (#851). The heating test
(`the_heating_above_200_hpa_follows_line_by_line`) holds the column's
global-mean heating above 200 hPa, on RFMIP's field, against LBLRTM's
(Pincus et al. 2020's published means). Its three bounds are
calibrations, set against Wiki study 52's measured departures (#880),
not fitted on the column; the user's decision of 2026-12-04, which
tightened them from 0.6 K/day, +25 % and −15 %, set on the field's
artefact (study 46 § 1):

- `HEATING_MAE_K_DAY`, 0.15 K/day on the mean absolute error over the 29
  layers (the top one, above 0.2 hPa, left out: there the two
  line-by-line codes differ by a factor of 2.7). The column measures
  0.079 K/day with the field's top piece cut, 0.223 uncut; RFM-DISORT
  is 0.066 from LBLRTM (study 46 § 1). The bound is about twice the
  measurement.
- `STRATOPAUSE_OVER` and `STRATOPAUSE_UNDER`, 5 % each way on the layer
  from 0.956 to 1.345 hPa. The column measures +0.45 %. Three known
  departures, of either sign, each under 4 %: the field's layer holds
  3.6 % more ozone than RFMIP's (its layers moved to the levels and
  laid back), which can raise the heating by at most that share; O₂'s
  Herzberg continuum, which LBLRTM computes and the column lacks
  (−0.4 %, study 52 § 3); and the two line-by-line codes' spread
  (RFM-DISORT −0.5 %, study 46 § 1).
- `TOP_PIECE_LEVELS`, 8: the levels the test adds inside the field's
  top piece (9 sub-pieces); 32 moves the 1 hPa layer by 0.2 % (study 52
  § 4).

Searched and not found: a published bound on a band model's
stratospheric shortwave heating against line-by-line.

**Window of the aerosol-free clear-sky albedo** (the first reading, superseded
by the window the test took, below, now retired). The observed clear-sky albedo
holds the aerosols: CERES reflects 52.4 W/m² under clear skies, "an albedo of
0.149" (EBAF Ed2.7r; Stephens et al. 2015, §4, item 1), and 53.1 of 340.0, 0.156
(EBAF Ed4.0, July 2005 to June 2015; Kato et al. 2018, Table 5). Stephens et
al.'s own all-sky pair, 99.7 W/m² for 0.293, makes their 52.4 an albedo of
0.154, not 0.149: the paper does not say how its 0.149 is formed. The aerosols
reflect 5.9 ± 1 of 341.8 W/m² (Kim & Ramanathan, Table 3b and §[54]), 0.017 ±
0.003 of albedo. Taken off:

- 0.149 to 0.156 less 0.017 gives 0.132 to 0.139;
- 0.154 to 0.156 (the fluxes) less 0.017 gives 0.137 to 0.139;
- with the ±0.003 of the aerosols, 0.129 to 0.142.

Kim & Ramanathan's own sky without aerosols reflects 45.5 of 341.8 W/m²,
0.133. The 0.15 ± 0.02 of Table 2 is the surface albedo of their
sensitivity case, not the ground of that global run, which was not read.
The observed albedo also holds the light that ozone absorbs before it is
reflected; the app's ozone takes it (300 DU over Earth's air), but no
source read gives that share of the reflection to compare.

**The window the clear-sky test took** (decided by the user on
2026-11-23, retired on 2026-11-25). The window was the observed albedo
less the aerosols plus what the port lacks, each term computed with its
source: observed 0.149 (Stephens et al. 2015) to 0.156 (Kato et al.
2018); less the aerosols' 0.017 ± 0.003; plus the missing ozone, +0.0145
± 0.0005, and O₂, +0.0018; less the two-stream closure, −0.0028; plus the
model Sun against the measured one. The user retired it with study 35:
two of its terms were the port's own measurements, and the one test
left on the clear sky compares the table's Sun with the measured one on
the same column (TSIS-1, within 0.003: 0.1579 against 0.1556 then,
0.1408 against 0.1416 since Earth's air holds its 300 DU of ozone, in
every layer since #851, 0.1415 against 0.1417 since #877),
which needs no window. The clear-sky total comes back with O₂ (#653),
against LBLRTM on RFMIP's field (#715).

**Clouds, hazes and decks.** The clouds of water cover 0.67 of Earth's sky
by the MODIS cloud mask (King et al. 2013); the GEWEX assessment gives
0.68 ± 0.03 (Stubenrauch et al. 2013). Venus is wrapped in a sulphuric
acid deck, with a Bond albedo of 0.76 (Haus et al. 2016). Titan has an
organic haze and a Bond albedo of about 0.265 (Li et al. 2011); such a
haze forms from the photochemistry of methane, and thins as CO₂ takes
over. In Arney et al. 2016's photochemical-climate model of the Archean
Earth (source 177), the haze at a CH₄/CO₂ ratio of 0.1 "is spectrally
indistinguishable from an atmosphere with no haze" (§ 3), a "thick" haze
is the one at a ratio near 0.2, and past it the haze stops thickening
as it shields the methane from the ultraviolet (§ 3.1). In the
laboratory, Trainer et al. (2006) measure the aerosol's mass production
under ultraviolet at a carbon-to-oxygen ratio of 0.6 (a CH₄/CO₂ ratio of
0.2, C/O = (1 + r)/2) at "a factor of 0.1, as compared with CH4-only
production", and 1.5 times it at a C/O of 1; "too much CO₂ will
ultimately terminate aerosol formation" is their word for the fall, not
a production of none.

#### The haze by height

Issue #750, Wiki study 87 (`radiation::haze`). Until #750 the haze was
one slab on top of the column, with a fitted reflectance (0.25) and
absorption (0.55) that took the place of its optics. It is now Titan's
haze as Huygens's Descent Imager/Spectral Radiometer (DISR) measured it,
laid in the shortwave column by pressure, times the strength
`veils::haze` gives the air's methane (1 for Titan's own; `HAZE_CH4_BAR`
is unchanged). The strength also ramps with the CH₄/CO₂ ratio on Arney
et al.'s bounds: none at or under 0.1, whole from 0.2, linear between
(an air without CO₂ is whole), so Earth's trace of methane, a ratio of
0.005, makes none.

**Model.**

- *Optical depth.* Three power laws of the wavelength $\lambda$ in nm
  (Tomasko et al. 2008a, Table 3, as Tomasko & West 2009 reproduce it):
  $1.012\times10^7\,\lambda^{-2.339}$ above 80 km,
  $2.029\times10^4\,\lambda^{-1.409}$ between 30 and 80 km and
  $627.0\,\lambda^{-0.9706}$ under 30 km. Under 80 km each law's
  cumulative depth is linear in altitude (Tomasko & West 2009, § 12.3).
  Above 80 km the depth per km falls with a scale height of 65 km up to
  350 km, then linearly to 48 km at 400 km, held above (Bézard, Vinatier
  & Achterberg 2018, § 3.1, after Vinatier et al.'s limb profiles).
- *Altitude to pressure.* Huygens's HASI profile (Fulchignoni et al.
  2005; PDS tables `DESCEN` and `ENTRY`), 23 points from the surface to
  600 km, $\ln p$ linear in altitude between two of them, which holds
  the tables within 1.4 %. The haze is laid in absolute pressure on
  every hazy world.
- *Single scattering albedo and asymmetry factor.* Tomasko & West 2009,
  Figs. 12.19 to 12.21 (digitized within 0.004 for the albedo, 0.03 and
  0.04 for the asymmetry factor), to 1.59 µm; past it the albedo
  follows Hirtzig et al. 2013's adopted curve to 5 µm, and the
  asymmetry factor keeps its 1.583 µm value (C2). The albedo takes one value under
  80 km, varies linearly with altitude from 80 to 144 km, and takes
  another above; the asymmetry factor switches at 80 km.
- *Delta scaling.* The haze is delta-Eddington scaled alone, before it
  is mixed with the gases (Joseph, Wiscombe & Weinman 1976, in ecRad's
  extensive form, ecRad's default for aerosols): per unit optical depth
  it absorbs $1-\omega$, scatters $\omega(1-g^2)$, and adds
  $\omega g(1-g)$ to the layer's scattering times its asymmetry factor.
  A layer's asymmetry factor is that sum over its scattering (Rayleigh's
  has none).
- *The two-stream layers.* PIFM's coefficients take the asymmetry
  factor as ecRad's `calc_two_stream_gammas_sw` writes them:
  $\gamma_1 = 2 - \omega(1.25 + 0.75g)$, $\gamma_2 = \omega(0.75 - 0.75g)$,
  $\gamma_3 = 0.5 - 0.75\,g\,\mu_0$. With $g = 0$ they are the Rayleigh
  layer's, bit for bit (`rayleigh_keeps_the_coefficients_bit_for_bit`);
  a hazeless air's shortwave is unchanged, bit for bit.

**Calibrations** (no source covers these; each is in the code with
`Calibration:`):

- *C1, C2.* Outside the tables, each optic keeps its end's value: the
  albedo under 0.43 µm, the asymmetry factor under 0.491 µm and past
  1.583 µm. Searched: Tomasko et al. 2008a, Tomasko & West 2009 and
  Hirtzig et al. 2013 (the albedo only past 1.6 µm); no optic of the
  haze under the tables' starts, nor an asymmetry factor past
  1.583 µm, was found.
- *C3.* The three power laws are taken over the band model's whole
  range, 0.2 to 5 µm, past DISR's 0.355 to 1.58 µm. Searched: Tomasko
  et al. 2008a, Tomasko & West 2009, Barnes et al. 2018 (column depths
  at 0.55 and 1.08 µm only); no depth by height outside DISR's range
  was found.
- *C4.* A world whose surface pressure is under Titan's holds only the
  haze above its ground; a thicker air holds none deeper than Titan's
  surface pressure. Searched: the sources of the model above, all
  Titan's; none lays a haze on a world of another surface pressure.
- *C5.* The haze above the column's top lies in its top piece, as the
  air above it does: a numerical choice of the grid, which no source
  covers.

**Validation** (tier 1, `haze_tests.rs` and `albedo_tests.rs`):

- The laws' total depth is 8.10 at 550 nm and 2.61 at 1080 nm, against
  Barnes et al. 2018's 8 at 0.55 µm and 2.7 at 1.08 µm (within 5 %); the
  profile puts eleven HASI rows it was not built on within 1.0 km.
- Titan's Bond albedo is 0.251 on the climate's column over a ground of
  0.122 (Li et al. 2011: 0.265 ± 0.03; it was 0.266 with the slab), and
  0.235 on the equilibrium's finer column, whose top is higher: the
  coarse column stops at 1 % of the surface pressure and reads 0.016
  higher on hazy airs (issue #1404).
- The light Titan absorbs, as shares of the sunlight (Tomasko et al.
  2008c, a diurnal mean at 10°S, in brackets): 0.76 in all (0.80), 0.52
  under 150 km (0.60), 0.35 under 80 km (0.40) and 0.12 at the surface
  (0.11; McKay et al. 1989: about 0.10). The slab gave 0.135 under
  150 km. The test allows 0.1 (a calibration).

**Limitations.** The haze is Titan's at 10°S in 2005 on every hazy
world, scaled by one number: no seasonal or latitudinal change, no
detached layer, no dependence of its shape on the world's gravity or
temperature. Its albedo past 1.6 µm is Hirtzig et al.'s, one value
for every height, and its asymmetry factor there is DISR's at
1.583 µm.

#### Titan's stratospheric coolers

Issue #750, Wiki study 87 §§ 5-6. With the haze heating its layers,
Titan's stratosphere ran 40 K hot (173 K at 14.7 hPa and 200 K at
1.47 hPa against Huygens's 132.5 and 172.9 K) and its loop failed:
methane's lines were nearly its only cooler. Titan's stratosphere cools
mainly through ethane's ν₉ band (~821 cm⁻¹), acetylene's ν₅ band
(~729 cm⁻¹), methane's 1300 cm⁻¹ band, and the haze's own infrared
continuum (Bézard, Vinatier & Achterberg 2018, § 4.1, Fig. 4).

**Model.**

- *Ethane and acetylene lines.* HITRAN2024's lines (ids 78 and 106 for
  ethane, 76, 77 and 105 for acetylene), broadened by air, in two new
  sets of `opacity.bin` (`MGOPACK4`; provenance in
  `crates/science/data/OPACITY.md`). The column holds them only on a
  hazy air, so a hazeless air's infrared is unchanged, bit for bit.
- *Their amounts.* McKay, Pollack & Courtin 1989's layout (Appendix,
  p. 44): constant mixing ratios in the stratosphere; "near the cold
  trap the mixing ratios of these gases are set by saturation and in
  the troposphere the minimum value of the mixing ratio is extended to
  the ground", a stratospheric source. Above the tropopause (0.1 bar,
  methane's), Titan's stratospheric mole fraction times the haze's
  strength; at and under it, at most the mixing ratio the gas's
  saturation at the skin temperature leaves at the tropopause. The trap
  is at the skin rather than at the column's coldest level, as the 0.1 bar
  rule's for methane (`radiating_methane_bar`), so the amounts do not move with
  the temperatures the equilibrium iterates on: they were first capped by
  each level's own saturation, frozen at the temperatures the
  equilibrium's sweep was built with, a stratosphere at the skin, which
  held Titan's ethane 7 to 70 times and its acetylene 55 to 550 times
  under its fractions between 1.5 and 15 hPa (the review's estimate);
  a cap that followed each level's temperature in the sweep left the
  equilibrium unconverged on Titan (a residual of 6e-4 W/m² after its
  60 steps).
  Titan's fractions are ethane 1.0e-5 and acetylene 2.6e-6 (Coustenis
  et al. 2013, Table 2; Lombardo et al. 2019 for ethane). Saturation:
  Fray & Schmitt 2009's frost fits (`C2H6-1`, `C2H2-1`, as Lisse et al.
  2021, Table 2, print them; `volatiles::ethane_saturation_bar`,
  `acetylene_saturation_bar`), which meet the NIST WebBook's triple
  points.
- *The haze's infrared.* Pure absorption, its value at 160 cm⁻¹ by
  height times a spectral shape $S(\nu)$, $S(160\ \mathrm{cm^{-1}}) = 1$.
  - Above 80 km, the absorption at 160 cm⁻¹ is DISR's haze extinction
    at 1.583 µm at the level's height (the shortwave model above) over
    70, Anderson & Samuelson 2011's ratio between DISR's extinction and
    CIRS's absorption, which they compared above 80 km (abstract, § 6,
    Fig. 22).
  - Under 80 km, it is their measured absorption at 77.5 km and 15°S,
    $0.572\times10^{-9}$ cm⁻¹ (Fig. 11), across DISR's 30 to 80 km law,
    which spreads its extinction evenly over those heights; under 30 km
    it follows DISR's extinction there. The ratio 70 carried under
    80 km gave three times their value (below).
  - The shape is their Fig. 11, digitized every 10 cm⁻¹ from 20 to
    560 cm⁻¹ (within 0.01 to 0.02 of 10⁻⁹ cm⁻¹). Past 560 cm⁻¹ it is the
    curve they compare it with, Khare et al. 1984's tholin in the
    small-particle limit, $\propto 6nk\nu/((n^2-k^2+2)^2+4n^2k^2)$
    (Bohren & Huffman 1983, ch. 5), scaled at 560 cm⁻¹ as they scale it
    (0.793 at 600 cm⁻¹, which holds their dashed curve within 0.005 from
    100 to 580 cm⁻¹) and at 1090 cm⁻¹ so that the haze absorbs
    $4.1\times10^{-10}$ cm⁻¹ at 200 km, Vinatier et al. 2015's value as
    Bézard et al. 2018 (§ 3.2) use it; the scale is linear in $\nu$
    between the two and held past 1090 cm⁻¹. It enters each bin as a
    smooth absorber, as the pairs do.
- *The nitrile ice cloud.* A second far-infrared absorber, pure
  absorption, with its own shape: Anderson & Samuelson 2011's
  stratospheric ice (probably HCN and HC₃N, their Fig. 15), a single
  broad feature peaking near 160 cm⁻¹, centred near 90 km and about
  40 km thick. Bézard et al. 2018 (§ 3.2) give its numbers at 15°S: a
  normal optical depth of 0.0054 at 160 cm⁻¹ and a mass extinction
  coefficient that is a Gaussian of the altitude peaking at 87.5 km,
  18.8 km wide at half maximum. Per unit $\ln p$ the ice absorbs
  $\kappa(z)\,p$ (the mass above a level is $p/g$), $z$ the level's
  height in Titan's profile as for the aerosol, scaled to sum to 0.0054
  over Titan's column; its shape is their Fig. 11's ice curve,
  digitized from 72 to 323 cm⁻¹ (within 0.02 of 10⁻⁹ cm⁻¹,
  `haze::ICE_SHAPE`), 1 at 160 cm⁻¹. Like the aerosol it is held only
  on a hazy air.
- *Above the column's top.* The air above the top level is taken
  uniform, so that its lines, continua and pairs grow as $p^2$ and add
  half the top's rate; the haze and the ice do not grow so, and add the
  columns of Titan's profile above the top level instead
  (`haze::infrared_above`, `haze::ice_above`, summed from the same
  laws). On Titan's climate column, whose top is at 0.096 hPa (the
  column stops at $10^{-4}$ bar at most), the haze above it is 1.46 % of
  its infrared column at 160 cm⁻¹, where half the top's rate gave
  0.62 %; the ice above it is nil (measured, 2026-12-18). Titan's first
  pass moves by at most 0.31 K, at 0.2 hPa.

**Calibrations** (no source covers these):

- *C6.* The shape past 560 cm⁻¹ is the tholin's, not a measurement of
  Titan's haze, and its scale is ramped between the two anchors.
- *C7.* Under 30 km the absorption follows DISR's extinction with the
  ratio measured at 77.5 km. Searched: Anderson & Samuelson 2011 and
  Bézard et al. 2018; no measured far-infrared absorption of the haze
  under 30 km was found.
- *C8.* On another hazy world, ethane and acetylene are Titan's times the
  haze's strength. Searched: Coustenis et al. 2013, Lombardo et al.
  2019, McKay et al. 1989, Bézard et al. 2018 and Hörst 2017, all
  Titan's; no source gives the two gases on a world of other methane.
- *C9.* The ice's shape stops at 323 cm⁻¹, its curve's minimum, nothing
  past it: Bézard et al. find it "significant in the range 90-290
  cm⁻¹"; Anderson & Samuelson's Fig. 11 carries about 0.1 × 10⁻⁹ cm⁻¹
  on to 560 cm⁻¹, inside its error bars.
- *C10.* The ice's depth, 0.0054 at 160 cm⁻¹, is the 15°S value taken
  for Titan's global mean. Searched: Anderson & Samuelson 2011 (15°N,
  15°S, 58°S, and 62°N relative to 15°S, about three times more ice
  there), Bézard et al. 2018; no global mean was found.
- *C11.* The ice scales linearly with the haze's strength, as the
  aerosol does. Searched: Anderson & Samuelson 2011, Bézard et al.
  2018; no source ties the nitrile ice to the methane: it needs
  HCN and HC₃N, which the model does not carry, and a stratosphere cold
  enough to condense them.

**Validation.** `haze_tests.rs` holds the infrared haze to its three
anchors (DISR's extinction over 70 above 80 km, Anderson & Samuelson's
absorption from 30 to 80 km, Vinatier et al.'s at 1090 cm⁻¹ and
200 km) and its shape to Anderson & Samuelson's figure, and the ice to
Bézard et al.'s 0.0054 at 160 cm⁻¹ over Titan's column, peaking at
87.5 km and nothing outside 72 to 323 cm⁻¹, and both columns above a
level to the sums of their rates over Titan's profile within 10⁻³;
`column_tests.rs` checks the two gases' layout on Titan's column; the
frost fits meet the triple points in `volatiles_tests.rs`. The anchors
replace a first setting that carried the ratio 70 to every height and
the tholin's scale at 560 cm⁻¹ to every wavenumber, which missed both
checks by a factor of three (Wiki study 87 § 8): at 200 km and
1090 cm⁻¹ it gave $1.31\times10^{-10}$ cm⁻¹ against $4.1\times10^{-10}$,
and at 77.5 km and 160 cm⁻¹ $1.80\times10^{-9}$ against
$0.572\times10^{-9}$.

**Limitations.** The haze's infrared, like its shortwave, is one profile
scaled by one number. Bézard et al.'s radiative-only model, with these
same coolers, is warmer than the measured stratosphere: Titan needs an
upwelling (about −1.3 Pa per Titan day at 6°N) that the column, which
has no dynamics, does not hold. Ethane's frost fit is carried past its
triple point (90.341 K) over the liquid, acetylene's past 192.4 K.
Under the tropopause the trap's mixing ratio of ethane and acetylene is carried
down where the column's troposphere is colder than Huygens's: between
0.1 and 0.5 bar it exceeds the gases' saturation at the column's own
temperatures, by up to 3.2 times near 0.32 bar on Titan's settled
column (about $6\times10^{-9}$ bar of ethane), where Huygens's warmer
troposphere would hold it.

**Departures** (Wiki study 87 §§ 9 and 10):

- *Titan's stratosphere sheds more than it absorbs* (issue #1403). When
  the coolers and the nitrile ice landed (#750), the equilibrium's first
  pass over the settled surface
  (92.73 K) was within 4 K of Huygens's between 0.2 and 15 hPa, though
  13 K warmer at 30 hPa (106.6 against 93.5 K):
  131.5 K at 14.7 hPa, 157.2 K at 5 hPa, 172.3 K at 1.47 hPa,
  180.9 K at 0.5 hPa and 186.0 K at 0.2 hPa against HASI's 132.5,
  155.5, 172.9, 184.6 and 187.3 K (its readings interpolated in
  $\ln p$: the descent's at 14.7 and 5 hPa, the entry's above); its cold
  point is 67.1 K at 0.101 bar against HASI's 70.3 K at 0.093 bar. The
  profile sent out 3.074 W/m² against the 2.711 the column absorbed,
  which the surface alone could not shed: the loop stopped at its first
  pass with the balance unconverged. Methane's moist adiabat (#744) let
  it balance, at 87.34 K. Since the column takes the light a hazy disc
  intercepts (#1402, below), its first two passes move the surface by
  +1.6 and −3.7 K from the albedo fixed point's 90.61 K, and the loop,
  which no longer stops on such moves (#1431), settled in 9 passes at
  89.14 K. Since the column keeps its parcel's methane above its trap
  (#1451), it settled in 6 passes at 89.21 K, and with its hydrogen (#720)
  in 9 at 90.44 K; since the equilibrium sets the surface (Wiki study 83)
  it settles in 5 at 90.46 K, and at 91.74 K since a level's gain is taken
  between the middles of its layers (#1505), then at 94.66 K since its
  haze's fallout darkens its ice (#1550). Tomasko et al. 2008c found the
  day-averaged heating above the cooling by up to 0.5 K per Titan day near 5.5
  mbar at the Huygens site, carried away by the circulation, which the
  column does not hold.

#### The light a hazy disc intercepts

Issue #1402, Wiki study 87 § 10 (`radiation::limb::hazy_disc`). Titan's
haze stops the starlight far above its ground: Li et al. 2011 count the
sunlight Titan absorbs over a disc of 2825 km, 250 km above the surface.
The column radiates from much lower, so per unit area of the column a
hazy body absorbs

$$F = (1 - A)\,\frac{S}{4}\left(\frac{R + z_L}{R + z_e}\right)^2$$

with $z_L$ the height of the haze's limb and $z_e$ that the column
radiates from. The factor is 1.134 on Titan and exactly 1 without haze:
Earth, Mars and every hazeless body keep their light, bit for bit.

**Where it applies.** The three balances of a climate take it alike: the
ground's (every solve of the surface temperature), the air's heating in
the radiative-convective equilibrium, and the zonal balance with its
seasons. It reads the dry air, whatever the vapour under the haze. The
skin temperature is that of the light so taken, $1.134^{1/4}$ times
$T_\text{eq}\,2^{-1/4}$ on Titan. The Bond albedo and the equilibrium
temperature keep their definition, on the solid disc, and so does a
locked body's substellar temperature: the limb's light grazes, it does
not reach that point. A hazy body with a zonal climate records the
insolation as `planet.surface.zonal.insolation`.

**Calibrations** (no source covers these; the user's choices of
2026-12-24):

- *C12, Titan's limb: 2825 km* (Li et al. 2011, for 0.48 µm, the Sun's
  peak). Searched: Smith 1980's own radii put it 49 km higher (a factor
  of 1.173) and the transit radius of Robinson et al. 2014 81 km higher
  (1.200); both also close Titan's books within Li et al.'s ±3.9 %, and
  no source ties the photometric limb to an optical depth.
- *C13, the emission height: 78 km*, the mean area of the spheres each
  layer radiates from, weighted by what it sends to space, on this
  column with Huygens's temperatures (78.3 km; 79.4 km on the climate's
  coarser grid). Since #1451 the same measure gives 76.7 km, a factor on
  Titan's light of 1.135 instead of 1.134, and 77.7 km on the climate's
  grid: 78 km is kept (the user's decision of 2026-12-26). Searched: no source
  gives it.
- *C14, other hazy worlds.* The limb is where the line that grazes the
  haze has the optical depth it has at Titan's limb: a vertical depth
  $\tau$ gives $\tau\sqrt{2\pi (R + z)/H}$ along the line (Fortney 2005,
  Eq. 6; Robinson et al. 2014, Eq. 8), $H$ the haze's 65 km. A thinner
  haze has a lower limb, and none once its limb falls to $z_e$. Every
  height is Titan's times
  $(T/T_\text{Titan})(g_\text{Titan}/g)(M_\text{Titan}/M)$, the ratio of
  the scale heights, with $T$ the equilibrium temperature without albedo
  (it does not depend on the climate being solved) and $M$ the dry air's
  mean molar mass, counted from the pressure of the ground in Titan's
  profile (C4). Searched: no source gives another hazy world's limb.

**Validation** (tier 1, `limb_tests.rs`): under Li et al.'s own solar
constant at Titan (15.2 W/m²) and albedo (0.265), the column absorbs
2.80 × 10¹⁴ W over the sphere it radiates from, against
(2.80 ± 0.11) × 10¹⁴ W. This checks the arithmetic of the books, not the
limb, which is theirs. With this model's own light (14.86 W/m², 1361 over
9.57² AU), Huygens's temperatures and the albedo the engine gives over
them (0.279, Wiki study 87 § 10.7, over clean ice, before #1550), the column
absorbs 3.3 to 3.9 % less than it sends out (it was 15 %).

Earlier passages of this page that count 2.711 W/m² absorbed (an albedo
of 0.270) predate this light. Titan's radius is 2574.76 km (JPL Solar
System Dynamics).

**Limitations.** One limb stands for every wavelength: the haze's limb is
lower in the red and the near infrared, so a hazy world of a red star
takes a little too much. The air's heating keeps its shape by layer. An
air thicker than Titan's counts its heights from Titan's ground.

### What we do not know

- The exact shape of a **cloud cover** on another planet: no dataset ties
  the cover to the vapour in a form that fits other worlds, so the app's
  law is a form of its own, calibrated on Earth (see the departures).
- The **line wings and the continua** of CO₂ and H₂O at high pressure and
  temperature are measured only in part; they are models (MT_CKD).
- The **moist plateau** is a model result: 280 to 283 W/m² from three
  models, and the shape of its peak ("overshoot", Goldblatt et al. 2013)
  is not given as a number in the text read.
- The **Bond albedo of Titan and of Venus** depends on the source: Venus
  0.76 from Haus et al. (2016), 0.80 ± 0.02 from Pioneer Venus.
- **O₂ absorption and aerosols** are not modelled in the shortwave
  (issue #653): together about 7 W/m² of Earth's clear-sky absorption
  (O₂ 2.0 from Kiehl & Trenberth 1997, aerosols 4.8 from Kim &
  Ramanathan 2008, scaled to 340.25), and the aerosols' 0.017 of albedo
  (a departure, decided 2026-11-25). Ozone's shortwave is modelled
  (study 34): its column against the star is a calibration, and its
  300 DU take 11.45 W/m² of the measured Sun in Earth's clear sky
  (under the hemisphere's beams, as the albedo and the heating take it
  since #989; 10.72 under diffuse light before, 10.26 under one beam),
  against Kiehl & Trenberth's 13.9, for reasons not known (their
  cross-sections, their geometry and the scaling from their 342 W/m²
  are candidates, none verified): see [ozone.md](ozone.md).
- **CO₂'s share** of the clear-sky absorption was read in two sources
  only, 1.0 and 1.6 W/m², on different profiles and spectroscopy; no
  global-mean line-by-line split of the absorption by gas was found
  (Ramanathan & Vogelmann 1997, *Ambio* 26, 38, could not be opened).
  The share of the reflected light that ozone removes was not found.
- **N₂O and the halocarbons are not modelled in the infrared.** Methane
  absorbs through its lines and its collision-induced pairs (N₂–CH₄,
  CH₄–CH₄, HITRAN), and ozone through its lines, since #704 (study 36's
  second pull request); Earth's test airs hold no methane but the CERES
  test's, and the climate's airs hold ozone only when they hold O₂.
  N₂O's lines are in the table since #704, but no air holds N₂O until it
  is a gas (#737): only the tests give a column RFMIP's or AR6's N₂O.
  The halocarbons take 0.39 W/m² of Earth's clear sky today, N₂O 1.5
  (Hogan & Matricardi 2020, line by line). See [Which gases does the
  infrared column still miss?](longwave-absorbers.md).
- **Which saturation Manabe & Wetherald's humidity refers to** below
  0 °C: the 1967 paper, read in study 33, names none ("the saturation
  vapor pressure of water vapor"), and its implementations differ
  (see *Water: saturation, humidity and the limit*). Over liquid water,
  Earth's column sends out 2.9 W/m² less.
- **Why the clouds' longwave effect is too large** in the column
  (33.4 W/m² at 288 K against CERES's 25.7 to 28.0): see study 32
  below.

## In the app

### What you see

The mean surface temperature of a rocky planet with an air, and the Bond
albedo that lights it, are the results of this page. Their cause trees
name the parts: the greenhouse of each gas, the clouds, the Rayleigh
scattering, the near-infrared absorption, a haze or a deck. A thicker CO₂
air warms a planet, up to the maximum greenhouse, then cools it; a wet
planet runs away when it absorbs more than the plateau.

### How it computes them

The `science` crate holds the laws of this page, ported from the legacy
generator (tag `legacy-final`) with their tests. The two engines that read
them are the system engine (the temperature) and the map generator (which
reads the forcings, never the central object's kind).

1. **The grid.** The column runs from the surface up a log-pressure grid,
   20 levels per decade, to a thousandth of the surface pressure and at
   least to $10^{-4}$ bar, with 80 levels per decade on the moist plateau,
   and on a body whose inventory's CO₂, or the CO₂ a collapse holds,
   condenses in its column (*The CO₂ plateau's grid*, below).
   Its temperature follows the dry and moist adiabats above, down to the
   skin temperature $T_\text{eq}/2^{1/4}$.
2. **The infrared.** 250 bins of 20 cm⁻¹ from 0 to 5000 cm⁻¹ (a black
   body at 640 K emits 99.6 % of its light below 5000 cm⁻¹) and a tail
   past 5000 cm⁻¹ (74 % of a black body at 3000 K): the near infrared on
   the shortwave table's bins up to 16 872 cm⁻¹ (0.6 µm), its lines and
   continua of water and CO₂ emitting and absorbing as in the bins, and
   past 0.6 µm the ground's light through the air's Rayleigh scattering
   alone, $1/(1 + 0.83\,\tau_R)$ per band of the star's (study 41, #775; see
   [Runaway surfaces past the published
   profiles](planet-atmospheres.md#runaway-surfaces-past-the-published-profiles-study-41-775)).
   In each bin,
   the lines of CO₂, water, methane, ozone and N₂O (eight $g$-points
   each, overlapped at random; ozone laid out on Earth's global-mean shape, see
   [ozone.md](ozone.md); N₂O in the tests' airs only, #737), the
   water and CO₂ continua, and the collision-induced pairs of CO₂, N₂, O₂,
   methane and hydrogen (HITRAN's CIA files, one optical depth per bin growing as
   the product of the two gases' densities) set the transmission; the
   layers' mean Planck fluxes are summed with the diffusivity 1.66.
3. **The shortwave.** 240 bands, even in $\ln\lambda$, from 0.2 to 5 µm,
   weighted by the star's spectrum from the table of model spectra
   (`data/stellar-spectra.tsv`, by its effective temperature and
   metallicity; the Sun is 5772 K, IAU 2015 B3, Prša et al. 2016; see
   [Stellar spectra](stellar-spectra.md)). The column has 3
   levels per decade up to 1 % of the surface pressure, clear. Each layer
   takes its absorption and its Rayleigh depth together in the two-stream
   solution above; the clouds sit at their ISCCP tops inside the column, so
   the vapour below absorbs only what they let through. The light's paths
   through a given air (its haze, its Rayleigh depth, its column) do not
   depend on what lies under it, and are kept per air (see the cache
   below).
4. **The Bond albedo** takes what lies under the air as three input
   numbers (`Underneath`): the ground albedo, the share of the sky under
   water clouds and the share of the disc under a sulphuric deck. The
   albedo comes back with the share of the light the air absorbs
   (`ShortwaveBudget`). The surface cover (ice line, frost, ocean
   fraction, ice sheets) is `science::surface::cover`, and its
   `ground_albedo` (`science::surface::ground_albedo`) gives the first number
   ([planet-atmospheres.md](planet-atmospheres.md#climate-and-surface-liquid)).
   For Earth, the ground albedo is the clear-sky surface albedo of CERES
   EBAF Ed4: 29.8 / 243.8 = 0.122 (Kato et al. 2018, Table 5). The cover
   of the same Earth gives 0.1445 with the ice weighted by sunlight
   (0.1448 since #796's ice; 0.165 counted by area, the old figure),
   0.023 over it, and gave a Bond albedo of 0.304 under the cloud albedo
   fitted over 0.122. Since #705 the cloud albedo is fitted over that
   cover with Earth's ozone (0.317 since #877, 0.323 since #955, 0.325
   since #989), which gives 0.2932. The air's cloud, haze and deck
   terms then add to it.
5. **The balance** is solved for the surface temperature with the Bond
   albedo as a fixed point: the albedo reads the column (its humidity, its
   clouds), and the column reads the temperature.

These tables hold the spectroscopy, built offline by
[`tools/opacity-table`](https://github.com/cyboooooorg/map-generator/blob/main/tools/opacity-table/README.md)
and never by the generator:

| Table | What it holds | Size |
| --- | --- | --- |
| `opacity.bin` | The infrared: CO₂, water, methane (each broadened by air and by itself), ozone and N₂O (by air) lines as 8 $g$-points in each 20 cm⁻¹ bin, on 15 pressures (1e-5 to 100 bar) and 16 temperatures (100 to 900 K), plus MT_CKD's CO₂ continuum | 7.7 MB |
| `shortwave.bin` (2b-2) | CO₂'s, water's, methane's (each broadened by air and by itself) and O₂'s lines, and ozone's lines by air, on 9 $g$-points in each of the 159 albedo bands from 0.6 to 5 µm (2000 to 16 872 cm⁻¹), plus MT_CKD's water and CO₂ continua and the O₂–O₂ and O₂–N₂ pairs (#955) | 4.56 MB (4 559 492 bytes) |
| `ozone.tsv` (#653, #852) | Ozone's cross-sections (Serdyuchenko et al. 2014) at its eleven temperatures, 193 to 293 K, as 8 $g$-points on each of the 240 albedo bands, 0.2 to 1.1 µm | 145 889 B |
| `co2-cia.tsv` | HITRAN's CO₂–CO₂ pairs on 20 cm⁻¹ cells at 200, 300, 450 and 800 K | 7 kB |
| `pairs-cia.tsv` (#703) | HITRAN's N₂–N₂, O₂–O₂, O₂–N₂, N₂–CH₄, CH₄–CH₄, N₂–H₂ and H₂–CH₄ pairs on 20 cm⁻¹ cells at every 10 K from 70 to 400 K | 224 kB |

Their inputs, versions, download dates and checksums, the regeneration
commands and the stale paths are in
[`crates/science/data/OPACITY.md`](https://github.com/cyboooooorg/map-generator/blob/main/crates/science/data/OPACITY.md),
which moves there with the port. The line lists are HITRAN2024 "as served"
(a later fetch may differ: the checksums of the inputs tell), the water
continuum is MT_CKD 4.3 (`absco-ref_wv-mt-ckd.nc`) and the CO₂ continuum is
LBLRTM's `contnm.f90` at commit `f66bb596` (MT_CKD 4.3). The CO₂ continuum
tail of `opacity.bin` was rebuilt independently from that file, with no
difference; the 101 water-continuum nodes of the infrared code agree with
the file to its four-digit rounding. The CIA table matches the legacy array
to 0.2 % on 111 of its 139 rows. Of the other 28, most differ by under
3 %, but an interior cell does too (1140 cm⁻¹, about 5 %), and the cells
at the bands' edges by more (2500 cm⁻¹ about 12 %, 2840 and 3240 cm⁻¹ a
third to a half). The
line part, 99.9 % of `opacity.bin`, cannot be rebuilt without the same
HITRAN fetch.

### Where the code lives

The longwave half is in `science` (change 2b-1); the shortwave half and
the Bond albedo are there too (change 2b-2).

- `crates/science/src/radiation/`: `column` (the grid, the adiabats, the
  skin temperature, the cloud greenhouse and `outgoing_longwave`),
  `spectrum` (the 250 bins, the lines, the water and CO₂ continua and the
  collision-induced pairs read from `co2-cia.tsv` and `pairs-cia.tsv`),
  `ktable` (the reader of `opacity.bin`), `methane` (the
  anti-greenhouse), `clouds` (the cloud cover), `gases` (the partial
  pressures and the heat capacities) and `fast_math` (the
  single-precision exponential of the sum).
- The shortwave, in the same directory: `starlight` (the 240 bands and the
  star's weights from the table of spectra), `shortwave` (the reader of
  `data/shortwave.bin`, the two-stream layers, their stacks and `Paths`, the
  light's paths through an air), `rayleigh` (the per-gas refractive indices and
  King factors), `veils` (the sulphuric deck and the methane haze's strength),
  `haze` (the haze by height: its shortwave optics, its infrared absorption and
  the nitrile ice), `ozone` (`ozone_column` and the cross-sections of
  `data/ozone.tsv`, which the shortwave lays in every layer), `albedo`
  (`Underneath`, `ShortwaveBudget`, `ShortwaveCache` and `shortwave_budget`,
  with `CLOUD_ALBEDO`), and `methane`'s `stratospheric_share` (the
  anti-greenhouse of the methane haze).
- `crates/science/src/water.rs` (the IAPWS saturation curve and latent
  heat) and `crates/science/src/volatiles.rs` (the CO₂ and methane ones,
  and the ethane and acetylene frost fits, `ethane_saturation_bar` and
  `acetylene_saturation_bar`).
- **The cache belongs to the caller.** `ColumnCache` holds the memo of the
  last 1 024 columns solved and the single-precision workspace of the sum
  (some 270 kB), and `outgoing_longwave` takes it by `&mut`. It replaces
  the legacy thread-local memo and scratch: `science` keeps no global
  state but rayon's global pool, and a caller runs one cache per thread
  of work. The sum runs in 16 fixed lanes of bins on rayon's threads,
  gathered in bin order, so its bits do not depend on the thread
  count. A cache hit returns the bit-identical value of a fresh column.
  `ShortwaveCache` does the same for the shortwave: the paths of the last
  32 airs, keyed on the exact bits of their inputs, and the last star's
  bands, taken by `&mut` in `shortwave_budget`. A hit returns the bits a
  fresh air gives. The walk of the light's paths (`Paths::through`, and
  the fluxes at each level, `Paths::fluxes_lit`) runs in the same 16
  lanes, of neighbouring bands; the paths are laid end to end in band
  order, and each path's fluxes are kept and summed in that order, so
  its bits do not depend on the thread count either. Those fluxes are
  held only during the `Paths::fluxes_lit` call, not by the cache: some
  25 MB on an earth-like world (seed 1 measured 17,396 to 20,312 paths,
  the hemisphere's four beams included, times 80 or 81 interfaces times
  16 bytes), up to about twice that while the vectors grow.
- **What 2b-1 ships:** the outgoing longwave radiation of a column, over
  any surface from 1 K to above water's critical point, with the cloud
  greenhouse, the falling humidity and the moist plateau. `opacity.bin`
  and `co2-cia.tsv` come with it; `shortwave.bin` does not.
- **What 2b-2 ships:** the shortwave (the 240 bands, the two-stream
  solution), the Bond albedo of an air over a given ground, clouds and
  deck, the haze, the methane anti-greenhouse and `shortwave.bin`. The
  surface cover (the ground albedo) comes with the global climate.
- **Speed.** Against the legacy code, on 999 columns in a release build,
  the median of 5 runs is 1.008 times the legacy time.

### Oxygen, methane and ozone's lines in the shortwave (#955)

Against line-by-line codes, the shortwave column heated the lower
stratosphere 3 % (10 hPa) to 17-19 % (100 hPa) too little on RFMIP's field
and CKDMIP's 50 profiles. [Wiki study
57](https://github.com/cyboooooorg/map-generator/wiki/57-shortwave-missing-absorbers)
splits the gap: O₂'s bands (A, B, γ and 1.27 µm, about 0.05 K/day from 9
to 150 hPa) and methane's (3.3, 2.3 and 1.66 µm, about 0.022 K/day) were
not in the table. Water's and CO₂'s near infrared were right. What the
table holds now:

- **From 0.6 µm** (16 872 cm⁻¹, 159 bins), instead of 0.7 µm: it takes in
  O₂'s B band (688 nm), its γ band (628 nm) and water's weak visible
  lines. Past 0.6 µm the ground's emission (`column_beyond`) meets
  Rayleigh scattering alone; the starlight there meets ozone's
  cross-sections too.
- **Eight line sets:** CO₂ (by air and by itself), water (foreign and
  self), methane (by air and by itself), O₂ (by air) and ozone's lines by
  air. Ozone's 4.7 and 3.3 µm bands heat 9 hPa by 0.017 K/day line by
  line, which the cross-sections (0.2 to 1.1 µm) leave out.
- **O₂–O₂ and O₂–N₂ pairs** (HITRAN CIA 2024) past 5000 cm⁻¹, in the
  smooth part of the shortwave beside the continua.
- **Nine $g$-points**, in the shortwave table only (the infrared keeps
  eight). Methane's 3.3 µm band needs the finer split near $g = 1$: on
  CKDMIP's median profile (methane's 3.08-3.85 µm at 8-10 hPa),
  CKDMIP's LBLRTM spectra pushed through the intervals are +10.6 %
  against LBLRTM with eight points, +5.0 % with 0.995 added, and -2.3 %
  converged; the table itself gave +10.3 % on eight points and +4.8 % on
  nine.
- **The random overlap** takes a list of gases (thin ones merged as
  before) instead of ozone, CO₂ and water.
- `CLOUD_ALBEDO` is refit from 0.317 to 0.323 (the O₂ bands darken the
  clear sky by about 0.002; see "Where it departs from the science"),
  the under-ice co-albedo is pinned again at 0.476 and Earth's moist
  plateau is measured again.

The tests' band errors against LBLRTM, at 8-10 and 89-103 hPa
respectively:

| Band (cm⁻¹) | 8-10 hPa | 89-103 hPa |
| --- | --- | --- |
| O₂ 6150-8050 | +2.4 % | +4.9 % |
| O₂ 12 850-16 000 | +9.2 % | +4.1 % |
| CH₄ 2600-3250 | +4.8 % | +2.0 % |
| CH₄ 4000-4650 | -2.2 % | +2.1 % |
| CH₄ 5150-6150 | -4.2 % | -0.4 % |

**Cost.** One heating takes 119 ms on the probe, against 100 ms before the
ninth point and 61 ms on main by study 56's measure.

**What it changes in the upper air.** Titan's stratosphere now heats
through methane's near infrared: on the census, its temperature at
0.001 of the surface pressure goes from 44.6 K to 150.0 K, against
172.9 K measured by Huygens at 1.47 hPa (HASI, source 139); it stays
cold because Titan's haze is not modelled in the heating (#750).
Earth's: study 57 § 6 estimated about +1 K at 0.01 bar from O₂'s and
methane's bands; the census measures 223.2 K before and 223.1 K after,
with `CLOUD_ALBEDO` refitted and the radiative-convective equilibrium
solved again. The change was not split between the new absorbers, the
refit and the equilibrium's response.

**Sources.** Hogan & Matricardi 2020 (CKDMIP; LBLRTM's references, source
45); HITRAN2024's O₂ and methane lines and ozone's (Gordon et al. 2022
and its 2024 update, `crates/science/data/OPACITY.md`); HITRAN CIA
2024's `O2-O2_2024.cia` and `O2-N2_2024.cia` (source 44, Karman et al.
2019, source 138); CKDMIP's Sun (Coddington et al. 2016, source 136)
and Hogan's CKDMIP erratum (source 137); Wiki study 57.

### Earth's reference air

The engines' Earth air, `balance::EARTH_DRY_AIR` (#1229, Wiki
[study 77](https://github.com/cyboooooorg/map-generator/wiki/77-earth-reference-air)),
is the reference dry air of the CIPM-2007 formula: by mole fraction
0.780 848 of N₂, 0.209 390 of O₂, 0.009 332 of argon ("x_Ar = 9.332(3)
mmol mol⁻¹", the KRISS determination confirmed by the LNE) and 0.000 40
of CO₂, its default for laboratory air (Picard et al. 2008, Table 1 and
p. 150, source 141). Its 27 ppm of minor gases (Ne, He, CH₄, Kr, H₂,
N₂O, CO, Xe), which the column carries no band of but CH₄'s, are left
out, and the four shares are taken as published, 3 × 10⁻⁵ short of 1.
They are times the weight of Earth's dry air, the way the model weighs
every air: Trenberth & Smith 2005's 5.1352 × 10¹⁸ kg (source 105) on
the standard gravity over a sphere of Earth's mean radius,
0.987 306 bar (`constants::EARTH_DRY_AIR_WEIGHT`, a `Definition:`), so
0.987 28 bar in all, 28.966 g/mol. The model's own Earth, which weighs
its air the same way, settles within 0.03 % of that pressure.

The air is the reference of two laws: the moist plateau
(`EARTH_MOIST_PLATEAU`, below) and the diffusion's ratio
([the energy balance](energy-balance-climate.md)), and the air of the
fits of `AVAILABLE_SHARE` and of the lee factor
([precipitation](precipitation.md#calibrations)). Legacy's air, 0.78 bar
of N₂, 0.21 of O₂ and 400 ppm of CO₂ without argon, was an unsourced
rounding; the CIPM air raises every body's diffusion by 1.644 % and the
plateau by 0.0056 W/m². The fact sheet's measured air (78.08 %, 20.95 %,
9340 ppm) stays the tests' (`radiation::test_points`).

### Where it departs from the science

**What the app simplifies.**

- **What the shortwave column keeps of the diffuse one** (#851 gave it a
  direct beam at $\mu_0 = 2/3$ for its heating, ozone in every layer and
  its fluxes at every level, in "The shortwave half"; the albedo and the
  heating are lit by the hemisphere's four beams since #989).
  - *The clouds carry no angle.* They are one calibrated reflectance
    and transmission pair: they reflect the beam into the diffuse light
    and pass it on as a beam at their transmission, with no slant of
    their own. The haze lies in the layers since #750, as their gases
    do.
  - *Ozone's cross-sections at one temperature in the albedo.* The
    albedo (no upper profile) takes 223 K in every layer (`OZONE_LAYER_K`,
    Calibration 4 of [ozone.md](ozone.md)), though the stratosphere runs
    warmer above and the troposphere's ozone is warmer still. The
    heating under an upper profile (`upper_shortwave`, #852) gives each
    piece its own temperature, the mean of its two levels' (the top
    piece its lower level's), read in the table's eleven temperatures.
  - *Ozone held at the table's ends.* Outside 193 to 293 K, the range of
    Serdyuchenko et al.'s measurements, the cross-sections are held at
    the nearest end (`CrossSections::sigma`): a departure, since no
    measurement says how they move further (spec of #852, decision 2).
  - *The model Sun's ultraviolet.* The table's Sun put 31 % more light
    in ozone's Hartley band than the measured one. Study 46 (§ 1) found
    it raised the stratopause's heating by 27.7 %, from 9.8 % under
    LBLRTM under the measured Sun (since found to be the field's, study
    52) to 15.3 % over it; the app's own figure was +15.0 %. Since #877 the
    table carries TSIS-1's ultraviolet (study 47). The 10 % left
    under the measured Sun was the RFMIP field's ozone across its top
    piece, not the column's (Wiki study 52, #880; "The fluxes at every
    level" above).
  - *No O₂ in the ultraviolet.* O₂'s Herzberg continuum (measured at
    195-241 nm by Cheung et al. 1986) is not in the column; LBLRTM
    computes it (`O2HERZ`). On RFMIP's field it would add 0.037 K/day in
    the layer around 1 hPa and 0.079 in the 0.200-0.384 hPa layer (Wiki
    study 52, § 3, a Beer-law probe); more in an air richer in O₂ or
    poorer in ozone. Issue #945.
  - *The albedo's grid stops at 1 % of the surface pressure.* The levels
    stop there, as before: the air above is folded into the top piece.
    Heating above it needs levels higher up (#852).

- **A single column.** One column, clear except for the cloud share, with
  a fixed stratosphere: no horizontal transport, no day-night or seasonal
  cycle, no three-dimensional effect. Leconte et al. (2013) find the
  runaway threshold at about 375 W/m² with a three-dimensional model,
  against 280 W/m² from the column.
- **The runaway convention.** A wet surface runs away when what it absorbs
  exceeds the most its *saturated* column sends out. Below that, its
  balance is solved on the falling-humidity column. This follows the
  practice of Kasting and Kopparapu: a saturated troposphere for the inner
  edge, Manabe & Wetherald's for temperate climates. Kopparapu et al.
  (2013, §3.1) use "a fully saturated troposphere that maximizes the
  greenhouse effect", and do not use the Manabe–Wetherald profile (it
  appears only in their reference list). The app attributes the falling
  humidity to Manabe & Wetherald only.
- **The runaway's plateau and its floor.** A body in a water runaway
  binds its runaway albedo to its own steam column's plateau
  (`ClimateBody::plateau`, legacy `Body::plateau`) where it exceeds
  Earth's air's: a thick air (hundreds of bar of CO₂) has no plateau of
  its own, and Earth's air's stands in for it. Both are taken under the
  body's own ozone (`balance::earth_moist_plateau_under`, #761): ozone's
  9.6 µm band lies in the window that sets the limit, and an ozone-free
  floor would give an ozone-bearing runaway up to 0.35 W/m² (at 300 DU)
  its air cannot send out. The ozone-free reference plateau
  (`balance::EARTH_MOIST_PLATEAU`, 289.718 W/m², a `Calibration:`
  constant since #806, see below), the one checked
  against Goldblatt et al.'s 282 W/m², holds no ozone by definition
  (`EARTH_PLATEAU_OZONE`, a `Definition:`), as their pure water
  atmosphere holds none; Earth's 300 DU lower it to 289.356 W/m² (on
  the U.S. Standard's ozone shape, before #878, #970). It
  also holds Earth's N₂, O₂, argon and CO₂, which theirs does not: varying its
  CO₂ and N₂ moves it by under 3 %
  (`the_plateau_ignores_co2_and_nitrogen`). The floor at the body's own
  ozone is the user's decision (2026-11-27). See [ozone.md](ozone.md),
  "Ozone on the moist plateau". The own plateau is solved from the floor
  (`balance::moist_plateau_above`) and stops after its first step when
  that step lands at or below the floor. Each step is the outgoing
  radiation under the skin of the last, which does not fall as the skin
  warms (`the_plateau_step_rises_with_the_skin`), so the steps move one
  way and a full solve would end under the floor too: the answer is the
  same to the bit
  (`a_floored_plateau_is_the_larger_of_its_solve_and_its_floor`, and
  its twin under Earth's ozone). Of the 40 own plateaus of `system --seed 1..40`,
  the reference systems and a Venus-like draw, 37 settle under the
  floor; each of them now takes one step instead of 5.8 on average
  (#806).
- **The ideal-vapour latent heat of CO₂.** The moist CO₂ adiabat takes
  $L = R T^2\,d\ln p/dT$ from the saturation curve, which treats the
  vapour as ideal. CO₂'s vapour is not ideal at its saturation pressures:
  at 250 K this latent heat is 16.45 kJ/mol, 29 % above the real
  enthalpy of vaporisation, 12.73 kJ/mol (NIST WebBook, Span & Wagner
  1996). It is kept because it agrees with the curve the same adiabat
  uses, as the legacy's single 16.6 kJ/mol did.
- **Methane's sublimation line.** Below its triple point methane's
  saturation follows a constant 9.7 kJ/mol (Stephenson & Malanowski
  1987), not a fitted curve: neither CoolProp nor Setzmann & Wagner give
  one. thermopack carries a sublimation equation credited to Lemmon 2002,
  not read at its source and not adopted.
- **Titan's condensate is pure methane** (issue #1422). The column
  condenses methane over pure methane's curve (its frost below
  90.69 K). Titan's drops are liquid methane holding N₂: 15 to 25 % of
  the condensate (Thompson, Calado & Zollweg 1990, Fig. 6), 20 % below
  16 km (Tokano et al. 2006), which depresses their freezing point by 10
  to 15 K (Tokano et al. 2006) and lowers methane's saturation pressure
  over them to 0.92 of pure liquid methane's at the ground and 0.82 to
  0.84 of the supercooled liquid's at 14 to 20 km (Thompson, Calado &
  Zollweg 1990, Table III, `x γ` of its nominal profile; derived).
  Against the curve the column takes, the frost's below 90.69 K, the
  drops saturate about 8 % lower near the ground (7.5 % at 94 K, 8.6 %
  at 91.2 K) and 0.6 to 5.7 % lower at 8 to 20 km (derived from the same
  table and the code's curves). Niemann et al. 2010 and Firanescu et al.
  2011 read Huygens's methane against that solution. The column's air
  therefore saturates a little higher, and over a frost where Titan's
  drops stay liquid.
  Kept as a measured departure (the user's, 2026-12-29): with the
  solution's equilibrium (Thompson, Calado & Zollweg 1990, eq. 7 and
  Table II) and the heat of its N₂, in a throwaway copy of the engine
  that already held #1505 and #1550, the reference Titan settles 0.17 K
  colder (94.48 against 94.66 K, over a ground of albedo 0.2), and 1.46 K
  warmer under 0.75 of its light. With 4 to 8 times its N₂, where N₂
  comes near its own saturation, the copy moved some climates by tens of
  kelvin, and at half its light the loop no longer settled. The law is
  fitted from 90.68 to 105 K, and no source read gives the adiabat of N₂
  and methane condensing together (Wiki study 91, § 11).
- **N₂ first where N₂ and methane both condense.** Where the air
  saturates in both, the column follows N₂'s pseudo-adiabat, and
  methane's share follows its own saturation with no latent term (a
  model choice: the generic multi-condensable adiabat of Li, Ingersoll &
  Oyafuso 2018 was not adopted, and no source read treats N₂ and methane
  condensing together; methane's pseudo-adiabat likewise takes
  precedence over CO₂'s, so cold an air holding little CO₂, both choices
  the user's of 2026-12-19). Under methane's lapse the column still finds
  CO₂'s onset, at each step's top, so that `co2_saturates` sends an air
  whose CO₂ saturates above methane's onset to the CO₂ plateau's grid
  (`co2_saturates_aloft_in_methane_saturated_air`: a trace of CO₂ at
  its 80 K frost pressure in Titan's air, saturating seven levels above
  methane's onset, under the skin). Both joint cases occur in tier 1's airs;
  on Titan's sourced column N₂ does not saturate (at most 0.70 of its
  saturation over the 93.65 K ground, 0.90 over the 86.76 K it settled on before
  its hydrogen, #720).
- **The ideal-vapour latent heat of methane.** As CO₂'s and N₂'s, it is
  the slope of the curve, 1.8 % over the measured enthalpy of
  vaporisation at 99.54 K and 4.5 % at 111.7 K (*Carbon dioxide and
  methane: saturation*), kept because it agrees with the curve the
  adiabat condenses on (the 5 % tolerance at 111.7 K accepted by the
  user on 2026-12-19).
- **Titan's greenhouse is short of the measured one.** Since study 36 (issue #703)
  methane's infrared is HITRAN's N₂–CH₄ and CH₄–CH₄ pairs, with N₂–N₂, which
  settled the sourced Titan (1.467 bar, 5.65 % of methane at the surface,
  Niemann et al. 2010) at 92.30 K against the measured 93.65 ± 0.25 K
  (Fulchignoni et al. 2005), without a fitted constant; since N₂ condenses in
  its column (issue #741, below) it settles at 91.81 K. Until issue #744
  it held too little methane low down: it applied the cold trap's mixing
  ratio (2.03 %) at every level, so its lower troposphere held 36 % of the
  sourced surface CH₄ (derived). Since #744 each level holds its parcel's
  methane, the ground's 5.65 % up to its saturation (*The temperature of
  the column*), and the column follows methane's moist adiabat above,
  which warms its troposphere aloft (study 39 put it 4 to 8 K under
  Huygens's between 0.3 and 0.9 bar). That removed errors that
  compensated: the column then settled at 88.133 K, and at 88.654 K since
  it takes the starlight the haze's disc intercepts (#1402, *The light a
  hazy disc intercepts*). Since #1451 it keeps above its trap the methane
  its parcel has there, 0.85 % where the 0.1 bar rule gave 2.03 %, and
  settled at 86.756 K; the settled climate, under its upper air's
  equilibrium, moved by 0.07 K only. Since #720 its air holds hydrogen,
  whose pairs warm the column to 87.976 K. The tier-1 test allows
  the column `TITAN_MISSING_WARMING_K` under the measurement (a
  calibration on the measured gap): 5.7 K, its floor 87.70 K, refitted by
  its rule. The missing piece known is
  a radiative upper troposphere (#750), whose sign is not settled (the
  bound was 6.9 K and its floor 86.50 K before #720, 5.0 K and its floor 88.40
  K before #1451, 5.6 K and 87.80 K before #1402; the column settled at 92.259
  K before #744, the bound 1.4 K and its floor 92.00 K; 1.5 K and 91.90 K
  before the stratosphere's ethane and acetylene took their cold trap, 1.9 K
  and 91.50 K before #750, 1.4 K and 92.00 K before 2026-11-27). The column's
  troposphere is still too cold where radiation, not convection, sets Huygens's
  profile, above about 0.6 bar (study 39, [Nitrogen
  phases](nitrogen-phases.md#titans-column-against-huygens)). The grey stand-in
  it replaced (`CH4_OPACITY` 15.1, `CH4_SATURATION_BAR` 0.01 bar, two
  calibrations on Titan, see `planet-atmospheres.md`, "Calibration of
  `CH4_OPACITY`") put it at 93.60 K. The cold-trap construction that sets how
  much methane the stratosphere holds for its near-infrared share
  (`stratospheric_methane_bar`: the saturation pressure at the skin
  temperature, over the tropopause pressure) is the app's own model: each
  ingredient is sourced, the combination is not. Since #1451 the column's
  levels no longer read it.
- **N₂'s and O₂'s pairs take more than the line-by-line sources** on
  Earth: 0.41 W/m² of the clear sky at 288 K, against 0.25 (Hogan &
  Matricardi 2020) to 0.28 (Höpfner et al. 2012), most of the excess in
  N₂'s roto-translational band below 650 cm⁻¹, which water hides. Its
  cause is not isolated (issue #718).
- **The pairs' temperatures** are held at the ends of `pairs-cia.tsv`,
  70 and 400 K: Titan's 69 K skin takes the 70 K column, Venus's 735 K
  surface the 400 K one (HITRAN's blocks stop between 330 and 400 K, and
  each band is held at its warmest block past it). The CO₂–CO₂ pairs
  keep their own table, `co2-cia.tsv`, from 200 to 800 K. The shortwave
  table takes only the CO₂–CO₂ pairs, not N₂'s fundamental at 4.3 µm nor
  O₂'s near-infrared bands.
- **The cloud's water, the deck and the haze.** These are calibrations,
  not laws. What was searched and not found:
  - *Cloud emissivity* (`CLOUD_EMISSIVITY`, 0.845 since #878, decided
    by the user on 2026-12-04; 0.847 from #916, decided on 2026-12-03;
    0.848 from #705's longwave part, decided on
    2026-11-27 for study 36's second pull request). Fitted so that the
    clouds' longwave effect (the clear sky less the all-sky) of the
    column of CERES's years is CERES's 25.7 W/m²
    (Loeb et al. 2020's clear sky of the same air without its clouds,
    which is what a column computes; 28.0 against the cloud-free scenes):
    Earth's measured air at 288 K, 389 ppm of CO₂, 1803 ppb of methane,
    324.2 ppb of N₂O (AR6 WG1, Table 2.2, 2011) and 300 DU, under the
    214.51 K skin of CERES's all-sky 240.1 W/m², the cover law's 0.682.
    The effect is linear in the emissivity: 29.028 W/m² under ISCCP's
    0.957 gives 0.8475, rounded up to 0.848, which gives 25.71 W/m²
    (the tier-1 test `earths_clouds_take_what_ceres_measures` holds it in
    25.7 to 28.0). That was on the column held at the skin. Since #916
    the column takes the upper atmosphere it settles to under its own
    light (the equilibrium of #852, surface held at 288 K, lit again by
    `upper_shortwave` at each pass as the climate's loop lights it, from
    the skin column until a pass takes no step: tropopause 0.256 bar and
    212.8 K, cold point 0.091 bar and 205.2 K): there the effect is
    25.757 W/m²
    at 0.848 and the ratio gives 0.8461, which the equilibrium, where
    the emissivity weighs the cloud, gives back on its own profile;
    rounded up, 0.847 gives 25.726 W/m². The clear sky of that column
    moves from 259.61 to 259.33 W/m². Since #878 Earth's ozone takes
    RFMIP's global-mean shape, which sends out more under a clear sky
    (259.87 W/m²) and settles a colder stratosphere (tropopause 0.256
    bar and 211.7 K, cold point 0.091 bar and 203.3 K): the effect is
    25.787 W/m² at 0.847, the ratio gives 0.8441 and the equilibrium
    0.8442 on its own profile; rounded up, 0.845 gives 25.726 W/m²
    (25.720 since #955 added O₂, CH₄ and ozone's lines to the
    shortwave, which settles the profile: the ratio gives 0.8443, kept
    0.845)
    (0.8441 gives 25.698, under CERES's). 0.845 is the emissivity of an
    infrared depth of 1.12, a visible 2.25 by ISCCP's ratio, against
    ISCCP's mean 3.8. Why
    ISCCP's clouds in a mean column take more than CERES measures was
    not found (study 32); its candidate, that the mean emissivity of
    clouds spread over optical depths, thin cirrus among them, is under
    the emissivity of their mean depth, goes the way of the fit; so
    would a lower top, which the shortwave shares (`CLOUD_TOP_SHARE`),
    so the fit takes the emissivity, a longwave-only constant, and
    `CLOUD_ALBEDO`'s fit does not move. Searched and not found: a global
    mean emissivity of a single cloud layer for a one-column model. The
    fit reads the column's profile above the clouds and its humidity
    aloft: `CLOUD_EMISSIVITY` is refitted by the same method when they
    change (issue #680). `CLOUD_ALBEDO` was checked under the settled
    equilibrium and kept (#916): on its own fit's air Earth's Bond albedo
    moves from 0.29294 to 0.29304. With the global-mean ozone shape
    (#878), `earth_keeps_its_bond_albedo` gives 0.29295 (0.29294 before):
    kept.
  - *Cloud cover.* The cover is $RH^{0.25}\,(1 - e^{-p_{H_2O}/p_c})$ with
    $p_c$ = 0.01 bar. The $RH^{0.25}$ factor is Xu & Randall's (1996)
    cloudiness, as coded in NCEP's physics; their second factor, a
    condensate over a saturation deficit, is replaced by the exponential.
    No dataset ties cloud cover to the column vapour in a form usable for
    other planets. Earth's 1.26e-2 bar of vapour is 77 % relative humidity
    over the saturation pressure at 288 K, the rounded mean surface
    temperature the tests take as their Earth case. The 77 % is the surface
    relative humidity of Manabe & Wetherald 1967 (equation 2), the same
    figure as the column's test profile, which the paper takes from
    observed hemispheric means (read in study 33; *Water: saturation,
    humidity and the limit*).
  - *Cloud albedo.* The water clouds reflect 0.325 of the light falling on their
    share of the sky, fitted so that Earth's Bond albedo is 0.293
    (Stephens et al. 2015; 0.325 gives 0.29318 since #989's PIFM under
    the hemisphere's beams, which took 0.323 to 0.29230 (0.324 gives
    0.29274, 0.326 0.29362, a fit of 0.3246); 0.323 gave 0.29292
    since #955's O₂, CH₄
    and ozone lines, which took 0.317 to 0.29027; 0.317 gave 0.29294
    since #877's ultraviolet,
    which took 0.321 to 0.29471; 0.32069, kept 0.321, gave 0.29314 since
    #851,
    whose albedo lit by diffuse light took the 0.326 of its first refit,
    under the beam, to 0.29535; the beam and the layered ozone had taken
    the 0.322 of #705 to 0.29137;
    0.32233, kept 0.322, gave 0.29286 before, the same after #704's lines and
    the infrared emissivity, checked 2026-11-27), over the ground
    Earth's own cover gives it at 288 K, 0.1448 since #796 (0.1445 at the
    fit of #705), the 77 % air over 288 K with
    its 300 DU of ozone, the law's cloud cover of 0.682 and the Sun of the table
    of spectra (#705, decided 2026-11-25: over CERES's 0.122 the climate's Earth
    came out at 0.304 whatever the air held). No observation gives a single
    cloud reflectance for one column. The fit absorbed five errors of the
    port, in clear-sky albedo against the observed sky, and absorbs four
    since #955: its O₂ bands, absent when it was fitted at 0.317 (#653,
    about +0.002), are in since #955, which refits 0.323; the four left
    are the table's Sun against the measured one (study
    35, about +0.0023; −0.0002 since #877), the two-stream layer's Rayleigh
    reflection (#727, about −0.0028 against an exact column; −0.0010
    since #989's PIFM under the beams, Wiki study 59), the aerosols'
    reflection it does not carry (about −0.017, a departure), and the
    sunlight the column's 1.735 cm of water leaves unabsorbed against the
    2.4 cm a single column needs for the observed field (#654, study 33):
    about +0.0025 of Bond albedo (interpolated between
    measured runs). It was 0.296 over 0.122 without ozone under the table's Sun,
    and 0.276 under the black-body Sun (#655). The legacy fitted 0.252 on 0.30.
    A body without O₂ holds no ozone and comes out brighter under it than under
    0.296: the reference Earth, without O₂ until planet PR 2d-4, has 0.3070
    (0.3071 since the N₂ and O₂ pairs of #703).
  - *Sulphuric deck.* The deck appears from 1e-3 bar of SO₂ in a surface
    above 273.15 K, over a share of the disc that grows over 40 K. The
    sourced route is the binary H₂SO₄–H₂O condensation (Zeleznik 1991;
    Dai et al. 2022), not done here. Venus's albedo, 0.76, is Haus et al.'s.
    The 40 K onset width is a solver-stability choice with no data behind it.
  - *Haze.* The 0.01 bar of methane (`HAZE_CH4_BAR`) sets how strong
    the haze is; the CH₄/CO₂ ratio whether it forms: none at or under
    0.1, whole from 0.2, Arney et al. 2016's bounds
    (`HAZE_ONSET_CH4_PER_CO2`, `HAZE_THICK_CH4_PER_CO2`). Calibrations:
    the linear rise between them (they give no table; their Fig. 4
    shows a steep one) and their "thick" haze taken as the whole
    strength. Searched: Trainer et al. 2004 and 2006 (laboratory
    production against C/O, not an optical depth), Arney et al. 2016.
    The user's decision of 2026-12-18 replaced a step at 0.2, read from
    Trainer et al. as an end of the haze; before #750 the haze grew in
    proportion to the ratio up to 0.2, which gave Earth's 1.9 ppm of
    methane a strength of about 4e-6. The haze's optics are Huygens's since #750
    ("The haze by height"); the slab's fitted albedo (0.25) and
    absorption (0.55) are gone.
- **What Earth's clear sky shows the port lacks.** The port's clear-sky
  Bond albedo for Earth's air over a ground of 0.122 was 0.1701 and its
  air absorbed 48.41 W/m² under the black-body Sun; under the table of
  spectra (issue #655) they are 0.1577 and 51.23 W/m². The diagnostic
  study of the port found four causes, each computed with the full model
  and a source:
  - *The Sun was a 5772 K black body* (`starlight::star_bands`, as in the
    legacy; since #655 the table of spectra, [Is a star's light a black
    body?](stellar-spectra.md), whose Sun gave 0.1577, 0.0023 above TSIS-1,
    before #877 corrected its ultraviolet). A black body puts 12.3 % of the
    0.2-5 µm light below 400 nm and 3.0 % below 300 nm, where the measured
    Sun (TSIS-1 HSRS, Coddington et al. 2021) puts 8.2 % and 1.0 %. Rayleigh
    scattering is strongest there. With TSIS-1 on the same 240 bands the
    clear-sky albedo is 0.1554 (−0.0147) and the air absorbs 51.06 W/m².
    TSIS-1 ends at 2730 nm; the study continued it with a 5772 K black body
    scaled to the data at 2600-2730 nm, about 2 % of the light (a choice of
    the study, not a source). Study 35 re-measured these numbers and the
    error for other hosts.
  - *No ozone* (in the app since #653's first pull request). With 300 DU (Kim &
    Ramanathan 2008, Table 2) as a pure absorber above the column, with the
    cross-sections of Serdyuchenko et al. (2014) at 223 K and TSIS-1: 0.1409
    (−0.0145) in the study's probe, 0.1411 in the app then (0.1416 since #851,
    which lays the ozone in every layer), the ozone
    absorbing 10.8 W/m² of 340.25 (10.83 in the app then, 10.25 since
    #851 under the beam, 10.72 under diffuse light since #852 and
    #877, 11.45 under the hemisphere's beams since #989; Kiehl &
    Trenberth give 13.9, scaled, for reasons not known:
    their cross-sections, their geometry and the scaling from
    their 342 W/m² are candidates, none verified). ±30 DU moves the top of the
    atmosphere by ±0.17 W/m² in the study and by 0.2 in Kim & Ramanathan's Table
    2. Ozone with the black-body Sun also reaches 0.1412, but the air then
    absorbs 67 W/m²: ozone alone fixes the albedo for the wrong reason, and the
    spectrum has to change with it. Issue #653.
  - *No O₂.* Hogan & Matricardi (2020, Table 4) give 1.25 W/m² at the top
    of the atmosphere over a daytime mean of 680.5, that is −0.0018.
    Their N₂ collision-induced absorption, 0.062 W/m², is negligible.
    Issue #653.
  - *The two-stream layer reflected too little* (closed by #989 and
    #727, Wiki study 59, PIFM under the hemisphere's beams: the clear
    sky now lies 0.0010 under the exact column, and the bands' sum
    below is study 33's, before it). For a thin layer under diffuse
    light it reflected 0.83 τ where the exact spherical albedo is about
    τ (the layer reflected $(D/2)\tau$ with $D$ = 1.66). At Earth's
    550 nm depth (0.0965) it reflected 9 % too little; it reflected too
    much only above τ ≈ 0.7, below 330 nm. The exact column is the study's own scalar
    adding-doubling (12 Gauss streams per hemisphere, Rayleigh phase
    function, no polarization), which matches the DISORT fit of
    Kokhanovsky, Mayer & Rozanov (2005) within 0.5 % up to τ = 0.5. Over
    the bands, with TSIS-1 and ozone, the exact column adds +0.0028. The
    diffuse geometry is not the cause: it is the exact set-up for a Bond
    albedo, and a single direct beam at μ₀ = 2/3 (the insolation-weighted
    angle, Cronin 2014) falls 0.0075 below the exact value. That bias is
    why the albedo was lit by diffuse light from #851, and the heating
    from #852, until the hemisphere's four beams took both (#989; "The
    direct beam", the light at the top). The error of treating Rayleigh
    light as scalar was not quantified. Issue #727.
  - *Together:* 0.1701 − 0.0147 − 0.0145 − 0.0018 + 0.0028 ≈ 0.142, at the
    top of the aerosol-free window (0.129-0.142). The window the test
    took, now retired, is above.
- **Earth's water.** The climate puts 1.735 cm of precipitable water in
  Earth's column at 77 % (the shortwave grid; 1.67 cm converged), against
  2.45 to 2.53 cm observed (NVAP heritage 24.5 mm and NVAP-M 25.3 mm,
  Forsythe et al. 2014). Issue #654. Study 33 found the comparison is not
  like for like: one column carries the observed field's outgoing
  longwave at about 1.76 cm and its absorbed sunlight at about 2.4 cm
  (*How much water one column holds*). The app's column is right for the
  longwave and holds about 0.65 cm too little for the shortwave: its air
  absorbs 3.8 W/m² less than the field would (48.41 against 52.19,
  measured), but only about 0.0025 of it reaches the Bond albedo (the
  rest is light the ground would have absorbed), and the climate reads
  only the Bond albedo (`shortwave_budget`'s `absorbed_by_air` feeds no
  engine). Moistening the whole column to 2.5 cm would darken its
  clear-sky OLR by 6.9 W/m² at 288 K (measured), out of the like-for-like
  window of study 32. Decided with the user (2026-11-25): the column
  keeps Manabe & Wetherald's line and 77 % for both halves, with no
  separate shortwave water; the shortwave is tested on the RFMIP field against line-by-line
  (above, study 35). The absorption tests scale the saturated shortwave
  column's vapour level by level to a given water, which tests the
  optics:
  - At 2.5 cm the air absorbed 55.80 W/m² under the table's Sun before #877, above
    the retired 48-54 window (above); the black-body Sun gave 52.70.
  - From 2.7 to 3.3 cm the absorption rises by 3.031 W/m² (Kim &
    Ramanathan's Table 2: 3.0, 1.3 + 0.2 per 0.3 cm; no longer tested)
    and the reflected light falls by 0.350 W/m² (0.4 ± 0.2, tested).
  - The 3.0 cm of Table 2 is the input of their sensitivity case, not the
    water of their global run (NVAP-NG, 2.45-2.53 cm, §[25]). The field
    average of a concave function lies below its value at the mean water:
    on RFMIP's profiles, by 3.05 W/m² weighted by area (49.45 against
    52.50 at the mean vapour), but the sunlight falls mostly on the wet
    tropics and weighting by it gives back 2.74 (52.19, study 33). Whether
    MT_CKD 4.3's continuum absorbs more than the Clough 1989 continuum and
    HITRAN 2000 of Kim & Ramanathan is still not quantified.
- **The Manabe–Wetherald water cap.** The falling humidity
  $RH(Q) = RH_s\,(Q - 0.02)/0.98$ (equation 2 of Manabe & Wetherald 1967,
  as `column.rs` cites it; Kluft et al. 2019 number it 3) stays below
  $RH_s$ at every level above the ground. On the model's moist adiabat
  at 288 K, $RH_s$ → 1 holds 2.47
  cm, 78 % of the saturated column's 3.165 cm. The jump from 2.47 to 3.165
  cm at $RH_s$ = 1 is the code's: `column::levels` builds any saturated
  surface as a fully saturated column (after Kopparapu et al. 2013 for
  moist and runaway airs), where the formula itself is continuous. A
  bisection on the falling profile cannot reach 3.0 cm for this reason
  (issue #654, closed by study 33). Earth needs no $RH_s$ near 1: the
  observed mean relative humidity near the ground, 0.79 at 0.95 of the
  surface pressure (RFMIP, study 33), is only a little wetter than the
  line's 0.73 there.
- **The upper atmosphere's equilibrium** (#852, study 46; "The upper
  atmosphere's equilibrium" above).
  - *Earth's water floor on every air.* Above the switch the column
    keeps at least Manabe & Wetherald's 3 × 10⁻⁶ g/g, Earth's dry
    stratosphere (Mastenbrook 1963 and Houghton 1963 through them),
    whatever the air: a departure (study 46 § 5, decided with the user
    on 2026-11-30), bounded by the saturation over ice at each level,
    so that the floor never puts in more water than a cold trap can
    hold.
  - *The floor in the upper troposphere.* Under an upper profile the
    levels under the switch keep the floor too, wherever the humidity
    law gives less: $r_{min}$ is the stratosphere's mixing ratio as
    Manabe & Wetherald take it, and the column extends it down to the
    ground. Whether they apply it below the tropopause, wherever their
    humidity law gives less, was not checked against their eq. 3 (open,
    study 49 § 7). A departure (Wiki study 49 §§ 1 and 3, decided with the user
    on
    2026-12-02). Without it the water jumped 8.1 times at the switch on
    the tier-2 Earth-like planet (seed 7): 0.58 ppmv by the law just
    under it, 4.71 ppmv by the floor at and above it. Since the
    equilibrium radiates the water of the profile it starts from, the
    level next to the tropopause took the floor's water when the start
    put it above the tropopause, which cooled it onto the adiabat, and
    the law's when the start put it under, which warmed it off: the
    tropopause changed level at every pass (0.1912 and 0.2146 bar), a
    cycle of period 2 that never settled. With the floor below the
    switch the cycle stops. It moves the Earth without O₂ of the
    census (tropopause one level up, 0.1376 to 0.1226 bar and 4.9 K
    colder, CO₂ +3.1 %); no value this page documents moves, the ozone
    Earth's levels under its switch already holding more than the floor.
  - *The sweep's bins left out and its tail band.* The bins a cold
    column cannot send out (`summed_bins`) and the band beyond the
    table are the ground's, clear, in the sweep, as `radiate` takes them
    for a column that leaves bins out. A column warm enough to sum every
    bin sends its tail out through the near infrared's absorption
    (`beyond`) in the sweep as in `radiate` (issue #910), and its levels
    take the tail by the same sweep per stream (a pair of CO₂'s and
    water's g-points, the continua with them) on `beyond`'s layer
    depths, under the cloud screen. The sweep's top gives `beyond`'s
    value to rounding (4e-16 of it from 335 to 600 K). Left clear, the
    sweep strayed from `radiate` by 1.16e-4, 4.77e-4 and 1.38e-3 W/m² on
    hot wet columns at 320, 335 and 350 K, past the sweep's 4e-4 from
    335 K; now by 1.9e-5, 2.4e-5 and 2.7e-5 W/m². Two parts stay
    simplified. The scattering part past 0.6 µm counts its net flux,
    the same at every level, upward (the air neither emits nor absorbs
    there; the cloud's layer takes what the screen stops). The tail adds
    nothing to the Λ diagonal the equilibrium divides by.
  - *The lower stratosphere.* Earth's settled equilibrium is 0.9 K
    under RFMIP's global mean at 0.01 bar (227.57 against 228.49 K),
    not asserted, within the spread of LBLRTM's own imbalance there
    (Wiki study 54); ozone's 45° N shape (+4.0 K) went with #878
    (study 55), the diffuse light's shape (+1.3 K) with #954 (study
    56), O₂, CH₄ and ozone's lines (+0.7 K) with #955, the layers'
    closure and the diffuse light's total (+1.2 K) with #989 (study
    59). At 0.1 bar it lies 0.03 K under RFMIP's mean
    on the test's loop, asserted; the
    11.2 K accepted on 2026-12-01 and 2026-12-02 were the 45° N
    reference's.
- **The methane anti-greenhouse.** The share of the star's light that the
  methane of the stratosphere absorbs, `methane::stratospheric_share`,
  takes its near-infrared half-saturation, `CH4_NEAR_IR_HALF_BAR`, from a
  calibration: 0.0013 bar, refitted from the legacy's 0.002 (a value
  anchored to the legacy sublimation line and a warmer Titan) so that the
  sourced Titan (1.467 bar, 5.65 % of methane, a 68.95 K skin) gives
  0.305 against 0.306 from McKay et al. (1991) ($1 - (94/103)^4$). It also
  lies within 15 % of the split of 0.2885 (0.5 × 1.5/2.6). Before the
  refit the sourced Titan gave 0.2516, −17.9 % on McKay's value. The
  saturated methane amount of that Titan, 2.03e-3 bar, is the cold-trap
  construction of Titan's greenhouse above, the 0.1 bar rule. The column
  no longer reads it (#1451) and holds 0.85 % of methane above its trap
  where this share counts 2.03 %, a departure left to issue #1493: the
  share grows with the skin's temperature, from 0.305 to 0.362 when the
  haze's disc adds its light (#1402), so that Titan's column alone
  settles 0.36 K colder with that light than without it. The share is
  taken only
  under the skin's stratosphere: under the equilibrium's profile the
  column's own shortwave absorbs that light in the stratosphere, so
  taking the share off as well counted it twice (0.83 W/m² on Titan;
  issue #1331, Wiki study 87 § 3), and `balance::absorbed` takes none
  there since issue #750.
- **Numerical choices with no source.** The $g$-split of eight intervals
  (edges 0, 0.3, 0.6, 0.8, 0.9, 0.96, 0.99, 0.998, 1, narrow where the line
  cores make $k(g)$ steep: Lacis & Oinas 1991 describe the method, not
  these edges), 20 levels per decade, the top share of the column
  ($10^{-3}$ of the surface pressure, at least $10^{-4}$ bar, which keeps
  water's emitting levels inside), 80 levels on the moist plateau and 80
  on a condensing CO₂'s (two constants), the opaque
  cut-off $e^{-40}$, the 0.2-5 µm range and 240 bands (they miss 4.5 % of
  the light of a 2600 K star, 0.7 % of the Sun's, which the code
  renormalises away), the 0.1 slant-depth threshold under which a
  $g$-point is merged, the 20 cm⁻¹ bin width and the sizes of the memos.
  Each has a convergence test: levels per decade against a grid 2.5 times
  finer (0.13-0.21 W/m²), the plateau grid against twice as many levels
  (under 0.5 W/m²; a heavy test, run with `mise run test:heavy` and not in
  CI), the CO₂ plateau's grid against twice as many levels (the balance's
  root within 0.1 K), the shortwave levels against 16 per decade (albedo under
  1e-3, absorption under 1 W/m²), halving the bins (0.006 W/m² on the
  forcing). The tests compare the model with itself: they prove the
  numerics converge, not that the physics is right. No convergence test
  yet covers the column's top share. The 0.13-0.21 W/m² hold for the
  clear column. Under its clouds, Earth's column at 288 K moved by
  0.89 W/m² against 320 levels per decade before the phase step below
  was split; since, 20 levels per decade stand 0.11 to 0.13 W/m² above
  320 under a clear sky and 0.29 to 0.33 W/m² under the clouds, from
  284 to 290 K, and 50 levels within 0.05 W/m² (study 32, measured).
- **The phase step of the moist adiabat** (study 32, issues #680 and
  #681). The latent heat of the moist adiabat jumps from vaporisation
  to sublimation at 273.16 K (the slope of the IAPWS curve, above).
  Before study 32 the midpoint step that crossed 273.16 K took the phase
  of its midpoint for its whole span: when the surface warmed, the
  midpoint passed 273.16 K and the troposphere above jumped colder by up
  to 0.4 K. Earth's outgoing radiation ran as a sawtooth with a period
  of about 4 K of surface temperature, ±0.2 W/m² under a clear sky and
  up to 1.2 W/m² under the clouds, whose tops sit above the step; the
  jump fell between 288.00 and 288.25 K, at the thermostat's 288 K. The
  step that crosses 273.16 K is now split there (`saturated_step`, the
  triple point a `Source:`, IAPWS R10-06(2009)), as the step that first
  saturates is: over liquid up to where the liquid step alone reaches
  273.16 K, over ice above. The test
  `earths_column_is_smooth_in_its_surface` sweeps Earth's column from
  284 to 292 K by 0.25 K: every step rises, and the rise changes by at
  most 10 % from one step to the next. With the split reverted it
  fails: under a clear sky the rise falls from 0.609 to 0.414 W/m²
  between 288.00 and 288.25 K (a change of 32 %), and under the clouds
  the radiation falls, by 0.641 W/m² (192 %). With the split, the rise
  changes by 1.3 % clear and 1.4 % cloudy.

  Earth's column (Earth's measured air, 280 ppm, 77 % surface humidity,
  under the skin of CERES's all-sky 240.1 W/m², `2^-¼` of its 255.09 K:
  214.51 K), W/m², before the split and since:

  | Surface | Clear before | Clear since | Cloudy before | Cloudy since |
  | --- | --- | --- | --- | --- |
  | 285.82 K (the reference Earth in planet PR 2d-4) | 269.42 | 269.43 | 236.89 | 236.95 |
  | 288 K | 274.72 | 274.63 | 241.81 | 241.25 |

  The clouds' longwave effect at 288 K is 33.38 W/m² since the split,
  32.91 before (at 288.00 K the old step sat on the low side of the
  sawtooth). It does not explain issue #681 (see there).

  *Calibration of the test's 10 %* (`SMOOTH_RISE_CHANGE`). It bounds
  the model's own numerics: the source read for the physics (Koll &
  Cronin 2018) says only that the radiation rises with the surface, and
  no published tolerance on a column model's smoothness was found in
  the sources read; no dedicated search was made. The bound is placed
  between two measured ends: a smooth `T⁴` changes its rise by 0.26 %
  per 0.25 K at 288 K and the split column by 1.3 to 1.4 %, the unsplit
  column by 32 % (clear) and 192 % (cloudy); 10 % sits a factor 7 above
  the first and 3 under the second. It is not derived from the fusion
  share of the latent heat (6.01 on 45 kJ/mol, about 13 %): a
  mis-phased step shifts the column above by a jump that does not
  shrink with the sweep's step, while the rise does, so the change of
  the rise depends on the sweep's step as well.

  *Calibration of 12 % for Titan's mixed air* (`TITAN_N2_ONSET_RISE_CHANGE`,
  the user's decision of 2026-12-27).
  `titans_mixed_air_rises_across_its_nitrogen_onset_aloft` has a bound of its
  own since Titan's air holds hydrogen (#720): where N₂'s onset crosses a
  level, at 82.3 K, a rise changes by 11.7 % over the next, against 7.3 %
  without the hydrogen, whose pairs flatten the rise there by a quarter and
  raise the onset's step by as much (9.2e-5 to 1.14e-4 W/m²). Every step still
  rises. No source gives a tolerance, as above.
- **CO₂'s phase step** (#703 PR 1). CO₂'s pseudo-adiabat had the same
  fault at its own triple point, 216.592 K (Span & Wagner 1996): its
  latent heat, the slope of its curve, jumps there from vaporisation to
  sublimation, and the midpoint step that crossed it took the phase of
  the points it read for its whole span. In a cold, CO₂-rich air that
  condenses from the ground up, the column above that step jumped colder
  by up to 1 K when the surface moved the step across 216.592 K. A
  methane Earth's collapsed air at 1.272 AU (12.54 bar of CO₂, 2.1 bar
  of methane, skin 190.68 K) sent out 1.31 W/m² less when its surface
  warmed from 239.105 to 239.110 K. Its energy balance then held a pair
  of false crossings just past each jump, and the climate's temperature
  search could stop on one: the collapse of that climate stopped at
  9.9 bar or at 8.0 bar depending on its step, both of them false
  balances. The step that crosses 216.592 K is now split there
  (`co2_step`), as water's is: over liquid down to where the liquid
  step alone reaches the triple point, over frost below
  (`co2_saturation_bar_over`, `co2_latent_j_mol_over`, the frost's
  curve held at the triple point above it). The test
  `a_co2_column_is_smooth_across_its_triple_point` sweeps a dry air of
  12.5 bar of CO₂ over 0.75 bar of N₂, under a 190 K skin, from 232 to
  239 K by 0.25 K: every step rises, and the rise changes by at most
  `SMOOTH_RISE_CHANGE` from one step to the next (176 % before the
  split, three steps falling by up to 0.30 W/m²; 5.6 % since, a factor
  1.8 under the bound where water's column sits a factor 7 under it).
  `a_co2_step_across_its_triple_point_takes_each_phase_on_its_part`
  holds one step of a twentieth of a decade from 216.8 to 218 K within
  0.01 K of the same step cut into 2000 (`CO2_STEP_TOLERANCE_K`):
  1.0e-3 to 3.4e-3 K split, 0.08 to 0.45 K before. Like
  `SMOOTH_RISE_CHANGE`, it bounds the model's own numerics between these
  two measured ends: no published tolerance on the step of a
  pseudo-adiabat was found in the sources read (Kasting 1991 and
  Kopparapu et al. 2013 give the slope, not its integration), and no
  dedicated search was made. The numbers at 1.272 AU were measured on
  #703 PR 1's branch (`feat/climate-longwave-gases`, `de97e27c`).
- **N₂'s pseudo-adiabat and its phase step** (issue #741, study 38).
  The column drew a dry adiabat through a saturated N₂ air; it now
  condenses N₂ where the air reaches N₂'s saturation
  (`volatiles::nitrogen_saturation_pressure`: the frost fit of Fray &
  Schmitt 2009 below 63.14 K, Span et al. 2000 above) and follows its
  pseudo-adiabat (`column::n2_lapse`, the construction of CO₂'s with N₂'s
  curve and its ideal-vapour latent heat, `nitrogen_latent_j_mol_over`),
  N₂'s share of the air thinning to what saturation leaves, as CO₂'s
  does. Its latent heat jumps at 63.14 K from 6.10 kJ/mol (the liquid's
  curve) to 6.64 kJ/mol (the frost's), so the step that crosses the
  triple point is split there from the start (`n2_step`, through the
  `split_step` water's and CO₂'s steps share). A cold N₂ body sits on
  that point, which is where its frost and its liquid are both stable
  (study 38). The tests:
  `a_saturated_nitrogen_column_follows_its_saturation_curve` holds every
  level of a pure N₂ column over its frost within
  `NITROGEN_PROFILE_TOLERANCE_K` (0.002 K) of N₂'s saturation
  temperature at its pressure (4.5e-4 to 5.5e-4 K measured; over a
  liquid ground plus the 0.27 % join of the two curves, 0.013 K);
  `a_nitrogen_column_is_smooth_across_its_triple_point` sweeps a
  saturated N₂ air from 63.5 to 66 K, its column crossing the triple
  point from its first layer to its fourth, and holds the change of its
  rise under `NITROGEN_SMOOTH_RISE_CHANGE` (1 %; 0.26 % split, 6.3 %
  with each point's phase, where water's 10 % would not see it); and
  `a_nitrogen_step_across_its_triple_point_takes_each_phase_on_its_part`
  holds one step from 63.3 to 63.6 K within `N2_STEP_TOLERANCE_K`
  (0.001 K) of the same step cut into 2000 (8.8e-5 to 1.3e-4 K split,
  0.013 to 0.022 K with each point's phase). The three bounds are
  calibrations of the model's numerics, between measured ends, as
  CO₂'s; no published tolerance was found.

  It reaches Titan too. The sourced Titan's column (1.467 bar, 5.65 % of
  methane, Titan's gravity) draws a dry adiabat from its 92.3 K surface to
  its 68.95 K skin, which it reached at about 0.52 bar; on the way it
  passed N₂'s saturation at about 0.65 bar and 73.5 K, and its N₂ was
  about 20 % over saturation at 0.58 bar (derived from the dry
  adiabat's `R/c_p` of 0.282 and N₂'s curve). The column now follows
  N₂'s curve from there and reaches the skin at about 0.34 bar, 2.7 K
  warmer than the dry adiabat at 0.52 bar (measured on the column). The
  warmer air aloft sends out more: the tier-1 column settles at
  91.81 K, 0.49 K under its 92.30 K (below), and the settled Titan on
  its measured air at 92.33 K against 92.64 K. All of it is the
  longwave. The shortwave column (`Profile::SHORTWAVE`, which the Bond
  albedo reads) condenses N₂ too, up to its top with no skin, but it
  absorbs only with CO₂ and water: Titan's Bond albedo is 0.2680 over a
  93.65 K ground on `main` and on the branch, and 0.28294 against
  0.28293 settled (a 1e-5 change, about 3e-4 K of the ground). Where an
  air holds CO₂ or water, condensing its N₂ in that column is right as
  in the climate's: an air cannot stay far over its saturation
  (Charnay et al. 2014, §3); the missing skin is the shortwave's own
  simplification. Study 38 expected the law
  to touch only bodies whose N₂ condenses at the ground; it did not
  probe Titan's column, where the dry adiabat, not the ground, brings
  the air to saturation. The real Titan does not saturate: along
  Huygens's profile its N₂ reaches at most 0.52 of its saturation, near
  0.3 bar, because its troposphere is 4 to 8 K warmer than the column's
  between 0.3 and 0.9 bar (study 39, [Nitrogen
  phases](nitrogen-phases.md#titans-column-against-huygens); the
  column's troposphere is issue #750). The user kept the condensation
  and refitted the Titan test's bound to 1.9 K on 2026-11-27, 1.5 K
  since issue #750 (above).
- **Methane's pseudo-adiabat** (issues #744 and #750, Wiki [study
  91](https://github.com/cyboooooorg/map-generator/wiki/91-methane-moist-adiabat)).
  The column counted methane in its dry air's heat capacity and stepped up the
  dry adiabat through Titan's saturated troposphere (study 39's second cause of
  its too-cold column), and it held at every level the mixing ratio its cold
  trap lets through, the saturation at the skin over 0.1 bar: 2.03 % on Titan,
  36 % of the 5.65 % measured low down (derived; issue #744). Methane is now a
  condensable of the column's parcel, as N₂: below its onset a level holds the
  ground's methane, above it what methane's saturation leaves, and the air
  follows methane's pseudo-adiabat (`ch4_lapse`, `ch4_step` split at its triple
  point through `split_step`, the onset placed by `onset_fraction`, nothing
  above its critical point, `ch4_excess` held at the critical pressure there),
  its latent heat the slope of methane's curve
  (`volatiles::methane_latent_j_mol_over`) and its non-condensing air the other
  gases (`DryAir::cp_without_ch4`). Above the column's cold trap, where its air
  reaches the skin, every level keeps the share the parcel has there; under an
  upper profile, each level keeps the least share its saturation left on the
  way up, the cold point's above it (issue #1451, the user's decision of
  2026-12-26), the saturation read at the level's own temperature under the
  switch too (issue #1496): on Titan, whose trap sits near 0.23 bar, 0.85 %.
  Until then it took the mixing ratio of `radiating_methane_bar` (saturation at
  the skin over 0.1 bar, 2.03 % on Titan) wherever that took methane off the
  ground's share: at the threshold, 0.0597 bar of methane under 1.39 bar of N₂
  over a 90.5 K ground, the outgoing radiation fell by 4.9 % at once, and
  Titans near it did not settle. Only the anti-greenhouse
  (`stratospheric_methane_bar`) still reads that rule, before any column is
  built (issue #1493). The search of N₂'s onset in a step lets the methane
  condense along it: held at the share of the level below, it placed the onset
  too high, and the air above jumped by 0.015 K wherever the onset crossed a
  level. Between 81.75 and 88.25 K a rise of Titan's outgoing radiation then
  changed by 7.3 % at most against the next, 11.7 % since its air holds
  hydrogen (#720), which the figures that follow predate (44 % at 87.0 K
  before, where N₂ stops saturating at the trap); it still changes by 41 % at
  88.35 K, where the ground's own methane saturates, and by up to 17 % between
  78.3 and 81.1 K, a cause not isolated (issue #1427; measured from 78 to 97 K
  by 0.05 K). Under grounds of 91 to 114 K, about 17 bar of N₂ and 2 bar of
  methane, the outgoing radiation still falls by up to 5 % of the absorbed
  light. The fall ends within about 3 K of the ground where that N₂ saturates,
  112.6 K at 16.97 bar: it may belong to airs that could not exist over such
  grounds, which is not shown (issue #1451). The tests (tier 1):
  `methane_latent_heat_is_the_curves_slope` (8.67 kJ/mol against 8.519 kJ/mol
  at 99.54 K within 2 %, 8.54 against 8.17 at 111.7 K within
  `METHANE_BOILING_LATENT_TOLERANCE`, 5 %, 9.70 against 9.62 at 77 K over the
  frost within 2 %);
  `titans_methane_holds_its_ground_share_up_to_its_saturation` (the sourced
  Titan's ground holds its 5.65 %, no level under the trap over its saturation,
  the trap's own share at every level above it, and the column saturates from
  1.0386 bar against the 1.0 bar of Niemann et al. 2010 and HASI, within
  `TITAN_METHANE_ONSET_TOLERANCE_BAR`, 0.13 bar, one step of the grid at 1 bar,
  and the skin's saturation leaves the trap's share between the pressures of
  its two levels);
  `titans_methane_keeps_its_least_share_under_an_upper_profile` (the sourced
  Titan under a profile with HASI's cold point, 70.33 K at 0.0934 bar, and a
  pocket 2 K over the adiabat from 0.8 to 0.6 bar);
  `the_radiation_has_no_step_in_the_grounds_methane` (1.39 bar of N₂ over a
  90.5 K ground, 0.050 to 0.065 bar of methane by 0.0005 bar: the outgoing
  radiation moves by 0.038 % a step at most, under `GROUND_METHANE_CHANGE`, 0.5
  %, a tenth of the 4.9 % step it had);
  `titans_column_rises_across_its_methane_onset_and_trap` (grounds from 93 to
  96 K, the onset and the trap each crossing a level, the rise changing by 5.1
  % at most, under `SMOOTH_RISE_CHANGE`, 10 %);
  `a_methane_column_is_smooth_across_its_triple_point` (a saturated methane air
  from 91 to 94 K, its rise changing by 1.797 %, under
  `METHANE_SMOOTH_RISE_CHANGE`, 2 %, placed between the split step's 1.797 %
  and the unsplit step's 39.5 %) and
  `a_methane_step_across_its_triple_point_takes_each_phase_on_its_part` (one
  step from 90.9 to 91.5 K within 4.5e-5 to 2.1e-4 K of 2000 substeps, under
  `CH4_STEP_TOLERANCE_K`, 0.001 K, N₂'s bound reused);
  `a_methane_column_cools_through_its_critical_point_finite` sweeps 100 bar of
  methane over 10 bar of N₂ from 185 to 200 K. Earth's and Mars's columns,
  where methane never saturates, keep their bits (checked against `main` on
  Earth, Earth with 1.9 ppm of methane, a 250 K Earth with methane, and Mars,
  clear and climate columns and shortwave). Titan's column settled at 88.133 K
  (92.259 K before). The shortwave columns (`levels`, `levels_under`, built
  with no skin) held all the ground's methane at every level (the cold trap
  needed a skin); they now condense it on their own adiabat too, their methane
  thinning to its saturation above the onset: Titan's Bond albedo moves from
  0.2512 to 0.2726.
- **The methane adiabat's tolerances** (#744, Wiki
  [study 91](https://github.com/cyboooooorg/map-generator/wiki/91-methane-moist-adiabat)
  §§ 8 and 10). Calibrations, not laws, each the user's decision of
  2026-12-19 but the last two, which are #1451's. What was searched and not
  found: a published tolerance on a column model's smoothness, on a
  pseudo-adiabat's step, on the placement of a condensation onset against a
  sounding, or on an ideal-vapour latent heat, and a one-dimensional model of
  methane's pseudo-adiabat to compare against (study 91 § 2):
  - *`METHANE_SMOOTH_RISE_CHANGE`, 2 %*: the most a rise of a saturated
    methane column's outgoing radiation may change over the next across
    methane's triple point (91 to 94 K), placed between two measured
    ends as N₂'s bound: the split step changes a rise by 1.797 %, a step
    taken over the phase of each point it reads by 39.5 %.
  - *`CH4_STEP_TOLERANCE_K`, 0.001 K*: how far one step of methane's
    pseudo-adiabat across its triple point may land from 2000 substeps,
    N₂'s bound (`N2_STEP_TOLERANCE_K`) reused; measured 4.5e-5 to
    2.1e-4 K split, 0.019 K with each point's phase.
  - *`TITAN_METHANE_ONSET_TOLERANCE_BAR`, 0.13 bar*: how far the column's
    first level saturated in methane may sit from the 1.0 bar of Niemann
    et al. 2010 and HASI: one step of the climate's grid at 1 bar,
    `1 bar × (10^(1/20) − 1)` = 0.122 bar, rounded up, since the onset
    is read at the first level past it; measured 1.0386 bar.
  - *`METHANE_BOILING_LATENT_TOLERANCE`, 5 %*: the tolerance of methane's
    ideal-vapour latent heat against the 8.17 kJ/mol measured at
    111.7 K (Majer & Svoboda 1985); measured 4.51 % over it, the
    ideal vapour's departure, which grows with the vapour's pressure as
    N₂'s does, kept because it agrees with the curve the adiabat
    condenses on.
  - *`GROUND_METHANE_CHANGE`, 0.5 %*: the most the outgoing radiation may
    move over a step of the ground's methane (#1451), a tenth of the
    4.9 % step it had and thirteen times the 0.038 % measured without it
    (0.022 % before Titan's hydrogen, #720).
    Searched and not found: a tolerance on a column model's smoothness.
  - *`TITAN_MISSING_WARMING_K`, 5.7 K*: how far under Titan's measured
    93.65 ± 0.25 K the column may settle, the measured gap (87.976 K,
    5.674 K under it; 6.9 K before #720, 5.0 K before #1451, 5.6 K
    before #1402) rounded up to the next 0.1 K, refitted by that rule when one
    of its
    causes is fixed (*Titan's greenhouse is short of the measured one*, above).
    Searched and not found: a split of Titan's greenhouse that gives each
    missing term in kelvin (study 36).
- **Condensing only below the critical point** (#796). CO₂ and N₂ have
  no curve above their critical points (304.1282 K and 73.773 bar, Span
  & Wagner 1996; 126.192 K and 33.958 bar, Span et al. 2000): there their
  saturation pressure is infinite and their latent heat 0, and a
  pseudo-adiabat started there divides 0 by 0. The step in which either
  gas first saturates was split by its excess `ln(p / p_sat)` taken
  linear across the step, with N₂'s held at its critical pressure above
  its critical point and CO₂'s, -∞ there, not held at all. A step that
  started above the critical point and ended below it, with the gas
  thicker than its critical pressure, then began the pseudo-adiabat at
  its start, above the critical point, and the column radiated NaN. A
  runaway's air of about 1 060 bar of CO₂ and 80 bar of N₂ did this at
  a 268 K surface through N₂'s point and at 400 K through CO₂'s, and the
  ice threshold's search failed on it. The split now never starts the
  pseudo-adiabat at or above the critical point: a step that starts
  above it saturates where it cools through it at the earliest, at the
  largest temperature below it (`T` taken linear across the step), and
  CO₂'s excess is held at its critical pressure above its point, as
  N₂'s. Every column the split began below the critical point keeps its
  bits; only those that radiated NaN change.
  `a_column_cools_through_its_gases_critical_points_finite` sweeps that
  air from 250 to 450 K by 10 K, from 300 to 310 K by 0.5 K (around
  CO₂'s critical point, 304.13 K) and at 268 K (where the runaway's N₂
  crossed its point), each column finite and positive (NaN before).
- **The condensation onset found exactly** (#999, Wiki
  [study 79](https://github.com/cyboooooorg/map-generator/wiki/79-co2-onset-sawtooth)).
  The step in which water, CO₂ or N₂ first saturates is split where it
  does, the rest taken on its pseudo-adiabat. The fraction of the step
  was the excess `ln(p / p_sat)` taken linear across the step; along the
  step's path the excess is curved, so the onset missed by up to 0.01 of
  a step, a miss that vanishes at both ends of a step. The column above
  then sawed with the grid: a thick CO₂ air's outgoing radiation (study
  79's methane Earth, 19.75 bar of CO₂ by weight) fell by up to 0.013
  W/m² once per level step on its plateau, so its balance could have
  several roots, and the system's reference Titan's sawed by about
  0.0045 W/m² at N₂'s onset (study 79, § 5). The fraction is now the
  root of the excess on the step's own path, the step the column would
  take before the onset over a share of its span: for water, its
  unsaturated midpoint step; for CO₂, that step, or water's moist step
  (`saturated_step`) when the water is saturated at the step's start,
  water's split included when it falls in the same step; for N₂, the
  step before its own split. One bisection (`onset_fraction`) finds it,
  run until its bracket is no wider than `f64::EPSILON`, the resolution
  of a fraction on `[0, 1]`: the bracket stays a power of two, so it
  takes exactly 52 halvings, even for an onset near the step's start. No
  number is added, and the cost per column does not move. The critical
  point's rule above is kept. Tier 1 holds it:
  `a_thick_co2_column_rises_across_its_onset` scans that air from 249 to
  254 K by 0.05 K, its rises all non-negative (down to −0.0012 W/m² per
  step before); a scan of `TITAN_SURFACE_AIR` (Huygens's 1.467 bar with
  5.65 % of methane) from 88 to 91 K, where its N₂ onset crossed a level
  near 88.5 and 90.35 K, held its rises changing by under
  `SMOOTH_RISE_CHANGE` (5.6 %; 59 % before, both measured on this
  change's code). Since methane condenses in the adiabat (#744, Wiki
  study 91) that air's methane saturates from the ground below 88.35 K
  and its N₂ saturates aloft only from about 80 to 87 K:
  `titans_mixed_air_rises_across_its_nitrogen_onset_aloft` scans it from
  81.75 to 88.25 K, its N₂ onset crossing levels 3 to 12, its rises
  changing by 11.7 % at most (#720, a bound of its own above), 7.3 %
  before its hydrogen, since the search of that onset lets methane
  condense along the step (#1451; 10 to 14 % at each crossing under
  84.6 K before), and
  `titans_column_rises_across_its_methane_onset_and_trap` scans 93 to
  96 K (5.1 %). Earth's moist plateau
  (`EARTH_MOIST_PLATEAU`) moved by 0.0017 W/m² and was re-measured. What
  is left against a finer grid, about 0.02 W/m² on the CO₂ plateau, is
  the grid's own convergence (#1299, next item).
- **The CO₂ plateau's grid** (#1299, Wiki
  [study 81](https://github.com/cyboooooorg/map-generator/wiki/81-co2-plateau-grid-convergence)).
  On the plateau of a thick condensing CO₂ air (Kasting 1991) the
  outgoing radiation rises by only about 0.013 W/m² per kelvin, so the
  0.02 to 0.1 W/m² that 20 levels per decade send out too much (a coarser
  grid always sends out more) left the balance's root 0.7 to 2 K too cold
  on study 81's 13 cases (CO₂ 2 to 50 bar, 0.38 to 2.5 g, hosts 3300 to
  5772 K). On 80 levels every root lies within 0.099 K of 160 levels, at
  2.8 to 3.3 times the cost of an outgoing radiation.
  `CO2_PLATEAU_LEVELS_PER_DECADE` (80, `Profile::CO2_PLATEAU`) is a
  calibration of its own, not shared with the moist plateau's, held by
  the tier-1 test `the_co2_plateaus_grid_is_converged` (the root on 80
  levels within 0.1 K of 160 on study 81's base air, and 20 levels more
  than 0.5 K colder). A grid switched with the surface temperature would
  bring back several roots: saturation flips seven times at the
  plateau's ragged top (study 81 § 4). The grid follows instead the
  climate's path (rule H′, the user's, 2026-12-12), decided in one place
  (`ClimateBody::grid`), each time by one test: 80 levels when the air's
  CO₂ reaches its saturation in the 20-level column, below its skin, at
  the body's grey body under no albedo (its light and internal heat,
  emissivity 1; `co2_saturates`, the column's own onset). At an
  emissivity of 1 that grey body is the hottest the lowest end of a
  balance's bracket reaches, and CO₂ saturates at every temperature under
  its plateau's top, so the grid fits every balance of that air; the
  exceptions are a water runaway, whose lowest end is its steam's
  boiling point, and an emissivity under $1 - A$, whose lowest end lies
  above that grey body.

  - A collapse search (a CO₂ with no thermostat to hold it frosting out
    where the surface is cold enough: every wet body's icy starts, thaw
    search and frozen branch, and a thermostat past its most CO₂) takes
    the grid of the test on the inventory air with the CO₂ it holds at
    its entry, and keeps it through the search. Earth's icy starts, at
    hundredths of a bar, stay on 20 levels.
  - The carbon thermostat, its regulated balance and the maximum
    greenhouse stay on 20, so that a thermostat world such as Earth keeps
    its climate to the bit (#1310 follows the maximum greenhouse, #1311
    the thermostat).
  - A dry body, or a wet one without plates, balances its inventory air
    on the grid of the test on that air, decided once.
  - The longwave slope takes the grid of the path that settles its air.

  The upper atmosphere's equilibrium keeps its own 20-level grid; its
  profile is read by pressure and σ, never by level, so it lays out on
  an 80-level column as on a 20-level one.
- **Argon (study 29).** The column counts argon as air in the lines'
  widths and in the water's foreign continuum, where
  it broadens CO₂'s lines 0.78 times as much as N₂ and water's about 0.37
  times as much as air (*Which gases absorb, and where*). On Earth that
  overstates the foreign broadening by about 0.2 % for CO₂ and 0.6 % for
  water (derived from argon's 0.93 % of the moles), an effect too small to
  estimate from a source. An N₂-equivalent broadening pressure, `p − (1 −
  β) p_Ar` with `β` the ratio, would need the table read at a pressure
  other than the level's, which no test asks for yet. The column reads
  partial pressures, shares of the moles; the system keeps its airs in
  weights and converts them at each call (`Weights::partial_pressures`,
  issue #749): Earth's argon is 1.29 % of the air by weight and 0.93 % of
  its moles.

**Changes from the legacy model.** The port changes these on purpose, after
a literature check of every number and citation (the full audit is in the
[Wiki study](https://github.com/cyboooooorg/map-generator/wiki/19-radiative-transfer-audit)):

- **Water saturation.** The legacy curve held the latent heat at
  2.4e6 J/kg. It overshot the real saturation pressure by 58 % at 600 K
  and gave 367 bar at the critical point instead of 220.64. The app now
  uses the IAPWS saturation curve (Wagner & Pruß 1993; sublimation of
  ice Ih after Wagner et al. 2011 below the triple point).
- **CO₂ and methane saturation.** The legacy drew both from values
  quoted from memory: CO₂ by Clausius–Clapeyron from 216.6 K and
  5.185 bar, with 26.1 kJ/mol below and a single 16.6 kJ/mol above;
  methane with 9.1 kJ/mol below 90.7 K and 0.117 bar. The app now uses
  the equations of state's vapour curves and CO₂'s sublimation equation
  (above). Against the equation, the legacy's constant CO₂ line was
  −1.3 % at 150 K, +19 % at 120 K and +77 % at 100 K; methane's new line
  is 22 % lower at Titan's 69 K skin.
- **Scope of the Bond albedo.** It takes one ground albedo. The cloud
  albedo is fitted on the all-sky Bond albedo, 0.293
  (Stephens et al. 2015; Kato et al. 2018: 0.2915). The legacy fitted 0.30,
  a pre-satellite value, 0.007 to 0.01 too high.
- **Rayleigh.** The cross-section of each gas comes from its refractive
  index and King factor (the per-gas table above), not from the square of
  a static polarizability. The old rule gave O₂ 6 % too low against N₂
  (0.82 against 0.874 per molecule); the new one gives CO₂/N₂ = 2.5 per
  molecule, as Kopparapu et al. (2013, §2.2.1) say. H₂O, which legacy
  left out, is in the sum; the King factors of NH₃ and SO₂ are ab initio
  (Chong 2018), not measured.
- **Methane's anti-greenhouse** is refitted: `CH4_NEAR_IR_HALF_BAR` is
  0.0013 where the legacy had 0.002, so that the sourced Titan gives
  McKay et al.'s 0.306 within 1 %.
- **Heat capacity of NH₃** is its JANAF table at the column's
  temperature (35.652 J/(mol·K) at 298.15 K, Chase 1998, H-083; issue
  #828), where the legacy had a transposed 35.06.
- **Clear-sky air absorption** of water vapour and CO₂ is no longer
  checked against a window (it was 48 to 54 W/m² on 2.5 cm of water,
  retired on 2026-11-25 with issue #655, until the total is compared with
  LBLRTM, #715): its responses to CO₂ and to water are checked against
  LBLRTM on RFMIP's field instead, not "about 70". The observed 72-73
  W/m² (Kim & Ramanathan; CERES 73.0) holds the O₂ and aerosols the
  shortwave does not, and the ozone it holds over an oxygen air.
- **The haze's reflection and absorption** were the legacy values
  (`HAZE_ALBEDO`, `HAZE_ABSORPTION`), fitted on Titan's Bond albedo taken
  as 0.27 under the legacy Rayleigh law. Since issue #750 the haze is
  laid by height with DISR's measured optics ("Titan's haze by height"
  above), so no constant of it is fitted on the albedo and the refit of
  issue #656 is closed: Titan's Bond albedo comes out at 0.251 over a
  ground of 0.122, against Li et al.'s 0.265 ± 0.03. Titan's ground still
  has no measured broadband albedo: its 0.2 is a calibration,
  `FALLOUT_ALBEDO` (study 24, Wiki page `24-surface-cover-audit`; the
  Huygens spectra are local and spectral).
- **Citations** are corrected where they were wrong: the DOIs of Meador &
  Weaver 1980, Haus et al. 2016 and Li et al. 2011; the sections of
  Pierrehumbert 2010 (the skin temperature is §3.6, phase change §2.6);
  Niemann et al. 2010 for Titan's 5.65 % of methane; the CO₂ CIA file
  documented by HITRAN2024; Kopparapu et al. no longer credited with the
  Manabe–Wetherald profile, nor with 34.9 bar at 273 K (they write 37.8
  and 35 bar).

**A check that is not like for like, and a known gap.** The test that
doubling CO₂ forces 3.7 ± 0.6 W/m² (Myhre et al. 1998) compares an
instantaneous, clear-sky change of the outgoing radiation at fixed
temperatures with a global-mean, cloudy-sky, stratosphere-adjusted
forcing at the tropopause, which is usually larger. It is a plausibility
band, checked on the legacy test profile (3.41 W/m² for 280 to 560 ppm).
On the AFGL mid-latitude summer profile (Anderson et al. 1986, read in
libRadtran's `data/atmmod/afglms.dat`, mirror
`https://github.com/ashiklom/libradtran` at commit `208f5465`, SHA-256
in the Sources), with RTMIP's 287 to 574 ppm and 294 K surface, the
like-for-like quantity is the instantaneous clear-sky forcing at the top
of the model of RTMIP's line-by-line codes: 2.80 W/m², standard
deviation 0.06 (Collins et al. 2006, Table 8, case 2b-1a). The column
gives 3.01 W/m², 3.4 standard deviations above it and the same on a
profile refined tenfold: outside both 2.80 ± 0.12 and the 3.7 ± 0.6
band. It departs from RTMIP's set-up: it holds no ozone (RTMIP keeps the
profile's O₃), N₂ stands in for the O₂ RTMIP removes as CO₂ grows, and
it sums 0-5000 cm⁻¹ where the line-by-line codes take 4-100 µm. The
candidate causes are untested: the missing ozone, the error of the
k-distribution against line-by-line, and the table's CO₂ line shape or
continuum. Issue #643 tracks it.

**Earth's outgoing longwave against CERES (study 32, issue #680).** The
climate's column for Earth (288 K, 280 ppm of CO₂, Earth's measured air,
77 % relative humidity at the surface, skin 214.51 K) sends out
274.22 W/m² under a clear sky since the N₂ and O₂ pairs of #703
(274.63 W/m² before them, and 241.25 W/m² under its clouds; 274.72 and
241.81 W/m² before the phase step above was split). Against
CERES's 267.9 W/m² the clear sky looked 7 W/m² too bright. The
comparison is not like for like. The study (Wiki,
[32-longwave-against-ceres-audit](https://github.com/cyboooooorg/map-generator/wiki/32-longwave-against-ceres-audit))
read the sources below and measured the column with scratch runs of
its own code (diagnostics, nothing fitted on them):

| From CERES to the column | W/m² | From |
| --- | --- | --- |
| Clear sky of the cloud-free scenes, Ed4.0, 2005-2015 | 268.1 | CERES EBAF Ed4.0 data quality summary, Table 6-1 |
| The same air without its clouds (the column's clear sky) | −2.2, to 265.9 | Loeb et al. 2020, Table 3 |
| Ozone, absent from the column | +4 to +10 | Schmidt et al. 2010, Table 1 (all sky, removed: 2.7 % of 155) to Kiehl & Trenberth 1997, Table 3 (clear sky: 8 alone, 10 with its overlaps) |
| Methane, N₂O and halocarbons at present-day amounts (N₂ and O₂ out since the column holds their pairs, #703) | +3.39 (+3.64 with N₂ and O₂ before) | Hogan & Matricardi 2020, Table 4 (line by line, each removed) |
| CO₂ from about 389 ppm (July 2005 to June 2015, NOAA) to 280 ppm | +1.75 | the column |
| A black surface, where RFMIP's surfaces have an emissivity of 0.98 | at most +1.6 | 2 % of the clear-sky net surface flux, 81.0 W/m² (Loeb et al. 2020, Table 3) |

A column of water vapour and CO₂ alone should therefore have sent out
275.5 to 282.9 W/m² at 280 ppm (the sum of the table, study 32). Since
the column holds the N₂ and O₂ pairs (study 36, issue #703) the sum
leaves them out: about 275.2 to 282.6 W/m². The column's 274.22 W/m²
(274.63 before the pairs, 274.72 before the split) lies about 1 W/m²
under that range, not above it: it falls inside only the window widened
by CERES's uncertainty, below.

The test `earths_clear_sky_column_is_ceres_like_for_like` (tier 1)
held it there until the user's decision of 2026-11-27 (study 40,
below), which removed it: the single column's gap is recorded here,
and the acceptance criteria of track T11 (issue #757) hold it. Before
issue #704 it built the window from the table: 268.1 − 2.2 + 3.39 (`MINOR_GASES_W_M2`,
Hogan & Matricardi's CH₄, N₂O and halocarbons; 3.64 with N₂ and O₂
before #703) + 1.76 (Myhre et al. 1998's
$5.35 \ln(389/280)$ for the CO₂ of CERES's years, NOAA), plus ozone from
4.2 to 10 and a black ground from 0 to 1.6, widened by CERES's
uncertainty (0.75 % of 268.1 and 2.75 W/m², the two terms of the data
quality summary, combined here in quadrature: 3.4 W/m²):
271.83 to 286.08 W/m² (272.1 to 286.3 before #703). Since #704 the
test's air carries CERES's methane (1803 ppb), N₂O (324.2 ppb, source 124) and
ozone (300 DU), which the column absorbs, so the window keeps only the
halocarbons (0.39 W/m²): 264.64 to 273.08 W/m². The column gives
261.235 W/m², 3.41 under it (264.642 − 261.235 = 3.407; see below).
It ran the
climate's own clear column (`Profile::CLEAR`) on Earth's measured air
(78.08 % N₂ and 20.95 % O₂ of 1.014 bar, NASA's fact sheet), 280 ppm,
77 % surface humidity at 288 K, under the skin of CERES's all-sky 240.1 W/m²: the
column's `skin_temperature`, `2^-¼` of the effective temperature
$(240.1/\sigma)^{1/4} = 255.09$ K, 214.51 K. Before #704 it gave
274.22 W/m² (274.63 before the N₂ and O₂ pairs, 274.72 before the
split), inside the window but under its nominal part. It
replaces `earth_clear_sky_olr`, which ran a fixed 6.5 K/km profile with a
uniform 77 % humidity, 11 W/m² darker than the climate's, against
267.9 ± 10 W/m² (a calibrated tolerance).

**Since #704 it fails** (study 36's second pull request, before #741).
Ozone, methane and N₂O take 12.98 W/m² from the column (274.22 to
261.24), inside the sum of the sources' removals (ozone 4.2 to 10,
methane 1.5 to 1.87, N₂O 1.5 to 1.88: 7.2 to 13.75) but near its top,
and the column without them was already 1 W/m² under the nominal range.
Two parts of it are measured: in the column's stratosphere, held at the
skin temperature (214.51 K, no ozone heating), ozone takes 8.37 W/m²
where it takes 7.46 on RFMIP's own temperatures, and N₂O takes 2.18
where the sources give at most 1.88. On RFMIP's 100 profiles with all
its gases but the halocarbons, the column gives 263.90 W/m² against
LBLRTM's 263.20 with them (0.39 W/m² for the halocarbons): there it is
right (over a black ground; over RFMIP's grey grounds it gives
263.300 since #878, 262.934 before, against the line-by-line codes'
263.429 without the halocarbons, below). The single column, not the
radiation code, is dark. The cloud refits of #705 do not touch a clear
sky. Study 40
(below) found the stratosphere's heat is not the cause, and the user
decided on 2026-11-27 to hold the radiation on RFMIP's field instead
and to leave the single column's profile to track T11, "the climate
column's upper atmosphere" (issue #757, with #750 and #752).

**The radiation on RFMIP's field (tier 3).** The test
`column::rfmip_tests::the_columns_clear_sky_is_the_line_by_line_codes_on_rfmips_field`
runs the column's radiation on RFMIP's 100 present-day profiles, each
at its own temperatures and water, its ozone column laid out on the
global-mean shape the app uses (`OzoneProfile`, RFMIP's weighted mean
since #878, not each site's own profile), with
RFMIP's CO₂, methane, N₂O and O₂ (the column of
`crates/science/data/RFMIP.md`), each over its own ground: grey, at
RFMIP's surface temperature and emissivity (0.98), the air at the
surface at RFMIP's lowest level's temperature. Weighted by the sites'
weights it gives 263.300 W/m² (262.934 on the U.S. Standard's ozone
shape, before #878). The column has no halocarbons, so the
reference is RFMIP's "PI HCs" experiment (12): present day with the
halocarbons at their pre-industrial amounts. The five line-by-line
codes of Pincus et al. (2020; their published fluxes, source 122) give
262.4495 (ARTS 2.3), 263.5135 (GRTCODE), 263.7986 (RFM-DISORT),
263.7139 (LBLRTM 12.8) and 263.6705 W/m² (4A/OP 1.5): a mean of
263.429, sample standard deviation 0.557. The column is 0.129 W/m²
(0.05 %) under their mean, 0.414 under LBLRTM's, 0.851 over ARTS's
(0.495, 0.780 under and 0.485 over before #878).
LBLRTM's ESGF files (source 121, weighted by `tools/rfmip-shortwave`)
give 263.2287 for present day and 263.7138 for "PI HCs", its own
`p1-f1` values; RTE-RRTMGP-181204's give 263.2301 and 263.6449.

What changed in the column, measured on the field, W/m²:

| The column | Outgoing |
| --- | --- |
| Black ground, the air at the surface at the ground's temperature (before) | 263.903 |
| Black ground, the air at the surface at RFMIP's lowest level | 263.761 |
| Grey ground (0.98), reflecting nothing | 262.367 |
| Grey ground, reflecting an air at the ground's temperature | 262.925 |
| The same, reflecting the light the air sends down (double-precision sum from the ground up) | 262.828 |
| The test: the grey ground's bound, each site's ozone column integrated linear in `ln p` (293.9 DU on average, 294.6 before) | 262.934 |
| The same, the ozone laid on RFMIP's global-mean shape (#878) | 263.300 |

The column sums its radiation to space and does not hold the light the
air sends down, so the grey ground reflects that of an air at the
ground's temperature (`Ground`, in `column.rs`), an upper bound: the
real air is colder and sends down less. The heavy test
`the_grounds_reflection_bound_is_within_its_calibration` measures the
bound's excess with a double-precision sum from the ground up: 0.0956
W/m² on the field (0.0968 before #878).

*The user's decision (2026-11-27).* The tolerance of this test is a
calibration built from what remains uncertain in the test's inputs,
each measured on the field, and not RRTMGP's error against LBLRTM. It
amends study 36's rule ("no worse than RRTMGP",
[longwave-absorbers.md](longwave-absorbers.md), "Decisions") for this
test only: RRTMGP is within 0.033 W/m² of LBLRTM on this field
(Pincus et al. 2019, Table 1; 0.0014 in the ESGF files), much closer
than the reference itself is known, since the five line-by-line codes
spread over 1.35 W/m² on the same air. The methane and N₂O steps keep
study 36's rule.

*Calibration of the field test's tolerance.* The test holds the column
within the sum of three terms of the line-by-line codes' mean
(0.700 W/m²):

- **The reference's spread**, 0.557 W/m²: the sample standard
  deviation of the five codes on "PI HCs". They differ by their line
  lists, line shapes and continua; the column's HITRAN2024 and MT_CKD
  4.3 are one more such set.
- **The ground's reflection**, 0.1 W/m² (`REFLECTION_BOUND_W_M2`): the
  bound's measured excess, 0.0956 (0.0968 before #878), rounded up;
  the heavy test holds it.
- **The pre-industrial halocarbons** that "PI HCs" keeps and the column
  lacks: at most 0.043 W/m². Their removal is linear in their amounts
  (the optically thin expressions of Ramaswamy et al. 2001, Table 6.2,
  source 123), so
  they take at most the largest ratio, over the input file's three
  equivalents, of their pre-industrial amount to what present day adds
  (19.15 against 237.91 ppt of HFC-134a equivalent, 8.05 %), times what
  the codes find removing present day's take: 0.530 W/m² (their mean;
  0.485 for LBLRTM).

The terms add linearly, as bounds; the reflection and the halocarbons
both make the column brighter than the reference, so the symmetric
window holds them generously. What was searched and not found: an
absolute accuracy of the line-by-line codes' top-of-atmosphere flux on
this field (Pincus et al. 2020 compare the codes' forcings, not their
absolute fluxes; their spread is the measure taken here), and a
line-by-line value with RFMIP's halocarbons removed entirely. Carbon
monoxide (120 ppb in RFMIP's present day) is not in the column and was
not measured. The test costs 25 s in a debug build (100 columns), 54 s
on CI, where it took tier 1 to 136.5 s of its 120 s budget; the user
moved it to tier 3 on 2026-11-27 (`mise run test:heavy`, run for every
pull request that changes the engines).

Two direct checks agree:

- **On reanalysis profiles.** On the 100 RFMIP profiles (ERA-Interim,
  2014, weighted to the global mean; Pincus et al. 2016), RRTMGP's
  reference fluxes for RFMIP were quoted by study 32 at 263.53 W/m²
  with all the gases; the RTE-RRTMGP-181204 `rlu` file read since gives
  263.2301 W/m² for present day and 263.6449 with pre-industrial
  halocarbons (see "The radiation on RFMIP's field"), and LBLRTM gives
  263.20 (Pincus et al. 2019, Table 1). Where study 32's 263.53 came
  from was not traced. The column's radiation code on
  the same profiles with water vapour and CO₂ only (397.5 ppm) gives
  274.95 to 275.85 W/m² (air or skin temperature at the ground), 11.4 to
  12.3 W/m² more: the gases and the surface of the table above. The
  climate's column at their mean surface temperature (288.52 K) and CO₂,
  under the 214.51 K skin, gives 273.99 W/m² (273.91 before the split;
  274.53 under a 216.65 K skin), 1.0 to 1.9 W/m² under the mean of the
  profiles: its wet profile carries the global mean of the outgoing
  radiation, slightly dark.
- **One mean profile is not the mean.** The profiles' mean temperature
  and mean vapour, radiated once, give 269.77 W/m², 6.1 W/m² under the
  mean of their outgoing radiation: the radiation is convex in the
  vapour, and dry subtropics send out far more than moist tropics. The
  mean relative humidity (with respect to ice) of these profiles is
  about 0.56 at 390 and 250 hPa, where the column's is 0.30 and 0.18; a
  column moistened to the mean humidity would be too dark. The dry upper
  air of Manabe & Wetherald's profile is what lets one column carry the
  mean. Kiehl & Trenberth (1997) met the same effect the other way: the
  U.S. Standard Atmosphere, with all the gases, gave them 262 W/m²
  against ERBE's 265, and they dried its troposphere by 12 %.

What moves the column (clear sky, then cloudy, W/m²), measured by
study 32 on Earth's column at 288 K before the phase step was split,
under a 214.4 K skin (the test's 214.51 K moves each by about
0.03 W/m² at most):

| Change | Clear | Cloudy |
| --- | --- | --- |
| Humidity referred to liquid water below 0 °C (`climlab`'s convention) | −2.93 | −2.56 |
| Humidity on legacy's constant-L curve (2.4e6 J/kg) | −4.60 | −4.14 |
| Manabe & Wetherald plus konrad's upper peak, 75 % at the column's tropopause (Kluft et al. 2019, eq. 7) | −4.12 | −4.07 |
| The U.S. Standard Atmosphere's vapour (AFGL) on the column's temperatures | −7.13 | −7.33 |
| 6.5 K/km to the skin instead of the moist adiabat | −0.28 | −2.58 |
| Skin 216.65 K (U.S. Standard) instead of 214.4 K | +0.53 | +0.54 |
| Stratospheric vapour 4 ppmv instead of the cold trap's 9 | +0.51 | +0.51 |
| CO₂ 389 ppm instead of 280 | −1.75 | −1.35 |

- **The saturation curve is right.** IAPWS's ice curve is the vapour
  pressure over the ice that forms aloft. Legacy's constant-L curve
  overstates it 2.3 times at 220 K; legacy's column was darker for that
  unphysical reason, which happened to offset the missing gases.
- **The spectroscopy.** On the mid-latitude summer profile with 350 ppm,
  Chou et al. (2001, Table 14, line by line on HITRAN 1996, with ozone)
  send out 192.05 W/m² in the bands ozone does not touch, the column's
  code 183.40 (−8.7): most of it in 340-540 cm⁻¹ (−3.2) and outside
  540-1380 cm⁻¹, where their reference has no water continuum and MT_CKD
  has one. In the ozone band, 980-1100 cm⁻¹, the column sends out
  7.7 W/m² more, the ozone it lacks. The CO₂ change from 397.5 to
  284.3 ppm on the RFMIP profiles is 1.45 W/m² in the column and
  1.35 W/m² in RRTMGP's reference fluxes for RFMIP (+7 %, as in #643's
  +7.5 %).
- **The clouds' longwave effect** was 33.38 W/m² in the column at 288 K
  and 280 ppm (emissivity 0.957, top at 0.589 of the surface pressure;
  32.91 before the phase step was split, at the low side of its
  sawtooth; 32.48 at 285.82 K), against 25.7 (CERES, the same air
  without its clouds) or 28.0 (cloud-free scenes): +5.4 to +7.7 W/m².
  With ozone, methane and N₂O in the column (#704) it was 29.03 W/m² on
  the air of CERES's years (389 ppm, 1803 ppb, 324.2 ppb, 300 DU) and
  30.72 at 280 ppm without methane or N₂O; since #705's longwave refit
  (`CLOUD_EMISSIVITY` 0.848, *Cloud emissivity* above) it is 25.71 on
  the first; since #916's refit under the settled upper atmosphere
  (0.847) it is 25.726 on that air's settled column, and since #878's
  refit under the global-mean ozone shape (0.845) 25.726 again, 25.720
  since #955's shortwave.
  Splitting the clouds into ISCCP's four types
  (Rossow & Schiffer 1999, Table 4) does not help: placed at their top pressures
  they give 42.9 W/m², at their top temperatures 36.3 W/m². Why ISCCP's
  clouds in a mean column take out more than CERES measures was not
  found; candidates are the emissivity of thin cirrus averaged over a
  spread of optical depths, and the moister air above real clouds (Loeb
  et al. 2020).
- **Earth's balance.** At 389 ppm and 288 K the cloudy column sends out
  239.90 W/m² (240.46 before the split), against CERES's 240.1. Two
  errors of opposite sign cancel in it. The gases the column lacks make
  it send out about 7.6 W/m² too much under clouds (Schmidt et al.
  2010's "all others" removed). Its clouds take out 32.98 W/m² at
  389 ppm against CERES's 25.7, 7.3 W/m² too much. The two leave
  +0.3 W/m², 240.4 W/m² expected; the column sends out 0.5 W/m² less
  than that and 0.2 W/m² less than CERES, well inside CERES's 3.4 W/m².
  The reference Earth's 285.82 K at 280 ppm (in planet PR 2d-4)
  therefore does not come from the column: at a Bond albedo of 0.304 to
  0.306 (above; issue #680) Earth absorbs 3.7 to 4.9 W/m² less than at
  the observed 0.2915 to 0.293, about 1.9 to 2.5 K at the column's own
  cloudy-sky slope, 2.0 W/m²/K (1.98 from 284 to 290 K; Koll & Cronin
  2018's clear-sky 2.2 W/m²/K gives 1.7 to 2.2 K); the 20-level grid
  adds about 0.3 W/m² (0.15 K) under the clouds. Since #705 the cloud
  albedo is fitted with ozone over the climate's own ground: Earth's
  measured air, with its ozone, has a Bond albedo of 0.2913 at 288 K
  and its 280 ppm climate is 288.02 K (`earth_has_its_climate`), 288.18 K
  since the N₂ and O₂ pairs of #703; the reference Earth without O₂ has
  0.3070 (0.3071 since the pairs). Since #704 its ozone, methane and
  N₂O absorb in the infrared, and the clouds' infrared emissivity is
  fitted on CERES (#705): the measured air settles at 289.39 K, the
  reference Earth holds 6.910e-3 bar of CO₂ (Bond albedo 0.3064), and
  the cloudy column at 389 ppm and 288 K, with CERES's methane and N₂O,
  sends out 233.90 W/m², 6.2 under CERES's 240.1: the clear sky's
  shortfall of the CERES test, the clouds now taking CERES's 25.7.

**The column's stratosphere (study 40, 2026-11-27).** The user asked
whether the CERES test's 3.41 W/m² come from the column's stratosphere,
held at the skin temperature, and for a general law that heats it with
the ozone it holds. Scratch probes on the test's column (288 K,
280 ppm, 1803 ppb of methane, 324.2 ppb of N₂O, 300 DU, clear; nothing
of them is in the code) measured it; Wiki study
[40](https://github.com/cyboooooorg/map-generator/wiki/40-column-stratosphere)
holds the details.

The column's moist adiabat meets the 214.51 K skin at 0.256 bar and
holds it above, with the cold trap's 9.3 ppmv of water. Against the
U.S. Standard Atmosphere (AFGL `afglus.dat`, Anderson et al. 1986), the
mean of RFMIP's 100 profiles (each pressure's temperature, weighted;
Pincus et al. 2016) and a radiative–convective equilibrium (RCE, below)
on the same column, K:

| Pressure (bar) | Column | U.S. Standard | RFMIP mean | RCE |
| --- | --- | --- | --- | --- |
| 0.510 | 253.0 | 252.9 | 259.6 | 253.0 |
| 0.287 | 217.8 | 226.7 | 231.8 | 217.8 |
| 0.203 | 214.5 | 216.7 | 219.5 | 207.7 |
| 0.102 | 214.5 | 216.7 | 205.6 | 202.5 |
| 0.051 | 214.5 | 217.2 | 211.2 | 204.0 |
| 0.029 | 214.5 | 220.8 | 217.4 | 207.8 |
| 0.010 | 214.5 | 227.9 | 228.3 | 220.0 |
| 0.0029 | 214.5 | 250.4 | 248.1 | 251.8 |
| 0.0010 | 214.5 | 270.6 | 262.0 | 271.3 |

The RCE is the column's own radiation solved to equilibrium above its
adiabat: every level's net infrared (up and down fluxes from the same
k-table, random overlap and layers as `radiate`, which it reproduces
within 0.012 W/m² on the column's own profile) plus the light Earth's
300 DU take above it (Serdyuchenko et al.'s 223 K cross-sections on
the Sun of the table of spectra, 340.25 W/m² at the diffusivity's slant,
a ground reflecting 0.29 of it back up through the ozone: 12.94 W/m²
in all), the temperature the larger of the adiabat's and the
radiative one (a convective adjustment, Manabe & Wetherald 1967),
iterated with a diagonal Newton step until no radiative level gains
more than 0.002 W/m². It warms the upper stratosphere as the
observations do (271 K at 1 hPa) and cools the lower one to 202 to
208 K, 9 to 14 K under the U.S. Standard at 0.03 to 0.2 bar and
near RFMIP's mean at 0.1 bar. What each stratosphere does to the
test's column, W/m² (outgoing; then, at fixed temperatures, what
ozone, N₂O and methane take and what doubling CO₂ takes):

| Column | Outgoing | O₃ | N₂O | CH₄ | 2×CO₂ |
| --- | --- | --- | --- | --- | --- |
| As it is (skin) | 261.24 | 8.37 | 2.18 | 1.98 | 3.46 |
| Stratosphere at the U.S. Standard (never under the skin) | 265.22 | 7.58 | 2.10 | 1.90 | 2.78 |
| Stratosphere at RFMIP's mean (never under the skin) | 264.59 | 7.71 | 2.11 | 1.91 | 2.85 |
| Stratosphere at RFMIP's mean | 263.56 | 7.77 | 2.14 | 1.93 | 2.83 |
| U.S. Standard over the whole air (the column's water) | 266.99 | 7.59 | 2.08 | 1.88 | 2.75 |
| RCE | 260.66 | 8.00 | 2.23 | 1.98 | 3.03 |
| RCE, stratospheric water 5 ppmv | 262.36 | 7.87 | 2.21 | | |
| RCE over a 6.5 K/km troposphere | 262.59 | 7.96 | 2.16 | | |
| RCE over 6.5 K/km, water 5 ppmv | 264.32 | 7.83 | 2.14 | | |

The test's window is 264.64 to 273.08 W/m²; N₂O's sources give at
most 1.88, ozone's RFMIP temperatures 7.46. Findings:

- **The stratosphere's heat is not the gap.** An ozone-heated
  stratosphere in radiative equilibrium sends out 0.58 W/m² less than
  the skin's, not more: its warm top (above 10 hPa) is thin, and its
  cold lower layers, where CO₂'s and ozone's bands emit, are colder than
  the skin. Only the observed stratospheres (U.S. Standard, RFMIP's
  mean, both warmer than the RCE at 0.03 to 0.1 bar) close 2.3 to
  4.0 W/m², which no law of the column reproduces.
- **Three parts of the single column add up.** The moist adiabat from
  288 K runs 7 to 9 K under the U.S. Standard at 0.2 to 0.3 bar (+1.2
  to +1.9 W/m² at 6.5 K/km, Manabe & Wetherald's critical lapse rate);
  the cold trap at the skin leaves 9.3 ppmv of water in the
  stratosphere, about twice Manabe & Wetherald's floor of 3e-6 g/g
  (4.8 ppmv; +0.5 to +1.7 W/m² at 5 ppmv); and the stratosphere's
  temperature (−0.6 to +4.0 W/m²). Together, in the RCE, 264.32 W/m²,
  0.32 under the window.
- **N₂O's excess is not the stratosphere's.** It takes 2.08 to
  2.23 W/m² in every profile, against 1.5 to 1.88.
- **Without ozone the RCE's stratosphere is far under the skin.** With
  no light absorbed above the troposphere, CO₂'s cooling takes Earth's
  stratosphere down to 97 to 174 K (0.13 to 0.001 bar), an M dwarf's
  Earth (71 DU, 0.30 W/m² absorbed) to 130 to 184 K, and Titan's (no
  haze heating) to 47 to 65 K. A general law needs the light every
  absorber takes at each level (CO₂'s, water's and methane's near
  infrared, the haze), which the shortwave column does not resolve
  above 1 % of the surface pressure. Robinson & Catling 2014 (Table 1)
  heat Earth's stratosphere with 7 W/m² and Titan's with 1.49, and
  Titan's upper troposphere is radiative because its haze absorbs there
  ("significant shortwave absorption in its upper hazy troposphere
  causes stability against convection"): the same RCE would serve
  issue #750, with that heating.
- **The cost.** The probe's RCE takes 19 to 31 iterations of an
  all-pairs flux sum, about 3 s per column in a release build, where
  `radiate` takes 3.5 ms; a production version would cost at least one
  up-and-down flux sum per iteration.

The analytic alternatives (Guillot 2010, eq. 49; Robinson & Catling
2012, eqs. 15 to 18) heat a grey stratosphere through
`k = τ_sw / τ_IR`, a ratio fitted per world (Robinson & Catling 2014,
Table 1: 90 for Earth's stratosphere, 180 for Titan's), not derived
from the gases. No change was made. The user decided on 2026-11-27: no
stratosphere change in study 36's second pull request; the CERES test
is removed, the single column's gap (261.235 against 264.642 W/m²,
3.41 under) recorded above and held by #757's acceptance criteria; the
column's radiation is held on RFMIP's field (above); and the single
column's upper atmosphere (its stratosphere, the lapse rate aloft, the
cold trap's water, and Titan's radiative upper troposphere, #750) goes
to track T11, issue #757.

**Sources the audit could not read.** Kasting 1991 (Appendix B),
Pierrehumbert 2010 (equation 2.33), the CRC polarizabilities and Sobolev
1975 are behind paywalls or out of print. For each but the CRC, the
audit found an indirect confirmation, named above (Kopparapu et al. 2013
for the first; a search result of arXiv:2210.05963 for the second;
Zuluaga et al. 2022 for the last), and the article says so where it
uses them. Manabe & Wetherald 1967, once in this list, was read in
study 33. The page no longer relies on the CRC polarizabilities. Bucholtz
1995's tables, missing from the audit, were read later on the
publisher's page (Tables 1 to 5).

**Calibration of Earth's moist plateau** (#806). `EARTH_MOIST_PLATEAU`,
289.71807399231443 W/m² (re-measured on the condensation onsets found
exactly of #999, Wiki study 79: 289.7163297224525 before; on the
CIPM-2007 air of #1229, Wiki study 77: 289.7107029271402 on legacy's
0.78/0.21 bar without argon, itself re-measured on #955's shortwave
table, 0.6 µm and 9 g-points, 3.1e-12 above the 289.7107029262431
before), is the column's own moist plateau on Earth's dry air, without
ozone, solved by `balance::moist_plateau` from the Simpson–Nakajima
limit and written down to the last bit, so that no process pays the 0.2
s of its solve (10 of the draws of seeds 1 to 40 each gained 0.22 s).
Searched and not found: a published plateau for this column (Earth's N₂,
O₂, argon and CO₂ under saturated water, no ozone); Goldblatt et al.
2013's 282 W/m² is for pure water, and the tier-1 test
`the_moist_plateau_is_goldblatts` holds the constant within its
tolerance of it. The value is the model's: a change of the column, its
gases or the plateau's inputs moves it, and tier 1
(`the_earth_plateau_is_the_solved_plateau`) solves it again and fails
until it is re-measured. Solved on system engine 8 (#828), re-measured
on system engine 65 (#1229) and 68 (#999).

## Sources

1. Anderson, G. P., Clough, S. A., Kneizys, F. X., Chetwynd, J. H.,
   Shettle, E. P. 1986, *AFGL Atmospheric Constituent Profiles (0-120
   km)*, Tech. Rep. AFGL-TR-86-0110, Air Force Geophys. Lab. (as cited by
   Collins et al. 2006; the mid-latitude summer profile read in
   libRadtran's `afglms.dat`, SHA-256
   `875ada621ca86fb24ed49bbca44e540e9bfe81e2a2af7760a8ce7de991652b14`).
2. Baranov, Y. I. 2018, *J. Mol. Spectrosc.* 345, 11,
   doi:10.1016/j.jms.2017.11.005.
3. Baranov, Y. I., Lafferty, W. J., Fraser, G. T. 2004, *J. Mol. Spectrosc.*
   228, 432, doi:10.1016/j.jms.2004.04.010.
4. Bates, D. R. 1984, *Planet. Space Sci.* 32, 785,
   doi:10.1016/0032-0633(84)90102-8 (not opened; its fits are read in He
   et al. 2021, Table 1).
5. Bell, I. H., Wronski, J., Quoilin, S., Lemort, V. 2014, *Ind. Eng.
   Chem. Res.* 53, 2498, doi:10.1021/ie4033999 (CoolProp; its fluid files
   `dev/fluids/CarbonDioxide.json` and `Methane.json` at v6.6.0 hold the
   vapour-pressure ancillaries).
6. Bodhaine, B. A., Wood, N. B., Dutton, E. G., Slusser, J. R. 1999, *J.
   Atmos. Oceanic Technol.* 16, 1854,
   doi:10.1175/1520-0426(1999)016<1854:ORODC>2.0.CO;2 (read in the copy at
   <https://web.gps.caltech.edu/~vijay/Papers/Rayleigh_Scattering/>).
7. Bogaard, M. P., Buckingham, A. D., Pierens, R. K., White, A. H. 1978,
   *J. Chem. Soc., Faraday Trans. 1* 74, 3008, doi:10.1039/F19787403008
   (abstract only; the paper is closed access).
8. Boukrouche, R., Lichtenberg, T., Pierrehumbert, R. T. 2021, *ApJ* 919,
   130, doi:10.3847/1538-4357/ac1345, arXiv:2107.14150.
9. Bucholtz, A. 1995, *Appl. Opt.* 34, 2765, doi:10.1364/AO.34.002765
   (Tables 1 to 5 read on the publisher's page,
   <https://opg.optica.org/ao/abstract.cfm?uri=ao-34-15-2765>).
10. Burch, D. E., Singleton, E. B., France, W. L., Williams, D. 1962,
    *Appl. Opt.* 1, 359, doi:10.1364/AO.1.000359 (as Reichle 1969
    tabulates its argon broadening of the 4.3 µm band).
11. CERES Science Team 2018, *CERES_EBAF_Ed4.0 Data Quality Summary*
    (1/17/2018), NASA Langley Research Center, Table 6-1 and §4.4,
    <https://ceres.larc.nasa.gov/documents/DQ_summaries/CERES_EBAF_Ed4.0_DQS.pdf>.
12. Chance, K. 2012, *EPS 238 class notes 7*, Harvard-Smithsonian Center
    for Astrophysics, §9 and its table after Kattawar, G. W. et al. 1981,
    *ApJ* 243, 1049,
    <https://lweb.cfa.harvard.edu/~kchance/EPS238-2012/class_notes/07-EPS-238-2012.pdf>.
13. Chase, M. W. 1998, *NIST-JANAF Thermochemical Tables*, 4th ed., *J.
    Phys. Chem. Ref. Data* Monograph 9, through the NIST WebBook
    (<https://webbook.nist.gov>).
14. Chong, D. P. 2018, *Can. J. Chem.* 96, 934, doi:10.1139/cjc-2018-0171
    (read in the submitted manuscript, Tables 4 and 5, from the University
    of Toronto repository).
15. Chou, M.-D., Suarez, M. J., Liang, X.-Z., Yan, M. M.-H. 2001, *A
    Thermal Infrared Radiation Parameterization for Atmospheric Studies*,
    NASA/TM-2001-104606, Vol. 19, NTRS 20010072848 (Table 14 read).
16. CIAAW, *Abridged standard atomic weights* 2024 (after the IUPAC Atomic
    Weights 2021), <https://ciaaw.org/abridged-atomic-weights.htm>, read
    2026-11-23 (argon, 39.95 g/mol).
17. Claveau, C., Valentin, A. 2009, *Mol. Phys.* 107, 1417,
    doi:10.1080/00268970902911404 (Tables 1 and 3 read in the HAL copy
    hal-00513288).
18. `climlab`, `climlab/utils/thermo.py` (`clausius_clapeyron`) and
    `climlab/radiation/water_vapor.py` (`ManabeWaterVapor`),
    <https://github.com/climlab/climlab>, commit `fcbde377`.
19. CODATA 2018: Tiesinga, E., Mohr, P. J., Newell, D. B., Taylor, B. N.
    2021, *Rev. Mod. Phys.* 93, 025010, doi:10.1103/RevModPhys.93.025010
    (Boltzmann and Loschmidt constants, exact; values read on
    <https://physics.nist.gov/cuu/Constants/>).
20. Coddington, O. M. et al. 2021, *Geophys. Res. Lett.* 48, e2020GL091709,
    doi:10.1029/2020GL091709 (TSIS-1 HSRS, through LISIRD
    `tsis1_hsrs_1nm.csv`; version 2's `tsis1_hsrs_binned_fs.csv` since
    #877).
21. Collins, W. D. et al. 2006, "Radiative forcing by well-mixed
    greenhouse gases: estimates from climate models in the IPCC AR4",
    *J. Geophys. Res.* 111, D14317, doi:10.1029/2005JD006713.
22. Courtin, R., Gautier, D., McKay, C. P. 1995, *Icarus* 114, 144 (cited
    for the position of Titan's collision-induced bands; not retrieved for
    this article).
23. Creecy, E. et al. 2021, *Geophys. Res. Lett.*,
    doi:10.1029/2021GL095356.
24. Cronin, T. W. 2014, *J. Atmos. Sci.* 71, 2994,
    doi:10.1175/JAS-D-13-0392.1 (read: the abstract, § 1, § 2, Table 1
    and § 5, for study 46 and #851).
25. Cuthbertson, C., Cuthbertson, M. 1910, *Proc. R. Soc. Lond. A* 83, 171,
    doi:10.1098/rspa.1910.0003 (read in the Internet Archive scan
    `philtrans04293273`).
26. Cuthbertson, C., Cuthbertson, M. 1914, *Phil. Trans. R. Soc. Lond. A*
    213, 1, doi:10.1098/rsta.1914.0001 (read in the Internet Archive scan
    `philtrans08506476`).
27. Dai, L. et al. 2022, *J. Geophys. Res. Planets* 127, e2021JE007060,
    arXiv:2207.10238.
28. Elsasser, W. M. 1942, *Heat Transfer by Infrared Radiation in the
    Atmosphere*, Harvard Meteorological Studies 6 (no DOI).
29. Falk, U., Schröder, M. et al. 2022, *Climate Assessment Report*, ESA
    Water Vapour CCI, D5.1 v3.1 (the clear-sky bias from ERA5, as
    summarised by Trent et al. 2024, §5; not opened).
30. Forsythe, J. M., Vonder Haar, T. H., Cronk, H. Q. 2014, NOAA ESRL Global
    Monitoring Annual Conference slides on NVAP-M (global mean
    precipitable water 25.3 mm, heritage NVAP 24.5 mm).
31. Fouquart, Y., Bonnel, B., Ramaswamy, V. 1991, *J. Geophys. Res.* 96,
    8955, doi:10.1029/90JD00290 (ICRCCM shortwave, Tables 1, 3 and 4).
32. Fulchignoni, M. et al. 2005, *Nature* 438, 785 (no DOI checked).
33. Gettelman, A. et al. 2006, *J. Climate* 19, 6104,
    doi:10.1175/JCLI3956.1 (read in the copy at `opensky.ucar.edu`).
34. Goldblatt, C. 2015, *Astrobiology* 15, 362, doi:10.1089/ast.2014.1268,
    arXiv:1503.04835.
35. Goldblatt, C., Robinson, T. D., Zahnle, K. J., Crisp, D. 2013, *Nature
    Geosci.* 6, 661, doi:10.1038/ngeo1892 (the accepted manuscript in
    the University of Victoria's repository, read).
36. Gordon, I. E. et al. 2022, *J. Quant. Spectrosc. Radiat. Transf.* 277,
    107949, doi:10.1016/j.jqsrt.2021.107949 (HITRAN2020), and Gordon, I. E.
    et al. 2026, *J. Quant. Spectrosc. Radiat. Transf.* 353, 109807,
    doi:10.1016/j.jqsrt.2026.109807 (HITRAN2024, the release the app
    reads).
37. Gruszka, M., Borysow, A. 1997, *Icarus* 129, 172,
    doi:10.1006/icar.1997.5773.
38. Hamano, K., Kawahara, H., Abe, Y., Onishi, M., Hashimoto, G. L. 2015,
    *ApJ* 806, 216, doi:10.1088/0004-637X/806/2/216, arXiv:1505.03552.
39. Haus, R. et al. 2016, *Icarus* 272, 178,
    doi:10.1016/j.icarus.2016.02.048.
40. He, Q. et al. 2021, *Atmos. Chem. Phys.* 21, 14927,
    doi:10.5194/acp-21-14927-2021.
41. Held, I. M., Soden, B. J. 2006, *J. Climate* 19, 5686,
    doi:10.1175/JCLI3990.1 (read in the copy at
    <https://www.image.ucar.edu/idag/Papers/Held_hydro.pdf>: eq. 1, §2,
    Fig. 2a).
42. Heng, K., Mendonça, J. M., Lee, J.-M. 2014, arXiv:1405.0026 (the table
    of two-stream closures).
43. HITRAN line-by-line service, <https://hitran.org/lbl/>, the water lines
    of 1190-1420 cm⁻¹ (main isotopologue), their air widths, read
    2026-11-25.
44. HITRAN collision-induced absorption, 2024 files:
    `CO2-CO2_2024.cia`, `O2-O2_2024.cia` and `O2-N2_2024.cia` (#955),
    <https://hitran.org/cia/>, documented by Terragni,
    Gordon et al., "Collision Induced Absorption in HITRAN2024: Enhanced and
    Improved Data for Atmospheric and Astrophysical Applications", through
    <https://hitran.org/data/CIA/CIA_Readme_2024.pdf>.
45. Hogan, R. J., Matricardi, M. 2020, *Geosci. Model Dev.* 13, 6501,
    doi:10.5194/gmd-13-6501-2020.
46. Hohm, U. 1994, *Chem. Phys.* 179, 533,
    doi:10.1016/0301-0104(94)87028-4 (closed access; not opened).
47. IAPWS R6-95 (2016 revision), *Release on the IAPWS Formulation 1995
    for the Thermodynamic Properties of Ordinary Water Substance*,
    <https://iapws.org/documents/release/IAPWS-95.download>.
48. IAPWS R9-97, *Release on the Refractive Index of Ordinary Water
    Substance as a Function of Wavelength, Temperature and Pressure*, 1997,
    <https://iapws.org/technical-guidance/release/Rindex>.
49. IAU 2015 Resolution B3; Prša, A. et al. 2016, *Astron. J.* 152, 41,
    doi:10.3847/0004-6256/152/2/41, arXiv:1605.09788.
50. Kasting, J. F. 1991, *Icarus* 94, 1, doi:10.1016/0019-1035(91)90137-I.
51. Kato, S. et al. 2018, *J. Climate* 31, 4501,
    doi:10.1175/JCLI-D-17-0523.1.
52. Kiehl, J. T., Trenberth, K. E. 1997, *Bull. Am. Meteorol. Soc.* 78,
    197, doi:10.1175/1520-0477(1997)078<0197:EAGMEB>2.0.CO;2 (read on
    2026-11-23 in an archived course copy, web.archive.org snapshot
    20260623155323 of `www.geo.utexas.edu/courses/387H/PAPERS/kiehl.pdf`).
53. Kim, D., Ramanathan, V. 2008, *J. Geophys. Res.* 113, D02203,
    doi:10.1029/2007JD008434 (read on 2026-11-23 in the copy at
    `ramanathan.ucsd.edu/wp-content/uploads/sites/460/2017/10/pr157.pdf`).
54. King, M. D. et al. 2013, *IEEE Trans. Geosci. Remote Sens.* 51, 3826,
    doi:10.1109/TGRS.2012.2227333.
55. Kluft, L., Dacie, S., Buehler, S. A., Schmidt, H., Stevens, B. 2019,
    *J. Climate* 32, 8111, doi:10.1175/JCLI-D-18-0774.1 (read in the
    MPG.PuRe copy, item 3012704).
56. Kokhanovsky, A. A., Mayer, B., Rozanov, V. V. 2005, *Atmos. Res.* 73, 37,
    doi:10.1016/j.atmosres.2004.07.004.
57. Koll, D. D. B., Cronin, T. W. 2018, *Proc. Natl. Acad. Sci.* 115,
    10293, doi:10.1073/pnas.1809868115 (read on PMC, PMC6187190).
58. Koll, D. D. B., Jeevanjee, N., Lutsko, N. J. 2023, *J. Atmos. Sci.* 80,
    1923, doi:10.1175/JAS-D-22-0178.1.
59. Kopparapu, R. K. et al. 2013, *ApJ* 765, 131,
    doi:10.1088/0004-637X/765/2/131, arXiv:1301.6674.
60. Lacis, A. A., Oinas, V. 1991, *J. Geophys. Res.* 96, 9027,
    doi:10.1029/90JD01945.
61. Leconte, J. et al. 2013, "Increased insolation threshold for runaway
    greenhouse processes on Earth-like planets", *Nature* 504, 268,
    doi:10.1038/nature12827, arXiv:1312.3337.
62. Li, L. et al. 2011, *Geophys. Res. Lett.* 38, L23201,
    doi:10.1029/2011GL050053.
63. Loeb, N. G. et al. 2018, *J. Climate* 31, 895,
    doi:10.1175/JCLI-D-17-0208.1.
64. Loeb, N. G. et al. 2020, *J. Climate* 33, 61,
    doi:10.1175/JCLI-D-19-0381.1 (read in NTRS 20205002167; Table 3).
65. Manabe, S., Wetherald, R. T. 1967, *J. Atmos. Sci.* 24, 241,
    doi:10.1175/1520-0469(1967)024<0241:TEOTAW>2.0.CO;2 (read in the scan
    GFDL hosts, `sm6701.pdf`, by optical character recognition: eqs. 2
    and 3, Fig. 3, with its sources Telegadas & London 1954, Murgatroyd
    1960, Mastenbrook 1963 and Houghton 1963, which were not opened; for
    the upper atmosphere's equilibrium, as Wiki study 46 read them,
    requirement 4, p. 242, the convective adjustment, and Table 1, the
    clouds black in the infrared; the study also read § 2's eq. 1,
    Fig. 6, Appendix 1, § 4f, Tables 4 and 9 and Figs. 21-22).
66. McCubbin, T. K., Mooney, T. R. 1968, *J. Quant. Spectrosc. Radiat.
    Transf.* 8, 1255 (as Reichle 1969 quotes it).
67. McKay, C. P., Pollack, J. B., Courtin, R. 1991, *Science* 253, 1118,
    doi:10.1126/science.11538492.
68. Meador, W. E., Weaver, W. R. 1980, *J. Atmos. Sci.* 37, 630,
    doi:10.1175/1520-0469(1980)037<0630:TSATRT>2.0.CO;2.
69. Mlawer, E. J. et al. 2012, *Phil. Trans. R. Soc. A* 370, 2520,
    doi:10.1098/rsta.2011.0295. Release MT_CKD_H2O 4.3:
    <https://github.com/AER-RC/MT_CKD_H2O/releases/tag/4.3>.
70. MOOSE, `modules/fluid_properties`, `CO2FluidProperties.C` and `.h`
    (Span & Wagner 1996's sublimation equation and triple point),
    `https://github.com/idaholab/moose`, commit `15eacf5e`.
71. Murphy, D. M., Koop, T. 2005, *Q. J. R. Meteorol. Soc.* 131, 1539,
    doi:10.1256/qj.04.94 (as Kluft et al. 2019 and Gettelman et al. 2006
    use it; the study's scratch runs took its eqs. 7 and 10, the
    saturation over ice and over liquid of the RFMIP relative humidity in
    study 33; eq. 5 for the latent heat).
72. Murphy, W. F. 1977, *J. Chem. Phys.* 67, 5877, doi:10.1063/1.434794
    (abstract, through Crossref).
73. Myhre, G., Highwood, E. J., Shine, K. P., Stordal, F. 1998, *Geophys.
    Res. Lett.* 25, 2715, doi:10.1029/98GL01908.
74. Nakajima, S., Hayashi, Y.-Y., Abe, Y. 1992, *J. Atmos. Sci.* 49, 2256,
    doi:10.1175/1520-0469(1992)049<2256:ASOTGE>2.0.CO;2.
75. NASA Goddard, *Earth Fact Sheet* (D. R. Williams),
    <https://nssdc.gsfc.nasa.gov/planetary/factsheet/earthfact.html>
    (mean surface pressure, 1.014 bar; dry-air composition, "Major:
    78.08% Nitrogen (N2), 20.95% Oxygen (O2)", "Argon (Ar) - 9340" ppm;
    read 2026-11-23).
76. Niemann, H. B. et al. 2010, *J. Geophys. Res. Planets* 115, E12006,
    doi:10.1029/2010JE003659.
77. NOAA Global Monitoring Laboratory, global annual mean CO₂ (X. Lan et
    al.), `co2_annmean_gl.txt`, <https://gml.noaa.gov/ccgg/trends/>, read
    2026-11-25 (378.98 ppm in 2005 to 399.65 ppm in 2015).
78. Peck, E. R., Fisher, D. J. 1964, *J. Opt. Soc. Am.* 54, 1362,
    doi:10.1364/JOSA.54.001362 (abstract).
79. Peck, E. R., Khanna, B. N. 1966, *J. Opt. Soc. Am.* 56, 1059,
    doi:10.1364/JOSA.56.001059 (abstract; pressure from the
    refractiveindex.info entry `main/N2/Peck-15C`).
80. Pierrehumbert, R. T. 2010, *Principles of Planetary Climate*,
    Cambridge University Press: §2.6 (phase change), §2.7 (the moist
    adiabat), §3.6 (the skin temperature).
81. Pincus, R., Forster, P. M., Stevens, B. 2016, *Geosci. Model Dev.* 9,
    3447, doi:10.5194/gmd-9-3447-2016 (the RFMIP profiles, read in
    `multiple_input4MIPs_radiation_RFMIP_UColorado-RFMIP-1-2_none.nc` of
    <https://github.com/earth-system-radiation/rrtmgp-data>, commit
    `dd983b15`, SHA-256
    `b8dc05d7cd2e0e6354b4a6198771ddf3bc09f18d72b49f20a41e2024e2fd51f4`,
    with the RRTMGP reference fluxes
    `rlu_Efx_RTE-RRTMGP-181204_rad-irf_r1i1p1f1_gn.nc`, SHA-256
    `254569d9bb0934fb510306c3e22e13ea826bd918727b477fc20600213923493c`).
82. Pincus, R., Mlawer, E. J., Delamere, J. S. 2019, *J. Adv. Model. Earth
    Syst.* 11, 3074, doi:10.1029/2019MS001621 (read on PMC, PMC6900118;
    Table 1).
83. Ranjan, S., Sasselov, D. D. 2017, *Astrobiology* 17, 169,
    doi:10.1089/ast.2016.1519, arXiv:1610.06223.
84. Reichle, H. G. 1969, *The Effect of Several Infrared Transparent
    Broadening Gases on the Absorption of Infrared Radiation in the 15 µm
    Band of Carbon Dioxide*, PhD thesis, University of Michigan, NASA
    contract NASr-54(03), NTRS 19690019487 (read).
85. Robinson, T. D., Catling, D. C. 2014, *Nature Geosci.* 7, 12,
    doi:10.1038/ngeo2020, arXiv:1312.6859 (Table 1 and its text read for
    study 40).
86. Romps, D. M., Seeley, J. T., Edman, J. P. 2022, *J. Climate* 35, 4027,
    doi:10.1175/JCLI-D-21-0275.1.
87. Rossow, W. B., Schiffer, R. A. 1999, *Bull. Am. Meteorol. Soc.* 80,
    2261, doi:10.1175/1520-0477(1999)080<2261:AIUCFI>2.0.CO;2.
88. Schmidt, G. A., Ruedy, R. A., Miller, R. L., Lacis, A. A. 2010, *J.
    Geophys. Res.* 115, D20106, doi:10.1029/2010JD014287 (read in the NASA
    GISS copy; Table 1).
89. Serdyuchenko, A., Gorshelev, V., Weber, M., Chehade, W., Burrows, J. P.
    2014, *Atmos. Meas. Tech.* 7, 625, doi:10.5194/amt-7-625-2014.
90. Setzmann, U., Wagner, W. 1991, *J. Phys. Chem. Ref. Data* 20, 1061,
    doi:10.1063/1.555898.
91. Sneep, M., Ubachs, W. 2005, *J. Quant. Spectrosc. Radiat. Transf.* 92,
    293, doi:10.1016/j.jqsrt.2004.07.025.
92. Sobolev, V. V. 1975, *Light Scattering in Planetary Atmospheres*,
    Pergamon (no DOI). Equation 1.87, as cited by Zuluaga, Sucerquia,
    Alvarado-Montes 2022, arXiv:2207.08636.
93. Sohn, B.-J., Bennartz, R. 2008, *J. Geophys. Res.* 113, D20107,
    doi:10.1029/2008JD010053 (the clear-sky bias of about 10 %, as
    Trent et al. 2024 quote it; not opened).
94. Span, R., Wagner, W. 1996, *J. Phys. Chem. Ref. Data* 25, 1509,
    doi:10.1063/1.555991.
95. Stephens, G. L. et al. 2015, *Rev. Geophys.* 53, 141,
    doi:10.1002/2014RG000449.
96. Stephenson, R. M., Malanowski, S. 1987, *Handbook of the Thermodynamics
    of Organic Compounds*, Springer, doi:10.1007/978-94-009-3173-2 (as
    listed by the NIST Chemistry WebBook's phase-change data).
97. Stubenrauch, C. J. et al. 2013, *Bull. Am. Meteorol. Soc.* 94, 1031,
    doi:10.1175/BAMS-D-12-00117.1.
98. Terragni, J. et al. 2025, *J. Quant. Spectrosc. Radiat. Transf.* 346,
    109595, doi:10.1016/j.jqsrt.2025.109595.
99. Thalman, R., Zarzana, K. J., Tolbert, M. A., Volkamer, R. 2014, *J. Quant.
    Spectrosc. Radiat. Transf.* 147, 171, doi:10.1016/j.jqsrt.2014.05.030
    (closed access; not opened).
100. thermopack, `fluids/CarbonDioxide.json` and `Methane.json`
    (`sublimation_curve`), `https://github.com/thermotools/thermopack`,
    commit `d68c794c`.
101. Tomasko, M. G. et al. 2008, *Planet. Space Sci.* 56, 669.
102. Toon, O. B., McKay, C. P., Ackerman, T. P., Santhanam, K. 1989, *J.
     Geophys. Res.* 94, 16287, doi:10.1029/JD094iD13p16287.
103. Trainer, M. G. et al. 2006, *Proc. Natl. Acad. Sci.* 103, 18035,
     doi:10.1073/pnas.0608561103.
104. Tran, H., Hartmann, J.-M., Rambinison, Turbet, M. 2024, *Icarus* 422,
     116265, doi:10.1016/j.icarus.2024.116265.
105. Trenberth, K. E., Smith, L. 2005, *J. Climate* 18, 864,
     doi:10.1175/JCLI-3299.1.
106. Trent, T. et al. 2024, *Atmos. Chem. Phys.* 24, 9667,
     doi:10.5194/acp-24-9667-2024 (the GEWEX water vapour assessment,
     read: §§4-5).
107. Wagner, W., Pruß, A. 1993, *J. Phys. Chem. Ref. Data* 22, 783,
     doi:10.1063/1.555926 (the saturation equations of IAPWS
     SR1-86(1992)); Wagner, W., Riethmann, T., Feistel, R., Harvey, A. H.
     2011, *J. Phys. Chem. Ref. Data* 40, 043103, doi:10.1063/1.3657937
     (sublimation pressure of ice Ih, IAPWS R14-08(2011)).
108. Wild, M. et al. 2019, *Clim. Dyn.*, doi:10.1007/s00382-018-4413-y
     (cited for Kato et al.'s clear-sky OLR).
109. Xu, K.-M., Randall, D. A. 1996, *J. Atmos. Sci.* 53, 3084,
     doi:10.1175/1520-0469(1996)053<3084:ASCPFU>2.0.CO;2.
110. Zeleznik, F. J. 1991, *J. Phys. Chem. Ref. Data* 20, 1157,
     doi:10.1063/1.555899.
111. Zuluaga, J. I. et al. 2022, arXiv:2207.08636 (for Sobolev's relation).
112. Höpfner, M., Milz, M., Buehler, S., Orphal, J., Stiller, G. 2012,
     "The natural greenhouse effect of atmospheric oxygen (O₂) and nitrogen
     (N₂)", *Geophys. Res. Lett.* 39, L10706, doi:10.1029/2012GL051409
     (author copy read, Table 1).
113. Charnay, B., Forget, F., Tobie, G., Sotin, C., Wordsworth, R. 2014,
     "Titan's past and future: 3D modeling of a pure nitrogen atmosphere
     and geological implications", *Icarus* 241, 269,
     doi:10.1016/j.icarus.2014.07.009 (arXiv:1407.1791, read: §2, §3,
     §4.2, §4.3, conclusions, Table 2; N₂ condensing at saturation).
114. Fray, N., Schmitt, B. 2009, *Planet. Space Sci.* 57, 2053,
     doi:10.1016/j.pss.2009.09.011 (N₂'s frost fit, through Lisse et al.
     2021, *Icarus* 356, 114072, arXiv:2009.02277, Table 2).
115. Span, R., Lemmon, E. W., Jacobsen, R. T., Wagner, W., Yokozeki, A.
     2000, "A reference equation of state for the thermodynamic
     properties of nitrogen for temperatures from 63.151 to 1000 K and
     pressures to 2200 MPa", *J. Phys. Chem. Ref. Data* 29, 1361,
     doi:10.1063/1.1349047 (N₂'s liquid vapour-pressure curve; read in
     the NIST reprint, <https://srd.nist.gov/JPCRD/jpcrd593.pdf>,
     pp. 1402-1405).
116. Aboudan, A. (producer), HASI team, CISAS 2006, Huygens HASI mission
     raw and calibrated data V1.1, data set
     `HP-SSA-HASI-2-3-4-MISSION-V1.1`, product
     `HASI_L4_ATMO_PROFILE_DESCEN.TAB`, NASA PDS Atmospheres Node,
     <https://pds-atmospheres.nmsu.edu/PDS/data/hphasi_0001/DATA/PROFILES/>
     (Titan's measured profile, through study 39,
     [Nitrogen phases](nitrogen-phases.md#titans-column-against-huygens)).
117. Rossini, F. D., Wagman, D. D., Evans, W. H., Levine, S., Jaffe, I.
     1952, *Selected Values of Chemical Thermodynamic Properties*, NBS
     Circular 500, Series II, Table 18-1, p. 561 (N₂'s enthalpy of
     fusion, 0.172 kcal/mole at 63.15 K; read in the NIST scan,
     <https://nvlpubs.nist.gov/nistpubs/Legacy/circ/nbscircular500.pdf>,
     PDF page 569).
118. Robinson, T. D., Catling, D. C. 2012, *ApJ* 757, 104,
     doi:10.1088/0004-637X/757/1/104, arXiv:1209.1833 (read: §§ 2.1 to
     2.6, eqs. 1 to 30, § 3.1, eqs. 30 to 32, and the Appendix; eq. 30
     re-derived for the free surface's grey test).
119. Guillot, T. 2010, *A&A* 520, A27,
     doi:10.1051/0004-6361/200913396, arXiv:1006.4702 (its global-mean
     profile, eq. 49, located; not used).
120. Manabe, S., Strickler, R. F. 1964, *J. Atmos. Sci.* 21, 361,
     doi:10.1175/1520-0469(1964)021<0361:TEOTAW>2.0.CO;2 (the first
     radiative–convective equilibrium with ozone; not read here: the
     publisher refused the download. § 2b, eqs. 4, 5a and 5b, as Wiki
     study 82 read it in full and study 83 quotes it).
121. Mlawer, E., Pernak, R. 2019, AER LBLRTM model output prepared for
     CMIP6 RFMIP rad-irf, Earth System Grid Federation,
     doi:10.22033/ESGF/CMIP6.2528, and Pincus, R. 2019,
     RTE-RRTMGP-Consortium RTE+RRTMGP (2018-12-04) model output prepared
     for CMIP6 RFMIP rad-irf, doi:10.22033/ESGF/CMIP6.10173: the
     clear-sky upward longwave `rlu_Efx_LBLRTM-12-8_rad-irf_r1i1p1f1_gn.nc`
     (v20190514) and `rlu_Efx_RTE-RRTMGP-181204_rad-irf_r1i1p1f1_gn.nc`
     (v20191007), read on 2026-11-27 from ESGF's ORNL node, their
     checksums ESGF's (`tools/rfmip-shortwave`,
     `crates/science/data/RFMIP.md`); CC BY-NC-SA 4.0, only the weighted
     means quoted.
122. Pincus, R. et al. 2020, "Benchmark calculations of radiative
     forcing by greenhouse gases", *J. Geophys. Res. Atmos.* 125,
     e2020JD033483, doi:10.1029/2020JD033483 (the text was not reached;
     its global-mean fluxes were read in
     `RobertPincus/rfmip-benchmark-paper-figures` at `76f2bff4`:
     `lw-lbl-models.nc`, SHA-256 `11101c39…e094b`, the top level's `rlu`
     of each code for "PD" and "PI HCs"; and `sw-lbl-models.nc`, SHA-256
     `874b378f…82354`, LBLRTM-12-8's `rsd` and `rsu` at each level for
     "PD", from which study 46 § 1 formed the heatings the shortwave's
     heating test quotes, `crates/science/data/RFMIP.md`).
123. Ramaswamy, V. et al. 2001, "Radiative forcing of climate change", in
     *Climate Change 2001: The Scientific Basis*, IPCC TAR WG1, chapter 6
     (Table 6.2, the halocarbons' linear expressions, as
     [longwave-absorbers.md](longwave-absorbers.md) reads it).
124. Gulev, S. K. et al. 2021, "Changing state of the climate system", in
     *Climate Change 2021: The Physical Science Basis*, IPCC AR6 WG1,
     chapter 2, doi:10.1017/9781009157896.004 (Table 2.2, p. 302: N₂O's
     global mean of 2011, 324.2 ppb by NOAA, the CERES test's; methane's,
     1803.1 ppb).
125. ECMWF `ecRad`, <https://github.com/ecmwf-ifs/ecrad>, files
     `radiation/radiation_two_stream.F90` (`calc_two_stream_gammas_sw`,
     `calc_reflectance_transmittance_sw`) and
     `radiation/radiation_adding_ica_sw.F90` (`adding_ica_sw`), branch
     `master` read 2026-11-30; `radiation/radiation_delta_eddington.h`
     (`delta_eddington_extensive`) and
     `radiation/radiation_aerosol_optics.F90` (the aerosols' scaling
     before mixing), read 2026-12-18.
126. Zdunkowski, W. et al. 1980, *Contrib. Atmos. Phys.* 53, 147–166, as
     `ecRad`'s `calc_two_stream_gammas_sw` cites it for the PIFM closure,
     $\gamma_1 = 2 - \omega(1.25 + 0.75 g)$, $\gamma_2 = 0.75\,\omega(1 - g)$,
     $\gamma_3 = 1/2 - \tfrac34 g\mu_0$ (not read; the shortwave's layers
     take these with the layer's $g$, the haze's scattering, since issue
     #750).
127. Wiki study 46, "The column's upper atmosphere, per-level sunlight
     and a radiative-convective equilibrium",
     <https://github.com/cyboooooorg/map-generator/wiki/46-column-upper-atmosphere>
     (§§ 2, 4, 5, 7, 9 and 10; its probe, `column_rce.rs`, was
     never committed).
128. Anderson, D. G. 1965, "Iterative procedures for nonlinear integral
     equations", *Journal of the ACM* 12(4), 547-560,
     doi:10.1145/321296.321305. The mixing the equilibrium's Λ-iteration
     takes (Anderson mixing): named by Wiki study 46 as the method's
     origin, not read; nothing is quoted from it.
129. Wiki study 49, "Converging the outer RCE loop" (issue #852 part
     2; §§ 1 and 3: the water's jump at the switch, the cycle it drives
     and options A and B measured; § 4: the slow settling and the excess
     read in σ; §§ 5 and 6: the hot Earth and the stop 2f; § 8: the pass
     cap and the oscillation stop; § 9: the tropopause that jumps),
     <https://github.com/cyboooooorg/map-generator/wiki/49-rce-loop-convergence>.
130. Wiki study 52, "Why the shortwave heated RFMIP's 1 hPa layer 10 %
     under LBLRTM" (issue #880; § 3: O₂'s Herzberg continuum; § 4: the
     field's top piece, measured),
     <https://github.com/cyboooooorg/map-generator/wiki/52-shortwave-stratopause-rfmip>.
131. Cheung, A. S.-C., Yoshino, K., Parkinson, W. H., Guberman, S. L.,
     Freeman, D. E. 1986, "Absorption cross section measurements of
     oxygen in the wavelength region 195-241 nm of the Herzberg
     continuum", *Planet. Space Sci.* 34, 1007,
     doi:10.1016/0032-0633(86)90011-5. Its data through the MPI-Mainz
     atlas (Keller-Rudek et al. 2013, *Earth Syst. Sci. Data* 5, 365,
     doi:10.5194/essd-5-365-2013), in study 52's probe only.
132. Wiki study 54, "Why Earth's lower stratosphere was 7 to 11 K cold"
     (issue #909; § 1: RFMIP's global mean at 0.1 and 0.01 bar; § 2:
     the 10 hPa budget against LBLRTM; § 3: ozone's shape, the diffuse
     light and the cloud screen settled again),
     <https://github.com/cyboooooorg/map-generator/wiki/54-lower-stratosphere-rfmip>.
133. Wiki study 55, "Earth's ozone in a global-mean shape" (issue #878;
     § 1: the shape from RFMIP's weighted sites; § 2: what the other
     airs take; § 3: what it moves),
     <https://github.com/cyboooooorg/map-generator/wiki/55-ozone-global-shape>.
134. Wiki study 56, "The upper column's heating over the sunlit
     hemisphere" (issue #954; § 1: the 24 beams' reference; §§ 2-3: the
     rules, Earth settled under each; § 4: the beams' shape on the
     diffuse light's total; § 5: what it moves),
     <https://github.com/cyboooooorg/map-generator/wiki/56-heating-zenith-quadrature>.
135. Abramowitz, M., Stegun, I. A. 1964, *Handbook of Mathematical
     Functions*, NBS Applied Mathematics Series 55, § 25.4.29 (the
     Gauss-Legendre rule; its four points computed in study 56 from
     `P₄`'s roots, the table not consulted).
136. Coddington, O., Lean, J. L., Pilewskie, P., Snow, M., Lindholm, D.
     2016, *Bull. Amer. Meteor. Soc.* 97, 1265,
     doi:10.1175/BAMS-D-14-00265.1 (NRL2, CKDMIP's Sun, read from
     `data/mean-ssi_nrl2.nc` of `rjhogan/ckdmip`, as Wiki study 57 cites
     it).
137. Hogan, R. J. 2026, *The CKDMIP database, erratum*, 2026-11-30, on
     the CKDMIP page, <https://confluence.ecmwf.int/display/CKDMIP>
     (`ckdmip_v2.pdf`; as Wiki study 57 cites it).
138. Karman, T. et al. 2019, "Update of the HITRAN collision-induced
     absorption section", *Icarus* 328, 160,
     doi:10.1016/j.icarus.2019.02.034 (the CIA files' format and
     definitions, as `crates/science/data/OPACITY.md` cites it).
139. NASA PDS Atmospheres Node, Huygens HASI mission data,
     `HP-SSA-HASI-2-3-4-MISSION-V1.1` (Titan's temperature profile; as
     Wiki study 57 § 7 reads it).
140. Wiki study 59, "The shortwave's two-stream closure" (issues #989
     and #727; the exact adding-doubling column, five closures against
     it under diffuse light and the hemisphere's beams, Earth settled
     under PIFM),
     <https://github.com/cyboooooorg/map-generator/wiki/59-shortwave-two-stream-closure>.
141. Picard, A., Davis, R. S., Gläser, M., Fujii, K. 2008, *Metrologia*
     45, 149, doi:10.1088/0026-1394/45/2/004 (Table 1 and p. 150, read
     in the NIST copy, the CIPM-2007 reference dry air).
142. Wiki study 79, "The outgoing radiation's sawtooth at CO₂'s
     condensation onset" (issue #999; the onset found on the step's own
     path),
     <https://github.com/cyboooooorg/map-generator/wiki/79-co2-onset-sawtooth>.
143. Wiki study 81, "The column's grid on condensing-CO₂ plateaus"
     (issue #1299; 13 cases against 160 levels, the cost and the choice
     of the grid),
     <https://github.com/cyboooooorg/map-generator/wiki/81-co2-plateau-grid-convergence>.
144. Wiki study 82, "A convective layer cut off from the ground, and a
     balance that returns its lower bound" (issue #850; the energy budget
     of #850's case per grid, the loop's flip, the grey body refused under
     an upper profile),
     <https://github.com/cyboooooorg/map-generator/wiki/82-rce-detached-convection>.
145. Dowell, M., Jarratt, P. 1971, "A modified regula falsi method for
     computing the root of an equation", *BIT* 11, 168-174,
     doi:10.1007/BF01934364 (the Illinois method, named as the origin
     of `balance::regula_falsi`'s and the free surface's search, whose
     variant halves the end kept from its second retention running; not
     read, nothing quoted from it).
146. Wiki study 83, "The RCE sets the surface temperature" (issues #757
     and #850; § 2: the convective scheme S1; § 9: its probe, the
     weighted isotonic fit and the secant on $T_s$; § 11: the user's
     decisions; § 12: the decisions of its PR 1 and the probe's
     measures),
     <https://github.com/cyboooooorg/map-generator/wiki/83-rce-sets-surface-temperature>.
147. Nicholls, H., Pierrehumbert, R. T., Lichtenberg, T., Soucasse, L.,
     Smeets, S. 2024, "Convective shutdown in the atmospheres of lava
     worlds", arXiv:2412.11987 (§ 2.3, the solver, as Wiki study 83
     reads it).
148. konrad, the radiative-convective equilibrium model of Kluft et al.
     2019 (source 55) and Dacie et al. 2019 (source 152),
     `konrad/convection.py`,
     `HardAdjustment.convective_profile` (`contop`, the highest level
     where the adiabat from the surface is warmer than the radiative
     temperature) and its energy closure, read at
     <https://github.com/atmtools/konrad> for Wiki study 83 § 17.
149. Mollière, P., van Boekel, R., Dullemond, C., Henning, Th.,
     Mordasini, C. 2015, *ApJ* 813, 47,
     doi:10.1088/0004-637X/813/1/47, arXiv:1509.07523 (read: § 4.3.1,
     pp. 11–12, and Appendix C, p. 29, the limit on layers turning
     convective per iteration).
150. Malik, M., Kitzmann, D., Mendonça, J. M., Grimm, S. L., Marleau,
     G.-D., Linder, E. F., Tsai, S.-M., Heng, K. 2019, *AJ* 157, 170,
     doi:10.3847/1538-3881/ab1084, arXiv:1903.06794 (read: § 2.2,
     eqs. 17 to 21, and Appendix D).
151. Akmaev, R. A. 1991, *Mon. Weather Rev.* 119, 2499,
     doi:10.1175/1520-0493(1991)119<2499:ADAFCA>2.0.CO;2 (not read;
     its algorithm read in climlab's
     `climlab/convection/akmaev_adjustment.py`).
152. Dacie, S., et al. 2019, *J. Climate* 32, 6769,
     doi:10.1175/JCLI-D-18-0778.1 (konrad's second paper; not reached).
153. Kasting, J. F. 1988, *Icarus* 74, 472, doi:10.1016/0019-1035(88)90116-9
     (App. A: the moist pseudo-adiabat over a saturated air; Wiki study 85).
154. von Paris, P. et al. 2013, *A&A* 549, A94,
     doi:10.1051/0004-6361/201219684 (§2.2 eq. 5: a surface keeps at most
     CO₂'s saturation; Wiki study 85).
155. Kasting group, CLIMA, public as `VirtualPlanetaryLaboratory/atmos` on
     GitHub (`CLIMA/CONVEC/convec.f`): code, not a reviewed text (Wiki
     study 85).
156. Mlawer, E. J., Taubman, S. J., Brown, P. D., Iacono, M. J., Clough,
     S. A. 1997, *J. Geophys. Res.* 102, 16663, doi:10.1029/97JD00237.
157. Iacono, M. J., Delamere, J. S., Mlawer, E. J., Shephard, M. W.,
     Clough, S. A., Collins, W. D. 2008, *J. Geophys. Res.* 113, D13103,
     doi:10.1029/2008JD009944. Code: RRTMG_LW,
     <https://github.com/AER-RC/RRTMG_LW>, `src/rrtmg_lw_rtrnmc.f90`
     (`rtrnmc`, read 2026-12-17; Wiki study 86).
158. RTE+RRTMGP (Pincus et al. 2019, source 82),
     <https://github.com/earth-system-radiation/rte-rrtmgp>,
     `rte/kernels/mo_rte_solver_kernels.F90` (`lw_solver_noscat_oneangle`,
     read 2026-12-17; Wiki study 86): code, not a reviewed text.
159. Lawrence, D. et al. 2018, *Technical Description of version 5.0 of
     the Community Land Model (CLM)*, NCAR, § 2.4.2, eq. (2.4.12)
     (read 2026-12-17 on
     <https://escomp.github.io/CTSM/release-clm5.0/tech_note/Radiative_Fluxes/CLM50_Tech_Note_Radiative_Fluxes.html>;
     Wiki study 86).
160. Stansberry, J. A., Pisano, D. J., Yelle, R. V. 1996, *Planet. Space
     Sci.* 44, 945 (abstract; as `nitrogen-phases.md` reads it).
161. Anderson, C. M., Samuelson, R. E. 2011, *Icarus* 212, 762,
     doi:10.1016/j.icarus.2010.12.020 (NASA NTRS copy; Fig. 11 digitized,
     Wiki study 87).
162. Barnes, J. W. et al. 2018, *Astron. J.* 156, 247,
     doi:10.3847/1538-3881/aae519.
163. Bézard, B., Vinatier, S., Achterberg, R. K. 2018, *Icarus* 302,
     437, doi:10.1016/j.icarus.2017.11.034 (HAL hal-01671603; it quotes
     Vinatier et al. 2015's haze extinction, not opened).
164. Bohren, C. F., Huffman, D. R. 1983, *Absorption and Scattering of
     Light by Small Particles*, Wiley, ch. 5.
165. Coustenis, A. et al. 2013, *Astrophys. J.* 779, 177,
     doi:10.1088/0004-637X/779/2/177 (NASA NTRS copy), Table 2.
166. Hirtzig, M. et al. 2013, *Icarus* 226, 470,
     doi:10.1016/j.icarus.2013.05.033 (HAL hal-00997595), Fig. 3.
167. Joseph, J. H., Wiscombe, W. J., Weinman, J. A. 1976, *J. Atmos.
     Sci.* 33, 2452 (as ecRad's `radiation_delta_eddington.h` writes it,
     read 2026-12-18).
168. Khare, B. N. et al. 1984, *Icarus* 60, 127,
     doi:10.1016/0019-1035(84)90142-8 (its optical constants read in
     optool's `tholins-Khare1984.lnk`).
169. Lisse, C. M. et al. 2021, *Icarus* 356, 114072,
     doi:10.1016/j.icarus.2020.114072 (arXiv:2009.02277), Table 2 (Fray &
     Schmitt 2009's fits `C2H6-1` and `C2H2-1`).
170. Lombardo, N. A. et al. 2019, *Astrophys. J. Lett.* 881, L33,
     doi:10.3847/2041-8213/ab3860 (arXiv:1908.01926).
171. McKay, C. P., Pollack, J. B., Courtin, R. 1989, *Icarus* 80, 23,
     doi:10.1016/0019-1035(89)90155-3.
172. NIST Chemistry WebBook, SRD 69, ethane (C74840) and acetylene
     (C74862), phase-change data (triple points; read 2026-12-18).
173. Tomasko, M. G. et al. 2008c, *Planet. Space Sci.* 56, 648 (abstract,
     HAL hal-03785599).
174. Tomasko, M. G., West, R. A. 2009, "Aerosols in Titan's atmosphere",
     in *Titan from Cassini-Huygens*, Springer, ch. 12,
     doi:10.1007/978-1-4020-9215-2_12 (Table 3 of Tomasko et al. 2008,
     source 101, reproduced; Figs. 12.19 to 12.21 digitized).
175. Vinatier, S. et al. 2015, *Icarus* 250, 95,
     doi:10.1016/j.icarus.2014.11.019 (not opened; its haze absorption at
     1090 cm⁻¹ and 200 km read in Bézard et al. 2018, source 163, § 3.2).
176. Hörst, S. M. 2017, "Titan's atmosphere and climate", *J. Geophys.
     Res. Planets* 122, 432, doi:10.1002/2016JE005240 (arXiv:1702.08611;
     a review, searched for ethane and acetylene beyond Titan, C8).
177. Arney, G. et al. 2016, "The pale orange dot: the spectrum and
     habitability of hazy Archean Earth", *Astrobiology* 16, 873,
     doi:10.1089/ast.2015.1422 (arXiv:1610.04515, read: § 3, pp. 26-27
     and § 3.1, pp. 27-28 of the preprint).
178. Wiki study 91, "Methane's moist adiabat" (issues #744 and #750;
     the literature on Titan's methane lapse rate, humidity and
     condensate, and the user's decisions of 2026-12-19),
     <https://github.com/cyboooooorg/map-generator/wiki/91-methane-moist-adiabat>.
179. Firanescu, G. et al. 2011, *Icarus* 212, 779 (read: abstract,
     introduction, Tables 4 and 5; Huygens's methane within 100 ± 6 % of
     its saturation over a CH₄–N₂ condensate up to about 20 km).
180. Tokano, T. et al. 2006, *Nature* 442, 432 (read: pp. 432-434,
     Figs. 1 and 2; Titan's condensate a liquid methane holding about
     20 % of N₂ below 16 km).
181. Thompson, W. R., Calado, J. C. G., Zollweg, J. A. 1990, a NASA
     conference report, NTRS 19900017458 (read: eq. 7 and Table II, the
     activity coefficients; Table III, the N₂–CH₄ condensate along a
     nominal Titan troposphere; Figs. 2 and 6).
182. Mitchell, J. L., Pierrehumbert, R. T., Frierson, D. M. W., Caballero,
     R. 2006, *Proc. Natl. Acad. Sci.* 103, 18421 (read: Results and
     Discussion, p. 18424: the methane moist adiabat, about 0.7 K/km).
183. Charnay, B. et al. 2012, *Nature Geosci.*, doi:10.1038/NGEO1374
     (read: introduction and the paragraph on the moist adiabat, about
     −0.6 K/km, citing Griffith, McKay & Ferri 2008, *ApJ* 687, L41).
184. Vallis, G. K. 2020, arXiv:2006.02364 (read: the section on Titan's
     hydrology; its dry and moist lapse rates are estimates, not model
     runs).
185. Li, C., Ingersoll, A. P., Oyafuso, F. 2018, *J. Atmos. Sci.* 75,
     1063 (arXiv:1801.05529, read: abstract and § 2; the moist adiabat
     of several condensables, not adopted).
186. NIST Chemistry WebBook, SRD 69, methane (C74828), phase-change data
     (read 2026-12-19): enthalpy of vaporisation 8.519 kJ/mol at
     99.54 K (Vogt, G. J., Pitzer, K. S. 1976) and 8.17 kJ/mol at 111.7 K
     (Majer, V., Svoboda, V. 1985); of sublimation 9.62 kJ/mol at 77 K
     (Stull, D. R. 1947); of fusion 0.9392 kJ/mol at 90.67 K (Vogt &
     Pitzer 1976).
187. Fortney, J. J. 2005, *MNRAS* 364, 649,
     doi:10.1111/j.1365-2966.2005.09587.x, arXiv:astro-ph/0509292 (read:
     § 2, Eq. 6).
188. Robinson, T. D. et al. 2014, *PNAS* 111, 9042,
     doi:10.1073/pnas.1403473111, arXiv:1406.3314 (read: Eqs. 3 and 8).
189. Smith, P. H. 1980, *J. Geophys. Res.* 85, 5943,
     doi:10.1029/JA085iA11p05943 (abstract, read).
190. Mukherjee, S., Batalha, N. E., Fortney, J. J., Marley, M. S. 2023,
     "PICASO 3.0: A One-dimensional Climate Model for Giant Planets and
     Brown Dwarfs", *Astrophys. J.* 942, 71,
     doi:10.3847/1538-4357/ac9f48 (read as arXiv:2208.07836v1: § 2.2.1).
191. Windsor, J. D., Robinson, T. D., Kopparapu, R. K., Trilling, D. E.,
     LLama, J., Young, A. 2023, "A Radiative-convective Model for
     Terrestrial Planets with Self-consistent Patchy Clouds", *Planet.
     Sci. J.* 4, 94, doi:10.3847/PSJ/acbf2d (read as
     arXiv:2210.10004v1: §§ 2.1 and 2.5).
192. Gronoff, G. et al. 2020, "Atmospheric escape processes and planetary
     atmospheric evolution", *Journal of Geophysical Research: Space
     Physics* 125, e2019JA027639,
     [doi:10.1029/2019JA027639](https://doi.org/10.1029/2019JA027639):
     the exobase (§§ 2.1.1.1 and 3.3.3).

## See also

- [What is the habitable zone?](habitable-zone.md): the edges that this
  page's plateau and maximum greenhouse produce.
- [What decides whether a world has an atmosphere?](atmospheres.md)
- [Which gases does the infrared column still
  miss?](longwave-absorbers.md): methane, N₂O, halocarbons and the
  collision-induced pairs the column lacks (study 36).
- [Planet atmospheres](planet-atmospheres.md): the legacy description of
  the same chain (climate column, absorbers, albedo, near-infrared
  absorption), kept until it is rewritten.
- The audit of every number and citation of this page, in the Wiki:
  [Study: radiative transfer audit](https://github.com/cyboooooorg/map-generator/wiki/19-radiative-transfer-audit).
- [`crates/science/data/OPACITY.md`](https://github.com/cyboooooorg/map-generator/blob/main/crates/science/data/OPACITY.md):
  provenance of `opacity.bin` and `shortwave.bin`.
