# How much ozone does an oxygen air hold, and what light does it take?

Seen from: the Bond albedo and the outgoing heat of a rocky planet whose
air holds oxygen (the `Modern` biosphere of planet PR 2d-4; its
`Oxidising` air keeps no O₂ for now, issue #717). It is the study behind issues #653 (ozone, O₂ and aerosols in
the shortwave) and #704 (ozone in the longwave),
[Wiki study 34](https://github.com/cyboooooorg/map-generator/wiki/34-ozone-oxygen-aerosols-audit).
Ozone's shortwave and its longwave (since #704) are in the app (see
[In the app](#in-the-app)), and O₂'s bands since #955.

## Short answer

Sunlight below 242 nm splits O₂ molecules; the freed atoms join other
O₂ molecules into ozone, O₃, mostly 15 to 35 km up. Earth holds about
300 Dobson units of it, a layer 3 mm thick if brought to the ground.
Ozone swallows nearly all the Sun's light below 300 nm and a few per cent
of its visible light, about 11 W/m² of Earth's 340, and it adds a band
of absorption at 9.6 µm in the infrared. How much ozone a planet holds
depends on its oxygen, but not in proportion: a hundredth of Earth's
oxygen still gives a fifth to a half of its ozone. It also depends on the
star: a hotter star, with more ultraviolet, makes more. O₂ itself
absorbs a little red and near-infrared light (its A and B bands), about
1 % of the sunlight. Dust, sea salt and sulphate droplets (aerosols)
reflect about 2 % more of the clear-sky light and absorb 1.4 %.

## The science

### Where ozone comes from

Ozone is made by the Chapman cycle: an O₂ molecule split by ultraviolet
light gives two oxygen atoms, each of which joins an O₂ molecule with a
third body to carry the energy away (O + O₂ + M → O₃ + M); ozone is split
again by ultraviolet and destroyed by atoms and by catalytic cycles of
hydrogen, nitrogen and chlorine oxides. The layer sits where the light
that splits O₂ meets enough air for the three-body reaction. When O₂
falls, that light reaches deeper, where the air is denser and the
reaction faster, so the layer moves down and its column falls more
slowly than the O₂ (Kozakis et al. 2022, §4.1).

**Earth's column and profile.** NASA's Ozone Watch puts Earth's ozone
at "roughly 300 Dobson Units" and 90 % of it in the stratosphere; Kim &
Ramanathan (2008, Table 2) take 300 ± 30 DU as the input of their
global run. One Dobson unit is $2.687\times10^{16}$ molecules per cm²
(a layer 10 µm thick at 273.15 K and 1013.25 hPa; Cooke et al. 2022,
§3.1). The AFGL profiles (Anderson et al. 1986), integrated here in
libRadtran's files, give:

| Profile | Column | Above 100 hPa | Densest at | Ozone-weighted temperature |
| --- | --- | --- | --- | --- |
| U.S. Standard 1976 (`afglus.dat`) | 346 DU (342.9 in the 42 rows to 80 km the code read before #878) | 79 % | 22 km, 40 hPa | 225 K |
| Mid-latitude summer (`afglms.dat`) | 336 DU | 78 % | 25 km, 28 hPa | 232 K |
| Tropical (`afglt.dat`) | 284 DU | 88 % | 25 km, 26 hPa | 230 K |

The mixing ratio peaks higher, near 35 km and 4 to 9 hPa in the same
files (WMO 2014, chapter 2: about 5 hPa). For the column's optics, the
number density matters: ozone lies mostly between 10 and 100 hPa, above
80 to 90 % of the air's mass, at 225 to 232 K.

### Ozone against oxygen

The published models disagree by a factor of about two at low oxygen,
and only for the Sun:

| O₂ (PAL) | Cooke et al. 2022 (3-D, WACCM6) | Kozakis et al. 2022 (1-D, Sun) | Rugheimer et al. 2015b (1-D, Sun) |
| --- | --- | --- | --- |
| 1 | 279 DU | 5.15e18 cm⁻² (192 DU) | 5.29e18 cm⁻² (197 DU) |
| 0.25 | | 5.63e18 (210 DU, its maximum) | |
| 0.1 | 169 DU | 5.36e18 (199 DU) | 4.23e18 (157 DU) |
| 0.01 | 66 DU | 2.90e18 (108 DU) | 6.01e17 (22 DU) |
| 0.001 | 18 DU | 6.5e17 (24 DU) | |

Notes on the columns:

- **Cooke et al. 2022** (§3.1, p. 9; runs at 150, 50, 5 and 0.5 % PAL
  are plotted only, Fig. 6) is a three-dimensional model whose
  preindustrial run recovers the observed column "in both magnitude and
  latitudinal variation". It finds 1-D and older 3-D models 1.46
  (Way et al. 2017), 1.57 (Segura et al. 2003), 1.76 (Kasting & Donahue
  1980) and 2.43 (Levine et al. 1979) times its column at 10 % PAL, and
  1.83 to 2.89 times at 1 % PAL. It rises monotonically with O₂; the
  older 1-D models peak between 10 % and 100 % PAL.
- **Kozakis et al. 2022** give a fifth-degree polynomial of the column
  in $\log_{10}$ of the O₂ *mixing ratio* (not PAL), per host, valid
  from 0.01 % to 150 % PAL (Table 3); the column values above are that
  fit, evaluated by the study and checked against their Table 2 (the
  maxima) and their G0V values in the text. Their Sun at present O₂, 192
  DU, is two thirds of the observed 300.
- **Rugheimer et al. 2015b** (Table 1) change O₂ together with the
  epoch's other gases (1 % PAL at 2.0 Ga, 10 % at 0.8 Ga), so their
  column is not a function of O₂ alone.
- **Gregory et al. 2021** (§3, Fig. 1a) find the column rising with a
  fixed ground O₂ and levelling off above a mixing ratio of 1e-2 (about
  5 % PAL), and, when O₂ is set by its fluxes rather than fixed, few
  stable states between a low-ozone and a high-ozone one (§4.5, Fig. 6);
  they tabulate no column.
- Segura et al. 2003 and Kasting & Donahue 1980 were not reached; their
  columns are known here only through Cooke et al.'s ratios.

### Ozone against the star

The ultraviolet that makes ozone (below 242 nm) and the ultraviolet that
destroys it (200 to 320 nm) come in different shares from different
stars, so the column at a given O₂ depends on the host.

At present O₂, for a planet given the Sun's total light (Rugheimer et
al. 2013, Table 2; Atmos 1-D model; DU converted here):

| Host | F0V | F2V | F5V | F7V | G0V | Sun | G2V | G8V | K0V | K2V | K4V | K5V | K7V |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| $T_\text{eff}$ (K) | 7000 | 6750 | 6500 | 6250 | 6000 | 5800 | 5750 | 5500 | 5250 | 5000 | 4750 | 4500 | 4250 |
| O₃ (DU) | 447 | 409 | 357 | 309 | 272 | 197 | 190 | 119 | 153 | 123 | 97 | 97 | 130 |
| Ratio to the Sun | 2.26 | 2.08 | 1.81 | 1.57 | 1.38 | 1 | 0.96 | 0.60 | 0.77 | 0.62 | 0.49 | 0.49 | 0.66 |

The ratios are the table's columns in cm⁻² over the Sun's 5.3e18 (the
app's calibration 1 takes them so; the DU row is rounded). The table
gives the Sun no temperature: the 5800 K above is this page's, and the
app places the Sun at its nominal 5772 K. The grid is not monotonic
below the G stars. For M dwarfs the column
depends on the star's activity more than on its temperature: Segura et
al. (2005, Table 2) find 164 DU around the active AD Leo (3400 K) and
484 DU around GJ 643, but 45 to 119 DU around quiescent model M dwarfs of
3100 to 3650 K (Sun: 313 DU in the same model); Rugheimer et al. (2015a,
Table 3) find 2.3e18 to 4.1e18 cm⁻² around active M0 to M9 dwarfs, and
1.7e18 down to 1.1e16 around inactive ones. Kozakis et al. (2022, Table
2) find that a K5V or M5V host gives the most ozone at the most O₂ (150
% PAL), while the Sun and a G0V give theirs at 25 % PAL.

No published formula gives the column against the star's ultraviolet.

### What ozone absorbs

**The shortwave.** Ozone's absorption is a smooth cross-section, not
lines: the Hartley band (200 to 310 nm), the Huggins bands (310 to 350
nm), and the weak, broad Chappuis band (450 to 750 nm). In the
measurements of Serdyuchenko et al. (2014), at 213 to 1100 nm and 193
to 293 K (data file of IUP Bremen's molecular spectroscopy lab, read by
the study):

| Wavelength | 223 K | 293 K |
| --- | --- | --- |
| Hartley peak, 255.3 nm | 1.165e-17 cm² | 1.151e-17 cm² |
| Huggins, 320 nm | 2.70e-20 cm² | 3.20e-20 cm² |
| Chappuis peak, 602.5 nm | 5.16e-21 cm² | 5.10e-21 cm² |

Under 300 DU ($8.06\times10^{18}$ cm⁻²) the Hartley band's vertical depth
is about 94: no light below 290 nm reaches the ground. The Chappuis
band's depth is 0.042: it takes 4 % of the orange light on a vertical
pass, 13 % on the way down and up again along the diffuse path
($D$ = 1.66). The Hartley maximum moves by 0.5 to 1 % and the Chappuis
band by under 1 % from 193 to 293 K; the Huggins band, by up to 70 %
(Serdyuchenko et al. 2014, p. 626). The stated uncertainty is 1.2 to
2.6 % systematic and under 1 to 2.2 % statistical (their Table 2), up to
30 % in the weak absorption of 350 to 450 nm and past 900 nm. HITRAN
holds no ozone line above about 7000 cm⁻¹ (1.4 µm): its ultraviolet and
visible bands exist only as cross-sections. The MPI-Mainz atlas
(Keller-Rudek et al. 2013) lists Serdyuchenko et al.'s set beside
Bogumil et al. (2003) and the JPL recommendations to 2010; the JPL
evaluation 19-5 (Burkholder et al. 2019) was not reached.

**The longwave.** Ozone's ν₃ and ν₁ bands, at 1042 and 1103 cm⁻¹,
make the 9.6 µm band in the window where water absorbs least; its ν₂
band lies at 14 µm under CO₂'s, and its rotation lines below 300 cm⁻¹.
HITRAN lists them for five isotopologues (global ids 16 to 20: 666, 668,
686, 667, 676): 73 494 lines from 950 to 1200 cm⁻¹, 32 299 from 600 to
800, 110 714 below 300 and 478 384 below 6000 cm⁻¹ (counts of the
line-by-line API, 2026-11-25). Removing ozone raises Earth's outgoing
longwave by 4.2 W/m² under all skies (Schmidt et al. 2010, Table 1:
2.7 % of the 155 W/m² greenhouse) and by 8 W/m² clear, 10 with its
overlaps, on one profile (Kiehl & Trenberth 1997, Table 3). The band
absorbs the light of the warm troposphere and sends out its own at the
temperature of the ozone layer, 225 to 232 K (the profiles above): a
colder layer would make the greenhouse larger. At 1042 cm⁻¹ a black body
at 214 K emits 0.167 of what one at 288 K does, at 225 K 0.232 and at
232 K 0.284 (computed here).

### O₂'s own bands

O₂ absorbs sunlight in weak, magnetic-dipole bands: the A band at 762
nm, the B band at 688 nm, the γ band at 628 nm and the a¹Δ band at
1.27 µm. HITRAN lists them for three isotopologues (global ids 36 to 38:
66, 68, 67): 470 lines in 12 900-13 300 cm⁻¹ (A), 356 in 14 300-14 700
(B, ending near 14 558 cm⁻¹), 163 in 15 600-16 200 (γ) and 1169 in
7700-8100 cm⁻¹ (counts of the API). Pairs of colliding molecules add
broad bands (collision-induced absorption): HITRAN2024's `O2-O2_2024.cia`
covers 1150 to 33 670 cm⁻¹ (the 1.27 µm, A and B bands and the double
transitions at 630, 577 and 477 nm and bluer), `O2-N2_2024.cia` and
`O2-air_2024.cia` 1300 to 13 840 cm⁻¹ (CIA readme 2024; Karman et al.
2019).

On Earth, removing O₂ from a line-by-line clear, aerosol-free model
(with its and N₂'s collision bands) changes the shortwave by +1.25 W/m²
at the top and −4.3 at the surface, of a daytime mean of 680.5 W/m²
(Hogan & Matricardi 2020, Table 4): O₂ absorbs 5.55 W/m² there, 0.82 %,
or 2.8 W/m² of 340.25. Its longwave part is 0.096 W/m². Zender (1999,
abstract) puts the collision pairs alone at 0.75 to 1.2 W/m² of the
global mean, 1 to 2 % of the air's shortwave absorption. Kiehl &
Trenberth (1997, Table 4) give 2 W/m². No source read splits the
absorption between the A band, the B band and the collision pairs.

### Aerosols

Earth's air carries a background of small particles: a mean optical
depth of 0.12 at 550 nm, with a single-scattering albedo of 0.94 (Kinne
2019, MACv2, abstract and Table 2). Its components (Table 1, all sources
together): sulphate 0.037, dust 0.031, sea salt 0.028, organics 0.022 and
soot 0.012. A quarter to a third of the optical depth is anthropogenic
(§4: 0.031 to 0.040); the industrial era added 0.02 to 0.06 (Bellouin
et al. 2020, §4). Under clear skies, Kim & Ramanathan (2008, Table 3b)
find the aerosols reflect 5.9 W/m² more at the top and absorb 4.8 in the
air, of 341.8; under all skies their effect at the top falls to 3.0
W/m², the clouds hiding the aerosols below them. Yu et al. (2006,
abstract) measure −5.5 ± 0.2 W/m² over the oceans and −4.9 ± 0.7 over
land at the top under clear skies.

On another planet each kind has its own source: sea salt from breaking
waves over salt water, dust from bare dry land, sulphate from volcanic
and biological sulphur. ROCKE-3D carries schemes for all three and calls
them "ubiquitous", but writes that volcanic SO₂ sources elsewhere are
"virtually unknown" (Way et al. 2017, §4.6). Boutle et al. (2020) let
dust rise from bare land in the UK Met Office model and find its effect
"very sensitive to the fraction of the surface covered by land". The
sea-salt source functions are fitted to Earth's winds and seas (Jaeglé
et al. 2011). The one-column climate models of the habitable zone carry
no aerosol: Kopparapu et al. (2013, §2) fold Earth's clouds into a
surface albedo raised to reproduce Earth.

### What we do not know

- **The column against the star.** Only one grid of stars (Rugheimer
  et al. 2013) gives the column at present O₂, from one 1-D model whose
  Sun gives 197 DU, two thirds of the observed; nothing gives it against
  both O₂ and the star, except Kozakis et al.'s five hosts.
- **The column at low O₂**, where 3-D and 1-D models differ by a factor
  of two to three (Cooke et al. 2022).
- **M dwarfs**, whose ultraviolet depends on their activity, which the
  app does not draw for the climate.
- **A background aerosol on another planet**: no law ties its optical
  depth to an ocean, a desert or a volcanism a generator knows.

## In the app

### What it does now

**Ozone's shortwave** (`science::radiation::ozone`, issues #653 and
#705):

- **The column.** `ozone_column(o2, star)` gives an air's ozone in
  Dobson units from its O₂ and its host's effective temperature:
  calibration 1 below (`Calibration:`). The climate computes it once
  per star (`system::climate::Light::ozone`), passes it to
  `albedo::shortwave_budget`, and records it as
  `planet.climate.ozone-column` (one node per star, when positive) from
  the bare air's O₂ and the star's temperature; the Bond albedo derives
  from it. The reference bodies hold no O₂ before life (planet PR 2d-4) oxygenates
  them, so a lifeless one holds no ozone.
- **The cross-sections.** Serdyuchenko et al. 2014's file, 213 to
  1100 nm at its eleven temperatures (193 to 293 K every 10 K), reduced
  to the k-tables' eight g-points on each of the albedo's 240 bands
  (sorted samples, means over the g-intervals) by `tools/opacity-table
  --ozone` into `crates/science/data/ozone.tsv`, 145 889 bytes
  (provenance, SHA-256 and terms in `crates/science/data/OPACITY.md`).
  `CrossSections::sigma` reads it at any temperature: linear between the
  table's temperatures, held at 193 K below and at 293 K above (the
  measurements are 10 K apart; the line is the only assumption between
  them). The albedo's layers take 223 K (`OZONE_LAYER_K`). Under an
  upper profile (the heating of the radiative-convective equilibrium,
  `albedo::upper_shortwave`, #852) each piece of the column takes its
  own temperature, the mean of its two levels' (the top piece, which
  holds the air above the top level, its lower level's); the climate's
  loop will pass that profile to the albedo too (#852, part 2). A band
  holds no ozone past 1.1 µm
  (the file's end) and takes the first band's values before 213 nm.
- **The layers.** Since #851 the column lies in every layer of the
  shortwave column, laid out on Earth's global-mean profile as in the
  infrared (`OzoneProfile`, below): each piece of the column holds the
  mean of its two levels' ozone per unit $\ln p$ times its span, and the
  top piece also what lies above the top level, so that the pieces hold
  the whole column; ozone's lines take the same column, the ozone above
  the top level at the top level's rate (#955, `OzoneColumns::hold`)
  (where the levels lay out more than the column, the
  trapezoid's error, every piece is scaled down by the same share). In
  each band, each g-point `g` of the cross-sections at the piece's
  temperature (223 K without an upper profile) gives each
  piece a vertical depth $\sigma_g N_i$ ($N_i$ the piece's column in
  molecules per cm², one Dobson unit 2.687e16), of weight $w_g$,
  overlapped at random with CO₂'s and water's g-points
  (`shortwave::Paths::through`); g-points whose slant depth over the
  whole column is under 0.1 are merged, as for the gases. Before #851
  the column lay on top of the air as one pure absorber.

**Ozone's longwave** (issue #704, study 36's second pull request):

- **The lines.** HITRAN2024's lines of ozone's five isotopologues (ids
  16-20), broadened by air, are `opacity.bin`'s set 6 (`O3_SET`,
  counted from 0, after CO₂, water's two, CO₂'s self and methane's two):
  eight
  g-points per 20 cm⁻¹ bin, overlapped at random with the other gases
  (`crates/science/data/OPACITY.md`).
- **The layer.** `outgoing_longwave` takes the air's ozone column and
  lays it out on Earth's global-mean mixing ratio against the pressure
  (`ozone::OzoneProfile`, `GLOBAL_OZONE`, RFMIP's weighted sites at the
  U.S. Standard profile's 42 pressures, 0-80 km), scaled so
  that the air from its surface to space holds the column: calibration 5
  below. Each level holds `x(p) p` of ozone, a trace left out of its
  pressure, at the level's own temperature: under the column's
  stratosphere, the skin temperature (214.5 K for Earth).
- **Which column.** The climate passes each body's
  `ClimateInputs::longwave_ozone`: each star's column
  (`Light::ozone`) weighted by its share of the planet's light, none
  without light. The O₂-free bodies (all of them before planet PR 2d-4's life step)
  hold none, so their climates do not move. Around several stars the
  weighting is calibration 7 below.
- **Ozone on the moist plateau** (#761). Goldblatt et al. 2013 find
  the Simpson–Nakajima limit set by "the minimum absorption cross
  section in the 10 µm water vapour window; any additional opacity here
  would raise the τλ = 1 surface to a higher altitude that radiates at
  a lower temperature" (accepted manuscript, p. 6; 1 % of CO₂ lowers it
  by 2 W/m², 1 % of NH₃ by 6). Ozone's 9.6 µm band lies in that window.
  A body in a water runaway takes its own steam column's plateau, with
  its ozone (`ClimateBody::plateau`), where it exceeds Earth's air's
  under the same ozone (`balance::earth_moist_plateau_under`); the floor
  stands for a body whose air has no plateau of its own (a thick CO₂
  air, legacy `Body::plateau`), and taking it at the body's ozone keeps
  the floor from handing back the light the ozone holds in. The
  ozone-free reference plateau (`balance::EARTH_MOIST_PLATEAU`), the one
  checked against Goldblatt et al.'s 282 W/m², holds none by definition
  (`EARTH_PLATEAU_OZONE`, a `Definition:`): their limit is that of "a
  pure water atmosphere: neither any background gas nor any greenhouse
  gas other than water" (p. 4). The plateau also holds Earth's N₂, O₂,
  argon and CO₂, which theirs does not; the column's test holds that its CO₂
  (400 ppm to 1 %) and N₂ (one to three Earth's) move it by under 3 %
  (`the_plateau_ignores_co2_and_nitrogen`; its O₂ is not varied).
  Measured on the U.S. Standard's ozone shape, before #878: Earth's
  300 DU lower Earth's air's plateau by 0.354 W/m²
  (289.710 to 289.356 W/m², the fine column `Profile::PLATEAU`) and the
  saturated column's by 0.353 (289.718 to 289.365), the drop's sign
  Goldblatt et al.'s, its size the column's own (no published plateau
  with ozone was found). A runaway of Earth's air and gravity holding
  300 DU takes 289.391 W/m² on the global-mean shape (289.387 on
  legacy's air before #1229, 289.365 before #878), where before #761
  the floor, ozone-free, gave it 289.710
  (`a_runaways_ozone_lowers_its_plateau`); round the Sun (`S_rg` about
  1.107 S⊕, 1507 W/m²) its runaway albedo rises by 4 × 0.325 / 1507,
  0.0009. Each ozone-bearing runaway solves one more
  plateau, Earth's air's under its ozone.
- **Decision (user, 2026-11-27): the floor at the body's own ozone.**
  Two other fixes were set aside. Anchoring the floor on Earth's 300 DU
  would still clamp a body holding more than 300 DU, and the two sides
  of the comparison would hold different ozone. Dropping the floor for
  ozone-bearing bodies would give a thick air, which has no plateau of
  its own (hundreds of bar of CO₂, legacy `Body::plateau`), the low
  mean of a column still rising over 500 to 640 K (112 to 282 W/m² for
  the five heavy-test runaways that take the floor today), a runaway
  albedo bound to a plateau that air does not have.
- **Measured** (the CERES test's clear column, 288 K, 280 ppm, 1803 ppb
  of methane, 324.2 ppb of N₂O): Earth's 300 DU take 8.048 W/m² of the
  outgoing radiation on the global-mean shape (8.366 on the U.S.
  Standard's before #878, 8.371 before N₂O's lines), inside 4.185 to
  10 W/m² (`earths_ozone_takes_what_the_sources_find`). On RFMIP's 100
  sites, each with its own column (294.6 DU on average, 293.9 since the
  columns are integrated linear in `ln p`) on the U.S. Standard's
  shape and the sites' own temperatures, ozone takes 7.46 W/m² (over
  black grounds, before #704's grey ones, not measured again on the
  global shape): the column's cold
  stratosphere adds about 0.9 W/m² (the "No ozone heating" departure).

O₂ enters the infrared only through its pairs and as a broadener; its
bands and pairs are in the shortwave since #955. `CLOUD_ALBEDO`
(0.325 since #989) is fitted on Earth's Bond albedo with ozone in, over the
climate's own ground (calibration 2 below). See
[radiative-transfer.md](radiative-transfer.md#where-it-departs-from-the-science).

**Measured by study 34, before #705's refit** (Earth's air at 77 % over
288 K, 340.25 W/m²; table Sun the app's table of spectra at 5772 K,
TSIS-1 the measured Sun of the tests; the all-sky column under the old
`CLOUD_ALBEDO`, 0.296):

| Sun | Ozone | Clear-sky albedo (ground 0.122) | Clear-sky air absorbs | All-sky Bond albedo, climate's ground 0.1445, `CLOUD_ALBEDO` 0.296 |
| --- | --- | --- | --- | --- |
| Table | none | 0.1579 | 50.73 W/m² | 0.3038 |
| Table | 300 DU | 0.1403 | 63.39 | 0.2814 |
| TSIS-1 | none | 0.1556 | 50.56 | not run |
| TSIS-1 | 300 DU | 0.1411 | 61.39 | not run |

Ozone takes 10.83 W/m² of the clear-sky light under TSIS-1 and 12.67
under the table's Sun (study 34's probe, ozone as one absorber above the
air; 10.25 W/m² under TSIS-1 in the app since #851, which lays it in
every layer, under the direct beam, and 10.72 under diffuse light, as
the heating took it from #852 to #989 and as measured after #877, 10.73 on the
global-mean shape since #878, 11.45 under the hemisphere's four beams
since #989, as the albedo and the heating take it; the clear sky, lit by diffuse light, was 0.1408 under the
table's Sun and 0.1416 under TSIS-1, 0.1415 and 0.1417 since #877
corrected the table's ultraviolet), against Kiehl & Trenberth 1997's 13.9. Why they find more is not known; the candidate differences, none
verified, are their cross-sections, their geometry (one column and its
angles) and the scaling from their 342 W/m² of insolation. With the 233 K cross-sections instead of 223 K it
absorbs 0.33 % more, a single pass measured on the table's Sun. With
0.322 the climate's Earth (ground 0.1445, clouds 0.682) had a Bond
albedo of 0.2929. Since #796 the cover takes the ice of the planet's
energy balance profile and that ground is 0.1448; `CLOUD_ALBEDO` was
refitted on it for #851 (0.321, which gives 0.29314: calibration 2)
and for #877 (0.317, which gave 0.29294), #955 (0.323, which gave
0.29292) and #989 (0.325, which gives 0.29318),
and `earth_keeps_its_bond_albedo` holds Earth's Bond albedo within
0.0015 of 0.293.

### What the study measured

A scratch probe put a pure ozone absorber above the app's shortwave
column (Serdyuchenko et al.'s 223 K cross-sections, averaged per band as
$-\ln\langle e^{-D\tau}\rangle/D$ with $D$ = 1.66), on Earth's air at 77 %
over 288 K, a ground of 0.122 and the law's cloud cover of 0.682, under
the app's 5772 K black body and under the measured Sun (TSIS-1,
Coddington et al. 2021). Measured, 340.25 W/m²:

| Sun | Ozone | Clear-sky albedo | Clear-sky air absorbs | All-sky Bond albedo | `CLOUD_ALBEDO` for 0.293 |
| --- | --- | --- | --- | --- | --- |
| Black body | none | 0.1701 | 48.41 W/m² | 0.2931 | 0.2758 |
| Black body | 300 DU | 0.1412 | 66.96 | 0.2597 | 0.3509 |
| TSIS-1 | none | 0.1554 | 51.06 | 0.2810 | 0.3015 |
| TSIS-1 | 300 DU | 0.1409 | 61.90 | 0.2626 | 0.3425 |

- **The black body doubles ozone's share.** It puts 3.0 % of the light
  below 300 nm where the Sun puts 1.0 % (see radiative-transfer.md), so
  ozone takes 18.6 W/m² under it and 10.8 under the measured Sun.
  Kiehl & Trenberth (1997, Table 4) give 13.9 at 340.25. Why they find
  more is not known; the candidate differences, none verified, are
  their cross-sections, their geometry (one column and its angles) and
  the scaling from their 342 W/m² of insolation. Ozone has to come with the measured spectrum (#655),
  or after it.
- **The column matters little.** Under TSIS-1, 150, 270, 330 and 450 DU
  give 7.8, 10.3, 11.4 and 13.5 W/m² of clear-sky absorption; even 3 DU
  takes 1.8 W/m², the Hartley band saturating first. All-sky, halving
  300 DU raises the Bond albedo by 0.0046.
- **Where it sits matters less.** Mixing it into the top 10 % of the
  air's mass instead of above it moves the albedo by 0.0003.
- **A refit hides it on Earth.** Refitted to 0.293 over the ground of
  0.122, as `CLOUD_ALBEDO` is now, the cloud albedo with ozone gives the
  climate's Earth, whose cover makes its ground 0.1445, a Bond albedo of
  0.3025 (black body) to 0.3029 (TSIS-1), against 0.3041 without ozone:
  the cold bias of the reference Earth does not come from the missing
  absorbers but from the two grounds. Without a refit, ozone alone takes
  that Earth from 0.3042 to 0.2703 (black body), 11.5 W/m² more absorbed.
- **The star matters most.** With 300 DU, the black-body host's all-sky
  albedo falls by 0.0033 at 3400 K, 0.0109 at 4500 K, 0.0334 at 5772 K
  and 0.0539 at 6500 K.

### Where it departs

The departures of ozone's shortwave and longwave are in the code (the
longwave's since #704), and those of O₂'s bands since #955; the
aerosols' are the plan's (below).

**Decided with the user (2026-11-25).** The measured Sun (#655) lands
before ozone's shortwave; #705 refits `CLOUD_ALBEDO` over the climate's
own ground (0.1445), not 0.122; the column is calibration 1 below; the
`Oxidising` air of planet PR 2d-4 keeps no O₂, so no ozone (issue
#717); the aerosols are a departure (below); the work goes in three
pull requests: ozone's shortwave with the #705 refit, ozone's longwave
with the methane and N₂O of #703 (one rebuild of `opacity.bin`), and
O₂'s bands. The order of the radiation studies' pull requests is 33, 35,
34, 36.

- **The column (calibration 1, decided).** No source gives the column
  against O₂ and the star together for the Sun at the observed 300 DU.
  An oxygen (`Modern`) air holds 300 DU times the ratio of Rugheimer et
  al. 2013's column at the host's temperature to their Sun's,
  interpolated between 4250 and 7000 K; below 4250 K, the ratios of
  Segura et al. 2005's quiescent M dwarfs to their Sun (45, 89 and 119
  of 313 DU at 3100, 3400 and 3650 K); held at the ends of the range.
  An air without O₂ holds none.
- **Laid in every layer, at one temperature (223 K) in the albedo.**
  Since #851 the ozone follows its profile in the layers of the
  shortwave column (it was one pure absorber above the air before):
  ozone lies above 80 to 90 % of the air's mass at 225 to 232 K. The
  probe bounds the error of the one temperature at 0.0003 of albedo;
  233 K absorbs 0.33 % more. The heating under an upper profile takes
  each piece's own temperature (#852).
- **Held at the table's ends.** Outside 193 to 293 K, the range of
  Serdyuchenko et al.'s measurements, the cross-sections are held at
  the nearest end (`CrossSections::sigma`): no measurement says how
  they move further (spec of #852, decision 2).
- **One column per star.** Around several stars, each star's light
  crosses the column its own temperature gives (`Light::ozone`), as if
  each star alone made the planet's ozone; the air holds one column in
  reality, made by the stars' ultraviolet together. No source treats a
  planet of two hosts. The infrared, which has one column of air, takes
  the stars' columns weighted by their shares of the light
  (`ClimateInputs::longwave_ozone`): calibration 7 below.
- **No ozone heating.** Ozone's absorption warms the stratosphere; the
  column's stratosphere is isothermal at its skin temperature, 214 K for
  Earth, colder than the 225 to 232 K of the ozone layer. Its 9.6 µm
  band then emits about a quarter to two fifths less than the real
  layer at the band's centre (the Planck ratios above), and overstates
  ozone's longwave greenhouse: measured, 8.37 W/m² on Earth's column
  against 7.46 on RFMIP's own temperatures (above), both on the U.S.
  Standard's shape (8.05 on the global shape since #878; the pair was
  not measured again on it). Study 40
  ([radiative-transfer.md](radiative-transfer.md#where-it-departs-from-the-science),
  "The column's stratosphere") found that an ozone-heated stratosphere in
  radiative equilibrium takes 8.00 W/m², and sends out less, not more:
  the clear sky's gap with CERES is not the stratosphere's heat.
- **O₂ bands.** `shortwave.bin` starts at 0.6 µm (16 872 cm⁻¹) since
  #955: the A, B, γ and 1.27 µm bands and the collision pairs past
  5000 cm⁻¹ are in it ([radiative-transfer.md](radiative-transfer.md#oxygen-methane-and-ozones-lines-in-the-shortwave-955)).
  Ozone's Chappuis band stays in its cross-sections, which hold within
  1 % (Wiki study 57 § 4b-4c). The light past 5 µm (#988) is not in it.
  The layers take PIFM's two-stream closure under the hemisphere's
  four beams since #989 (they crossed at a diffuse slant of 1.66
  before).
- **No background aerosol (a departure, decided 2026-11-25).** Earth's
  aerosols reflect 5.9 W/m² and absorb 4.8 under clear skies (Kim &
  Ramanathan 2008), but no source gives a background aerosol for a
  planet the app draws from what it knows (its oceans, deserts or
  volcanism): the schemes that exist need winds, seas and soils, and
  their sources elsewhere are "virtually unknown" (Way et al. 2017,
  §4.6). The aerosols' effect on Earth stays inside `CLOUD_ALBEDO`.

## Calibrations

### Calibration 1: the column (`ozone_column`)

What: 300 DU (NASA Ozone Watch; Kim & Ramanathan 2008, Table 2) times
the ratio of the host's column to the Sun's at present O₂: Rugheimer et
al. 2013's Table 2 over 4250 to 7000 K, Segura et al. 2005's quiescent
M dwarfs at 3100, 3400 and 3650 K (1.2e18, 2.4e18 and 3.2e18 over their
Sun's 8.4e18 cm⁻²), the Sun at 5772 K, linear in temperature between
points and held past the ends; none without O₂. Searched and not found:
a column law in both O₂ and the star's ultraviolet, a 3-D model of a
host other than the Sun, and one 1-D grid over all the hosts whose Sun
gives the observed 300 DU (Rugheimer et al.'s gives 197 DU; Segura et
al.'s gives 313 DU but holds M dwarfs only), hence the ratios. The column does not follow the amount
of O₂ (the app's oxygen airs are `Modern`). Decided with the user on
2026-11-25. Tests: the column at each grid point of both tables and at
the Sun (`the_column_follows_rugheimers_and_seguras_ratios`).

### Calibration 2: `CLOUD_ALBEDO` (0.296 to 0.322 to 0.321 to 0.317 to 0.323 to 0.325)

The method is unchanged: bisection to three digits on Earth's Bond
albedo, 0.293 (Stephens et al. 2015, cited in
[radiative-transfer.md](radiative-transfer.md#sources)). The inputs change (#705, decided
2026-11-25): the climate's own ground, 0.1445 (one ocean at 288 K,
Earth's obliquity, the ice weighted by sunlight), instead of CERES's
0.122, and the 300 DU of Earth's O₂. Fit 0.32233, kept 0.322, which gives
0.29286. Re-run on 2026-11-27 once ozone, methane and N₂O absorb in
the infrared (#704) and the clouds' infrared emissivity is fitted on
CERES (#705): the same 0.29286, since neither touches the shortwave, so
the fit stands. It was 0.296 (ground 0.122, no ozone, table Sun). It moves
the calibrations fitted through the climate's Earth:
`SNOWBALL_WARM_BAR` 10.2 to 10.1 bar
([planet-atmospheres.md](planet-atmospheres.md#calibration-of-snowball_warm_bar-refit)).
The O₂-free bodies (all of them until planet PR 2d-4) hold no ozone,
so they come out brighter than before: the planet of the boil tests
went from 0.340 to 0.3515, and the tests moved it to half Earth's mass
to keep it in the boil band.

Refitted for #851, by the same method on the same inputs (the
climate's ground at 288 K, 0.1448 since #796's ice, the cloud cover
0.6816, the 300 DU, the table's Sun), twice:

- On 2026-11-30, with the ozone in every layer of the column rather
  than above it and the albedo lit by the Sun's direct beam at the
  insolation-weighted zenith angle: under 0.322 Earth's Bond albedo
  fell to 0.29137, out of its 0.0015 of 0.293. Fit 0.32566, kept
  0.326, which gave 0.29315.
- On 2026-12-01, with the albedo lit by diffuse light again, the exact
  set-up of a Bond albedo, and only the heating by the beam (the user's
  choice then; the heating was lit by diffuse light too from #852, its
  shape by the hemisphere's beams from #954, and both by the four beams
  since #989;
  [radiative-transfer.md](radiative-transfer.md), "The direct
  beam", the light at the top): under 0.326 Earth's Bond albedo rose to
  0.29535. Fit 0.32069, kept 0.321, which gives 0.29314.

Through the climate's Earth (`earth_co_albedos`), the co-albedos at
288 K are then 0.7204 ice-free and 0.4724 under ice (0.7204 and 0.4714
under the beam and 0.326), within the 0.002 of study 42's 0.720 and
0.473. `SNOWBALL_WARM_BAR` is not refitted: the reference Earth freezes
with 0.012919 bar of CO₂ by weight and thaws at 0.123437 bar (`d⊕`
0.110518 bar), which under 7.76 bar gives Earth a chance of 0.01388,
inside Hoffman et al.'s 0.013 to 0.016 (0.01317 under the beam and
0.326, 0.01384 before #851).

Refitted for #877 (Wiki study 47), by the same inputs, when the table's
ultraviolet below 320 nm was corrected to measured stars (decided by the
user on 2026-12-02): under 0.321 Earth's Bond albedo rose to 0.29471,
out of its 0.0015 of 0.293; 0.315 gives 0.29205, 0.317 0.29294 and 0.318
0.29338: kept 0.317. The co-albedos at 288 K are then 0.7207 ice-free
and 0.4701 under ice; the latter left study 42's 0.473 by more than
0.002, and the test now holds 0.470 (decided by the user). The reference
Earth freezes with 0.010859 bar of CO₂ and thaws at 0.119655 bar
(`d⊕` 0.108796 bar), a chance of 0.01366, inside Hoffman et al.'s:
`SNOWBALL_WARM_BAR` is not refitted.

Refitted for #955, by the same inputs, when O₂, CH₄ and ozone's lines
entered the shortwave (decided by the user on 2026-12-06): under 0.317
Earth's Bond albedo fell to 0.29027, out of its 0.0015 of 0.293; 0.322
gives 0.29248, 0.323 0.29292 and 0.324 0.29336, a fit of 0.3232: kept
0.323. Measured again once the shortwave table took nine g-points
(0.995 added to the eight intervals, same day): 0.29248, 0.29292 and
0.29337, the same fit. The co-albedos at 288 K are then 0.7204 ice-free and 0.4761
under ice (0.4771 under 0.317): the light bright ice reflects crosses
the air twice and the new absorbers take part of it, so the test now
holds 0.476 under ice, its window kept at 0.002 (decided by the user).

Refitted for #989 and #727 (Wiki study 59), by the same inputs, when
the shortwave's layers took PIFM's closure and the albedo the
hemisphere's four beams instead of diffuse light (decided by the user
on 2026-12-06): under 0.323 Earth's Bond albedo fell to 0.29230; 0.324
gives 0.29274, 0.325 0.29318 and 0.326 0.29362, a fit of 0.3246: kept
0.325. The co-albedos at 288 K are then 0.7199 ice-free and 0.4805
under ice: the air takes less of the light bright ice sends back, and
the test holds 0.480 under ice (decided by the user). The clouds'
infrared emissivity keeps 0.845 (25.720 W/m², the same ratio, 0.8443);
`SNOWBALL_WARM_BAR` is not refitted here: the pair barely moves
(`d` 0.107319 to 0.107233 bar), and its drift from main is #998
(decided by the user, 2026-12-06). The boil tests' `BOILING_MASS`
(0.5 Earth masses) was re-checked: its five boil tests pass.

### Calibration 3: the test window of ozone's clear-sky share (10 to 14 W/m²)

`earths_ozone_takes_its_share_of_the_measured_sun` holds the light the
300 DU take from TSIS-1 under clear skies in 10 to 14 W/m² of 340.25
(decided with the user, 2026-11-25). The upper end is Kiehl & Trenberth
1997's 14 W/m² of 342 (13.9 at 340.25); the lower end is the study's
probe, 10.84, rounded down, not a source. Searched and not found: a
global-mean line-by-line value of ozone's shortwave absorption with
current cross-sections and a measured Sun. Measured: 10.26 W/m² since
#877's TSIS-1 version 2 under the direct beam (10.25 W/m² since #851
under version 1), and 10.72 under diffuse light (10.73 on the
global-mean shape since #878), which the test took from #852, as the
heating did (10.83 before #851, with the ozone above the air and a
diffuse Sun); 11.45 since #989, under the hemisphere's four beams, as
the albedo and the heating take it.

### Calibration 4: the layer's temperature (`OZONE_LAYER_K`, 223 K)

The albedo takes the cross-sections at one temperature, 223 K, for
every layer and host (decided with the user, 2026-11-25); since #852
the heating under an upper profile takes each piece's own temperature
in the table's eleven, so this calibration holds only where no upper
profile is given. It rests on the
ozone-weighted temperature of the AFGL profiles, 225 to 232 K (Anderson
et al. 1986, integrated in "Where ozone comes from"); 223 K is the
column of Serdyuchenko et al.'s file nearest the cold end of that range
(the file steps by 10 K). Measured sensitivity: 233 K absorbs 0.33 %
more (a single pass, table's Sun), and the study's probe found 243 K
moves Earth's Bond albedo by 0.0002 or less. Searched and not found: an
ozone-layer temperature for a planet of another host.

### Calibration 5: the layer's height in the infrared (`OzoneProfile`)

What: every air lays its ozone column out on Earth's global-mean
mixing ratio (`GLOBAL_OZONE`): RFMIP's 100 present-day sites (Pincus et
al. 2016, the input file in `crates/science/data/rfmip-longwave.tsv`,
CC BY-SA 4.0), each interpolated linearly in `ln p` at the 42 pressures
of the U.S. Standard profile (Anderson et al. 1986, libRadtran's
`afglus.dat`, 0 to 80 km) and weighted by its `profile_weight` (Wiki
study 55 § 1), against the absolute pressure, scaled so that the air
from its surface to space holds the column; the ratio is linear in
`ln p` between the levels and held past them. Study 34 proposed the
rule as its third calibration, decided with the user on 2026-11-25 on
the U.S. Standard's 45° N shape; #878 (2026-12-04, study 55) put the
global mean in its place, the shape RFMIP's tests hold Earth's
equilibrium to: its ozone peaks at 8.3 hPa (the 45° N shape at
4.0 hPa); laid out to the same column (300 DU), it holds 31 % less at
0.1 bar, 30 % more at 10.2 hPa and 11 % less at 1 hPa. The rule
keeps the layer above the tropopause's 0.1 bar in a thick air, and in a
thin one (under 0.5 bar) it crowds the layer into the whole air.
Kozakis et al. 2022 (§4.1, Fig. 4) and Ji et al. 2023 (§3.2, Fig. 4)
show the layer moving down when O₂ falls, Kozakis et al. more under a
hotter host;
Gebauer et al. 2017 (Fig. 7) put Earth's maximum near 0.01 bar and that
of 10⁻⁵ PAL near 0.2 bar. No law of the layer's height or width
against the O₂, the host, the surface pressure or the column was found
([Wiki study 55](https://github.com/cyboooooorg/map-generator/wiki/55-ozone-global-shape) § 2). Tests: `earths_ozone_takes_what_the_sources_find`
(Earth's 300 DU within the sources' 4.185 to 10 W/m²); `OzoneProfile`'s
own tests hold the column it lays out to its Dobson units, and
`the_global_shape_holds_rfmips_column` holds the rows' own column,
294.40 DU on the standard gravity (the rows' mixing ratio linear in
`ln p`, integrated exactly), within 1 % of RFMIP's weighted 293.9 DU
(the sites' own columns, integrated linear in `ln p`; +0.17 %): a
chosen bound (`Calibration:`), the one the
U.S. Standard shape's test took before (342.9 DU against study 34's
346 DU, −0.89 %), wide enough for the sites read at 42 pressures and
the rows' four digits.

### Calibration 6: withdrawn (#761)

Earth's moist plateau used to hold no ozone as a calibration, the floor
of every runaway's plateau included, so that a runaway whose own ozone
lowered its plateau under Earth's ozone-free one took Earth's, up to
0.35 W/m² too bright at 300 DU. The floor now takes the runaway's own
ozone. The ozone-free plateau is the reference checked against
Goldblatt et al. 2013, whose limit holds no gas but water (a
`Definition:`), and the floor of a runaway without ozone: see "Ozone on the moist plateau"
above. The number is kept so that the
calibrations after it keep theirs.

### Calibration 7: several stars' ozone in the infrared

The infrared's one column takes each star's ozone column weighted by
its share of the planet's light (`ClimateInputs::longwave_ozone`;
stars whose flux is not positive count for nothing, none without
light), as methane's loss over several stars weights each star by its
light ([life-gases.md](life-gases.md), calibration 2). The shortwave
lets each star's light cross its own column ("One column per star",
above). No source treats the ozone of a planet of two hosts; the sum
of the stars' ultraviolet is not modelled.

## Sources

1. Anderson, G. P. et al. 1986, *AFGL Atmospheric Constituent Profiles
   (0-120 km)*, AFGL-TR-86-0110 (read in libRadtran's `afglus.dat`,
   `afglms.dat` and `afglt.dat`, mirror `ashiklom/libradtran` at commit
   `208f5465`; SHA-256 `dab26290…91cfb5`, `875ada62…652b14`,
   `1721b46e…981efe`).
2. Bellouin, N. et al. 2020, *Rev. Geophys.* 58, e2019RG000660,
   doi:10.1029/2019RG000660.
3. Bogumil, K. et al. 2003, *J. Photochem. Photobiol. A* 157, 167,
   doi:10.1016/S1010-6030(03)00062-5 (listed in the MPI-Mainz atlas; not
   read).
4. Boutle, I. A. et al. 2020, *Nat. Commun.* 11, 2731,
   doi:10.1038/s41467-020-16543-8.
5. Burkholder, J. B. et al. 2019, *Chemical Kinetics and Photochemical Data
   for Use in Atmospheric Studies*, JPL Publication 19-5 (not reached).
6. Coddington, O. M. et al. 2021, *Geophys. Res. Lett.* 48, e2020GL091709,
   doi:10.1029/2020GL091709 (TSIS-1 HSRS; `tsis1_hsrs_1nm.csv` until
   #877, version 2's `tsis1_hsrs_binned_fs.csv` since).
7. Cooke, G. J. et al. 2022, *R. Soc. Open Sci.* 9, 211165,
   doi:10.1098/rsos.211165, arXiv:2102.11675.
8. Gebauer, S., Grenfell, J. L. et al. 2017, *Astrobiology* 17, 27,
   doi:10.1089/ast.2015.1384, arXiv:1807.06844 (Fig. 7 as its text
   reads it).
9. Goldblatt, C., Robinson, T. D., Zahnle, K. J., Crisp, D. 2013,
   *Nature Geosci.* 6, 661, doi:10.1038/ngeo1892 (the accepted
   manuscript in the University of Victoria's repository, read).
10. Gordon, I. E. et al. 2026, *J. Quant. Spectrosc. Radiat. Transf.* 353,
    109807, doi:10.1016/j.jqsrt.2026.109807 (HITRAN2024; line counts from
    its line-by-line API, <https://hitran.org/lbl/api>, and its CIA files
    and 2024 readme, <https://hitran.org/cia/>, read 2026-11-25).
11. Gorshelev, V. et al. 2014, *Atmos. Meas. Tech.* 7, 609,
    doi:10.5194/amt-7-609-2014.
12. Gregory, B. S., Claire, M. W., Rugheimer, S. 2021, *Earth Planet. Sci.
    Lett.* 561, 116818, doi:10.1016/j.epsl.2021.116818.
13. Hogan, R. J., Matricardi, M. 2020, *Geosci. Model Dev.* 13, 6501,
    doi:10.5194/gmd-13-6501-2020.
14. Jaeglé, L. et al. 2011, *Atmos. Chem. Phys.* 11, 3137,
    doi:10.5194/acp-11-3137-2011.
15. Ji, A., Kasting, J. F., Cooke, G. J. et al. 2023, *R. Soc. Open Sci.*
    10, 230056, doi:10.1098/rsos.230056.
16. Karman, T. et al. 2019, *Icarus* 328, 160,
    doi:10.1016/j.icarus.2019.02.034 (as the HITRAN CIA readme cites it).
17. Keller-Rudek, H. et al. 2013, *Earth Syst. Sci. Data* 5, 365,
    doi:10.5194/essd-5-365-2013 (the MPI-Mainz UV/VIS Spectral Atlas, its
    O₃ listing read 2026-11-25).
18. Kiehl, J. T., Trenberth, K. E. 1997, *Bull. Am. Meteorol. Soc.* 78,
    197, doi:10.1175/1520-0477(1997)078<0197:EAGMEB>2.0.CO;2 (Tables 3 and
    4, as read for `radiative-transfer.md`).
19. Kim, D., Ramanathan, V. 2008, *J. Geophys. Res.* 113, D02203,
    doi:10.1029/2007JD008434.
20. Kinne, S. 2019, *Tellus B* 71, 1623639,
    doi:10.1080/16000889.2019.1623639 (MACv2).
21. Kopparapu, R. K. et al. 2013, *ApJ* 765, 131,
    doi:10.1088/0004-637X/765/2/131.
22. Kozakis, T., Mendonça, J. M., Buchhave, L. A. 2022, *A&A* 665, A156,
    doi:10.1051/0004-6361/202244164, arXiv:2208.09415.
23. NASA Ozone Watch, "What is a Dobson Unit?" and "Ozone facts",
    <https://ozonewatch.gsfc.nasa.gov/> (read 2026-11-25).
24. Pincus, R., Forster, P. M., Stevens, B. 2016, *Geosci. Model Dev.* 9,
    3447, doi:10.5194/gmd-9-3447-2016 (the RFMIP-IRF input file,
    UColorado-RFMIP-1-2 v20190401, through
    `crates/science/data/rfmip-longwave.tsv`: its weights and ozone).
25. Rugheimer, S., Kaltenegger, L., Zsom, A., Segura, A., Sasselov, D.
    2013, *Astrobiology* 13, 251, doi:10.1089/ast.2012.0888,
    arXiv:1212.2638.
26. Rugheimer, S., Kaltenegger, L., Segura, A., Linsky, J., Mohanty, S.
    2015a, *ApJ* 809, 57, doi:10.1088/0004-637X/809/1/57,
    arXiv:1506.07202.
27. Rugheimer, S., Segura, A., Kaltenegger, L., Sasselov, D. 2015b, *ApJ*
    806, 137, doi:10.1088/0004-637X/806/1/137, arXiv:1506.07200.
28. Schmidt, G. A., Ruedy, R. A., Miller, R. L., Lacis, A. A. 2010, *J.
    Geophys. Res.* 115, D20106, doi:10.1029/2010JD014287 (Table 1).
29. Segura, A. et al. 2005, *Astrobiology* 5, 706,
    doi:10.1089/ast.2005.5.706, arXiv:astro-ph/0510224.
30. Serdyuchenko, A., Gorshelev, V., Weber, M., Chehade, W., Burrows, J. P.
    2014, *Atmos. Meas. Tech.* 7, 625, doi:10.5194/amt-7-625-2014 (data:
    `serdyuchenkogorshelev5digits.dat`, IUP Bremen,
    <https://www.iup.uni-bremen.de/gruppen/molspec/databases/referencespectra/o3spectra2011/index.html>,
    SHA-256 `4dfbf021…f0ce7092`; the page states no licence).
31. Way, M. J. et al. 2017, *ApJS* 231, 12, doi:10.3847/1538-4365/aa7a06.
32. WMO 2014, *Scientific Assessment of Ozone Depletion: 2014*, chapter 2.
33. Yu, H. et al. 2006, *Atmos. Chem. Phys.* 6, 613,
    doi:10.5194/acp-6-613-2006.
34. Zender, C. S. 1999, *J. Geophys. Res.* 104, 24471,
    doi:10.1029/1999JD900797 (abstract).

## See also

- [How does a planet's air set its outgoing heat and its albedo?](radiative-transfer.md)
- [Planet atmospheres, climate and surface](planet-atmospheres.md)
