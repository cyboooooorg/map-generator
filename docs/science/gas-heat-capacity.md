# How much heat does a gas hold, and does it change with temperature?

Seen from: the climate column's adiabats, the energy balance's air, and
the map's lapse rate, all of which divide by the air's heat capacity.
The study behind this page is
[Wiki study 45](https://github.com/cyboooooorg/map-generator/wiki/45-gas-heat-capacity)
(issue #828). [In the app](#in-the-app) says what the code does with
it.

## Short answer

Warming a gas by one degree takes energy: its heat capacity. A gas
stores heat in the motion of its molecules, in their rotation and, once
it is warm enough, in their vibrations. The vibrations wake up with
temperature, so the heat capacity grows with it.

For nitrogen and oxygen, whose vibrations are stiff, the change is
small below 400 K: Earth's and Titan's air barely notice it. Carbon
dioxide bends easily, so its heat capacity moves a lot: at Mars's 200 K
it is 13 % under its room-temperature value, at Venus's 737 K 35 % over
it. Since a rising parcel of dry air cools by its gravity over its heat
capacity, $g / c_p$, Mars's dry air cools by about 5.1 K per km, not 4.4,
and Venus's by about 7.8 near the ground, not 10.5 (all derived below
from the tables).

The app takes each gas's heat capacity from the standard tables, at the
temperature where it is used.

## The science

### What a molecule stores

A gas of molecules that only move stores $\tfrac52 R$ per mole at
constant pressure: argon, a single atom, holds 20.786 J mol⁻¹ K⁻¹ at
every temperature the tables give (Chase 1998). A molecule also turns:
a linear one (N₂, O₂, CO₂) adds $R$, a nonlinear one (CH₄, NH₃, SO₂,
H₂O) $\tfrac32 R$, for $\tfrac72 R$ = 29.10 or $4R$ = 33.26 J mol⁻¹ K⁻¹.
Its rotations wake up within a few tens of kelvin of absolute zero
(within a few kelvin for N₂, O₂ and CO₂): Span et al. (2000) tabulate
N₂'s ideal-gas $c_p / R$ = 3.5003 from 25 to 75 K, the plateau
already.

Each vibration of frequency $\nu$ adds the Einstein term

$$
\frac{c_\text{vib}}{R} = \frac{x^2 e^x}{(e^x - 1)^2},
\qquad x = \frac{h c \nu}{k T}
$$

which is near 0 while $kT$ is well under the vibration's energy and
tends to 1 above it. CO₂'s bending, at 667 cm⁻¹ (twice, as it bends in
two planes), wakes up between 100 and 300 K; N₂'s single, stiff stretch
only shows above about 400 K in the tables below.

### The tables

The NIST-JANAF Thermochemical Tables (Chase 1998) give each gas's
ideal-gas heat capacity from 100 to 6000 K, computed from its
molecular constants: rows at 100, 200, 298.15 and 300 K, every 100 K
above, and at 250, 350 and 450 K for some gases (N₂, O₂, CH₄, Ar):

| Gas | 100 K | 200 K | 298.15 K | 500 K | 1000 K | 2000 K |
| --- | --- | --- | --- | --- | --- | --- |
| CO₂ | 29.208 | 32.359 | 37.129 | 44.627 | 54.308 | 60.350 |
| N₂ | 29.104 | 29.107 | 29.124 | 29.580 | 32.697 | 35.971 |
| O₂ | 29.106 | 29.126 | 29.376 | 31.091 | 34.870 | 37.741 |
| CH₄ | 33.258 | 33.473 | 35.639 | 46.342 | 71.795 | 94.399 |
| NH₃ | 33.284 | 33.757 | 35.652 | 42.048 | 56.491 | 72.833 |
| SO₂ | 33.526 | 36.372 | 39.878 | 46.576 | 54.484 | 58.229 |
| Ar | 20.786 | 20.786 | 20.786 | 20.786 | 20.786 | 20.786 |
| H₂O | 33.299 | 33.349 | 33.590 | 35.226 | 41.268 | 51.180 |

In J mol⁻¹ K⁻¹. The 100 K rows sit on the rotational plateau, within
0.003 (N₂), 0.11 (CO₂) and 0.27 (SO₂) of it (derived). The Einstein terms with
CO₂'s measured frequencies (1333, 2349 and twice 667 cm⁻¹, CCCBDB after
Herzberg 1945) reproduce its row to 0.05 % at 100, 200 and 298.15 K
(study 45, § 1, derived).

### The dry adiabat

Air that rises without condensing cools as it expands. Per mole, with
$R$ the gas constant and $c_p$ the molar heat capacity at the local
temperature:

$$
\frac{d \ln T}{d \ln p} = \frac{R}{c_p(T)}
$$

which, through the hydrostatic balance, is a lapse of $g / c_p$ per
metre with $c_p$ per kilogram. Lebonnois et al. (2010) integrate it so
for Venus, whose air's heat capacity runs "from 738 J/kg/K at 100 km
altitude to 1181 J/kg/K near the surface" (the Venus International
Reference Atmosphere, Seiff et al. 1985, through them).

**Check values.**

- **Mars.** Forget et al. (2013) take $c_p$ = 735.9 J kg⁻¹ K⁻¹ for
  CO₂ and a "theoretical dry atmospheric lapse rate equal to −5.05 K/km
  in our model". They do not say at which temperature; the table gives
  735.3 at 200 K, so their value is CO₂'s near 200 K, and 5.07 K/km
  with Mars's mean surface gravity, 3.73 m s⁻² (NASA Mars Fact Sheet;
  derived). Leovy (2001) quotes 4.3 K/km, but with a
  round $c_p$ of 860, close to the 298 K value: it does not test the
  temperature.
- **Titan.** Voyager 1's radio occultation gave a lapse "close to the
  dry adiabatic value (−1.31 K km⁻¹) below 3.5 km" (Charnay & Lebonnois
  2012). Pure N₂ at its 100 K value and Titan's 1.354 m s⁻² (its mass
  and radius, NASA Saturnian Satellite Fact Sheet) give 1.30 (derived).
- **Venus.** Pure CO₂ at 737 K gives 1142 J kg⁻¹ K⁻¹, 3 % under VIRA's
  1181, and with Venus's 8.87 m s⁻² (NASA Venus Fact Sheet) a
  near-surface $g / c_p$ of 7.8 K/km (derived). Venus's real air is not
  an ideal gas (Dutt & Limaye 2018), which the 3 % may hold.
- **Earth.** The model's dry air ([the CIPM-2007
  air](radiative-transfer.md#earths-reference-air): 78.0848 % N₂,
  20.9390 % O₂, 0.9332 % argon and 400 ppm CO₂ by volume, #1229) holds
  1004.35 J kg⁻¹ K⁻¹ at 288 K and 1004.70 at 298.15 K, a change of
  0.035 % (derived); study 44's script took about 1004. Legacy's air,
  without argon, held 1010.58 and 1010.93. On Lemmon et al. 2000's
  three-gas air (78.12 % N₂, 20.96 % O₂, 0.92 % argon, their Table 3),
  their ideal-gas capacity (eq. 18 and Table 12) gives 1004.925
  J kg⁻¹ K⁻¹ at 298.15 K and 1005.014 at 300 K; the model, mixing the
  JANAF rows the same way, gives 1004.878 and 1004.970, inside one unit
  of the tables' last digit and the abridged atomic weights
  (`earth_air_mixes_as_lemmon`).

## In the app

Every gas of the air takes its heat capacity at the temperature where
it is used (issue #828, system engine 8).

**The law.** Each gas's heat capacity is its JANAF column, every row
from 100 to 6000 K as printed, linear in temperature between rows (the
user's choice, against Shomate fits per range or a power law; study 45,
§ 2): `science::radiation::gases::heat_capacity::molar_heat_capacity`.
A temperature on a row gives the row. Water vapour follows its own
table, H-064, like the others (also the user's choice): the Shomate fit
it replaced was 1.2 % high at 200 K, where it was used outside its
range. Below 100 K the 100 K row is held (a NaN too), above 6000 K the
6000 K row. Argon keeps its constant 20.786 (`AR_HEAT_CAPACITY`), its
value on every row of Ar-001. A mixture's molar heat capacity is the
mean of its gases' at their partial pressures (their mole fractions),
nitrogen's when it holds no dry gas
(`PartialPressures::dry_molar_heat_capacity`); per kilogram, over its
molar mass (`PartialPressures::dry_heat_capacity`).

**Where it is read, at which temperature** (study 45, § 4, chosen by
the user on 2026-11-30):

- the column's dry adiabat: at each step's temperature;
- the column's condensing pseudo-adiabats (water, CO₂ and N₂ condensing
  out of the air): the condensable's and the rest of the air's, at each
  step's temperature. CO₂ condenses near 150 to 195 K, where its heat
  capacity is 13 to 17 % under the old constant (derived): cold CO₂
  worlds move most through this term;
- the energy balance's air (its heat capacity $c_p p / g$ and the
  diffusion's ratio to Earth's): at the global mean surface temperature
  its caller already holds (`Columns::of` and `diffusion`, given the
  `t` of `ClimateBody::annual` and `ClimateBody::zonal`). Earth's
  reference in the ratio stays at 298.15 K
  (`DIFFUSION_REFERENCE_TEMPERATURE`), so Earth's air at 288 K gets
  0.035 % under $D_E$;
- the map's surface lapse rate, when W3a builds it
  ([surface temperature](surface-temperature.md)): at the planet's
  global mean surface temperature, one lapse rate per planet.

**What it moves.** The climates of CO₂ airs far from 298 K: Venus's
column gets a flatter adiabat near the ground, so a cooler surface from
the same emission level (Venus is already too cold, issue #594); cold
CO₂ worlds through their pseudo-adiabat. Earth and Titan barely move.
Measured with engine 8 against engine 7 (tier-3 and tier-1 tests,
release): the model's Venus cools from 579.28 to 544.62 K; Earth's
measured air at 280 ppm warms from 289.200 to 289.206 K; Mars on its
imposed air from 214.11 to 214.15 K; the reference Titan from 92.39 to
92.42 K. On the tier-2 reference planets, the rocky and temperate surfaces keep
their values to 0.1 K, and the seven runaway and steam worlds, whose
airs hold 3 to 1200 bar of CO₂ over surfaces at 1850 to 3700 K (where
CO₂'s heat capacity is 60 to 63 J mol⁻¹ K⁻¹, against the 37.13 they
took before), cool by 120 to 675 K (engine 8, measured).

### Where it departs from the science

- **Between rows.** The tables have no row between 100 and 200 K.
  Linear interpolation there overstates CO₂'s heat capacity by up to
  1.8 % near 145 K (0.09 K/km on a cold CO₂ world), SO₂'s by 0.7 %,
  NH₃'s by 0.6 % (against the Einstein model above; study 45, § 2).
- **Below 100 K** the 100 K value is held: at most 0.8 % high (SO₂),
  0.01 % for N₂.
- **Ideal gases.** At Venus's surface VIRA's air holds 3 % more heat
  than pure CO₂ in the ideal-gas tables (derived from VIRA's 1181
  J kg⁻¹ K⁻¹ through Lebonnois et al. 2010; Venus's air is not ideal,
  Dutt & Limaye 2018).

## Sources

1. Chase, M. W. 1998, *NIST-JANAF Thermochemical Tables*, 4th ed.,
   J. Phys. Chem. Ref. Data Monograph 9. Tables C-095 (CO₂), N-023
   (N₂), O-029 (O₂), C-067 (CH₄), H-083 (NH₃), O-034 (SO₂), Ar-001
   (Ar) and H-064 (H₂O), the `Cp` column from 100 to 6000 K, read as
   text from the NIST site (<https://janaf.nist.gov/tables/>),
   2026-11-30.
2. NIST Computational Chemistry Comparison and Benchmark Database,
   experimental vibrational frequencies of CO₂ (after Herzberg 1945),
   SO₂, NH₃ and H₂O (<https://cccbdb.nist.gov/>), read 2026-11-30.
3. Span, R., Lemmon, E. W., Jacobsen, R. T., Wagner, W. & Yokozeki, A.
   2000, "A reference equation of state for the thermodynamic
   properties of nitrogen", *J. Phys. Chem. Ref. Data* 29, 1361: the
   ideal-gas table, p. 1402 (as read for
   [nitrogen phases](nitrogen-phases.md)).
4. Forget, F., Wordsworth, R., Millour, E., Madeleine, J.-B., Kerber,
   L., Leconte, J., Marcq, E. & Haberle, R. M. 2013, "3D modelling of
   the early Martian climate under a denser CO₂ atmosphere:
   Temperatures and CO₂ ice clouds", *Icarus* 222, 81 (arXiv
   1210.4216): eq. 3 and the surface lapse rate.
5. Leovy, C. 2001, "Weather and climate on Mars", *Nature* 412, 245:
   Table 1.
6. Lebonnois, S., Hourdin, F., Eymet, V., Crespin, A., Fournier, R. &
   Forget, F. 2010, "Superrotation of Venus' atmosphere analyzed with a
   full general circulation model", *J. Geophys. Res.* 115, E06006,
   doi:10.1029/2009JE003458: section 2 (the Venus International
   Reference Atmosphere, Seiff et al. 1985, through it).
7. Charnay, B. & Lebonnois, S. 2012, "Two boundary layers in Titan's
   lower troposphere inferred from a climate model", *Nature Geosci.*,
   doi:10.1038/ngeo1374.
8. Dutt, A. & Limaye, S. S. 2018, "Adiabatic lapse rate and static
   stability in the Venus atmosphere calculated from real gas mixture
   models" (arXiv 1806.06835).
9. NASA NSSDCA planetary fact sheets
   (<https://nssdc.gsfc.nasa.gov/planetary/factsheet/>): Mars's mean
   surface gravity, 3.73 m s⁻² (Mars Fact Sheet), Venus's, 8.87 m s⁻²
   (Venus Fact Sheet), and Titan's mass and mean radius, 1345.5e20 kg
   and 2575 km, giving 1.354 m s⁻² (Saturnian Satellite Fact Sheet), as
   the code's constants cite them.
10. Lemmon, E. W., Jacobsen, R. T., Penoncello, S. G. & Friend, D. G.
    2000, "Thermodynamic properties of air and mixtures of nitrogen,
    argon, and oxygen from 60 to 2000 K at pressures to 2000 MPa",
    *J. Phys. Chem. Ref. Data* 29, 331, doi:10.1063/1.1285884: Table 3,
    eq. 18 and Table 12 (p. 345), the molar mass of air (p. 334), read
    in the NIST reprint.

## See also

- [How does a planet's air set its outgoing heat and its albedo?](radiative-transfer.md),
  the column whose adiabats read it.
- [How warm is each latitude?](energy-balance-climate.md), the energy
  balance's air.
- [How cold is a mountaintop?](surface-temperature.md), the map's lapse
  rate.
- [Can a nitrogen world be frozen or melted under the same light?](nitrogen-phases.md),
  N₂'s pseudo-adiabat.
