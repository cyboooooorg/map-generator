# Planet atmospheres, climate and surface (part 2)

Part 2 of the physical planet model (issue #423) derives what a planet's
interior does not fix: whether it keeps its envelope, its tectonic
regime, atmosphere, climate, liquid and life, and reads the surface
classes off them. The sections follow the order of the derivation, from
the XUV fluence to the classes, and end with a census of drawn systems.
The interiors are in [planet-interiors.md](planet-interiors.md).

## XUV fluence

`science::xuv::history` reads one star's high-energy history once;
`History::exposure` then gives the XUV flux a planet receives today and
the XUV energy per unit area it has received over the star's age, both as
multiples of the star's present bolometric flux at the planet, and
`History::integrated_between` the energy between two ages. It is the
budget that drives photoevaporation. The same history serves the Lyman α
line (`LYMAN_ALPHA`), which photolyses methane. The sources were checked
in the study `docs/superpowers/studies/2026-11-21-xuv-history.md`. Most
sections after this one describe laws the rewrite has ported; a section,
or a part of one, that still describes only the `legacy-final` planet
model says so at its head.

**The Sun.** Ribas et al. 2005 (ApJ 622, 680, doi:10.1086/427977, Table 5)
measure the Sun's XUV flux (1 to 1180 Å) at 1 au against its age from five
solar analogues aged 0.1 to 6.7 Gyr: `F = 29.7 τ^-1.23` erg s⁻¹ cm⁻², τ in
Gyr, and `F = 19.2 τ^-0.72` for Lyman α (their eq. 2, "preliminary").
That is a power law in absolute flux, while the Sun's bolometric
luminosity rose by 40 % since its zero-age main sequence (ZAMS). So the
band luminosity is a share of the star's ZAMS luminosity: 5.220e-4 for
the XUV while saturated (1.043e-4 for Lyman α), which makes the 1 M☉,
[Fe/H] 0 track of the stellar tables follow Ribas et al.'s fit at every
age, within 0.2 %. The `legacy-final` code took 3.71e-4 of the present
luminosity: exact for the Sun, but for a star whose luminosity changed
more or less than the Sun's at its age, the history scaled with today's
luminosity instead of its ZAMS one.

**Saturation.** The share holds for `t_sat`, a labelled calibration
interpolated in log-log through three anchors, not a published relation:

| Star mass | `t_sat` | Anchor |
| --- | --- | --- |
| 1 M☉ | 0.1 Gyr | Jackson, Davis & Wheatley 2012 (MNRAS 422, 2024, Table 2): `log τ_sat = 7.84` (70 Myr) for the B−V bin that holds the Sun, 10^7.8 to 10^8.3 yr over FGK stars; 0.1 Gyr is where Ribas et al.'s fit starts |
| 0.5 M☉ | 0.2 Gyr | Johnstone et al. 2021 (A&A 649, A96, doi:10.1051/0004-6361/202038407): slow and fast rotator tracks "almost identical until 200 Myr", read as the end of saturation |
| 0.25 M☉ | 2 Gyr | the same, "2 Gyr" |

Between the anchors `t_sat` goes as `M^-1` above 0.5 M☉ and `M^-3.3`
below, extended past the ends: 4.2 Gyr at 0.2 M☉, 42 Gyr at 0.1 M☉,
saturated all its life. Then the band luminosity decays as Ribas et al.'s
power of age. One saturated share serves every convective star: the
saturated X-ray share is about flat with spectral type (Wright et al.
2011, ApJ 743, 48, `log R_X = -3.13`).

**Stars without a corona.** A star at or above 7200 K has no convective
envelope (Gray & Nagel 1989, the limit the legacy star activity used),
hence no dynamo and no coronal XUV: A stars show no X-rays of their own
(Schröder & Schmitt 2007), B stars about `L_X/L_bol ≈ 1e-7` from wind
shocks. `history` reads the star's effective temperature along its track
and counts the XUV only at the ages below the limit: a 1.6 M☉ star born
hotter gains its corona as it cools. The decay runs on the star's age, so
such a star starts its corona at the decayed level, while a star above
the Kraft break has not spun down: its XUV is a lower bound. The Lyman α
line is chromospheric, and photospheric in hot stars: it is not cut, and
an A or B star gets the solar law, a lower bound too.

**Before the ZAMS** `science::stellar::main_sequence` gives no values
(the star's age must lie on its main sequence, as every drawn star's
does): the star is taken at its ZAMS temperature, and the band at its
saturated share of the ZAMS luminosity, from age 0. A contracting star is
brighter (0.08 M☉ is 11 times its ZAMS luminosity at 0.05 Gyr in Baraffe
et al. 2015), so this is a lower bound, large for late M dwarfs, whose
ZAMS comes after 1 Gyr.

Calibration targets: the Sun of the tables follows Ribas et al.'s fit
from 0.1 to 6.7 Gyr within 0.2 %; Earth's fluence over 4.567 Gyr is
`EARTH_XUV_FLUENCE` = 5.64e15 J/m², the fit integrated (held at its
0.1 Gyr value before), and today's flux 4.6 mW/m²; Lyman α today is
about 3.9e11 photons cm⁻² s⁻¹ (Ribas et al.).

Where it departs from the science: the share is the Sun's for every
convective star, while Jackson et al. measure the saturated X-ray share of
early F stars about 10 times below the Sun's; the spread from the initial
rotation (saturation from about 6 to 230 Myr at 1 M☉, Tu et al. 2015) is
not drawn; the larger Lyman α share of an M dwarf's light, the
photospheric EUV and Lyman α of hot stars and the brighter contracting
star before the ZAMS are not modelled; the orbit is taken as it is today.

## Envelope escape

`planet::escape` removes the hydrogen and helium a planet loses to the
star's XUV light and, round a host without a corona, to its
Balmer-continuum light ([below](#balmer-continuum-escape-study-72)). It is the energy-limited escape of Owen & Wu 2017
(doi:10.3847/1538-4357/aa890a, eq. 19, after Lecavelier des Etangs 2007
and Erkaev et al. 2007), integrated over the age, with the Roche-lobe
factor `K` of Erkaev et al. 2007 (since engine 53, below):

```text
ΔM = η π R³ F / (G M K)
```

with `F` the XUV fluence in J/m² (the relative fluence times
`EARTH_XUV_FLUENCE`), `R` the planet's radius with its envelope, `M`
its mass and `η = 0.1`, the constant efficiency Owen & Wu adopt ("of
order 0.1 for low-mass planets", section 2.2, read; the paper's `Ṁ = η π R³
L_HE / (4 π a² G M)` is the same law, integrated here over the fluence).
The efficiency is defined "as if the high-energy photons are
intersected by a cross-section πR_p²" (Owen & Wu 2017, footnote 6),
the convention of every energy-limited rate read in [study
69](https://github.com/cyboooooorg/map-generator/wiki/69-escape-of-giants-and-naked-cores)
(§ 1.1) but Owen & Schlichting 2024's, whose rate carries a factor 1/4:
the law has no 1/4 and is not 4 times too strong (#702). The
efficiency really falls for deep potential wells (their eq. 31, `η = 0.1 (v_esc
/ 15 km/s)^-2`, which their own footnote says is "only suitable in a narrow
range of parameter space"); the
model ignores that: a dense giant loses next to nothing at `η = 0.1`
already, and a puffy one runs away whatever the efficiency (below). `energy_limited_loss_kg` gives `ΔM`; the water loss of the next
section reuses it.

Salz et al. 2016's efficiency against the potential `φ = G M / R`
(A&A 585, L2, arXiv:1511.09348, eq. 6: `log η_eva = −0.50 − 0.44 (log φ
− 12.0)` up to 13.11, then steeper, no wind from 13.6) is not applied
([study 75](https://github.com/cyboooooorg/map-generator/wiki/75-escape-against-the-desert-and-the-valley),
#1151). It was fitted at present-day fluxes (`F_XUV` 10^2.8 to 10^5.2
erg cm⁻² s⁻¹, its Table A.1), whereas young stars give most of the
fluence, and above 10⁴ to 10⁵ erg cm⁻² s⁻¹ the efficiency of low-gravity
planets falls with the flux, "largely independent of φp" (Caldiroli et
al. 2022, abstract); its `η_eva` goes with an absorbing radius `β`
(eq. 4) that needs the flux of the moment, which the fluence does not
give; Owen & Wu 2017 (§ 4.5) decline it for young, active stars. Its
fits start at `log φ` 12.0, above a rocky planet's (11.8 for the
Earth), and are for hydrogen-helium thermospheres, not steam. Measured
on the drawn population (study 75, § 3), Salz's `η_eva` at `β` = 1
moves the valley's centre at 10 d from 1.70 to 1.84 R⊕, but flattens
its slope from −0.15 to −0.07 (observed −0.11 ± 0.02 round hosts of 0.5
to 1.4 M☉, Petigura et al. 2022, Table 3) and fills it.

A tier-3 test (`crates/regression/tests/escape_census.rs`) keeps that
census in check: at most 3 % of the drawn planets of 0.5 to 1.4 M☉ hosts
within 30 d inside the desert of Castro-González et al. 2024 (0.1 %
observed; 2.23 % drawn), a valley slope from −0.25 to −0.03 and a
centre at 10 d from 1.60 to 1.95 R⊕ (−0.16 and 1.70 drawn). Calibration:
the bounds are the user's choice of 2026-12-10 around the measured
values and Petigura et al.'s; no published tolerance compares a
simulated population with the valley or the desert (study 75, "Searched
and not found").

**Roche-lobe factor (study 69, engine 53).** The gas only has to be
lifted to the planet's Roche lobe, beyond which it is no longer bound to
the planet, not to infinity: Erkaev et al. 2007 (A&A 472, 329,
arXiv:astro-ph/0612729, read) divide the energy-limited rate by the
share `K` of the binding energy `G M / R` left between the surface and
the lobe (their eq. 13), with

```text
K = (ξ − 1)² (2ξ + 1) / (2ξ³) = 1 − 3/(2ξ) + 1/(2ξ³)      (eq. 11)
ξ = r_Rl / R,   r_Rl ≈ a (M / 3 M⋆)^(1/3)                   (eq. 5)
```

`a` the semi-major axis and `M⋆` the star's mass. Owen & Jackson 2012
(eq. 1) and Salz et al. 2016 (eq. 2) use the same `K`; Owen & Wu 2017
and Owen & Schlichting 2024 leave it out. It
is valid for `a ≫ r_Rl > R` and `M⋆ ≫ M` (Erkaev § 2, eq. 7), so for
`ξ > 1`; `K` tends to 1 far from the star. Its effect (study 69, § 1.2,
round 1 M☉): `K` is 0.48 to 0.87 at 0.03 to 0.05 AU for the Neptunes and
giants of its table, so the loss there rises by 1.2 to 2 times. Far
out it is small: a 5 M⊕ mini-Neptune of about 2.15 R⊕ (1 % envelope)
at 0.5 AU round 1 M☉ has `ξ` = 93 and `K` = 0.984, a loss 1.6 % higher
(worked here, eqs. 5 and 11). The law is
`science::escape::{roche_lobe_ratio, roche_factor}`; the system engine
records `K` as `planet.envelope.roche-factor` (and, for the steam of the
next section, `planet.water.roche-factor`), from the radius and mass the
loss is taken at, the semi-major axis and the host star's mass.

With several stars, the lobe is taken round the host star alone, the
primary, whose mass sets the orbit's period: Erkaev's lobe is that of a
planet and one star (§ 2), and the system draw lights a planet by its
host alone for now; no rate read sums the masses of several stars.

A planet filling its Roche lobe (`ξ ≤ 1`) is outside eq. 11's domain.
Erkaev et al. say what holds there: "at the Roche lobe and above it a
planetary atmosphere is not bound to its planet by gravitational forces
and can freely escape" (§ 1), and their potential difference (eq. 8)
falls to zero at `ξ = 1`. The model reads `K = 0` there: under any XUV
or Balmer light the loss is unbounded, capped by the envelope (or the
steam), so the planet loses it all. Under neither it loses nothing: the
overflow itself is not modelled (study 69, § 1.4: Kurokawa & Nakamoto
2014 follow it after runaway escape; Owen & Lai 2018 find it does not
happen for hot Jupiters at realistic rates). The placement keeps a gas
giant (the planet model's `Body::Giant`) out of that case: its Roche
floor (12.6 h `(ρ / 1 g cm⁻³)^-½`, Rappaport et al. 2013, `ξ` = 1.69
whatever the density), read on the giant as it formed, before the
boil-off and the escape, and doubled, puts its formed `ξ` at 3.39 or
more (#1151). Until system engine 62 the floor read the
kept body: a giant drawn at 0.14 to 0.5 d, inside its own Roche limit,
passed as the bare core `K = 0` left of it, and these cores made most
of the drawn planets inside the hot-Neptune desert (study 75, § 3).
Any other body, ice giants included (the user's decision of
2026-12-10), keeps the floor of the body kept: a sub-Neptune whose
envelope fills its lobe loses it through `K = 0` and leaves its rocky
core, as ultra-short-period planets "might be the exposed rocky cores of
'gas dwarfs'" (Winn et al. 2018). Read on the formed body, the floor
refused lava worlds of 1.7 to 3.6 M⊕ that had formed with 6 to 19 % of
H/He at 0.68 to 0.86 d (study 75, § 5). A giant's radius after the
boil-off can still be larger than the formed one's, and a smaller body
is held off the floor of its kept core only, so a trial may read
`ξ ≤ 1`: its envelope is then lost through `K = 0`.

Limitations: the orbit is taken as circular at its semi-major axis (the
paper's `d`); the factor applies at the radius before the loss, like the
rest of the law; the table of Erkaev et al. (Table 1) is not used as a
check of `K` beyond OGLE-TR-111b (5.8 planetary radii, 0.74): its `K` of
HD 209458 b, 0.47, is not eq. 11 at its own ratio 3.9 (0.62, as the
exact Roche potential of their eq. 1 gives), nor are those of
OGLE-TR-56b, OGLE-TR-132b, OGLE-TR-10, OGLE-TR-113b (0.57 against
0.594 at its ratio 3.6) and TrES-1 (0.67 against 0.698 at 4.9, a ratio
its listed parameters do not give: they give 2.9). The tests check eq. 11 at
whole ratios, the ratios of OGLE-TR-111b and HD 209458 b and the factor
of OGLE-TR-111b.

The rewrite ports the law to `science::escape::energy_limited_loss`
(typed radius, mass, fluence in J/m² and Roche-lobe factor `K`,
uncapped), with `EFFICIENCY`,
`MIN_ENVELOPE` and `WATER_PER_HYDROGEN`, the 9 kg of water per kg of
hydrogen of the next section. The system engine's step is
`system::planet::escape::escaped`: it reads the star's XUV and Balmer history, applies
the law to the body the boil-off left (next section) and returns the trial
before and after the loss (the water step below needs the first), each
value with its cause node.

`envelope_after_escape` caps the loss at the envelope, lowers the mass by
what is lost, and sets the envelope to zero once it falls under 0.1 % of
the mass (`MIN_ENVELOPE`): what is left is a thin atmosphere, not a
hydrogen shell. The 0.1 % is a calibration: Owen & Wu 2017 start their
envelopes at 1 % or more (`X_min = 0.01`, section 3.3) and find the planets
that keep one near 1 %, with no threshold under which it counts as gone, and no
other paper read gives one ([study
21](https://github.com/cyboooooorg/map-generator/wiki/21-escape-outgassing-audit)).
The radius is the one before the loss, an upper bound.

**Giants that run away (study 62).** A giant keeps its structure through
the escape: one the escape brings under 30 M⊕ is still read in the giant
tables at its kept mass and heavy-element mass, not in the
mini-Neptune's, which stop at an envelope of 0.20 (issue #1045). A close
giant puffier than 0.1 g/cm³ loses its whole envelope: "planets puffier
than ∼ 0.1 g cm−3 experience a runaway mass loss caused by adiabatic
radius expansion as the gas layer is stripped away" (Thorngren, Lee &
Lopez 2023, abstract; their Fig. 3: "Runaway mass loss rapidly strips
low-density planets down to their cores"). The edge holds "Even at a low
η=0.01" (§ 3.1), so it does not hang on `η`. Kurokawa & Nakamoto 2014
find the same split: "heavier planets remain as hot Jupiters, while
smaller planets completely evaporate leaving naked core". The test reads
the kept mass at the radius before the loss, the escape's own upper
bound, and is made only when the floor above has not already dropped the
envelope (`science::escape::runs_away`, `RUNAWAY_DENSITY`). It applies
from 100 F⊕, the flux at 0.1 AU round the Sun, the farthest of
Thorngren et al.'s orbits (0.03 to 0.1 AU round stars of 0.8 to
1.2 M☉, `RUNAWAY_MIN_FLUX`); closer in, where the paper models nothing
inside 0.03 AU, the test still applies, the paper finding "Short-period,
low-density planets are particularly susceptible to runaway mass loss"
(the user's decision of 2026-12-07). Without the bound, a far, young
giant read at a few hundredths of a g/cm³ would be stripped by a loss of
a few grams. Owen & Lai 2018 disagree: with lower loss rates, "catastrophic
run-away mass-loss does not happen for close-in hot Jupiters" (§ 3.1),
and planets "with X > 1 and a core mass of 10 M⊕" (over 20 M⊕) resist
photoevaporation; but their lower-mass models "ignore any possible
additional radius inflation mechanism", which "could increase their
radii ... making photoevaporation more effective" (§ 2), while Thorngren
et al. model that inflation. The rule follows Thorngren et al. The single step is a known
departure: both papers integrate the mass, the radius and the entropy
together, the radius growing as the mass falls; no source gives the
error of a single step
([study 62](https://github.com/cyboooooorg/map-generator/wiki/62-giants-below-the-giant-mass)).
`planet_model` then derives the interior again from what is left, and
records `xuv_fluence` and `envelope_lost`, the share of the initial
envelope lost. Nothing is tuned to the radius valley's position; the
census of the valley is measured at the end of part 2.

**Metal-rich giants after the escape (study 73, engine 55).** The escape
takes gas, not heavy elements, so a giant it strips without running away
ends richer in heavy elements than the draw allows at its kept mass,
which it bounds to the tables' cores. Fortney et al. 2007's tables, read
at the kept mass with the drawn heavy-element mass as the core, have no
row for a core of 50 to 100 M⊕ under 129.15 M⊕ nor of 25 to 50 M⊕ under
59.95 M⊕, and refused such giants: the placement dropped them, and an
asked slot failed its system (issue #1166). Such a giant is now read at
the largest core the tables cover at its mass, its radius multiplied by
Baraffe, Chabrier & Barman 2008's ratio between its heavy-element
fraction and the capped core's (their tracks reach a fraction of 0.9). A
giant stripped to 120.1 M⊕ round a 76.5 M⊕ core at 12 900 F⊕ comes out
0.718 R_J, against 0.869 with a 50 M⊕ core. Above a fraction of 0.9
(under 10 % of gas) it is still refused. Such planets are observed:
HD 149026 b, with M sin i = 0.36 M_J round a ~67 M⊕ core at 0.042 AU
(Sato et al. 2005, abstract), and the planets of Thorngren et al. 2016
with fractions of 0.39 to 0.92. The join, its two calibrations and what
was searched are in [What are planets made
of?](planet-interiors.md#giants-and-the-metallic-hydrogen-boundary) and
[Wiki study
73](https://github.com/cyboooooorg/map-generator/wiki/73-metal-rich-giants-after-escape).

**Remnant cores (study 69 § 3, engine 54).** Hébrard et al. 2004 call
"the residual central core of former hot Jupiters" a "Chthonian" planet,
and Lecavelier des Etangs 2007 (§ 6) "an evaporation remnant (also named
a 'chthonian' planet; …)"; Armstrong et al. 2020 name TOI-849 b "a remnant
planetary core". All three define it by its history; no paper read gives
an envelope share that makes one, and no classification read has a class
for it. The model records it as a tag beside the class, which reads what
the planet is now (a rocky kind, a lava world, a super-Earth):
`planet.remnant-core` (`PlanetState::remnant_core`) is true for a planet
formed a giant or an ice giant (a mini-Neptune of at least 10 M⊕,
`MINI_NEPTUNE_MAX_MASS`, read on the drawn mass as the class reads it)
that the boil-off and the escape (its loss, its floor or the runaway
above) left without an envelope (under `MIN_ENVELOPE`). It derives from
the drawn mass and the envelope fraction kept after the escape, and is
recorded, false, for every other planet. A definition on the model's
state, with no new number. A mini-Neptune under 10 M⊕ stripped to its
core is not one: the sources speak of former giants and Neptunes. Every
loss counts, the boil-off's too (the user's decision of 2026-12-09): the
sources define the core by the envelope it had, and the boil-off can
leave a hot ice giant under the floor (Tang et al. 2024 keep 0.04 % of a
13 M⊕ core's envelope at 1 000 F⊕) or bring it under 10 M⊕ before the
escape strips it, hence the drawn mass. A remnant core of a Jupiter's mass,
like TOI-849 b's progenitor, needs collisions or a tidal disruption that
the model does not have; it comes from the runaway of puffy giants and
the boil-off and loss of Neptunes at the desert's lower edge. The tag is apart from a
super-Mercury (#498), a composition: one planet can be both.

Calibration targets: a 5 M⊕ planet with a 1 % envelope at 0.05 AU round
the Sun is stripped and its radius falls under 1.8 R⊕ (with a 2 %
envelope it is stripped at 0.05 AU and keeps about a third of it at
0.1 AU, where the fluence of before Ribas et al.'s normalisation, 2.7
times higher, stripped it); Jupiter at
0.05 AU keeps over 99 % of its envelope; 5 M⊕ with 1 % at 0.5 AU keeps at
least half; Earth, Uranus and Neptune are unchanged.

### Balmer-continuum escape (study 72)

A star at or above 7 200 K (`DYNAMO_LIMIT`, Gray & Nagel 1989) has no
corona, hence no XUV light in the model, but sends a large share of its
light between the Lyman limit, 912 Å, and the Balmer limit, 3646 Å.
García Muñoz & Schneider 2019 (ApJL 884, L43, arXiv:1910.00267) show
that this light, absorbed by hydrogen excited to `n = 2` in a hot
thermosphere, drives the escape of ultra-hot Jupiters such as KELT-9 b;
Giacalone et al. 2022 (ApJL 935, L10, arXiv:2208.06396, § 5) find it
could strip HD 56414 b, a Neptune of an A star. Since engine 59 (#701,
[study
72](https://github.com/cyboooooorg/map-generator/wiki/72-near-ultraviolet-escape-around-hot-stars),
decided by the user on 2026-12-09) the envelope loses, on top of the XUV
loss,

```text
ΔM_Balmer = η_NUV π R³ F_BaC / (G M K)
```

the energy-limited form of Owen & Wu 2017 (eq. 19) with the same
Roche-lobe factor `K` (García Muñoz & Schneider's boundary is at L1,
Fossati et al. 2018 use `K` too), on the Balmer-continuum fluence
`F_BaC`, at `η_NUV = 4.4e-5` (`science::escape::{balmer_loss,
BALMER_EFFICIENCY}`). The sum is then capped, floored and tested for the
runaway as above.

- **Band** (`Definition:`): 912 Å ≤ λ < 3646 Å, the Lyman and Balmer
  limits (García Muñoz & Schneider 2019, § 1; Giacalone et al. 2022,
  § 5).
- **When.** Only while the host has no corona (`science::xuv::has_corona`
  false): the XUV band is zero then, so the two never act at the same
  time. A star that cools through 7 200 K counts its Balmer light until
  then. Round cooler stars there is no Balmer term: for HD 209458 b
  García Muñoz & Schneider find the difference "is moderate" (§ 4).
- **The share of the light.** `crates/science/data/balmer-share.tsv`
  gives `∫ F_λ dλ` over the band divided by `σ T_eff⁴`, on the PHOENIX
  (to 12 000 K, Husser et al. 2013) and ATLAS9 (13 000 to 27 000 K,
  Castelli & Kurucz 2003) spectra of the shortwave's stellar table, at
  [Fe/H] −1 to +0.5, interpolated linearly and held at the edges
  (`science::radiation::starlight::balmer_share`; how it was made and
  checked: `crates/science/data/SPECTRA.md`, "The Balmer share"). At
  [Fe/H] 0 it is 0.13 at 7 200 K, 0.22 at 8 500 K, 0.37 at 10 000 K,
  0.54 at 12 000 K and 0.92 at 27 000 K; a black body overstates it by a
  third at 8 500 K (0.296), the Balmer jump.
- **The fluence.** `science::xuv::History::balmer` integrates the share
  times the luminosity over the present one along the star's track, over
  the ages without a corona (trapezoids on 64 intervals; before the
  ZAMS, the ZAMS values from age 0, as for the XUV), in Gyr of the
  present bolometric flux; the system draw records it as
  `system.draw.balmer-flux` and `system.draw.balmer-fluence`
  (`StellarSource::balmer`), and `planet.envelope.lost` cites it through
  `planet.balmer-fluence`, the sum over the stars.
- **Not for steam nor air.** The steam of a runaway greenhouse and the
  atmosphere escape stay XUV-only: the mechanism is the absorption by
  excited hydrogen in a H/He thermosphere, and no paper read applies it
  to steam. The boil-off (bolometric, before) and the runaway of puffy
  giants (total flux) are unchanged, except that the runaway is tested
  whenever the loss is positive, XUV or Balmer, so a puffy giant round a
  host without a corona now reaches it through its Balmer light.

#### Calibration of the Balmer efficiency

No paper gives a law or an efficiency for this escape, so `η_NUV` is a
calibration. It is fitted on Giacalone et al. 2022, § 5: HD 56414 b
(their Table 1: star 1.89 M☉, 8 500 K, 14.39 L☉; planet 3.71 R⊕, 8 M⊕,
a = 0.229 AU), with "a core-to-envelope mass fraction of∼10%", "could
lose an over a third of its atmospheric mass over 1 Gyr": at least
0.8/3 M⊕ per Gyr, 5.05e10 g/s. With the table's own Balmer share at
8 500 K, 0.2192 (interpolated between 8 400 and 8 600 K), and `K` =
0.936 (`ξ` = 23.5), that gives `η_NUV` ≥ 4.43e-5 (4.42e-5 with the 0.220
first read), a lower bound, of which 4.4e-5 is the rounding to two
digits (the user's decision). At 8 600 K, the `T_eff` of the PHOENIX
spectrum Giacalone et al. actually ran, the share is 0.227 and the bound
4.3e-5. Their Fig. 4 reads ten times as much (2.7 M⊕/Gyr), which the
paper does not resolve. The check: at that efficiency KELT-9 b
(Wyttenbach et al. 2020, arXiv:2004.13733, Table 1: 2.44 M_J, 1.783 R_J,
0.0346 AU; `K` = 0.445 from the Roche filling 0.39 of Zhang et al. 2026,
arXiv:2606.23899), with García Muñoz & Schneider's own Balmer flux,
2.9e7 erg s⁻¹ cm⁻² at 1 AU (§ 1, computed for 10 200 K, not the model's
table at 9 600 K, which gives about 0.6 to 0.66 of it, 10^13.5 g/s, still
in the span),
loses 5e13 g/s, 35 % of its mass per Gyr, within the measured
10^12.8±0.3 (LTE) to 10^14.3 (NLTE) g/s of Wyttenbach et al. 2020 and
above Zhang et al.'s "∼8% of its total mass in 1 Gyr". Both are tests
(`science::escape` tests `hd_56414_b_loses_a_third_of_its_envelope_in_a_gyr`
and `kelt_9_b_loses_within_wyttenbachs_span`; the first reproduces the
fitted datum, the second guards an order of magnitude only). Measured on
KELT-9 b alone, `η_NUV` spans 8.7e-7 to 1.7e-4 (study 72, § 3); HD 56414 b
gives a lower bound only. Whether it
follows the escape parameter `φ`, as the XUV efficiency does in Salz et
al. 2016, is #1151.

What was searched and not found:

- A loss law, scaling or efficiency for Balmer-driven (near-ultraviolet)
  escape: not in García Muñoz & Schneider 2019, Fossati et al. 2018,
  Giacalone et al. 2022, Mitani et al. 2021, Giacalone & Dressing 2024
  (arXiv:2411.13363, qualitative, § 7.2), Wyttenbach et al. 2020, Yan et
  al. 2021, Fossati et al. 2021 (arXiv:2106.11263), Zhang et al. 2026;
  nor in a web search of 2020-2026 population studies.
- A Balmer-continuum share of the bolometric light against `T_eff`: not
  tabulated in any paper read (Fossati et al. 2018 tabulate four stars,
  in bands that stop at 3000 Å); hence the table computed from the
  spectra.
- The rates of García Muñoz & Schneider's Fig. 4: plot only, not read
  off.

Domain: hosts above 7 200 K, anchored at 8 500 K (HD 56414) and 9 600 K
(KELT-9); hotter hosts are an extrapolation of the efficiency, the share
being tabulated to 27 000 K. Fossati et al. 2018 put the drop of A
stars' XUV near 8 250 K, not 7 200 K: between the two the model gives
these stars the Balmer term and no XUV, though their 7 400 K star emits
more XUV than the Sun at the same distance (#1165).

### Boil-off and core-powered mass loss (study 30)

Before the XUV law above, a nebular envelope loses what the star's
bolometric light boils off. Two losses are driven by that light, not
the XUV, so they act round a host without a corona too (an A star). This
section is the study of issue #697
([study 30](https://github.com/cyboooooorg/map-generator/wiki/30-core-powered-loss-audit))
and the law the rewrite implements from it:
`science::escape::boil_off_ceiling`, chained by
`system::planet::boil_off::boiled_off`.

**Model.** When the disc goes, a young planet that fills its Bondi
sphere loses its outer layers as an isothermal Parker wind, cools and
shrinks to about a tenth of the Bondi radius within about a million
years: the *boil-off* (Owen & Wu 2016; Ginzburg, Schlichting & Sari
2016). What is left can keep losing gas for gigayears, lifted by the
heat of the core and the envelope: *core-powered mass loss* (Ginzburg,
Schlichting & Sari 2018; Gupta & Schlichting 2019, 2020). The rate is
the smaller of an energy-limited and a Bondi-limited one (Gupta &
Schlichting 2019, eqs. 5, 6 and 8):

```text
Ṁ_E = L / (g R_c)
Ṁ_B = 4π R_s² c_s ρ_rcb exp(−G M_p / (c_s² R_rcb)),   R_s = G M_p / (2 c_s²)
L   = 64π σ T_eq⁴ R'_B / (3 κ ρ_rcb),   R'_B = ((γ−1)/γ) G M_c µ / (k_B T_eq)
```

with `c_s = (k_B T_eq / µ)^(1/2)`, `κ` the opacity at the
radiative-convective boundary (Freedman et al. 2008, 500 to 2 000 K) and
`T_eq` the zero-albedo equilibrium temperature. Integrated over the age,
it puts the largest stripped core at `R ∝ P^(−1/9)`, the radius valley's
slope (study 30 reproduces it: −0.110 from 8 to 64 days round the Sun).

The two are one outflow, bolometrically heated above the
radiative-convective boundary, with different starting states (Owen &
Schlichting 2024, § 2). Tang, Fortney & Murray-Clay 2024 run both in one
evolution model with a self-consistent start, and find that after the
boil-off the core-powered stage removes at most 0.1 % of the H/He mass
fraction over 3 Gyr, against about 10 % in the boil-off (abstract and
§ 3.5). Their Table 2, the largest H/He fraction a planet keeps after the
boil-off, whatever it started with below 20 %:

| Flux (F⊕) | 1.5 M⊕ | 2.4 | 3.6 | 5.5 | 8.5 | 13 | 20 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | 1.18 % | 3.38 % | 8.62 % | − | − | − | − |
| 3 | 0.49 % | 1.79 % | 4.93 % | 14.64 %\*\* | − | − | − |
| 10 | 0.14 % | 0.77 % | 2.56 % | 8.85 % | − | − | − |
| 30 | 0.02 % | 0.25 % | 1.17 % | 4.44 % | 16.75 %\*\* | − | − |
| 100 | 2 × 10⁻⁶\* | 0.03 % | 0.30 % | 1.67 % | 7.21 % | 23.49 %\*\* | − |
| 300 | 0 | 6 × 10⁻⁶\* | 0.04 % | 0.53 % | 3.14 % | 11.13 %\*\* | − |
| 1000 | 0 | 0 | 4 × 10⁻⁶\* | 0.04 % | 0.73 % | 4.04 % | 13.50 %\*\* |

"−" is "zero or very slight mass loss". The starred values (\*:
2 × 10⁻⁶, 6 × 10⁻⁶ and 4 × 10⁻⁶) are planets that lost the whole
envelope, the value a radiative layer alone. The double-starred ones
(\*\*, above 10 %) were started from a larger envelope than the
default 10 % to find the largest one kept. Photoevaporation "should
start right after boil-off around 1 Myr" (Tang et al. 2024, § 3.3).

**The law.** One bolometric law, then the XUV law, never two
bolometric ones (the same outflow would be counted twice): Gupta &
Schlichting's slow loss is not added on top of the ceiling.

1. `science::escape::boil_off_ceiling(core_mass, flux)`: Table 2,
   bilinear in `log M_c` and `log F` of `log f`, so it reads the table's
   cells back exactly:

   ```text
   log c = Σ w_ij log f_ij,   w bilinear in (log M_c, log F)
   ```

2. In the chain (`system::planet::bare::formed`), after the body is
   formed on its drawn envelope `f` and before `escaped`: when `f > c`
   the fraction left is `c`, the mass `M_c / (1 − c)`, and the body is
   built again. The ceiling (`planet.envelope.boil-off-ceiling`, from the
   mass without the envelope and the bolometric flux), the fraction left
   (`planet.envelope.after-boil-off`), the mass left
   (`planet.mass.after-boil-off`) and the envelope boiled off
   (`planet.envelope.boiled-off`) are recorded with their causes; when
   `f ≤ c` nothing is recorded. The planet carries the envelope boiled
   off (`envelope_boiled`) next to the one the XUV escape took
   (`envelope_lost`), so that an explanation reaches both. Only a
   mini-Neptune is read: not from 30 M⊕ (`GAS_GIANT_MIN_MASS`; the
   grid ends at a 20 M⊕ core and is extended above, see below; the
   giants are #497).
3. Then the XUV escape and `MIN_ENVELOPE` (kept at 1e-3), as above, on
   what is left.

The core mass is the mass without the envelope; the flux is the present
bolometric flux of all stars, the only one the timeline holds (the
boil-off happens about 1 Myr after the disc, before the ZAMS the stellar
tracks start at; #700 tracks the flux at disc dispersal). The
alternative, Gupta & Schlichting 2020's evolution over the age in place
of the ceiling, strips the same reference planets and gives the share of
super-Earths growing with age that the ceiling lacks, but starts from a
state Tang et al. show overestimates the later loss, and its rates are
disputed by orders of magnitude (Misener et al. 2025; Modirrousta-Galian
& Korenaga 2026).

**Calibration.** Two values no source gives, searched in study 30 (no
published ceiling off Tang et al.'s grid, no value for their "−"):

- The off-grid extension (`science::escape`'s `log_log_read`, study 30's
  new calibration 1): off the grid (below 1.5 M⊕, below 1 F⊕, above
  20 M⊕ or 1 000 F⊕), the end segment of each axis is extended in log-log
  from the grid's edge, as `science::xuv`'s saturation. The physics fixes
  the direction (lighter and hotter planets lose more, Owen & Wu 2016,
  conclusion 5), not the slope. Off both axes at once the two axis
  extensions add, without the bilinear cross term: a corner rule chosen
  at review (2026-11-25), part of this calibration and not a new one.
  Since ice giants reach 30 M⊕ (#1108, Wiki study 64), their cores of 20
  to about 27 M⊕ read the extension above 20 M⊕ too.
  With the cross term, which grows with both distances, a 0.3 M⊕ core
  would be given back 3.6 % of envelope at 3 000 F⊕ (and a 0.2 M⊕ core
  1.9 % at 2 300 F⊕), next to a cell (1.5 to 2.4 M⊕, 300 to 1 000 F⊕)
  that keeps nothing at its four corners; without it, the ceiling there
  stays at the corner's 1e-7. Clamping at the edges instead changes none
  of the 22 reference outcomes; it keeps more on Earth (1.18 % against
  0.48 %) and on ref 8's hot Neptunes (2.6 % and 7.3 % against 0.28 %
  and 2.6 %).
- `NO_BOIL_OFF`: a "−" cell reads 0.20, the highest envelope drawn below
  30 M⊕ (Lopez & Fortney 2014's last column): a ceiling there never cuts
  a draw.

`NOTHING_LEFT`: a "0" cell reads 1e-7, a definition: every neighbour is
under `MIN_ENVELOPE` (the starred cells are 2 to 6 × 10⁻⁶), so the value
decides nothing. A ceiling read above one is one.

**Validation** (study 30, derived from the table; the tests of
`science::escape` and `system::planet::boil_off` check each line):

- The 32 numeric cells of Table 2 read back to 1e-12; the 14 "−" cells
  are at least 0.20; the 3 "0" cells and the three starred ones are under
  `MIN_ENVELOPE`. Wherever the ceiling lies between 1e-5 and 0.15, it
  falls with the flux and rises with the core mass, on and off the grid.
- The largest core the ceiling strips (under `MIN_ENVELOPE`) is 1.37 M⊕
  at 10 F⊕, 2.02 M⊕ at 30 F⊕, 2.97 M⊕ at 100 F⊕ and 6.31 M⊕ at
  1 000 F⊕: with `R ∝ M^(1/4)` (Lopez & Fortney 2014, eq. 1),
  `R ∝ F^0.081` from 30 to 1 000 F⊕.
  Measured: `α = 0.069 (+0.019/−0.023)` (Berger et al. 2023,
  arXiv:2302.00009), 0.08
  predicted for core-powered loss (Rogers et al. 2021). Round one star,
  −0.108 in period against −0.09 (+0.02/−0.04) (Van Eylen et al. 2018)
  and −0.10 ± 0.03 (Petigura et al. 2022, abstract). The line sits at 1.1 R⊕
  (10 F⊕) to 1.6 R⊕ (1 000 F⊕), under the observed valley (about 1.9 R⊕
  at 10 days): the boil-off "cannot by itself form a pronounced radius
  gap", the XUV law adds to it.
- Earth (1 M⊕, 1 F⊕): ceiling 0.48 %, so a nebular envelope above it is
  trimmed but not removed; Earth's bareness comes from capturing little
  (Lammer et al. 2014), not from this law. In the chain, an Earth at
  1 au with Lammer et al.'s largest envelope, 2.5 %, keeps 0.40 % after
  the boil-off and the XUV escape (2.29 % before the boil-off was
  chained).
- HD 56414 b, a Neptune of an 8 500 K A star at 274 F⊕ (Giacalone et al.
  2022), keeps 2.6 % at 8 M⊕ and 13 % at 14 M⊕: consistent with its
  existence. With Lopez & Fortney 2014's envelopes at 420 Myr, the
  ceiling's envelope reaches its 3.71 ± 0.20 R⊕ from a core of about
  10 M⊕ (3.74 R⊕), 5.1 R⊕ at 14 M⊕ and 3.1 R⊕ at 8 M⊕: the law puts its
  core in the upper half of Giacalone et al.'s range. The test checks
  both ends: the 8 M⊕ core is not above 3.91 R⊕, the 14 M⊕ core not
  below 3.51 R⊕.
- A planet of an A star without XUV, a 1.92 M⊕ core with 2.74 % at
  802 F⊕ (ref 8 d), is rocky after the chain; before the boil-off was
  chained it kept its 2.74 %.
- The reference systems: four placements lose their envelope, ref 6 c, d
  and ref 8 d, e (cores of 0.57 to 3.7 M⊕ at 228 to 802 F⊕ round A
  stars, envelopes of 0.1 to 3.9 %, ceilings under 2e-5); ref 8's hot
  Neptunes and ref 7's earth-like planet keep theirs. (Measured before
  system engine 48: since #1100 ref 8's host is an F star of 1.59 M☉.)

**Limitations.** Tang et al.'s grid is for rocky cores round a Sun-like
star at constant flux; icy cores are more fragile, and the model reads
the mass without the envelope, water included, as the rocky core. Tang
et al. do not say whether their fraction is of the planet's mass or of
the core's; the model reads it as of the planet's (the mass left is
`M_c / (1 − c)`). Next to the "−" cells the calibration sits under a
published value (13 M⊕: "−" at 30 F⊕, 23.49 % at 100 F⊕), so in the
cell from 8.5 to 13 M⊕ and 30 to 100 F⊕ the ceiling rises with the
flux for cores from 12.15 to 13 M⊕, against the physics' direction. It
is lowest there at 12.15 M⊕ and 30 F⊕, 0.194, where it trims a 20 %
draw by about 2.8 % of itself; the flux where it reaches 0.20 depends
on the core (about 40 F⊕ at 12.5 M⊕, 32 F⊕ at 12.8 M⊕; under about
12.2 M⊕ it stays under 0.20 up to 100 F⊕). The present flux stands for
the flux at disc dispersal. The near-ultraviolet escape of hot stars
(Balmer-driven, García Muñoz & Schneider 2019), which strips Neptunes of
A stars within 0.1 AU (Giacalone et al. 2022), is a separate channel,
after the boil-off ([Balmer-continuum
escape](#balmer-continuum-escape-study-72), #701). The energy-limited rate of Owen & Schlichting 2024 (eq. 17)
divides the XUV law by 4, in another convention for `η`: see the
efficiency's convention in "Envelope escape" above; #702 is closed as a
convention, not a bug.

## Runaway greenhouse, water kept and tectonic regime

`planet::regime::water` and `planet::regime::regime` (called by
`planet_model`).

**Runaway.** A planet whose insolation exceeds the runaway limit of
`star::habitable_fluxes` (Kopparapu et al. 2014,
doi:10.1088/2041-8205/787/2/L29, for a 1 M⊕ planet) cannot keep liquid
water: the oceans sit in the air as vapour. The mass correction of that
paper is not applied (not checked). There the XUV splits the water and
the hydrogen escapes at the energy-limited rate of the previous section
(Owen & Wu 2017), 9 kg of water for each kg of hydrogen:
`kept = max(0, water - 9 H lost)` (`regime::steam`). Without a runaway
the planet keeps its water. `oceans` counts it in units of 1.4e21 kg (a
definition: Earth's ocean is 1.332e9 km³, Charette & Smith 2010,
doi:10.5670/oceanog.2010.51, Table 1, which is 1.37e21 kg at the usual 1027
kg/m³, a density not read here; the unit is rounded up). The climate can find a
runaway this limit misses: when a wet surface
has no balance under the moist limit (its absorbed light and internal
heat exceed what its moist column sends out, `climate::boils`), the
ocean is steam and the chain derives the body again from
`regime::steam`; the water its escape leaves condenses again only if it
has a wet balance of its own (see
[the chain](#the-chain-and-the-surface-classes)). `Water::boiled`
records such a boil rather than the insolation limit: with `runaway`,
the steam or dry air that stands; without, the leftover that condensed
again. In a runaway all the water kept is steam in
the air: `Water::kept_kg` is what escape to space leaves of it, and the
air's H₂O is that water's weight.

The water escape took leaves the planet's mass too (#513,
`planet::after_steam`): `PlanetModel.inputs` holds the mass less that
water, the water share of what is left, and the envelope and volatiles
at the same mass (their shares grow). The layers, gravity and internal
heat are derived again from it before the steam pass runs, so the
climate's column sees the lighter body. That pass's own escape (the
cosmic shoreline and the non-thermal loss, below) then takes more of
the steam: the mass and the layers are derived once more from the water
it kept (`Water::kept_kg`, what the card shows), without running the
climate again, so the mass, the water card and both cause trees agree;
the heat stays the one the climate ran on, and the explanation finds
that body again from the water the pass started with
(`explain::surface_inputs`). `PlanetModel.before_steam`
keeps the inputs from before the runaway, when escape took water: the
request's formation is
read from them, and `drawn_mass_earth` stays the mass drawn. The cause
tree shows the mass from the mass formed and the water kept, with the
water formed and the water lost.

The rewrite splits this section in two. `system::planet::water::water`
sums the runaway greenhouse over every light source (#592: the threshold is
`science::habitable::runaway_flux` at each star's effective temperature,
`OCEAN_MASS` the ocean's unit), takes the steam's loss from
`science::escape::energy_limited_loss`, with the Roche-lobe factor of
the envelope escape (engine 53), and records the water kept;
`after_steam` derives the lighter body again. `system::planet::regime::regime`
reads `science::tectonics::{HEAT_PIPE_ONSET_FLUX, PLATES_MIN_MASS}`. Neither
recomputes a value to explain it: the cause tree is the computation's.

**Asked temperate archetypes (#1066).** Legacy chose the `ocean-world`
band, 0.9 to 1.1 F⊕, inside the Sun's runaway edge, 1.107 F⊕. The
rewrite draws its host's metallicity and age, and `super-earth` takes any
M, K or G host, so the host's limit can fall inside the band (0.925 F⊕
for a 3,143 K M dwarf, 1.040 F⊕ for a 1 M☉ star at 5,236 K): drawn past
it, the asked planet became a runaway. Both bands are now cut at the
limit, `Band::BelowRunaway` and, for `super-earth`, `Band::Dry`, which
also raises its low end to the flux at the host's ice line (#1065)
(`system::archetype`): their top is cut at
`runaway_flux` of the host's effective temperature, divided by the mean
flux factor of the archetype's widest eccentricity (0.05), so that the
orbit's mean flux stays at or under the limit. `planet::water` makes a
planet a runaway when `Σ S_i / runaway_flux(Teff_i) > 1` over its
sources; a flux at the limit gives 1, not a runaway, so the rule never
fires on the draw. The flux is log-uniform in
`[low, min(high, cap)]`, and the super-Earth's in
`[max(low, L / a_ice²), min(high, cap)]`; a band the cap leaves empty spends every try,
and the request is refused with `NoRoom`. The cap reads the host alone,
the planet's only source for now, and the 1 M⊕ limit: a light ocean
world can still boil below it in its own climate (see *Boiling and the
steam envelope of the rewrite*), as `ocean-world` seed 13 did (engine
46: 5.7 m/s², 0.976 of the limit), until the limit depends on the
planet's mass (#596); since engine 52 that try is spent and another
drawn (#1134). The other way, a heavy `super-earth` (2.5 to 6 M⊕)
needs more flux to run away: Kopparapu et al. (2014, Table 1) put the
5 M⊕ limit at 1.188 times the Sun's flux against 1.107 at 1 M⊕, so the
cap sits up to about 7 % below that planet's own limit, pending #596.

**Regime.** A labelled calibration, since the literature disagrees on the
mass dependence (see [plate tectonics](plate-tectonics.md)):

- heat pipe above 1 W/m² of internal heat (`HEAT_PIPE_ONSET_FLUX`, the
  regime's onset; `HEAT_PIPE_FLUX` before issue #670), a calibration:
  no paper sets a threshold. Io is the heat-pipe body of today, carrying about
  2.5 W/m², some 40 times Earth's mean (Moore & Webb 2013, "Heat-pipe
  Earth", doi:10.1038/nature12473, from Veeder et al. 2004; checked);
  Lainey et al. 2009 (doi:10.1038/nature08108) measure
  Io's tidal dissipation from its orbit, with 2.24 ± 0.45 W/m² as the legacy
  had it; the paper was reached only through its abstract, which gives
  k2/Q (0.015 ± 0.003), not a heat, so that figure is derived from it, not
  printed there. 1 W/m² keeps Io a heat pipe even at the low end of
  that range;
- plates from 0.3 M⊕ (`geology::PLATES_MIN_MASS_EARTH`, shared with the
  generator; the app's choice, the geometric mean of Mars's 0.107 M⊕ and
  Venus's 0.815 M⊕, `√(0.107 × 0.815) = 0.295`, where Foley, Bercovici &
  Landuyt 2012 favour larger planets and Korenaga 2010 finds size does not
  matter) when liquid water is kept, never in a runaway (its steam
  does not weaken the lithosphere);
- episodic when the mass allows plates but the water is gone or is steam
  (Venus);
- stagnant otherwise (Mars, Mercury, the Moon).

Calibration targets: Earth keeps 0.9 to 1.1 oceans and has plates; Venus
is in runaway, loses even an Earth ocean and is episodic; Mars and
Mercury are stagnant; Io with 1e14 W of tidal heat is a heat pipe, and
still is with 7.5e13 W (1.79 W/m², derived from the low end of Lainey et
al.'s k2/Q, not printed there); a dry 5 M⊕ planet outside the runaway has
no plates.

### Surface water

Legacy drew a planet's ocean directly (Earth's `water_fraction` was
2.3e-4, its ocean). The rewrite draws the **bulk** water, the ocean plus
the water bound in the mantle (log-uniform from 1e-5 to 1e-2 inside the
ice line; Earth's is 2700 ppm, Marty 2012, the reference of the share,
not the centre of the draw). The ocean is then a share of
it (#663, `system::planet::water::surface_water`, node
`planet.water.surface`):

```text
surface = s · w (1 - f) M      for a dry planet, its water in the mantle
surface = its water layer      for a water world (or its water beyond the laws)
s = ω_o / ω_⊕ = 2.3e-4 / 2.7e-3 = 0.085   (SURFACE_WATER_SHARE)
```

A water world's water is a layer of its structure, not hydrated rock
([planet interiors](planet-interiors.md), "Water inside the ice line"):
all of it is at its surface, and its node (`planet.water-layer-mass` or
`planet.water-beyond-law`) is the surface water as it is. The runaway's
steam is the surface water: `min(9 H, surface)` is lost, the mantle's
water stays, and the mass after the steam is `M - (surface - kept)`
(`after_steam`). A boil the climate forces (`water::boiled`) loses the
same steam as the light's (one `steam_lost`) and derives `runaway` and
`boiled` from the boil loop's verdict; a leftover that condenses back
(`water::recondensed`) keeps the inventory and is no longer a runaway. The
regime, the seafloor's hold on the outgassing
(`released_under_ocean`) and the air's water read the water kept of the
surface water, never the bulk.

**Calibration.** `science::habitable::SURFACE_WATER_SHARE` is a
`Calibration:`, the decision of #663 (option A of
[study 22](https://github.com/cyboooooorg/map-generator/wiki/22-surface-water)):
Earth's ocean as a share of its mass, $\omega_o = 2.3 \times 10^{-4}$
(Cowan & Abbot 2014, Table 1; 1.37e21 kg, the ocean alone, without the
0.19 ocean of the continental crust, Korenaga et al. 2017, §2a), over
Earth's bulk water, 2700 ppm (Marty 2012, arXiv author copy, p. 18:
2700 ± 1350 ppm,
"10 ± 5 ocean masses"). The same share for every mass and regime. Both
numbers are `Source:` constants; the ratio is computed from them.
Searched and not found (study 22): a measured or modelled surface share
for any planet other than Earth with plates; a stagnant-lid water
outgassing law as a function of mass (Dorn et al. 2018 is for CO₂, Tosi
et al. 2017 for 1 M⊕ only); a share for heat-pipe or episodic planets.

**Validation.** A planet drawn at Earth's 2700 ppm gets 0.98 ocean
(units of 1.4e21 kg; the ocean's 1.37e21 kg exactly), the 0.9 to 1.1 of
the targets above, and keeps plates; Venus given that water runs away and
loses it; the reference Earth's air keeps 0.51 bar of N₂.

**What the draw gives.** The draw is not centred on Earth: a dry 1 M⊕
planet, its bulk water log-uniform from 1e-5 to 1e-2, keeps 0.004 to 3.6
oceans at its surface, a median of about 0.12, and about 19 % of them
hold at least one ocean ($w \ge 2.75 \times 10^{-3}$). Legacy drew the
ocean itself, $10^{U(-4, -2.7)}$ of the mass: 0.43 to 8.5 oceans, a
median of about 1.9. The median dry planet is some sixteen times drier
at its surface than legacy's; the user confirmed this choice, the share
and the draw as they are, on 2026-11-23.

**Limitations.** The share rides on Marty's large bulk: other budgets
give Earth 0.07 to about 0.6 (Ohtani 2021's small budget of 1 to 4
oceans, Korenaga et al. 2017's mantle of 0.56 to 1.3 oceans). A stagnant
lid outgasses less (about 0.02 to 0.05, derived from Tosi et al. 2017),
and the share changes over a planet's life as the mantle degasses and
regasses: both are #665, with the keyframes of T4. Whether a runaway
outgasses more of its mantle than the share is left open.

## Core and dynamo

`planet::core::core` (called by `planet_model`) gives the
state of the iron core (`none`, `liquid` or `frozen`), whether a dynamo
runs and the surface equatorial dipole field in µT. It is a parametrised
thermal history in the style of Stevenson, Spohn & Schubert 1983
(doi:10.1016/0019-1035(83)90241-5) and Driscoll & Barnes 2015
(doi:10.1089/ast.2015.1325), cut down to one cooling time per body, and
a calibration: the targets below are the test. The constants of Stevenson et
al. 1983 could not
be reached (paywalled), so none of them is checked against that paper ([study
21](https://github.com/cyboooooorg/map-generator/wiki/21-escape-outgassing-audit)).
The present regime is taken for the whole
history.

The rewrite ports the law to `science::dynamo`: `cooling_time`,
`core_phase` (the regime enters as `plates`, true under plate tectonics),
which gives the dynamo's kind (`Thermal`, which wins under plates when an
inner core grows, or `Compositional`), `rms_field` (the paper's eq. 2 with
the efficiency `F` as an argument) and `surface_field`, which takes that
kind. The system engine's core step (`system`, `planet/core.rs`) reads the
iron shells of a rocky planet's structure and records the cooling time, the
state, whether a dynamo runs and the field, each with its causes. The dipole share
is the four factors below (`DYNAMO_EFFICIENCY`, `DIPOLE_OVER_FIELD`,
`RMS_TO_EQUATORIAL`, `DIPOLE_REMAINDER`); the deep one stays
`DEEP_DIPOLE_SHARE`, on the field taken with `F = 1`.

**Cooling time.** The core's excess heat leaves across the mantle above
it, so it decays as `e^(-t/τ)` with

```text
τ = ρ_core c r_core d / (3 k Nu)
```

where `d = R - r_core` is the mantle's thickness, `c = 840 J/(kg K)` (Earth's
core, printed in Christensen, Holzwarth & Reiners 2009) and `k = 4 W/(m K)` (a
calibration of the order of the mantle's value: Stevenson et al. 1983 were not
reached). The legacy set the calibrated `τ` thresholds below and the Nusselt
numbers with `c = 800` and its own interior. With 840 and the system engine's
structure, `τ` is 4.88 Gyr for Earth (plates), 20.9 for Venus (episodic), 9.98
for Mars, 3.18 for Mercury and 1.58 for a rocky body of the Moon's mass and 2 %
core (all three under a lid), about a fifth longer than the legacy's for
Earth and Mars: two of the three thresholds were refitted on their targets (below),
the Nusselt numbers kept. `Nu` is the convective speed-up by regime: 50 for plates,
10 for episodic, 5 for a
stagnant lid or a heat pipe (calibrations on the bodies of the table below:
Earth's inner core, Venus without a dynamo, Mars, Mercury and the Moon). The
three levers:

- the core's size: a big core holds its heat longer;
- the mantle's thickness: Mercury's thin mantle lets its core cool about
  four times faster than Mars's, which is why Mercury grows an inner
  core today and Mars does not yet;
- the regime: plates cool the core ten times faster than a lid.

Sulphur (`Volatiles::s`) is not used: it would lower the core's liquidus
and delay every phase (Stevenson et al. 1983), but no target needs it.

**Phases.** Under plates the core-mantle heat flux stays above the
adiabat and a thermal dynamo runs until the core freezes (Nimmo &
Stevenson 2000, doi:10.1029/1999JE001216). Under a lid:

| Phase | From | Dynamo |
|---|---|---|
| Thermal | 0 | dipolar |
| Flux below the adiabat | 0.055 τ | none |
| Inner core growing | 0.82 τ | deep, compositional |
| Frozen | 2.25 τ | none |

**Calibration of the thresholds.** Each threshold is a share of `τ` fitted
on one body, checked with the cooling times above (`c = 840`):

- `THERMAL_DYNAMO_END` 0.055 (legacy 0.075): Mars's dynamo ends at 0.549 Gyr,
  4.02 Ga ago, inside the 4.0 to 4.1 Ga of Lillis et al. 2013; the legacy
  value ended it at 0.74 Gyr (3.82 Ga ago), only within Mittelholz et al.
  2020's late field.
- `INNER_CORE_START` 0.82 (legacy 1.0): Earth's inner core starts at
  4.00 Gyr, 0.57 Ga ago (Bono et al. 2019: 565 Ma), Mercury's at 2.61 Gyr,
  Mars's and Venus's after today; the legacy value started Earth's at
  4.88 Gyr, after today.
- `CORE_FROZEN` 2.25 (the legacy's, kept): the Moon's core freezes at
  3.55 Gyr, 1.02 Ga ago, inside the 1 to 2.5 Ga window of Tikoo et al. 2017
  (near its recent edge), Mercury's at 7.16 Gyr. Its target holds, so it
  was not refitted.

What was searched is in study 21, part 4; no paper gives these thresholds
for a lumped law of this form. The system engine's test
`the_phases_meet_their_calibration_targets` checks the three targets.

**Field.** The heat flux out of the core is
`q = ρ c r_core ΔT₀ e^(-t/τ) / (3τ)`, with `ΔT₀ = 2800 K` set so that
Earth's core loses about 10 TW today, the middle of the 5 to 15 TW of Lay,
Hernlund & Buffett 2008 (doi:10.1038/ngeo.2007.44) and Nimmo 2015, both reached
only as quoted by other papers. The energy-flux scaling of Christensen 2010
(doi:10.1007/s11214-009-9553-2) gives the rms field in the core,
`B² / 2µ₀ = 0.63 ρ^(1/3) q^(2/3)` (efficiency and ohmic share taken as
1), with the prefactor 0.63 of a dipolar dynamo (Christensen, Holzwarth
& Reiners 2009, doi:10.1038/nature07626, p. 168, "the constant of
proportionality as c = 0.63"; a multipolar
one has 0.23, Christensen 2010, section 3.4). The paper's own form,
`B² / 2µ₀ = c f_ohm ρ^(1/3) (F q)^(2/3)`, carries an efficiency `F`, 0.52 for
Earth's core with a constant flux (0.27 with none at the top, p. 168), so the
field goes as `F^(1/3)` = 0.80. The dipole share of a dynamo driven from the
top of the core is the product of four factors:

- `F^(1/3)` = 0.804 (`Source:` Christensen et al. 2009);
- the dipole's share of the internal field, 1/7 = 0.143: "we find a typical
  ratio B/B_dip of around seven for dynamos with an Earth-like magnetic power
  spectrum" (same paper, pp. 168-169, the paragraph on the planetary data;
  `Source:`);
- 1/√2 = 0.707, from the rms of a dipole over a sphere to its equatorial value
  (`Definition:`; the paper's 0.26 mT for Earth's core is the rms:
  `0.26 mT × (3480 / 6371)³ / √2` = 30.0 µT);
- a remainder of 0.82, a calibration fitted on Earth's 30 µT surface dipole
  so that the product is the 0.067 the legacy used: `0.067 / (0.804 × 0.143 ×
  0.707)` = 0.825. It holds what the legacy simplifies (the core's heat flow
  against the paper's reference flux, the ohmic share).

Using `F` itself instead of `F^(1/3)` would give 0.90, which is not the
paper's law. The deep dynamo under a stably stratified top, whose field is
multipolar and screened (Christensen 2006, doi:10.1038/nature05342), keeps
one calibration, 3e-4, on Mercury's dipole: the same paper says its scaling
law is "either hard to test or not applicable" at Mercury (a slow rotator
that may be non-dipolar, below a stably stratified layer), so `F`, 1/7 and
`c = 0.63` do not carry over. The factor `(r_core / R)³` carries the field to
the surface.

Calibration targets, with the regimes of the previous section:

| Body | Age | Result | Observed |
|---|---|---|---|
| Earth | 4.567 Gyr | dynamo, 28 µT, core heat flow 11.6 TW; inner core from 4.0 Gyr | about 30 µT (the surface field runs 25 to 60 µT); inner core about 0.5 Gyr old (Bono et al. 2019: 565 Ma; older, to about 1 Ga, in other work: not reached) |
| Mercury | 4.567 Gyr | deep dynamo, 0.25 µT | about 0.2 µT (Anderson et al. 2011, doi:10.1126/science.1211001, p. 1861: dipole moment 195 ± 10 nT R_M³, offset about 0.2 R_M north; read) |
| Mars | 0.3 Gyr | dynamo, 12 µT | magnetised old crust |
| Mars | 4.567 Gyr | liquid core, no dynamo (ends at 0.55 Gyr) | none since 4.0 to 4.1 Ga (Lillis et al. 2013); a late field near 3.7 Ga from one crater (Mittelholz et al. 2020); both reached as abstracts only |
| Venus | 4.567 Gyr | liquid core, no dynamo (ends near 1.15 Gyr) | none |
| Moon | 4.567 Gyr | frozen core (at 3.55 Gyr), no dynamo | dynamo from 4.25 to at least 3.56 Ga, weak (about 5 µT) at 1 to 2.5 Ga (Weiss & Tikoo 2014; Tikoo et al. 2017; abstracts as quoted) |

The Moon's core is in fact still partly molten (Weber et al. 2011); the
model freezes it, which only matters for its state, not its dynamo.

## Volatile inventory at formation

`planet::inputs` gives a body the volatiles it starts with, in kg per kg
of planet, from its mass in rock and iron (`refractory`) and in ice
(`water`); the draw scatters each by a log-normal factor. They are the
`Volatiles` that `outgassed` (below) brings to the air. The rule is placed
here, with the part that uses it, rather than in
[planet-interiors.md](planet-interiors.md), which stops at the layers.

```text
co2 = 1e-4 refractory + 0.12 water        n2  = 2e-6 refractory + 1.4e-3 water
s   = 2.5e-4 refractory (1 - cmf)         ch4 = 7e-3 water,  nh3 = 7e-3 water
```

`co2` and `n2` are masses of CO₂ and N₂, `s` of sulphur (SO₂ is twice it),
and `cmf` is the core mass fraction (the core keeps its sulphur). In the
rewrite the ice's N₂ term counts only for ice that formed under 30 K
(`traps_nitrogen`, see *Titan's nitrogen*): around the Sun, beyond
21.3 au. Each is
multiplied by `10^N(0, 0.3)` (`VOLATILE_SPREAD_DEX`). The rewrite ports
the rule without its scatter to `science::volatiles::inventory`, on the
masses of rock and iron, of silicate and of ice (`VOLATILE_SPREAD` is the
spread the engine draws), called on the composition before any steam loss, and the
engine draws the scatter once per body from its own sub-seed
(`Drawn::volatiles`), so adding a draw never moves another. The
rewrite gives a stripped mini-Neptune the volatiles of its whole formed
composition, the condensed planet it kept, where legacy gave too few:
it multiplied the shares per kg of the formed planet, envelope included,
by the mass the escape left, taking the envelope off twice.

An asked archetype may set the factor on a gas's rule in place of its
scatter, an input of `log10` the factor (legacy's `InputOverrides`,
#695), and the present air it aims at (#1079, Wiki study 74): the
archetype describes the body today, so the chain searches backwards for
the birth inventory that gives it. `earth-like` sets 1 on N₂ and NH₃,
the rule itself, and aims at Earth's N₂, 0.746 bar by weight (_Earth's
N₂ target_ below, the NASA Earth Fact Sheet's 78.08 % by volume of
Trenberth & Smith 2005's dry air); its CO₂ is drawn. `mars-like` starts
from 0.4 on CO₂ and 0.3 on N₂, legacy's calibration, and aims at Mars's
6.36 mbar (NASA Mars Fact Sheet); `venus-like` starts from 1 on both and
aims at Venus's 92 bar (NASA Venus Fact Sheet). `titan-like` starts from
1 on N₂, NH₃ and CH₄ and aims at Titan's 1.467 bar (Huygens HASI,
Fulchignoni et al. 2005; #1441, Wiki study 103). `ocean-world`, which no
body resembles, draws its volatiles. Legacy's `earth-like` set 0.7 on
NH₃, fitted so that its air reached Earth's 1.013 bar (US Standard
Atmosphere 1976) with an ice ammonia of 0.01 kg/kg. Their product, 7e-3,
is the value `ICE_NH3` now takes on its own from the comets (Biver et
al. 2022), so the rewrite keeps the rule at 1; 0.7 on top would lower
Earth's N₂ to 0.657 bar. The rewrite keeps legacy's ammonia, not its
calibrated air: its ice carries no N₂ at 1 au (`traps_nitrogen`).

The search runs the chain, reads the present air and, when it misses a
target by more than 1 %, scales the factors the target moves together
(CO₂ and N₂ for Mars's and Venus's pressure, NH₃ for Titan's, N₂ alone
for Earth's N₂) and runs again from the trace it started on, at most
three runs: a proportional step after the first, the secant through the
last two in log–log after that. Study 74 found the present air
proportional to the factors for Mars, Venus and Earth's N₂, so one step
lands; a response that is not proportional is left to the secant. The
1 % and the three runs are calibrations: study 74 chose them, the target
defining the archetype, so the tolerance is numerical (Mars's seasons
swing its pressure from 4.0 to 8.7 mbar about its annual mean); no
source gives a tolerance for an archetype. Each target's outcome,
`planet.archetype.target.*` (`reached` or `unreachable`), is published
in the state from its goal (`planet.archetype.goal.*`) and the present
value, and a scaled factor is derived from its goal instead of an input.
Earth's CO₂ cannot be reached: the carbonate thermostat sets the present
CO₂ whatever the inventory, 0.18 to 17 times Earth's weight today (420
ppm) on seeds 1 to 16 (#1168; system engine 117), so its target moves no factor and is
recorded unreachable. On seeds 1 to 16 the search gives Mars 6.35 to
6.39 mbar (4.1 to 29 before) and Venus 91.7 to 92.8 bar (28 to 188
drawn); Earth's N₂, 0.7458 bar, already lay within 1 %. Titan's pressure
moves NH₃, not N₂: its nitrogen is the ammonia its interior decomposes,
its rock's N₂ 0.0045 bar, so 10 % on the N₂ factor moves the pressure by
0.03 %. On seeds 1 to 16 the asked Titan had 1.268 to 1.778 bar and now
has 1.464 to 1.470 bar, in two runs, with NH₃ factors of 0.825 to 1.152,
0.62 to 0.86 mole % of NH₃ relative to the water of its ice, inside the
typical abundances of about 0.5 to 1 % (Biver et al. 2022); since #1550,
1.464 to 1.469 bar with factors of 0.815 to 1.135. Departure:
the NH₃ is solved, not predicted, and the search costs one more chain
run. The search takes at most 1.33 times the NH₃ rule
(`AMMONIA_FACTOR_MAX`), the top of those typical abundances over the
0.75 % the rule takes: a calibration, not a measured maximum, the same
section of Biver et al. 2022 (§4.3.2) giving comets from less than 0.1
to 5 %. Without it, a system asked round a dim star, whose ultraviolet
strips the air, got factors no inventory has: 1.04 to 3.9 at 0.8 M☉, 54
to 119 at 0.5 M☉ on seeds 1 to 4. With it, round a star of about 0.8 M☉
or less some or all asked Titans keep less air and the pressure is
`unreachable` (at 0.8 M☉, seeds 2 to 4 of 1 to 4, at 0.51 to 1.42 bar).
One target is not a factor: the asked Titan's methane stock
(`planet.archetype.goal.methane`), solved backwards in the air (*Titan's
methane stock* below), with its own outcome
`planet.archetype.target.methane`.

The rewrite's ice is the **surface water** (`planet.water.surface`, see
[Surface water](#surface-water)): a dry planet's ocean, the surface share
of its bulk water, and a water world's whole water. It carries the
volatiles delivered with the water that is at the surface. Legacy fed
the ice term its drawn water, which was the ocean; the rewrite draws the
bulk water, ten times Earth's ocean, and fed the whole of it to the ice
term until #663, which raised the reference Earth's N₂ from 0.51 to
1.28 bar and its CO₂ from 52 to 173 bar. Reading the surface water
restores legacy's meaning: a port-fidelity fix, not a retune, and none
of the constants above moved.

**Rock.** The bulk silicate Earth, in Wang, Lineweaver & Ireland 2018
(doi:10.1016/j.icarus.2017.08.024, Table 1, a concordance of three
compilations), holds C 109 (+77/-39) ppm, N 2.01 (+1.42/-0.71) ppm and S
235 ± 38 ppm; the silicate is 0.675 of Earth's rock and iron.

- Sulphur: 250 ppm of the silicate (`ROCK_S`) is McDonough 2003's value
  (Treatise on Geochemistry 2.15, not reached; consistent with the
  235 ± 38 above).
- Nitrogen: 2e-6 per kg of rock and iron lies between the 1.4e-6 of that
  concordance and the 4.5e-6 of Johnson & Goldblatt 2015
  (doi:10.1016/j.earscirev.2015.05.006, abstract: 27 ± 16e18 kg in the
  silicate Earth, about seven times the air's 4e18 kg), a calibration
  inside the spread.
- Carbon: 1e-4 kg of CO₂ per kg is a calibration on Venus, whose 92 bar
  (radius and pressure as in Johnson & Goldblatt, section 3.1; mass not
  reread) is about 1e-4 of the planet once 95 % is outgassed, and not on
  the bulk silicate Earth, which holds 2.7 times more as CO₂ (109 ppm of
  carbon) and up to 500 ppm of carbon in Marty 2012's abstract
  (doi:10.1016/j.epsl.2011.10.040): the carbon that never degasses is
  inside the outgassed share below.

**Ice.** Per kg of water, by mass: CO₂ 12 %, N₂ 0.14 %, CH₄ 0.7 %, NH₃ 0.7 %
(`ICE_CO2` 0.12, `ICE_N2` 1.4e-3, `ICE_CH4` 7e-3, `ICE_NH3` 7e-3), that is 4.9,
0.09, 0.79 and 0.74 % of the moles of water. The legacy had 5, 0.1, 1 and 1 %
by mass, which mixed mass and mole ratios: comet abundances are printed in
moles of water, and the legacy's 5 % of CO₂ by mass is 2 % of the moles,
under the whole printed range. They are converted with M / 18 here.

Read: Biver et al. 2022 (*Comets III*, arXiv:2207.04800, Table 3, updated
from Dello Russo et al. 2016 and Rubin et al. 2019) print, as moles of
water: CO₂ 4 to 30 %, "typically 5 to 30 %" (AKARI); CH₄ 0.15 to 3 %,
"typical abundances ~0.8 %"; NH₃ 0.1 to 5 %, "typical ~0.5 to 1 %"; N₂ only
for 67P. Comet 67P's bulk ices (Rubin et al. 2019, doi:10.1093/mnras/stz2086,
Table 2) are 4.7 ± 1.4, 0.34 ± 0.07, 0.67 ± 0.20 and 0.089 ± 0.024 %
(CO₂, CH₄, NH₃, N₂), 11.5, 0.30, 0.71 and 0.14 % by mass.

- `ICE_CH4` is `Source:` the typical 0.8 mole % (0.71 % by mass).
- `ICE_NH3` is `Source:` the middle of the typical 0.5 to 1 % (0.75 mole %,
  0.71 % by mass, also 67P's).
- `ICE_CO2` is a `Calibration:`: no median is printed; 5 mole %, the low end
  of the AKARI range and 67P's 4.7, is 12 % by mass.
- `ICE_N2` is a `Calibration:` on 67P alone (0.089 mole %, 0.14 % by mass),
  the only comet with a measured N₂.

Mumma & Charnley 2011 (doi:10.1146/annurev-astro-081309-130811) could not be
reached beyond its abstract; the review the values were checked in is Biver et
al. ([study 21](https://github.com/cyboooooorg/map-generator/wiki/21-escape-outgassing-audit)).

**Spread.** 0.3 dex is of the order of the uncertainty on Earth's own
carbon and nitrogen budgets (-0.44/+0.23 dex for each in Wang et al.; the
two nitrogen budgets differ by 0.5 dex); nothing read sets a spread
between planets. A calibration.

The audit behind this section and the next ones is
[study 21](https://github.com/cyboooooorg/map-generator/wiki/21-escape-outgassing-audit).

## Atmosphere

`planet::atmosphere` (called by `planet_model`) gives the
partial pressures at the surface, in bar, of N₂, CO₂, H₂O, CH₄, NH₃, SO₂,
O₂ and Ar (`Gases`, with `total()`; the argon since study 29, see
*Argon (study 29)* below), in six steps, called in this order:
`outgassed`, `atmosphere`, `non_thermal_loss`, `methane_photolysis`,
`cold_trap`, `photochemistry`. The rewrite has so far `outgassed`, the
shoreline of `atmosphere`, the SO₂ wash-out, `methane_photolysis`,
`cold_trap` and `photochemistry` (with the icy bodies' CO₂ storage):
`system::planet::air::air` chains the outgassing (`science::outgassing`, the shares `MOBILE_SHARE`,
`LID_SHARE`, `RECYCLED_UNDER_PLATES`, `NITROGEN_RECYCLED_UNDER_PLATES`), the
cosmic shoreline (`science::escape::shoreline_kept`), the runaway's steam and
the wash-out (`science::outgassing::so2_kept`) on the pre-steam trial and
the post-steam body, then the photolysis, the icy bodies' CO₂ test, the cold
trap, the photochemistry and, for a giant's moon, the plasma loss (#559);
the climate is the solver's (2d-3a, see "The climate
solver of the rewrite" below), and the climate is solved again after
oxygenation (planet PR 2d-4, #659). The carbonate
thermostat of the climate takes Earth's CO₂ away afterwards, and life
adds the oxygen.

**Outgassing** (`outgassed`). Each volatile the planet holds (the
`Volatiles` of its inputs, kg per kg of planet) times its mass, times the
share its regime brings to the surface over its life, weighs
`P = m g / (4π R²)` on the surface. The shares are a calibration within
the picture of Kite, Manga & Gaidos 2009 (doi:10.1088/0004-637X/700/2/1732,
lids outgas less than plates; the paper gives no share, only that a lid melts
early and "die[s] young" and that melting is "necessary but insufficient" for
degassing, so 0.95 and 0.2 are calibrations):

| Regime | Share outgassed | Calibrated on |
|---|---|---|
| Plates | 0.95, of which subduction returns 79.65 % of the nitrogen (N₂ and NH₃) and 63 % of the rest | Earth's N₂ once its NH₃ is photolysed (Goldblatt et al. 2009, doi:10.1038/ngeo692: about 0.5 times the air's nitrogen in the crust and more than 1.4 times in the mantle; abstract only). Legacy fitted 80 % on 0.78 bar, a share by volume; by weight Earth's N₂ is 0.746 bar (*Earth's N₂ target*), and the share is refitted on that weight. Earth's N₂ in the chain, the outgassed N₂ plus what its photolysed NH₃ makes, is proportional to the share kept: 0.804 bar at 80 %, so 81.45 % (study 23); once Earth's ocean carried no N₂ ice (study 28) 81.45 % gave 0.6799 bar, so 1 − 0.1855 × 0.746 / 0.6799, kept to four digits, 79.65 %, gives 0.7458 bar (0.483 bar before the photochemistry). The 63 % has no source: Kelemen & Manning 2015 (doi:10.1073/pnas.1507889112, as quoted) find that "relatively little carbon" is recycled into the mantle, where older work put about half there, so it is high |
| Episodic lid | 0.95 | Venus's 90 bar of CO₂ |
| Heat pipe | 0.95 | none (Io) |
| Stagnant lid | 0.2 | Mars, Titan |

**Under a deep ocean** (`released_under_ocean`), only a share of that
reaches the air: `1 / (1 + (P_floor / 3.7 GPa)^4.1)`, with `P_floor` the
weight of the water kept on the seafloor, `m_water g / (4π R²)`. The
weight of a deep ocean curtails the decompression melting that outgasses
the mantle (Kite & Ford 2018, ApJ 864, 75, doi:10.3847/1538-4357/aad6e0,
for waterworlds of 10 to 1000 times Earth's water, whose pCO₂ often lands
between 0.2 and 20 bar; checked), high-pressure ice at its base seals the
rock (Noack et al. 2016, Icarus 277, 215, doi:10.1016/j.icarus.2016.05.009;
the paper was not read, its companion abstract gives no single pressure),
and the ices' own volatiles stay dissolved in the ocean or locked in
clathrates. The 3.7 GPa and the power 4.1 are calibrations with no source:
Earth's ocean (0.03 GPa) changes nothing, Titan (1.0 GPa in the model),
Ganymede (1.1 GPa) and Callisto let 98 % or more of their volatiles through
to the air (this released share is what passes through the water and
reaches the air, not what stays inside; the power 4 left Ganymede
97.9 %), and a 1 M⊕ planet of 30 % water lets out about
1e-3 of it, a few bar of CO₂ before the thermostat. Legacy set the half
point at 3 GPa, for a seafloor of 17 GPa under that planet; the rewrite's
interior makes it smaller (1.143 R⊕ against 1.187) and its seafloor
deeper (20.2 GPa), so the half point was retuned to keep the target:
`P½ = 20.2 GPa / 999^(1/4.1) = 3.74 GPa`, rounded to 3.7 GPa (the planet
then lets out 9.6e-4, Ganymede 99.3 %). A
runaway's steam weighs on the rock as its ocean did, so the share holds
in a runaway too; the steam itself is not held back, by this share or by
the regime's: it is the ocean, not a volatile of the mantle. The rewrite
ports the weight to `science::outgassing::column_pressure` and the share
to `released_under_ocean` (`SEAFLOOR_HALF_PRESSURE`, `SEAFLOOR_STEEPNESS`);
the regime's share is the constant the system picks, `MOBILE_SHARE` or
`LID_SHARE`.

A known departure: Kite & Ford (Fig. 5) find that a stagnant-lid planet
under a 3 GPa ocean does not melt at all, so 3 GPa is their full
shutoff, not a half point; the retuned half point, 3.7 GPa, sits further
past it than legacy's 3 GPa. A shutoff there (tried with
`1 - (P / 3 GPa)^5`) keeps the icy moons and Earth but leaves the
30 %-water planet no air at all, frozen at 257 K at 1 AU instead of an
ocean world: its air would have to come from the volatiles dissolved in
its ocean, which the model does not carry.

Sulphur comes up as SO₂, of which 5e-5 stays in the air (the rest ends in
the crust; Venus's SO₂ is lost to its surface rocks, Fegley & Prinn 1989,
doi:10.1038/337055a0, abstract: the share is not in it; a calibration on
Venus's
SO₂ below the clouds, 130 ± 50 ppmv, Marcq et al. 2008 as quoted by a later
paper, which the model's 115 ppm by volume sits inside, and washed out of a wet or
oxygen-rich air, see **Sulphur and
SO₂** below). Water is vapour only in a
runaway greenhouse, and then all that the runaway left
(`Water::kept_kg`); otherwise it is an ocean or ice, and the climate sets
its vapour. The escape of the cosmic shoreline (below) takes the same
share of the steam as of every gas, and the chain lowers
`Water::kept_kg` to what is left, so the water kept and the H₂O in the
air always agree.

**Escape** (`atmosphere`). The cosmic shoreline of Zahnle & Catling 2017
(ApJ 843, 122, doi:10.3847/1538-4357/aa7846) splits the bodies with and
without air by `I_XUV ∝ v_esc⁴` (the exponent is in their abstract; the fluence
is the cumulative XUV relative to Earth's, their eq. 26-27, read in full);
their line is "drawn by eye" on
their Fig. 1 and 2, and no equation, constant or crossing velocity appears in
the text, nor a width ("we do not know if the shoreline is broad or narrow",
section 10). Here the line is `I_line = (v_esc / 6.5 km/s)⁴`, in
units of Earth's XUV fluence (`xuv_fluence`), and the share of air kept
falls smoothly across it:

```text
kept = 1 / (1 + (s I / I_line)^6)
```

with `s = 2` for a body without a dynamo, whose upper air the stellar wind
strips (`UNMAGNETISED_ESCAPE`, a calibration with no source, tied to issue
#344), and for a giant's moon, dynamo or not (#658). The normalisation 6.5 km/s, the steepness 6 and `s` are calibrations on
the Solar System bodies ([study
21](https://github.com/cyboooooorg/map-generator/wiki/21-escape-outgassing-audit)):
the line passes close to Mars, as in the paper, Titan keeps a bar, and `s` is
small enough that Venus, which has no dynamo, keeps its air. Every gas is kept
in the same share. `escape_velocity_km_s` gives `sqrt(2 G M / R)`. The
rewrite ports both to `science::escape::{escape_velocity, shoreline_kept}`,
the fluence in J/m² divided by `EARTH_XUV_FLUENCE`, with
`SHORELINE_VELOCITY`, `SHORELINE_STEEPNESS` and `UNMAGNETISED_ESCAPE`;
the exponent 4 (`SHORELINE_EXPONENT`) is the paper's. The rewrite's
`v_esc` reads the whole mass (`Body::whole_mass`: the bulk mass plus a
water beyond the laws, which the bulk leaves out), as legacy read the
trial's mass, and the runaway's steam loss reads the same mass; both read
them through `Body::exposed` (an `Exposed`: the radius and the whole mass),
the bulk radius before the climate and the steam envelope's once the boil
loop has one (PR 2d).

**Non-thermal loss** (`non_thermal_loss`, after the shoreline, on the whole
stock, frosts to come included). *Legacy only: the rewrite has a loss of
its own (#559), "Plasma loss of a giant's moon" below.* A thin air is an atmosphere only if the body
supplies it faster than it loses it. Inside a giant's magnetosphere (a moon of a
host of 10 M⊕ to 13 Jupiter masses, the heaviest giant drawn,
`HOST_PLASMA_MAX_MASS_EARTH`, `LossContext.host`; a heavier host is the star
whose tides a planet's model reads), each molecule at the top of the air meets a
loss per m² that does not depend on how much air there is:

```text
L = (J N_exo + f Φ) t
J = 5e-7 s⁻¹ / d²                  photo-ionisation at d AU
N_exo = 2.5e18 m⁻²                 the exobase column, 1/σ
Φ = 1e13 m⁻² s⁻¹ (M / M_J)³ (a / 26.3 R_host)^-5.5, at most 2.2e14
f = U (2x + U) / (x + U)²          share fast enough to escape
```

- *Photo-ionisation.* The Sun ionises a molecule about every 2e6 s at
  1 AU (N₂ 3.5e-7, CO₂ 6e-7 s⁻¹ under the quiet Sun: Huebner, Keady &
  Lyon 1992, *Astrophys. Space Sci.* 195, 1; from memory, not checked;
  one order for every gas, `PHOTO_IONISATION_AT_1_AU_S`), scaled as
  `1/d²` with the distance of the body (of its planet) to its star. The
  ions made above the exobase, where a molecule leaves without a
  collision, are swept away by the giant's corotating field: Carlson
  1999 (*Science* 283, 820, doi:10.1126/science.283.5403.820) finds that
  photo-ionisation and Jupiter's field would remove Callisto's CO₂ in a
  few years (about four, from memory), so that it needs a steady supply.
  The exobase column is `1/σ` with the hard-sphere cross-section of N₂,
  O₂ and CO₂, about 4e-19 m² (`EXOBASE_COLUMN_M2`).
- *Plasma sputtering.* The giant's plasma knocks molecules off the moon's
  surface and air (`plasma_flux`). At Callisto's place (Jupiter's mass,
  26.3 Jupiter radii) it is 1e13 m⁻² s⁻¹ (`PLASMA_LOSS_AT_CALLISTO`).
  **Calibration** on Callisto's CO₂: the column the shoreline leaves it,
  about 0.05 bar (5.5e28 m⁻²) and up to 0.2 bar on the archetype's
  richest draws, must be gone within its age, since Callisto has only an
  exosphere. That is about fifty times the water ice Jupiter's ions
  sputter there: Callisto receives about 2e8 keV cm⁻² s⁻¹ of energetic
  ions (Cooper et al. 2001, *Icarus* 149, 133, doi:10.1006/icar.2000.6498,
  read through a secondary table, not checked), at about 0.1 molecule of
  ice per keV (Europa's 2e27 H₂O s⁻¹ over its 6e10 keV cm⁻² s⁻¹; Johnson
  et al. 2004, "Radiation effects on the surfaces of the Galilean
  satellites", in *Jupiter: The Planet, Satellites and Magnetosphere*,
  ch. 20; from memory, not checked), or 2e11 m⁻² s⁻¹. A CO₂ or N₂
  frost, bound less than water ice, sputters several times more per ion;
  the rest of the factor is the calibration's uncertainty. The flux falls
  with the distance in the giant's radii as `r^-5.5`, the fit through
  Cooper et al.'s energy fluxes at Europa (9.4 R_J, 6e10 keV cm⁻² s⁻¹),
  Ganymede (15.0, 5e9) and Callisto (26.3, 2e8)
  (`PLASMA_DISTANCE_EXPONENT`), and grows with the giant's mass as `M³`
  (`PLASMA_MASS_EXPONENT`, **calibration**, no source: Jupiter's dipole
  is about 20 times Saturn's for 3.3 times its mass; the cube keeps Titan
  losing at most 7 % of its N₂ over its age and Triton at most 4 % while
  Callisto loses all its CO₂; with a square, Triton, round a giant 18.5
  times lighter than Jupiter, would lose up to about 80 % of its N₂ and
  Titan up to 23 %). The giant's radius is `giants::giant_radius` of its mass and
  equilibrium temperature. The flux is capped at Io's loss, the largest
  known, about one tonne per second over its 4.2e7 km², 2.2e14 SO₂
  m⁻² s⁻¹ (Thomas et al. 2004, *Jupiter*, ch. 23; from memory, not
  checked; `PLASMA_LOSS_MAX`): the power law would give Io about 170 times
  that, and the moons a few radii from a giant of ten Jupiter masses
  millions of times, while the plasma a giant's moons load is limited by
  what they supply and what its rotation carries.
- *Escape share.* A sputtered molecule leaves only if it is faster than
  the escape velocity. Sputtered energies follow `E / (E + U)³`
  (Sigmund–Thompson) with `U` the binding energy of water ice, 0.45 eV
  (`ICE_BINDING_EV`; Johnson 1990, *Energetic Charged-Particle
  Interactions with Atmospheres and Surfaces*, from memory, not
  checked); the share above the escape energy `x = m v_esc² / 2` is
  `f` above: 0.4 for CO₂ on Callisto, 0.5 for N₂ on Titan, 0.05 for N₂
  on a moon of the Earth's mass, which holds what its plasma knocks up.
  Photo-ions are swept whatever the gravity.

The air loses its gases in proportion to their share of its column
`Σ p / (m g)`: an air whose column is less than its share-weighted loss
over the age `t` is exhausted. It keeps only the exosphere its supply
feeds, `EXOSPHERE_BAR` = 3e-12 bar, which its gases share in proportion
to their supply, none keeping more than it had (an air already thinner
stays as it is). That is the order of one exobase column, 2.5e18 m⁻² of
CO₂ under a Galilean moon's 1.2 to 1.4 m/s², 2 to 3e-12 bar, where the
measured exospheres sit: Callisto's CO₂ at 7.5e-12 bar (Carlson 1999; a
column of 8e14 cm⁻² at about 150 K) and the O₂ of Europa and Ganymede
near 1e-12 bar (Hall et al. 1995 and 1998, from memory, not checked).
The exosphere is an order of magnitude, not a chemistry: the radiolytic
O₂ of an icy surface is not modelled. An air that outlasts its loss
keeps all of it, the loss being then a share of a large column. Since
the step comes before the cold trap, a frost of an exhausted gas is gone
too: Ganymede and Callisto no longer have the CO₂ frost that brightened
them (`surface::frost` reads what the cold trap froze out of what is
left), and the carbon cycle's inventory is what is left of their CO₂.
Since #1328 the rewrite's bodies with a water layer under 150 K,
Ganymede and Callisto among them, outgas no CO₂, so this calibration
does not hold there.

A moon of a giant meets its giant's plasma in two places. The
shoreline already takes it as unshielded (*Moons* below: its own dynamo
ignored, the star's XUV counted twice as for a body without a field),
a bulk escape driven by the star's light that does not see the plasma's
own energy, the moon's distance or the giant's mass. This step adds
that energy: the plasma's sputtering and its sweeping of photo-ions.
They share a cause, not a process; whatever they overlap is absorbed by
the calibration of `PLASMA_LOSS_AT_CALLISTO`, made on the air the
unshielded shoreline leaves, and the thick airs to keep (Titan, Triton)
do not change.

Outside a giant's magnetosphere the step takes nothing: the stellar
wind's pick-up of photo-ions is already in the shoreline, which Zahnle &
Catling fitted on the planets (Mars, Mercury) that undergo it. Counting
it again would strip Mars, whose 0.006 bar is gone in a few hundred
million years at its measured ion loss; its reservoirs (polar caps,
regolith), which the model does not carry, resupply it. The pressure
tree of the card names the escape (both losses) and adds the note
`exosphere` under a gas the step exhausted. The card writes an air
the step collapsed (at most twice `EXOSPHERE_BAR`, mirrored in
`web/src/lib/format.ts`) as an exosphere (`exosphere, 3×10⁻¹² bar · CO₂
100 %`); a thin air under 1e-3 bar keeps its name and is written in
scientific notation (Triton's N₂ `1.5×10⁻⁵ bar`, Io's SO₂ `3×10⁻⁹ bar`,
a real air over its frost). Io's SO₂ node of
the pressure tree names the volcanic frost (`volcanic_frost`) the air is
the vapour of, in place of an outgassing and an escape it does not have.

Over seeds 1 to 40 of `archetype_census` (loss over the column):
Ganymede's CO₂ 5 to 72, Callisto's 2.8 to 95, so both are exhausted;
Titan's N₂ 0.02 to 0.07 and Triton's 0.001 to 0.04, so both keep their
air, as do every planet and every archetype but the four Galilean moons
(their rows alone change). Through `moon_census 300`, eight drawn icy
moons of giants with thin airs (2e-8 to 1.4e-3 bar) become exospheres;
no class changes, and the thick airs of drawn moons (up to 36 bar round
giants of 4 to 12 Jupiter masses) stay.

**Plasma loss of a giant's moon** (#559; `science::plasma_loss`,
`system::planet::air`, step 8). The rewrite does not port the legacy loss
above, calibrated on a CO₂ the rewrite's Callisto no longer outgasses (#1328).
It takes the air that Johnson 2004 (*ApJ* 609, L99, doi:10.1086/422912, read)
gives for the Galilean moons. The ions of the giant's plasma, and those it picks
up from the air, knock molecules out of the exobase. The mass lost per unit area
does not depend on the air, as long as there is one. For a moon of a planet of
`UNSHIELDING_HOST` (10 M⊕) or more:

```text
ΔP = g σ(a / R_host) min(M / M_J, 1)^2.4 (E_Io / E) (t / 4 Gyr)
E = v_esc² / 2, E_Io = 0.034 eV/u
```

`σ` is Johnson's loss in 4 Gyr (his Table 2), interpolated in log-log against
the orbit in radii of the giant. `ΔP` for the real moons:

| Moon | Orbit, radii | `σ`, 1e26 u/cm² | `ΔP` in 4 Gyr, bar |
| --- | --- | --- | --- |
| Io | 5.9 | 2000 | 60 |
| Europa | 9.4 | 150 | 5.3 |
| Ganymede | 15.0 | 20 | 0.42 |
| Callisto | 26.4 | 2 | 0.046 |
| Titan | 20.3 | 0.3 | 0.007 |

Io's is twice its present loss, for a wider and looser air. Johnson scales the
other three from it by the pressure of the plasma alone, "a very rough
estimate". The law adds the escape energy, which his section 3 puts in the loss:
Europa, at 0.021 eV/u, loses 1.6 times his figure; the others move by 12 %
at most.

**Calibrations** (the user's choices of 2026-12-31): the power 2.4 of the
giant's mass, set on Titan's line alone, no source giving the plasma of another
giant; above Jupiter's mass, Jupiter's loss, since nothing measured holds the
power there; inside Io's orbit, Io's loss. Outside Callisto's, the segment from
Ganymede to Callisto goes on, no loss being published there.

The loss comes after the photochemistry, on the final gases, each in proportion
to its weight. A gas the light destroys or the cold freezes therefore does not
shield the others. What no gas is left to give comes off the frozen CO₂, which
sublimes. The CO₂ it takes leaves the stock of the carbon cycle too, which could
bring it back. A runaway's vapour goes with the other gases. An exhausted air is
0 bar; a moon with ice then keeps the vapour of its ice. The nodes are
`planet.air.plasma-loss`, `planet.air.spared.<gas>` and `planet.air.spared.carbon`, for these moons only.

Measured with system engine 130, without and with this loss, on free seeds 1 to
32 and seven asked moons over seeds 1 to 8 (88 systems, 380 distinct moons):

| Asked moon, seeds 1 to 8 | Air before, bar | Air after, bar |
| --- | --- | --- |
| Io | 0.00005 to 0.0013 | 0 |
| Europa | up to 0.00003 | under 1e-19 |
| Ganymede | 0.004 to 0.21 | under 1e-16 |
| Callisto | 0.0008 to 0.030 | under 1e-14 |
| Titan | 1.5 | 1.5, for a loss of 0.0065 to 0.012 |
| Triton | 0.00003 | unchanged, the vapour of its frost |

Six Ganymedes of eight get cooler, by 3 to 7 K, and brighter, their albedo
going from 0.20–0.31 to 0.34–0.38: an airless ice has the albedo of its age (*Icy
albedo from surface age* below), near the observed 0.4. The eighth
Callisto joins the others, from 111 to 115 K. The Ios lose their CO₂ frost and
warm by 8 to 29 K, to 121 to 125 K, under a bare rock of albedo 0.11.

Of the 380 moons, 82 move by more than 1 K, 48 warmer and 34 colder. Those with
at least 0.01 bar go from 88 to 55, those with at least 1 bar from 40 to 35. Two
water seas of eight go, and one hydrocarbon sea of fourteen. The largest loss is
163 bar. Without the bound at Jupiter's mass it would be 10 900 bar, and 34 moons
would keep 0.01 bar.

Known departures:

- Io is too dark, 0.11 for the observed 0.63: its volcanic SO₂ frost is not
  in the rewrite (#678).
- No exosphere: the CO₂ of Callisto and the O₂ of Ganymede and Europa, about
  1e-12 to 1e-11 bar, need a supply the model lacks.
- The plasma is today's. Johnson expects a denser one early, and leaves out
  Ganymede's own field, which would shield it in part.
- The loss driven by sunlight, which he tabulates beside this one (4.5e26 u/cm²
  at Jupiter, 1.3e26 at Titan), is not added: the shoreline, a fit on
  the planets, probably counts it already.
- An ocean's vapour is not charged, and a boiled moon whose water condenses again
  pays the loss twice.
- The giant's plasma comes from its moons: Io feeds Jupiter's. The model gives
  the same to a giant without an Io.

**Volcanic SO₂** (`volcanic_so2_supply`, `volcanic_so2_frost_bar`,
`volcanic_so2_vapour`; issue #525). *Legacy only: the rewrite has no
volcanic SO₂ yet (#678).* A heat-pipe body erupts the heat its
tides give it as magma, and the magma degasses its sulphur as SO₂,
which falls back as frost and breathes a thin air over it. Io's air is
that: a dayside column of 1e16 to 2e17 cm⁻² of SO₂ (about 1 to 10
nbar) in sublimation equilibrium with SO₂ frost at 106 to 117 K on the
equator (Giles et al. 2024, arXiv:2405.19253, 22 years of IRTF/TEXES
spectra; checked), with N₂ and CO₂ far under it.

```text
supply = 2 s_sil · P_tidal / E_magma           kg/s of SO₂
frost  = (supply − loss) · t_res · g / (4π R² · 1e5)   bar
air    = P_SO₂(2^(1/4) · T_eq)                 at most the frost
```

- *Supply.* In a heat pipe the magma carries the heat up (O'Reilly &
  Davies 1981, *Geophys. Res. Lett.* 8, 313; from memory, not checked):
  the magma erupted is the tidal heat over the heat a kilogram of magma
  carries, its latent heat (about 4e5 J/kg) and its heat capacity
  (about 1200 J/(kg·K)) over the 1400 K from an eruption at about
  1600 K (Io's ultramafic lavas, McEwen et al. 1998, *Science* 281, 87;
  from memory, not checked) to the cold surface, `MAGMA_HEAT_J_KG` =
  2.1e6 J/kg: about 5e7 kg/s for Io's 1e14 W. Its sulphur is the
  silicate's (`s_sil`, the 250 ppm of `ROCK_S` times the body's
  scatter), all degassed as SO₂ (64 for 32) into the vent's vacuum.
  Only in a heat pipe: the other regimes keep the outgassed SO₂ of
  `outgassed` (Venus unchanged). And only the tidal heat, a scope limit:
  in a heat pipe all of the internal heat leaves through the vents, but
  a heat pipe driven by its own young heat (a hot young planet) gets no
  volcanic SO₂ from this rule. The model's Io gives about 1.7e4 kg/s.
- *Loss.* The non-thermal loss takes SO₂ at the rate per m² of the
  step above, photo-ions and escaping sputtered molecules, over the
  whole surface (`so2_loss_kg_s`): about 300 kg/s on Io, the order of the
  tonne per second its torus is fed. A supply under it keeps no frost
  and no air of its own; the frost starts from nothing at that line.
- *Frost.* What the loss leaves accumulates as frost over
  `SO2_FROST_RESIDENCE_S`, 150 000 years. That is not a measured burial
  time (the frost sublimes and condenses again each day and so stays on
  top of the lava and plume deposits that bury Io's surface at about a
  centimetre a year, from memory, not checked): with the frost layer of
  0.02 bar (itself calibrated on Io's old CO₂ frost), it is what sets
  the share of the disc the frost covers. **Calibration** on Io, no
  source: SO₂ frost covers most of Io (Douté et al. 2001, *Icarus* 149,
  107; from memory, not checked), and 150 kyr covers at least 80 % of
  the disc on every draw of `io-like`, whose sulphur scatters by a
  factor of 20 (7.9e3 to 1.5e5 kg/s, 0.017 to 0.33 bar of frost); a
  shorter one leaves its low-sulphur draws half bare, dark and warm
  enough to breathe more than 1e-8 bar. The climate
  reads it as a frost (`surface::frost`, where the surface keeps it under
  SO₂'s sublimation pressure), with its own albedo, `SO2_FROST_ALBEDO`
  = 0.63, **calibration** on Io's Bond albedo (Simonelli & Veverka
  1988, from memory, not checked) for a disc nearly all frost (Giles et
  al. 2024 fit Io's frost with a Bond albedo of 0.565, their Fig. 3: issue
  #669 follows it up): darker
  than the N₂, CH₄ and CO₂ frosts' 0.75, Io's frost being mixed with its
  sulphur and silicate deposits. Under 0.75 the frost's dayside would
  lie near 103 K and breathe 4e-11 bar.
- *Vapour curve.* `SO2_FROST`: triple point 197.64 K and 0.0167 bar
  (Giauque & Stephenson 1938, *J. Am. Chem. Soc.* 60, 1389, through the
  NIST Chemistry WebBook; checked), and the sublimation curve
  `P = 1.516e8 exp(−4510 K / T)` bar of Wagman 1979 (NBS Chemical
  Thermodynamics Data Center; quoted by Giles et al. 2024, checked
  there), so 37.5 kJ/mol from the triple point: 1.3e-9 bar at 115 K.
  Fray & Schmitt 2009 (*Planet. Space Sci.* 57, 2053,
  doi:10.1016/j.pss.2009.09.011; closed, not read) fit SO₂ too; Lisse
  et al. 2021 (arXiv:2009.02277, appendix Table 2) reproduce the fit
  `SO2-1`, `ln(p / 1 bar) = Σ Aᵢ / Tⁱ` with 15.60, −3508, −9.401e4,
  4.152e6, −6.946e7 (the copy prints `A₁` as "−3.5.08x10+3"; −3508 is
  the reading that puts the fit's triple-point pressure at 0.0172 bar,
  within 3 % of NIST's 0.0167, where −3580 would give 0.0119). That fit
  gives 2.8e-9 bar at 115 K, twice Wagman's curve, and 35 to 37 kJ/mol
  over 110 to 190 K (derived). The rewrite keeps Wagman's curve, the one
  Io's atmosphere is read with (study 24, part 2): the factor 2 moves
  Io's frost temperature by about 2 K, under the spread of its observed
  106 to 117 K. The range over which Wagman fitted the curve was not
  reached (an NBS report).
- *Air.* The frost's vapour at the mean temperature of the dayside,
  `2^(1/4)` times the equilibrium temperature under the body's Bond
  albedo (`DAYSIDE_FACTOR`: the starlight over the dayside only; a heat
  pipe's internal heat leaves through its vents and lava, not through
  the cold lid under the frost), at most the frost. The frost holds the
  air at that vapour, resupplying it within hours, so no sink of the air
  applies to it: neither the non-thermal loss, whose rate is already
  taken out of the supply, nor the washing out, whose dry rule scales a
  finite supply by its own pressure over 10 bar (it would cut a nanobar
  air by ten orders of magnitude). The stored air's SO₂ is the vapour,
  or the outgassed SO₂ the washing out leaves when that is more. Under
  `TRACE_SO2_BAR`, 1e-7 bar (ten thousand times under the sulphuric
  deck's 1e-3 bar, a thousandth of the 1e-4 bar that shields a surface,
  and SO₂ has no greenhouse in the climate), the vapour moves neither the
  albedo nor the temperature and joins the air after the climate. Above
  it, on a warmer heat pipe, it leaves the frost and goes into the air
  before the climate, which is solved again once with it (the vapour of
  that second climate differs by 0.4 % at most, for Io round a Jupiter
  at 2.5 AU). The vapour is at most SO₂'s triple-point pressure, 0.0167
  bar, above the deck's 1e-3 bar, but the deck forms only over 273 K
  and the frost only under 197.64 K: no deck forms over a frost, in the
  albedo or in the look. A dayside or a mean surface (warmed by a
  greenhouse) at or above SO₂'s triple point holds no frost: such a body
  keeps no volcanic frost or air beyond the SO₂ its outgassing gives it
  (`outgassed`, which counts the same sulphur over its age). A scope
  limit: its air gets that bulk SO₂, not the tidal supply against a
  chemical lifetime, so a lava world's tides add no SO₂. Io round a
  Jupiter breathes 9.3e-10 bar at 5.2 AU, 1.2e-7 at 4 AU and 1.7e-4
  off 0.037 bar of frost at 2.5 AU, its air growing steadily as it nears
  the star; at 1 AU, or round an Earth-mass host at 1 AU with no plasma,
  its dayside is above the triple point and it keeps only its outgassed
  trace.

Over seeds 1 to 40 of `archetype_census`, `io-like` breathes 2.4e-10 to
5.5e-9 bar of SO₂ (median 8.9e-10), against 1.8e-14 to 1.1e-12 of N₂
and 1.9e-12 to 3.0e-12 of CO₂, its Bond albedo 0.54 to 0.63 (median
0.63; 0.11 before) and its mean surface temperature 101 to 113 K
(median 107; 120 to 130 before, under its bare rock). Every other
archetype's rows are unchanged; `venus-like` keeps 0.0054 to 0.072 bar
of SO₂.

**Methane photolysis** (`methane_photolysis`, before the cold trap, on
the whole stock). The star's ultraviolet destroys methane at a rate set
by its light, not by the amount of methane: any column worth counting
absorbs all the Lyman α (photon-limited). The rate, in molecules per m²
and second over the sphere, is

```text
D = Σ over the stars s of  Y · F_s r_s(t) / 4 / E_γ
```

with `F_s` the present bolometric flux of star `s` at the planet
(`S₀ I` with `S₀ = 1361 W/m²` and `I` the insolation, for one Sun-like
star, as `legacy-final` wrote it), `E_γ` the energy of a Lyman α
photon (`h c / λ` = 1.634e-18 J: the H I multiplet at 1215.6701 Å in
vacuum, NIST Atomic Spectra Database, and the exact Planck constant of
CODATA, 6.626 070 15e-34 J s) and `r_s(t)` the Lyman α share of star
`s`'s light, from its own history: Ribas et al. 2005 (doi:10.1086/427977, their eq. 2,
checked) fit `F = 19.2 τ^-0.72` erg s⁻¹ cm⁻² at 1 AU, 7.40e-5 of the
solar constant at the end of saturation (0.1 Gyr) and 3.9e11 photons
cm⁻² s⁻¹ today. The line saturates with the XUV (`saturation_gyr`, the
same anchors) and decays as `t^-0.72` after. A methane molecule weighs
`CH4_MOLAR_MASS / AVOGADRO` = 2.664e-26 kg. `Y` is the number of methane
molecules destroyed per Lyman α photon, fitted on Titan (below).
Yung, Allen & Pinto 1984 (ApJS 55, 465, doi:10.1086/190963; full text
read, the ADS scan) give Titan's present methane loss in their Table 5B:
"net loss of parent molecules from atmosphere: CH₄ 1.5 × 10¹⁰"
molecules cm⁻² s⁻¹, averaged over the globe. Their abstract's "5.6 ×
10⁴ g cm⁻²", "the equivalent of 8 bars", is that rate held constant: "If
the loss rates given in Table 5B were constant over the age of the solar
system (4.5 billion yr), we would estimate accumulated losses of 5.6 ×
10⁴ … g cm⁻²" (§ VI d, p. 500). `Y` is over one because Lyman α stands
for all the ultraviolet that destroys methane: Lyman α's own photolysis
(their reaction R5) is 2.9e9 of the 1.5e10; the rest is mostly the
dissociation photosensitised by acetylene and diacetylene, which absorb
at 1600 to 2300 Å, where the Sun sends 20 to 200 times more photons
(their Table 2A and § II b: "C₂H₂ and C₄H₂ act as catalysts for
collecting the solar energy needed for breaking CH₄ apart"; § VI e:
"About 96 % of CH₄ dissociation (mostly by photosensitized processes)
leads to production of higher hydrocarbons"). At that rate Titan's air
would lose its methane in a few tens of millions of years, as Tobie,
Lunine & Sotin 2006 (Nature 440, 61, doi:10.1038/nature04497; abstract
checked) state.

**Calibration of `Y`** (`CH4_PER_LYMAN_ALPHA_PHOTON`, 14.1; study 23 of
the [Wiki](https://github.com/cyboooooorg/map-generator/wiki/23-air-chemistry-audit),
part 1). Fitted on Yung et al.'s present rate with the rewrite's Lyman α
history (a share of the ZAMS light times the history's `scale`, #622):
for the 1 M☉, [Fe/H] 0 star at 4.6 Gyr, `scale` = 0.7081 and the
present Lyman α share is 4.690e-6 of the present light, 3.91e11 photons
cm⁻² s⁻¹ at 1 AU and 1.066e9 over Titan's sphere at Saturn's 9.57 AU
(1432.0e6 km, NASA Saturn fact sheet), so `Y = 1.5e10 / 1.066e9 =
14.07`, 14.1 to the two digits of the rate (legacy's Titan cases put it
at 9.58 AU, which gives 14.10). Legacy's 13.9 came from the abstract's
5.6e4 g cm⁻² over 4.5 Gyr (1.48e10) and legacy's ratio, 0.25 % higher
than the rewrite's; the age 4.57 Gyr or Yung et al.'s own distance
(their attenuation 0.011, 9.53 AU) give 14.0, within the two digits of
the rate. Fitting the 5.6e4 g cm⁻² over the whole history instead would
give 5.1; it is not done, since the paper computed that loss from
today's rates. Searched and not found: a measured or compiled yield of
methane destroyed per Lyman α photon for any other body or spectrum;
Titan's methane destruction against the Sun's age (Yung et al. only
extrapolate today's rate). Departure: the destruction is scaled by
Lyman α's decay, whereas most of it is driven by 1600 to 2300 Å light
from the photosphere, which fades far less with age; the law overstates
the destruction round a young star.

The supply is the methane outgassed (after escape), `M`, spread evenly
over the system's age but for a young pulse (study 89 § 10, #1070): a
share `f` (`METHANE_PULSE_SHARE`) is released evenly over the last `τ`
of the age (`METHANE_PULSE_WINDOW`, 470 Myr, or the whole age if
shorter), so that `S(t) = (1 − f) M / age`, plus `f M / τ` over
`[age − τ, age]`. While the destruction outruns it, nothing builds up;
from the age `t*` at which the falling destruction meets the rising
supply, methane gathers in the air and on the ground:

```text
CH₄ left = ∫ from t* to age of (S(t) − D(t)) dt
```

through the band integral of `xuv.rs`; the onset `t*` is found by
bisection on `[0, age]` (the destruction is constant while the star is
saturated and only falls after, the supply only rises, so they cross
once). The rewrite's law
(`science::photochemistry`, `methane_left`) sums the destruction of
every star the planet sees, each with its present flux at the planet and
its own Lyman α history; `legacy-final` had one star and an analytic
onset. This is Titan's
resupply: Tobie et al. explain its methane by outgassing from its
interior, in episodes; the model keeps one, the young pulse. In the
rewrite's chain (the reference Titan of the `titan-like` archetype's
sourced composition round the Sun at 4.567 Gyr), Titan outgasses 9.83
bar of methane, keeps 7.656 bar past the shoreline, and the photolysis
leaves 0.0569 bar of it (the supply overtakes the destruction when the
pulse starts, at 4.097 Gyr). Callisto gets 3.4 times Titan's light per
unit area and keeps 0.30 bar past the shoreline: the destruction
outruns it at every age, pulse included, and it keeps none. `legacy-final`, with
`Y` = 13.9 and its own history, had Titan outgas 20.6 bar and keep
6.3 bar on its ground (onset about 1.2 Gyr), of which its climate left
0.11 bar in the air, the vapour of its seas (see **Methane** under the
climate below), and Ganymede and Callisto outgas 0.15 and 0.47 bar. Destroyed
methane is gone: its hydrogen escapes and its carbon ends in heavier
hydrocarbons on the ground, which the model does not carry; it only darkens
the ice under them (*Ice under an old fallout*, below). Two
departures: the outgassing is spread evenly over the age but for one
pulse of fixed share and window on every body, where Tobie et al.'s
episodes are three and Titan's own; and the larger Lyman α share of an
M dwarf's light is not modelled (it understates the destruction round
red dwarfs).

**Titan's methane stock** (#692, #1070). Titan's air holds 0.049 bar
of methane by weight (5.65 % by volume of 1.467 bar, Niemann et al.
2010), and its lakes and seas over 7e4 km³ of liquid, about a metre over
the globe, against about 6 m of precipitable methane in the air (Birch
et al. 2025, arXiv:2502.02556, § III.1, citing Hayes 2016, Annu. Rev.
Earth Planet. Sci. 44, 57, and Tokano et al. 2006, Nature 442, 432): the
seas add about a sixth, 0.057 bar in all. That methane is young: its
¹²C/¹³C makes it at most 470 Myr old (Mandt et al. 2012, *ApJ* 749,
160, Abstract), and the photolysis would destroy the lakes' and the
air's in a few tens of millions of years. On the sourced reference Titan
(an iron-free hydrated core under 32.8 % water, study 89, #534) a supply
spread evenly over the age stays under the destruction at every age,
about 7.7 bar outgassed against 21 bar destroyed, and leaves nothing:
the steady supply sat on a knife's edge, where the earlier fixture's
45 % water kept 2.11 bar, 37 times the methane seen, which the doc kept
as an unseen reservoir. The pulse replaces that reservoir (study 89 § 10,
design E1): a share of the methane released over the last 470 Myr.

**Calibration of `METHANE_PULSE_SHARE`** (`f` = 0.015; study 89 § 10).
Fitted on the methane seen, 0.0567 bar as a weight
(`TITAN_METHANE_SEEN`), on the sourced reference Titan: of its `M` =
7.656 bar of methane past the shoreline over 4.567 Gyr, the Sun
destroys `D_τ` = 0.834 bar over the last `τ` = 0.47 Gyr, the window over
which the stock gathers, so the stock is `M (1 − f) τ / age + f M −
D_τ`, and `f = (0.0567 − 0.788 + 0.834) / 6.869 = 0.0150`, kept to two
digits (0.0569 bar). The stock moves by 6.9 bar per unit of `f`: 0.001
of `f` moves it by 12 % of the target. `titan_keeps_its_methane` checks
the stock within 10 % of the methane seen; no reference system of tier
2 has a Titan on which to pin it. Departure: the share and the window
are Titan's, applied to every body that outgasses methane.

**The asked Titan's stock is a target** (#1372). Its CH₄ factor pinned
at 1 (the inventory the rule gives) is not enough: on seeds 1 to 8 of
`titan-like` drawn in its system the stock still went from 0 to 1.30
bar, and seeds 3 and 4 collapsed to 65 K and 0.17 bar. The host pins its
star's mass and age, not its metallicity, which sets the XUV and Lyman α
per unit of light: a metal-rich star ([Fe/H] +0.42, +0.43 on seeds 3 and
4) lets a smaller share of the methane past the shoreline (0.68 against
0.96 at −0.70) and destroys more of what is kept, and the flux, drawn in
a band, moves both again. So `titan-like` aims at `TITAN_METHANE_SEEN`
(1.3 times it since #1550, the calibration below):
the air solves the methane it outgasses backwards
(`science::photochemistry::methane_supply_for`, the supply past the
shoreline whose `methane_left` is the goal, found by bisection), divided
by the shoreline's share, which reads no gas, so that no second chain
run is needed and the kept methane is still the outgassed one times that
share. The photolysis then runs unchanged.
`planet.archetype.goal.methane` records the goal (an input),
`planet.air.outgassed.ch4` cites it with the share, the gravity, each
star's flux and mass, the metallicity and the age, and
`planet.archetype.target.methane` is `reached` when the stock lies
within 1 % of the goal. A body with no CH₄ to scale or no share kept
keeps the rule's. On the eight seeds the stock was 0.05675 bar on every
one (0.0738 since #1550), with 5.8 to 12.2 bar of methane outgassed (6.0
to 12.4 since #1550; 9.83 bar by the rule), and all eight are hydrocarbon worlds; seeds 3 and 4 settled at 88.9 K
and 89.0 K (1.26 and 1.27 bar) instead of collapsing, and the other six
kept their climate (since #1441, seeds 3 and 4 settle at 92.1 and 92.0
K, at 1.468 bar; since #1550, at 96.4 and 96.3 K and 1.469 bar).
Departure: the inventory is solved, not predicted, to the stock aimed at
whatever the host, up to the whole methane of the birth
inventory, about five times the rule's outgassing under a stagnant lid
(whose share is 0.2). Round a dim star, whose ultraviolet strips the
air, that is not enough and the target is then `unreachable`. The 5.8 to
12.2 bar it takes on the eight seeds lies inside the 0.3 dex scatter of
the volatile draws (0.59 to 1.24 times the rule's inventory before the
fix). The surface pressure was not a target of that change (it spanned
1.26 to 1.79 bar against Titan's 1.467); since #1441 it is one, met by
scaling NH₃ (above).

**Calibration of `TITAN_STOCK_FACTOR`** (1.3, the user's choice of
2026-12-29, issue #1550): the asked Titan aims at 1.3 times the methane
seen on Titan, 0.0738 bar for 0.0567. Its host draws its light in a band,
so asked Titans settle on either side of Titan's temperature, and the ice
its haze's fallout darkens (`FALLOUT_ALBEDO`, below) warms them by about
3 K. At the stock seen, the air of the warmest then holds all of it: 12
asked Titans of 32 (seeds 1 to 32, drawn in their systems) lost their
seas, where none had. Seas left, by factor:

| Factor | Asked Titans with seas, of 32 | Methane condensed, median (bar) | Warmest (K) |
| --- | --- | --- | --- |
| 1.0 | 20 | 0.0055 | 97.59 |
| 1.1 | 28 | 0.0112 | 97.10 |
| 1.2 | 30 | 0.0169 | 96.50 |
| **1.3** | 32 | 0.0226 | 96.38 |
| 1.6 | 32 | 0.0396 | 96.37 |
| 2.0 | 32 | 0.0623 | 96.37 |

1.3 is the smallest tenth that leaves every one its seas, and its median
condensate is close to the 0.0209 bar of the 32 before the ice darkened.
Searched and not found: a measured stock of methane beyond the one seen
that exchanges with the air, which would set the factor. Birch et al. 2025
(arXiv:2502.02556, § III.1) find most of the methane of Titan's climate in
its air, and its seas passive indicators of that climate "unless there is
a substantial subsurface reservoir hidden from remote sensing"; they
report many lines of evidence for aquifers ("alkanofers"), and no volume.
The count is over
these 32 seeds: a warmer draw could still lose its seas. Only the
`titan-like` archetype reads it; the reference Titan, the pulse's fit and
the drawn moons keep theirs.

The stock is all the methane the chain gives the climate, so the seas
form only where the air cannot hold it: at the model's settled
temperature, the air holds 0.0518 bar of methane at 94 K and all of
the 0.0569 bar from about 96 K. Since methane condenses in the column's
adiabat (#744) and its haze's disc takes more light (#1402) the reference
Titan settles at 94.66 K and 1.471 bar, the climate of the RCE upper
loop, which runs until it settles (#1431; 1.467 bar measured by Huygens;
91.74 K and 1.454 bar before its haze's fallout darkened its ice, #1550;
90.46 K and 1.448 bar before the equilibrium stopped alternating from
level to level, #1505;
90.44 K before the equilibrium set the surface, Wiki study 83;
89.21 K and 1.443 bar before its air held hydrogen, #720;
89.14 K and 1.442 bar before the column kept its parcel's methane above
its trap, #1451;
90.61 K and 1.449 bar, the albedo fixed point's, when the loop gave up on
an oscillation; 87.34 K and 1.436 bar, the loop's, before #1402; 92.97 K
and 1.461 bar after the haze of
#1413, the albedo fixed point's, the loop being unbalanced then):
its air cannot hold all 0.0569 bar of methane at that temperature, so
the rest condenses as seas and it is classed a hydrocarbon world;
`titan_has_its_seas` passes.

**Methane of a young body** (#1555, `science::outgassing::methane_released_by`).
A body younger than the reference Titan has not brought up all its methane
yet: the methane its regime lets out is multiplied by
`min(1, age / 4.567 Gyr)` (`METHANE_RELEASE_TIME`), so that it comes at
Titan's mean rate until Titan's age. Before, a moon of 0.83 Gyr got the
whole of it, 5.5 times faster than Titan and faster than its star
destroyed it: over 96 systems drawn (free seeds 1 to 64, `mercury-like`
1 to 32), 13 drawn moons had a sea of hydrocarbons, 85 m to 24 km deep
over the whole moon, against about a metre on Titan, and 10 of them were
0.2 to 2.3 Gyr old. With the rule, four of these ten keep a sea of
hydrocarbons, 9 to 642 m deep, five get one of nitrogen, 12 to 359 m
deep, since without methane they cool and their N₂ condenses, and one has
none. In all, nine moons change by more than 1 K, one of which loses its
ocean of water (277 to 234 K). No planet's climate moves: 78 of the 173
with a surface release less methane and keep the same stock. The other three of the 13
seas stay: two on moons past 1 W/m² of heat, which take the heat pipe's
share (#1033; one, 3.27 Gyr old, goes from 24 to 17 km), and one on a
moon of 5.4 Gyr that gets a fifth of Titan's light.

A **declared calibration**, chosen with the user: `4.567 Gyr` is the age
of the reference Titan the pulse is fitted on, and no source was found
for the release of a body of another age. Departures:

- Titan's own methane did not come at a constant rate: it is at most
  470 Myr old (Mandt et al. 2012), and came in episodes that started 0.5
  to 1 Gyr ago (Tobie et al. 2006, as quoted by Charnay et al. 2014,
  arXiv:1407.1791; not read), so that Titan may have lacked methane before.
- The share of a stagnant lid stands for a melting that is early and
  stops (*Outgassing* above), where this rule spreads the release. That
  picture is a rocky mantle's, and this methane comes from the ice.
- Past 4.567 Gyr the total no longer grows: an older body gets the same
  methane over a longer time.
- Only the methane follows the age: a young moon has all its nitrogen
  (#1565). Charnay et al. 2014 find liquid nitrogen on a Titan without
  methane too: 0.5 to 1 m of it, in winter, past 70° of latitude for a
  surface albedo of 0.2 to 0.3, and permanent polar seas of up to 0.75
  bar for 0.4 to 0.5, at about 9 m over the globe per 0.1 bar.
- An asked `titan-like` still solves its methane for Titan's stock,
  whatever its age.

**How the rewrite computes the photolysis** (`science::photochemistry::methane_left`;
`system::planet::air`). The step reads the methane kept by the shoreline,
the surface gravity and, per star, its flux at the planet and its Lyman α
history, and records `planet.air.photolysed.ch4`. Its cause tree is the
chain's: `planet.air.outgassed.ch4` (outgassing), then the shoreline's
kept node (`planet.air.kept.ch4`, the SO₂ wash-out aside, which reads
the kept air of another gas), then the photolysed node, which cites the
kept methane, the gravity, each source's flux and mass, and the trial's
metallicity and age. The asked Titan's outgassed node is solved backwards
from its goal through the same law (*Titan's methane stock* above).
Nothing recomputes the destroyed amount to explain
it. Where it departs from legacy: `Y` is fitted again, 14.1 for legacy's
13.9, on the history of #622 (a share of the ZAMS light times the
history's scale); the destruction is summed over every star the planet
sees, where legacy had one; the onset is a 60-step bisection, not an
analytic form; the supply carries the young pulse; and the plasma loss
of a giant's moon follows the photolysis, where legacy took it first (#559).

**Icy bodies keep their CO₂** (`ice_stores_co2`, `ICE_STORES_CO2_BELOW`,
issues #557 and #1328). A body whose water is a layer of its structure
(`interior::Water::Layer`) and whose equilibrium temperature is under
150 K outgasses no CO₂, whether its air holds methane or not. The line
is the one of `METHANE_SURVIVES` (*Photochemistry* below), extended
from methane to the CO₂ of icy bodies: a **declared calibration**, 150 K
chosen with the user, not a measured threshold. Bodies whose water is
counted in the mantle (`Water::InMantle`, dry ones), a body whose water
is beyond the water laws (`BeyondLaw`, 355 K or more), steam and a layer
of no mass (an ice-free Io beyond the ice line) keep the ordinary
outgassing.
Titan's interior holds CO₂, likely its most abundant gas (up to 3 % of
its mass), but stores it, mostly dissolved in its ocean, and what reaches
the air is a moderate outgassing of methane (Tobie, Gautier & Hersant
2012, ApJ 752, 125, doi:10.1088/0004-637X/752/2/125; abstract checked).
A CO₂ clathrate holds 5.75 H₂O per CO₂ at full occupancy, so an ice of
5 mole % CO₂ (`ICE_CO2`) can be stored entirely (Levi, Sasselov &
Podolak 2017, arXiv:1609.08185; read). Ganymede's CO₂ is not expected as
pure ice: it is trapped in a host material (Bockelée-Morvan et al. 2024,
arXiv:2310.13982; partly read). The CO₂ of Titan's air, about 15 ppb in
the stratosphere (Cassini CIRS: de Kok et al. 2007, Coustenis et al.
2010, doi:10.1016/j.icarus.2009.11.027), is made there from oxygen
falling in from outside, most likely from Enceladus (Hörst, Vuitton &
Yelle 2008, doi:10.1029/2008JE003135; checked).

**How the rewrite computes it** (`science::volatiles::ice_stores_co2`;
`system::planet::air`). The step reads the combined equilibrium
temperature (`planet.equilibrium-temperature`, as the cold trap below)
and, for a water layer, the layer's mass node, and records
`planet.air.co2-stored`; the CO₂ is outgassed (or not) after that node,
so a stored CO₂'s `planet.air.outgassed.co2` is 0 bar, derived from that
node only. The air is solved in one pass. Legacy did otherwise (history,
issue #557): it solved the air without CO₂ for a reducing air (methane
left by the photolysis, under 150 K), kept it if the climate then left a
Titan's dense, hazy air (`titan_like_air`), and solved it again with its
CO₂ otherwise. The rewrite ported that fallback first and then deleted
it (`hold_back`, `titan_like_air`, `photochemistry::reducing`).

**Why the fallback went** (#1328). Measured on 487 distinct bodies under
150 K (main 70c8d50c, seven tier-3 tests): 387 have a water layer, 313
of them outgassing CO₂, 63 over 300 bar (at most 6013 bar); the other
100 have their water in the mantle and none had a reducing air. The 44
bodies that took the fallback (their CO₂ given back) change by at most
0.06 K and 0.003 of Bond albedo (their N₂ frost already covers them).
The bodies that changed are the methane-free icy moons, which the old
rule left to freeze their CO₂ into a bright frost: of 280 drawn icy moons, 87 warm by more than 1 K (median of those 10.2 K). No climate
state changes; three drawn moons gain a nitrogen sea and four lose
theirs. The asked moons, Bond albedo and temperature:

| Moon | Before | After |
|---|---|---|
| Ganymede | 0.77, 96.8 K | 0.65, 106.5 K |
| Callisto | 0.76, 88.3 K | 0.61, 98.8 K |
| Titan | unchanged | unchanged |
| Triton | unchanged | unchanged |

**Known departures.** Triton loses its CO₂ ice, though its surface shows
some (Cruikshank et al. 1993, Science 261, 742; Quirico et al. 1999,
Icarus 139, 159): this is the CO₂ half of #590, and its CH₄ half stays
open. A body whose water is beyond the water laws (355 K or more) is not
covered. Dry Io-like moons lose their CO₂ frost to the plasma (#559).
The asked Europas, whose 6 to 10 % of water is a layer
since #1462, store their CO₂ too, with little effect: with the CO₂ they
outgassed before removed, they moved by at most 0.2 K and 0.003 of Bond
albedo. Titan's N₂ comes from the ammonia its interior
decomposes (*Titan's nitrogen* below), though ammonia dissolves in an
ocean as well. Callisto was too bright again from #658, which took
its air, until #560 darkened its ice (*Icy albedo from surface age* below). The table is #1328's; Ganymede and Callisto have moved
since.

**Air of a melted icy moon** (#1554). A moon whose ice melts under a
resonance's heat keeps the N₂ and CH₄ its interior brings up in its air:
over 96 systems drawn (free seeds 1 to 64, `mercury-like` 1 to 32, system
engine 124), 3 of 402 moons have 195 to 348 bar of them over an ocean whose
surface is at 311 to 392 K. Beyond the share a deep ocean already withholds
(`released_under_ocean`, 2 to 17 % here), two sinks are not computed, a
departure:

- **Solution.** With the Henry constants of the NIST Chemistry WebBook
  (0.0014 mol/(kg bar) for CH₄ and 0.00065 for N₂ at 298 K), an ocean at
  equilibrium with its air would hold 11 to 39 % of the CH₄ and 7 to 23 % of
  the N₂, and 150 to 310 bar would be left. The high ends keep the constants
  at 298 K; the low ends extrapolate their laws of temperature (1600 and
  1300 K) to the surface's, past their data.
- **Clathrates.** Under these pressures methane clathrate melts at 289 to
  295 K (Levi, Sasselov and Podolak 2014, eq. 12), below the three
  surfaces. At depth they are not excluded for the coolest of the three.

Nor is the methane of a frozen moon capped at its clathrate's dissociation
pressure: that pressure is already down to 0.06 bar at 150 K (Levi et al.
2014), and Titan keeps 0.083 bar of methane, as a partial pressure, over ice
at 94 K.

**Cold trap** (`cold_trap`). A gas whose triple point lies above the
body's equilibrium temperature frosts onto the ground until its partial
pressure falls to its sublimation pressure, by Clausius–Clapeyron from
the triple point (CO₂ 216.6 K, 5.185 bar, 26.1 kJ/mol; NH₃ 195.4 K,
0.0606 bar, 29 kJ/mol; CH₄ 90.7 K, 0.117 bar, 9.1 kJ/mol; values from
the NIST WebBook from memory, not checked). This is the legacy law; the
rewrite replaces CO₂'s and methane's with `science::volatiles`, the
equations of state's vapour curves and CO₂'s Span & Wagner sublimation
equation (see [radiative-transfer.md](radiative-transfer.md#carbon-dioxide-and-methane-saturation)),
and NH₃'s with values read (study 23, part 3): the triple point at
195.49 K (Gao et al. 2023, J. Phys. Chem. Ref. Data 52,
doi:10.1063/5.0128269, the reference equation of state; abstract) and
0.06060 bar (Fonseca & Lobo 1989, through the NIST Chemistry WebBook),
and below it Clausius–Clapeyron at the sublimation enthalpy of 31.2
kJ/mol measured from 177 to 195 K (Overstreet & Giauque 1937, through
the NIST WebBook). That curve follows the polynomial fit of Fray &
Schmitt 2009 (NH3-1, as Lisse et al. 2021 reproduce it) within 2 %
from 150 K to the triple point, and meets their data point of 1.27e-3
bar at 162.39 K (Karwat 1924, through Fray & Schmitt 2009, as Blakley et al. 2024, *Planet. Space Sci.*,
doi:10.1016/j.pss.2024.105863, quote it) within 5 %; at 80 to 120 K
Blakley et al. measure pressures 1.5 times below Fray & Schmitt's
extrapolation, and the constant enthalpy lies between the two.
Legacy's 29 kJ/mol overstated the pressure four times at 100 K. N₂'s curve is measured
(issue #529): triple point 63.14 K and 0.1253 bar (Angus, de Reuck et
al. 1979 and Jacobsen, Stewart et al. 1986, through the NIST WebBook,
checked), and below it the polynomial fits `ln p = Σ Aᵢ / Tⁱ` of Fray &
Schmitt 2009 (*Planet. Space Sci.* 57, 2053,
doi:10.1016/j.pss.2009.09.011), as Lisse et al. 2021 (*Icarus* 356,
114072, doi:10.1016/j.icarus.2020.114072, supplementary Table 2)
reproduce them (`NITROGEN_ALPHA_FIT`, `NITROGEN_BETA_FIT`): β-N₂ from the triple
point down to the α–β transition at 35.61 K (`NITROGEN_ALPHA_BETA`),
α-N₂ below. Study 24 of the
[Wiki](https://github.com/cyboooooorg/map-generator/wiki/24-surface-cover-audit)
(part 1) read the coefficients again in the arXiv copy of Lisse et al.
(arXiv:2009.02277, appendix Table 2, "from Fray & Schmitt 2009"; B.
Schmitt is a co-author): `N2-1` 12.40, −807.4, −3926, 62 970,
−463 300, 1 325 000 and `N2-2` 8.514, −458.4, −19 870, 480 000,
−4 524 000 (`A₀` to `A₅`, K to the power `i`). Fray & Schmitt's own
paper is closed (the HAL record links an ISTEX copy behind a login), so
the validity range of each fit and which phase each one stands for were
not read: the phase is read off the values (the `N2-2` fit gives 0.1215
bar at the triple point, within 3 % of NIST's 0.1253, the `N2-1` fit
0.317 bar; their slopes give 6.7 to 7.0 kJ/mol over 36 to 60 K for
`N2-2` and 7.6 kJ/mol over 20 to 35 K for `N2-1`, derived), and the
two raw fits are 2.8 % apart at 35.61 K (derived). The transition, 35.61 K, is
Scott 1976 (*Phys. Rep.* 27, 89, doi:10.1016/0370-1573(76)90032-6;
closed, not read), as Tegler et al. 2019 (arXiv:1905.13250, read) quote
it: "In pure N2, this α β transition occurs at 35.61 K (Scott 1976)".
The thermometric measurement of Lipiński et al. 2007 (*Int. J.
Thermophys.* 28, 1904, doi:10.1007/s10765-007-0267-y; closed, its
35.620 K seen only in a search summary) agrees to 0.01 K. Each fit is
pinned to the curve above it (the β fit scaled by about 3.1 % to
NIST's triple point, 0.1253 / 0.1215 bar; the α fit pinned to that
scaled β curve at the transition, which moves it by about 6.1 %,
derived), and under 10 K, where the α polynomial turns
over, the curve goes on with its slope there. It gives 1.4e-5 bar at
37.2 K: Triton's N₂ ice, at 37 to 38 K, is β-N₂. This freezes Titan's
NH₃ (its CO₂ is not outgassed: *Icy bodies keep their CO₂* above).
Above the
triple point the
gas stays; whether it rains out depends on the surface temperature,
which the climate sets. Water is left to the climate, and so are methane
(issue #443) and nitrogen (issue #464): their air moves the surface
temperature they condense at, so the climate condenses them at the
temperature it solves for (`condense`; nitrogen over its own ice, with
activity 1, its liquid above 63.14 K up to its critical point,
126.192 K, Span et al. 2000; see *The nitrogen vapour curves* below).
The CO₂ the cold trap froze out stays on the ground as a
frost wherever the surface is cold enough to keep it (below CO₂'s
triple point, beyond what the air can take back at the surface's
sublimation pressure), and the frosts of N₂, CH₄ and CO₂ brighten the
body's Bond albedo (`albedo::cover`: 0.75, covering the share
`frost / 0.02 bar` of the disc), as does a heat pipe's volcanic SO₂
frost (0.63, see *Volcanic SO₂*).

**How the rewrite computes the cold trap** (`science::volatiles`,
`co2_frost_pressure`, `ammonia_frost_pressure`; `system::planet::air`).
The CO₂ and the NH₃ of the kept air are each held to their frost pressure at one combined
equilibrium temperature, the fourth root of the sum of every star's
`T_eq⁴` (`science::orbit::combined_equilibrium`, recorded as
`planet.equilibrium-temperature`; one star's own with a single star), which the
CO₂ storage test and the methane line read too. The air
keeps weights, so each keeps the weight whose partial pressure, over the
air as it stands (its photolysed methane, its washed SO₂), is its frost
pressure (`science::surface::cold_trapped`, the closed form of *Weights
and partial pressures*, the two in rounds since each raises the other's
share; issue #749: the trap capped the weight itself before, which left
a trace CO₂ in an N₂ air at 28/44 of its frost pressure, Callisto's
4.88e-6 bar becoming 7.66e-6 bar by weight). The step records
`planet.air.trapped.co2` and `planet.air.trapped.nh3`, each citing the
kept gas, the rest of the air and the equilibrium temperature, and
`planet.air.frozen-co2`, citing the kept and the trapped CO₂. What
the trap leaves is what the photochemistry reads. Where it departs from
legacy: the frost curves of CO₂ and ammonia are the sourced ones above;
`condense` (the climate's condensation of methane and nitrogen at the
surface temperature, `science::surface::condense`) belongs to the climate
solver of 2d-3a, so the air of this section keeps them whole.

**Photochemistry** (`photochemistry`, after the cold trap, on what is
still gas). The star's ultraviolet photolyses NH₃ into N₂ and hydrogen,
which escapes: `2 NH₃ → N₂ + 3 H₂`, the nitrogen conserved. Atreya,
Donahue & Kuhn 1978 (*Science* 201, 611,
doi:10.1126/science.201.4356.611; abstract read) find that "if NH₃
outgassed from Titan it should have been converted to a dense N₂
atmosphere during the lifetime of the satellite", about 20 bar; Yung et
al. 1984 (§ VI d) find "no compelling evidence" for the warm early
climate that conversion needs, so Titan's N₂ from its NH₃ is a
departure the law keeps. The chain's partial pressures are weight
pressures (`column_pressure`: mass times gravity over area), so the N₂
gained is the NH₃ lost times the mass ratio `N2_PER_NH3` =
`N2_MOLAR_MASS / (2 · NH3_MOLAR_MASS)` = 0.8224, a definition (legacy
wrote 28/34, 0.13 % higher). CH₄ survives only where the equilibrium
temperature is under 150 K: there water is frozen out so deep that none
reaches the upper air (the sublimation pressure of ice is 6.1e-11 bar
at 150 K, by Feistel & Wagner 2007 as Lisse et al. 2021 reproduce it);
above it, OH from water's photolysis oxidises the methane, which is set
to zero (the CO₂ it would make is not added). Life's methane is added
later. Methane's photolysis by the ultraviolet comes before the cold
trap (above).

**How the rewrite computes the photochemistry**
(`science::photochemistry::nitrogen_from_ammonia`, `methane_survives`;
`system::planet::air`). After the trap, the ammonia left becomes N₂ at
`N2_PER_NH3` and methane is kept only under `METHANE_SURVIVES`. The
nodes are `planet.air.photochemistry.n2` (citing the kept N₂ and the
trapped NH₃), `.nh3` (the trapped NH₃) and `.ch4` (the photolysed
methane and the equilibrium temperature); the partial pressures of the final air are
these nodes and the trapped CO₂ (for a giant's moon, what the plasma
leaves of them, `planet.air.spared.<gas>`, #559), so each gas's tree reads in
chain order (outgassed, shoreline-kept, then photolysed, trapped or
photochemistry, as the gas goes through them). Where it
departs from legacy: `N2_PER_NH3` comes from the molar masses
(0.8224, not 28/34), and the rewrite's Earth has 0.7458 bar of N₂ (0.483
before the photochemistry), the target below, on which
`NITROGEN_RECYCLED_UNDER_PLATES` is fitted.

**Calibration of `METHANE_SURVIVES`** (150 K; study 23, part 2). Titan
(about 82 K) keeps its methane, Mars (about 207 K) and an abiotic Earth
(255 K) keep none; the ice's sublimation pressure is 2.2e-25 bar at
82 K and 4.6e-6 bar at 207 K, so any line in between keeps the picture,
and 150 K is kept from legacy. Searched and not found: a temperature, or
an equilibrium temperature, at which abiotic methane stops being
oxidised by the OH of water vapour; the studies of methane's lifetime
are about Earth's oxidising air, and Yung et al. 1984 feed Titan's
oxygen chemistry from an external flux of water (6.1e5 cm⁻² s⁻¹, Table
5B), not from its own.

**Earth's N₂ target** (study 23, part 5). The chain's N₂ is a weight,
so its target is the weight of Earth's N₂: 78.08 % by volume with a
mean molecular weight of 28.97 (NASA Earth fact sheet) is 0.7551 of the
mass of the dry air, 5.1352e18 kg (Trenberth & Smith 2005, *J. Climate*
18, 864, doi:10.1175/JCLI-3299.1; abstract), so 3.878e18 kg of N₂,
which weighs 0.746 bar at 9.80665 m/s². The 0.78 bar quoted elsewhere
is its share by volume times a bar.

**Weights and partial pressures** (issue #749). The system keeps an air
as the weights of its gases, `w_i = m_i g / (4 π R²)`
(`science::radiation::gases::Weights`): weights add as masses do, the
dry air's surface pressure is their sum, and a gas that comes or goes
leaves the others' weights as they were. A gas's partial pressure, its
share of the moles times the pressure, is not additive: with `n_i` moles
per area, `p_i = x_i p = n_i g M̄ / A`, which moves with the mean molar
mass `M̄` whenever any other gas comes or goes. The laws that read a
partial pressure (the column, the shortwave budget, the saturation of a
condensing gas, the sea's dissolved nitrogen) read the weights of the air
as it is when they read it (definitions, from `n_i = m_i / M_i` and a
column's weight being its pressure):

```text
p_i = x_i Σ_j w_j,    x_i = (w_i / M_i) / Σ_j (w_j / M_j)    (Weights::partial_pressures)
w_i = p_i M_i / M̄,    M̄ = Σ_j p_j M_j / Σ_j p_j               (PartialPressures::weights)
```

the sums over the dry gases; the water vapour is kept apart, as the
column takes it: a pressure added to the dry air's. Its one meaning, at
every stage, is its weight taken as its pressure at the surface (the
column's convention, `p = Σ w_dry + e`, so the surface pressure stays
the sum of the weights): the chain's runaway steam is the weight of the
water in its air (`planet.air.outgassed.h2o`, `planet.air.kept.h2o`),
and a wet climate sets it to the saturation pressure at its surface
(`surface_vapour`), the vapour weighing what it presses
(`planet.climate.air.h2o`). That is exact for a pure steam air; in a
mixed air the vapour's partial pressure would be `M̄ / M_H₂O` of its
weight (a departure kept from the column; a runaway's 270 bar of steam
over 50 bar of CO₂ would press about 10 % more than it weighs). A measured air given
by its shares by volume becomes weights through the second line: Earth's
78.08 % N₂ and 9340 ppm Ar by volume (NASA Earth fact sheet) are 0.7555
and 1.289 % of the mass among N₂, O₂ and Ar alone, the 0.7551 and 1.288 %
above within the 0.04 % of the air those three leave out.

*A gas capped at its saturation.* A condensing gas keeps the weight `w`
whose partial pressure is its cap (its saturation times its activity),
the other dry gases' weights held. With `A = Σ_j w_j / M_j` and
`B = Σ_j w_j` over the others, its partial pressure is
`(w/M) / (A + w/M) · (B + w)`, which rises with `w`; setting it to the
cap gives

```text
w² + (B − cap) w − cap A M = 0
```

whose positive root is the weight kept (`Weights::weight_at`, taken as
`2 cap A M / ((B − cap) + √((B − cap)² + 4 cap A M))` when `B` exceeds
the cap, so that it does not cancel). A pure gas keeps its cap. Checked
by hand on a Titan: over 1.422 bar of N₂ by weight (`A` = 0.05076,
`B` = 1.422) a methane capped at 0.08 bar keeps 0.0469 bar by weight
(`w² + 1.342 w − 0.06515 = 0`), whose partial pressure reads back
0.0800 bar. Scaling the methane's weight by its partial pressure's share
instead (keeping `cap / p_CH4` of it) would leave it 40 % over its cap
in the air its condensation leaves, the N₂'s share having grown.

*How the climate uses them.* The climate's air is weights end to end:
its inputs are the chain's weights, it records weights
(`planet.climate.air.*`, `timeline::Atmosphere::partial`), and each law
that reads a partial pressure converts the whole air it is given at the
moment it reads it: the longwave column (`outgoing_longwave`,
`surface_temperature`), what the surface absorbs (`absorbed`), the
shortwave budget, the moist plateau, the sulphuric deck and the ozone
column. The partial pressures are never stored and get no node of their
own. A gas that condenses keeps its exact weight through the closed form:
`condense` caps the N₂, the CH₄ and the Ar each over the others held, in
rounds until no weight moves by more than `CONDENSE_SETTLED` (1e-12 of
it; two gases that condense together, as a Triton's N₂ and Ar, each
raise the other's share as it leaves); the frost takes back from the
ground only the CO₂ or SO₂ weight that its sublimation pressure lets
into the air (`frost`); a CO₂ collapse keeps the weight whose partial
pressure is CO₂'s saturation (`collapsed_climate`). The sea's
dissolved nitrogen reads the N₂'s partial pressure, and whether an air
is a Titan's reads its total, a sum of weights.

*How the chain uses them.* The chain's steps add and scale weights. The
two that read a partial pressure convert the same air, as it stands
when they run (its kept gases and its photolysed methane): the wash-out
first, whose oxidising threshold (`OXIDISING_O2`, a twentieth of
Earth's O₂ by volume) reads the O₂'s partial pressure, with the SO₂ the
shoreline kept before it and as its column the surface pressure, the
sum of the weights; then the cold trap (`cold_trapped`, *How the
rewrite computes the cold trap*), with the SO₂ washed. The chain's O₂ is 0 until
life gives it some (the second solve, which runs after this step), so the
wash-out's reading moves no reference body; the trap moved Callisto's CO₂
alone among them, before #1328 kept it in the ice.

**Calibration of `NITROGEN_RECYCLED_UNDER_PLATES`** (0.7965; studies 23,
part 5, and 28). Study 23 fitted it first: legacy's 0.8 gave the
rewrite's Earth 0.804 bar of N₂, 7.8 % over the target; the chain's N₂ on
Earth was proportional to the share kept, `1 − x` (0.804 bar at 0.8,
0.748 at 0.814, 0.746 at 0.8145, by running the chain on the reference
Earth), so `x = 1 − 0.2 × 0.746 / 0.804`; four digits, 0.8145, gave
0.7458 bar, 0.746 to the three digits of the target, and Earth's total
moved from 52.83 to 52.77 bar (its CO₂, 52.03 bar before the thermostat,
did not move). The current value, 0.7965, is the refit below; no other
reference body has plates. Searched and not found: a measured share of the
outgassed nitrogen that subduction returns. Goldblatt et al. 2009
(doi:10.1038/ngeo692, abstract) and Johnson & Goldblatt 2015
(doi:10.1016/j.earscirev.2015.05.006, abstract) put several times the
air's nitrogen in the mantle, which supports a large return without
giving one (study 21, part 5). The test keeps Earth's N₂ within 10 % of
0.746 bar: the target is sourced, the 10 % is the test's own tolerance.

**Refit (study 28, #679).** Earth's ocean, formed in a 200 K disc, no
longer carries N₂ ice (*Titan's nitrogen* below), which was 8.85 % of its
N₂: 0.8145 gave 0.6799 bar, still inside the 10 %, but off the target the
share is fitted on. The same method, `x = 1 − 0.1855 × 0.746 / 0.6799`,
kept to four digits, gives 0.7965 and 0.7458 bar again; Earth's NH₃ path
does not move (above NH₃'s triple point the photochemistry already turned
all of it into N₂).

**Titan's nitrogen** (study 28 of the
[Wiki](https://github.com/cyboooooorg/map-generator/wiki/28-titan-nitrogen-audit),
issue #679). Titan's air is 1.467 bar at the surface (Fulchignoni et al.
2005, doi:10.1038/nature04314), 5.65 % of it CH₄ by volume (Niemann et
al. 2010, doi:10.1029/2010JE003659), so 1.384 bar of N₂ by volume and,
the chain's partials being weights (*Earth's N₂ target*), 1.418 bar by
weight: 1.467 bar times the mass share of N₂, `0.9435 × 28.014 /
(0.9435 × 28.014 + 0.0565 × 16.043)` = 0.9669, the surface's composition
standing for the column's; its CH₄ weighs 0.049 bar. Titan accreted almost
none of it as N₂: its ³⁶Ar/¹⁴N is more than five orders of magnitude
under the Sun's (Niemann et al. 2005, as Mousis et al. 2009, ApJ 691,
1780, doi:10.1088/0004-637X/691/2/1780, arXiv:0810.0308, § 1, quote it),
"an indication that only an unsubstantial amount of N₂ could have been
accreted", argon being trapped in ice at colder temperatures than N₂
(Scherf et al. 2020, *Space Sci. Rev.* 216, 123,
doi:10.1007/s11214-020-00752-0, arXiv:2011.00973, § 3; read). Its
¹⁴N/¹⁵N, 167.7, points to ammonia ice (Mandt et al. 2014, as Scherf et
al. summarise it), with perhaps up to half from organics (Miller et al.
2019). The building blocks lost their N₂ in Saturn's subnebula at
about 50 K and kept their CH₄ clathrate and NH₃ hydrate (Mousis et al.
2009, § 3.1; Anderson, Mousis & Ronnet 2021, arXiv:2102.03230,
abstract).

The rewrite's chain gave the reference Titan 2.876 bar of N₂ (4.99 bar
in all, 3.15 after `condense`, and a climate at 104.8 K), 99.8 % of it
from comet 67P's N₂ ice (`ICE_N2` on its 6.05e22 kg of water, times
`LID_SHARE`), 0.005 bar from its rock, and nothing from its NH₃, which
the cold trap freezes at 82 K. Its inputs are not the cause (the core
fraction from 0.10 to 0.40 moves the N₂ by −2.6 % to +5.6 %). Two laws make
Titan's N₂ from its ammonia instead:

- **The ice-N₂ gate** (`science::volatiles::traps_nitrogen`,
  `disc_temperature`). Ice traps N₂ only when it forms under 30 K
  (`NITROGEN_TRAPPING_TEMPERATURE`): comet 67P's N₂/CO "suggests that
  cometary grains formed at low-temperature conditions below ~30 kelvin"
  (Rubin et al. 2015, *Science* 348, 232, doi:10.1126/science.aaa6100,
  abstract), and "Accretion of N₂ can only occur at low temperatures
  (e.g., <30 K)" (Glein 2023, *Icarus*, arXiv:2306.06350, § 3.1; read),
  which Pluto's N₂ needs. The temperature is the disc's where the ice
  formed, not today's equilibrium (which would put the line past 72 au
  and strip Pluto): the average midplane profile `T = 200 K (r / 1 au)^-0.62`
  (Andrews & Williams 2007, *ApJ* 659, 705, as Öberg, Murray-Clay &
  Bergin 2011, *ApJL* 743, L16, arXiv:1110.5567, eq. 1, adopt it;
  `DISC_TEMPERATURE_AT_ONE_AU`, `DISC_TEMPERATURE_INDEX`), for a
  Sun-like star. Another host heats its disc as Hayashi's thin disc
  does, `T ∝ L^¼` at a fixed distance (Hayashi 1981, *Prog. Theor. Phys.
  Suppl.* 70, 35, eq. 2.3, not reached; as Ida & Lin 2005, eq. 4, and
  Kennedy & Kenyon 2008, p. 3, "T⁴_disk ∝ L⋆ a⁻²", quote it, read;
  `DISC_LUMINOSITY_INDEX`): `T = 200 K (L / L☉)^¼ (r / 1 au)^-0.62`.
  Öberg et al. say only that "a more luminous star will heat the disk
  further"; the power is Hayashi's. Around the Sun the N₂ line falls at
  21.3 au: Saturn's ice (49 K) and Jupiter's (72 K) carry no N₂,
  Neptune's (24 K) and Pluto's (20 K) do. It moves with the host as
  `L^(1 / (4 × 0.62))`: 3.3 au round a host of 0.01 L☉, 33 au round one
  of 3 L☉. The gate reads the host's present luminosity (the primary
  source, whose mass places the ice line), the only one the timeline
  holds, as Hayashi took the young Sun's at today's "for simplicity"
  ([giant planet placement](giant-planet-placement.md)). Earth's ocean,
  from a 200 K disc, carries none either: its nitrogen is chondritic
  (Marty 2012, as cited by Scherf et al. 2020, § 1). The chain records
  the disc's temperature (`planet.volatiles.disc-temperature`, from the
  semi-major axis and the host's luminosity) and the gate
  (`planet.volatiles.ice-traps-n2`), from which the outgassed N₂
  derives.

  **Two discs, two epochs.** The model's ice line, 2.7 au round the Sun
  (`orbit::ICE_LINE_OF_THE_SUN`), is where Hayashi's thin disc, lit at
  the main-sequence luminosity, reaches water's 170 K (Ida & Lin 2005,
  eq. 4 and the text of eq. 12, "T = 170(a/a_ice)^-1/2 K"; Kennedy &
  Kenyon 2008, Fig. 1, "a at Tmid = 170 K"). The gate's disc is the
  observed average midplane, colder: 108 K at 2.7 au, its water snowline
  (135 K, Öberg et al. Table 1) at 1.9 au. The two do not contradict
  each other: a disc's snow line moves inward as it ages, and Kennedy &
  Kenyon's crosses "the canonical distance of 2.7 AU at 5 × 10⁵ yr" for
  the Sun, their snow line differing from Ida & Lin's because the latter
  "is based on the main-sequence luminosity [...] and an optically thin
  disk" (p. 3). The ice line places where a giant's core gathers ice;
  the gate asks how cold the ice was when it formed, which the colder,
  observed midplane answers. Anchored on the ice line instead (170 K at
  2.7 au), the N₂ line would fall at 44 au with the profile's slope (86
  au with Hayashi's), and Pluto's and Triton's ice would lose the N₂
  they hold (study 28).
- **The NH₃ the interior decomposes** (`science::outgassing::decomposed`,
  `AMMONIA_DECOMPOSED`). Glein 2015 (*Icarus* 250, 570,
  doi:10.1016/j.icarus.2015.01.001) builds Titan's N₂ from the NH₃ its
  interior decomposes, `2 NH₃ → N₂ + 3 H₂`, outgassed as N₂:
  `n_N2 = ε (ξ/2) (n_NH3/n_H2O) (f_H2O/µ_H2O) M`, with an outgassing
  efficiency `ε` of 0.8 to 4.8 % from Titan's argon and a reaction
  progress `ξ ≤ 1` (Erkaev et al. 2020, MNRAS, arXiv:2010.12342, eqs.
  41-42 and Table 2, read; Glein's paper itself not reached). The model's
  `ε` is the regime's share times the share under the ocean; the new law
  sends `ξ` of the NH₃ the interior brings up to the air as N₂ (at
  `N2_PER_NH3` of its mass), the rest going on as NH₃ to the cold trap
  and the photochemistry. Above NH₃'s triple point the photochemistry
  makes the same N₂ of it, so the law changes nothing there.

**Calibration of `AMMONIA_DECOMPOSED`** (`ξ` = 0.224; study 28, refit
in study 89 § 8). Fitted on Titan's N₂ by weight, 1.418 bar, on the
reference Titan of the `titan-like` archetype's sourced composition (an
iron-free hydrated core of Petricca et al. 2025 under 32.8 % water,
inside the 21 to 36 % of Fortes 2012's interiors as Erkaev et al. 2020,
Table 2, tabulate them; #534): its N₂ is its rock's 0.0045 bar plus `ξ`
times the 6.297 bar of N₂ its 7.656 bar of kept NH₃ would make, so `ξ =
1.4135 / 6.297 = 0.2245`, kept to three digits (1.415 bar). On the
earlier fixture (45 % water, Sohl et al. 2003, and an unsourced iron
core) it was `1.413 / 11.807 = 0.1197`, kept as 0.120. The fit absorbs
the reference Titan's other inputs. The model's `ε ξ`, 0.2 × 0.224 =
4.5 %, sits inside the 0.8 to 4.8 % Glein's `ε` gives at `ξ = 1`: a
consistency, not a source. Searched and not found: a
measured or bounded `ξ` other than Glein's `ξ ≤ 1` (Scherf et al. 2020,
Erkaev et al. 2020, Glein 2023). Left out of the fit: Titan's full escape.
For an atmosphere outgassed after Titan formed, as Glein's is, Erkaev et
al. 2020 (Table 3) find Titan lost 0.48 to 0.62 times its present air
for a slowly rotating young Sun and 0.48 to 2.02 for a moderate or fast
one (2.22 and 15.73 are their losses for an air present from the
start). The fit counts only what the model's shoreline takes, 22 % of
what Titan outgasses, 0.28 times its present air. With Erkaev et al.'s losses in its place `ξ` would
be 0.26 to 0.53, so the fitted 0.224 lies below that range. Saturn's plasma
(#559) takes less than 1 % of the asked Titans' air and does not close that gap.

**The nitrogen of organics** (study 96 of the
[Wiki](https://github.com/cyboooooorg/map-generator/wiki/96-titan-organic-nitrogen),
#690). The model has no reservoir of organic nitrogen: `ξ` is an effective
share that also holds the N₂ organics gave Titan. The sources place the
organics in the rock, and none gives them per kilogram of ice: 20 to 28 % of a core of L/LL rock
(Dunaeva et al. 2025, abstract), 45 % of comet 67P's dust (Bardyn et al.
2017, as Miller et al. 2019 quote it). Heated in water at 350 °C, the
organics of the Murchison meteorite release about 8 g of nitrogen per
kilogram, about a third of theirs, as NH₃ (Miller et al. 2025, Table 9), so
it too must be decomposed to N₂. At 24 % of organics, outgassed as the
ice's NH₃ is, `ξ` would be 0.133 and organics would give about 40 % of Titan's
N₂, near the half that its ¹⁴N/¹⁵N and ³⁶Ar/N suggest (Miller et al. 2019)
and the 40 % of Miller et al. 2025.

The reservoir is left out because nothing observed tests it. Titan is what
`ξ` is fitted on. Ganymede-like and Callisto-like moons would lose 11 to
24 % of their N₂, less than the volatiles' drawn spread, and the real ones
are airless. And if the organics came with the ice instead (Reynard & Sotin
2023, abstract: "originally mixed with ice in a rock-free precursor"), the
refit of `ξ` would cancel them on every body cold enough to freeze its NH₃.

**Effect of the refit on the reference bodies** (#534, with the
methane pulse of #1070; the bare air before the climate, before and
after). Titan, on its sourced composition: N₂ 1.422 to 1.415 bar, CH₄
2.11 to 0.0569 bar (the pulse, *Titan's methane stock* above), 3.54 to
1.472 bar in all; its climate settles at 92.97 K and 1.461 bar with its
seas since the haze of #1413 (96.35 K and 1.472 bar, without them,
before; 96.11 K and 1.4885 bar before the refit), and at 87.34 K and
1.436 bar since methane condenses in the column's adiabat (#744): the
RCE loop's climate, kept since it settles; the albedo fixed point alone
gives 90.14 K and 1.4465 bar (+0.24 K from #1425, −2.83 K from the
adiabat, about −5.6 K in all, 2.8 K of it from the loop now balancing). Since its
haze's disc takes more light (#1402) the albedo fixed point gives 90.61 K
and 1.449 bar, and the loop, run until it settles (#1431), 89.14 K and
1.442 bar, then 89.21 K and 1.443 bar since #1451, and 90.44 K and
1.448 bar since its air holds hydrogen (#720); 90.46 K since the
equilibrium sets the surface (Wiki study 83), and 91.74 K and 1.454 bar
since it no longer alternates from level to level (#1505), then 94.66 K
and 1.471 bar since its haze's fallout darkens its ice (#1550).
Callisto: N₂ 0.030 to 0.055 bar. The Triton-like body takes the sourced
Titan's composition; its climate, set by the N₂ frost, settles at 38.27
K (38.17 K). Earth, Venus and Mars do not move.

The asked Titan (`titan-like`, drawn in its system, seeds 1 to 8) pinned
its N₂ and NH₃ factors at 1 when #1372 aimed its methane at the stock
seen on Titan, 0.0567 bar (*Titan's methane stock* above): pinned alone,
the stock went from 0 to 1.30 bar and seeds 3 and 4 collapsed to frost
(0.17 bar, 64.9 K). With #1372 the photolysed stock became 0.05675 bar
on every seed, from 5.8 to 12.2 bar of methane outgassed, and the eight
kept 1.26 to 1.79 bar of air at 86.3 to 92.1 K with 0.0175 to 0.0406 bar
of methane in the air, the rest condensed (seeds 3 and 4: 88.9 and 89.0
K, 1.26 and 1.27 bar). Since #1441 it also aims its pressure at 1.467
bar by scaling NH₃: the eight kept 1.466 to 1.468 bar at 87.2 to 92.1 K
with 0.0202 to 0.0409 bar of methane in the air; since the equilibrium
sets the surface (Wiki study 83), 1.465 to 1.470 bar at 87.2 to 93.6 K
with 0.0203 to 0.0490 bar (before #1505 and #1550); since #1550, with 1.3
times the stock seen (`TITAN_STOCK_FACTOR`), 1.464 to 1.469 bar at 91.0
to 96.4 K with 0.0356 to 0.0688 bar. The drawn icy moons
take their N₂ from ammonia, whose share goes from 0.120 to 0.224 (about
×1.86): Callisto-like 0.025 to 0.735 bar on main, 0.047 to 1.370 bar
here; Ganymede-like 0.105 to 3.575 bar, 0.193 to 6.669 bar; the
Triton-like and Europa-like moons do not move.

**Effect on the reference bodies** (#679; the bare air before the
climate, before and after). Titan: N₂ 2.876 to 1.422 bar, CH₄ unchanged
(2.11 bar photolysed), 4.99 to 3.54 bar in all; on the chain's own air
its climate settles at 94.24 K and 1.512 bar, where it settled at
104.84 K and 3.15 bar (measured 93.65 ± 0.25 K and 1.467 bar). Its seas hold
hydrocarbons, and its air kept 0.091 bar of CH₄, then a partial
pressure the climate read as a weight. Since the climate keeps its air
in weights (#749) its CH₄ is a weight too: the climate caps it at the
weight whose partial pressure is its activity times its saturation
pressure (`condense`), and the measured air by weight is 1.418 bar of
N₂ and 0.049 bar of CH₄ (0.083 bar of CH₄ by volume). Earth: its ocean's N₂ ice was 8.85 % of its N₂,
0.7458 to 0.6799 bar; `NITROGEN_RECYCLED_UNDER_PLATES`, fitted on that
target, is refitted (above). Callisto: 0.060 to 0.030 bar. A Triton-like
body (0.0036 M⊕ at 30 au) keeps its ice N₂ and gains its NH₃'s, 0.338 to
0.504 bar; its climate, set by the N₂ frost, does not move (38.17 K).
Venus and Mars carry no ice and do not move.

Departures: the disc profile is an average of observed discs, not the
Sun's. It reads the host's present luminosity, not the one at the
formation of its ice: a young star is brighter (Kennedy & Kenyon 2008
follow it on pre-main-sequence tracks), and a host that has left the
main sequence would heat the disc of its planets' past. A body is placed in the disc at its present
orbit, as the ice line places it, so a water world that migrated in from
beyond the ice line (`Drawn::is_water_world`) has its ice gated at its
present, warmer orbit and carries no N₂ ice. `ξ` is fitted on one body
and absorbs its inputs. The climate's CH₄ is a partial
pressure where its N₂ is a weight. Titan's organics (Miller et al. 2019)
are not a nitrogen source of their own: `ξ` holds their part (*The
nitrogen of organics* above).

Calibration targets, through the whole chain from the reference bodies'
inputs (volatiles of the rule, no scatter) round the Sun at 4.6 Gyr (the
Earth row and the rewrite's values below it are at 4.567 Gyr):

| Body | Result | Target | Observed |
|---|---|---|---|
| Venus | 87 bar, 98 % CO₂, 1.7 bar N₂ (legacy's, read as weights) | 60 to 120 bar, CO₂ over 90 %, N₂ 1 to 6 bar | 92 bar, 96.5 % CO₂, about 3 bar N₂ (by volume) |
| Earth | 0.7458 bar N₂, no CH₄ or NH₃ (52 bar CO₂ before the thermostat) | N₂ 0.746 bar within 10 %; CH₄ and NH₃ under 1e-3 bar | 0.746 bar N₂ by weight (0.78 by volume) |
| Mars | 0.006 bar (legacy scaled its CO₂ to the real 6.1 mbar with `MARS_CO2_FACTOR`, not ported; 0.014 bar from the rule alone) | 0.002 to 0.05 bar | 0.006 bar |
| Titan | 2.2 bar, 95 % N₂, 0.11 bar CH₄ after the climate (6.3 bar before it condenses) | 0.5 to 5 bar; CH₄ over 0.01 bar | 1.5 bar, about 5 % CH₄ |
| Ganymede, Callisto | no CH₄ (0.15 and 0.47 bar before photolysis) | CH₄ under 1e-3 bar | airless |
| Mercury, Moon | under 1e-8 bar | under 1e-4 bar | exospheres |

The Earth row is the rewrite's; the other results are `legacy-final`'s,
after its climate where the row says so. The rewrite's chain, before
the climate (2d-3), gives Venus 89.5 bar, 98 % CO₂ and 1.75 bar N₂ by
weight, which are 96.9 % CO₂ and 3.05 % N₂ of its moles (a partial
pressure of 2.73 bar of N₂; the tests compare the partial pressures
with the shares by volume, #749);
Titan 1.472 bar, of which 1.415 bar N₂ and 0.0569 bar CH₄ (3.54 bar,
of which 1.422 bar N₂ and 2.11 bar CH₄, before #534 and #1070; 4.99 bar
and 2.88 bar of N₂ before #679); Callisto 0.055 bar of N₂ and no CH₄. Titan's
target in the rewrite is its N₂ by weight, 1.418 bar within 10 %, and its bare N₂
and photolysed CH₄ within legacy's 0.5 to 5 bar (*Titan's nitrogen*).

As planets round the Sun, the reference moons above have a shortcoming,
outside the targets: Ganymede keeps 0.016 bar of N₂ and Callisto, to
which the core model gives a weak deep dynamo, 0.047 bar, where both are
airless. Before methane photolysis they also kept 0.15 and 0.47 bar of
CH₄. As moons (below), they come out airless.

**Moons** (`planet::derive_moon_model`). *Legacy, but for the second of
the two rules below, which the rewrite ports (#658).* A round moon goes through the
same chain under its star's light at its planet's orbit (the same XUV
fluence and shoreline), with two rules of its own:

- *Born warm, no hypervolatiles.* A moon born in its planet's disk keeps
  the ammonia, methane and nitrogen of its ices only when its planet's
  equilibrium temperature is under 100 K (`HYPERVOLATILES_MAX_K`). Titan's
  nitrogen came from ammonia ice of the protosolar disk (Mandt, Mousis,
  Lunine & Gautier 2014, *ApJ Letters* 788, L24,
  doi:10.1088/2041-8205/788/2/L24), which Saturn's cold subnebula let its
  moons keep (Mousis, Gautier & Bockelée-Morvan 2002, *Icarus* 156, 162,
  doi:10.1006/icar.2001.6782); Jupiter's warmer one did not. Both DOIs
  were checked against Crossref; the papers were not read beyond their
  titles and abstracts. The planet's equilibrium temperature stands for
  its disk's. **Calibration**, no source, for 100 K: it sits between
  Jupiter (112 K, Ganymede and Callisto airless) and Saturn (83 K, Titan
  with its N₂), set there so that these moons come out as themselves. A
  captured moon (a body from beyond the ice line, Triton) keeps these
  ices; a moon born of an impact, or without ice, draws as a planet. The
  amounts kept are the planet rule's (1 % of the ice in NH₃ and in CH₄),
  which give Titan its nitrogen. The rewrite draws a giant's moons
  (#1296) as it draws planets, without this rule: its Titan, planet or
  moon, takes its nitrogen from the share of its NH₃ its interior
  decomposes, its ice carrying no N₂ (*Titan's nitrogen* above).
- *Inside a giant's magnetosphere, no shield.* A moon of a giant (a host
  of 10 M⊕ or more) meets the unshielded escape whatever its own dynamo:
  the giant's corotating plasma reaches its upper air (Kivelson et al.
  2004, in *Jupiter: The Planet, Satellites and Magnetosphere*, ch. 21,
  not checked). **Calibration**, no source, for taking every giant's
  magnetosphere as enclosing its moons: it leaves Io airless (the core
  model gives it a dynamo, which the real Io lacks, and with it Io kept
  about 0.01 bar of N₂). The Moon, whose host is the Earth, keeps the
  planet rule. The rewrite ports the rule (#658, below).

**The rewrite's giant moons, without their shield** (#658;
`system::planet::air`, step 2). A moon whose planet weighs `UNSHIELDING_HOST`
or more meets the shoreline as a body without a dynamo, with the same factor
`UNMAGNETISED_ESCAPE` of 2. Its core keeps its dynamo and its field: only the
air ignores them. The share kept cites the planet's mass. **Calibration of
`UNSHIELDING_HOST`** (10 M⊕, the user's choice of 2026-12-30): the mass where
the mini-Neptunes end. No source gives a mass, nor takes every giant's
magnetosphere as enclosing its moons. In the measurement below, no moon changes
round a planet under 89 M⊕, so 30 M⊕ would give the same result there; but
only two moons with a dynamo orbit a planet of 10 to 89 M⊕, and both keep all
their air under either rule.

Measured with system engine 125, without and with this rule, on free seeds 1 to 32 and seven
asked moons over seeds 1 to 8 (88 systems, 377 distinct moons, those shared by
several requests counted once): 67 moons move by more than 1 K, 43 colder and
24 warmer. The colder ones lose their air's greenhouse or their dark ice; the
warmer ones all reflect less light, such as the Io of seed 4 (97 to 118 K, its
albedo from 0.75 to 0.33). Two hydrocarbon seas go, and one water sea: a moon
of a 1027 M⊕ planet (free seed 2) goes from 2.8 to 0.32 bar and from 280 to
236 K, and freezes. Of the 91 moons of the free seeds' planets of 10 M⊕ or more, 9 move by more
than 1 K, and those with more than 0.01 bar go from 51 to 45.

| Asked moon, seeds 1 to 8 | Air before, bar | Air after, bar |
| --- | --- | --- |
| Callisto | 0.047 to 1.37 | 0.0007 to 0.030 |
| Ganymede | 0.19 to 6.7 | 0.004 to 0.21 |
| Io | up to 0.049 | up to 0.0013 |
| Europa, Titan, Triton, Enceladus | unchanged | unchanged |

These last four have no dynamo in the model, so they had no shield to lose.
Known departures:

- The real Ganymede and Callisto have only exospheres. Since system engine 132
  the plasma takes what is left (#559, *Plasma loss of a giant's moon* above).
- Seven Callistos of eight and two Ganymedes of eight fall under the 0.01 bar
  of the old fallout's rule (*Ice under an old fallout* below). Their ice was
  bright again, 0.60, until system engine 130 gave the ice of an airless moon
  its age (*Icy albedo from surface age* below).
- The rule is all or nothing at the planet's mass, and does not see how far the
  moon is: one outside the magnetosphere loses its shield too.

Through `derive_moon_model` (G2V, 4.57 Gyr, seed 1, the moons' real
masses, ice shares and orbits):

| Moon | Result | Observed |
|---|---|---|
| Titan | hydrocarbon world, 93.5 K, 1.43 bar, 94 % N₂, 0.083 bar CH₄ (5.8 %) | 93.7 K, 1.47 bar, 5.7 % CH₄ |
| Ganymede, Callisto | exospheres of 3e-12 bar (CO₂), 116.6 K, Bond albedo 0.19 (alone, out of resonance, Ganymede keeps one old unit, Callisto's; in its chain, 0.45 and 102 to 108 K) | exospheres of 1e-12 (O₂) and 7.5e-12 bar (CO₂); Bond albedo about 0.4 and 0.2 |
| Io | heat pipe, 9.3e-10 bar of SO₂ over its SO₂ frost (N₂ and CO₂ an exosphere of 3e-12 bar), 105.2 K, Bond albedo 0.63 | heat pipe, SO₂ of about 1e-9 bar, Bond albedo 0.63 under SO₂ frost |
| Europa | exosphere of 3e-12 bar (CO₂), 96.1 K, Bond albedo 0.63 | exosphere of about 1e-12 bar (O₂), Bond albedo about 0.62 to 0.68 |
| Triton | 1.7e-5 bar of N₂ over its frost at 37.5 K, Bond albedo 0.75 | 14 ± 1 µbar (1.4e-5 bar) of N₂ (Gurrola 1995, refining Tyler et al. 1989) at 38 K (Tyler et al. 1989), Bond albedo 0.82 ± 0.05 (Hillier et al. 1990) |
| Moon | 1e-12 bar | airless |

Over five seeds Titan ranges from 1.1 to 8.7 bar (its volatiles scatter
by 0.3 dex). Io's N₂ and CO₂ are an exosphere on every seed (Jupiter's
plasma torus exhausts them, see *Non-thermal loss*); its air is the
SO₂ of its volcanic frost (see *Volcanic SO₂*). Triton's N₂ is its frost's vapour
pressure at its surface temperature, which the frost's own albedo sets
(issue #464; before, the cold trap held it at the equilibrium
temperature under the reference albedo 0.3, 47 K, and kept 1.9e-3 bar),
and its emissivity (`N2_ICE_EMISSIVITY`, see *Climate and surface
liquid*). The curve and the emissivity were set together (issue #529):
Fray & Schmitt's β-N₂ curve puts the observed 14 µbar at 37.2 K, within
a kelvin of the observed 38 K (the 14 ± 1 µbar of the Voyager 2 radio
occultation, Gurrola 1995, a Stanford PhD thesis not reached, refining
the 1.6 ± 0.3 Pa of Tyler et al. 1989, *Science* 246, 1466,
doi:10.1126/science.246.4936.1466, whose abstract, read, also gives the
38 K; both as Sicardy et al. 2024, arXiv:2402.02476, quote them, read), and legacy's emissivity 0.89 centred the
`triton-like` archetype between them (the rewrite takes 0.80, see "Calibration of `FROST_ALBEDO`" below): 37.2 to 37.6 K and 1.40e-5 to
1.77e-5 bar of N₂ over seeds 1 to 40 (median 37.4 K and 1.57e-5 bar).
Before, with N₂ ice a black body and the curve 6.3 kJ/mol from memory,
it ranged from 35.4 to 37.0 K and 1.04e-5 to 2.52e-5 bar. That range
also needed the light of its Neptune narrowed: the N₂ vapour about
doubles every kelvin, and the `neptune-like` archetype drew ±9 % of
insolation (0.0010 to 0.0012 of the Earth's), ±0.75 K on Triton, which
no emissivity fits into 1e-5 to 2e-5 bar. It now draws what Neptune
itself receives over its orbit, 0.00109 to 0.00113 (perihelion 29.80
and aphelion 30.34 AU).

### Argon (study 29)

Study 29 of the
[Wiki](https://github.com/cyboooooorg/map-generator/wiki/29-argon-audit),
for issue #694, gives the chain its argon: `science::outgassing` makes it,
`system::planet::air` outgasses it (`planet.air.outgassed.ar`, then
`planet.air.kept.ar`), the column carries it (`PartialPressures.ar`) and the
climate condenses it (`planet.climate.air.ar`, `planet.climate.condensate.ar`).
This section is the law, with its sources, its checks and what the chain gives;
the partials stay weights (*Earth's N₂ target*).

**Earth's argon, measured.** Argon is 9340 ppm of the dry air by volume (NASA
Earth fact sheet, read; Picard et al. 2008, *Metrologia* 45, 149,
doi:10.1088/0026-1394/45/2/004, adopt the KRISS and LNE argon fraction,
9332 ppm, in the CIPM-2007 density formula, Table 1, read in full for
#1229: the engines' Earth air, Wiki study 77). With the air's mean molecular weight,
28.97, and argon's standard atomic weight, 39.95 (CIAAW 2024), argon is 1.288 %
of the dry air's mass, 5.1352e18 kg (Trenberth & Smith 2005): 6.61e16 kg,
1.656e18 mol, which weighs 0.0127 bar at 9.80665 m/s² on a 6371 km sphere
(derived). The air's ⁴⁰Ar/³⁶Ar is 298.6 (Lee et al. 2006, *GCA* 70, 4507,
doi:10.1016/j.gca.2006.06.1563, as Avice & Marty 2020, p. 24 of
arXiv:2003.11431, quote it; its uncertainty was not read) and its ³⁸Ar/³⁶Ar
0.188 (Marty 2012, p. 9 of arXiv:1405.6336). ⁴⁰Ar is then 99.60 % of the air's
argon, 1.649e18 mol (Marty 2012, p. 15, gives 1.6e18 mol after Ozima & Podosek
2002), and ³⁶Ar 5.5e15 mol. The air's argon is radiogenic: the ⁴⁰Ar that the
decay of ⁴⁰K made in the rock.

**The decay of ⁴⁰K.** ⁴⁰K decays to ⁴⁰Ca (β⁻) or to ⁴⁰Ar (electron capture and
β⁺). The evaluations, as the decay constants in 1e-10 per year (Schaen et al.
2020, *GSA Bulletin* 133, 461, doi:10.1130/B35560.1, Table 1, read in the HAL
copy hal-02903663):

| Evaluation | λ to ⁴⁰Ar | λ to ⁴⁰Ca | λ total | Half-life (derived) | Share to ⁴⁰Ar (derived) |
| --- | --- | --- | --- | --- | --- |
| Steiger & Jäger 1977 | 0.581 | 4.962 | 5.543 | 1.2505 Gyr | 10.48 % |
| Min et al. 2000 | 0.580 ± 0.007 | 4.884 ± 0.049 | 5.463 ± 0.107 | 1.2688 Gyr | 10.62 % |
| Renne et al. 2011 | 0.5757 ± 0.016 (as printed) | 4.9548 ± 0.0134 | 5.531 ± 0.0135 | 1.2532 Gyr | 10.41 % |
| DDEP 2025 (Mougeot) | | | | 1.2522 ± 0.0027 Gyr | 10.439 % |

The DDEP evaluation of 2025 (X. Mougeot, ICRM 2025 poster, HAL cea-05087440,
read) gives the half-life 1.2522(27) Gyr and the branches β⁻ 89.56(7) %,
electron capture to ⁴⁰Ar's 1461 keV level 10.34(7) %, to its ground state
0.098(25) %, β⁺ 0.00103(13) %: 10.439 % to ⁴⁰Ar (derived, the sum). It lists
ENSDF 2017's 1.2480(30) Gyr, DDEP 2009's 1.2504(30) and DDEP 1998's 1.265(13),
and takes ⁴⁰K as 0.011668(8) % of potassium's atoms (Naumenko et al. 2013, as
the poster quotes it), so 2.9843e-3 mol of ⁴⁰K per kg of potassium (derived with
potassium's standard atomic weight, 39.0983(1), CIAAW). The law takes the DDEP
2025 values: the newest evaluation, and the one whose ground-state branch, the
source of the old disagreement, was measured since (Kossert et al. 2022, as the
poster cites it). The code's `HALF_LIFE_K40` took 1.277 Gyr (Dye 2012's λ
17.200e-18 per s), longer than every one of them, by 0.6 % (Min et al. 2000) to
2.3 % (ENSDF 2017) and by 2.0 % than DDEP 2025's, until the argon's branch
(#694) set it to DDEP's 1.2522 Gyr (decided 2026-11-25): the heat and the argon
read one value. Potassium's heat per kilogram, Dye's 3.33e-3 µW/kg on his λ, is
derived since from DDEP's decay data on the same λ, 3.400e-3 µW/kg (*The heat
inside* in [planet interiors](planet-interiors.md#the-heat-inside)). Earth's
radiogenic power today moves from 20.18 to 20.25 TW (+0.39 %, potassium's
share); at formation it is 104.1 TW against 100.8 before the branch (+3.2 %),
and 62.2 against 60.6 TW at 1 Gyr (+2.6 %) (from the code's isotopes).

**Earth's potassium.** The heat of the model takes 280 ppm of potassium in
Earth's silicate part (`POTASSIUM_ABUNDANCE`, Arevalo, McDonough & Luong 2009;
280 ± 60 ppm at 1σ as Marty 2012, p. 15, quotes it; Arevalo et al.'s
abstract gives 280 ± 120 µg/g, from a K/U of 13 800 ± 2600 at 2σ).
Other estimates: Wang,
Lineweaver & Ireland 2018 (*Icarus* 299, 460, doi:10.1016/j.icarus.2017.08.024,
arXiv:1708.08718, Table 1, read) average three primitive-mantle models
(Lyubetskaya & Korenaga 2007, McDonough & Arevalo 2008, Palme & O'Neill 2014)
into 237 ± 25 ppm, and quote the first two as 190 ± 76 and 240 ± 48 ppm (p. 4);
Jochum et al. 1983's K/U of about 12 000 gives 250 ppm and Albarède 1998 allows
a factor of two (both as Marty 2012, p. 15, quotes them); Farcy, Arevalo &
McDonough 2020 (*JGR Solid Earth*, doi:10.1029/2020JB020245, abstract) find a
MORB K/U of 13 900 ± 200. The spread, 190 to 280 ppm, is the main uncertainty of
the law, as large as the share degassed.

A moon of a giant has the potassium of an L/LL chondrite instead, 870 µg/g per
kilogram of rock and iron (Lodders 2021, Table 1: L 880, LL 860; #1354, Wiki
study 94, and "The moons of giants" in planet-interiors.md): Kuskov & Kronrod
2006 and Kronrod et al. 2020 (abstracts) find the moons' rock close to L/LL,
and Nimmo et al. 2024 (section 3) hold potassium chondritic beyond 10 au, which
leaves out the moons of a Jupiter. The law is linear in it, so the argon of a
giant's moon is 3.1 times what Earth's potassium gives, more where the core is
large (its mass counts too).

**⁴⁰Ar produced.** A body whose silicate part has the mass `M` and the age `t`
has made, since it formed,

$$
n_{40}(t) = b \, \frac{c_K x_{40}}{m_K} \, M \,
  e^{\lambda t_\oplus} \left(1 - e^{-\lambda t}\right)
$$

moles of ⁴⁰Ar, with `b` = 0.10439 the share to ⁴⁰Ar, `c_K` = 280e-6 the
potassium of its rock (Earth's silicate part, or an L/LL chondrite's 870e-6
per kilogram of core and mantle for a moon of a giant, #1354), whatever the
body's radiogenic abundance (the draw `radiogenic_abundance` scales U and Th
only, Wiki study 76, #1092),
`x₄₀/m_K` = 2.9843e-3 mol of ⁴⁰K per kg of
potassium, `λ = ln 2 / 1.2522 Gyr` and `t⊕` = 4.5673 Gyr: the ⁴⁰K a body holds
at its formation is Earth's at its own (the heat's convention,
`science::heat::radiogenic`), and the share `1 − e^{−λt}` of it has decayed. On
Earth (4.03e24 kg of silicate, 4.5673 Gyr) it is 4.053e18 mol, 1.006e-6 mol per
kg of silicate (derived; Marty 2012, p. 15: 3.9 ± 0.9e18 mol over 4.5 Gyr from
280 ± 60 ppm). With the former `HALF_LIFE_K40`, 1.277 Gyr, it would be
3.842e18 mol (−5 %). In the code: `science::heat::potassium_40_decayed` (the
heat's potassium of the `Rock`, `K40_ATOM_SHARE` and `POTASSIUM_MOLAR_MASS`)
times `science::outgassing::ARGON_40_BRANCH` is `radiogenic_argon`; the test
`earths_rock_made_martys_argon` holds it within 0.5 % of 4.053e18 mol and
inside Marty's 1σ.

**The share degassed.** Marty 2012 (p. 15) puts 1.6e18 of the 3.9e18 mol in the
air, at most 3.5e17 mol in the continents (Arevalo et al. 2009), and the rest,
about half, still in the mantle (Allègre, Hofmann & O'Nions 1996, *GRL* 23,
3555, doi:10.1029/96GL03373, abstract: about half of the ⁴⁰Ar is retained in the
solid Earth). The share in the air is 1.6 / 3.9 = 0.41, and 1.649 / 4.053 =
0.407 with the law's own production (derived). Argon needs this share of its
own: the mantle's primordial volatiles came out early, most of them in the first
magma ocean and the first Gyr of melting, while ⁴⁰Ar was made over the whole
life of the rock, and a volatile made late comes out only through the melting of
the later Gyr. Venus shows it: more CO₂ and N₂ than Earth, a quarter of its ⁴⁰Ar
(Sasaki & Tajika 1995, AIP Conf. Proc., doi:10.1063/1.48741, abstract: the
long-term degassing of Venus and Mars is 1/4 and 1/20 of Earth's, from the ⁴⁰Ar
of each air over the planet's mass). The models that follow argon degas it with
the melt: the air's ⁴⁰Ar grows as the mantle's ⁴⁰Ar times the share of the
mantle melted per unit time (O'Rourke & Korenaga 2015, as Krissansen-Totton,
Fortney & Nimmo 2021, *PSJ* 2, 216, doi:10.3847/PSJ/ac2580, Appendix A.3, write
it; on Mars, with a crustal production rate and a share of the melt degassed of
0.3 to 1.0, Lichtenegger et al. 2022, arXiv:2105.09789, eq. 32). The model has
no melting history, so it takes the ratio:

| Regime | Share of the ⁴⁰Ar made that reaches the air | Tag |
| --- | --- | --- |
| Plates, heat pipe | 0.41 | Source: Marty 2012, p. 15 (1.6e18 of 3.9e18 mol) |
| Stagnant lid | 0.41 × `LID_SHARE` / `MOBILE_SHARE` = 0.0863 | Definition: the ratio by which the outgassing scales a stagnant lid's other volatiles (`volcanism.rs` scales the intensity the same way); it inherits the calibrations `LID_SHARE` and `MOBILE_SHARE` |
| Episodic lid | 0.0863, as a stagnant lid | A documented choice, not the outgassing's ratio: the episodic lid's other volatiles take `MOBILE_SHARE`, its ⁴⁰Ar the lid's share (below) |

The episodic lid takes the lid's share although its CO₂ and N₂ take the
plates' (*Outgassing*): Venus's 90 bar of CO₂ came out early, its ⁴⁰Ar through
the lid of its later Gyr. This is a choice, and its reason is Venus's ⁴⁰Ar
itself (Sasaki & Tajika 1995 read the quarter of Earth's degassing from it):
with the plates' share Venus would hold 3.4 times its measured ⁴⁰Ar (*Checks*
below); with the lid's it holds 0.69 times, inside the measurement's 1σ. The
Venus check is therefore not independent of the choice. A share fitted on Venus
(0.12 with the model's potassium) would be a new calibration; the ratio adds
none of its own, and inherits `LID_SHARE` and `MOBILE_SHARE`. In the code:
`science::outgassing::argon_degassed_share`, `ARGON_DEGASSED_UNDER_PLATES`.

The ⁴⁰Ar then goes the way of every outgassed gas: its mass, 39.95 g/mol per
mole, weighs `P = m g / (4π R²)` (`column_pressure`), a deep ocean lets out the
share `released_under_ocean`, and the cosmic shoreline keeps the share
`shoreline_kept`. It is not recycled by subduction (the
`*_RECYCLED_UNDER_PLATES` shares are for the volatiles that the crust binds; the
share 0.41 is already what stays in the air), it condenses only as the frost
of a body colder than its triple point (*Argon's frost* below), and the
photochemistry does not touch it.

**Primordial argon.** ³⁶Ar and ³⁸Ar came with the planet, from the solar nebula,
the solar wind or the ices. On Earth they are 0.4 % of the air's argon, on Mars
0.05 % (⁴⁰Ar/³⁶Ar of about 1900, below), on Titan 0.6 % (below); only Venus
holds as much of them as of ⁴⁰Ar (⁴⁰Ar/³⁶Ar 1.11, below), and its whole argon is
6 mbar of its 92 bar. Venus's ³⁶Ar per kg of planet is about 70 times Earth's
(3.3e17 mol over 4.87e24 kg against 5.5e15 over 5.97e24, derived), which no rule
of composition the model knows explains (Avice et al. 2022 review the solar-wind
and cometary hypotheses). The ices are the other source: comet 67P's argon is
5.8 ± 2.2e-6 of its water by number, its ³⁶Ar/N₂ 5.5 ± 1.5e-3 (Rubin et al.
2018, *Sci. Adv.* 4, eaar6297, doi:10.1126/sciadv.aar6297, Table 2, read;
Balsiger et al. 2015, *Sci. Adv.* 1, e1500377, doi:10.1126/sciadv.1500377, read:
³⁶Ar/N₂ 9.1 ± 0.3e-3, the two "closely correlated owing to their similar
volatility", and ³⁶Ar/³⁸Ar 5.4 ± 1.4), so 1.29e-5 kg of argon per kg of ice
(derived). Argon and N₂ leave the same ices together (Mousis et al. 2009, § 3.1:
planetesimals warmed to about 50 K release CO, Ar and N₂), so argon would join
study 28's gate: the same disc profile, the same 30 K (*Titan's nitrogen*).
Scherf et al. 2020 (§ 3) write instead that argon is trapped at colder
temperatures than N₂; the comet's correlated N₂ and argon, read above, disagree.
Titan's ³⁶Ar/¹⁴N, 1.1e-7 (derived from Niemann et al. 2010's ³⁶Ar, below, and
its N₂), is four orders of magnitude under 67P's ³⁶Ar/N₂ (2.75e-3 per nitrogen
atom), as the gate wants: Titan's ice held no N₂ and no argon.

The primordial argon is left out of the first step: it is climatically nothing
(0.05 mbar on Earth, under 3 mbar on Venus) and Venus's cannot be predicted. An
ice argon would condense on the cold bodies by the frost law below, as the
radiogenic argon does.

**Argon's frost** (study 29b of the
[Wiki](https://github.com/cyboooooorg/map-generator/wiki/29b-argon-frost)). A
body colder than argon's triple point holds its argon as frost wherever the
frost's vapour pressure is under the argon's weight. Its triple point is 83.806
K and 68 891 Pa (Tegeler, Span & Wagner 1999, *J. Phys. Chem. Ref. Data* 28,
779, doi:10.1063/1.556037; the 68 891 Pa as CoolProp's `Argon.json` gives
Tegeler et al.'s triple point in its melting line, `p_0` at `T_0` = 83.8058 K,
read; Xiao et al. 2025 print 0.0689 MPa and 83.806 K; CoolProp's saturated state
at 83.806 K is 68 892 Pa; the NIST WebBook lists 83.8 K and 0.689 bar after
Gosman, McCarty et al. 1969). Two fits of the measured sublimation pressures
were read:

- Xiao, Sriskandaruban & Maynard-Casely 2025 (*Int. J. Thermophys.* 46, 14,
  doi:10.1007/s10765-024-03469-2, eq. 55, read in the Research Square preprint):
  `p = p_t exp[(T_t / T)(e₁ θ + e₂ θ^1.5 + e₃ θ⁵)]`, `θ = 1 − T / T_t`, `e₁ =
  −10.763`, `e₂ = −1.526`, `e₃ = −0.4245`, valid from 26 to 83.806 K. It is
  fitted to the same data as their solid equation of state (their Table 6:
  Ancsin 1973, Boato et al. 1961, Chen et al. 1971 and 1978, Clark et al. 1951,
  Flubacher et al. 1961, Freeman & Halsey 1956, Lee et al. 1970, Leming &
  Pollack 1970 from 26 K, Levenson 1967 from 24 to 31 K, Regnier 1972), whose
  sublimation pressure is good to 1 % above 50 K; under 50 K only Leming &
  Pollack's and Levenson's points exist, the latter read from a plot and 100 %
  off, and the authors call for "more reliable sublimation measurements at T <
  50 K".
- Fray & Schmitt 2009's `Ar-1`, `ln(p / 1 bar) = Σ Aᵢ / Tⁱ` with `A₀` to `A₄` =
  10.69, −893.2, −3567, 65 740, −428 000, as Table 2 of Lisse et al. 2021
  reprints it (read in arXiv:2009.02277), the compilation the model already
  reads for N₂'s frost. It gives 0.688 bar at the triple point; its range was
  not read.

The two agree within 1 % at 70 K and 5 % at 60 K, and part below: the Fray &
Schmitt curve is 18 % higher at 50 K, 58 % at 38 K, 2.4 times at 30 K (derived).
At the 37 to 39 K of Triton's and Pluto's ices argon's frost holds 0.019 to
0.078 Pa (Xiao) or 0.031 to 0.12 Pa (Fray & Schmitt); the 1.6 between them is
the uncertainty there. The law takes Xiao et al.'s: newer, fitted to every data
set with a stated range that covers those ices, and anchored on the triple point
of the fluid's reference equation. Under 26 K it carries on the slope at 26 K,
as N₂'s does under 10 K: the 26 K is a `Source:` (the fit's stated lower bound),
the slope carried under it a `Definition:`. Above the triple point the liquid's
curve is CoolProp's ancillary of Tegeler et al.'s equation (`ANCILLARIES.pS` of
`Argon.json`, read: `p = p_c exp[(T_c / T) Σ nᵢ θᵢ^tᵢ]`, `θ = 1 − T / T_c`,
`T_c` = 150.687 K, `p_c` = 4.863 MPa, its largest error against the equation
0.0077 %), 68 892 Pa at the triple point and 1.011 bar at the normal boiling
point, 87.28 K (Gosman et al. 1969, through the WebBook; 0.23 % under 1 atm);
above `T_c` argon does not condense.

Argon's heat of sublimation is not needed by the law: the fits are its curve.
Their slope, by Clausius-Clapeyron for an ideal vapour, `L = R T² d ln p / dT`,
is 7.9 to 8.1 kJ/mol over 26 to 84 K for Fray & Schmitt's and 7.5 to 8.7 kJ/mol
for Xiao et al.'s (derived). A Clausius-Clapeyron curve from the triple point
with a constant sourced `L` would be a `Definition:` built on `Source:` values,
as NH₃'s and SO₂'s frosts are in the code, and is the fallback where no fit
exists; for argon, with `L` = 7.9 kJ/mol (Fray & Schmitt's slope at the triple
point), it would give 0.080 Pa at 38 K, 1.29 times Fray & Schmitt's curve and
2.04 times Xiao et al.'s there (derived with R = 8.3145 J/(mol·K), `T_t` =
83.806 K, `p_t` = 68 891 Pa). Xiao et al.'s Figure 8 plots Chen et al. 1978's
heats of sublimation as −6.0 to −6.4 kJ/mol, which is not the slope of their own
eq. 55; that figure is not used.

In the code: `science::volatiles::argon_frost_pressure` (eq. 55, the slope
carried on under 26 K) and `argon_saturation_pressure` (the frost, then the
liquid ancillary, infinite from `ARGON_CRITICAL_TEMPERATURE`). Tests: eq. 55
gives the triple pressure at the triple point and 0.0219 Pa at 37.2 K; Fray &
Schmitt's `Ar-1` stays within a factor 1.7 of it from 37 K up and within 2 %
from 65 K up (the largest gap there is 1.7 %, near 75 K: the 2 % is the test's
choice; study 29b's 1 % is the tolerance of `condense` on eq. 55's 0.0219 Pa at
37.2 K, below, not of this agreement); the liquid gives 1.011 bar at 87.28 K
(0.23 % under 1 atm) and meets the frost at the triple point within 0.002 %.

**Argon with the N₂ frost.** In the climate, `condense` caps each condensing gas
at its activity times its saturation pressure: N₂ at activity 1 over its frost,
CH₄ at its share of a sea (Raoult's law) or 1 over its own ice. Argon joins it
as a third gas on the same path. Three pictures of a minor volatile over an N₂
ice are in the literature (Lellouch et al. 2010, *A&A* 512, L8, arXiv:1003.2866,
§ 3, read): an ideal solid solution, where the gas's pressure is its mole
fraction in the ice times its pure vapour pressure (Raoult's law); pure deposits
of the less volatile ice, segregated as the N₂ sublimates, whose vapour is the
pure one (Stansberry et al. 1996 for Pluto's CH₄, as Lellouch et al. quote it);
and a "detailed balancing layer", in which the air's mixing ratio is that of the
ice reservoir (Trafton 1990, Trafton et al. 1998, as quoted). On Triton,
Raoult's law puts CO and CH₄ 1 and 3 orders of magnitude under what the air
holds; the measured CO fits the detailed balancing (Lellouch et al. 2010). Argon
and N₂ form solid solutions, mutually soluble near the solidus and less so as
the temperature falls, with a miscibility gap of two hexagonal phases whose
critical point is near 56 K (Barrett & Meyer 1965, *J. Chem. Phys.* 42, 107,
doi:10.1063/1.1695654; Yantsevich, Prokhvatilov & Krupskii 1986,
doi:10.1063/10.0031462; abstracts). The law takes argon at activity 1 over its
own frost, as CH₄ over its ice: the same rule, no new number, and the most argon
of the three pictures. Raoult's law would leave in the air a few 1e-5 of the
activity-1 argon, the detailed balancing about 2e-3 of it (derived below). In
the code `science::surface::condense` caps argon third, after N₂ and CH₄, at
`argon_saturation_pressure` and lays the rest in `Condensed.condensate`; the
climate's fixed point calls it at each step, so argon follows the temperature
with N₂. The cold trap at the equilibrium temperature does not read argon, and
the frost of the ground (`surface::frost`, hence `frost_cover` and
`frost_emissivity`) leaves it out: a few grams per square metre on Triton,
nothing a disc's albedo or emissivity would show. A liquid argon (it needs,
between 83.8 and 150.7 K, more argon in the air than the liquid's vapour
pressure, 0.689 bar at the triple point rising to 48.6 bar at 150.7 K) is not a
surface liquid of the model either.

**Checks on the cold bodies.** At the N₂ ice temperature that its air sets, by
the N₂ curve of the code, and with the law's argon (8.68e-8 mol per kg of
silicate under a lid at 4.5673 Gyr, silicate 0.5 to 0.7 of the mass, an
assumption for the check):

| Body | Mass, radius (fact sheet) | N₂ air | N₂ ice | Argon made into the air | Argon's frost (Xiao; Fray & Schmitt) | Argon in the air, activity 1 | Raoult; detailed balancing | Observed |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Triton | 2.14e22 kg, 1353.4 km | 14 µbar | 37.2 K | 1.3 to 1.8 Pa | 0.022; 0.036 Pa | 0.22 to 0.36 µbar, 1.6 to 2.5 % | 7e-7 Pa; 4e-5 Pa | no noble gas measured |
| Pluto | 1.303e22 kg, 1188 km | about 13 µbar | 37.1 K | 0.8 to 1.1 Pa | 0.020; 0.033 Pa | 0.20 to 0.33 µbar, 1.5 to 2.5 % | about 5e-7 Pa; 3e-5 Pa | Ar I 1048 Å under 0.14 R (3σ) |
| The model's Triton-like body (study 28) | 0.0036 M⊕ at 30 au | 25 µbar | 38.17 K | about 1.3 to 1.8 Pa | 0.044; 0.070 Pa | 0.44 to 0.70 µbar, 1.8 to 2.8 % | | |

The argon made is at Earth's potassium; a giant's moon makes at least 3.1 times
it (#1354), which only thickens the frost: the air's share does not change.
Triton's 14 µbar is Voyager's (see *Moons* above); Pluto's is the fact sheet's
"~13 microbar" (read). The Raoult and detailed-balancing columns take an N₂
reservoir of 0.34 to 0.5 bar, the ice N₂ of study 28's Triton-like body
(argon's mole fraction 2e-5 to 3e-5). In every picture the frost takes almost
all the argon: the air holds at most 0.36 µbar of the 1.3 to 1.8 Pa made. New
Horizons' Alice saw no argon at Pluto: 0.14 R at 1048 Å (3σ) is 1.8e15 cm⁻² of
argon above the 480 km where methane turns the line opaque, but in a Pluto
atmosphere of small eddy mixing (Young et al. 2018) the line stays under that
limit "even if the density of argon and (molecular) nitrogen were equal at
Pluto's surface" (Steffl et al. 2020, *AJ* 159, 274,
doi:10.3847/1538-3881/ab8d1c, § 5.2, read): the limit does not bound the
surface's argon. Triton's argon was never measured (Zhang 2024,
arXiv:2410.04595, a review: "the lack of ... data on noble gases such as
argon"); a Voyager ultraviolet limit was not found. Mousis et al. 2013
(*Icarus* 225, 856, doi:10.1016/j.icarus.2013.03.008, arXiv:1303.4595, read)
found with Fray & Schmitt's fits that pure argon ice condenses at about 39.5 K
on Pluto at its protosolar share of the air, and that on Triton, at 38 K,
condensation "would largely remove" the noble gases from the air: the same
frost the law gives.

**Escape.** Argon is too heavy for Jeans escape. Mars lost it to sputtering by
the ions of its own upper air, which takes the lighter ³⁶Ar more than ³⁸Ar:
Curiosity measured ³⁶Ar/³⁸Ar 4.2 ± 0.1 against about 5.3 to 5.5 for the
primordial ratio, which needs at least half and perhaps 85 to 95 % of the argon
lost (Atreya et al. 2013, *GRL* 40, 5605, doi:10.1002/2013GL057763, abstract);
MAVEN's ³⁸Ar/³⁶Ar above the homopause "require that 66% of the atmospheric argon
has been lost to space" (Jakosky et al. 2017, *Science* 355, 1408,
doi:10.1126/science.aai7721, abstract); Hutchins & Jakosky 1996 (*JGR* 101,
14933, doi:10.1029/96JE00860, abstract) found more than 85 % of the outgassed
³⁶Ar sputtered; Lichtenegger et al. 2022 (arXiv:2105.09789, read) model the
sputtering from the pick-up ions. The model's laws carry argon without a new
one: the shoreline takes the same share of every gas, and so does the plasma
loss of the giants' moons (#559).
The shoreline takes too much of it on Mars: the reference Mars keeps about 0.5 %
of its air (`(2 × 0.4306 / 0.3578)^6` ≈ 194 against 1, derived from the law),
while its argon lost 66 % to 95 % of itself, and its ⁴⁰Ar came out after most of
the early escape (*Departures*).

**Checks on bodies.** The law above, run by hand on the reference bodies'
inputs at 4.5673 Gyr (silicate `(1 − f)(1 − w)(1 − cmf) M`, as `air.rs` builds
it, and Titan's rock `(1 − w) M` at the chondrite's potassium, #1354; the
ocean's and the shoreline's shares by hand from their laws, at the Sun's
present light, the planets without a dynamo), against the measured ⁴⁰Ar:

| Body | Silicate (kg) | ⁴⁰Ar made (mol) | Share, then ocean and shoreline | ⁴⁰Ar in the air (mol) | Measured (mol) | Model / measured |
| --- | --- | --- | --- | --- | --- | --- |
| Earth | 4.031e24 | 4.053e18 | 0.41 | 1.662e18 | 1.649e18 | 1.01 |
| Venus | 3.358e24 | 3.378e18 | 0.0863, shoreline about 0.96 | 2.8e17 | 4.03 ± 1.35e17 | 0.69 |
| Mars | 4.857e23 | 4.885e17 | 0.0863, shoreline about 0.005 | 2e14 | 1.11e16 | 0.02 |
| Titan | 9.03e22 | 2.82e17 | 0.0863, ocean 0.999, shoreline 0.779 | 1.90e16 | 1.121e16 | 1.69 |

The measured column, all derived from the sources: Earth above. Venus holds
(1.61 ± 0.54)e16 kg of ⁴⁰Ar (Kaula 1999, *Icarus* 139, 32, as Warren & Kite
2023, *PNAS* 120, e2209751120, doi:10.1073/pnas.2209751120, quote it; read),
4.03e17 mol; Avice et al. 2022 (*Space Sci. Rev.* 218, 60,
doi:10.1007/s11214-022-00929-9, arXiv:2210.03176, Table 1, read) give ⁴⁰Ar 31
(+20/−10) ppm, ³⁶Ar 30 (+20/−10) ppm, ⁴⁰Ar/³⁶Ar 1.11 ± 0.02 and ³⁸Ar/³⁶Ar 0.183
± 0.003, which over the fact sheet's 4.8e20 kg of air at 43.45 g/mol is 3.4 (2.3
to 5.6)e17 mol; its 70 ppm of argon weighs 6.0 mbar. Mars's air is 2.5e16 kg at
43.49 g/mol (NASA Mars fact sheet, read), 1.93 % of it ⁴⁰Ar with ⁴⁰Ar/³⁶Ar 1.9 ±
0.3e3 (Mahaffy et al. 2013, *Science* 341, 263, doi:10.1126/science.1237966,
abstract), so 1.11e16 mol, 0.11 mbar. Titan's ⁴⁰Ar is 3.39 ± 0.12e-5 of its air
and its ³⁶Ar 2.1 ± 0.8e-7 (Niemann et al. 2010, eq. 10 and 7, read in the NASA
author copy), over 9.04e18 kg of air (1.467 bar over its 1.352 m/s² and 2574.7
km) at 27.34 g/mol (*Titan's nitrogen*), so 1.121e16 mol, 0.07 mbar; Niemann et
al. add that a rock like Earth's, as degassed, would have given about 0.05 %
(Owen 1982, as they quote it): Titan degassed less than Earth, as the lid's
share says.

Tolerances the tests can take from the sources: Earth within 10 % of 0.0127 bar
(Marty's ±0.9e18 on 3.9e18 is ±23 %, but the share is fitted on Earth's air, so
the test checks the chain, as the N₂ test does); Venus within a factor of 2 of
4.03e17 mol (Kaula's ±34 % and the spread of the potassium); Titan within a
factor of 3 of 1.12e16 mol (its rock's potassium is a chondrite's, and its ocean
and shoreline are the model's); Mars as a departure, under its measured ⁴⁰Ar.

**In the chain.** `system::planet::air` outgasses the argon at step 1 of the
air: `radiogenic_argon` of the heat's rock and mass
(`planet::heat::radioactive_rock`: the mantle at Earth's potassium, a dry
planet's mantle water included, as the heat takes it; a moon of a giant's
core and mantle together at the L/LL chondrite's, marked
`system.moons.chondritic`, #1354) and the trial's age, times
`argon_degassed_share` (a lid for a stagnant or an episodic regime) and
`released_under_ocean`, weighed by `column_pressure`; the shoreline keeps its
share as of every gas, and no later step of the air changes it. Its node
cites the mantle mass (and, for a giant's moon, its core mass and its mark),
the age, the regime, the water and the bulk's gravity and radius. On the
reference bodies (tests `earth_weighs_its_argon`,
`venus_titan_and_mars_hold_their_argon`): Earth 0.01294 bar (+1.9 % on 0.0127
bar), Venus 2.80e17 mol (0.70 of Kaula's), Titan 1.89e16 mol (1.69 of the
measured 1.12e16, inside its factor of 3; 0.54 before its rock was
chondritic), Mars 2.08e14 mol (0.019, the departure below): the hand values
of the table above within 2 % (the chain's Earth has its own radius, gravity
and mantle). The climate's Triton-like body (`triton_like`, 1.8 Pa of argon,
test `a_triton_like_body_keeps_its_argon_as_frost`) settles at 37.97 K with
0.38 µbar of argon's partial pressure in its air (its frost pressure; 0.54
µbar by weight, #749), 1.7 % of its moles, the rest frost.

**In the climate column.** Argon weighs: on Earth 0.0127 bar, 1.29 % of the air.
It joins the column's partial pressures as a gas of 39.95 g/mol that absorbs
nothing, counts as air in the broadening of the lines (measured, it broadens
CO₂'s and water's less than N₂ does, 0.78 of N₂ for CO₂ and about 0.37 of air
for water: a departure below), has the heat capacity of a monatomic gas,
20.786 J/(mol·K) = 5/2 R, and scatters light as `rayleigh.rs` already knows (see
[radiative transfer](radiative-transfer.md#which-gases-absorb-and-where), where
the values and their sources are; the code since study 29). On Earth at 280
ppm, from published numbers only: doubling N₂, about +0.78 bar, warms the late
Archean Earth by 4.4 °C in Goldblatt et al. 2009 and 3 to 7 K in the models
quoted under *Thick nitrogen*;
argon's 0.0127 bar, at most equally efficient, is +0.07 to +0.11 K by
proportion, and less with its weaker broadening (derived). Argon does not close
the gap between the reference Earth's 285.07 K and the 286 to 290 K window: it
is missing from the weight of the air, not from its climate.

The code, on Earth's measured air at 280 ppm in the wet climate of the settled
reference Earth (the air of `earth_has_its_climate`, release build, measured
2026-11-25 with a probe, not a test): its argon, 9340 ppm by volume of 1.014
bar, warms it by +0.125 K, from 287.050 to 287.175 K, a little above the +0.07
to +0.11 K estimated above. Added to the air without argon, 0.0127 bar of argon
warms it by +0.168 K and 0.0127 bar of N₂ by +0.150 K: argon warms 1.12 times as
much as N₂. Both add the same broadening, since the code counts argon as air,
and argon's lower heat capacity (20.786 against N₂'s 29.12 J/(mol·K),
29.11 to 29.12 between 200 and 290 K since issue #828) steepens the dry slope: with N₂'s heat capacity given to argon, the same probe gives
+0.120 K. The measured weaker broadening of argon, left out (a departure below),
would pull the other way; no source was read that orders the two effects. A
tier-1 test, `argon_warms_as_air_broadens_and_its_slope_steepens`
(`science::balance`), keeps the two parts apart on a wet column with fixed
inputs (Earth's measured air at 280 ppm, Earth's equilibrium starlight, a black
surface, the standard gravity; not the settled reference Earth), where it found
the same +0.150, +0.120 and +0.167 K; it prints +0.1598, +0.1184 and +0.1685 K
with engine 8 (#828; +0.1599, +0.1185 and +0.1686 K on engine 7), argon "as
N₂" taking N₂'s 298.15 K value, 29.124 J/(mol·K). It guards that, with argon given N₂'s heat
capacity (a test-only override of the column), argon warms, and at most as much
as N₂ (`Source:` argon broadens CO₂'s and water's lines at most as N₂ does,
Reichle 1969 and Claveau & Valentin 2009; equal here since the code counts it as
air); and that argon's own heat capacity warms it more than N₂'s (`Definition:`
the dry lapse is `g / c_p` per kilogram, and argon's 520 J/(kg·K) is half N₂'s
1040). A change that gave argon a broadening above N₂'s, or lost its heat
capacity, fails it. On that Earth the model's doubled N₂ (+0.78 bar) warms by
+7.49 K, above Goldblatt et al. 2009's 4.4 K and the 3 to 7 K quoted under
*Thick nitrogen* (late Archean Earths, under a fainter Sun and more CO₂, not
this one). Earth's dry column (`EARTH_DRY_AIR` without its argon, no
water vapour, test `earths_argon_warms_its_column_little`) warms by only
0.003 K with 0.0127 bar of argon: without the water's feedback it is far less sensitive
(doubling its N₂ gives +1.72 K on both the CIPM air and legacy's, where
+0.37 K was printed here before #1229), so that test holds an upper
bound only. The
reference Earth, held by the carbonate thermostat at 288 K, does not move.

**Contract.** The timeline's air is a map of the gases (`timeline::planet::Gas`,
`#[non_exhaustive]`, kebab-case) with `surface_pressure` the sum of the
partials. Argon enters it as `Ar` (`"ar"`): the sum of the partials stays the
surface pressure, and the map and the viewer, once they read the air, will find
Earth's and Mars's third gas. No crate outside `system` reads the air today, so
the change is additive. When this landed the planet chain was not
wired into the system draw (#659); it is since engine 4.

**Departures.**

- The law has no melting history: the share is Earth's, scaled for a lid by the
  outgassing's own ratio. A Venus or a Mars whose volcanism stopped early would
  hold less.
- An episodic lid degasses its argon as a stagnant lid and its other volatiles
  as plates: a choice drawn from Venus's ⁴⁰Ar, so the Venus test
  (`venus_titan_and_mars_hold_their_argon`) does not check it independently.
- The potassium is Earth's for every body but a giant's moons, whatever its
  radiogenic abundance (Wiki study 76): Venus's and Mars's K/U are not
  followed, since what sets a body's potassium is its volatility, which the
  generator does not draw. A giant's moons take the L/LL chondrite's 870 µg/g
  (#1354): one composition for all of them, where the chondrite groups span 3.3
  to 5.4e-12 W/kg, and Titan's argon, 1.69 of the measured, is high with it.
  Nimmo et al. 2024's argument starts at 10 au: it does not cover the moons of
  a Jupiter at 5.2 au or of a warmer giant, whose potassium rests on the
  L/LL rock alone, and it covers far planets, which keep Earth's (#707).
- The shoreline takes the same share of argon as of the early air; on Mars it
  leaves 0.019 of the measured ⁴⁰Ar, where MAVEN's 66 % loss would leave about
  1.3 times it (derived: 0.0863 × 4.885e17 × 0.34 = 1.43e16 mol). The test
  holds Mars under its measured ⁴⁰Ar; a time-resolved escape is issue #699.
- Primordial ³⁶Ar and ³⁸Ar are left out: half of Venus's argon, 6 mbar in all;
  with the argon of the ices (study 28's gate), issue #698.
- Argon's frost takes activity 1, the most argon of the three pictures of
  a minor volatile over N₂ ice; Raoult's law would keep a few 1e-5 of it
  in the air. Under 50 K its curve rests on two data sets, and its two
  fits part by a factor 1.6 at 38 K; under 26 K it carries on the slope.
- The air's argon is a weight, 1.29 % of Earth's by weight; the column
  reads it at its share of the moles, 0.93 %, through
  `Weights::partial_pressures` (issue #749; it read the weight as a share
  of the moles before).
- The column counts argon as air in the lines' broadening (0.78 of N₂ for CO₂,
  about 0.37 of air for water, measured): 0.2 % and 0.6 % too much foreign
  broadening on Earth ([radiative transfer](radiative-transfer.md)).
- An argon frost is not on the ground's frost (`frost_cover`,
  `frost_emissivity`), and a liquid argon is not a surface liquid of the model.
- The published Venus share of 24 % (O'Rourke & Korenaga 2015, "assuming an
  Earth-like K abundance", as Warren & Kite 2023 quote it) is twice what the
  law's production needs (0.12); their potassium and mantle mass were not read.

## Climate and surface liquid

*The prose of this section describes the `legacy-final` solver
(`planet::climate`, `planet::column`, `planet::albedo`), except where a
paragraph names the rewrite (a system engine, `archetype_census`, a
tier-3 test). The rewrite's solver is described in "The climate
solver of the rewrite (study 25)" and "Boiling and the steam envelope of
the rewrite (study 26)" below, which hold where the two differ.*

`planet::climate` (called by `planet_model`) gives the mean
surface temperature, the liquid on the surface (`SurfaceLiquid`: `none`,
`water`, `hydrocarbons`, `nitrogen` or `lava`), the emissivity its
surface radiated with (`Climate::emissivity`) and whether the carbonate thermostat
holds the temperature (`Climate::regulated`). It takes the gases after
`photochemistry` and returns them with the CO₂ the thermostat leaves and
the water vapour the climate sets.

**Radiative–convective column** (`surface_temperature_k`,
`planet::column`, issues #441 and #523). The surface temperature is the
one at which the outgoing longwave radiation (OLR) of a column over the
surface balances what it absorbs, `σ T_eq⁴ + q` (a hazy body takes the
light of its haze's disc besides, #1402, [radiative
transfer](radiative-transfer.md#the-light-a-hazy-disc-intercepts)), with `T_eq` the
equilibrium temperature under the body's derived Bond albedo
(`planet::albedo`, issue #510: its oceans, land, ice, frost, clouds,
Rayleigh scattering, methane haze and sulphuric deck, solved with the
temperature as a fixed point) and `q` the internal heat flux. How the
column computes its OLR (the adiabats, the skin temperature, the
correlated-k spectrum of CO₂ and water, their continua, the CO₂ pairs,
the cloud greenhouse, the falling humidity, the runaway convention and
the checks against Earth, the moist plateau, Mars and Venus) is on its
own page, [How does a planet's air set its outgoing heat and its
albedo?](radiative-transfer.md). The climate prose below relies on
its runaway convention: a wet surface runs away when what it absorbs
exceeds the most its saturated column sends out.

**Albedo of a water runaway** (`climate::absorbing`, issue #492). A body
in a water runaway (by the insolation limit or a boil) that keeps steam
in its air absorbs under
the Bond albedo that puts the column's moist plateau (`F_plateau`, about
287 W/m², the column's OLR over a saturated surface at 380 K, under the
stratosphere the surface solves give a body at that limit, skin
`T_eq / 2^¼` with `T_eq = (F_plateau / σ)^¼`) exactly at its star's
runaway limit `S_rg` (`star::habitable_fluxes`), clamped to 0 to 0.9:
`A_rg = 1 − 4 F_plateau / (S_rg S₀)`, with `S₀` the solar constant
behind `T_eq` (255 K at 1 S⊕ with albedo 0.3). `F_plateau` is the
higher of Earth's air's plateau and the body's own (issue #523,
`moist_plateau_of`: the asymptote of its dry air over a saturated
surface, its vapour capped by its water, on its gravity; in the
rewrite both under the body's own ozone, #761, see
[ozone.md](ozone.md)), so that a
runaway absorbs more than its own steam column can send out: on Earth's
plateau the super-Earth of issue #492 (1.7 g, 0.45 bar of CO₂, its own
plateau 299 W/m²) stayed at water's critical point, and now settles at
1399 K. The albedo moves from
the body's derived albedo `A_d` to `A_rg` with the steam column,
`A = A_d + (A_rg − A_d) (1 − exp(−p_steam / 1 bar))` (`STEAM_ALBEDO_BAR`,
a calibration: the moist atmospheres of Kopparapu et al. hold a fraction
of a bar to about one bar of vapour at the limit), so a thick column
takes `A_rg` whole and a runaway losing the last of its water comes back
to its derived albedo without a jump. The albedo's cause tree shows
that blend as a `steam` part: its weight `1 − exp(−p_steam / 1 bar)`,
with `A_rg` and a note naming the plateau that sets it (`moist_limit`,
Earth's air's; `moist_limit_own`, the body's own;
`climate::steam_albedo`). Kopparapu et al.
2013 (doi:10.1088/0004-637X/765/2/131) and 2014 place the runaway limit
where the light a moist atmosphere absorbs, with the albedo its own
spectrum gives under that star, meets its outgoing limit. With Earth's
0.3, a planet round a red star that runs away by that limit
(0.91 S⊕ for an M9V) would absorb under the plateau and sit on water's
critical point. With `A_rg` (0.08 for an M9V, 0.24 for the Sun) it
balances past the plateau. Wet bodies keep their derived albedo (Earth's
about 0.3), and so does a runaway whose escape took all its water
(Mercury, Venus), which has no moist air left.

**Methane's pairs** (study 36, issue #703). Methane's infrared is the
collision-induced absorption of its pairs with nitrogen and with itself,
HITRAN's `N2-CH4_2024.cia` (Finenko et al. 2022) and `CH4-CH4_2011.cia`
(Borysow & Frommhold 1987), with nitrogen's own N₂–N₂ pairs
(Chistikov et al. 2019), binned into the spectral column
(`spectrum::PAIRS`; see [Which gases does the infrared column still
miss?](longwave-absorbers.md)). They settle the sourced Titan at 92.30 K
against the measured 93.65 ± 0.25 K, without a fitted constant
(N₂–N₂ alone 83.95 K, with N₂–CH₄ 92.23 K, nothing 74.88 K); at 91.81 K
since its dry adiabat condenses N₂ from about 0.65 bar up to its skin
(issue #741, [radiative transfer](radiative-transfer.md), "N₂'s
pseudo-adiabat and its phase step"). They replace
the legacy's grey stand-in, `τ = k (u B)^½` over 0-650 cm⁻¹ with
`k` = 15.1 (`CH4_OPACITY`, calibrated on Titan's 93.65 K: 13.4 before
#646, 14.3 on the grey column, 7.75 before #563, 6.0 before #530, 3.3
before #443, 3.4 before #441) and `u` saturating at 0.01 bar
(`CH4_SATURATION_BAR`), retired on the user's decision of 2026-11-25.

Titan's real greenhouse is mostly collision-induced absorption by N₂,
CH₄ and H₂, which warms it by 21 K, while its haze cools it by 9 K
(McKay, Pollack & Courtin 1991, doi:10.1126/science.11538492, abstract
checked); the column holds the N₂, CH₄ and H₂ pairs (H₂'s since
issue #720, `longwave-absorbers.md`, *Titan's hydrogen*), and the anti-greenhouse
(below) the cooling. Missing: a radiative upper troposphere (#750), which
the tier-1 test allows 5.7 K for (`balance_tests.rs`,
`TITAN_MISSING_WARMING_K`; its floor is 93.65 − 0.25 − 5.7 = 87.70 K,
0.28 K under the column's 87.976 K since its air holds hydrogen; 6.9 K and
86.50 K, 0.26 K under 86.756 K, since it keeps its parcel's methane above its trap, issue
#1451; 5.0 K and 88.40 K, 0.25 K under 88.654 K, since it takes the
starlight its haze's disc intercepts, issue #1402; 5.6 K and 87.80 K, 0.33 K
under 88.133 K, since issue #744, Wiki study 91, gave each level under the
skin's cold trap its parcel's methane and the column methane's moist
pseudo-adiabat; 1.4 K and 92.00 K, 0.26 K under 92.259 K, from issue #750, which
laid the haze's infrared, the stratosphere's coolers and the nitrile ice in it;
1.9 K and 91.50 K from issue #741, refitted by the user on 2026-11-27; 1.4 K and
92.00 K before). The small gaps before issue #744 rested on errors that
compensated: too little methane low down against a dry adiabat too cold aloft.
The bound is not one-sided: the upper troposphere's sign is not settled.

**Methane** (issue #443). The legacy's grey `sqrt(p_CH₄ P)` law,
calibrated on Titan, was stretched 500-fold past it: a planet at an
equilibrium temperature of 114 K under 26 bar of methane (seed 182,
planet d) came out at 351 K with liquid water. Three rules bounded it;
since study 36 retired the grey law for HITRAN's pairs, the first bounds the
pairs' methane, the second only the anti-greenhouse's since #1451, and the third
is gone:

- *Condensation at the surface.* Inside the climate's fixed point
  (`atmosphere::condense`, applied at each step to the temperature the
  last one found, from the black body's up to the coldest balance), the
  air keeps at most the vapour of a Titan sea, `x p_sat(T_s)`, or of
  methane ice, `p_sat(T_s)`, under the sea's freezing point
  (`surface::sea_freezes`; activity 1 over a pure solid, issue #530): `p_sat`
  the saturation pressure of pure methane
  (`atmosphere::methane_saturation_bar`: over its ice below its triple
  point, 90.7 K and 0.117 bar, over its liquid above with the mean latent
  heat joining the triple point to its normal boiling point, 111.67 K,
  and none past its critical point, 190.56 K; the legacy law, which the
  rewrite replaces with `science::volatiles`, see
  [radiative-transfer.md](radiative-transfer.md#carbon-dioxide-and-methane-saturation)) and `x` = 0.5 the methane
  share of a sea of methane, nitrogen and ethane (`SEA_METHANE_SHARE`,
  Raoult's law). The rest lies on the
  ground. The mechanism is general over the gases listed in
  `atmosphere::CONDENSING`.
- *Cold trap at the tropopause.* The methane above the tropopause that
  the anti-greenhouse reads (`column::radiating_methane_bar`) has at most the
  mixing ratio that pure methane's saturation pressure at the skin temperature
  `T_eq / 2^¼` allows at a 0.1 bar tropopause (`TROPOPAUSE_BAR`: the common
  tropopause of thick atmospheres, Robinson & Catling 2014,
  doi:10.1038/ngeo2020): Titan's skin at 68.95 K lets 2.03 % through. The
  column itself does not read it any more: since issue #744 (Wiki study
  91) each level under its cold trap, where its air reaches the skin,
  holds its parcel's methane (the ground's 5.65 % up to its saturation,
  then what saturation leaves), and since issue #1451 every level above
  keeps the share the parcel has at the trap. It applied the ratio at
  every level before #744, so Titan's lower troposphere held 36 % of its
  sourced surface methane (derived), and above the trap until #1451,
  where its onset stepped the outgoing radiation by 4.9 %.
- *Saturation* (legacy, retired by study 36). The grey law counted
  `u = p / (1 + p / 0.01 bar)` (`CH4_SATURATION_BAR`), and the pressure
  it collides with counted the methane as `u`:
  `τ = 15.1 (u (P − p + u))^½`, so that raising Titan's methane from 1
  to 10 bar held back under a third of the outgoing radiation that 0.01
  to 0.1 bar held back. The pairs need no such bound: their absorption
  is HITRAN's at every amount, and grows as the product of the two
  gases' densities. On the legacy's seed 182 planet d (4.4 bar of N₂,
  26 bar of methane, a 114 K equilibrium) they give 113.48 K where the
  grey law gave 103.06 K (study 36), far from legacy issue #443's 351 K.
- *Anti-greenhouse* (issues #530, #563). The stratosphere, the methane
  above the tropopause in its near-infrared bands and the organic haze
  its photolysis makes, absorbs starlight and radiates it half back to
  space, so the surface never gets that half. `climate::absorbed_w_m2`
  takes the share `0.5 m / (m + 0.002 bar)` off the light the surface
  absorbs (`CH4_NEAR_IR_MAX`, `CH4_NEAR_IR_HALF_BAR`), `m` the methane
  above the 0.1 bar tropopause that the cold trap lets through
  (`column::stratospheric_methane_bar`); the internal heat is not
  touched, and the stratosphere that absorbs it is not warmed in the
  column. The share is taken only under the skin's stratosphere: under
  the equilibrium's profile the column's own shortwave absorbs that
  light in the stratosphere and the column sends it out, so taking the
  share off as well counted it twice (0.83 W/m² on Titan; issue #1331,
  fixed by #750, Wiki study 87 § 3). The maximum, 0.5, is the limit of a layer that absorbs all
  the light and radiates half of it down. The half-column is anchored
  on Titan (issue #563): McKay, Pollack & Courtin 1991 (*Science* 253,
  1118, abstract checked) find the anti-greenhouse cools its 94 K
  surface by 9 K, the greenhouse warming it by 21 K, so its surface
  keeps `(94 / 103)⁴` of the light under the same greenhouse, a share of
  0.306; their split of the light, 1.5 W/m² absorbed in the
  stratosphere of 2.6 W/m² (reproduced by Robinson & Catling 2012, ApJ
  757, 104, §4.3), half of it going up, gives 0.29. The reference
  Titan's cold trap lets through 0.0031 bar, which takes 0.304 (0.11
  with the calibration of issue #530, `0.3 m / (m + 0.005 bar)`). Since
  a warmer tropopause lets more methane through, a Titan nearer its
  star loses more. A world of 26 bar of methane takes nearly all of the
  0.5. One value serves every star, though redder stars put more of
  their light in methane's bands.

**The sea's methane share** (`SEA_METHANE_SHARE`, 0.5; study 24, part
3). One number stands for two things: the air's methane over a sea, as
a share of pure methane's saturation (its relative humidity), and the
sea's methane mole fraction (Raoult's law), the rest of the sea being
the nitrogen it dissolves and ethane. The first is measured: the
Huygens GCMS found a methane mole fraction of (5.65 ± 0.18) × 10⁻²
from 6.7 km to the surface (Niemann et al. 2010, *J. Geophys. Res.*
115, E12006, doi:10.1029/2010JE003659; abstract read: it supersedes
the 2005 results), under 1.467 bar at 93.65 K (Fulchignoni et al.
2005), so 0.0829 bar of methane against the 0.1689 bar of pure
methane's saturation there (`science::volatiles`), a relative humidity
of 0.49 ± 0.02 (derived); Lora & Ádámkovics 2017 (arXiv:1610.06277,
read) state that the GCMS "measured a near-surface relative humidity
of roughly 50% near the equator (Niemann et al., 2010)". The value is
`Source:` that measurement. The
second is a model's: the sea compositions published for an air of
about 6 % methane run from 0.32 (Tan, Kargel & Marion 2013, *Icarus*
222, 53, doi:10.1016/j.icarus.2012.10.032, 93.7 K; closed, as Glein &
Shock tabulate it) to 0.68 (Glein & Shock 2013, *Geochim. Cosmochim.
Acta* 115, 217, doi:10.1016/j.gca.2013.03.030, full text read, their
Table 4 at 90.69 K), and Glein & Shock put the polar seas under the
Huygens air at "62.4 % CH₄, 22.9 % C₂H₆, 12.4 % N₂, and 2.3 % C₃H₈"
(§ 5), 63 to 77 % if the lakes buffer the air. Half methane sits
inside that range; the model's Titan sea (half methane, 19 % N₂, 31 %
ethane, `surface::methane_freezes`) holds more ethane than Glein & Shock's.
Departure: Raoult's law ties the two numbers, whereas a non-ideal sea
(Glein & Shock's van Laar model) holds more methane than its air's
relative humidity; and the Huygens site is an equatorial plain, drier
than the polar seas.

The asked Titan (`titan-like`), which pins its N₂ factor at 1 and aims
at 1.3 times Titan's methane stock and at its surface pressure (see
[atmospheres.md](atmospheres.md)), comes out at 91.0 to 96.4 K and 1.464
to 1.469 bar on seeds 1 to 8 (87.2 to 93.6 K and 1.465 to 1.470 bar
before #1505 and #1550), drawn in its system, against Titan's 93.7
K and 1.47 bar. Legacy's, at Saturn's orbit with `n2 = 0.82` (seeds 1 to
40 of `archetype_census`), came out at 92.4 to 94.5 K (mean 93.69 K,
median 93.75 K), 1.31 to 1.61 bar (median 1.48 bar) and 5.5 to 5.9 %
methane (median 5.7 %), against Titan's 5.65 % (95.1 K and 6.6 % on the
spectral column before the opacity was re-anchored; 91.0 to 93.3 K and
3.9 to 5.8 % before the anchor of issue #563; 90.4 to 94.5 K and 3.7 to
6.8 % before the anti-greenhouse). Seed 182's planet d of
`planet_census` is a hydrocarbon world under the 150 K line (129 K on
the grey column, 136 K before the anchor, 149 K before the
anti-greenhouse), with 0.9 bar of methane in its air (1.8 bar on the
grey column) and the rest of its methane in its seas.

**The moist plateau.** On a saturated column the levels that radiate to
space sit on water's saturation curve whatever the surface temperature,
so the OLR flattens: the Simpson–Nakajima limit (Nakajima, Hayashi & Abe
1992, doi:10.1175/1520-0469(1992)049<2256:ASOTGE>2.0.CO;2). Goldblatt,
Robinson, Zahnle & Crisp 2013 (doi:10.1038/ngeo1892, abstract checked)
find it at 282 W/m² line by line, Boukrouche, Lichtenberg & Pierrehumbert
2021 (doi:10.3847/1538-4357/ac1345, §III.1 read in arXiv 2107.14150) at
283 W/m² and Hamano et al. 2015 (doi:10.1088/0004-637X/806/2/216) at
280 W/m². Line-by-line curves rise to a maximum near 350-400 K and fall
a few per cent to the asymptote (Goldblatt et al. 2013, Fig. 2). Legacy's
spectral column does the same over Earth's air, saturated: 294.6 W/m² at
360 K, then 283.4 to 283.9 W/m² over 500-640 K (legacy's column; the
rewrite's plateau is 2.2 % higher and its own peak was not measured). `MOIST_PLATEAU_W_M2` is
that asymptote, 283.5 W/m² in legacy (the rewrite's plateau is 289.7 W/m²,
+2.2 %, see "The runaway branch" below), computed once on a finer grid (80 levels per
decade, converged to 0.5 W/m²); it moves by under 2 % with CO₂ up to
1e-2 bar and with one to three times Earth's nitrogen. The old Eddington core
(`T⁴ = T_eq⁴ (1 + ¾ τ) + q/σ`) had no plateau: its moist OLR peaked at
253 W/m² at Earth's composition and fell with nitrogen.

**Broadening.** The lines take the total pressure at each level from the
table, whose Voigt widths grow with it, CO₂'s and water's each broadened
by the air and by the gas itself in proportion to its share; the
continua grow as the product of the absorber and its partner, the CO₂
pairs as the CO₂ density squared. The knees and broadening shares of the
grey laws (`BROADENING_KNEE_BAR`, `LOCAL_KNEE_BAR`,
`WATER_FOREIGN_BROADENING`, issues #440 and #441) are gone with them.
Argon counts as air in the broadening, although it broadens less than N₂
(0.78 of N₂ for CO₂, about 0.37 of air for water, measured): a departure
(*Argon (study 29)* above). Methane's grey stand-in kept the whole
pressure, its own counted as the saturated amount `u` (see **Methane**
above), standing for Titan's collision-induced greenhouse; since study 36
the column holds that greenhouse as HITRAN's N₂–CH₄ and CH₄–CH₄ pairs,
which grow as the product of the two gases' densities.

**Thick nitrogen.** At 1 AU with modern CO₂ (4e-4 bar) and no
thermostat, an Earth keeps a moist balance at 300, 310 and 319 K under 2,
5 and 11 bar of N₂; on the old core 2 bar already ran away. The
thermostat holds an Earth under 2 or 3 bar of N₂ at 288 K with 1.3e-5
bar of CO₂, and an Earth with no CO₂ under its own albedo falls to
277 K, below 288 K (Lacis et al. 2010, doi:10.1126/science.1190653).

Doubled nitrogen warms the late Archean Earth by 4.4 °C in the clear-sky
1-D model of Goldblatt et al. 2009 (doi:10.1038/ngeo692), by 7 °C in
the GCM of Charnay et al. 2013 (doi:10.1002/jgrd.50808), and by 3 to 7 K
in Wolf & Toon 2014 (doi:10.1089/ast.2013.1112). In Charnay's setting
(0.82 of today's Sun, 10 mbar of CO₂, no thermostat, Earth's albedo 0.3
held fixed) the all-sky column goes from 275.4 K to 285.7 K, +10.3 K.
At a fixed 275 K surface the doubled nitrogen holds back 9.1 W/m², about
half of it the lines' wider Lorentz wings and half the colder moist
adiabat and the vapour it keeps; but the cloud cover grows from 0.39 at
275 K to 0.61 at 285 K, and with the albedo held fixed each new cloud
brings its longwave trapping without its reflection: half a cloud.
Goldblatt's 1-D model keeps its clouds in a fixed albedo, so the test
compares the two airs at a fixed cloud cover, that of the 1-bar
climate (0.40 at 275.4 K): +4.9 K, inside the 1-D range of 4 to 5 K
(the clear sky alone gives +4.3 K).

**Steam.** A steam runaway's gases are fixed, its surface no colder than
the saturation temperature of its steam. Pure steam follows the plateau
too: 10 bar of it leave the plateau at about 1100 K, where the dry
adiabat from the surface reaches the emitting levels (Boukrouche et al.
2021 find about 1050 K under 10 bar, Goldblatt 2015,
doi:10.1089/ast.2014.1268, a rise past 1500 K through the 4 µm window).
The column holds at most 70 bar of steam (`STEAM_MAX_BAR`), the steam
under it changing nothing. The cap was calibrated on the grey column,
which had no window: a deeper steam column left its plateau ever later
(about 2600 K under 300 bar, 20 000 K under the 1.6e5 bar of a 30 %-water
Earth), where Boukrouche et al. find the end of the plateau reaching a
constant of about 1800 K as the steam thickens to 295 bar; the cap put
it at 1800 K. The spectral column has the window, and keeps the cap so
that a runaway's 1.6e5 bar of steam stay inside its opacity table, which
ends at 100 bar.

**Water vapour.** Where water is kept and there is no runaway, the air
above the ocean or the ice holds 77 % of the saturation pressure
(`RELATIVE_HUMIDITY`, `Source:`; study 24, part 8): Earth's surface air
holds "a mean value of 75%–80% over most oceans in all seasons" (Dai
2006, *J. Climate* 19, 3589, doi:10.1175/JCLI3816.1; abstract read,
15 000 stations and ships, 1976-2005). 0.77 is the surface value of the
fixed relative humidity of Manabe & Wetherald 1967 (*J. Atmos. Sci.*
24, 241, doi:10.1175/1520-0469(1967)024<0241:TEOTAW>2.0.CO;2; read in
study 33 from the scan GFDL hosts: their eq. 2, the surface value fitted
to observed hemispheric means), as the codes that
implement their profile take it (konrad's `Manabe67`, `rh_surface=0.77`;
climlab's `FixedRelativeHumidity`, `relative_humidity=0.77`). How much
water that profile puts in Earth's column, and why one column holds
less than the observed 2.45 to 2.53 cm, is in
[radiative transfer](radiative-transfer.md), *How much water one column
holds* (study 33, issue #654). The
saturation is `water::vapour_saturation_bar`: the sublimation curve of
ice Ih below the triple point (273.16 K, 611.657 Pa; Wagner et al.
2011, IAPWS R14-08(2011), eq. 6), the saturation curve over liquid from
the triple point to the critical point (Wagner & Pruss 1993, IAPWS
SR1-86(1992), eq. 1), and the critical pressure, 22.064 MPa (IAPWS
SR1-86(1992)), above the critical temperature (647.096 K); and never
more than the body's whole water
would weigh as vapour (`m_water g / (4π R²)`): a trace of water cannot
put a hundred bar of steam in the air. The temperature and the vapour
are solved together (`wet_balance`): the coldest surface temperature
whose column, its vapour at that temperature, sends out what the surface
absorbs, scanned up from the black-body temperature in steps of at most
3 % to the critical point. With none, the absorbed light and heat exceed
the moist limit and the water runs away: the climate then puts all the
body's water in the air at the temperature of `surface_temperature_k`,
a stand-in, as in legacy (`climate::wet_climate`, l.1212): a body without a balance boils (`climate::wet::boils`), and the chain runs its climate again on its steam, so this air is never the one a boiled body keeps. A runaway's steam is already in the gases and is kept as it is.

**Carbonate thermostat.** On a planet with plates and water, weathering
draws CO₂ down faster when it is warm and volcanoes give it back (Walker,
Hays & Kasting 1981, doi:10.1029/JC086iC10p09776). The model sets the CO₂
so that a surface at `THERMOSTAT_K`, 288 K (a calibration on Earth), the
vapour taken at that temperature, sends out what it absorbs (solved in
`ln CO₂`; the rewrite weighs each CO₂ on its own absorbed light, see
"The absorbed light of the thermostat and the wet balance (issue #681)"
below). That balance is the skin column's; the upper atmosphere's loop
then finds, within each of its passes, the CO₂ at which the
radiative-convective equilibrium's surface is at 288 K, its first step
from this thermostat retargeted on the equilibrium's offset ("Where the
loop runs and how it ends" in [radiative transfer](radiative-transfer.md)).
It can build the CO₂ up past what the air held before the
climate (what escape and the cold trap left of it), since weathering
slows and the volcanoes keep giving: up to the planet's carbon inventory
(all it outgassed, `CarbonCycle::inventory_bar`), at most its maximum
greenhouse (`maximum_greenhouse`, `Body::greenhouse_co2`; issue #522).
That maximum is the model's own, not a published edge: a golden-section
search in `ln CO₂` for the amount at which a surface at 288 K gains most,
the light it absorbs under the albedo that CO₂ gives against what the
spectral column sends out. Three things in the model cap it:

- CO₂'s bands saturate: the correlated-k lines, the MT_CKD far wings and
  the CO₂–CO₂ pairs close the 15 µm region, so each bar adds less
  trapping;
- where the CO₂ of a cold column reaches its saturation
  (`volatiles::co2_saturation_bar`, its frost below 216.592 K, its
  liquid above) it condenses, the air follows CO₂'s pseudo-adiabat
  (`column::co2_lapse`, Kasting 1991 Appendix B, over the condensate
  stable where each step starts, the step that crosses the triple point
  split there by `column::co2_step`) and the tropopause
  (`climate::tropopause_k`, the skin temperature `T_eff 2^-¼` of the
  climate's own albedo) cold-traps it;
- its Rayleigh scattering keeps growing with the column, averaged over
  the star's spectrum (the legacy's black body, `albedo::spectrum`; the
  rewrite's table of model spectra, `starlight::star_bands`), while its
  near-infrared absorption (`planet::shortwave`) takes back part of what
  it reflects. A red star's light scatters less and falls more in the
  absorption bands, so the maximum holds at a lower flux.

Kopparapu et al. 2013 (doi:10.1088/0004-637X/765/2/131) find the same
mechanism and put its edge at 1.70 AU round the Sun (0.343 S⊕). The model
lands closer in. Legacy's column put the outer edge of an Earth, the last
orbit with liquid water, at 1.535 AU (0.424 S⊕, +24 % over the 2013
fit), and round 4500 K and 3300 K stars 25 % and 20 % above it (1.47 AU
before the near-infrared absorption, 1.78 AU on the grey column). The
rewrite's solver measures the edge against Kopparapu et al. 2014's fit
(tier-3 test `outer_edge_against_kopparapu_2014`): 1.513 AU round the
Sun, +22.9 % in flux (0.4367 against 0.3555 S⊕) at 5772 K, +24.0 % at
4500 K and +19.9 % at 3300 K, falling with the star's temperature as the
fit does. The gap is a documented departure (#595), not a bound. Two
parts of legacy's gap were measured: the thick CO₂ column sends out too much, 73.5 W/m²
under 8 bar at 1.70 AU against Kopparapu's 67.4, so it needs less light
to stay warm; and the albedo at their maximum greenhouse is 0.455
against their 0.417. Neither is tuned away: legacy's tests pinned what its model reached
(1.535 ± 0.005 AU), the rewrite measures the gap instead, and issue #595 holds the search for the missing physics
(the CO₂ far-wing shape against MT_CKD, CO₂ ice clouds, the 0-D
column's stratosphere, the HITRAN versions). If the maximum is not
enough, the planet keeps the CO₂ of its maximum greenhouse and is
colder: below 273 K its water freezes, and where its surface is too
cold to keep that CO₂ it frosts out until the air keeps what the surface
allows (`collapsed_climate`). If no CO₂ at all is still too warm, the
planet is hotter. Only a temperature reached is `regulated`.
The grid's `carbon_cycle` is unchanged; part 3 aligns them.

**Bond albedo** (`surface::cover`, `radiation::albedo::shortwave_budget`, issue #510). The
albedo is no longer Earth's 0.3 for everyone: it follows what covers the
disc, and the climate and the albedo are solved together as a fixed point
(`Context::with_albedo` turns an albedo into the equilibrium temperature
the column absorbs at). The disc is split, planet-wide, into open ocean
(0.06), bare land (0.25 under an air, the regolith's 0.11 on an airless
body, shielded from space weathering by `1 - exp(-p / 1e-4 bar)`), water
ice and snow (0.6, down to 0.2 under a methane haze or an old fallout, see "Calibration
of `FALLOUT_ALBEDO`", and from its age without an air, 0.11 to 0.85, see "Icy
albedo from surface age"; since #796, from the planet's own annual energy
balance profile for a rapid rotator, [How warm is each
latitude?](energy-balance-climate.md), and from the ice line at -5 °C
and the equator-to-pole contrast of an Earth-like planet,
`ice_line_share`, for a tidally locked rotator only; as far as the
body's water reaches as ice sheets, at the coldest end: see "The ice
reach" below), weighted by the
light it receives, not by its area (see "Ice weighted by sunlight"),
frosts of N₂, CH₄ and
CO₂ (0.75, the share `frost / 0.02 bar` of the disc, all frosts together)
and of volcanic SO₂ (0.63, its part of that share). What the air adds over
this ground (the water clouds, Rayleigh scattering, the absorption of the
star's light, the methane haze and the sulphuric acid deck) lives in
[radiative-transfer.md](radiative-transfer.md#the-shortwave-half-the-bond-albedo),
with its sources, calibrations and departures, and in
`science::radiation::albedo`. The surface cover above lives in
`science::surface`; the global climate that solves it with the temperature
is not ported yet.

**The surface cover's values** (study 24 of the
[Wiki](https://github.com/cyboooooorg/map-generator/wiki/24-surface-cover-audit),
parts 4 to 7, for planet PR 2d-2). Each value, the source read and how
far:

- *Open ocean, 0.06* (`OCEAN_ALBEDO`, `Source:`). Payne 1972 (*J.
  Atmos. Sci.* 29, 959, doi:10.1175/1520-0469(1972)029<0959:AOTSS>2.0.CO;2;
  abstract read) measured "0.061±0.005 for heavily overcast skies …,
  indicating isotropic radiance distribution", the albedo averaged over
  every angle of the light, which a planet-wide cover takes; under a
  clear sky it runs from 0.03 at a high sun to 0.45 under 10°. Jin et
  al. 2004 (*Geophys. Res. Lett.* 31(22), doi:10.1029/2004GL021180;
  abstract read) give a look-up table, no single value.
- *Airless regolith, 0.11* (`REGOLITH_ALBEDO`, `Source:`, was a
  calibration). The Moon's Bond albedo, 0.11 (NASA NSSDC Moon fact
  sheet, read). Departure: Mercury's is 0.068 on its fact sheet (read;
  legacy remembered 0.09), so the model's Mercury is brighter by 0.04.
- *Earth's ocean share, 0.71* (`EARTH_OCEAN_COVER`, `Source:`).
  Charette & Smith 2010 (*Oceanography* 23(2), 112,
  doi:10.5670/oceanog.2010.51; full text read, Table 1) put the ocean
  at 361.84e6 km², 0.709 of Earth's 510.06e6 km² (`4π R²` with the
  volumetric mean radius 6371.0 km of the NASA Earth fact sheet;
  derived).
- *Ice sheet thickness, 1.94 km* (`ICE_SHEET_THICKNESS`, `Source:`, was 1.5 km
  from memory). The mean thickness of Antarctica's ice, shelves
  included, 1937 m (Fretwell et al. 2013, Bedmap2, *The Cryosphere* 7,
  375, doi:10.5194/tc-7-375-2013; full text read, Table 7; 2126 m
  without the shelves). Plaut et al. 2007 (*Science* 316, 92,
  doi:10.1126/science.1139672; full text read for study 60, p. 4) sound
  Mars's south polar layered deposits to more than 3.7 km, 1.6e6 km³ in
  all; they give no area, so no mean thickness follows. A thicker sheet covers less: a
  nearly dry body whitens about 16 % less of its disc than at 1.5 km:
  the thickness alone gives 23 % less, and the reach also changes
  density, from legacy's 1000 kg/m³ of liquid to 917 kg/m³ of ice Ih
  (`1500 · 1000 / (1940 · 917) = 0.84`, derived).
- *Pole-to-equator contrast, 42 K* (`ICE_LINE_CONTRAST`, `Source:`).
  North, Cahalan & Coakley 1981 (*Rev. Geophys. Space Phys.* 19, 91,
  doi:10.1029/RG019i001p00091; full text read) write Earth's annual
  mean temperature `T(x) = T₀ + T₂ P₂(x)` and take "the observed value
  for T₂ (−28.0°C)"; with `P₂ = (3x² − 1)/2` that is
  `T₀ − 42 K (x² − 1/3)` (derived). North 1975 (*J. Atmos. Sci.* 32,
  1301 and 2033) was not reached (the publisher's site refuses scripts);
  the review is by the same author. The disc colder than the ice line
  then follows by definition: `1 − x_s`, with
  `x_s² = 1/3 + (T_mean − T_ice) / 42 K` (`ice_line_share`,
  `Definition:`, the disc being uniform in `x`). The whole disc is under
  ice once `x_s` reaches 0, at a mean of `T_ice − 42 K / 3`, about 254 K
  (`ICE_COVERED_TEMPERATURE`, `Definition:`, where 2d-3's frozen branch
  starts).
  Replaced since #796 (study 42 of the
  [Wiki](https://github.com/cyboooooorg/map-generator/wiki/42-seasonal-energy-balance),
  § 2): the 42 K is the two-mode energy balance model's Earth, and a
  planet with a profile takes that model solved for itself, its contrast
  set by its own tilt, air and rotation. The two temperatures are then
  the planet's own, the lowest and highest means of the stable branch of
  its ice line: 255.082 K and 291.876 K for Earth instead of 254 K and
  296 K. A tidally locked rotator keeps the fixed ones until #604. See
  [How warm is each latitude?](energy-balance-climate.md#what-the-engine-does).

**Calibration of the ice line** (`ICE_LINE_TEMPERATURE`, −5 °C, kept). Budyko
1969 (*Tellus* 21, 611, doi:10.3402/tellusa.v21i5.10109; full text
read) lets the ice cover extend over the area "with temperature equal
to or lower than the temperature observed now at 72°N", the mean
latitude of the Arctic ice edge; North et al. 1981 write that rule as
the annual-mean isotherm "T(x_s) = T_s = −10°C". With −10 °C and the 42
K contrast, Earth at 288 K keeps 3.8 % of its disc under ice (derived),
the permanent ice; −5 °C keeps 10.2 %, which also counts the seasonal
sea ice and snow the planet-wide albedo has to carry. Target: about a
tenth of Earth's surface, Antarctica's 13.92e6 km² with its shelves
(2.7 %, Fretwell et al. 2013, Table 7) and the 34e6 km² of ocean with
sea ice at some point of the year (6.7 %, the NSIDC sea ice page,
read: "about 9 percent" of the ocean). Searched and not found: a
single annual-mean share of Earth's disc under ice and snow, and an
energy-balance ice line fitted to it. With the profile of #796 the
calibration is checked again on the same target: Earth keeps 10.57 % at
−5 °C, inside the 9.2 % to 11.2 % band, so it is not refitted (study 42,
§ 5;
[How warm is each latitude?](energy-balance-climate.md#calibrations)).

**Ice weighted by sunlight** (decision of 2026-11-24, study 24 of the
Wiki, planet PR 2d-2). A cap over the polar share `1 − x_s` of the area
receives less than that share of the light, so the ground albedo counts
the ice by the annual-mean insolation `S(x) = 1 + s₂ P₂(x)` (mean 1 over
the disc), not by area. The ice's sunlit share is then
`∫_{x_s}^{1} S dx = (1 − x_s) + (s₂/2)(x_s − x_s³)` (`Definition:`,
the integral of `P₂`; retired with #796, see below: a planet with a
profile takes the exact moment of the annual insolation instead,
`IceExtent::sunlit`, and a locked rotator uses `locked_sunlit_ice`). `Cover`
keeps both: `ice`, by area,
which the map will read, and `ice_sunlit`, the share the ground albedo
mixes, times `(1 − frost)`; since #1018 the reach bounds the
extent's area before the cover (see "The ice reach"). Counted by area, Earth's ground came out at 0.165
against the 0.122 of CERES under clear skies, its Bond albedo at 0.314
against 0.29 to 0.31. Counted by sunlight, Earth's ground is 0.1445
(derived, from the code's own cover: the cap receives 6.07 % of the
light) and its Bond albedo 0.304: the ground is still 0.023 over the
CERES value, the Bond albedo inside the 0.29 to 0.31 target. The
weighting stays; only the edge `x_s` comes from the planet's own
profile instead of the 42 K. Past a tilt of 53.9° the poles receive
more annual-mean light than the equator (derived: where the pole's
`sin β / π` equals the equator's `(2/π²) E(sin β)`, `E` the complete
elliptic integral of the second kind; Nadeau & McGehee 2017, Fig. 2b,
show the two about equal at 54°), and the ice can form an equatorial
belt rather than a cap (study 42, § 10); 54.7° is only where `s₂`
changes sign. The engine picks caps or a belt from the full profile
(`Annual::orientation`, the colder end of its ice-free profile), not
from `s₂`. The retired `P₂` weighting did not weigh a belt; the extent
of the profile weighs a belt by the light it receives too ([How warm is each
latitude?](energy-balance-climate.md)). Since #796 the cover takes the
ice as an argument (`surface::Ice`: none, the whole disc, the extent of
the planet's energy balance profile, or a locked rotator's
`ice_line_share`), and Earth's cap at 288 K covers 10.70 % of the area
and receives 6.12 % of the light, a ground of 0.1448 (derived, tier 1,
on the science fixture `test_points::earth_ice`: the fixed law inputs
`B` = 1.98 and co-albedos 0.720 and 0.473 at 288 K, and `D_E`). The
engine's own Earth body keeps 10.57 % (`earth_ice_share_stays_in_its_band`):
it takes its own `B` and co-albedos, under its air's vapour, on the
fixtures' one-day period, so the two numbers come from different
setups, not from a drift.

*Retired with #796.* The `P₂` weighting described in the points below
no longer sets the ice of any planet: a rapid rotator takes the exact
annual insolation of its profile, a locked one `locked_sunlit_ice`. It
is kept as a test reference, `the_annual_p2_moment_is_ward_s`, and its
Earth numbers below (10.2 % of the area, 6.07 % of the light) are those
of the 42 K cover it was used with.

- *The coefficient* (`Source:`). Nadeau & McGehee 2021 (*J. Math. Anal.
  Appl.*, 125129, doi:10.1016/j.jmaa.2021.125129; full text read in
  arXiv:1810.10081) expand the annual-mean insolation of a rapid
  rotator, normalised to a global mean of 1, as
  `s(x, β) = Σ A₂ₙ P₂ₙ(cos β) P₂ₙ(x)` (Theorem 1.1), with `A₂ = −5/8`
  (eq. 39 writes `1 − (5/8) P₂(cos β) P₂(x)`). So
  `s₂ = −(5/8) P₂(cos β)`: −0.625 at 0°, +0.3125 at 90°. Nadeau &
  McGehee 2017 (*Icarus* 291, 46, doi:10.1016/j.icarus.2017.01.040;
  full text read in arXiv:1510.04542) give the same first term. Both
  start from the integral of Ward 1974 and McGehee & Lehman 2012 (not
  read, cited by them).
- *Earth's numbers* (derived). At β = 23.44°, `s₂ = −0.477`; the −0.482
  of North's energy-balance models is the same term at β = 23°
  (Nadeau & McGehee 2021, § 6.1). At 288 K under the 42 K profile
(`x_s = 0.898`) the cap
  covers 10.2 % of the area and receives 6.07 % of the light, 0.59 of
  its area share.
- *Truncation at `P₂`*. Nadeau & McGehee 2021 find the second degree
  "sufficient for Earth's obliquity", and the series slow to converge
  at the poles, without a figure for a polar cap. Integrating their
  eq. (1) numerically (derived): Earth's cap receives 5.82 % of the
  light, so `P₂` overstates it by 4.4 % (0.0026 of the disc); at β = 0°
  by 24 %, since `P₂` keeps 0.375 at the pole where the exact value is
  0; at 90° by 2 %. Searched and not found: a published error for a
  polar cap share.
- *Limits*. The shape holds for a spin period much
  shorter than the year; eccentricity only scales the magnitude, by
  `(1 − e²)^(−1/2)`, and leaves the distribution `s(x, β)` unchanged
  (Nadeau & McGehee 2017, eqs. 1 and 2). A slow or tidally locked
  rotator (Mercury and Venus count as slow) has no zonal annual mean
  and needs another weighting: a locked one uses `locked_sunlit_ice`
  (see "Tidally locked rotators"); a slow unlocked one is not handled. Between 47° and 63° of obliquity (117°
  to 133°) the insolation takes a "W" shape that the degree two misses;
  the degree six is the first to catch it.

**The ice reach** (`surface::ice_reach`, decision of 2026-11-24). The water
inventory spreads as ice over the whole body, to the share
`inventory / (ρ_ice · 4π R² · ICE_SHEET_THICKNESS)`, capped at 1. The
ice is ice: `ρ_ice` is `water::ice_ih_density` at one standard
atmosphere (101 325 Pa, a `Definition:`) and at the melting temperature
of ice Ih at that pressure (`water::ice_ih_melting_temperature`, IAPWS),
about 917 kg/m³. Legacy spread liquid water at 1000 kg/m³ over Earth's
area scaled by `R⁻²`, a density with no source; the function now reads
the planet's radius in metres, so no Earth-area constant is needed and
legacy's `OCEAN_LAYER_KM` is not ported.

**Where the reach puts the ice** (#1018, decision of 2026-12-06,
[study 60](https://github.com/cyboooooorg/map-generator/wiki/60-ice-reach-placement)).
Until system engine 37 the reach thinned the ice: the area and the
light of the climate's extent were both multiplied by it, and the
energy balance's co-albedo under ice (`Ice::Full`) was diluted by it
too, so a Mars-like below its snowball threshold was a planet under a
thin, dim ice everywhere. Limited water is instead cold-trapped: "the
water vapor is transported by the atmosphere until it condenses and
precipitates ... onto the ground in cold regions. This mechanism tends
to dry warmer regions and to accumulate condensed water in cold traps"
(Leconte et al. 2013, § 4); "When water is in very limited supplies,
its state is mostly determined by the temperatures of the coldest
regions of the surface" (Turbet et al. 2016, § 3); "the primary factor
in the H2O ice distribution is the annual mean surface temperature
distribution" (Wordsworth et al. 2013, § 3.2.2). So:

- **The sheets** (`Annual::ice`). When the extent covers more than the
  reach, the ice is one zonal region of the reach's area at the colder
  end of the annual profile (`Annual::orientation`, study 42 § 10):
  caps `Cap(1 − reach)`, or a belt `Belt(reach)` when the equator is
  the colder end (a tilt past about 54°; Jakosky & Carr 1985 describe
  the move of Mars's ice to low latitudes at high obliquity, and
  Madeleine et al. 2009 quote Levrard et al. 2004's polar cap unstable
  past about 35°). Its light is the exact moment of the annual
  insolation over it. The rest of the region the climate would ice is
  cold bare ground. The cover lays the sheets as given; it caps at the
  reach only the whole disc of a frozen start (`Ice::Full`) and a locked
  rotator's ice line, from its night side (`Ice::Locked`).
- **Pure ice.** The co-albedo under ice is that of a disc wholly under
  ice (`Ice::Pure`), whatever the reach: the ice where it lies is ice.
- **Two edges.** `planet.surface.zonal.ice-sheet-edge` is the sheets'
  edge, which the albedo, the seasonal profile and a world without a
  water cycle read; `planet.surface.zonal.ice-edge` is the profile's ice
  line, where the annual-mean profile under the sheets crosses
  `ICE_LINE_TEMPERATURE`, which the sea ice and the ocean's transport
  read (a sea freezes where it is cold, whatever the sheets), and the
  seasonal solve, whose sea takes the land column's capacity inside it.
  They are the same edge when the water reaches as far as the extent; a
  body whose reach is 1, as Earth, is unchanged bit for bit.
- **The feedback stops with the water.** The co-albedo steps at the
  sheets' edge, not at the line, so the branch of edges
  (`Annual::branch`, its turning points `T_cov` and `T_free`) is the
  balance's own with that step: past the reach the line moves with no
  more ice-albedo feedback. A planet whose water covers a fiftieth of
  its sphere has no unstable branch and no snowball: its stable branch
  runs down to a global line over cold, bare ground.
- **Measured** (tier-3 `the_ice_reach_census`, system engine 37): the
  twelve Mars-likes keep a global ice line under caps of 2.1 % past
  78.3°, their global mean within 1 K of engine 32's (seed 2, 214 to
  215 K); the default seeds' bodies tilted past 54° (26 f and g, 51 c,
  60 e) lay belts. Before, with the water cycle cut in the map, the
  Mars-like of seed 2 iced 100 % of its land; the sheets ice 2.1 %.
- **Departures.** The profile is zonal: under a thick air the coldest
  places are high ("at 1 bar ... the correlation is primarily
  altitude-dependent", Wordsworth et al. 2013, § 3.2.1), which the
  sheets do not follow. No circulation, ice flow or basal melting (Menou
  2013's 320 to 770 m on locked planets, as Turbet et al. 2016 quote
  it). Ranking the cold traps by the annual-mean saturation pressure
  over ice instead of the temperature is left open (study 60).

**Calibration of `ocean_fraction`** (kept, scaled by the basins,
since #774). `1 − exp(−k x)` with `k = −ln(1 − 0.71)` and
`x = oceans · 3.7 / capacity`: the sea level of a body follows its
hypsometry, which the planet model does not draw. Searched and not found:
a published law from a water inventory to the share of a planet under
sea (study 24, part 7). Cowan & Abbot 2014 give the basins' capacity,
`3.7 (R/R⊕)² (g⊕/g)` Earth oceans, which the ocean-world class reads too
(*The ocean world*), not the share under sea. The scaling is derived from
theirs: the basins' area goes as `R²` and their depth as `1/g`, so with a
relief of Earth's shape two bodies whose basins are filled alike have the
same share under sea. At the capacity the fit gives 99 % on any body
(`1 − 0.29^3.7`), where the paper drowns all land: the two agree there
without being fitted to. The capacity follows `1/g` at any gravity, while
the world draws no relief above 2.49 times Earth's (`relief_scale`): under
about Mars's gravity its basins are shallower than the capacity takes them.

**Calibration of `SOIL_ALBEDO`** (0.25, kept): Mars's Bond albedo,
0.250 (NASA Mars fact sheet, read), a thin air over dust. Searched and
not found: a planet-wide broadband albedo of bare weathered soil;
Henderson-Sellers & Wilson 1983 (*Rev. Geophys.* 21, 1743,
doi:10.1029/RG021i008p01743; abstract read) give no value in their
abstract, and the full text is closed.

**Calibration of `ICE_ALBEDO`** (0.6, kept): the middle of "Sea ice
reflects 50 to 70 percent of the incoming energy" (NSIDC, quick facts
on sea ice, read), under snow: Perovich et al. 2002 (*J. Geophys. Res.*
107(C10), doi:10.1029/2000JC000438; abstract read) measure 0.8 to 0.9
on dry snow over sea ice, 0.65 on bare white ice and 0.4 on average
once melt ponds form; Warren 1982 (*Rev. Geophys.* 20, 67,
doi:10.1029/RG020i001p00067; abstract read) gives no broadband value
in its abstract. Searched and not found: a planet-wide broadband albedo
of a mix of sea ice and snow.

**Calibration of `FALLOUT_ALBEDO`** (0.2, the user's choice of
2026-12-29, issue #1550): the albedo of water ice under the organics that
a whole methane haze drops on it. The ice's albedo goes linearly from
`ICE_ALBEDO` to it with the haze's strength (`veils::methane_haze`, 0 to
1: near 1 on Titan, 0 on Earth). It is the middle of the whole surfaces
the published Titan models take: 0.15 (Lefèvre et al. 2026, Table 3), 0.2
(Han & Lora 2025, § 2) and 0.3 (Charnay et al. 2015), which are choices,
not measurements. Searched and not found: a measured bolometric albedo of
Titan's whole surface ([Wiki study
107](https://github.com/cyboooooorg/map-generator/wiki/107-titan-cold-bias),
section 4). Not studied: a law of the fallout's cover. Clean ice left the
reference Titan at 91.74 K; it settles at 94.66 K, 1.0 K over Huygens's
93.65 K and 1.8 K over Titan's area mean, about 92.9 K, which study 107
(section 2) derives from the brightness temperatures of Jennings et al.
2011. Bare land, the ocean and the frosts keep their albedos. Limitations:

- Where no old fallout covers the ice (below), it follows the haze of the
  present air: it darkens at once, whatever its age, and brightens at once
  when the methane freezes out or the CO₂ outgrows it. A warmer surface
  holds more methane, so a thicker haze and a darker ice, a feedback in the
  range where a methane sweep already showed two climates (measured before
  this law, below).
- On a frozen hazy planet warm enough for snow, fresh snow would bury the
  fallout, which the law does not see.
- Under a whole haze the ice, 0.2, is darker than bare land, 0.25: on a
  body with little open sea (under about 26 % of its disc, derived)
  growing ice warms the ground instead of cooling it.

**Ice under an old fallout** (#1565; `science::photochemistry::fallout_covers`,
recorded as `planet.air.fallout`). A moon that has lost its methane to
the light has no haze left, but the organics it made are still on the ground.
All of its water ice then takes `FALLOUT_ALBEDO`, haze or not, when three
conditions hold:

- the photolysis destroyed at least `FALLOUT_METHANE` of methane, 0.1 kg/m²
  (the methane the shoreline kept less what the photolysis left, over the
  gravity);
- the equilibrium temperature is under `METHANE_SURVIVES`: warmer, the
  methane ends as CO₂ and not as organics;
- the air the chain made weighs `ERODING_PRESSURE` (0.01 bar) or more. Under
  a thinner one the ice's albedo belongs to its age (*Icy albedo from surface
  age* below, #560).

**Calibration of `FALLOUT_METHANE`** (0.1 kg/m², the user's choice of
2026-12-29). Neish et al. 2015 write that a "few-micron-thick layer" of
Titan's aerosols "could obscure" what it covers. On Titan the haze takes 3.2 ×
10⁻¹⁴ g cm⁻² s⁻¹ in the photochemical model of Wilson & Atreya 2003, who quote
0.5 to 2 × 10⁻¹⁴ from microphysical ones (McKay et al. 2001, not read). The
light destroys 1.5 × 10¹⁰ molecules of methane per cm² and second (Yung et al.
1984), 4.0 × 10⁻¹³ g: 1.2 to 8 % of that mass ends as haze. A layer of 3 µm at 1000 kg/m³ then
takes 0.04 to 0.24 kg/m² of methane.

Measured on 96 systems (free seeds 1 to 64, `mercury-like` 1 to 32), system
engine 124 against 125: 59 of 402 moons move by more than 1 K, and no planet.

| Seas of the 402 moons | Before | After |
| --- | --- | --- |
| Nitrogen | 13 | 3 |
| Hydrocarbons | 7 | 12 |
| Water | 11 | 11 |

The 13 nitrogen seas were on moons at 71 to 98 K that had lost their methane
under a clean, bright ice; darker, they warm by 12 to 23 K and their nitrogen
goes back to the air. The other way, 8 moons frozen at 51 to 63 K warm to 64
to 66 K, where 3 have nitrogen seas and 5 hydrocarbon ones. Of the asked
moons, Titan (32 seeds) keeps its seas and moves by 0.01 K at most, and Europa
and Triton do not move. The eight Callistos of seeds 1 to 8 go from 97 to 101
K, to 114 to 118 K. Seven of them go from an albedo of 0.61 to 0.63, to 0.22
to 0.28, near the 0.2 of the real one; the eighth, whose thicker air (1.37
bar) scatters more light, from 0.71 to 0.49. Seven Ganymedes of eight warm by 14 to 17
K. The shells of both thin ([Planet interiors](planet-interiors.md)).

Since system engine 128 (#658) these moons lose most of their air, and the rule
no longer holds for seven of the eight Callistos and two of the eight
Ganymedes: they went back to 96 to 99 K under an ice of 0.60, until system
engine 130 darkened it by its age (#560, below). The eighth
Callisto keeps 0.030 bar, at 111 K and an albedo of 0.23. The six other
Ganymedes stay dark, at 110 to 118 K. Since system engine 132 (#559) the plasma
takes the air of all of them, and the rule holds for none.

Limitations:

- Nothing buries the fallout: no snow, no fresh frost of water, no ice brought
  up by geysers or a renewed crust: under an air, the ice has no age (#560 gives
  one to airless ice only).
- The cover is whole or absent, with no share between, and the fallout never
  wears away or burns. The surface darkens as if it were laid today, whatever
  the age at which the methane went.
- The 8 frozen moons that warm could stay in either state: their nitrogen
  frost, once laid, hides the dark ice, and the climate finds the warm state.
- The real Callisto is dark with almost no air, so this rule is not what
  darkens it: the age of its surface is (#560, below).

#1584 holds the related limits.

**Calibration of `FROST_ALBEDO`** (0.75, kept, flagged by study 24).
Fitted on Pluto, 0.72 ± 0.07, with Triton's gap stated in the doc
comment (below); Triton is not part of the fit. Legacy remembered Triton's
Bond albedo as about 0.75; Hillier et al. 1990 (*Science* 250, 419,
doi:10.1126/science.250.4979.419; abstract read) give 0.82 ± 0.05 in
the violet to green bands, and with it an emissivity of 0.59 ± 0.16 at
37.5 K. Pluto's is 0.72 ± 0.07, "preliminary", in LORRI's band (Buratti
et al. 2017, *Icarus* 287, 207, doi:10.1016/j.icarus.2016.11.012; read
in arXiv:1604.06129). 0.75 lies inside Pluto's range and 1.4 σ under
Triton's; Triton's temperature rests on the pair it forms with
`N2_ICE_EMISSIVITY`, 0.80 since 2d-3a (see "Calibration of
`FROST_ALBEDO` and the N₂ ice emissivity"). Searched and not found: a bolometric
Bond albedo of either body. Study 25 keeps 0.75 with a new target,
Triton's 38 ± 1 K under an N₂ emissivity of 0.80 (issue #673; see "The
climate solver of the rewrite" below).

**Calibration of `FROST_LAYER`** (0.02 bar, kept from legacy, not
studied in 2d-2). The frost that covers a whole disc, as a column of
gas: 0.02 bar is 2 000 Pa, 204 kg/m² under Earth's gravity (about 0.2 m
of ice, derived), 0.7 m of CO₂ frost under Io's gravity and 2.5 m of N₂
frost under Triton's (legacy's figures, checked by the same arithmetic).
Legacy set it on the CO₂ frost its Io then froze out of its air, 0.013
bar covering two thirds of the disc, a Bond albedo of 0.56 (a calibration
"on the moons, no source"); that air is gone and Io's frost is now the
SO₂ of its volcanoes, whose amount is calibrated against this layer (see
the SO₂ frost above). Triton's 0.36 bar of N₂ frost covers all of the
disc with any value under that, and the 2e-4 bar of CO₂ frost Europa had
(it now stores its CO₂) was left to its water ice, so neither constrains
it. Not studied: study 24
did not search for a measure of a frost's coverage as a function of its
amount, and the legacy calibration is kept (open gap, listed in the
study).

**Calibration of `SHIELD_PRESSURE`** (1e-4 bar, kept). Searched and not
found: a surface pressure or column above which an air shields a
regolith from the solar wind and micrometeoroids; the space-weathering
studies a search returned (lunar sputtering, nanophase iron) treat
airless bodies only. Any value between the exospheres
(under 1e-12 bar) and Mars's 6 mbar gives the Moon, Mercury and Mars
their albedos.

**Issue #656: Titan's ground** (study 24, part 10). No broadband
ground albedo of Titan was found. The Huygens DISR measured the
landing site's reflectance spectrum: Tomasko et al. 2005 (not reached)
as smoothed by Bailey, Ahlsved & Meadows 2011 (arXiv:1102.2554, read),
"decreasing from about 0.2 at 0.8 µm to 0.08 at 1.7 µm"; Schröder &
Keller 2008 (*Planet. Space Sci.* 56, 753, doi:10.1016/j.pss.2007.10.011;
read in arXiv:1702.00653) find it "significantly higher" under the lamp,
which they put down to the opposition surge at under a degree of
phase. Disc-wide fits through the methane windows give 0.108 ± 0.009 at
1.6 µm and 0.096 in the 2 µm window (Bailey et al., Table 4 and § 7).
These are spectral and local; a broadband value would need the
spectrum of the light that reaches Titan's ground, which the model does
not compute. The model's Titan is an ocean under ice, whose ground takes
the calibrated 0.2 of `FALLOUT_ALBEDO` since #1550 (0.6 before). The haze
refit of #656 is closed by issue #750: the haze is no longer a slab with a fitted reflectance
and absorption but Titan's haze laid by height with DISR's measured
optics ([radiative-transfer.md](radiative-transfer.md#the-haze-by-height)),
which gives Titan a Bond albedo of 0.251 over a ground of 0.122, against Li et al.'s
0.265 ± 0.03 with no constant fitted on it.

**The air's absorption of starlight** is described in
[radiative-transfer.md](radiative-transfer.md#the-shortwave-half-the-bond-albedo)
and ported in `science::radiation::{albedo, shortwave}`.

In legacy the outer edge moved from 1.47 to 1.535 AU round the Sun; the K
and M edges' fluxes from +43 % and +47 % to +25 % and +20 % of
Kopparapu's 2013 fit. The rewrite's own measure against the 2014 fit is
in "The outer edge" below; issue #595 holds the rest of the gap (see
**Carbonate thermostat** above).

**Icy albedo from surface age** (#560; `science::surface::icy_albedo`,
recorded as `planet.terrain.ice-albedo`). Without an air, nothing buries or
erodes the ice of an ice crust: impacts garden it and leave its rock as a dark
cover. Its albedo then follows the age of its surface and the body's rock,
instead of `ICE_ALBEDO`. The rule is ported from legacy, without its plume
fallout, and holds under two conditions known before the climate:

- the body has the bulk of an ice crust: 5 % of water or more and a layer of
  3 km or more ([the surface classes](#the-chain-and-the-surface-classes));
- the air the chain made weighs less than `ERODING_PRESSURE` (0.01 bar). Over
  it, the old fallout's rule above holds, unchanged.

The ages are those of the [terrain](impact-craters.md), computed before the
climate with the same draw: an ice lid, and on a moon of a Laplace chain the
unit its tidal episode renewed. The units mix by their areas. For each unit of
age $t$ on a body whose rock is a share $r$ of its mass:

- **Fresh ice** is an intimate mix of clean ice, $A_c$ = 0.85, and rock dust at
  the regolith's $A_r$ = 0.11 (`REGOLITH_ALBEDO`). The dust is a share
  $d = 0.006\,r/(1-r)$ of the grains, at most 1. The single-scattering
  albedos of the grains mix, and the mix reflects as a half-space of isotropic
  scatterers (Hapke 1981, from memory), taken as its Bond albedo:

$$w(A) = 1 - \left(\frac{1-A}{1+A}\right)^2,\qquad
w = (1-d)\,w(A_c) + d\,w(A_r),\qquad
A_f = \frac{1-\sqrt{1-w}}{1+\sqrt{1-w}}$$

- **A dark cover** lies on patches of it, a share $L$ of the unit, with $N(t)$
  the craters of 1 km or more per km² on a lunar surface that old:

$$L = \min\left(1, \frac{r}{0.5}\right)\left(1 - e^{-N(t)/0.0025}\right),\qquad
A = (1-L)\,A_f + L\,A_r$$

**In words.** Young ice is bright, a little less when the body holds much rock.
Old ice is dark, as dark as the Moon on a body half made of rock. A body of
nearly pure ice stays bright.

**Calibrations.** No published law gives the albedo of an ice from its age.
Four constants are set on four bodies, so agreeing with them proves nothing:

| Constant | Value | Set on |
| --- | --- | --- |
| Clean ice, `CLEAN_ICE_ALBEDO` | 0.85, legacy's | brighter than Enceladus, 0.76 ± 0.03 (Li et al. 2023) or 0.81 ± 0.04 (Howett et al. 2010) |
| Dust, `DUST_PER_ROCK_TO_ICE` | 0.006, legacy's | Europa, 0.64 ± 0.06 (Lange et al. 2026) |
| Rock share for a whole dark cover, `LAG_ROCK_SHARE` | 0.5, legacy's | a Callisto of 45 to 55 % of water; the asked one has 29.6 % since #1407, and is covered whole all the same |
| Crater scale, `LAG_CRATERS_PER_KM2` | 0.0025 per km² (the user's choice of 2026-12-31; 0.004 in legacy) | Ganymede, 0.35 (Squyres & Veverka 1982) |

The cover reaches the whole of an old surface, where legacy stopped at 0.88
(the user's choice of 2026-12-31): legacy aimed Callisto at 0.2, and the
published Bond albedo is 0.11 (Squyres & Veverka 1982, abstract).

**Measured** with system engine 128 against 130, on free seeds 1 to 32 and
seven asked moons over seeds 1 to 8 (88 systems, 380 distinct moons):

| Asked moon | Moved | Bond albedo | Temperature, K | Observed albedo |
| --- | --- | --- | --- | --- |
| Callisto | 7 of 8 | 0.60 to 0.11–0.16 | 96–99 to 118–121 | 0.11 |
| Ganymede | 2 of 8 | 0.60 to 0.35–0.40 | 98 to 108–111 | 0.35 |
| Europa | 8 of 8 | 0.60 to 0.59–0.66 | 95–99 to 93–100 | 0.64 ± 0.06 |
| Enceladus | 8 of 8 | 0.60 to 0.78–0.79 | 71–74 to 61–64 | 0.76 ± 0.03 |

One Callisto and six Ganymedes keep more than 0.01 bar and do not move, nor do
Io, Titan and Triton. In all, 154 moons move by more than 1 K: 127 warmer, by 22 K
at most, and 27 colder, by 13 K at most. No sea, class or terrain age changes.
One planet moves, an ice world 6.5 billion years old, from 143 to 174 K.

Where it departs:

- The dark cover follows the lunar chronology, whose flux falls steeply until
  3.5 Ga. Comets crater the outer satellites, and their flux falls more slowly
  (Zahnle et al. 2003, doi:10.1016/S0019-1035(03)00048-4): the model darkens an
  outer moon's surfaces of 1 to 3 Gyr too little.
- Where the dark cover comes from is debated (arXiv:2506.00151), and the law has
  no temperature term: Spencer's (1987) thermal segregation needs a warm day side.
- By hand, with approximate ages and rock shares, the moons of Uranus come out
  wrong: Miranda far too bright, Titania and Oberon slightly too dark, against
  the 0.20, 0.17 and 0.14 of Karkoschka 2001 (Table VII, visible light).
- No plume's fallout brightens the ice. Enceladus is bright by its young age
  alone, and the moons its ring coats are not brightened.
- The albedo jumps where the air crosses 0.01 bar: the ice under a thicker air
  is 0.60, or 0.20 under an old fallout.
- The conditions are read before the climate, on the chain's dry air. A body
  whose air freezes out in its climate keeps the ice of a body with an air, and
  one that thaws, or whose life thickens its air, keeps an old ice's albedo on
  the ice it has left, though that ice is young. None of the 380 moons and 57
  planets measured thaws under such a thin air.
- The world's map shows this ice as plain ice
  ([Surface layers](surface-layers.md)).

**Emissivity** (`climate::emissivity`, `N2_ICE_EMISSIVITY`, issue #529).
The surface radiates as a black body except under nitrogen frost, which
radiates with an emissivity of `N2_ICE_EMISSIVITY` (0.80, `frost_emissivity`) over the share of the disc its own
amount covers (`frost / 0.02 bar` of N₂ alone: the most volatile frost
condenses last and lies over the others, as Triton's N₂ lies over its
CO₂). A grey surface sends out `ε σ T⁴`: `surface_temperature_k` and the
wet balance take the column's outgoing radiation times `ε`, as through a
transparent air. That held over a nitrogen frost (its vapour is at most
0.125 bar) while the air absorbed nothing there; since the N₂ pairs of
study 36 it absorbs (6 % to 16 % of `σ T⁴` near the triple point, study
38), and `ε × OLR` scales the air's own emission by `ε` too and leaves
out the frost's reflection of the air's downward emission, `(1 − ε)` of
it: about 1 to 3 % of the outgoing radiation over the frost (a review's
estimate, derived, not verified; issue #745). The emissivity is solved in the same fixed point as the
albedo, damped the same way, and stored with the climate so that it
reproduces (worlds stored before it read 1). The legacy's 0.89 was a calibration on
Triton (above); Stansberry, Pisano & Yelle 1996 (*Planet. Space Sci.*
44, 945, doi:10.1016/0032-0633(96)00001-3, abstract checked) compute
0.85 for β-N₂ of 1 cm grains and 0.40 for 1 mm grains (α-N₂ 0.30 and
0.11), and Bertrand et al. 2022 (*Icarus* 373, 114764) model Triton
with 0.8: the calibration sits just above the coarse-grained end, a
lower value warmed legacy's model of Triton, under its frost albedo of
0.75, past 38 K (the rewrite's pair, 0.75 and 0.80, gives 37.97 K without
internal heat, see below). One value serves α- and β-N₂. The rewrite takes 0.80 and
refits the pair on Triton's temperature (study 25; see "The climate
solver of the rewrite" below).

**Phase changes and convergence** (`Climate::converged`,
`climate::PHASE_BAND_K`, issue #562). Two phase changes were steps
inside the fixed points: nitrogen frost (emissivity 0.80; 0.89 in
legacy) becomes a
black-body liquid at its triple point, 63.14 K, and methane's air halves
when its ice melts into a sea (`surface::sea_freezes`). A surface just under
such a point warmed over it and one just over it cooled under it, so the
fixed point had no solution there and cycled until its step limit,
silently. Both now pass from one phase to the other over the last 1 K
under the point (`frozen_share`): the frost's cover retreats and
methane's activity falls from 1 to 0.5 across that band. The band is a
numerical smoothing, not physics; 1 K is the narrowest over which the
damped fixed point settles at the triple point (over a band `w` the
emissivity's loop gain is about `1.8 K / w`). That holds only while the
emissivity's rise outweighs the albedo's fall across the band, over a
ground brighter than about 0.69 for N₂ frost (study 38): over a darker
ground, as the Titan-like body of the nitrogen sweep (water ice, 0.6),
the albedo wins (about `3.3 K / w` of radiative temperature, derived)
and the band holds an unstable balance between the frost and the
liquid, not a solution at the triple point. The condensation's fixed
point solves its temperature in the bracket its last two steps make
when they overshoot, and the albedo's fixed point halves its damping
when a step turns back. Each of its steps goes as far as the secant
through its last two steps puts the fixed point, between half the way
and all the way to the albedo derived (issue #593: about half the steps
of a fixed damping of 0.5, and never further than the undamped step). A climate whose fixed points still do not
settle is stored with `converged: false` and the card says so under its
temperature (worlds stored before read `true`). `cargo run --release
-p mapgen --example climate_sweep phase` sweeps a Titan-like and a
Triton-like body across both points and prints each flux, temperature,
step count and whether it settled. The methane-like sweep still shows
two steps between settled climates, from about 62 to 74 K and over about
1.2 K just above the sea's freezing point: methane darkening the body
(its near-infrared absorption) makes it bistable there, whatever the
phase change.

On the rewrite's column, a Titan under 0.1 bar of nitrogen crosses its
methane sea's freezing point without a step while its ice is clean
(0.6). Under its haze's fallout (0.2, #1550) it takes one, as its
methane frost (0.75) melts off a much darker ground: 74.59 to 75.17 K,
with the Bond albedo falling from 0.392 to 0.346, at 0.804 of Titan's
light. A grid with steps of 0.004 % of that light still shows it, so it
is not the sweep's resolution; every climate on both sides settles.
Under an old fallout (#1565) the ice stays at 0.2 as the haze thins, and the
step becomes a bistability: followed up the light, the frost holds to 0.817 of
Titan's (74.7 K, Bond albedo 0.39); followed down, the sea holds to 0.751
(75.7 K, 0.22). Every climate of both branches settles.

The rewrite's climate does not smooth that step away: across nitrogen's
triple point its sweep jumps from the frost to the liquid. It is a
bistability, as the runaway edge's step is (#523): the nitrogen frost
(Bond albedo 0.752, emissivity 0.80) and the liquid over the darker
ground under it (0.616, 1.00) are both stable over a range of light, and
the warm start picks the branch. Study 38 ([Can a nitrogen world be
frozen or melted under the same light?](nitrogen-phases.md)) checked it
against the literature and the model's own balance: a bright N₂ frost
and a liquid that shows the darker ground under it are both stable
under the same light (Charnay et al. 2014,
doi:10.1016/j.icarus.2014.07.009), over 0.005918 to 0.007041 Earth
fluxes for this body with the N₂ pairs of #703 (0.006818 to 0.008028
while its air was transparent). The sweep's 0.24 % jump before the
pairs (59.77 K at flux 0.006861 to 63.15 K at 0.006878) was where the
warm start landed, not the width of the bistability, 18 % of flux. The
melting band between the two branches, where `PHASE_BAND` ramps the
frost's cover, is the unstable middle branch of an S curve, not a third
state. Legacy's 1 K band has no source (study
25).

Before #703's first pull request the solver could stop on that
unstable branch: the
bracket's Illinois steps (#729) find a zero of the push, and its stop
test did not ask whether the zero attracts; it also settled one
residual, `(1 − A) / ε`, with two numbers, so the albedo and emissivity
it stored were not the derived ones (0.6552 and 0.9582 against 0.6690
and 0.9197 at 62.739 K, study 38). On #703's branch the warm-start
sweep then jumped twice, 59.31 to 62.78 K and 62.78 to 64.50 K (flux
0.006236 to 0.006252 to 0.006269). Since that pull request `settle`
keeps only a
root that attracts (the push taken again at a radiative equilibrium
`ALBEDO_TOLERANCE_K` colder must fall from there to the root, the
condition the bracket asks of its ends; a root the plain step reached
with its push falling needs no probe), leaves an unstable
one from its colder side (the side #729 stores a jump on), and settles
only once the albedo's and the emissivity's own residuals are within
the tolerance too. The sweep jumps once, 59.361 K (frost) at 0.006252
to 64.503 K (liquid) at 0.006269; Earth, Mars, Titan and the
Triton-like body settle where they did, to the printed digit. The
tier-3 test `the_fixed_point_converges_until_the_nitrogen_frost_melts`
checks that the absorbed light rises across the jump as the column's
own `ε OLR` does (×1.5520 against ×1.5518): `ε T⁴` (×1.7424) was the
premise of a transparent air, which the pairs end (the column sends out
6 % to 16 % less than `σ T⁴`, 0.9432 and 0.8417 of it, study 38). The tier-3 test
`a_nitrogen_world_keeps_its_frost_and_its_liquid_over_a_range_of_light`
follows both branches: the frost holds up to 0.0070506 Earth fluxes and
the liquid down to 0.0059258, within three steps of the folds study 38
measured, every climate converged, on its derived pair, and attracting.
Since issue #741 the column follows N₂'s saturation curve wherever its
air saturates in N₂, from the ground up over N₂ frost or liquid, instead
of a dry adiabat (study 38; it reaches Titan's upper troposphere too,
study 39): over the ground it sends out
2 % to 7 % less than `σ T⁴` (0.9817 and 0.9278 of it at 59.25 and
64.4 K), the sweep jumps once from 59.470 K at 0.006565 to 63.526 K at
0.006581 (absorbed and `ε OLR` both ×1.5614), and the branches hold up
to 0.0076953 and down to 0.0064470 Earth fluxes, about 0.1 % from the
0.007688 and 0.006449 study 38 estimated
([Nitrogen phases](nitrogen-phases.md)).

**Branches and snowballs** (`climate::climate`, `snowball_chance`). A body
that keeps water has two climates when the ice-albedo feedback makes it
bistable: the temperate one, started from a warm planet with no ice, and
the frozen one, started from a body covered in ice with the CO₂ the
temperate one held when it froze. Weathering stops under the ice, so
volcanic CO₂ builds up in the frozen air until it thaws the planet (the
snowball Earth of Hoffman et al. 2017, doi:10.1126/sciadv.1600983); the
frozen branch's CO₂ is what its thermostat reaches: the most that leaves
it frozen, just short of the CO₂ that thaws it (`still_frozen_bar`), or
its maximum greenhouse where none thaws it, less what its cold surface
frosts out (issue #522). An icy start that cycles (no fixed point, see
"A climate with no fixed point" below) holds no frozen balance: it
counts as thawed, and the thaw search stops at the first one (see "A
thaw search that meets a cycle" below).
Where both exist the planet is a snowball (`Climate::snowball`) when its
formation draw `PlanetInputs::snowball_draw`, uniform in `[0, 1]`, is under
`d / (d + W v / v⊕)`, with `W` = `SNOWBALL_WARM_BAR` (7.76 bar by
weight in the rewrite, 0.8 bar in legacy): the share of its history it spends frozen,
with `d` the CO₂ that thaws it and `v / v⊕` its volcanism against Earth's
(legacy's 0.8 bar gave Earth, which it remembered frozen about a tenth
of its history, a chance of 0.1: on the spectral column Earth at 1 AU
needed 0.091 bar more CO₂ to thaw, a chance of 0.102; 0.031 bar on the
grey column. Study 25 found the dated snowballs are 1.4 % of Earth's
history, not a tenth; the rewrite refits `W` to 7.76 bar and Earth's
chance is about 0.014, see "Calibration of `SNOWBALL_WARM_BAR`" below). Where no
CO₂ up to its maximum greenhouse thaws it (the chance is then 1, from
about 1.4 AU for an Earth-like planet round the Sun: an icy body's cold column condenses and scatters its CO₂ before it
warms the ice to a thaw), the frozen state is for good: the planet is
frozen but not a snowball (`ClimateState::Frozen` in the rewrite; the
`frozen` note in legacy). So snowballs are rare near S = 1, likelier towards the
outer edge of the habitable zone and on planets that outgas little, and
`--snowball yes|no` pins the state. A snowball is drawn with the `frozen`
look and keeps its relief and coastlines; no sulphuric cloud forms in its
cold air. On the sweep of an Earth-like planet round the Sun (`climate_sweep
sweep`) the warm branch runs from the runaway at about 0.95 AU to the
outer edge at 1.535 AU in legacy (288 K, the thermostat's, with 0.47 bar
of CO₂ at 1.2 AU, 2.8 bar at 1.4 AU and 5.7 bar at 1.5 AU; the rewrite's
edge is at 1.513 AU), beyond which the frozen
branch is the only one (165 K at 1.6 AU, its CO₂ frosted out down to
0.06 bar; 152 K at 1.8 AU).

**Sulphur and SO₂.** Outgassed sulphur stays in the air as SO₂ only in
share `SULPHUR_IN_AIR` (5e-5); over liquid water or with free oxygen above
0.01 bar it is washed out to sulphate in about a day and a half
(`WET_SO2_SHARE`, 2.2e-9 of the dry lifetime), and in a dry, oxygen-free air
its lifetime grows with the column (`DRY_COLUMN`, 10 bar). That gives
Earth under 1e-6 bar of SO₂ (2e-11), Venus 0.0151 bar by weight, a
partial pressure of 0.0103 bar, 115 ppm of its air by volume (inside the
130 ± 50 ppmv below the clouds; the test reads the partial pressure, and
the wash-out reads the O₂'s, since #749) and Mars under its 0.3 ppb
limit (Krasnopolsky 2012, doi:10.1016/j.icarus.2011.10.019: the upper limit
itself was not reached). The constants are calibrations on
Venus and Mars together. The wet lifetime of 1 to 2 days (1 to 3 days in a
review of Kīlauea's sulphur chemistry, as quoted; Seinfeld & Pandis not
reached) sets the numerator; the dry lifetime of Venus's SO₂ is 1.9 Myr in
Fegley & Prinn 1989 (their abstract: the reaction with calcite removes all of
it "in 1.9 Myr unless volcanism replenishes" it), not the 1 Myr the legacy
remembered, and ten times that in Bullock & Grinspoon 2001
(doi:10.1006/icar.2000.6570, as quoted). `WET_SO2_SHARE` is 2.2e-9, 1.5 days over the 1.9 Myr read in Fegley & Prinn
(a calibration; with Bullock & Grinspoon's ten times longer lifetime it would
be 2e-10, a factor-10 disagreement of the sources that no target
discriminates); `OXIDISING_O2` (0.01 bar, a twentieth of Earth's O₂)
is a calibration with no source found ([study
21](https://github.com/cyboooooorg/map-generator/wiki/21-escape-outgassing-audit)).
The rewrite ports the wash-out to `science::outgassing::so2_kept`, the share
kept (`OXIDISING_O2`, `DRY_COLUMN`).

**Surface liquid**, from the phase diagrams at the surface temperature
and pressure, in this order:

- `lava` from 1673 K in the rewrite (`LAVA_TEMPERATURE`, `Source:`; 1400 K in
  legacy; study 24, part 9), on a body that has kept no water. Kite,
  Fegley, Schaefer & Gaidos 2016 (*ApJ* 828, 80,
  doi:10.3847/0004-637X/828/2/80; full text read in arXiv:1606.06740)
  count the planets with "substellar temperatures hot enough to melt
  peridotite rock" as those with `T_ss` > 1673 K (their footnote 1),
  and take 1673 K for the edge of a magma pool, where the melt locks up:
  "Katz et al. (2003) recommends a parameterization that yields 1673 K
  for T_lo" on KLB-1 peridotite (their appendix). Legacy's 1400 K, "the
  basalt solidus", is not in the paper: it is the low end of the range
  of their vapour-pressure fit ("1400K < T < 2800K", their eq. 12).
  Kite et al. set 1673 K on the substellar temperature; the model
  compares it with the mean surface temperature, as legacy did, which is
  colder than the substellar one and so counts fewer lava worlds (issue
  #675). A body
  with water on top is never a lava world: Hamano, Abe & Genda 2013
  (*Nature* 497, 607, doi:10.1038/nature12163; abstract read, PubMed)
  find that a planet inside a critical distance keeps "a magma ocean …
  for longer, even with a larger initial amount of water", under its
  steam, until escape dries it; the model shows that planet's steam, not
  its magma;
- `water` between the melting temperature of the stable ice
  (`water::melting_temperature`) and water's boiling point at the
  surface pressure (`water::boiling_temperature`, IAPWS, 373.1 K at
  1 atm, the boiling point meeting the critical point), above the
  triple-point pressure, with water kept out of a runaway; legacy's
  273.15 K (`ICE_MELTS_K`, uncited) and its Clausius–Clapeyron boiling
  point are not ported, and a pressure under the triple point has no
  boiling point, so no liquid water. The melting curve is that of the
  ice in equilibrium with the liquid (issue #671, study 25): IAPWS
  R14-08(2011) Table 1 gives Ih to 208.566 MPa, III to 350.1 MPa, V to
  632.4 MPa, VI to 2216 MPa. Ice III is
  `π = 1 − 0.299948 (1 − θ⁶⁰)` (eq. 2, `T*` 251.165 K, `p*` 208.566 MPa,
  to 256.164 K) and ice V `π = 1 − 1.18721 (1 − θ⁸)` (eq. 3, `T*`
  256.164 K, `p*` 350.1 MPa, to 273.31 K), 3 % in pressure, checked
  against its Table 3 (268.685 MPa at 254 K, 479.640 MPa at 265 K);
  eqs. 2 to 4 invert in closed form, `θ = (1 − (1 − π)/a)^(1/b)`.
  Limit: ice VII (eq. 5) is not ported, a choice: above 2216 MPa the
  melting temperature is held at 355 K, the ice VI - ice VII - liquid
  point;
- `hydrocarbons` between the freezing point of the sea
  (`surface::sea_freezes`) and ethane's
  boiling point at the surface pressure (`volatiles::ethane_boiling_temperature`,
  Clausius–Clapeyron from 184.6 K
  at 1 atm, NIST's average of 23 values, ± 0.6 K; with 14.7 kJ/mol, the
  14.703 kJ/mol of Witt & Kemp 1937 at 184.1 K; capped at its critical
  point, 305.3 ± 0.3 K, NIST's average of 41 values: all read on the
  NIST Chemistry WebBook's ethane phase-change page, study 24, part 9),
  with ethane's triple point at 90.4 K (Lemmon et al. 2013, as
  Richardson, Hartwig & Leachman 2019 quote it, checked in legacy; the
  NIST WebBook's fusion entry gives 90.341 K, Atake & Chihara 1976), the
  enthalpy of melting of the ethane solid a cold liquid freezes into,
  2.79 kJ/mol at 89.5 K (Domalski & Hearing 1996, through NIST; the
  fusion alone is 0.583 kJ/mol, Atake & Chihara 1976) and methane's
  enthalpy of fusion, 0.9392 kJ/mol (Vogt & Pitzer 1976, as NIST gives
  it): none of these papers was re-read here, the values are those of
  legacy and of the NIST pages study 24 read,
  where there is enough methane to condense:
  the air's methane reaches the vapour of a Titan sea at the surface
  temperature, half of pure methane's saturation pressure
  (`surface::methane_sea_vapour`), so that a trace of methane makes no lake
  and none forms past methane's critical point (190.56 K). The sea
  freezes at methane's freezing point lowered by the nitrogen of the air
  dissolved in it and the ethane methane's photolysis makes
  (`surface::methane_freezes`: about 76 K with no N₂, about 69 K under Titan's
  1.45 bar, see [atmospheres.md](atmospheres.md)); where
  nitrogen itself condenses (`condense`), the air holds pure nitrogen's
  saturation and the sea it condenses into is nitrogen-rich, liquid down
  to nitrogen's triple point, 63.14 K, where its methane freezes with it
  (issue #524). That is a simple rule: an ideal solution would stay
  liquid colder (the Schröder–van Laar equations meet at about 48 K and
  two-thirds nitrogen, with nitrogen's enthalpy of fusion, 0.72 kJ/mol,
  from memory), but N₂ and CH₄ freeze into solid solutions an ideal
  liquidus does not describe (not checked), so the rule errs towards
  freezing;
- `nitrogen` where nitrogen condenses above its triple point (63.14 K)
  with no methane liquid: under its boiling point at its partial
  pressure and its critical point, 126.19 K (`condense`); under its
  triple point it is a frost (`surface::frost`). The map lays
  its sea from the inventory (#773);
- `none` otherwise.

**Known departure: ammonia water is frozen at pure water's melting point**
(#1384, measured on system engine 104, kept). The `water` window above,
`branches::frozen_over` and the ice line (`ICE_LINE_TEMPERATURE`,
−5 °C) all leave out the ammonia, while the ice shell reads the ammonia
of its ocean, which stays liquid down to 176.2 K at 32.6 % (*Ammonia*,
in [planet interiors](planet-interiors.md#the-ice-shell-and-the-ocean-beneath)).
A body whose surface is warmer than the melting point of its ammonia
water is therefore frozen to the climate, with the albedo of ice, and
has no ice shell. A census of 379 drawn and asked bodies with a frozen
surface over a water layer found 2, neither an asked moon: 0.19 M⊕ at
231 K, whose ammonia water (28 %) melts at 202 K, and 0.16 M⊕ at 265 K
(12 %, 255 K). It is kept for two reasons:

- the 2 bodies depend on the shell's rule that ice excludes all the
  ammonia, high-pressure ice included, which makes their oceans 11 to 16
  times richer than their water layers. Spread through the whole layer,
  the ammonia would melt none of the 379. Searched and not found: a
  measured partitioning of ammonia between ice VI and the liquid;
- an open ocean would feed the air with ammonia, which photolysis turns
  into N₂: whether it stays rich in ammonia over billions of years is
  not computed.

The laws live in `science::surface::liquids` (`liquid`, `frost`,
`melting`, `frozen_share`). The liquidus of methane and nitrogen
(`hydrocarbon_freezes`) is solved in closed form, which is legacy's own
method, not a departure (the plan asked for a bisection): `ln x +
W(1 − x)²/T = −L (1/T − 1/T_m)` is linear in `1/T`. Three departures
from legacy: L/R is taken from the exact gas constant
(`MOLAR_GAS_CONSTANT`, under 0.01 % from legacy's 8.314); the
condensate (the part of N₂ and CH₄ the air cannot hold) is an argument
of `liquid` and `frost`, since `condense` is 2d-3's, so Titan's seas
need the condensate to be given; and the methane triple point is
`volatiles`' 90.6941 K, not legacy's 90.67 K. Richardson et al. 2019's
two freezing points (71.5 K and 74.0 K) hold to 2 K (71.51 K and 74.51
K).

**The nitrogen vapour curves** (`volatiles::nitrogen_frost_pressure`,
`nitrogen_saturation_pressure`; study 24, plan 2d-3a). The frost is the
N₂-1 / N₂-2 polynomial fit of Fray & Schmitt 2009 as Lisse et al. 2021
give it in their Table 2, pinned to the triple point (63.14 K, 12 530
Pa) and switching phase at 35.61 K (Scott 1976, via Tegler et al.
2019), with a 10 K floor (`Definition:`); it gives Triton's 37.2 K a
pressure of 1.40e-5 bar against the 1.4e-5 bar observed. The liquid,
from 63.14 K to the critical point (126.192 K, 3.3958 MPa), is the
ancillary vapour-pressure equation of the nitrogen reference equation
of state (Span et al. 2000, eq. 4, from Nowak et al. 1997b,
`ln(p/p_c) = (T_c/T)(N₁θ + N₂θ^1.5 + N₃θ^2.5 + N₄θ^5)`, `θ = 1 − T/T_c`),
read in the paper. The paper says it represents the measured vapour
pressures "well within their uncertainties" (typically under 0.015 %,
0.075 % at the triple point); against the paper's saturation table it
is within 0.021 % from 63.151 to 120 K (the largest, +0.0201 %, is at 70 K), normal boiling point (77.355 K,
101 325 Pa) included. It replaces the Antoine fit of Edejer & Thodos
1967, 12.5 % under the triple-point pressure, which would have made
`condense` step there; at methane's triple point, the one value
`methane_freezes` reads, the change is +0.09 % (3.8235 bar against
3.8200).

The two branches meet with a step: at 63.14 K the liquid curve gives
12 496 Pa, 0.27 % under the frost's 12 530 Pa (derived). The cause is
the triple point. The frost is pinned at Angus et al. 1979's (63.14 K,
12 530 Pa); Span et al. adopt Nowak et al. 1997b's ITS-90 measurement,
63.151 ± 0.003 K and 12.523 ± 0.010 kPa, and their curve passes there.
The pressures differ by 0.056 %, but the temperatures by 0.011 K, over
which the liquid curve falls 0.20 %; the curve also misses its own
triple pressure by 0.010 %. The switch stays at Angus's temperature,
where the frost fit is pinned, by decision (2026-11-24); the step is a
known departure, and `nitrogen_saturation_joins_its_frost` holds it
under the disagreement of the two sourced triple points (in pressure
and along the curve between the two temperatures, 0.268 %). Just under 63.14 K (about the last hundredth of a kelvin,
derived from the frost's slope) the frost is above the liquid's value
at 63.14 K, so the curve is not monotonic there; read on a 0.1 K grid
it rises. The SO₂ frost
(`sulphur_dioxide_frost_pressure`, Wagman 1979 via Giles 2024, anchored
at Giauque & Stephenson 1938's 197.64 K and 1 670 Pa) is 10 % under
Wagman's value at 115 K.

**Volcanism for the snowball chance** (`planet::volcanism`, option B of
2026-11-24). The intensity the chance reads is
`volcanic_intensity(heat_flux)` of `science::relief::volcanoes`, times
`LID_SHARE / MOBILE_SHARE` (`science::outgassing`, 0.2 / 0.95) under a
stagnant lid, 1 otherwise. It adds no number, and legacy's
`interim::volcanism` is not ported. The bare chain records it as
`SURFACE_VOLCANISM` right after the regime: Earth 0.506, Mars 0.079.
2d-3 divides it by `EARTH_VOLCANIC_INTENSITY` and refits
`SNOWBALL_WARM_BAR`, the 0.8 bar above. A heat pipe has no special case
(legacy set it to 1): the regime classes one from 1 W/m²
(`tectonics::HEAT_PIPE_ONSET_FLUX`, the regime's onset) and the law
reaches 1 at 2.5 W/m² (`volcanoes::FULL_VOLCANISM_FLUX`, Io's flux,
where volcanism is total), so a heat pipe between the two reads 0.83 to
1 (0.90 at 1.5 W/m²). The two fluxes mean different things and were
renamed in 2d-3a, the law unchanged (issue #670; they were both named
`HEAT_PIPE_FLUX`).

**Where the code lives.** `science::surface` holds, in its `cover` module, the cover and
the ground albedo: `cover` (takes the ice its climate lays,
`surface::Ice`), `ground_albedo`, `ice_line_share`, `locked_sunlit_ice`,
`ocean_fraction`, `frost_cover`,
`surface_vapour` and the public `RELATIVE_HUMIDITY`, which replaces the
test-only `MANABE_HUMIDITY` of `radiation`. `science::surface::condense`
holds the condensation of nitrogen and methane at the surface temperature.
`science::balance` holds the radiative balance of one column, its root
finders, the moist plateau and the runaway albedo. The solver itself is
`system::climate`, with its settings (`TOLERANCE`, `ITERATIONS`,
`SOLVER`; `THERMOSTAT_K` in `carbon`), the warm bar and the snowball
chance (`snowball`), run by the chain step `planet::settled`.
`science::surface::liquids`
holds the surface liquid and the frosts. The cloud cover stays out of
`Cover`: the caller builds `Underneath { ground, clouds, deck }` from
`ground_albedo` (with `ICE_ALBEDO` or `icy_albedo`, and
`veils::methane_haze` or `photochemistry::fallout_covers`),
`radiation::clouds::cloud_cover` and `veils::sulphuric_deck`. `system::planet::volcanism` holds the
volcanic intensity.

Calibration targets of the rewrite's climate solver (2d-3a), on the
reference bodies round the Sun at 4.6 Gyr; Earth, Mars and Titan on
their measured air (see "Test air and Solar System bounds" below):

| Body | Result | Target | Observed |
|---|---|---|---|
| Earth | 288 K, water, regulated, thermostat CO₂ 0.012919 bar by weight, a partial pressure of 8.316e-3 bar, Bond albedo 0.3103 (no O₂, so no ozone); on the measured air, with its 300 DU of ozone in the light and in the infrared (#704), Bond albedo 0.2921 and 289.18 K at 280 ppm (engine 12, #851, the tier-3 `earth_has_its_climate`; engine 8, #828: 0.013223 bar, 8.513e-3 bar, 0.3108, 0.2919 and 289.21 K; engine 7: 0.013241 bar, 8.524e-3 bar, 0.3108, 0.2919 and 289.20 K; earlier: 0.010605 bar, 6.819e-3 bar, 0.3066, 0.2907 and 289.38 K; before #749, which keeps the air in weights: 6.910e-3 bar read as a partial pressure, 0.3064, 0.2906 and 289.39 K; before #704 and the clouds' infrared emissivity of #705: 4.071e-3 bar, 0.3071, 0.2914 and 288.18 K; before the N₂ and O₂ pairs of #703: 4.206e-3 bar and 288.02 K; on `main` after #655, before #705: 2.058e-3 bar, 0.2961 and 287.27 K under the reference Earth's albedo) | 288 ± 6 K, water, regulated; 286-290 K at 280 ppm, and the thermostat's CO₂ between the CO₂ that gives 286 K and 290 K | 288 K, 280 ppm before industry |
| Venus | 544.621 K, none (engine 12, #851, unchanged from engine 8, #828: CO₂'s heat capacity at the column's temperature flattens its adiabat; 579.282 K on engine 7) | Bond albedo 0.76 ± 0.05 and no liquid (tier 1); the model's own 544.621 K, its tier-3 output (printed by the tier-3 `venus_prints_its_temperature`, release, #594) is a tier-3 number, not a tier-2 pin | 737 K |
| Mars | 214.17 K, Bond albedo 0.2481, no liquid, on the imposed 6.36 mbar air (engine 29, #1008, its 0.21 core; engine 12: 214.15 K, 0.2482, #851, the same as engine 8, #828, `mars_sits_at_its_measured_temperature`; engine 7: 214.11 K, 0.2482; earlier 214.06 K, T_eq 209.90 K, 0.2487) | 214 ± 5 K, none | about 214 K |
| Titan | 92.36 K on the measured air (not measured again since: no test settles it), hydrocarbons; the reference Titan settles at 94.66 K and 1.471 bar on the chain's own air (engine 123, #1550, its ice under the haze's fallout, the RCE loop's climate, `titan_has_its_seas`; 91.74 K and 1.454 bar on engine 121, #1505; 90.46 K and 1.448 bar on engine 116, Wiki study 83; 90.44 K on engine 114, #720, its hydrogen; 89.21 K and 1.443 bar on engine 109, #1451; 89.14 K and 1.442 bar on engine 107, #1431, the loop run until it settles; 90.61 K and 1.449 bar on engine 106, #1402, the light its haze's disc takes, the albedo fixed point's climate; 87.34 K and 1.436 bar on engine 95, #744, methane's moist adiabat, the RCE loop's climate, the albedo fixed point's being 90.14 K and 1.4465 bar; 92.97 K and 1.461 bar on engine 94, #534, after the haze of #1413; 92.42 K and 1.4644 bar on engine 12, #851, the same as engine 8, #828; 92.39 K and 1.4643 bar on engine 7; 92.33 K and 92.62 K before #749, whose chain methane, 2.11 bar by weight, the column read as a partial pressure; 92.64 K and 92.97 K before N₂ condensed in the column, #741; 93.86 K and 94.24 K under methane's grey stand-in, before #703; 104.8 K before #679) | 94 ± 8 K, hydrocarbons | 94 K, methane and ethane lakes |
| Mercury | its equilibrium temperature, dry, temperate | within 1 K of it | airless |

The reference Titan settled at 104.8 K because of its upstream nitrogen
inventory (2.876 bar against 1.384 bar measured, +11.2 K; #679), so the
climate is tested on Titan's measured air, not on the reference trial.
Since #679 (*Titan's nitrogen*) the chain gives it 1.422 bar of N₂ and it
settled at 94.24 K, 1.512 bar, with 0.091 bar of CH₄ over its seas under
methane's grey stand-in; since its greenhouse is its pairs only (#703)
it settled at 92.97 K, and since N₂ condenses in its column (#741) at
92.61 K; planet PR 2d-4 moved the test onto the chain's own air, 1.4643 bar
and 92.39 K (`titan_has_its_seas`).
Earth's O₂ comes from life, which the chain adds later: its reference air
has none, and the climate is solved again after oxygenation (planet PR 2d-4,
#659), so the 280 ppm check runs on Earth's measured air (N₂ 78.08 %,
O₂ 20.95 % of 1.014 bar), under that air's own Bond albedo with the
ozone its O₂ holds (`ozone_column`, [ozone.md](ozone.md)), taken at
the reference Earth's temperature. Since #705 the cloud albedo is
fitted with that ozone in (0.322; 0.321 since #851; 0.317 since #877; 0.323 since #955; 0.325 since #989), so the reference Earth without O₂
is brighter (0.3070; 0.3071 since the N₂ and O₂ pairs of #703, the
heavy tests' 0.30703 and 0.30708) and its thermostat holds 288 K with
4.071e-3 bar of CO₂, about twice the 2.058e-3 bar it held before #705
(4.206e-3 bar before the pairs). Since the clouds' infrared emissivity
was fitted on CERES (0.848, #705's longwave part, with #704's gases)
its clouds trap less: it holds 288 K with 6.910e-3 bar (Bond albedo
0.3064), and the measured air settles at 289.39 K at 280 ppm. Since the
climate keeps its air in weights (#749) it holds 288 K with 0.010605 bar
of CO₂ by weight, 6.819e-3 bar of partial pressure (Bond albedo
0.3066), and the measured air settles at 289.38 K. Dry bodies are never a runaway: Mercury
and a dry Venus are `Temperate`.

The wet column against CERES (#680, study 32): on Earth's measured air
at 288 K and 280 ppm the clear column sends out 274.72 W/m² on `main`
(274.63 since the phase step of the moist adiabat was split), which
looked 7 W/m² brighter than CERES's 267.9 W/m². The +7 W/m² is not an
excess of the column: the comparison is not like for like. The column
holds water vapour and CO₂ only; the ozone, methane, N₂O and
halocarbons it lacks account for 8 to 14 W/m², and like for like it
should send out 275.5 to 282.9 W/m², 0.85 W/m² above what it does (see
[Earth's longwave against CERES (study 32)](#earths-longwave-against-ceres-study-32)).
Its clouds take out 33.38 W/m² at 288 K since the split (32.91 on
`main`), 5.4 to 7.7 W/m² more than CERES's 25.7 to 28.0 W/m², and
legacy's took out 34.0 W/m². The
reference Earth, whose air lacks oxygen, runs 283.84 K at 280 ppm (+2.7 K
from the missing O₂, +0.5 K from the nitrogen, +1.4 to 2 K from the
IAPWS saturation curve of the column); its cold bias comes mostly from
its Bond albedo (the shortwave), not from the longwave.

Legacy's results, for history: Earth 288 K with 1.2e-4 bar of CO₂ and
289.5 K at 280 ppm (the thermostat needed a factor 2.3 less CO₂ than
Earth has, from the clouds' longwave effect of 34 W/m² against 28 W/m²
measured by CERES), Mars 214.5 K under `MARS_CO2_FACTOR`'s 6.1 mbar
against an observed 210 K it took as target (the NASA fact sheet gives
about 214 K, see study 25), Titan 99 K, `titan-like` 93.7 K. Legacy's
`mars-like` reached 215 K on the distance sweep and 213.3 to 214.1 K
over seeds 1 to 40, and `venus-like` 552 to 601 K (median 575 K) under
75 to 98 bar. Venus reaches 577 K (544.62 K, the model's tier-3 output in the rewrite with engines 8, #828, and 9, #851, 579.28 K before them, #594) under its 85 bar of CO₂ and its Bond
albedo 0.76 (739 K on the grey column, whose CO₂ opacity was calibrated
on it): the infrared opacity of its H₂SO₄ clouds and its SO₂ are not
modelled, and the hot bands of the line list above 700 K are unchecked
(issue #594; the spectral column before the CO₂ continuum gave 451 K).
A uniform 1-D surface cannot reach Mars's mean temperature below its
equilibrium temperature: any greenhouse puts it over (the real surface
radiates more than `σ T_mean⁴` for its uneven temperatures).

### The climate solver of the rewrite (study 25)

What PR 2d-3a ports, with the values study 25 of the
[Wiki](https://github.com/cyboooooorg/map-generator/wiki/25-climate-solver-audit)
fixed before the code (2026-11-24). The prose above describes legacy;
where they differ, this sub-section holds for the rewrite.

#### The outer edge

`science::habitable` gains the maximum-greenhouse fit of Kopparapu et
al. 2014 (ApJL 787, L29, arXiv:1404.5292v2, read; the table of their
conclusions, the same for every planetary mass): `S_eff⊙` 0.356,
`a` 6.171e-5, `b` 1.698e-9, `c` −3.198e-12, `d` −5.575e-16, from the
same paper as `runaway_flux` (`Source:` each). Round the Sun it puts
the edge at 1.676 AU (derived). Kopparapu et al. 2013 have two other
sets: their arXiv v2 (0.3438, 5.8942e-5, 1.6558e-9, −3.0045e-12,
−5.2983e-16; 1.70 AU in their § III.3), which legacy's tests used, and
their erratum (ApJ 770, 82, Table 3: 0.3507, 5.9578e-5, 1.6707e-9,
−3.0058e-12, −5.1925e-16; "should be 1.67 AU, instead of 1.70 AU").
The albedo at the maximum greenhouse round the Sun, 0.417, exists only
as their Fig. 5b (planetary albedo against CO₂, a 273 K surface,
minimum near 8 bar), digitised by legacy. Decided with the user on
2026-11-24: the edge is tested against the 2014 fit in a tier-3 heavy
test, and the measured gap is a documented departure, not a bound
frozen on the code's output; legacy's pre-erratum bounds (the 0.42
albedo, 1.535 AU) are not ported as bounds. Legacy's spectral column
put the edge at 1.535 AU, +19.2 % in flux over the 2014 fit round the
Sun, +21.0 % at 4500 K and +16.4 % at 3300 K (derived; +23 %, +25 % and
+20 % over the 2013 v2 set); the rewrite's gap is measured by that
test, and the departure and the search for its cause stay in #595.

#### The maximum greenhouse on a condensing air (#593 lever 2)

The carbonate thermostat searches the maximum greenhouse once per body,
on the inventory air, and keeps it whatever air the condensation loop
then holds (`Numerics::greenhouse_once`, on by default). Legacy searched
it again on each air (`climate.rs` l.1975-1983 rebuilds the body with
the condensed gases and a fresh cache): with the numerics off, the
rewrite does the same (`ClimateBody::greenhouse_co2(air)`, tier-3 test
`one_greenhouse_search_on_a_condensing_air`). The departure is measured
on the reference Earth under Titan's measured 2.11 bar of methane, at
Titan's 9.57 AU, where the methane condenses: the two searches give
14.2 and 52.0 bar (11.0 bar on the condensed air since CO₂'s phase step
was split, radiative transfer page, *CO₂'s phase step*), yet the settled climate is the same, 88.419440 K both
ways (a gap of 2e-11 K), frozen, and the outer edge is 1.4326 AU both
ways (a gap under 0.0001 AU; 1.6465 AU before issue #681, see below;
1.4443 AU once the stellar spectra of #730 came in, 1.4355 AU since
#729, below, and 1.4365 AU since #734). Since methane's greenhouse is its
pairs only (#703) the edge was 1.2588 AU both ways, and 1.2534 AU since
CO₂'s phase step was split (#746), 1.2720 AU since #704's lines and
#705's cloud emissivity; at 9.57 AU the climate settles at
80.52 K (a gap of 3e-12 K; 80.402 K since N₂ condenses, #741), the two
searches giving 23.67 and 23.85 bar (21.87 and 21.84 bar before #746;
21.06 and 23.85 bar since #704 and #705).
No regulated body can have a condensing air: the thermostat holds
288 K, above the critical points of methane
(190.564 K, Setzmann & Wagner 1991) and nitrogen (126.192 K, Span et al.
2000), so the condensation loop's last pass is solved on the inventory
air. A condensed air reaches the thermostat only in the loop's
intermediate steps and where the thermostat fails, far out and frozen,
where the CO₂ collapses to what the frost keeps whatever the cap it
starts from.

#### The absorbed light of the thermostat and the wet balance (issue #681)

The light a surface absorbs depends on its air: the methane
anti-greenhouse (above, `science::balance::absorbed`) takes a share
`0.5 m / (m + h)` of it under the skin's stratosphere (none under the
equilibrium's profile since #1331), `m` the methane above the
tropopause, which falls as the rest of the air dilutes the methane. Legacy took that light
once per solve, on the air it was given, while the solve then varied
the air: the thermostat varies its CO₂ (`climate.rs` l.2279), the wet
balance its vapour (`wet_balance`). The rewrite weighs each candidate
on its own air, with the same function `surface_temperature` reads, so
that the air returned balances its own light:

- `carbon::thermostat`: each CO₂ tried, both ends of the search
  included, is weighed on its own air (the vapour at `THERMOSTAT_K`).
  Legacy weighed them all against the light of the air before the
  thermostat, whose CO₂ is far more (52 bar for the reference Earth,
  distinct from the carbon inventory `CarbonCycle::inventory_bar` it
  is capped by) and dilutes the methane more.
- `wet::wet_balance`: each surface temperature tried is weighed on the
  air with its own vapour. The scan starts from the grey body of the
  dry air, which absorbs least, so that it stays a lower bound.

Without methane the share is nil, the light does not depend on the air,
and nothing moves: Earth's own air gives the same climates to the last
digit (288.000012 K and 2.114e-3 bar of CO₂ at 1 AU).

Measured on the reference Earth under Titan's 2.11 bar of methane
(`solve_with`, warm draw): legacy's thermostat balanced 288 K against
155.7 W/m² absorbed on the 52 bar air, while the regulated air (0.31 bar
of CO₂) absorbed 126.8 W/m² (the diagnosis of issue #681); the surface
then fell to the floor of the surface solver, the dew point of its
vapour, 284.0103 K, at 1, 1.3 and 1.6 AU. Now it sits at 288.0000 K at 1
AU (3.94 bar of CO₂) and 288.0004 K at 1.3 AU (7.73 bar), and is frozen
at 1.6 AU. Its outer edge moves in from 1.6470 to 1.4331 AU (1.4355 AU
since #730 and #729, 1.4365 AU since #734, 1.2588 AU since #703,
1.2534 AU since #746, 1.2720 AU since #704 and #705). The old
edge came from the top end of the search: from about 1.43 to 1.65 AU
even the most CO₂ sends out more from a 288 K surface than the air with
that CO₂ absorbs (at 1.6 AU under a 0.3 albedo, 57.6 against 51.0 W/m²),
so the thermostat should give way to the collapse, but the light of the
52 bar air (58.4 W/m²) still exceeded it and the body was called
regulated; the dew-point floor then hid how cold its regulated air
really was, and kept it wet.

The wet balance's error grows with the vapour and the methane: under
0.05 bar of methane at 0.7 AU (a test input) the balance moves from
296.071 to 296.546 K (22.2 mbar of vapour); with Titan's methane and
1 bar of CO₂ at 0.6 AU, from 325.918 to 326.391 K (0.11 bar of vapour);
on the 52 bar air with Titan's methane at 1 AU, from 436.853 to
438.218 K (5.4 bar of vapour). Before, the air returned sent out 0.93,
0.21 and 2.08 W/m² less than it absorbed at the temperature returned.
Tier-1 tests: `the_thermostat_holds_a_methane_earth_at_its_target`,
`a_wet_methane_balance_is_its_own_airs`.

Limitation: `balance::surface_root` still returns its lower bound (the
grey body or the boiling point of the air's vapour) without saying so
when the column already sends out more there; a regulated surface off
`THERMOSTAT_K` would go unnoticed (issue #706). The balance only reads
the column held at its skin, which radiates no more than its surface:
under an upper atmosphere's profile the surface is the
radiative-convective equilibrium's since Wiki study 83, not a balance's
(the grey body under a hot stratosphere, #850 and Wiki study 82, no
longer arises; see "Where the loop runs and how it ends" in
[radiative transfer](radiative-transfer.md)).

#### Condensation at the surface

`condense` keeps in the air at most the weight whose partial pressure
is `a · p_sat(T_s)` for each of the three gases that condense,
nitrogen, methane and argon, and puts the rest of its weight on the
ground: `p_sat` the pure gas's saturation pressure at the surface
temperature (`science::volatiles`), `a` the activity, 1 for nitrogen,
argon and methane ice, `SEA_METHANE_SHARE` over a sea, ramped over
`PHASE_BAND`. The weight is the closed form of *Weights and partial
pressures* (`Weights::weight_at`) over the other gases of the air the
climate solved with (`condensables`, issue #749); since each gas that
leaves raises the others' shares, the three are capped in turn, in
rounds until no weight moves by more than `CONDENSE_SETTLED` (1e-12 of
it), at most `CONDENSE_ROUNDS` (50, a guard). A `Definition:` (phase
equilibrium and Raoult's law, on partial pressures); its one number is
`SEA_METHANE_SHARE`. CO₂ is lowered to what its surface keeps by the
collapse (*The CO₂ a surface keeps*, below), and NH₃ is frozen by the cold trap at the equilibrium
temperature only, as in legacy (kept by the user's decision of
2026-11-24: no NH₃ liquid curve is in `science`). Titan's methane, a
partial pressure of 0.0829 ± 0.0026 bar, sits 0.6 σ under the cap at
93.65 K, 0.0845 bar of partial pressure (derived): a Titan whose
inventory exceeds the cap gets seas and an air of 0.0845 bar of
methane's partial pressure, inside the measurement, which is about
0.050 bar of methane by weight over its 1.418 bar of N₂ (0.0496,
`weight_at`, derived); the tests give Titan an inventory, not its
air, and the surface liquid reads the condensate `condense` returns.

#### The CO₂ a surface keeps (#1368)

A surface keeps in its air at most the CO₂ whose partial pressure is
CO₂'s saturation at its temperature, the excess condensing on the ground
(von Paris et al. 2013, A&A 549, A94, §2.2 eq. 5:
`p_CO2(T_surf) = min(p_vap(T_surf), p_CO2)`, the inventory the second
argument; Graham et al. 2022, JGR Planets 127, e2022JE007456, §3.2, the
same in words; Wiki study 85). The rule is
`science::radiation::column::co2_kept`, read by `system`'s `kept_co2`
over the air's other gases (`Weights::weight_at`):

- *Under CO₂'s critical temperature* (304.1282 K, Span & Wagner 1996)
  it is the saturation of `science::volatiles` (frost under the triple
  point, liquid over it).
- *From the critical temperature up* nothing condenses at the surface,
  and a surface keeps the CO₂ whose column cools through the critical
  temperature at the critical pressure (73.773 bar): the surface's CO₂
  scaled by the critical pressure over the CO₂ the adiabat holds where
  it crosses 304.1282 K. That CO₂ is the CO₂ of the last level under
  the crossing (the warmer one), which condenses no CO₂, thinned in
  step with the pressure up to the crossing. The crossing is read on
  that level's air lifted along the column's own step with none of its
  CO₂ condensing, so nothing is read from the level above it (the
  colder one): the column has already condensed that level's CO₂ to
  saturation and warmed it by the latent heat. Read from its CO₂, as
  before #1421, the kept CO₂ jumped by about 30 % each time the crossing
  changed level; from its temperature, as before #1447, it grew faster
  than the air's CO₂ once per level of the grid, however fine: one
  starlight could then have several balances, and the albedo of some
  dry steam runs cycled between them (Wiki study 93, § 6 and 7). A
  column that cools through the critical temperature above the critical pressure would meet
  CO₂'s coexistence curve inside a dense fluid, which no source read
  models as an atmosphere (von Paris et al. 2013, §2.2, stop there).
  This bound is the model's domain, not a law; Venus's 92 bar at 737 K (NASA Venus Fact Sheet) keep their air, whose
  adiabat reaches the critical temperature far under the critical
  pressure (Lebonnois & Schubert 2017, a Venus profile from its surface
  up).

Every path applies it. The carbonate thermostat searches its CO₂ up to
the maximum greenhouse and never past what a surface at 288 K keeps,
CO₂'s saturation there, the rest a liquid; a planet that this cap leaves colder than the thermostat
collapses. The collapse (`collapsed_climate`) steps the CO₂ down to it. A dry body,
or a wet one without plates, balances its inventory air
(`inventory_climate`) and, when that climate's surface keeps less CO₂
than the air holds past `COLLAPSE_TOLERANCE`, collapses it the same way.
Before #1368 the inventory path kept whatever CO₂ the chain's cold trap
left at the equilibrium temperature (only under CO₂'s triple point), and
the collapse read an infinite saturation above the critical point: 94
loops of study 83's census started from an air whose CO₂ was 1.04 to
1.4e10 times over its saturation at the surface, and under study 83's
upper loop, as first tried, one super-Earth kept 385 bar at
305.76 K, cooling through the critical point at once (study 85, § 2);
the same planet's thermostat asked 67.4 bar of CO₂ at 288 K where its
surface keeps 52.7 bar, so the cap moved where its oscillating climate
stops, from 177.9 K under 0.22 bar to 235.1 K under 12.3 bar (all
weights, `Weights`; measured on study 83's census, a probe of the
collapse). The climate the solver settles is checked where it is produced
(`checked_climate_of`, a regulated one at 288 K): an air that still holds
more, its collapse not capped, fails
`system.climate.out-of-range` with `co2-saturation`. The upper air's loop
collapses its CO₂ in each pass, and a pass whose collapse does not hold
ends the loop `failed-collapse`.

The column's pseudo-adiabat is not changed: its non-condensing part,
`p − e_s(T)`, is Kasting 1988's (App. A) and the CLIMA code's (study 85), which
assume an air saturated at most; the surface's rule is what keeps them
true. The condensed CO₂ is not added to the ground's frost (`frost`
reads the CO₂ the chain's cold trap froze), as for the collapse before.

#### Calibration of `FROST_ALBEDO` and the N₂ ice emissivity (issue #673)

An isothermal N₂ frost in vapour equilibrium balances
`ε σ T⁴ = (1 − A) F / 4`, which constrains `(1 − A)/ε` only (Meza et
al. 2019, arXiv:1903.02315, § 4, read: the occultations "provide us
with a constraint on (1− A_N2)/ϵ_N2"). Triton's N₂ ice is at 38 ± 1 K
(Tryka et al. 1993, *Science* 261, 751, and 1994, *Icarus* 112, 513;
abstract records), and at its orbit-mean flux (1.508 W/m², NASA Neptune
fact sheet, read) 38 K takes `(1 − A)/ε` = 0.314 (derived). Meza et
al. fix "the emissivity at a relatively high value ϵ_N2 = 0.8 (Lellouch
et al. 2011)" for large grains; Stansberry, Pisano & Yelle 1996
(abstract excerpts) give pure β-N₂ 0.85 at 1 cm grains and 0.40 at
1 mm. So `N2_ICE_EMISSIVITY` becomes 0.80 (`Source:` Lellouch et al.
2011 as Meza et al. adopt it), and `FROST_ALBEDO` stays 0.75, now a
`Calibration:` on Triton's 38 ± 1 K given that emissivity (0.749,
derived): Triton at 37.97 K without its internal heat, against 36.97 K
for legacy's pair (0.75, 0.89). Hillier et al.'s albedos, 0.82 ± 0.05
(1990, *Science* 250, 419) and the bolometric 0.85 ± 0.05 with an
emissivity of 0.46 ± 0.16 at 37.7 K (1991, *J. Geophys. Res.* 96,
doi:10.1029/91JA01736; abstract records), are missed by 1.4 to 2 σ:
Pluto wins the albedo (0.72 ± 0.07, Buratti et al. 2017), Triton the
temperature. Pluto with the pair sits at 36.3 K under its 2015 flux
(1.26 W/m², Meza et al.), against their 37.0 to 37.3 K and Tryka et
al. 1994's 40 ± 2 K. The pair was chosen with the user on
2026-11-24. Searched and not found: a bolometric albedo and
an emissivity of Triton measured apart from this balance.

#### The runaway branch

- `A_rg = 1 − 4 F/(S_rg S₀)` is a `Definition:`, with `S₀` the
  rewrite's `SOLAR_IRRADIANCE` (1361 W/m², IAU 2015 B3); legacy's
  `REFERENCE_ALBEDO` (0.3, which rebuilt `S₀` from Earth's 255 K as
  1369.9 W/m²) is not ported. Round the Sun `A_rg` is about 0.23 on the
  rewrite's plateau, `balance::EARTH_MOIST_PLATEAU` (289.7 W/m²; study 25
  derived 0.247 on legacy's 283.5 W/m²). These albedos follow from the
  plateau and are not test targets: the tests hold the binding identity
  and the plateau against Goldblatt et al. 2013 (282 ± 14 W/m²).
- `RUNAWAY_ALBEDO` (0, 0.9) is a guard (`Definition:`): over the fit's
  2600 to 7200 K, `A_rg` runs from about 0.07 to 0.34 on the 289.7 W/m²
  plateau (derived; 0.087 to 0.357 on legacy's 283.5 W/m²).
- **Departure from legacy:** the rewrite's moist plateau, 289.7 W/m², is
  2.2 % above legacy's 283.5 W/m²; both sit inside Goldblatt et al.
  2013's band of 282 ± 14 W/m² (5 %).
- **Calibration of `STEAM_ALBEDO_BAR`** (1 bar, kept). Kopparapu et al.
  2013 reach the moist limit "at a surface temperature of 340 K" and
  the albedo's minimum "at a surface temperature of 400 K" (§ III.1);
  water's saturation there is 0.27188 bar and 2.4577 bar (NIST
  Chemistry WebBook, read): the blend's e-folding sits between.
  Searched and not found: the vapour column at the runaway limit as a
  number, in Kopparapu et al. 2013 and 2014 and Goldblatt et al. 2013.
- `RUNAWAY_PROBE_K` (380 K) is a shortcut that changes no result, a
  `Definition:` near legacy's column maximum (294.6 W/m² at 360 K; the
  rewrite's own peak was not measured, and no result depends on it);
  legacy's citation of Goldblatt et al. 2013 "Fig. 1" was wrong (that
  figure shows spectra; the OLR curves are their Figs. 2 and 4). Only
  whether the column sends out what the body absorbs is read there, so
  its sum stops as soon as its first bins do, as they do for a body as
  cold as Titan (`surely_sends_out`, #1437).
- **Calibration of `THERMOSTAT_K`** (288 K, kept): Earth's "Average
  temperature: 288 K" (NASA Earth fact sheet, read). Searched and not
  found: a law for the temperature at which weathering regulates
  another planet.

#### Runaway surfaces past the published profiles (study 41, #775)

Study [41](https://github.com/cyboooooorg/map-generator/wiki/41-runaway-surface-audit)
holds the probes and the full tables; this is its summary. The user
chose options A and B on 2026-11-27, with a code for the surfaces past
the published profiles; what was built is under "Decision and what was
built" below, and option C is issue #781.

**What the model did.** A body in a water runaway is not wet
(`ClimateBody::wet`), so its surface is the root of one balance,
`science::balance::surface_temperature`: the temperature at which the
outgoing radiation of the climate's column, a dry adiabat from the
surface up to water's saturation curve and the moist pseudo-adiabat
above it, carries away the light the body absorbs (its Bond albedo
blended towards `A_rg`). Before #775, the root's search (`bracket_up`)
went up to `HOTTEST`, 10⁶ K, and nothing else bounded it.

**What it gave.** On planet PR 2d-4 (seeds 1-40) 20 of the 55
surfaces lay above 3000 K, all runaways, up to 25 631 K; the tier-2
reference planets that run away settled at 2297 to 10 334 K. The inputs
of each, dumped from the solve (`T_eq` is the equilibrium temperature
of the light absorbed, after the albedo; the air is in weights, bar):

| Planet | Star's `T_eff` (K) | Flux (S⊕) | `T_eq` (K) | H₂O | CO₂ | g (m/s²) | Surface (K) |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Reference 6 b | 9134 | 1315 | 1509 | 29.2 | 95.5 | 13.6 | 8274.0 |
| Reference 6 c | 9134 | 713 | 1295 | 207.9 | 1193.8 | 16.7 | 10 333.8 |
| Reference 6 d | 9134 | 382 | 1107 | 8.2 | 76.9 | 8.3 | 5316.6 |
| Reference 6 e | 9134 | 112 | 814 | 4.7 | 56.7 | 8.7 | 3517.4 |
| Reference 6 f | 9134 | 51 | 668 | 4.2 | 3.0 | 4.8 | 2297.2 |
| Reference 8 d | 7272 | 802 | 1333 | 125.5 | 317.3 | 14.2 | 8760.5 |
| Reference 8 e | 7272 | 228 | 974 | 734.6 | 128.7 | 11.3 | 5502.6 |
| Seed 25 b | 11 313 | 23 649 | 3107 | 404.5 | 229.1 | 8.3 | 25 631.0 |

Reference 6 c, reference 8 d and seed 25 b settled hotter than their
star's photosphere with an internal heat of 0.2 to 4.3 W/m²: a passive
body heated by a star's light cannot be hotter than the star in a
steady state (the second law: an element hotter than every other one
would lose heat to all of them).

**Diagnosis: a column used far past its range, not a solver defect.**
The root was found and converged; the column it read was extrapolated:

1. **The spectrum stopped at 5000 cm⁻¹** (`SPECTRUM_TOP_CM`, chosen for
   the 640 K of the hottest steam column legacy solved). Past it, the
   tail band took the absorption of the last bin, 4980-5000 cm⁻¹,
   which lies on CO₂'s 2.0 µm band and the wing of water's 1.9 µm
   band. The tail holds 27 % of a black body at 1500 K, 74 % at
   3000 K and 99.9 % at 25 000 K (derived from Planck's law): above
   about 2000 K the surface's emission is mostly in it, and a few
   tens of bar of CO₂ closed it. Seed 25 b's whole air sent out, at
   25 600 K, about 2 × 10⁻⁴ of its surface's `σT⁴` (study 41, "The
   column's OLR far up"). With a
   transparent tail instead (a bound, not physics), the same balances
   give 1048 to 3171 K. Lichtenberg et al. 2021 find a molten planet's
   steam cooling at 4000-6000 cm⁻¹ and its CO₂ "in several distinct
   regions from ≈4000-15000 cm⁻¹"; Boukrouche et al. 2021 find the
   emission past the infrared "dominant" at 2300 and 3000 K: the
   windows that cool a hot surface are the ones the tail closes.
2. **The opacity table ends at 900 K and 100 bar** (`OPACITY.md`,
   Grid): hotter levels take the 900 K lines (HITRAN2024, which has no
   hot lines; a hot column needs HITEMP's), and deeper ones `k ∝ p`.
3. **The steam is capped at 70 bar** (`STEAM_MAX_BAR`), a calibration
   on the end of the plateau, not on the rise past it: 270 bar of pure
   steam on 1 g send out 25 379 W/m² at 3510 K where Selsis et al.
   2023's convective column of 270 bar sends out 10 000 W/m². CO₂ is not
   capped (reference 6 c holds 1194 bar of it).
4. **The profile is imposed.** The column is a dry adiabat from the
   surface (inverse climate modelling). Selsis et al. 2023 show that a
   steam atmosphere past the runaway is not convective in most of the
   range they explore ("surface pressure between 0.1 and 270 bars,
   stellar effective temperature between 2600 and 7000 K, OTR between
   274 and 10⁵ W m⁻²"): too little light reaches the deep air to drive
   convection (0.025 W/m² reaches 270 bar under the Sun), and the
   convective profile overestimates the surface "by 400 K (Sun) to
   1100 K (T-1) at the exit of the runaway greenhouse (OTR=274 Wm⁻²),
   and by 1500 K (Sun) to 2300 K (T-1) for an OTR of 10,000 Wm⁻²".
5. Smaller extrapolations: the runaway albedo's star (`runaway_flux`
   clamps `T_eff` to its fit's 2600-7200 K, so the three hot stars take
   the same `A_rg`, 0.343), and steam's heat capacity held at its
   6000 K value.

**What bounds a runaway surface in the literature.**

- Convective (inverse) profiles: Selsis et al. 2023's 270 bar column
  of steam on 1 g sends out 274 W/m² at 1640 K and 10 000 W/m² at
  3510 K (their Fig. 1). Turbet et al. 2020 fit the surface of their
  convective steam profiles (Eq. 1, Table 1) over 1-30 S⊕, 0.2-6 g⊕,
  2.7 bar-27 kbar, "as far as surface temperature remains between 300
  and 4300 K": 1627 K for 270 bar on 1 g at 1 S⊕, 2942 K at 30 S⊕
  (derived from Eq. 1). Boukrouche et al. 2021: the plateau ends at
  1800 K from 295 bar of steam up, 1050 K under 10 bar. Nicholls et al.
  2024 put JANUS's pseudo-adiabats about 2000 K above their radiative-
  convective surfaces. No published steam or CO₂ profile reaches
  5000 K; Turbet's grid stops at 4300 K and Lichtenberg et al.'s
  opacity tables at 4000 K.
- Radiative-convective profiles: under the Sun the runaway ends at a
  surface of about 1250 K, and a 40 % melt (1620 K) "requires Seff >7"
  (Selsis et al. 2023). HD 63433 d (`T_eq` 1040 K, about 400 to 630 bar
  from H₂- to CO₂-dominated, "with little atmospheric H₂O") keeps a
  surface of 2000 to 2200 K over a magma ocean (Nicholls et al. 2024,
  Figs. 3 and 4). Guillot 2010's grey irradiated atmosphere,
  averaged over the planet (Eq. 49), sits deep down at
  `T_deep⁴ = (3/4) T_eq⁴ (2/3 + 2/(3γ))` with no internal heat, `γ` the
  ratio of the visible to the thermal opacity: `T_eq` at `γ` = 1,
  1.53 `T_eq` at 0.1, 2.67 `T_eq` at 0.01 (derived); Nicholls et al.
  find their spectral results "in line with" such grey solutions.
- The rock: a mantle's low-pressure solidus and liquidus are 1400 and
  1950 K (Andrault et al. 2018, as Selsis et al. 2023 quote them), the
  model's lava from 1673 K (`LAVA_TEMPERATURE`, Kite et al. 2016).
  Above it the melt dissolves water: Bower et al. 2019 find more water
  retained in the interior, and Nicholls et al. 2024 find "little
  atmospheric H₂O due to its favourable dissolution into the large
  amount of melt". The rock's own vapour, 10⁻⁷ bar at 1500 K and
  10⁻¹ bar at 3000 K (Schaefer & Fegley 2009), boils at 1 bar near
  3300 ± 300 K for forsterite and 3127 K for silica (Davies et al.
  2020). The model has none of these.
- Legacy (`legacy-final`) has the same balance, the same tail and no
  ceiling (`bracket` to 10⁶ K). Its 1483 K maximum is its population:
  in the 40-seed census none of its 35 runaways kept water (its hottest
  runaway greenhouse, 1077 K, held 474.6 bar of CO₂ and no steam).

**Options** (numbers from the study's probes on the rounded inputs of
the table, which reproduce the pinned surfaces within 3 K; the
"near infrared" options sum the shortwave table's bins, 5000 to
14 364 cm⁻¹ (the table then stopped at 0.7 µm; it reaches 0.6 µm, 16 872 cm⁻¹,
since #955), in a non-scattering two-stream emission, and treat the
light past 0.7 µm either as closed or as escaping through Rayleigh
scattering alone, `1/(1 + 0.83 τ_R)`; all in K):

| Planet | Now | A: at most the star | B: near infrared, past 0.7 µm closed | B: near infrared, past 0.7 µm Rayleigh only | D: at most 3300 K | Turbet Eq. 1, pure steam, at 30 S⊕ |
| --- | --- | --- | --- | --- | --- | --- |
| Reference 6 b | 8274 | 8274 | 4518 | 3495 | 3300 | 2039 |
| Reference 6 c | 10 334 | 9134 | 5243 | 4306 | 3300 | 2719 |
| Reference 6 d | 5317 | 5317 | 3266 | 2879 | 3300 | 1735 |
| Reference 6 e | 3517 | 3517 | 2525 | 2347 | 3300 | 1578 |
| Reference 6 f | 2297 | 2297 | 2099 | 1951 | 2297 | 1634 |
| Reference 8 d | 8761 | 7272 | 4977 | 3797 | 3300 | 2553 |
| Reference 8 e | 5503 | 5503 | 4035 | 3016 | 3300 | 3378 |
| Seed 25 b | 25 631 | 11 313 | 10 871 | 8125 | 3300 | 3151 |

- **A. The second law as a guard** (a `Definition:`): no surface above
  its hottest star's effective temperature. It removes the three
  impossible values only.
- **B. Open the near infrared.** Sum the column past 5000 cm⁻¹ on the
  shortwave table's bins (`shortwave.bin`: the same HITRAN2024 lines of
  water and CO₂ and MT_CKD 4.3's continua, to 14 364 cm⁻¹ when the study was done, 16 872 cm⁻¹ since #955), and give
  the visible its Rayleigh scattering (`rayleigh.rs`). Sourced from
  data the crate holds; it roughly halves the hot surfaces but leaves
  them at about 1950 to 10 900 K, and the visible's treatment moves
  them by up to 2750 K (the table bins MT_CKD 4.3's water continuum to
  14 364 cm⁻¹, `OPACITY.md`, "Shortwave table"). The table's 900 K and
  the steam cap stay; each runaway solve sums up to 79 more parts (78
  bins above 5000 cm⁻¹ and the one that straddles it).
- **C. A radiative-convective column for runaways** (Selsis et al.
  2023; Nicholls et al. 2024; Guillot 2010 as its grey check), with the
  light each level absorbs from the shortwave column, and the melt's
  water (Bower et al. 2019). The physics the sources use; expected some
  1000-2000 K under the convective column at the fluxes they cover
  (not computed: it is a project, near track T11's, #757, column
  work). It still needs B's windows: the radiative profile depends on
  the opacities at every depth.
- **D. A ceiling at the end of the sources' range** (a calibration):
  the rock's 1-bar boiling point, 3300 K (Davies et al. 2020), or
  Turbet et al.'s 4300 K. Bounded values, with a code in the cause
  tree; the balance is then not met, and no source sets the ceiling.
- **E. Upstream**: the steam these bodies keep. Seed 25 b keeps 404 bar
  of steam at 23 649 S⊕ round an 11 313 K star; round Sun-like stars a
  lava planet's dayside takes EUV "sufficient to remove H₂" (Kite et
  al. 2016, § 1). Whether these bodies keep their volatiles is the
  escape's question, not the climate's.

**Recommendation of the study.** A and B in the fix of #775 (B's
visible through Rayleigh scattering, the variant nearer the sources'
radiative-convective surfaces), with the surfaces past 4300 K, outside every
published profile, marked by a code in the cause tree; C as a track of
its own. The user decides.

**Limitations of the numbers.** The probes are scratch code (not
committed): a fixed skin from the light absorbed, a bisection, the
column's levels with the steam capped at 70 bar, the shortwave table
read at its 900 K top. The Turbet column applies Eq. 1 at its 30 S⊕
top and ignores the CO₂: it shows where the published pure-steam fit
ends, not these bodies' surfaces.

**Decision and what was built (#775).** The user chose A and B
(2026-11-27), B's visible through Rayleigh scattering, and a code in the
cause tree for the surfaces past 4300 K; C is issue #781, and the
volatiles' question (E) a comment on #685.

- **B, the column past 5000 cm⁻¹** (`science::radiation::column`, its
  module `beyond`). The tail band no longer copies the last bin. From
  5000 to 16 872 cm⁻¹ (14 364 before #955) the column sums the
  shortwave table's bins, up to 91 near-infrared parts (90 bins above
  5000 cm⁻¹ and the one that straddles it, counted from 5000 cm⁻¹ only;
  79 before #955): the lines of CO₂, water and, since #955, methane, O₂
  and ozone, nine g-points each overlapped at random, the thin g-points
  of methane, O₂ and ozone merged while CO₂'s and water's are kept
  (`MERGED_FROM`), and MT_CKD 4.3's continua with the CO₂–CO₂ pairs and,
  since #955, the O₂–O₂ and O₂–N₂ pairs, emitting and absorbing
  layer by layer as in the longwave bins (log-mean depths, the uniform
  air above the top, the diffusivity 1.66), without scattering. Past
  0.6 µm (0.7 µm before #955) the air only scatters: in each of the star's bands from 0.2
  to 0.6 µm the ground's Planck flux leaves through
  `T = 1/(1 + (D/2) τ_R)`, `τ_R = τ_R(550 nm) (550 nm/λ)⁴` of the
  column's surface air (Meador & Weaver 1980's conservative two-stream
  layer at the diffusivity, as the shortwave took it before #989's
  PIFM closure), the light past 0.2 µm with the
  bluest band's `T`; a scattering air emits nothing. The three parts
  split the black body at their edges exactly
  (`spectrum::planck_over`), so a transparent air sends out `σT⁴`.
  Water clouds cover the sky past 5000 cm⁻¹ as they do in the bins: a
  grey layer of `CLOUD_EMISSIVITY` at their top, whose share of the sky
  sends out its top's Planck flux through the air above it. The parts a
  column's warmest level sends under `NEGLIGIBLE` (1e-7) of its `σT⁴`
  are taken as clear, as the cold bins are.
- **A, the second law** (`science::balance::second_law_ceiling`, a
  `Definition:`). `surface_temperature` takes a ceiling, the effective
  temperature of the hottest star that lights the body (`HOTTEST`
  without one), and its search stops there; a column that still
  radiates less than the surface absorbs leaves the surface at the
  ceiling, the balance unmet, and no node says so yet (#782). A lower
  bound (the grey body or the steam's boiling point) above the ceiling
  is kept.
- **The code** `planet.climate.past-published-profiles`, recorded from
  the surface temperature for every climate: true past
  `science::steam::PUBLISHED_SURFACE_TOP`, 4300 K, the hottest surface
  of Turbet et al. 2020's steam profiles (`Source:`).
- **Kept:** the 900 K and 100 bar top of both opacity tables (a hotter
  level reads the 900 K lines, a deeper one scales them as `p`), the
  70 bar steam cap, the imposed convective profile, the runaway albedo's
  clamp to 7200 K, steam's heat capacity past 6000 K.

The eight bodies under the built column (the study's probe on 2d-4's
inputs, the albedo held at 2d-4's, K):

| Planet | 2d-4 | B, as built | A and B |
| --- | --- | --- | --- |
| Reference 6 b | 8274.0 | 3560.5 | 3560.5 |
| Reference 6 c | 10 333.8 | 4376.8 | 4376.8 |
| Reference 6 d | 5316.6 | 2927.8 | 2927.8 |
| Reference 6 e | 3517.4 | 2383.6 | 2383.6 |
| Reference 6 f | 2297.2 | 1972.8 | 1972.8 |
| Reference 8 d | 8760.5 | 3873.4 | 3873.4 |
| Reference 8 e | 5502.6 | 3113.7 | 3113.7 |
| Seed 25 b | 25 631.0 | 7935.6 | 7935.6 |

B brings every surface under its star, so A binds none of them; two lie
past 4300 K and are marked (reference 6 c and seed 25 b). They sit 22 to
98 K above the study's probe, seed 25 b 189 K under it: the probe's
near infrared was clear-sky with arithmetic-mean depths, and its
visible ran in bands of 250 cm⁻¹ up to 60 000 cm⁻¹; the built one
takes the clouds, log-mean depths and the star's 93 bands to 0.2 µm. Under the solver's reference planets only Venus moves: 579.58 to
579.28 K (its wet twin 613.08 to 612.62 K); Earth, Mars, Mercury and
Titan keep their temperatures to 1e-4 K.

These numbers are history. Engine 8 (#828) then cooled these bodies:
their CO₂ takes its heat capacity at the column's temperature
([gas heat capacity](gas-heat-capacity.md), "What it moves"), and the
tier-2 reference runaways settle 120 to 675 K lower. Reference 6 c is
now under 4300 K (3701.8 K), so no tier-2 reference body carries
`planet.climate.past-published-profiles` any more.

**Validation** (tier 1):

- a transparent air (1 mbar of N₂) sends out past 2 µm the black body's
  share of Incropera et al. 2007's Table 12.1, `F(0→λT)` = 0.066 728,
  0.273 232, 0.480 877 and 0.737 818 at 1000, 1500, 2000 and 3000 K,
  within 5e-5 (the table strays from Planck's law with CODATA 2018's
  `c₂` by up to 2.9e-5), and `σT⁴` in all within 1e-5;
- past 0.6 µm 10 bar of N₂ at 3000 K lets the ground's light out by the
  conservative two-stream transmission band by band, within
  `NEGLIGIBLE` of `σT⁴`;
- under 260 bar of steam (capped at 70 bar) at 2300 and 3000 K the
  ground's own light that reaches space past 2 µm through the clear
  column stays under 1 % of its black body past 2 µm (0.13 % and 0.54 %
  on #955's table, 1.22e3 and 1.85e4 W/m²); the copied tail sent out 1.5
  and 53 W/m² in all. Until #955 the test asked for at least a tenth of
  Boukrouche et al. 2021's surface light (`SCFF`); Wiki study 41's
  correction of 2026-12-06 shows why that is no floor (one grey band
  tuned to SOCRATES' outgoing flux, 2.1 times the ground's own light at
  10 bar) and that the line lists close the window;
- a dry runaway's balance under a fixed light, lit by a 3000 K star,
  stops at 3000 K (the same balance settles at 3834 K under a Sun-like
  star); a surface under 4300 K records the code false, from its
  temperature alone.

**Calibration.** One, a test tolerance: `STEAM_WINDOW_SHARE`, 1 %, the
share of the ground's black body past 2 µm that may reach space through
the steam column: a loose ceiling that guards against the window
reopening (it catches the old open window, 1.9 % at 3000 K, though not
its 0.67 % at 2300 K). The literature lets out far less: Goldblatt et
al. 2013 (line by line, HITEMP2010): past a surface of about 1600 K "No
surface radiation escapes directly to space"; Lichtenberg et al. 2021
(SOCRATES, 260 bar) send out 282.5 W/m² in all at 2000 K, about 0.065 %
of the test's denominator (the black body below 2 µm,
$F(0 \to 4000\ \mu\mathrm{m\,K}) = 0.4809$ of $\sigma (2000\ \mathrm{K})^4$).
The column lets out more than the literature (1.22e3 W/m² at 2300 K),
because the table lacks water's hot lines (ExoMol's POKAZATEL, Polyansky
et al. 2018, would close it further) and its lines below 0.6 µm
(#781): the bound is to be tightened when #781 lands. What was searched
and not found: a published transmission of a 70 bar steam column past
2000 K (Boukrouche et al. 2021, Goldblatt et al. 2013, Lichtenberg et
al. 2021, Selsis et al. 2023, Nicholls et al. 2024).

**Limitations of the fix.** The surfaces stay on the imposed convective
profile, which the radiative-convective sources put 1000-2000 K too hot
past the runaway (#781). In the near infrared the k-table's lines are
read at 900 K at most (`Table::corners` clamps the temperature;
HITRAN2024 has no hot lines), while MT_CKD's continua
(`spectrum::water_continuum_depth`, `co2_continuum_depth`) take the
level's own temperature, extrapolated past the files' range; it lacks
methane's, ozone's and N₂O's lines past 5000 cm⁻¹ and does not scatter.
The visible absorbs nothing (water's and the melt's vapour's lines there
are missing) and takes the grey cloud of the infrared. The steam past
70 bar is not in the column. When the second law's ceiling binds, the
balance is unmet and no node of the cause tree says so (#782).

#### Calibration of `SNOWBALL_WARM_BAR` (refit)

Legacy's target, Earth "about a tenth" of its history frozen, is not
Hoffman et al. 2017's (*Sci. Adv.* 3, e1600983, full text read): "two
long-lived Cryogenian (58 and ≥5 My) glaciations" (their Table 1:
Sturtian 717.5 to 716.3 Ma until 659.3 to 658.5 Ma; Marinoan 649.9 to
639.0 Ma until 636.0 to 634.7 Ma), and "at least one such episode in
the early Paleoproterozoic era", undated in length. The target is the
dated share, `f⊕` = 63 My over 4.6 Gyr, 0.014 (0.013 to 0.016 from
Table 1; derived). With the rewrite's volcanism (Earth 0.506 over
`EARTH_VOLCANIC_INTENSITY` 0.5), `W = d⊕ (1 − f⊕) / (1.012 f⊕)`, `d⊕`
the extra CO₂ the reference Earth at 1 AU needs to thaw, computed by
the code; with legacy's 0.091 bar, about 6.4 bar (derived), eight
times 0.8 bar. Decided with the user on 2026-11-24: the dated episodes
only, so snowballs become about seven times rarer near 1 AU than in
legacy. Refitted in 2d-3a on the rewrite's solver: the reference Earth
at 1 AU freezes with 0.001986 bar of CO₂ and thaws at 0.180748 bar (13
thaw steps), so `d⊕` = 0.1788 bar (0.178762), twice legacy's 0.091 bar;
with its recorded volcanism 0.506064 (`rate⊕` 1.012128), `W` = 12.44,
kept to three figures as 12.4 bar, which gave Earth a chance of
0.01404. That is twice the
6.4 bar expected from legacy's `d⊕`, inside the 3 to 13 bar the plan
allowed. Refitted again with the stellar spectra of issue #655 (study
35), with the cloud albedo refitted on the table's Sun (0.296) and
Earth's argon (#694): the reference Earth then froze with 0.002058 bar
and thawed at 0.148885 bar, so `d⊕` = 0.1468 bar (0.146828) and `W` =
10.22, kept as 10.2 bar, which gave Earth a chance of 0.0140 (it
fell to 0.01168 under 12.4 bar). Refitted again with #705's cloud
albedo (0.322, fitted with ozone over the climate's own ground; the
reference Earth holds no O₂, so no ozone): it froze with 0.004206 bar
and thawed at 0.149970 bar, so `d⊕` = 0.1458 bar (0.145764) and `W` =
10.14, kept as 10.1 bar, which gave Earth a chance of 0.0141 (it
would be 0.01392 under 10.2 bar, inside the window too). Refitted again
with the N₂ and O₂ pairs of #703 (study 36): the reference Earth freezes
with 0.004071 bar and thaws at 0.144919 bar, so `d⊕` = 0.1408 bar
(0.140848) and `W` = 9.80, kept as 9.80 bar, which gave Earth a
chance of 0.0140 (it fell to 0.01359 under 10.1 bar, inside the window
too). Refitted again with the clouds' infrared emissivity of #705
(0.848, fitted on CERES's longwave cloud effect once ozone, methane and
N₂O absorb in the column, #704; after N₂'s condensation of #741): the
reference Earth freezes with 0.006910 bar and thaws at 0.148532 bar, so
`d⊕` = 0.1416 bar (0.141623) and `W` = 9.855, kept as 9.85 bar
(Earth's chance was 0.01408 under 9.80 bar, inside the window).
Refitted again once the climate kept its air in weights (#749): `d` and
`W` are CO₂ weights, and the column reads the CO₂'s partial pressure
from the whole air, which holds less CO₂ by moles than by weight (44.01
against Earth's 28.96 g/mol). The reference Earth freezes with 0.010605
bar of CO₂ by weight and thaws at 0.200121 bar, so `d⊕` = 0.1895 bar
(0.189516) and `W` = 13.19, kept as **13.2 bar** (Earth's chance was
0.01865 under 9.85 bar, out of the window, and is 0.01399 under 13.2
bar). The thermostat's 0.010605 bar by weight is a partial pressure of
6.82e-3 bar, against the 6.910e-3 bar the climate read before: the
weights moved the reading, not the climate.
Refitted again with the annual energy balance profile of #796: the
reference Earth freezes with 0.013241 bar of CO₂ by weight and thaws at
0.124819 bar, so `d⊕` = 0.1116 bar (0.111578) and `W` = 7.764, kept as
**7.76 bar** (Earth's chance was 0.00828 under 13.2 bar, out of the
window, and is 0.01401 under 7.76 bar). The profile makes the 288 K
Earth brighter, so its thermostat holds more CO₂ (0.013241 against
0.010605 bar), and its snowball leaves global ice at its own `T_cov`
(about 249 K, against the 254 K of the fixed `ICE_COVERED_TEMPERATURE`), so it thaws with less
CO₂. The tier-3 test `earth_snowballs_as_often_as_hoffman_dates`
holds Earth's chance in 0.013 to 0.016 on the full solve; a tier-1 test of `system::climate::snowball` holds the
arithmetic of the fit on the measured `d⊕` and `rate⊕`.
Not refitted for #851's layered ozone and cloud albedo (0.322 to
0.321, the albedo still lit by diffuse light): the reference Earth
freezes with 0.012919 bar and thaws at 0.123437 bar (`d⊕` = 0.110518
bar), which gives Earth a chance of 0.01388 under 7.76 bar, inside the
window (0.01384 before; 0.01317 under the branch's first refit, 0.326
with the albedo lit by the beam).
Not refitted for #877's ultraviolet and cloud albedo (0.321 to 0.317):
the reference Earth freezes with 0.010859 bar and thaws at 0.119655 bar
(`d⊕` = 0.108796 bar), a chance of 0.01366, inside the window.
Not refitted for #916's cloud emissivity (0.848 to 0.847, under the
settled upper atmosphere): the reference Earth freezes with 0.010908 bar
and thaws at 0.119710 bar (`d⊕` = 0.108803 bar), a chance of 0.01366,
inside the window.
Not refitted for #878's global-mean ozone shape and cloud emissivity
(0.847 to 0.845): the reference Earth freezes with 0.011007 bar and
thaws at 0.119768 bar (`d⊕` = 0.108761 bar), a chance of 0.01366,
inside the window.
Hoffman et al. quote Walker et al. 1981: "Even the present rate of
release would yield 1 bar of carbon dioxide in only 20 million years",
so 6.4 bar would be about 130 My of today's outgassing per temperate
phase, and 7.76 bar by weight about 155 My (in the chain Earth's air,
over its 0.746 bar of N₂ and 0.013 bar of argon, 7.76 bar of CO₂ by
weight is a partial pressure of 7.39 bar, `Weights::partial_pressures`,
derived; 13.2 bar was 260 My and 12.8 bar).
Searched and not found: a snowball frequency for another planet, and
the length of the Paleoproterozoic snowballs. Where no CO₂ thaws the
body, `thaw_bar` is infinite and the trace takes no non-finite value:
the chance 1 is recorded without it.

The states of the rewrite (`system::climate::branches`,
`timeline::ClimateState`): `Runaway` when the water ran away;
`Snowball` when the body is bistable, its draw falls under the chance,
and its frozen branch is frozen over with a thaw; `Frozen` for a body
with water, frozen over, which no CO₂ it can hold thaws: bistable with
no thaw, or, with plates, frozen on its only branch past the outer
edge; `Temperate` otherwise. The plates condition is legacy's (its
`frozen` note, `explain.rs`): without a carbonate thermostat no CO₂
builds up to a thaw, and the cold has another cause, so Titan, its
water ice under a methane sea, stays `Temperate`. "Frozen over" reads
the melting curve of the stable ice at the surface pressure
(`water::melting_temperature`), as `liquid` does, not legacy's
273.15 K (#671).

#### Calibration of `CH4_OPACITY` (issue #646, refit)

Retired by study 36 (issue #703, the user's decision of 2026-11-25):
HITRAN's N₂–N₂, N₂–CH₄ and CH₄–CH₄ pairs replace the grey opacity and
`CH4_SATURATION_BAR`, and settle the same column at 92.30 K (92.296 K
in the tier-1 test, now
`titans_pairs_hold_its_column_just_under_its_measured_surface`, which
allowed 1.4 K under the measurement for the N₂–H₂ pairs, methane's lines
and the haze's infrared the column lacked; 1.9 K since issue #741, 1.5 K
since issue #750, 5.6 K since issue #744, 5.0 K since issue #1402,
6.9 K since issue #1451, 5.7 K since issue #720, see above). The record of the
fit follows.

Target: Titan's surface, 93.65 ± 0.25 K at 1467 hPa (Fulchignoni et
al. 2005), on the sourced column of `radiation::test_points` (1.467
bar, 5.65 % methane, effective temperature 82 K), with the new methane
curve and the anti-greenhouse of `CH4_NEAR_IR_HALF_BAR` (0.0013 bar,
already refitted); McKay, Pollack & Courtin 1991's 82 K + 21 K − 9 K
make the same 94 K. Method: bisect the opacity until that column
gives 93.65 K, three figures; a tier-1 test holds the column at
93.65 ± 0.25 K, and the generated Titan through the chain is a
validation (94 ± 8 K), no longer the target.

Result: 15.1, from 13.4. The bisection, on the column through
`balance::surface_temperature`: 13.4 gave 91.24 K, 16 gave 94.83 K,
14.7 gave 93.06 K, 15.35 gave 93.95 K, 15.0 gave 93.47 K, 15.2 gave
93.74 K, 15.1 gives 93.60 K (15.13 and 15.14 bracket 93.65 K at the
fourth figure). `titans_column_sits_at_its_measured_surface` (tier 1)
held it. Searched and not found: a grey or band opacity of Titan's
collision-induced greenhouse usable as one number; HITRAN's N₂–N₂ and
N₂–CH₄ CIA tables would replace the fit, and were not extracted.

#### A climate with no fixed point (#729)

Just past a methane Earth's outer edge the albedo's fixed point has no
solution. At 1.44 AU, from its warm start, the climate jumps between
three states: the thermostat (288 K, 15.2 bar of CO₂), the warm balance
at the maximum greenhouse (277 K, 15.8 bar) and a collapse (188 K,
0.57 bar). The CO₂ of a warm climate raises the albedo it derives (its
Rayleigh scattering) past the light at which its CO₂ frosts out; the
collapsed climate derives a lower albedo, which brings the CO₂ back.
The collapse is a jump in the light: from the maximum greenhouse its
fixed point either stops at a warm balance or falls to the cold one.
Legacy's step (the secant of #593, between half the way and the whole
way to the albedo derived) kept the full step inside that cycle, so the
fixed point ran to `ALBEDO_ITERATIONS` and kept whichever climate its
last step landed on.

The rewrite keeps the bracket the fixed point has once its push turns
back: the last albedo that pushes up and the last that pushes down. Each
further step goes to the zero of the push between them by the Illinois
rule (Dowell and Jarratt 1971, as `regula_falsi` applies it). The
bracket is kept only while its ends push towards each other: one whose
ends push apart holds an unstable state of a bistable body, which the
plain step leaves as before. Where a fixed point exists inside the
bracket, the push reaches it by those steps; a fixed point that never
brackets takes the same steps as legacy, to the last bit (Earth and
Titan, measured). Where the bracket narrows to `ALBEDO_BRACKET` in both
the albedo and the emissivity without the temperature settling, the
climate has a
jump and no fixed point: it is stored on its colder side, the one a
cooling planet reaches, with `converged: false` and the cause node
`planet.climate.cycles` true (decided with the user, 2026-11-26, after
study 25: the study does not cover it). A bracket that attracts can
still hold three roots, the two stable branches of a bistable body and
the unstable one between them, and its steps can stop on the middle
one: since #703's first pull request a root is kept only where it
attracts, and an unstable
one is left from its cold side (see the nitrogen sweep above and
[nitrogen-phases.md](nitrogen-phases.md)).

**Departure.** Kadoya and Tajika 2014, Menou 2015 and Haqq-Misra et al.
2016 find limit cycles in time near the outer edge: the carbonate-silicate
cycle at low outgassing swings a planet between a warm and a glaciated
state over millions of years. A solver with no fixed point is the static
analogue of those limit cycles, not the same thing. A climate that
spends part of its time on each side has a time-averaged state that a
future law would rest on these papers for. The rewrite draws no share
of time: the cold side and the `cycles` flag say that no stable warm
state is claimed. The edge of a methane Earth moves from 1.4443 to
1.4355 AU with it (measured, `one_greenhouse_search_on_a_condensing_air`;
1.4365 AU since #734), and that test went from 833 s to 74 s (release).
Since methane's grey stand-in is retired (#703) its edge was 1.2588 AU
and the orbits with no fixed point ran from 1.268 to 1.277 AU (probed
every 0.001 AU); the tier-3 test
`a_climate_with_no_fixed_point_stops_on_its_cold_side` moved from 1.44
to 1.272 AU, where the climate cycled for 16 steps and was stored at
227.17 K with 8.01 bar of CO₂ under the plain collapse, then for 17
steps at 232.79 K with 9.91 bar under the collapse of #743. Since CO₂'s
phase step was split (#746) the edge is 1.2534 AU and the orbits with
no fixed point run from 1.261 to 1.267 AU (1.260 settles at its maximum
greenhouse, 1.268 frozen); 1.272 AU now converges (227.31 K, 8.05 bar),
so the test moved to 1.264 AU, where the climate cycles for 21 steps
and is stored at 231.65 K with 9.50 bar. With methane's and ozone's
lines (#704) and the clouds' emissivity of #705 the edge is 1.2720 AU
and the orbits with no fixed point run from 1.280 to 1.285 AU (from
1.268 to 1.272 AU it settles warm and unregulated, from 1.273 to
1.279 AU and from 1.286 AU frozen; the band was swept before #741 and
before the emissivity, which leave the edge and the cycling at 1.282 AU
as they were); the test moved to 1.282 AU, where the climate cycles for
19 steps and is stored at 234.08 K with 10.39 bar (233.92 K and
10.33 bar under the collapse's step rules of 2026-11-27, #756).
Once the climate keeps its air in weights (#749), Titan's 2.11 bar of
methane by weight is 35 % of the moles of the methane Earth's air at
its edge (0.746 bar of N₂, 0.013 of Ar and 9.50 of CO₂ by weight
beside it), a partial pressure of 4.35 bar, where read as a partial
pressure it was 17 % of that air's pressure (derived), and the edge
moves to 1.3276 AU: the thermostat holds 288 K to
1.311 AU, the climate settles warm and unregulated to 1.327 AU, and
frozen beyond, with a jump at 1.333 AU (267.2 to 235.3 K). No orbit
cycles, probed every 0.005 AU from 1.20 to 1.50 AU and every 0.001 AU
from 1.305 to 1.352 AU (at 1.282 AU it now regulates at 288 K with
7.08 bar). Round a 3300 K star the same methane Earth cycles from
1.2950 to 1.3000 AU and at 1.3070 and 1.3080 AU (edge 1.3079 AU), but
on its regulated side, near 288 K: not the frozen, unregulated cold
side the test held. With no methane Earth to stand on, the tier-3 test
`a_climate_with_no_fixed_point_stops_on_its_cold_side` and its orbit
(`CYCLING_AU`) were deleted in #749. Since #767 the stopping rule is
held in tier 1 on a constructed climate instead: `settle`'s loop is
`albedo_fixed_point`, which reads a climate only through `AlbedoMap`
(the climate solved under an albedo and an emissivity, its temperature,
whether a thermostat holds it, the albedo and emissivity it derives,
and the radiative equilibrium of an albedo and emissivity), and the test of the same name drives it with a climate that
jumps at a radiative equilibrium of 274.4 K, warm above and deriving an
albedo of 0.31, collapsed below and deriving 0.29, a swing of 0.02 as
on the methane Earth past its edge. Started warm, the loop swings
across the jump, its bracket closes on it, and it stops after 14 steps
on the collapsed side, `cycles` and not settled (the test's bound is
the old 40 steps). A smooth climate in the same loop settles.

#### A collapse from the fold (#731)

A climate past its maximum greenhouse collapses from the CO₂ of that
maximum: the CO₂ frosts out, step by step, until the air keeps what its
surface allows. Its gap `g(c) = c − φ(c)` (the CO₂ of the air less what
its surface keeps) was about zero there on a methane Earth's edge
search (measured before #734): its maximum greenhouse sat at the fold
that ends the warm branch. Below it `φ`
grows with `c`, so the plain step `c ← φ(c)` falls onto the largest
balance below the start without passing it. From the fold it crawls: on
a methane Earth near its outer edge `g` starts at 0.002 to 0.006 bar
and grows by about a tenth a step, so the collapse took up to 58
climates before falling to the cold balance (0.57 bar, 188 K).

The rewrite keeps the plain step as its shortest and lets each step
grow to at most twice the last. While `g` rises or stays flat, a step
is also at most `COLLAPSE_STEP` of the CO₂ (0.05, 0.85 bar at 17 bar).
Once `g` falls by more than its noise, the step goes to the zero of the
secant through the last two points, with no cap but twice the last
step; a fall within the noise is a jitter of the solve and keeps the
rising rule, so that it cannot lengthen a step past the cap. Where `g` falls
below minus its noise, the step has passed a balance: the search
brackets it and closes in by the Illinois rule. A warm balance narrower
than a rising step, or hidden before the secant's zero, can be stepped
over; the plain step finds every one (tier 1, synthetic collapses in
the measured shape).

A long step can also cross part of a warm balance (a pocket of `g`
below zero) and land next to its lower root, the unstable one, where
`g` falls with the CO₂: within the noise above it, or within the
tolerance below it. The search would stop there, on a balance that the
plain step never reaches and that a cooling planet cannot hold (#755).
Since 2026-11-27, a stop reached by a longer step than the plain one,
or inside the bracket, costs one more climate just above it, where the
secant from the stop to the point above it reaches five times the noise
(`POCKET_PROBE_NOISES`), at least `COLLAPSE_TOLERANCE` of the CO₂ above
the stop and at most halfway to that point: if `g` there is below minus
its noise, the stop sits under a pocket, and the search closes in on the
pocket's upper root, the plain step's balance. On 4287 synthetic pockets
deeper than twice the noise, cut into the traced 3300 K gap with `φ`
growing with the CO₂, the stops on an unstable root went from 26 to
none, for one more evaluation a collapse on average (19.8 to 20.8); at
1.5, 2, 3 and 8 noises they are 5, 3, 1 and 0. On the climates
of the heavy climate tests (1601 stops traced on main 6fc12ab7) no stop
sat on an unstable root, and on main 22e37f31 the check never fires
there: those climates do not change.

Until 2026-11-27 every step was capped at 0.005 of the CO₂. Round cool
stars that made the thaw search of a methane Earth near its outer edge
slow (#731, main a97c1ca1): a frozen climate collapses its CO₂ again
at every albedo step, and its gap is a single hump, from about zero to
0.3 to 3 bar and back down to its root over 12 to 44 bar of CO₂. The
cap kept the rise short and the secant short of the root, up to 45
(3300 K) and 85 (4500 K) evaluations of about 33 ms per collapse, and a solve took 261 to 276 s
at 4500 K (1.2828 AU) and 45 to 79 s at 3300 K (1.32 to 1.37 AU). On the
traced gaps the two rules take 22 instead of 83 evaluations at 4500 K
and 22 instead of 44 at 3300 K (simulated). Accepting that a narrow warm
balance can be stepped over was the user's decision on 2026-11-27. The
frozen climates of those solves (pinned as `COOL_FROZEN` in
`collapse_step_is_converged` until #767, placed at run time since) were
held against half the step, which
moves the rising cap, and against the plain step, which finds every
root and so holds the falling rule too (measured then):

| Frozen climate | Step rules | Half the step | Plain step | Old step (0.005) |
| --- | --- | --- | --- | --- |
| 4500 K, 19.03 bar | 223.5344 K | 223.4506 K | 223.5353 K | 223.461 K |
| 4500 K, 19.62 bar, cycles | 222.6553 K | 222.6540 K | 222.6571 K | 222.621 K |
| 3300 K, 45.9 bar | 204.7439 K | 204.7578 K | 204.7436 K | 204.758 K |

The rules stay within 0.002 K of the plain step, closer than the old
step did (0.07 K at 19.03 bar). The old step's column was measured with
probes on main a97c1ca1 (#731).

With methane's lines (#704) and the clouds' infrared emissivity (#705)
those three climates thaw (308.6, 309.8 and 381.4 K), and a methane
Earth round a 4500 K star is no longer bistable up to its outer edge
(1.3315 AU; its solves take under 6 s). Round a 3300 K star (edge
1.4147 AU) it is bistable from about 0.94 of its edge, and its solves
still take 42 to 80 s (release) at 0.94 to 0.98 of it. The test holds
frozen climates there, at the geometric mean of the CO₂ each froze with
and the most its thaw search leaves frozen:

| Frozen climate | Step rules | Half the step | Plain step |
| --- | --- | --- | --- |
| 3300 K, 1.3298 AU, 18.27 bar | 215.7167 K | 215.7130 K | 215.7292 K |
| 3300 K, 1.3581 AU, 27.96 bar | 210.3725 K | 210.3725 K | 210.4052 K |
| 3300 K, 1.3864 AU, 39.31 bar | 205.4620 K | 205.4620 K | 205.4657 K |

Since the climate keeps its air in weights (#749) the 3300 K methane
Earth's edge is 1.3079 AU, and it is bistable only within 0.5 % of it
(from 1.3030 to 1.3080 AU, probed every 0.001 AU; the solves at 0.94,
0.96 and 0.98 of the edge are temperate with no frozen branch). The
test holds its bistable orbits that settle, at the same geometric
mean: 1.3030 AU and 31.39 bar, 1.3050 AU and 32.24 bar, 1.3060 AU and
32.50 bar (by weight):

| Frozen climate | Step rules | Half the step | Plain step |
| --- | --- | --- | --- |
| 3300 K, 1.3030 AU, 31.39 bar | 251.8200 K | 251.8036 K | 251.8756 K |
| 3300 K, 1.3050 AU, 32.24 bar | 250.1125 K | 250.1121 K | 250.1172 K |
| 3300 K, 1.3060 AU, 32.50 bar | 248.9588 K | 248.9567 K | 249.0257 K |

Before #749, at the most CO₂ each thaw search leaves frozen, within 0.004 bar of its
thaw, the branch flipped with the step: at 1.3298 AU and 20.9095 bar the
rules land frozen (215.73 K) and the plain step warm (316.14 K); at
1.3864 AU and 51.2841 bar the rules frozen (205.47 K) and half the step
warm (384.96 K). The frozen branch a snowball is stored on sits at that
CO₂.

Since #1023 the balances a collapse solves are held to 0.001 K
(`COLLAPSE_BALANCE_TOLERANCE`) instead of the solver's 0.01 K. Near a
frozen collapse's root the gap rises by only about 0.07 bar per bar of
CO₂, and a balance off by its tolerance moves what the surface keeps by
its noise (about 0.008 bar at 0.01 K): the root spread over about
0.1 bar, 0.2 K of surface, past `ALBEDO_TOLERANCE_K`. Under #989's
shortwave a frozen climate round the 3300 K star (1.30665 AU) came out
0.28 K under the plain step's; at 0.001 K, 0.054 K. On main e652e7cf
the test's frozen climates were 0.035, 0.000 and 0.009 K from the plain
step, and with the finer collapse 0.001, 0.004 and 0.000 K (their orbits
and CO₂ move with it: the thaw search runs the same collapses).

Calibration of `COLLAPSE_BALANCE_TOLERANCE`: searched and not found, a
published tolerance for the root of a condensing atmosphere's collapse;
it is a numerical setting of this solver. It was set from the spread
above (the root held within `ALBEDO_TOLERANCE_K` needs about 0.005 K,
0.001 K leaves a factor of 5) and the measurements on #989's branch,
and decided by the user on 2026-12-06 (#1023). It is held at a tenth
of it in tier 3 (`collapse_step_is_converged`).

Before #703's pairs, at
half the step the methane Earth's climates at 1.42875, 1.4355 and
1.44 AU, around its outer edge, did not move (tier 3,
`collapse_step_is_converged`). With the pairs and the split phase step
of #746 the edge is 1.2534 AU and the test held 1.25, 1.2534 and
1.264 AU (`STEP_ORBITS`, a fixed list until #767 placed the orbits at
run time); each moved under `ALBEDO_TOLERANCE_K` at half
the step (at 1.264 AU, 231.5440 against 231.5523 K with the rules of
2026-11-27; 231.6489 against 231.6492 K before them). That cycling
climate moved by 0.105 K with the rules (231.6489 to 231.5440 K), the
size of the step's effect on a cycle's cold side measured below. Since
#704 and #705 the edge is 1.2720 AU and the test holds 1.265, 1.272 and
1.282 AU, and at half the step 288.0001, 283.8828 and 233.9173 K
become 288.0001, 283.8828 and 233.9140 K (under the step rules of
2026-11-27). Since #749 the edge is 1.3276 AU and no orbit past it
cycles: the test holds 1.321, 1.3276 and 1.333 AU, the last where the
climate falls onto its frozen branch in the most albedo steps (7):

| Orbit | Step rules | Half the step | CO₂ by weight |
| --- | --- | --- | --- |
| 1.321 AU | 280.0386 K | 280.0386 K | 9.8338 bar |
| 1.3276 AU | 273.4592 K | 273.4592 K | 9.4980 bar |
| 1.333 AU | 235.2849 K | 235.2849 K | 9.2392 bar |

Since #767 the test places its orbits at run time instead of pinning
them, so that a climate PR no longer re-probes them: round the Sun it
bisects the methane Earth's edge and holds 0.995 of it, the edge, and
the first orbit past it, by steps of 0.001 AU, whose climate is
ice-covered (its profile's ice global, under its own `T_cov` since
#796; under `ICE_COVERED_TEMPERATURE`, about 254 K, before), the jump
onto the frozen branch; round a 3300 K star it bisects the edge and
scans down from it by 0.001 AU for the first three bistable orbits
with a thaw whose icy start settles frozen at the geometric mean above.
It prints each orbit its scans read (temperature, whether it cycles,
whether it is bistable or never thaws), and an absent feature (no
ice-covered orbit, no bistable orbit within 0.03 AU) is printed rather
than failed. The two other convergence tests #767 names stay as they
were: `collapse_tolerance_is_converged` holds an Earth at 1.6 AU and
`thaw_steps_is_converged` an Earth at 1 AU, far from any methane
Earth's edge, so no climate PR has had to move them. On main
85c92921 it places:

| Placed climate | Step rules | Half the step | Plain step |
| --- | --- | --- | --- |
| Sun, 1.3210 AU (0.995 of the edge) | 280.0400 K | 280.0400 K | |
| Sun, 1.3276 AU (the edge) | 273.4178 K | 273.4178 K | |
| Sun, 1.3336 AU (ice-covered) | 235.2033 K | 235.2033 K | |
| 3300 K, 1.3079 AU, 33.64 bar | 247.2523 K | 247.2523 K | 247.2849 K |
| 3300 K, 1.3069 AU, 32.78 bar | 247.9740 K | 247.9740 K | 248.0264 K |
| 3300 K, 1.3059 AU, 32.41 bar | 249.0429 K | 249.0433 K | 249.0673 K |

The 3300 K edge is 1.3079 AU, as #749 measured; its warm climate cycles
at 1.3069 AU on its regulated side, which the test prints. The test
takes 483 s in release against 150 s with pinned orbits: the two edge
bisections cost the difference.

Measured on 2026-11-26 at the old
`COLLAPSE_STEP` (0.005), half, a quarter and the plain step, the
climates just past the edge stay within:

- 0.11 K at 1.268 AU, a converged climate (230.92 to 231.03 K, 9.25 to
  9.28 bar of CO₂);
- 0.08 K at 1.264 AU, 0.22 K at 1.266 AU and 0.33 K at 1.262 AU, on the
  cold side where a cycling climate is stored (231.39 to 231.77 K, 9.41
  to 9.54 bar): where a climate cycles, the step can change where the
  cycle stops, by a few tenths of a kelvin.

Before #747 they moved by up to 5.6 K (9.26 to 11.42 bar at 1.268 AU),
and before #746 they landed on 9.91 or 8.00 bar. The cause was the cap
on a collapse's steps, not the step: just past the edge the CO₂ falls
from 14.2 to about 9.3 bar on a flat gap and needs up to 207 plain
steps, and stopped at 100 the collapse kept a climate that depended on
the step. `COLLAPSE_ITERATIONS` is 300 since #747, and a collapse
stopped at it is not converged.

The gap's noise is how much `φ` moves within the temperature tolerance
of the collapse's balances, `φ(T + COLLAPSE_BALANCE_TOLERANCE) − φ(T)`
(`TOLERANCE_K` until #1023): 0.005 bar at 248 K and 17 bar at 0.01 K,
the size of the oscillation measured at the fold. Legacy
stopped wherever `g` fell under `COLLAPSE_TOLERANCE`, and at the fold
that happened on its noise: whether a collapse stayed warm (248 K, at
the fold) or fell cold depended on the solver's last digits. The
rewrite counts a balance only once `g` has risen above its noise since
the start: a zero within the noise is not a balance, and the collapse
steps on. A collapse whose air already holds at its start does not
step at all, as in legacy. This follows the decision of #729 (at a
discontinuity, the cold side; decided with the user, 2026-11-26). Before
#734, on the methane Earth's edge search, 28 of 280 collapses that
legacy stopped warm on noise fell cold, and the search went from 74 s to
59 s (release), its crawls from the fold gone. Before #703's pairs, and
since #734, the maximum
greenhouse sits on the fold less often: 12 of 272 collapses (from 16.14
and 16.23 bar, about 247 K) fall cold, at 16 to 18 climates each where
the stops on noise took 2 to 6; the others keep their balance within
0.001 K. The outer edge stayed at 1.4365 AU, and
`one_greenhouse_search_on_a_condensing_air` took 40 s against 37 s
with the plain step (these figures date from before #703's pairs, which
moved the edge to 1.2588 AU; not measured again): the rule costs that,
for a result that no longer
depends on the solver's last digits. Within the noise the steps stay
at least the noise, and inside a bracket a point below the balance
within its noise ends the search: the balances' tolerance (0.001 K
since #1023, 0.01 K before) lets the gap jump across a balance by up to
that much.

A collapse can also run out of steps. With #703's pairs, a methane
Earth just past its outer edge collapses from 14.2 to about 9.3 bar
with a gap of only 0.02 to 0.09 bar all the way: the step is about the
gap, and the collapse needed up to 91 climates at the old
`COLLAPSE_STEP` (0.005), 140 at half of it and 207 with the plain step (measured at 1.25 to
1.268 AU). Legacy's cap of 100 cut the half step short, and the
climate it kept depended on the step (232.36 K against 230.96 K at
1.268 AU); with the cap lifted the step is converged (230.92 to
231.03 K at every step). The cap is now 300, and a collapse that stops
at it no longer passes for a settled one: the climate it belongs to is
stored not converged (`planet.climate.converged` false), and
`collapse_step_is_converged` fails on it. Crossing that flat gap in
fewer climates is left to a search of its own.

#### A thaw search that meets a cycle (#731)

The thaw search bisects `ln CO₂` between the CO₂ the temperate branch
froze with and its maximum greenhouse, from an icy start at each CO₂
(13 steps, `THAW_STEPS`). Between the CO₂ where that start settles
frozen and the CO₂ where it thaws, a methane Earth near its outer edge
round a 4500 K star has a band where the start has no fixed point and
cycles: at 1.2828 AU (0.9 of the way from its runaway orbit to its
edge) it stays frozen up to about 19.40 bar, cycles from there to
19.64 bar, and thaws at 19.647 bar (measured on main f6462ba2,
release, with probes on each call of the search, 4 rayon threads, on a
loaded shared machine: the times below compare runs of that setup, and
#731's figures, 4 cycling calls and a 110 s solve, came from another
run of it).
Legacy's bisection, which the rewrite kept until 2026-11-27, counted a
cycling start as frozen, since it is stored on its cold side (#729): it
converged on the top of the band, spent 6 of its 13 calls there at 19
to 22 albedo steps each (99 of 138 s), and stored the snowball as a
cycle's cold side (222.578 K, `cycles` true), with a thaw at 19.6473
bar and a snowball chance of 0.1099.

A snowball whose CO₂ has entered the band has no frozen balance left:
its climate swings to the warm side, the static analogue of the limit
cycles of Kadoya and Tajika 2014 and Menou 2015. The thaw is therefore
where the band starts, and since 2026-11-27 (decided with the user,
#731) the search stops at its first cycling call: that CO₂ is the
thaw, and the last CO₂ that stayed frozen is the snowball's. On that
methane Earth the thaw goes to 19.4984 bar (−0.76 %), the chance to
0.0979, and the snowball is a frozen balance (223.102 K at 19.3409 bar,
`cycles` false); the search takes about 56 s instead of 138 s. The
bottom of the band is then known only within the bracket the search
had reached when it met the band (19.34 to 19.50 bar here, 0.8 %), not
within `THAW_STEPS`: continuing the search with a cycle counted as
thawed would place it within 0.013 % (19.3974 bar) but costs as much as
before (130 s), the frozen calls just under the band taking 11 to 13
albedo steps each. An icy start that cycles at the frozen CO₂ or at the
maximum greenhouse counts as thawed too. Round the Sun (1.25, 1.2534
and 1.264 AU) and round a 3300 K star (1.3231, 1.3586 and 1.3657 AU),
no call of the search cycles, and the plain Earth's never does (#731):
those climates do not change. The tier-3 test
`a_snowball_thaws_where_its_icy_start_starts_cycling` held the 4500 K
case until methane's lines (#704, merged with #759 on 2026-11-27):
with them that methane Earth is no longer bistable up to its edge
(1.3315 AU), and round a 3300 K star (edge 1.4147 AU) no search from
0.94 to 0.99 of the edge meets a cycling icy start (1.3298, 1.344,
1.3581 and 1.3864 AU thaw at 20.9125, 29.5120, 37.5607 and
51.2875 bar on a warm icy start; 1.393, 1.3975 and 1.4006 AU stay
frozen to the maximum greenhouse). No cycling thaw was found to hold,
so the test was dropped; the ends of the search stay tested in tier 1.
`collapse_step_is_converged` checks that the collapse's step does not
flip its frozen climates between settling and cycling.

The search starts from the frozen CO₂, or from `THAW_FLOOR` (1e-12) of
the maximum greenhouse where the temperate branch froze with less (no
CO₂, or the thermostat's trace). Since #758 the icy start at that floor
is read too, since the bisection holds only if its low end stays frozen:
if it does not, the floor is the thaw. At that share the CO₂ has no
measurable greenhouse, so it is a guard: none of the 34 searches of the
heavy climate tests, nor an Earth from 0.80 to 1.00 AU, starts from the
floor (main 6fc12ab7).

#### Solver constants (rule of #648)

A guard (a cap on steps, a search range, a start or a damping that
does not change the converged result) is a `Definition:`; a
discretisation is a `Calibration:` held by a convergence test.

| Constant | Value | Label | Held by | Tier |
| --- | --- | --- | --- | --- |
| `TOLERANCE_K` | 0.01 K | Calibration | the reference climates at a tenth of it move under 0.01 K (`the_fixed_points_are_converged`) | 1 |
| `CONDENSE_TOLERANCE` (legacy `BRACKET_TOLERANCE_K`, `TOLERANCE_K` / 100, until #793) | `TOLERANCE_K` | Calibration | Mars, a Triton-like body and Titan at a tenth of it move under 0.01 K (`the_fixed_points_are_converged`, `titans_fixed_point_is_converged`) | 1, Titan 3 |
| `ITERATIONS` | 60 | Definition | the reference solves stop by tolerance under it | 1 |
| `SCAN_RATIO` | 1.03 | Calibration | at 1.01 the same first balance, Earth and a sweep across `S_rg` | 3 |
| `RUNAWAY_PROBE_K` | 380 K | Definition | the wet balance agrees with and without the probe | 1 |
| `PLATEAU_SURFACES_K` | 500 to 640 K by 20 K | Calibration | every 10 K and to 700 K, the plateau moves under 0.5 W/m² | 3 |
| `COLLAPSE_ITERATIONS` | 300 | Definition | a collapsing Earth at 1.6 AU settles under it (tier 1); a methane Earth just past its outer edge with #703's pairs needs up to 207 steps, plain; a collapse stopped at it leaves its climate not converged | 1, 3 |
| `COLLAPSE_TOLERANCE` | 1e-4 | Calibration | at 1e-5 the temperature moves under 0.01 K | 3 |
| `COLLAPSE_STEP` | 0.05 of the CO₂, while the gap rises (0.005 for every step before 2026-11-27) | Calibration | at 0.025, and against the plain step for the falling rule, a methane Earth's climates around its edge round the Sun and its frozen climates round a 3300 K star, placed at run time since #767, move by at most 0.06 K; earlier, frozen climates round 4500 and 3300 K stars moved by at most 0.084 K (#731); at the old 0.0025 its climates at 1.42875, 1.4355 and 1.44 AU did not move before #703's pairs; since them and #746, 1.25, 1.2534 and 1.264 AU do not move, and from 1.262 to 1.268 AU full, half, quarter and plain steps stay within 0.11 K on a converged climate and 0.33 K on a cycle's cold side (5.6 K before the cap of #747) | 3 |
| `COLLAPSE_BALANCE_TOLERANCE` | 0.001 K (`TOLERANCE_K` before #1023) | Calibration | at 0.0001 K a methane Earth's frozen climates round a 3300 K star move under `ALBEDO_TOLERANCE_K` (`collapse_step_is_converged`) | 3 |
| `POCKET_PROBE_NOISES` | 5 noises | Calibration | the synthetic pockets of #755: 5, 3, 1, 0 and 0 stops on an unstable root at 1.5, 2, 3, 5 and 8 noises, 26 unchecked; a stop on a stable root does not fire it | 1 |
| `POCKET_PROBE_REACH` | 0.5 of the way to the point above | Definition | the probe stays inside the bracket | 1 |
| `PHASE_BAND` | 1 K | Calibration | Titan-like and Triton-like sweeps settle across their points | 3 |
| `THAW_FLOOR` | 1e-12 of the maximum greenhouse | Definition | keeps `ln CO₂` finite; the icy start is read there when the search starts from it (#758) | 1 |
| `THAW_STEPS` | 13 | Calibration | at 16 steps Earth's thaw CO₂ moves under 0.1 % (measured: +0.165 % at 12 steps, +0.063 % at 13, 0.180932, 0.180748 and 0.180634 bar at 12, 13 and 16); fewer steps run when the search meets a cycling icy start (#731) | 3 |
| `ALBEDO_ITERATIONS` | 200 | Definition | the reference climates settle under it | 1 |
| `ALBEDO_TOLERANCE_K` | 0.1 K | Calibration | at 0.01 K the reference climates move under 0.1 K (`the_fixed_points_are_converged`) | 1 |
| `ALBEDO_DAMPING` | 0.5 | Definition | at 0.25 the converged climates agree | 3 |
| `ALBEDO_BRACKET` | 1e-6 in albedo | Definition | a cycling climate stopped on its cold side within 40 steps (#729), on a constructed climate since #767 (14 steps) | 1 |
| `CONDENSE_ITERATIONS` | 100 | Definition | Titan and Triton settle under it (`titans_fixed_point_settles`, `the_fixed_points_are_converged`) | 1 |
| `THERMOSTAT_TOLERANCE` | 1e-3 in ln CO₂ | Calibration | at 1e-4 Earth moves under 0.01 K (`the_thermostat_tolerance_is_converged`) | 1 |
| `GREENHOUSE_DECADES` | 4 | Definition | the reference maxima lie inside the range (`the_maximum_greenhouse_lies_inside_its_range`) | 1 |
| `GREENHOUSE_STEPS` | 18 | Calibration | at 30 steps the outer edge moves under 0.001 AU | 3 |
| `RCE_PASS_CAP` | 30 | Calibration | the slowest of 722 loops that settle takes 23 passes (Wiki study 83; 23 of 807 in study 49 § 8); Titan settles under it (`titan_has_its_seas`) | 1 |
| `RCE_PROFILE_TOLERANCE_K` | 0.05 K, the floor of each level's stop | Calibration | the loop probe's stop (study 46 § 9); study 49 § 6: without it the deep levels bind at 2.7e-3 K | 3 |

The study's criterion for `THERMOSTAT_TOLERANCE` also asked that Earth's
CO₂ move under 0.1 % at a tenth of it. The test holds the temperature
only (under 0.01 K); the tolerance is itself 1e-3 in `ln CO₂`, so the
criterion on the CO₂ is the tolerance's own definition, and the
temperature is what the test can show.

#### The wet balance seeded with the last one (#793)

The wet balance (`wet::first_balance`) scans from the grey body of the
dry air up to the first surface temperature that sends out what it
absorbs, by steps of at most `SCAN_RATIO`. A climate solves it again and
again for airs that differ little (the condensation loop, the albedo's
fixed point), and on Titan the scan spent about 7 of its 12 evaluations
climbing from about 75 K to the same root near 92 K. Since #793 the body
keeps the last balance it found in its fixed point (it forgets it when
a fixed point starts, so a seed comes from the same branch and CO₂),
and the next search tries it first:

- at or above zero at the seed and below zero one `TOLERANCE` under it,
  the seed is the balance, bit for bit (the upper end of a bracket of
  the tolerance's width, what the root search returns);
- at or above zero there too and below zero one scan step under it
  (`seed / SCAN_RATIO`), the root search solves that bracket;
- otherwise, below zero at the seed included, the scan starts from the
  grey body.

The seed never climbs from where it lands: a seed between two balances
would climb to the warmer one, and a stale seed could climb to water's
critical point and lose a balance that exists. The scan's rule is the
first crossing on its steps from the grey body. The seed checks no
point between the grey body and its bracket, so it finds the scan's
balance unless the excess also crosses zero below that bracket: a
colder balance, wider than a scan step, under one the seed brackets.
That is the departure the seed accepts for its speed: on Titan's settle
the evaluations of the climate's excess fall from 505 to 193, with the
condensation's tolerance below
(`a_seeded_balance_finds_the_scans_first_balance` holds the rule on a
synthetic excess with two balances, seeds between them included).

The condensation loop's own search (`settle::under_light`) stops at
`CONDENSE_TOLERANCE`, the climate solver's `TOLERANCE`, since #793: each of its
points solves a climate good only to that tolerance, and legacy's
hundredth of it made Titan's search land 6 or 7 times on the same
0.01 K, each on an air a few bits apart that missed the column cache.
With the seed, Titan's settle solved 30 climates instead of 42 and
computed 196 columns instead of 464, as measured at #793.

#### Calibration of `CONDENSE_TOLERANCE` (#793)

`CONDENSE_TOLERANCE` is the width under which the condensation loop's
root search (`settle::under_light`) stops, set to the climate solver's
`TOLERANCE`, 0.01 K. Searched and not found: a source for the
tolerance of a nested root search. Study 25 ("Solver constants") found
none for `TOLERANCE` either: a numerical tolerance is the solver's
choice, held by a convergence test. It is fitted to the
inner solve: each point of the search solves a climate good to
`TOLERANCE`, so the search's excess `t − T(air(t))` is known to about
that width, and legacy's 1e-4 K (`BRACKET_TOLERANCE_K`) split
temperatures the inner solves do not tell apart. It is held by the
tests `the_fixed_points_are_converged` (tier 1) and
`titans_fixed_point_is_converged` (tier 3): at a tenth of it, 1e-3 K, Mars, a
Triton-like body and Titan move under 0.01 K. Measured against
legacy's 1e-4 K on Titan's settle, with the seed: the same temperature
to the bit.

#### Tidally locked rotators (issues #672 and #675)

The solver takes a "locked" flag with the obliquity. A locked rotator
receives `4μ` of the mean light on its day side, `μ` the cosine of the
angle from the substellar point (Lambert's law, normalised to a global
mean of 1), none at night; its ice forms from the antistellar point,
so an ice area share `a` receives `max(0, 2a − 1)²` of the light
(`Definition:`, derived). Its lava test reads the substellar
temperature of Kite et al. 2016 (arXiv:1606.06740, eq. 1, read):
`T_ss = T⋆ (1 − α)^¼ √(r⋆/2a) 4^¼`, `√2` times the equilibrium
temperature under the same albedo (derived), against 1673 K, with the
body's own albedo (Kite et al. assume 0.1). A fast rotator keeps the
zonal weighting and the mean. Searched and not found: a rotation
period past which a non-locked rotator should leave the zonal form.
Showman et al. 2013 (arXiv:1306.2418, § 2) put "Ro≳1 everywhere when
the rotation period exceeds ∼10 Earth days"; Yang et al. 2014
(arXiv:1404.4992) find rotators of about 100 days or more behave like
locked ones through their clouds; Way et al. 2016 (abstract) a
habitable Venus under a rotation "slower than about 16 Earth days".
These are circulation results; the insolation averaged over whole
solar days is zonal for any non-locked rotator, so the flag is
"locked" only.

#### Test air and Solar System bounds

- **Mars**: "6.36 mb at mean radius (variable from 4.0 to 8.7 mb
  depending on season)", 95.1 % CO₂, 2.59 % N₂, 0.16 % O₂ (NASA Mars
  fact sheet, read, May 2025), imposed in the test (CO₂ 6.05 mbar, N₂
  0.165 mbar, O₂ 0.010 mbar, derived), with its argon, 1.93 % by volume
  (Mahaffy et al. 2013), 0.123 mbar: partial pressures, which the test
  turns into the weights the climate reads (`PartialPressures::weights`,
  issue #749; the *Argon (study 29)* section's 0.11 mbar is that argon's
  weight).
  Legacy's `MARS_CO2_FACTOR` is not ported. The fact sheet gives "Average
  temperature: ~214 K"; no source for the legacy 210 K was found (it is
  Mars's equilibrium temperature), so the bound is 214 ± 5 K, `Source:`
  the fact sheet (decided with the user on 2026-11-24).
- **Earth** 288 K (fact sheet), **Titan** 93.65 ± 0.25 K (Fulchignoni
  et al. 2005), **Venus** Bond albedo 0.76 ± 0.05 (NASA Venus fact sheet) and no
  liquid, held in tier 1. The model's own Venus (544.621 K with engines 8, #828, and 9, #851, 579.282 K before; the model's tier-3 output, the
  tier-3 `venus_prints_its_temperature` in release) is not a source and not
  a tier-2 pin: it stays a printed tier-3 number (#594).

#### The CO₂ storage line of icy bodies

An icy body, one whose water is a layer of its structure, keeps its CO₂
inside under `ICE_STORES_CO2_BELOW`, 150 K of equilibrium temperature
(`science::volatiles::ice_stores_co2`, strict `<`). **Calibration**,
declared with the user in #1328: the line of `METHANE_SURVIVES`
extended, no new measurement. It replaced the reducing-air fallback (a
second air solve kept when the climate left methane and a total pressure
over methane's triple-point pressure), whose giving the CO₂ back
changed those bodies by at most 0.06 K: see *Icy bodies keep their CO₂*.

#### Earth's longwave against CERES (study 32)

Study 32 of the
[Wiki](https://github.com/cyboooooorg/map-generator/wiki/32-longwave-against-ceres-audit)
(2026-11-25, issue #680) asked why the climate's column sends out
7 W/m² more than CERES's clear sky, and whether that makes the
reference Earth (285.82 K at 280 ppm in planet PR 2d-4) too cold. The details
and the measurements are in
[the radiative transfer page](radiative-transfer.md#where-it-departs-from-the-science);
for the climate:

- **The column's water is not too dry.** Without its clouds the column
  sends out 274.63 W/m² at 288 K and 280 ppm (274.72 before the phase
  step was split), under the 214.51 K skin of CERES's all-sky emission.
  With the gases it lacks (ozone 4 to 10 W/m², Schmidt et al. 2010 and
  Kiehl & Trenberth 1997; methane, N₂O and halocarbons 3.6 W/m², Hogan
  & Matricardi 2020), the CO₂ of CERES's years (1.75 W/m²) and the
  clear sky of a column model (Loeb et al. 2020's 265.9 W/m²), the
  like-for-like level is 275.5 to 282.9 W/m²: the column lies 0.85 W/m²
  under it, inside only the window widened by CERES's uncertainty
  (272.1 to 286.3 W/m²). On the 100 RFMIP reanalysis profiles the
  column is 1.0 to 1.9 W/m² darker than the mean of their own outgoing
  radiation with the same two gases. Moistening the upper air to bring
  the clear sky to 267.9 W/m² would hide the missing gases in the
  water, and is not recommended.
- **Its clouds are too dark in the infrared**: 33.38 W/m² of longwave
  effect at 288 K and 280 ppm (32.91 before the split) against CERES's
  25.7 (the same air without its clouds; Loeb et al. 2020) to 28.0 W/m²
  (cloud-free scenes), 5.4 to 7.7 W/m² too much. At 389 ppm the two errors cancel: the missing
  gases make the cloudy column send out about 7.6 W/m² too much, its
  clouds (32.98 W/m² at 389 ppm) 7.3 W/m² too little, and it sends out
  239.90 W/m² (240.46 before the split) against CERES's 240.1 W/m².
- **The cold reference Earth** is then not the longwave's doing. Its
  Bond albedo, 0.304 to 0.306, against the observed 0.2915 to 0.293
  (CERES), lets in 3.7 to 4.9 W/m² less, about 1.9 to 2.5 K at the
  column's cloudy-sky slope, 2.0 W/m²/K (the table below); the
  shortwave's missing ozone and aerosols are #653.
- **A numerical step, now split.** The moist adiabat's latent heat
  jumps at 273.16 K inside a step of the grid, so the cloudy column's
  outgoing radiation ran as a sawtooth in the surface temperature, up
  to 1.2 W/m² (0.89 W/m² at 288 K against a grid 16 times finer). The
  step is now split at 273.16 K (radiative transfer page, *The phase
  step of the moist adiabat*): the cloudy column at 288 K sends out
  0.57 W/m² less, at 285.82 K (the reference Earth in planet PR 2d-4)
  0.07 W/m² more. It was not the cause of
  #681: the regulated Earth under Titan's methane stays at 284.0103 K
  after the split. That temperature is the dew point of the vapour the
  thermostat sets at 288 K, the floor of the surface's root search,
  reached because the thermostat weighs the light the surface absorbs
  on the air before its CO₂ is regulated (its methane's anti-greenhouse
  then takes less), and the regulated air absorbs 29 W/m² less.

What each change would do to the reference Earth at 280 ppm (285.82 K
in planet PR 2d-4), estimated, not run, from the column in that state
(hence the clouds row starts from its 32.48 W/m² at 285.82 K, not the
33.38 at 288 K), with one slope for every row:
the column's own cloudy-sky slope, 2.0 W/m²/K (1.98 on Earth's column
from 284 to 290 K since the split, 2.02 before). Koll & Cronin 2018's
clear-sky 2.2 W/m²/K would make each change about 10 % smaller.

| Change | Cloudy-sky W/m² | Temperature |
| --- | --- | --- |
| Ozone, methane, N₂O and halocarbons in the column | −7.6 (Schmidt et al. 2010, Table 1: 4.9 % of 155) | about +3.8 K |
| Clouds' longwave effect brought from 32.48 (the column at 285.82 K) to 25.7 W/m² | +6.8 | about −3.4 K |
| Bond albedo from 0.304-0.306 to 0.2915-0.293 | +3.7 to +4.9 absorbed | about +1.9 to +2.5 K |
| The phase step split at 273.16 K (done) | +0.07 at 285.82 K | about −0.03 K |
| Humidity over liquid water below 0 °C (not recommended until the 1967 convention is read) | −2.56 (study 32, at 288 K) | about +1.3 K |

The first two go together: refitting the clouds alone would cool Earth
by 3.4 K. Venus (supercritical, 85 bar of CO₂), Mars (6.36 mbar, below
273.16 K at every level) and Titan (no water) do not cross the phase
step; ozone and methane in the longwave would warm a body only where
its air holds them (Titan's methane is already in the column, through
its collision-induced pairs).

### Boiling and the steam envelope of the rewrite (study 26)

What PR 2d-3b ports, with the values study 26 of the
[Wiki](https://github.com/cyboooooorg/map-generator/wiki/26-boiling-and-steam-audit)
fixed before the code (2026-11-24): `boils` and its loop, the steam
world line (`hides_surface`) and the steam envelope (`steam_interior`).
The prose of [the chain](#the-chain-and-the-surface-classes) describes
legacy; where they differ, this sub-section holds for the rewrite.

#### The boil

- **The criterion** (`Source:`). Kasting 1988 (*Icarus* 74, 472,
  doi:10.1016/0019-1035(88)90116-9; read, Zenodo record 1253896) finds
  the outgoing infrared of a saturated column "levels out at higher
  surface temperatures at a value of about 310 W m⁻²" (§ 3a, Fig. 7a),
  so that the solar constant a surface temperature needs, `S_eff =
  F_IR / F_s`, has a maximum, 1.4 S₀ cloud-free (Fig. 7c): past it no
  balance exists under the critical point and the surface jumps to
  about 1500 K. Goldblatt et al. 2013 (accepted manuscript, read): "If
  the net absorption of solar radiation exceeds this limit, then
  surface temperatures will increase in a 'runaway greenhouse',
  evaporating the entire ocean", the limit 282 W/m². So "no wet balance
  under the moist limit" is the published criterion, with no
  temperature condition (#442).
- **The verdict** (`climate::wet::boils`). A body that keeps water out
  of a runaway boils when `wet_balance` is `None` under the starlight
  its Bond albedo lets in, the air its climate left and its surface's
  emissivity, whether its thermostat holds it or not. The emissivity is
  a departure from legacy: legacy passes an emissivity of 1.0; the
  rewrite passes the emissivity the climate radiated under.
- **Departure: a regulated climate is judged too** (user, 2026-11-24).
  Legacy skipped a climate its carbonate thermostat holds
  (`legacy-final:crates/mapgen/src/planet/mod.rs` l.524-537), taking
  the thermostat's balance for a wet one. It is not one: the thermostat
  (`climate::carbon::thermostat`, as legacy's) balances on the climate's
  column (`Profile::CLIMATE`, cloudy, relative humidity 0.77) at 288 K,
  while `wet_balance` first needs the saturated column (`Profile::SATURATED`)
  to send out what the surface absorbs, the moist limit of Kasting 1988
  and Goldblatt et al. 2013 above. The two part where the absorbed flux
  lies between the saturated column's peak and what the climate's column
  sends out at 288 K. Measured on an Earth with a tenth of its N₂ round a
  7220 K star at 1.2963 S⊕: absorbed 300.785 W/m², the climate's column
  at 288 K 300.785 W/m² (the thermostat's balance, CO₂ 2.6e-5 bar), the
  saturated column 290.7 W/m² at 288 K and at most 299.17 W/m² (at
  308 K), so no wet balance. By the sources such a body runs away; the
  model boils it. The band is narrow, about 0.5 % under that star's
  runaway flux (`runaway_flux(7220 K)`, 1.2964 S⊕); it widens when #680
  lowers the model's threshold. The thermostat is not changed.
- **Departure: the model's threshold is above Kopparapu's.** With
  Earth's air, an Earth ocean, emissivity 1 and Bond albedo 0.306, the
  model's boil threshold is an absorbed 299.43 W/m², 1.268 S⊕, against
  Kopparapu et al. 2014's 1.107 S⊕ (`habitable::runaway_flux`, 1.106).
  Cause: `wet_balance` needs the saturated column's outgoing radiation
  to reach the absorbed flux, and that column peaks at 299.4 W/m² near
  360 K before it falls to its 289.7 W/m² asymptote (the plateau); Kasting
  1988 Fig. 7a puts the level near 310 W/m². About 7 of the 7.8 W/m² gap
  between the threshold and a body at 1.2346 S⊕ (0.9 AU) is the wet
  column's outgoing radiation lying 7 W/m² above CERES (#680), which
  study 32 traces to the absorbers the column lacks (ozone, methane,
  N₂O), not to its water; how much of them a hot, wet column would keep
  was not studied. In the
  chain `water()`'s runaway flag (`runaway_flux`, 1.106 S⊕) already
  catches such planets before `boils` is asked; `boils` decides for the
  bodies it passes. The tests therefore take Venus's orbit, where the
  verdict does not depend on the gap.
- **Internal heat** (`Source:`). Kasting 1988 § 3d treats the
  difference between the outgoing infrared and the absorbed sunlight as
  the accretional heat flux a surface temperature needs; about
  150 W/m² of it runs a young Earth away under 0.7 S₀ (Fig. 13). Barnes
  et al. 2013 (*Astrobiology* 13, 225, doi:10.1089/ast.2012.0851,
  arXiv:1203.5104v2, read in UVic's repository) state the rule for any
  source: if the energy
  from "the Sun (Simpson, 1927), impacts (Abe and Matsui, 1988), or
  tidal heating" exceeds the limit, "runaway heating of the surface
  would ensue, causing evaporation of the entire ocean". The absorbed
  light plus the internal heat is what `boils` weighs.
- **The vapour bounded by the water** (`Definition:`, a mass balance:
  the vapour cannot weigh more than the body's water, `m_w g / 4πR²`).
  Kasting 1988 § 3a: a full ocean (1.4 × 10²⁴ g) gives 270 bar of steam;
  "if the mass of the oceans was somewhat lower, the H₂O pressure at the
  surface would vary smoothly from the saturated to the unsaturated
  region, and the transition from a moist to a runaway greenhouse would
  occur at a lower temperature". Boukrouche et al. 2021 (Fig. 9) find
  the end of the plateau at about 1050 K under 10 bar and 1800 K under
  260 to 295 bar: the thinner the steam, the sooner the column sends out
  more than the limit. A trace of water therefore finds a balance (it
  does not boil), all of it in the air.
- **After the boil.** The steam escapes at the energy-limited rate, 9 kg
  of water per kg of hydrogen (study 21, unchanged). In the rewrite
  (`settled::settled_with`): a first run (`settled::run`: the surface
  pass, the air and the climate) from the
  water its light leaves (`water::water`), then its verdict
  (`settled::verdict`, the `planet.climate.boils` node, which reads the
  solver's settled state, never a second solve). No boil: that run
  stands, and `planet.water.boiled` is recorded false from the verdict
  (the imposed leaf of `water` is replaced). A boil: a run from the
  steam forced on the formed planet's surface water (`water::boiled`,
  runaway and boiled from the verdict), then `settled::after_boil`: a
  steam run that kept no water stands; otherwise its leftover, condensed
  again (`water::recondensed`, the runaway node from the leftover's
  inventory), is run and judged, kept if it does not boil, the steam run
  standing if it does. Each run's nodes stay in the trace. Hamano et al. 2013
  (abstract read) split planets in two: "type I" keep their water as
  oceans, "type II", inside a critical distance, are "desiccated by
  hydrodynamic escape". Keeping the leftover as an ocean only if its own
  air finds a wet balance follows the same criterion as the boil.
  **Departure (user, 2026-11-24):** Goldblatt et al. 2013 find a cloud-free steam
  atmosphere absorbing more than the limit at today's sunlight, "a
  climate bistability": a body with a wet balance may also hold a stable
  steam state. The model takes the wet branch whenever one exists; no
  source says which branch a body that boiled takes back.
- **No moist-greenhouse loss** (a departure kept by the user on
  2026-11-24, unchanged from legacy):
  Kasting 1988 § 4 finds the stratosphere wet past about 1.1 S₀ (a
  mixing ratio over 10⁻³ loses Earth's oceans in under 4 Gyr); a body
  that keeps a wet balance loses no water to escape in the model.

#### The steam world line

The rewrite's line is `science::steam::hides_surface` and
`science::steam::STEAM_WORLD_MIN_BAR`.

- **Water's critical point** (`Source:`, already in the rewrite):
  `science::water::CRITICAL_PRESSURE`, 22.064 MPa, and
  `CRITICAL_POINT_TEMPERATURE`, 647.096 K (IAPWS SR1-86(1992), section 2,
  "Reference constants", read: identical to the IAPS 1983 statement).
- **Why no surface shows** (`Source:`). Pierrehumbert 2023 (*ApJ* 944,
  20, doi:10.3847/1538-4357/acafdf, arXiv:2212.02644, read § 1-2):
  "once the ocean surface temperature exceeds the critical point, there
  is no longer a distinction between the fluid and gaseous phase", the
  atmosphere's adiabat continuing "seamlessly" into the supercritical
  fluid. The column's base is supercritical when its pressure and its
  temperature are both past the critical point.
- **`STEAM_WORLD_MIN_BAR`: no source sets ten times the critical
  pressure.** Legacy's line (2206.4 bar) rests on its own census (no
  runaway between 1e3 and 1e5 bar), the old code's output, which cannot
  be a calibration's target. Searched and not found: a pressure past
  which a steam column is called a steam world, in Turbet et al. 2020,
  Pierrehumbert 2023, Aguichine et al. 2021, Kasting 1988 and Goldblatt
  et al. 2013. The line that follows from the sources is the critical
  pressure itself, a `Definition:` (the base fluid supercritical); the
  647 K condition then holds by construction, since a steam column's
  surface is never colder than its saturation temperature, and stays
  as a guard. **Decision (user, 2026-11-24):** `STEAM_WORLD_MIN_BAR`
  is `science::water::CRITICAL_PRESSURE` (220.64 bar), a `Definition:`,
  not ten times it. A runaway between 220.64 and 2206.4 bar becomes a
  steam world; a boiled Earth that kept its 270 bar of ocean is one.
- **Turbet's radius for steam worlds only** (user, 2026-11-24, as
  legacy). Turbet et al. inflate the transit radius of every runaway
  with water (on an Earth core, 320 to 370 km under 27 bar, 510 to
  600 km under 270 bar, derived); the model's radius is the surface's,
  so a runaway whose rock shows keeps its rock radius.

#### The steam envelope (Turbet et al. 2020)

Turbet et al. 2020 (*A&A* 638, A41, doi:10.1051/0004-6361/201937151,
arXiv:1911.08878v3, read in full; v3 is the "final version published in
A&A", with "small typos in Tables 1 and 2" corrected):

The rewrite's laws are `science::steam::base_pressure` (C.9, C.10),
`science::steam::steam_temperature` (Eq. 3), `science::steam::envelope`
(Eq. 2, one call that returns the base pressure, the core's gravity, the
temperature and the thickness) and `science::steam::THICKNESS_CAP`.

- **Eq. 2** (`Source:`), printed as `z = (1 / (ln(x/(1−x) · g²/(4πG
  P_t)) · R T/(M g)) − 1/R_core)⁻¹`, the same as Appendix C (C.8):
  `1/z = M g / (R T ln(P_surf/P_t)) − 1/R_core`. It is not upside down
  (v1, v2 and v3 read): the earlier note of this page was wrong.
  `P_surf = x/(1−x) g²/(4πG)` (C.9, C.10), `x` the water's share of the
  whole planet (Appendix D: `M_planet = M_core/(1−x)`), `g` and `R_core`
  the core's. The paper uses `R` = 8.314, `M` = 1.8e-2 kg/mol and `G` =
  6.67e-11; the rewrite's `MOLAR_GAS_CONSTANT`, `H2O_MOLAR_MASS`
  (18.015e-3) and `GRAVITATIONAL_CONSTANT` change `z` by under 0.1 %.
- **`P_transit` 0.1 Pa** (`Source:`, § 2.2: it "varies little across the
  range of parameters we explored and is roughly equal to 10⁻¹ Pa").
- **Eq. 3 and Table 2** (`Source:`), `log₁₀ T = β₁ + β₂x + β₃y + β₄z +
  β₅xy + β₆y² + β₇x³ + β₈x²y + β₉xy² + β₁₀y⁴`, `x = (log₁₀ x_H₂O −
  α₁)/α₂`, `y = (log₁₀ g − α₃)/α₄` (g in m/s²), `z = (log₁₀ S − α₅)/α₆`
  (S in S⊕). Table 2 of v3, read digit by digit on the rendered page:
  α = −3.550, 1.310, 1.099, 4.683e-1, 7.664e-1, 4.224e-1; β = 2.846,
  1.555e-1, 8.777e-2, 6.045e-2, 1.143e-2, 1.736e-2, 1.859e-2, 4.314e-2,
  3.393e-2, −1.034e-2. Legacy's `TURBET_ALPHA` and `TURBET_BETA` match.
  v1 and v2 print α₁ = +3.550 and the α in another order: never use them.
- **The clamps of Eq. 3's inputs** (`Source:` each bound). § 2.2: valid
  "for irradiation from 1 to 30 S⊕ …, surface gravity from 0.2 to
  6 g⊕, and water vapor pressure from 2.7 bar to 27 kbar". § 2.1: the
  structures the fit was made on span 27 bar to 270 kbar of steam. The
  rewrite keeps legacy's clamp of the water share to the shares whose
  steam weighs 27 bar to 270 kbar: clamped at 27 kbar, a 4.78 M⊕ body
  with 12 % water comes out 1.59 R⊕ (Zeng's Earth-like core
  table, 1.48 R⊕), under the 1.64 R⊕ legacy gave it condensed, against
  the paper's main
  result (§ 3.1: steam planets have "a significantly larger radius than
  in the condensed water configuration"). Clamped at 270 kbar it comes
  out 1.68 R⊕ on Zeng's core, over that 1.64 R⊕: the choice restores
  the paper's result there, but not on the rewrite's own core, where
  the body is 1.643 R⊕ against its condensed twin's 1.655 R⊕
  ([planet interiors](planet-interiors.md), Refs #684). Only the
  temperature is clamped; Eq. 2 takes the planet's own share and
  gravity.
- **The stellar spectrum** (a departure, documented). Turbet et al.
  2020 compute their fits with the model of Turbet et al. 2019 (§ 2.1:
  "For more details on the model, we refer the reader to Appendix A of
  Turbet et al. (2019)"). That appendix (*A&A* 628, A12,
  doi:10.1051/0004-6361/201935585, arXiv:1906.03527, read) runs the
  radiative transfer with "the Sun (assumed to be the host star)" at a
  fixed zenith angle of 60°, and defines `S_eff = OLR / ((1 − A_p)
  F⊕)`, `A_p` the planetary albedo under that light. Eq. 3's `S` is a
  flux of Sun-like light: the 2020 paper gives no correction for other
  stars (it applies its relations to TRAPPIST-1 in § 3.2, and says only
  that the runaway limit depends on the host star, Appendix D step 3).
  The rewrite feeds Eq. 3 the plain sum of its sources' fluxes
  (`interior::steam_interior`, `planet.bolometric-flux`),
  whatever their spectra, so a steam world round a cool star (the #492
  body's 2400 K M9V) reads a fit made for the Sun's light.
- **Calibration of the thickness cap** (the core's radius, legacy's
  "Calibration, no source", kept). Eq. 2 has no finite `z` once
  `R T ln(P_surf/P_t)/(M g) ≥ R_core`: the atmosphere is unbound (the
  "U-shape" of § 3.1, where "efficient atmospheric escape mechanisms
  should take place"; C.9 "does not hold for inflated atmospheres").
  The cap `z ≤ R_core` binds from `R T ln/(M g) = R_core/2`, so it also
  caps bound envelopes thicker than the core's radius. It binds in the
  paper's own grid: on the worked example's core below (0.3 M⊕,
  0.750 R⊕, 5 % water), Eq. 2 gives a bound `z` of 1.18 `R_core` at
  10 S⊕ and 1.73 `R_core` at 30 S⊕, the cap binding from about 5.7 S⊕
  (derived, with the rewrite's constants). Searched and not found: a published
  thickness or radius past which a steam envelope stops being bound, in
  Turbet et al. 2020, Aguichine et al. 2021 and Pierrehumbert 2023.
- **The worked example** (§ 3.1): "a 0.3 M⊕ pure silicate core planet
  (located just above the runaway greenhouse irradiation threshold) with
  a 5 % water-to-rock ratio … the transit radius lies around 1.2 R⊕",
  with about 2 m/s² there. With Zeng's MgSiO₃ table, the one
  the paper points to (footnote 2; 0.750 R⊕ at 0.3 M⊕, interpolated),
  Eqs. 2 and 3 give 1.23 R⊕ at
  1 S⊕ (1.22 with `x` = 0.05/1.05) and 2.05 m/s² at that radius for
  the whole planet's mass, 0.3/0.95 M⊕ (1.95 for the core alone;
  derived): a tier-1 test with a source, independent of the model's
  interior. Legacy's 1.17 R⊕ came from its own rock radius.
- **Past the fit's water shares** (a departure, documented). Appendix A
  holds `R = R_core + z` while the steam weighs "significantly lower than
  the total mass" and its base pressure stays well under about 1e10 Pa,
  where MgSiO₃ starts to compress. Aguichine et al. 2021 (*ApJ* 914, 84,
  doi:10.3847/1538-4357/abfa99, arXiv:2105.01102, read; fits on Zenodo
  4552188) cover water shares of
  0.1 to 1, 1 to 20 M⊕ and `T_irr` 400 to 1300 K, with `T_irr = T_eff
  √(R★/2a)` (Eq. 9), about 4.3 S⊕ and more round a Sun-like star: none
  of their grid sits near the runaway limit. The #492 body (12 % water
  near 1 S⊕, 5.6e5 bar of steam) is outside both papers. The rewrite
  keeps Turbet's Eqs. 2 and 3 with the clamps above; Aguichine's fits
  are left for later (an issue) for hot planets past 10 % water.
- **The climate under the envelope.** The rewrite's climate reads the
  bulk's gravity and radius (`ClimateInputs::of`). For a water world
  past the laws (formed at 355 K or more, about 3.6 S⊕ and over) that
  bulk is the dry one: Turbet's `g_core` and `R_core`, the gravity and
  radius at the interior-atmosphere boundary where Eqs. 1 to 3 and C.9
  set the surface, so not solving the climate again on the inflated
  body is no departure at the surface. A steam world formed with a
  water layer (under 355 K, as near the runaway limit) has the
  condensed water world for its bulk: its climate reads the condensed
  planet's gravity, not the core's. For the #492 body that is about
  1.78 g⊕ (4.78 M⊕ at legacy's condensed 1.64 R⊕) against 1.93 g⊕ at
  its core (4.22 M⊕ at Zeng's 1.48 R⊕), some 8 % lower (derived): a
  documented departure. The gravity at the radiating level is lower
  still (about 1.65 g⊕ for the #492 body, derived); the limiting
  outgoing radiation is "only weakly dependent on gravity"
  (Pierrehumbert 2023, after Pierrehumbert 2010), and Kopparapu et al.
  2014 move the inner edge by about −10 % to +7 % from 0.1 to 5 M⊕
  ([habitable zone](habitable-zone.md)): a few per cent at most. In
  the rewrite, `settled::steam_world` keeps the kept run's climate
  (`Settled::climate`) and solves none on the envelope.
- **The steam loss on the inflated body** (user, 2026-11-24). The
  envelope's radius depends on the water kept, which depends on the
  loss. One pass, no fixed point: the envelope is computed on the water
  handed to the loss (before it), and the energy-limited loss and the
  cosmic shoreline read that radius and the whole mass. A larger
  envelope than the water left would hold, so the loss is a deliberate
  upper bound. Turbet et al. § 3.1 support reading the transit radius
  (escape "can be very strong" at its low gravity); legacy read the
  condensed body. After that loss the steam world line is read again
  on the water kept (user, 2026-11-24): the envelope is built only if
  the kept steam still weighs at least the critical pressure, otherwise
  the planet is a runaway without an envelope. The climate is not
  solved again, so its air holds more water vapour than the water kept
  (a documented departure). The rewrite's steps, in
  `settled::steam_world` after the boil loop: the line
  (`record_hides_surface`) on the kept run's water, its climate's H₂O
  and temperature; past it, `interior::steam_interior` on the ground's
  surface water (the water handed to the loss); one more pass from the
  same water entry (`water::water` for the light, `water::boiled` with
  the first verdict), its `planet.water.steam-lost` and the cosmic
  shoreline reading the inflated body (`Body::exposed`, through
  `bare::surface_pass` and `bare::bare_air`), its `boiled` the kept
  run's node; the line read again on that pass's water and air, with
  the climate's temperature; past it again, `steam_interior` on the
  water kept, over the rock that pass left. Two
  `planet.climate.hides-surface` nodes, the last in
  `Settled::hides_surface`.

#### Test windows

| Test | Bound | From |
| --- | --- | --- |
| Earth's air, an Earth ocean, 1.0 AU | does not boil | Earth keeps its oceans (observation) |
| Same, at Venus's orbit, 0.723 AU (1.91 S⊕), `a_wet_venus_boils` | boils | Kasting 1988 § 3a, Fig. 7 (a wet Venus runs away); past Kopparapu et al. 2014's limit, 1.107 S⊕ (`habitable::runaway_flux`) |
| A trace of water (1e-4 bar, 1e-9 of the mass) | does not boil | Kasting 1988 § 3a, Boukrouche et al. 2021 Fig. 9 (property) |
| Thick steam (≥ 260 bar) past the limit; 30 % water at 0.7 AU, `a_thick_steam_runaway_settles_past_the_end_of_the_plateau` | 1500 to 2500 K, a steam world | Kasting 1988 (over 1500 K for a full ocean), Goldblatt et al. 2013 (a stable steam state from about 1600 K), Boukrouche et al. 2021 § 4.3 (1835 K under 311 W/m² incoming, 2364 to 2451 K under 1343 W/m², 260 bar) |
| Turbet's worked example | 1.2 R⊕ ± 5 % on Zeng's 0.750 R⊕ core ("around"; the fit errs by up to about 10 %) | Turbet et al. 2020 § 3.1 |
| A steam world's radius | over its condensed radius, inside the structures of Turbet's § 2.1 (27 bar to 270 kbar), past § 2.2's 27 kbar | Turbet et al. 2020 § 3.1 (property) |
| The #492 body, round a 2400 K star at 1 S⊕, `the_492_super_earth_is_a_steam_world` | steam world, over 1e5 bar, over 1000 K, the last shell steam, the radius over its dry core's (outside Turbet's grid its condensed twin is larger, #684), the last steam loss read on the envelope's radius | the class is the model's; the model's own output on this branch is 1.64297 R⊕ and 1468.00 K (printed by the tier-3 test, release; not a source, not pinned) |
| A wet Venus under an XUV fluence of 1e14 J/m², `thin_steam_over_rock_stays_a_runaway` | a runaway under 220.64 bar of steam, no envelope | Pierrehumbert 2023 § 1 (no surface hides under the critical pressure); legacy `thin_steam_over_rock_stays_a_runaway_greenhouse` |
| A regulated Earth at 1.0 AU, `a_regulated_climate_with_a_wet_balance_does_not_boil` | does not boil | Earth keeps its oceans (observation); the thermostat's air has a wet balance |
| F0V (7220 K) at 1.2963 S⊕, a hundredth of the N₂, half Earth's mass, `a_boil_that_escapes_all_its_water_ends_dry` | the first run boils, regulated, under the runaway flux (1.2964 S⊕) | property: absorbed light over the saturated column's peak (at Earth's mass 291.0 over 289.9 W/m²; at a tenth of the N₂, Earth's argon raises the peak to 292.3, #694), Kasting 1988, Goldblatt et al. 2013. Since the cloud albedo's refit (#705, 0.322) an Earth-mass planet there has a Bond albedo of 0.3515 and absorbs 286.0 W/m², under any peak the N₂ cut gives; half Earth's mass, whose lower gravity lowers the peak, boils at 282.7 W/m² (0.7 Earth masses does not); legacy's 1.28 S⊕ lies under the model's threshold; "kept 0" is the model's escape (tier-2 net) |
| Same, under an XUV fluence of 1e14 J/m², water sized to leave 0.03 bar, `a_boil_whose_leftover_recondenses_keeps_its_ocean` | boils, then keeps an ocean under 1e-3 of its water | property: the leftover's own wet balance (Hamano et al. 2013's type I); the fluence is a test input so that the planet stays dry enough to sit in the band (2e14 until the air's argon, #694, took the first run out of it; the N₂ cut to a hundredth keeps it there with the stellar spectra of #655, half Earth's mass since #705) |

The 1500 to 2500 K window extrapolates Boukrouche et al. 2021, who stop
at 295 bar and find the plateau's end constant past it, to columns of
1e5 bar.

## Life

`science::life::stage` decides from the climate and the outcome of the
life draw whether life arose and where it stands (`Stage`: `Lifeless`, `Anoxic`, `Oxidising`, `Modern`),
and `science::life::oxygenate` gives the air of a living world what its
stage makes of it. The values below come
from [study 27](https://github.com/cyboooooorg/map-generator/wiki/27-life-and-class-audit),
which read the sources; the user decided its open choices on
2026-11-24.

**When life can arise.** Life is possible when the surface liquid is
water now and the system is at least `LIFE_MIN_GYR` old. It then arises
when the planet's life draw, from its own seed (`planet/life`, beside
the snowball draw), is below `LIFE_CHANCE` (`system::planet::life`).

- `LIFE_MIN_GYR`, the oldest generally accepted evidence of life after
  Earth formed. The Solar System's age is that of its first solids, the
  CAIs, 4567.30 ± 0.16 Myr (Connelly et al. 2012, abstract). The rock
  record "indicates the presence of a microbial biosphere by at least
  3.4 billion years ago — and disputably earlier" (Javaux 2019,
  abstract); Nutman et al. 2016 call the 3.48 Ga Dresser Formation "the
  previous most convincing and generally accepted" evidence. So life is
  attested 1.09 to 1.17 Gyr after formation. Older claims are disputed:
  graphite in a 4.10 Ga zircon (Bell et al. 2015, 0.47 Gyr after
  formation), 3.77 to 4.28 Ga microfossils (Dodd et al. 2017), 3.95 Ga
  graphite (Tashiro et al. 2017), 3.7 Ga stromatolites (Nutman et al.
  2016, reinterpreted as deformation by Allwood et al. 2018). The
  molecular clock puts the last universal common ancestor at 4.2 Ga
  (4.09 to 4.33; Moody et al. 2024, abstract), 0.24 to 0.48 Gyr after
  formation. Legacy's 1.0 Gyr was a calibration with no source; the
  rewrite takes 1.17 Gyr, 4.567 minus Javaux's 3.4 Ga, a `Source:`
  (decided 2026-11-24): the time by which Earth certainly had life.
- The literature counts the time life took from when the planet became
  habitable (Spiegel & Turner 2012: "after the young planet had cooled
  to the point that it could support water-based organisms"; Lineweaver
  & Davis 2002: after the last sterilising impact, 4.44 to 3.7 Ga), not
  from formation. The model has no history of its climate, so it uses
  the system's age and the liquid of today: a declared simplification.
- `LIFE_CHANCE` = 1/3 is a game choice, set with the user on
  2026-11-12 (`Definition:`). No measured rate exists: the only world
  known to have life is Earth, and one case gives no probability
  (Spiegel & Turner 2012 find Earth's early life "consistent with an
  arbitrarily low intrinsic probability of abiogenesis"). Nothing in the
  model is calibrated on it, and it can be changed without touching any
  physics.

**When life oxygenates the air.** Lyons, Reinhard & Planavsky 2014
(Nature 506, 307; read in full) date the "permanent rise to appreciable
concentrations of O₂ in the atmosphere some time between 2.4 and 2.1
billion years (Gyr) ago" (p. 307), narrowed by the loss of the sulphur
isotope signal "to between 2.4 and 2.3 Gyr ago" (p. 314). That is 2.17
to 2.27 Gyr after the CAIs: `OXYGEN_AFTER_GYR` = 2.2 Gyr is a
`Source:`. The same paper says the rise was not one step to modern air:

- after a high excursion 2.3 to 2.1 Ga (the Lomagundi excursion), O₂ was
  "persistently or transiently very low in the atmosphere, perhaps even
  less than 0.1% of that present today" through the mid-Proterozoic
  (p. 311), against older estimates of more than 1 % to less than 40 %
  of the present level (p. 312);
- oxygen "rose to something like modern values about 600 million years
  (Myr) ago" (p. 307), about 3.97 Gyr after formation.

Legacy's single step to modern O₂ at 2.2 Gyr gives a Proterozoic world
modern air for 1.8 Gyr. The rewrite takes two steps (decided
2026-11-24), so a living planet has three states of air:

- before `OXYGEN_AFTER_GYR` (2.2 Gyr), the air life found;
- from 2.2 Gyr, an oxidising air: the methane is gone (Zahnle, Claire &
  Catling 2006 tie the GOE to the collapse of methane) and the O₂ is
  under 0.1 % of modern, taken as none (a declared simplification inside
  the paper's bound, not a calibration);
- from `MODERN_OXYGEN_AFTER_GYR`, 4.0 Gyr (3.97: 4.567 Ga minus the
  "about 600 million years" of p. 307, a `Source:`), modern O₂.

**The oxygenated air.** From 4.0 Gyr its O₂ is `O2_PER_N2` of its N₂:
0.306, the ratio by weight of O₂ to N₂ in the reference dry air of the
CIPM-2007 formula: the mole fractions of O₂ (0.209 390) and N₂
(0.780 848) (Picard et al. 2008, Table 1) times the molar masses
(31.998 and 28.014 g/mol), a `Definition:` computed in `science`, which
the tests recompute. It is a weight because the chain's partial
pressures are weights (a gas's mass share times the surface pressure,
see "Earth's N₂ target"): the ratio of the mole fractions, 0.2682, would
give the reference Earth 0.200 bar of O₂ instead of 0.228. Legacy's 0.27
rounded 0.21 over 0.78, by volume. The ratio to N₂ is the model's choice of how Earth's air carries over to another planet:
the O₂ of a planet is set by its biology and its sinks, which the model
does not have. In an oxygenated air OH destroys methane within 9.1 ±
0.9 years (Prather, Holmes & Hsu 2012), and what is left is a steady
state of the biological and other fluxes (Zahnle, Claire & Catling
2006), 1.9 ppm on today's Earth (NOAA GML). The oxidising air models no
such flux, so its methane is zero (a `Definition:` of the model's
scope, #717). A modern air keeps the methane of a modern biosphere:
Earth's pre-industrial natural flux per square metre held against the
lifetime its stars give it, on its gravity
(`science::life_gases::modern_methane`, study 37,
[Life gases](life-gases.md)), 3.678e-7 bar by weight around the Sun on
Earth's gravity, 672.8 ppb of the moles in Earth's air.

**The climate solved again.** The climate is solved again on the
oxygenated air: climate, life, oxygenation, climate (decided on
2026-11-24 in 2d-3a). Legacy kept the climate solved on the air before
life and gave the oxygenated air only to the surface. Before life the
reference Earth's air has no O₂, and its thermostat holds 288 K with
0.010605 bar of CO₂ by weight (the table of the climate solver's
targets above); on Earth's measured air (N₂ 78.08 %, O₂ 20.95 % of
1.014 bar) the solver gives 289.38 K at 280 ppm, inside the 286 to
290 K window of the tests (a test definition: Myhre et al. 1998 give the
280 ppm, not a temperature). After life, at the modern stage, the
reference Earth's air holds 0.2285 bar of O₂ by weight (`O2_PER_N2`,
0.306 of its N₂, "The oxygenated air"), 0.01294 bar of argon (the
chain's own, `earth_weighs_its_argon`, "Argon (study 29)") and the methane of
`modern_methane` (above); the second solve settles at 288.000 K with its
thermostat's CO₂ at 3.8283e-4 bar by weight. These are the model's
outputs for an Earth drawn alive, printed by the tier-3
`the_reference_earth_lives_and_reaches_its_climate`; the tier-2
`the_reference_planets` net does not pin them, as no reference planet is
alive (reference 7's earth-like drew lifeless). Read by volume
(`Weights::partial_pressures`), that settled air is the fact sheet's dry
air: N₂ 78.085 % and O₂ 20.939 % (the CIPM-2007 shares that `O2_PER_N2`
carries over, within 1e-3 of 78.08 % and 20.95 %) and argon 0.950 %,
1.7 % over the measured 9340 ppm, the chain's own +1.9 % by weight
(`earth_weighs_its_argon`, "Argon (study 29)"); the same tier-3 test
checks it within 2 % (#768). The class does not read the O₂; the climate
does, through the pressure. The second solve takes no boil verdict (a
declared simplification): the class and the surface
liquid read the second climate, the biosphere the first.

| Case | Result |
| --- | --- |
| Earth, life draw 0, 4.6 Gyr | life, O₂ at 0.306 of the N₂ by weight, CH₄ of `modern_methane`, climate solved again |
| Earth at 0.5 Gyr | no life |
| Earth at 1.5 Gyr | life, no oxygen yet |
| Earth at 3.0 Gyr | life, an oxidising air: no CH₄, no O₂ |
| Earth, life draw 0.99 | habitable, lifeless |
| Venus, Mars | no life, whatever the draw (no liquid water) |

The life draw derives from the planet's seed, never from the trace, so
the class and the model of a planet draw the same value.

## The chain and the surface classes

The rewrite chains the first part of this derivation in
`system::planet::bare::bare`: composition, interior, the boil-off of a
mini-Neptune's envelope down to its ceiling (new to the rewrite, see
[Boil-off and core-powered mass loss](#boil-off-and-core-powered-mass-loss-study-30)),
XUV fluence, escape, heat, then for a body that has lost its envelope the
water, the regime, the core and the air, before any climate. The model is private until the
climate step (2d) and nothing generated changes. Where it departs from the
legacy, beyond the corrections named in each section: the rewrite's
interior is heavier (cooling times about a fifth longer, a deeper seafloor),
which moved three calibrated values (`THERMAL_DYNAMO_END` 0.075 to 0.055,
`INNER_CORE_START` 1.0 to 0.82, `SEAFLOOR_HALF_PRESSURE` 30 to 37 kbar),
kept `CORE_FROZEN` 2.25, set `CORE_HEAT_CAPACITY` to 840, split the dipole
into two sourced factors (`F^(1/3)`, `1/7`), a definition (`1/√2`) and
a calibrated remainder (0.82), converted the ice volatiles from a mass to a
mole basis and gave `WET_SO2_SHARE` its 2.2e-9.

`planet_model` is the single place that chains the derivation, in this
order: the interior from the drawn inputs, the XUV fluence, the envelope
escape (the interior is derived again from what is left), the internal
heat, then, if the envelope left is under `MIN_ENVELOPE` (0.1 % of the
mass), the water kept and the runaway check, the tectonic regime, the
core and dynamo, the air (`outgassed`, `atmosphere`,
`methane_photolysis`, `cold_trap`, then `photochemistry`, which reads
the cold trap's air), the climate and
surface liquid, then life and the oxygen it makes, and the climate
solved again on the oxygenated air (the rewrite, planet PR 2d-4; legacy
kept the first climate). If a wet surface
has no wet balance (`climate::boils`: its absorbed light and internal
heat exceed the moist limit; Goldblatt et al. 2013,
doi:10.1038/ngeo1892), the body has run away after all, in one pass
with no loop: the steps from the regime on run once more from its
steam (`regime::steam`, the water left after energy-limited escape, in
the air), flagged `boiled`, on the body that water leaves
(`planet::after_steam`: its mass, layers and heat derived again). If
escape leaves water and that leftover has a wet balance of its own (too
little vapour to hold the moist limit), it condenses again and a third
run keeps it as an ocean. The chain shows it without a note: `boiled` is
true (from the verdict) and `runaway` false (from the leftover's
inventory), and the boiled-off envelope node is in the cause tree, read by
`planet.mass.after-boil-off`; the water lost would be a difference
computed only to explain, against one code path per value (the legacy
`boiled_recondensed` note is not ported, issue #517). An F0V Earth that
boils and recondenses ends with 1.4050e17 kg of water at 288.0005 K
(the model's output); otherwise the steam run stands, dry when escape took all the
water. There is no temperature condition, so a boil whose dry air is
under 647 K still ends dry (issue #442). A body
that keeps an envelope has no surface: `PlanetModel.surface` is `None`.
Otherwise the `Surface` holds the water, regime, core, final gases,
climate and life, and `classify` reads the class off it. Nothing derives
from the class.

The first rule that holds wins. Its thresholds are in `science::classes`
(`HOT_GIANT_MAX_PERIOD`, `SUPER_EARTH_MIN_RADIUS`) and in
`system::planet::classify`: `DENSE_AIR_BAR`, the
ice crust's `ICY_MIN_WATER` (the icy bulk's share, which the tides read
too) and `ICE_CRUST_MIN_LAYER`, and, in `science::classes`, the basins' capacity
`basin_capacity_oceans` (`BASIN_OCEANS`); methane's triple-point pressure is
`science::volatiles::methane_triple_pressure`.

| Order | Class | Rule |
| --- | --- | --- |
| 1 | `hot-jupiter`, `gas-giant`, `ice-giant` | the body kinds the chain decides: a gas giant is a `Body::Giant` (30 M⊕ and up), an ice giant a `Body::MiniNeptune` of at least 10 M⊕ (`MINI_NEPTUNE_MAX_MASS`); hot within 10 days (Wright et al. 2012); see [What are planets made of?](planet-interiors.md#classes) |
| 2 | `mini-neptune` | a `Body::MiniNeptune` under 10 M⊕ (it kept at least 0.1 % of its mass in gas, `MIN_ENVELOPE`); no radius rule |
| 3 | `steam-world` | in water runaway, at least 220.64 bar of steam (water's critical pressure) and a surface at 647 K or more (`climate::hides_surface`) |
| 4 | `lava-world` | surface liquid is lava (at least 1673 K, no water kept) |
| 5 | `runaway-greenhouse` | in runaway (the insolation is over the runaway limit, or the climate boiled the ocean) and the air is over 1 bar |
| 6 | `hydrocarbon-world` | surface liquid is hydrocarbons and the air is over methane's triple-point pressure (0.117 bar) |
| 7 | `ocean-world` | surface liquid is water and the oceans kept exceed the basins' capacity, `3.7 (R/R⊕)² (g⊕/g)` Earth oceans (Cowan & Abbot 2014, below) |
| 8 | `ice-world` | at least 5 % water and ices (`ICY_MIN_WATER`, shared with the tides) in the water fraction the chain kept (`drawn.water_fraction`, the node the class reads, not the trial's draw), and surface water of at least 3 km of global equivalent layer over the body's radius (`ICE_CRUST_MIN_LAYER`, a calibration, see [Classes](planet-interiors.md#classes)), no liquid water at the surface and a mean surface temperature under water's melting point (#1015); the terrain's ice lid reads the same test (`classify::ice_crust`) |
| 9 | `volcanic-world` | a solid surface in the heat-pipe regime, none of the classes above, no ice world |
| 10 | `super-earth`, `rocky` | radius of at least 1.25 R⊕ (Borucki et al. 2011), rocky below |

A `steam-world` (issue #492) is a runaway whose water stands as a deep
supercritical column over the rock. Above water's critical point there
is no liquid–gas boundary, so no surface shows, lava or rock. The line
of ten times the critical pressure (`STEAM_WORLD_MIN_BAR`) was a
calibration: in the census no runaway holds between 1e3 and 1e5 bar of
steam, so it cuts through an empty band. The rewrite takes the critical
pressure itself (study 26). A wet planet is never one.
Once the surface is known, the chain derives the interior again
(`interior::steam_interior`): the water layer gives way to a `Steam`
layer of the water kept, on top of the iron and rock. Its thickness
comes from Turbet et al. 2020 (A&A 638, A41, arXiv:1911.08878): Eq. 2
in the form of their Appendix C, for an isothermal envelope in
hydrostatic balance; the printed Eq. 2 is the same law (study 26).

```text
1/z = M g / (R T ln(P_surf / P_transit)) − 1/R_core
P_surf = f/(1−f) g² / (4πG),  P_transit = 0.1 Pa
```

The core is the iron and rock, and `f` is the steam's share of core and
steam. `T` comes from their Eq. 3 and Table 2, a polynomial in
`log₁₀ f`, `log₁₀ g` and `log₁₀ S`, with its inputs clamped:

- `S` to 1 to 30 S⊕;
- `g` to 0.2 to 6 g⊕;
- the share to the shares whose steam weighs 27 bar to 270 kbar, the
  structures the fit was made on (§2.1).

§2.2 calls Eq. 3 valid only up to 27 kbar, but clamped there it puts a
steam world below its condensed twin on Zeng's core (1.59 against
1.64 R⊕); clamped at 270 kbar it is above it there (1.68 R⊕), though
not on the rewrite's own core (1.643 against 1.655 R⊕, #684). The paper's own example comes back
1.17 R⊕ on legacy's rock (a 0.3 M⊕ silicate core with 5 % water;
"around 1.2 R⊕"), 1.23 R⊕ on the silicate core the paper used (study
26).
Density and gravity count the whole mass. The climate is not solved
again under the new gravity, and the cause trees replay the surface on
the interior from before the steam.

The `volcanic-world` is Io's class: Moore & Webb 2013
(doi:10.1038/nature12424) model its resurfacing as heat-pipe tectonics,
magma rising through the lithosphere's conduits. It takes only a body
that would otherwise be `rocky` or `super-earth`: silicate volcanism is
Io's, while an icy tidally heated body (Europa, Enceladus) would at most
be cryovolcanic, which the model does not describe, so an `ice-world`
stays one whatever its regime. It also comes after the classes that name
what covers the surface (magma, a dense greenhouse air, a sea). Its
interim base look is `volcanic`, as for any heat-pipe body.

**The ocean world** (study 27). Legacy's `OCEAN_WORLD_OCEANS`, 10 Earth
oceans, was a round figure, not a value of Cowan & Abbot 2014 (ApJ 781,
27, arXiv:1401.0720, read in full). The paper gives what the code
needs. An Earth-size planet's basins hold at most "5.2x10^18 m^3, or a
mass of 3.7 M_o" (§ 2.4: basins over 90 % of the surface, zero
freeboard, the continents' crust at most 70 km thick); past that, no
land shows. The basins' depth scales as the inverse of the gravity
(Eq. 11, `d_o^max ≈ 11.4 km (g/g⊕)^-1`) and their area as the radius
squared, so the water that drowns all land is `3.7 (R/R⊕)² (g⊕/g)`
Earth oceans, about 3.7 at Earth's mass and gravity. Their headline
"water mass fraction less than ~0.2%" counts the water of the mantle
too, which the model's surface water does not: it is not the line. With
the basin capacity, a `Source:`, more planets become ocean worlds than
with 10 (from 3.7 instead of 10 oceans on an Earth). The paper assumes
plate tectonics; the rewrite applies it in every regime (decided
2026-11-24): the basins' depth is set by isostasy under gravity (Eq. 6),
not by plate motion. The model has two laws for water on the surface:
`ocean_share` of the surface liquid is `ocean_fraction` of the water
inventory (the share of the surface under one connected sea, as Earth's
0.71 is, which the world reads for its sea level, #773; `Water::ocean_share` is the same node, and is
recorded too for a water sea frozen over, whatever the plates, #794;
for another liquid the share is an imposed 0, "not solved here": the
world lays that sea from the inventory),
and the basin capacity above is a second law, for
where the land drowns. `ocean_fraction` reads the water against that
capacity (#774), so the two agree on any size and gravity: an ocean
world's sea covers about 99 % of it or more.

**The dense air.** `DENSE_AIR_BAR` is 1 bar, for the runaway greenhouse
(Venus has 92 bar; a runaway that lost its air is a bare rock). No
source sets a pressure that parts a runaway greenhouse from a bare rock:
the published criteria are the absorbed light (Goldblatt et al. 2013)
or the distance to the star (Hamano et al. 2013), so it stays a
calibration (study 27). The hydrocarbon world needs its air above methane's
triple-point pressure (`methane_triple_pressure`, 0.117 bar: Setzmann
and Wagner 1991's saturation at their triple point, 90.6941 K, with
NIST's 0.1169 bar as a cross-check), under which no liquid methane is
stable; it took the 1 bar until part 4, when
Titans drawn with 0.6 to 1 bar kept lakes but were classed ice worlds.
It keeps a cold body with a trace of methane over its ice under a thin
air an ice world. Titan has 1.471 bar in the model, on its chain's own air
(94.66 K).

The case of issue #492 (4.78 M⊕, 12 % water, an M9V star at 0.018 AU)
is a `steam-world`: over 1e5 bar of steam over a surface at 1468.00 K,
and 1.64297 R⊕ (the model's output, printed by the tier-3 test; the old
code gave 1679 K and 1.700 R⊕).

The Solar System classifies as itself: Venus `runaway-greenhouse`, Earth
and Mars `rocky`, Titan `hydrocarbon-world`, Ganymede and Europa
`ice-world`, Callisto `ice-world` with no methane, the giants as in
part 1. A 1 M⊕ planet of 30 % water at
1 AU, with the volatiles `draw_inputs` gives its rock and ice (no
scatter), is an `ocean-world` at 288 K under 0.4 bar. With 1 % water
(about 40 oceans) at 1 AU, under the 20 bar of nitrogen its ice brings,
it keeps its ocean under 330 K: the moist limit does not depend on the
nitrogen. The Earth with 0.03 % of water round an F0V star at 1.24 S⊕
(inside that star's runaway limit of 1.30 S⊕, but 297 W/m² absorbed,
over the plateau) boils, its steam escapes to nothing and it ends a dry
`runaway-greenhouse` (630 K under 65 bar of CO₂, 680 K under 93 bar);
with just enough water that 0.03 bar survives escape, that leftover
condenses again into a small ocean at 306 K. The model is
finite and non-negative on mass 0.01 and 20 M⊕, insolation 1e-3 and 1e4,
age 0.5 and 13 Gyr, M5V and A0V stars.

## From the model to the map

*Legacy only: the rewrite has no `planet::interim`; the world engine
reads the timeline's forcings instead.*

`planet::interim` turns the model's air into the sky and the climate of
the world the planet renders (part 3a; issue #424 replaces it):

- The sky (`sky_of`) gives the air's colour and aerosols, not its
  thickness: the viewer already scales the Rayleigh depth with the
  surface pressure, so counting the column here too made dense airs opaque
  grey. It is Earth's for an air of 0.8 to 1.25 bar; otherwise Earth's
  Rayleigh colour, haze and haze colour yellowed toward Venus's
  (`looks/caustic.toml`) from 10 bar (wholly at 100 bar), with no haze
  under the airless limit. A methane haze of Titan's orange
  appears where CH4 is over 1 % of an air thicker than 0.5 bar. Clouds
  follow the air: none under the airless limit; water where water or
  hydrocarbons are liquid or the vapour reaches 1 mbar; sulfuric where
  SO2 reaches 1 mbar; dust on a dry air under 0.1 bar.
- The pressure the world is drawn with is the model's total, clamped to
  the request's limits; the greenhouse of the preset is zero, because the
  temperature is aimed at the model's instead.
- The sea level is where the model's oceans fill the relief (on a dry
  world, with none at its surface, only the datum of its relief: no open
  water anywhere, `look.rules.dry`; on a hydrocarbon world, the level
  that leaves 1 % of the surface liquid, measured on the relief the
  biomes see, its craters included, issue #482); the
  temperature offset (grid offset) is the shift that brings the grid's
  mean to the model's surface temperature. Both are set when the world is
  generated and are only in `world.json`; the drawn parameters of the
  body hold the values the resolution drew.
- Life: a planet where life did not arise renders with the lifeless
  remap (no vegetation biomes).
- Calibrations, no source: the airless, cloud and dust pressure limits,
  the yellowing range, the methane haze share and the 99 % land share of a
  hydrocarbon world. Sea level and temperature are calibrated against the
  model, not measured on a globe.

## Census

This census was run on legacy, at lot 3C-2, with the lava-world
threshold at 1400 K; the class table (*The chain and the surface
classes*) now takes 1673 K (`LAVA_TEMPERATURE`), so its `lava-world`
count and median are legacy's, not the rewrite's.

Measured, not tuned: `cargo run --release -p mapgen --example planet_census
-- 500` draws systems of seeds 1 to 500 and derives every planet through
`body_model`. The medians of temperature and pressure are over the
planets with a surface (`NaN` for the classes that have none). The output
below is the one of the climate pass, lot 3C-2 (issue #523): the
spectral column (correlated-k lines, MT_CKD continua, CO₂ pairs, cloud
greenhouse, falling humidity), the near-infrared absorption, the outer
edge from the column's own maximum greenhouse and the steam runaway's
mass loss. The census counts the runaways by their source
(`Water::boiled`) and by decade of their steam column, with the steam
worlds apart, the wet planets left past 647 K because their boil was not
kept, the snowballs by insolation and the methane worlds. It took 428 s
on four threads (`RAYON_NUM_THREADS=4`; about 0.85 s a
system, the column's cost is issue #593).

```text
500 systems, 1552 planets

base preset of the worlds (planets)
barren           293   18.9 %
caustic           55    3.5 %
frozen           553   35.6 %
gas-giant         65    4.2 %
hot-jupiter       45    2.9 %
ice-giant        453   29.2 %
steam-world        2    0.1 %
terran            43    2.8 %
volcanic          43    2.8 %

planets per radius bin (Fulton et al. 2017 bins, R_earth)
    <1    41.0 %  (636)
 1-1.5    19.3 %  (300)
 1.5-2     6.2 %  (97)
   2-3    12.6 %  (196)
   3-4     7.6 %  (118)
   4-6    10.0 %  (155)
  6-10     2.1 %  (33)
 10-22     1.1 %  (17)
   >22     0.0 %  (0)

medians per class
class               planets  age Gyr  mass M⊕    a AU    CMF    water  envelope     T K      P bar
gas-giant                65     4.39   48.726   2.165  0.325   0.0267    0.9000     NaN        NaN
hot-jupiter               2     8.72  225.725   0.036  0.432   0.0000    0.9289     NaN        NaN
hot-neptune              43     5.28   13.503   0.030  0.286   0.0007    0.1791     NaN        NaN
hydrocarbon-world         7     1.90    0.137   3.894  0.303   0.2794    0.0000     101      2.500
ice-giant               160     5.63   14.366   0.700  0.300   0.2496    0.1805     NaN        NaN
ice-world               449     5.43    0.380   0.373  0.311   0.3454    0.0000      70      0.018
lava-world               15     3.18    0.674   0.034  0.300   0.0000    0.0000    1777      0.000
mini-neptune            293     5.26    5.298   0.315  0.307   0.2427    0.0193     NaN        NaN
ocean-world               6     3.78    1.841   0.065  0.333   0.0019    0.0000     288     10.009
rocky                   399     5.38    0.283   0.048  0.309   0.0000    0.0000     338      0.000
runaway-greenhouse       63     5.22    1.596   0.141  0.317   0.0000    0.0000     650     52.480
steam-world               2     6.60    3.159   0.134  0.492   0.4002    0.0000    1796 630440.205
super-earth              27     5.12    2.840   0.042  0.316   0.0002    0.0000     596      0.622
volcanic-world           21     3.74    0.189   0.059  0.327   0.0000    0.0000     452      0.000

class mix (1552 planets)
ice-world             28.9 %  (449)
rocky                 25.7 %  (399)
mini-neptune          18.9 %  (293)
ice-giant             10.3 %  (160)
gas-giant              4.2 %  (65)
runaway-greenhouse     4.1 %  (63)
hot-neptune            2.8 %  (43)
super-earth            1.7 %  (27)
volcanic-world         1.4 %  (21)
lava-world             1.0 %  (15)
hydrocarbon-world      0.5 %  (7)
ocean-world            0.4 %  (6)
hot-jupiter            0.1 %  (2)
steam-world            0.1 %  (2)

planets with a surface: 983
no giant, surface hidden by an envelope: 6 (0.4 %)
  ice-world              2
  super-earth            4

surface liquid (983 planets with a surface)
Hydrocarbons           0.7 %  (7)
Lava                   1.5 %  (15)
Nitrogen               4.0 %  (39)
None                  89.4 %  (879)
Water                  4.4 %  (43)

tectonic regime (983 planets with a surface)
Episodic              21.3 %  (209)
HeatPipe               3.2 %  (31)
Plates                34.1 %  (335)
Stagnant              41.5 %  (408)

surface age, Ga, by class and regime (planets with a surface)
class               regime         n  median    mean
hydrocarbon-world   Stagnant       7   0.580   0.591
ice-world           Plates       257   0.351   0.332
ice-world           Stagnant     190   0.268   1.396
lava-world          Episodic       9   0.443   0.480
lava-world          HeatPipe       1   0.000   0.000
lava-world          Stagnant       5   4.600   3.603
ocean-world         HeatPipe       1   0.000   0.000
ocean-world         Plates         5   0.507   0.464
rocky               Episodic     130   0.545   0.544
rocky               Plates        63   0.376   0.379
rocky               Stagnant     206   4.569   3.625
runaway-greenhouse  Episodic      55   0.521   0.520
runaway-greenhouse  HeatPipe       8   0.001   0.001
steam-world         Episodic       2   0.000   0.000
super-earth         Episodic      13   0.555   0.571
super-earth         Plates        10   0.504   0.450
volcanic-world      HeatPipe      21   0.000   0.000
all                              983           1.283

runaways: 383 by the insolation limit, 0 boiled; of the runaway-greenhouse class: 63 by the limit, 0 boiled
boils whose leftover water condensed again: 0
wet, not in runaway and past 647 K: 0
runaways by steam column (other classes / steam worlds, median K), steam-world line 2206.3999999999996 bar:
        <1 bar:  375 /    0  502 K
      1-10 bar:    2 /    0  410 K
    10-1e2 bar:    3 /    0  2148 K
   1e2-1e3 bar:    1 /    0  1741 K
   1e3-1e4 bar:    0 /    0  NaN K
   1e4-1e5 bar:    0 /    0  NaN K
     >=1e5 bar:    0 /    2  1796 K

life: 1.8 % of planets with a surface (18), 1.5 % oxygenated (15)

snowballs / planets with liquid water, by insolation (Earth's = 1)
  S     >1.1:    0 /    0
  S  0.9-1.1:    0 /    4
  S  0.7-0.9:    0 /   11
  S  0.5-0.7:    6 /    9
  S 0.36-0.5:    1 /   11
  S    <0.36:    0 /    8

methane: 0 planets under 150 K of equilibrium warmed past 273 K with methane; 7 hydrocarbon liquids (least CH4 0.0212 bar), 0 under too little methane to condense

radius histogram, period under 100 days (818 planets)
 0.00-0.25      0.0 %  (0)
 0.25-0.50      8.3 %  (68)
 0.50-0.75     21.4 %  (175)
 0.75-1.00     19.1 %  (156)
 1.00-1.25     13.4 %  (110)
 1.25-1.50      6.7 %  (55)
 1.50-1.75      3.3 %  (27)
 1.75-2.00      2.0 %  (16)
 2.00-2.25      2.8 %  (23)
 2.25-2.50      2.7 %  (22)
 2.50-2.75      3.5 %  (29)
 2.75-3.00      1.1 %  (9)
 3.00-3.25      0.9 %  (7)
 3.25-3.50      2.0 %  (16)
 3.50-3.75      1.6 %  (13)
 3.75-4.00      1.5 %  (12)
 4.00-4.25      0.9 %  (7)
 4.25-4.50      1.3 %  (11)
 4.50-4.75      1.3 %  (11)
 4.75-5.00 +    6.2 %  (51)

classes, period under 100 days (818 planets)
gas-giant              0.9 %  (7)
hot-jupiter            0.2 %  (2)
hot-neptune            5.3 %  (43)
ice-giant              5.7 %  (47)
ice-world             14.1 %  (115)
lava-world             1.8 %  (15)
mini-neptune          16.0 %  (131)
ocean-world            0.7 %  (6)
rocky                 43.2 %  (353)
runaway-greenhouse     6.6 %  (54)
steam-world            0.2 %  (2)
super-earth            2.7 %  (22)
volcanic-world         2.6 %  (21)
```

What it shows, plainly (against the census of lot 1, the grey column):

- **Steam worlds** are 0.1 % of the planets (2 of 1552), both far over
  100 000 bar of steam (median 1796 K at the surface, 630 440 bar; 2032 K
  on the grey column, whose steam had no window). They are the only
  runaways above 1e5 bar; the 381 other runaways hold under 1e3 bar (375
  of them under 1 bar of steam) and stay `runaway-greenhouse` or another
  class.
- **Runaway greenhouses** are 4.1 % (63, 60 before), all by the
  insolation limit (none boiled): median 650 K under 52.5 bar (842 K
  on the grey column). No boil condensed again and no wet planet is left past 647 K
  out of a runaway.
- **Water** is the surface liquid of 4.4 % of the planets with a
  surface (43, 29 before), and **nitrogen** (a liquid since lot 3C-1)
  of 4.0 % (39). The ice worlds' median temperature is 70 K (91 K
  before).
- **Snowballs** are 7, all between 0.36 and 0.7 S⊕ (6 of them between
  0.5 and 0.7), against 43 planets with liquid water; none of the 15
  wet planets above 0.7 S⊕ drew one.
- **Radius valley.** With the close-in planets (818 with a period under
  100 days) the histogram dips at 1.50-2.00 R⊕ (3.3 % and 2.0 %)
  between the rocky peak at 0.5-1.0 R⊕ and a second hump at 2.0-3.0 R⊕
  (2.8, 2.7 and 3.5 % in the bins from 2.00 to 2.75), and 39.6 % of all
  planets are above 1.5 R⊕. The model was not tuned to produce a valley.
- **Mini-Neptunes** are 18.9 % (293) and hot Neptunes 2.8 % (43): the
  class mix counts the envelope classes the radius histogram reads.
- **Lava worlds** are 1.0 % (15), airless dry rocks at a median 1777 K,
  and volcanic worlds 1.4 % (21), all in the heat-pipe regime.
- **Hydrocarbon worlds** are 0.5 % (7), small icy bodies (median
  0.137 M⊕) far from their stars (median 3.9 AU) under 2.5 bar at 101 K;
  none is a methane world warmed past 273 K, and none holds too little
  methane to condense (the least, 0.021 bar).
- **Ocean worlds** are 0.4 % (6), held at 288 K by their thermostat under
  a median 10.0 bar.
- **Surfaces hidden by an envelope**: 6 planets that are no giant (0.4 %),
  2 ice worlds and 4 super-Earths.
- **Tectonic regimes** over the 983 planets with a surface: plates
  34.1 %, stagnant lid 41.5 %, episodic 21.3 %, heat pipe 3.2 %
  (unchanged).
- **Surface liquid**: none for 89.4 %, water 4.4 % (43), nitrogen 4.0 %
  (39), lava 1.5 % (15) and hydrocarbons 0.7 % (7).
- **Life** arises on 1.8 % of the planets with a surface (18, 11
  before), 1.5 % with oxygen (15, 7 before): more planets keep water.

## Sources

Every reference cited above, in alphabetical order. The venue and the
DOI are the ones the text gives; an entry without them is cited without
them above. How far each one was read (abstract only, as quoted by
another paper, from memory) is said where it is used.

- Aguichine, Mousis, Deleuil and Marcq 2021, *ApJ* 914, 84,
  doi:10.3847/1538-4357/abfa99, arXiv:2105.01102, irradiated ocean
  planets, their grid and Eq. 9 (read; fits on Zenodo, record
  4552188).
- Albarède 1998, Earth's potassium possibly off by a factor of two (as
  Marty 2012, p. 15, quotes it).
- Allègre, Hofmann and O'Nions 1996, *Geophys. Res. Lett.* 23, 3555,
  doi:10.1029/96GL03373, about half of Earth's ⁴⁰Ar still in the solid
  Earth (abstract read).
- Allwood, Rosing, Flannery, Hurowitz and Heirwegh 2018, *Nature* 563,
  241, doi:10.1038/s41586-018-0610-4, the Isua "stromatolites" as
  deformation (abstract read).
- Anderson et al. 2011, doi:10.1126/science.1211001, Mercury's
  dipole.
- Anderson, Mousis and Ronnet 2021, *PSJ*, arXiv:2102.03230, Titan's
  and Enceladus's building blocks in Saturn's circumplanetary disc
  (abstract and § 1-3 read).
- Andrault et al. 2018, *Nature Geosci.* 11, 139,
  doi:10.1038/s41561-017-0053-9, a mantle's low-pressure solidus and
  liquidus, 1400 and 1950 K (as Selsis et al. 2023 quote them; not
  read).
- Andrews and Williams 2007, *ApJ* 659, 705, the average disc
  temperature profile (as Öberg et al. 2011 adopt it).
- Angus, de Reuck et al. 1979, nitrogen's triple point, through
  the NIST Chemistry WebBook.
- Arevalo, McDonough and Luong 2009, *Earth Planet. Sci. Lett.* 278,
  361, potassium of the silicate Earth, 280 ± 60 ppm at 1σ (as Marty
  2012, p. 15, quotes it; 280 ± 120 µg/g in the abstract, from a K/U of
  13 800 ± 2600 at 2σ), and
  the continents' ⁴⁰Ar.
- Armstrong et al. 2020, *Nature* 583, 39, arXiv:2003.10314, "A remnant
  planetary core in the hot-Neptune desert", TOI-849 b.
- Atake and Chihara 1976, ethane's triple point (90.341 K) and
  enthalpy of fusion (0.583 kJ/mol), through the NIST Chemistry
  WebBook.
- Atreya, Donahue and Kuhn 1978, *Science* 201, 611,
  doi:10.1126/science.201.4356.611, Titan's N₂ from NH₃.
- Atreya, Trainer, Franz, Wong et al. 2013, *Geophys. Res. Lett.* 40,
  5605, doi:10.1002/2013GL057763, Mars's ³⁶Ar/³⁸Ar and its argon loss
  (abstract read).
- Avice and Marty 2020, *Space Sci. Rev.* 216, 36,
  doi:10.1007/s11214-020-00655-0, arXiv:2003.11431, the air's ⁴⁰Ar/³⁶Ar
  (read).
- Avice, Parai, Jacobson, Labidi et al. 2022, *Space Sci. Rev.* 218,
  60, doi:10.1007/s11214-022-00929-9, arXiv:2210.03176, Venus's argon,
  Table 1 (read).
- Bailey, Ahlsved and Meadows 2011, arXiv:1102.2554, Titan's surface
  albedo in the methane windows (read).
- Balsiger, Altwegg, Bar-Nun, Berthelier et al. 2015, *Sci. Adv.* 1,
  e1500377, doi:10.1126/sciadv.1500377, argon in comet 67P (read in
  PMC4643765).
- Barnes, Mullins, Goldblatt, Meadows, Kasting and Heller 2013,
  *Astrobiology* 13, 225, doi:10.1089/ast.2012.0851, arXiv:1203.5104v2,
  tidal heat as a runaway trigger, § 2 (read).
- Baraffe, Chabrier and Barman 2008, *A&A* 482, 315,
  doi:10.1051/0004-6361:20079321, arXiv:0802.1810, the radius of giants
  by heavy-element fraction, and the irradiated tracks of the first
  author's PLANET08 page (read; the giants after the escape).
- Baraffe et al. 2015, the luminosity of low-mass stars at the ZAMS.
- Barrett and Meyer 1965, *J. Chem. Phys.* 42, 107,
  doi:10.1063/1.1695654, the argon-nitrogen phase diagram (abstract
  read).
- Bell, Boehnke, Harrison and Mao 2015, *PNAS* 112, 14518,
  doi:10.1073/pnas.1517557112, carbon in a 4.10 Ga zircon (abstract
  read).
- Bell, Wronski, Quoilin and Lemort 2014, *Ind. Eng. Chem. Res.* 53,
  2498, doi:10.1021/ie4033999, CoolProp, whose saturation ancillaries
  give argon's liquid vapour pressure.
- Berger, Schlieder, Huber and Barclay 2023, arXiv:2302.00009, the
  radius valley's slope with insolation and stellar mass (abstract read).
- Bertrand et al. 2022, *Icarus* 373, 114764, Triton.
- Birch, Hayes and Perron 2025, "Titan's Fluvial & Lacustrine
  Landscapes", arXiv:2502.02556, § III.1, the volume of Titan's lakes
  and seas against its air's methane (read).
- Biver et al. 2022, *Comets III*, arXiv:2207.04800, Table 3.
- Blakley et al. 2024, *Planet. Space Sci.*,
  doi:10.1016/j.pss.2024.105863, arXiv:2403.09917, NH₃'s sublimation
  pressure at 80 to 120 K.
- Bockelée-Morvan et al. 2024, arXiv:2310.13982, Ganymede's CO₂ is
  trapped in a host material, not pure ice (partly read).
- Bono et al. 2019, the age of Earth's inner core.
- Borucki et al. 2011, *ApJ* 736, 19, doi:10.1088/0004-637X/736/1/19,
  arXiv:1102.0541, the Kepler size classes (read).
- Borysow and Frommhold 1987, *Astrophys. J.* 318, 940,
  doi:10.1086/165426, the CH₄–CH₄ pairs of HITRAN's `CH4-CH4_2011.cia`
  (through HITRAN's references, not read).
- Boukrouche, Lichtenberg and Pierrehumbert 2021, *ApJ* 919, 130,
  doi:10.3847/1538-4357/ac1345, arXiv:2107.14150, the end of the
  plateau (Fig. 9), the surface light that escapes a steam column
  (`SCFF`, § 4.2 and Appendix A) and the post-runaway equilibrium
  (§ 4.3; read).
- Bower, Kitzmann, Wolf, Sanan, Dorn and Oza 2019, *A&A* 631, A103,
  doi:10.1051/0004-6361/201935710, arXiv:1904.08300, the water a molten
  mantle keeps from its atmosphere (abstract read).
- Budyko 1969, *Tellus* 21, 611, doi:10.3402/tellusa.v21i5.10109, the
  ice cover's edge (read).
- Bullock and Grinspoon 2001, doi:10.1006/icar.2000.6570,
  Venus's SO₂.
- Buratti et al. 2017, *Icarus* 287, 207, doi:10.1016/j.icarus.2016.11.012,
  Pluto's Bond albedo (read in arXiv:1604.06129).
- Caldiroli et al. 2022, *A&A* 663, A122,
  doi:10.1051/0004-6361/202142763, "Irradiation-driven escape of
  primordial planetary atmospheres II", arXiv:2112.00744, abstract (read
  through study 75).
- Carlson 1999, *Science* 283, 820,
  doi:10.1126/science.283.5403.820.
- Castelli and Kurucz 2003, IAU Symp. 210, A20, arXiv:astro-ph/0405087,
  ATLAS9 `ck04models`: the Balmer share above 12 000 K.
- CERES Science Team 2018, *CERES_EBAF_Ed4.0 Data Quality Summary*,
  Table 6-1 and § 4.4, Earth's outgoing longwave 2005-2015 and its
  uncertainty (read; study 32).
- Charette and Smith 2010, *Oceanography* 23(2), 112,
  doi:10.5670/oceanog.2010.51, Table 1, the volume and area of Earth's
  ocean (read).
- Charnay et al. 2013, doi:10.1002/jgrd.50808.
- Charnay et al. 2015, *Nature Geosci.* 8, 362, doi:10.1038/ngeo2406,
  arXiv:1504.03404, Titan's dunes (model section
  read).
- Charnay, Forget, Tobie, Sotin and Wordsworth 2014, "Titan's past and
  future: 3D modeling of a pure nitrogen atmosphere and geological
  implications", *Icarus* 241, 269, doi:10.1016/j.icarus.2014.07.009
  (arXiv:1407.1791, read for study 38: §2, §4.2, §4.3, Table 2).
- Chen, Aziz and Lim 1971, *Can. J. Phys.* 49, 1569,
  doi:10.1139/p71-183, the vapour pressure of solid argon (record only).
- Chistikov et al. 2019, *J. Chem. Phys.* 151 (19),
  doi:10.1063/1.5125756, the N₂–N₂ roto-translational pairs of HITRAN's
  `N2-N2_2021.cia` (through HITRAN's references, not read).
- Christensen 2006, doi:10.1038/nature05342, the deep dynamo.
- Christensen 2010, doi:10.1007/s11214-009-9553-2, the energy-flux
  scaling of the field.
- Christensen, Holzwarth and Reiners 2009,
  doi:10.1038/nature07626.
- CIAAW, *Abridged standard atomic weights* 2024, argon's 39.95 g/mol
  (as radiative-transfer.md reads it), and the potassium page of
  ciaaw.org, potassium's standard atomic weight 39.0983(1) (read for
  study 29).
- Connelly et al. 2012, *Science* 338, 651, doi:10.1126/science.1226919,
  the age of the CAIs, 4567.30 ± 0.16 Myr (abstract read).
- CoolProp, `dev/fluids/Argon.json` (read 2026-11-25): Tegeler et al.
  1999's triple and critical points and the ancillary `pS` of argon's
  liquid vapour pressure (its largest error 0.0077 %).
- Cooper et al. 2001, *Icarus* 149, 133, doi:10.1006/icar.2000.6498.
- Courtin, Gautier and McKay 1995, Titan's collision-induced
  bands.
- Coustenis et al. 2010, doi:10.1016/j.icarus.2009.11.027, Titan's CO₂.
- Cowan and Abbot 2014, doi:10.1088/0004-637X/781/1/27,
  arXiv:1401.0720, Table 1: Earth's ocean as a share of its mass; § 2.4
  and Eq. 11: the basins' capacity (read in full, study 27).
- Cruikshank et al. 1993, *Science* 261, 742, Triton's CO₂ ice.
- Dai 2006, *J. Climate* 19, 3589, doi:10.1175/JCLI3816.1, Earth's
  surface relative humidity (abstract read).
- Davies, Carter, Root, Kraus, Spaulding, Stewart and Jacobsen 2020,
  *J. Geophys. Res. Planets* 125, e2019JE006227,
  doi:10.1029/2019JE006227, arXiv:2002.00998, forsterite's 1-bar
  boiling point, 3300 ± 300 K, and silica's, 3127 K (Chase 1998, as
  they quote it) (§ 3.1 read).
- de Kok et al. 2007, Titan's CO₂ from Cassini CIRS.
- Dello Russo et al. 2016, cometary abundances, as updated in Biver et
  al. 2022.
- Dodd et al. 2017, *Nature* 543, 60, doi:10.1038/nature21377,
  Nuvvuagittuq microfossils (abstract read).
- Domalski and Hearing 1996, the enthalpy of melting of ethane (2.79
  kJ/mol at 89.5 K), through the NIST Chemistry WebBook.
- Dorn, Noack and Rozel 2018, *A&A* 614, A18,
  doi:10.1051/0004-6361/201731513, outgassing on stagnant-lid
  super-Earths (abstract, through study 22).
- Douté et al. 2001, *Icarus* 149, 107, Io's SO₂ frost.
- Drii and Rabinovich 1966, argon's liquid vapour pressure (Antoine fit,
  83.78 to 150.72 K), through the NIST Chemistry WebBook (read).
- Driscoll and Barnes 2015, doi:10.1089/ast.2015.1325.
- Dunaeva, Kronrod and Kuskov 2025, *Sol. Syst. Res.* 59, 73,
  doi:10.1134/S0038094625600088, the organics of Titan's core (abstract
  read).
- Edejer and Thodos 1967, *J. Chem. Eng. Data* 12(2), 206,
  doi:10.1021/je60033a014, the Antoine fit of liquid nitrogen's vapour
  pressure, 63.14 to 126 K, through the NIST Chemistry WebBook; replaced
  by Span et al. 2000, quoted for the comparison.
- Erkaev, Lammer, Kulikov, Langmayr, Selsis, Jaritz and Biernat 2007,
  *A&A* 472, 329, arXiv:astro-ph/0612729, "Roche lobe effects on the
  atmospheric loss of 'Hot Jupiters'", eqs. 5, 8, 11, 13 and Table 1
  (read).
- Erkaev, Scherf, Thaller, Lammer, Mezentsev, Ivanov and Mandt 2020,
  *MNRAS*, arXiv:2010.12342, Titan's N₂ escape and Glein 2015's mass
  balance (read).
- Farcy, Arevalo and McDonough 2020, *J. Geophys. Res. Solid Earth*,
  doi:10.1029/2020JB020245, the K/U of the MORB source (abstract read).
- Fegley and Prinn 1989, doi:10.1038/337055a0, Venus's SO₂ and
  calcite.
- Feistel and Wagner 2007, *Geochim. Cosmochim. Acta* 71, 36, the
  sublimation pressure of water ice, as Lisse et al. 2021 reproduce it.
- Finenko et al. 2022, *Astrophys. J. Suppl.* 258, 33,
  doi:10.3847/1538-4365/ac36d3, the N₂–CH₄ pairs of HITRAN's
  `N2-CH4_2024.cia` (through HITRAN's references, not read).
- Foley, Bercovici and Landuyt 2012, tectonics against
  planet size.
- Fonseca and Lobo 1989, NH₃'s triple-point pressure, through the
  NIST Chemistry WebBook.
- Fortes 2012, Titan's interior models (their water shares as Erkaev et
  al. 2020, Table 2, tabulate them).
- Fossati et al. 2018, *ApJL* 868, L30, arXiv:1811.05460, the XUV of A
  stars and its drop near 8 250 K (#1165; read for study 72).
- Fossati et al. 2021, *A&A* 653, A52, arXiv:2106.11263 (searched for a
  Balmer loss law; read for study 72).
- Fray and Schmitt 2009, *Planet. Space Sci.* 57, 2053,
  doi:10.1016/j.pss.2009.09.011, sublimation pressures (closed; its
  Table 2 read as Lisse et al. 2021 reproduce it, N₂ and argon's
  `Ar-1`).
- Freedman, Marley and Lodders 2008, *ApJS* 174, 504, the opacity at
  the radiative-convective boundary (as Ginzburg et al. 2018 eq. 9 print
  it).
- Fretwell et al. 2013, *The Cryosphere* 7, 375,
  doi:10.5194/tc-7-375-2013, Bedmap2 (read).
- Fulchignoni et al. 2005, *Nature* 438, 785, doi:10.1038/nature04314,
  Titan's surface temperature and pressure.
- Fulton et al. 2017, the radius bins of the census.
- García Muñoz and Schneider 2019, *ApJL* 884, L43,
  doi:10.3847/2041-8213/ab498d, arXiv:1910.00267, Balmer-driven escape
  round hot stars: the band (§ 1), KELT-9's Balmer flux at 1 AU (§ 1),
  the moderate effect round cooler stars (§ 4) (read).
- Gao et al. 2023, *J. Phys. Chem. Ref. Data* 52,
  doi:10.1063/5.0128269, NH₃'s triple-point temperature.
- Giacalone et al. 2022, *ApJL* 935, L10, doi:10.3847/2041-8213/ac80f4,
  arXiv:2208.06396, HD 56414 b, a Neptune of an A star: Table 1 and the
  loss of § 5, the calibration of the Balmer efficiency (read).
- Giacalone and Dressing 2024, *AJ*, arXiv:2411.13363, small close
  planets round A stars (§ 7.2, qualitative; read for study 72).
- Giauque and Stephenson 1938, *J. Am. Chem. Soc.* 60, 1389,
  through the NIST Chemistry WebBook.
- Giles et al. 2024, arXiv:2405.19253, Io's atmosphere from IRTF/TEXES
  spectra.
- Ginzburg, Schlichting and Sari 2016, *ApJ* 825, 29,
  doi:10.3847/0004-637X/825/1/29, arXiv:1512.07925, the boil-off as
  spontaneous mass loss (read).
- Ginzburg, Schlichting and Sari 2018, *MNRAS* 476, 759,
  doi:10.1093/mnras/sty290, arXiv:1708.01621, core-powered mass loss
  (read).
- Glein 2015, *Icarus* 250, 570, doi:10.1016/j.icarus.2015.01.001,
  Titan's N₂ from the NH₃ its interior decomposes (not reached; its
  equations as Erkaev et al. 2020 print them).
- Glein 2023, *Icarus*, arXiv:2306.06350, the origin of Pluto's N₂ and
  the 30 K N₂ trapping (read).
- Glein and Shock 2013, *Geochim. Cosmochim. Acta* 115, 217,
  doi:10.1016/j.gca.2013.03.030, Titan's seas (full text read).
- Goldblatt 2015, doi:10.1089/ast.2014.1268.
- Goldblatt et al. 2009,
  doi:10.1038/ngeo692, nitrogen and Earth's temperature.
- Goldblatt, Robinson, Zahnle and Crisp 2013,
  doi:10.1038/ngeo1892, the moist limit, the steam state and its
  bistability (accepted manuscript, UVic repository, read); corrigendum
  doi:10.1038/ngeo2296 (read: 286 W/m² absorbed, not 294).
- Gosman, McCarty et al. 1969, argon's triple point, 83.8 K and 0.689
  bar, through the NIST Chemistry WebBook (read).
- Graham, Lichtenberg and Pierrehumbert 2022, "CO2 ocean bistability on
  terrestrial exoplanets", *JGR Planets* 127, e2022JE007456,
  doi:10.1029/2022JE007456: CO₂ added past its saturation condenses on
  the surface (§3.2); Wiki study 85.
- Gray and Nagel 1989, the limit of the convective envelope.
- Guillot 2010, *A&A* 520, A27, doi:10.1051/0004-6361/200913396,
  arXiv:1006.4702, the grey irradiated atmosphere and its deep
  temperature (§ 2 and Eq. 49 read).
- Gupta and Schlichting 2019, *MNRAS* 487, 24, doi:10.1093/mnras/stz1230,
  arXiv:1811.03202, core-powered mass loss and the valley's slope
  (read).
- Gupta and Schlichting 2020, *MNRAS*, doi:10.1093/mnras/staa315,
  arXiv:1907.03732, its dependence on the host (read).
- Gurrola 1995, PhD thesis, Stanford University, Triton's surface
  pressure from the Voyager 2 radio occultation, 14 ± 1 µbar (not
  reached; as Sicardy et al. 2024 quote it).
- Hall et al. 1995 and 1998, the O₂ of Europa and Ganymede.
- Hamano, Abe and Genda 2013, *Nature* 497, 607, doi:10.1038/nature12163,
  the steam over a magma ocean (abstract read).
- Hamano et al. 2015, doi:10.1088/0004-637X/806/2/216.
- Hapke 1981, *JGR* 86, 3039.
- Han and Lora 2025, *Planet. Sci. J.*, accepted, arXiv:2506.23477, the
  Titan Atmospheric Model's surface albedo (§ 2 read).
- Haqq-Misra, Kopparapu, Batalha, Harman and Kasting 2016, *ApJ* 827,
  120, doi:10.3847/0004-637X/827/2/120, limit cycles near the outer
  edge of the habitable zone (cited for the departure of #729; title
  and venue checked, not read).
- Hayashi 1981, *Prog. Theor. Phys. Suppl.* 70, 35,
  doi:10.1143/PTPS.70.35, eq. 2.3, the thin disc's `T ∝ L^¼` (not
  reached; as Ida & Lin 2005 and Kennedy & Kenyon 2008 quote it).
- Hayes 2016, *Annu. Rev. Earth Planet. Sci.* 44, 57,
  doi:10.1146/annurev-earth-060115-012247, Titan's lakes and seas (as
  Birch, Hayes and Perron 2025 quote it).
- Husser et al. 2013, *A&A* 553, A6, doi:10.1051/0004-6361/201219058,
  PHOENIX-ACES-AGSS-COND-2011: the Balmer share to 12 000 K.
- Hébrard, Lecavelier des Etangs, Vidal-Madjar, Désert and Ferlet 2004,
  proceedings of the XIXth IAP Colloquium, arXiv:astro-ph/0312384,
  "Evaporation rate of hot Jupiters and formation of Chthonian planets".
- Henderson-Sellers and Wilson 1983, *Rev. Geophys.* 21, 1743,
  doi:10.1029/RG021i008p01743, surface albedos (abstract read).
- Hillier et al. 1990, *Science* 250, 419,
  doi:10.1126/science.250.4979.419, Triton's Bond albedo (abstract read).
- Hillier, Helfenstein, Verbiscer and Veverka 1991, "Voyager
  photometry of Triton: haze and surface photometric properties", *J.
  Geophys. Res.* 96, doi:10.1029/91JA01736, Triton's bolometric albedo
  and emissivity (abstract read).
- Hoffman et al. 2017, doi:10.1126/sciadv.1600983.
- Hörst, Vuitton and Yelle 2008, doi:10.1029/2008JE003135.
- Hogan and Matricardi 2020, *Geosci. Model Dev.* 13, 6501,
  doi:10.5194/gmd-13-6501-2020, Table 4, the longwave of each
  minor gas by line-by-line (read; study 32).
- Howett et al. 2010, Enceladus's albedo (as Li et al. 2023 quote it).
- Huebner, Keady and Lyon 1992, *Astrophys. Space Sci.*
  195, 1, photo-ionisation rates.
- Hutchins and Jakosky 1996, *J. Geophys. Res.* 101, 14933,
  doi:10.1029/96JE00860, Mars's argon sputtered (abstract read).
- Ida and Lin 2005, *ApJ* 626, 1045, doi:10.1086/429953,
  arXiv:astro-ph/0502566, eq. 4 and the text of eq. 12: the ice line of
  Hayashi's thin disc at 170 K.
- Incropera, DeWitt, Bergman and Lavine 2007, *Fundamentals of Heat
  and Mass Transfer*, 6th ed., Wiley, Table 12.1, the black body's
  share under a wavelength, `F(0→λT)` (the test of the column past
  5000 cm⁻¹, study 41).
- Jackson, Davis and Wheatley 2012, *MNRAS* 422, 2024,
  Table 2.
- Jakosky and Carr 1985, *Nature* 315, 559, doi:10.1038/315559a0,
  ice at low latitudes at high obliquity (an OCR of the scan read; study 60).
- Jakosky, Slipski, Benna, Mahaffy et al. 2017, *Science* 355, 1408,
  doi:10.1126/science.aai7721, 66 % of Mars's argon lost (abstract
  read).
- Javaux 2019, *Nature* 572, 451, doi:10.1038/s41586-019-1436-4, the
  earliest traces of life, a review (abstract read).
- Jennings et al. 2011, *ApJL* 737, L15,
  doi:10.1088/2041-8205/737/1/L15, Titan's surface temperatures (read).
- Jin et al. 2004, *Geophys. Res. Lett.* 31(22), doi:10.1029/2004GL021180,
  ocean surface albedo (abstract read).
- Jochum et al. 1983, a silicate Earth K/U of about 12 000 (as Marty
  2012, p. 15, quotes it).
- Johnson 1990, *Energetic Charged-Particle Interactions with
  Atmospheres and Surfaces*.
- Johnson 2004, *ApJ* 609, L99, doi:10.1086/422912, the Galilean moons' and
  Titan's losses to the plasma (read).
- Johnson et al. 2004, "Radiation effects on the surfaces of the
  Galilean satellites", in *Jupiter: The Planet, Satellites and
  Magnetosphere*, ch. 20.
- Johnson and Goldblatt 2015, doi:10.1016/j.earscirev.2015.05.006,
  Earth's nitrogen.
- Johnstone et al. 2021, *A&A* 649, A96,
  doi:10.1051/0004-6361/202038407.
- Kadoya and Tajika 2014, *ApJ* 790, 107,
  doi:10.1088/0004-637X/790/2/107, the climate of Earth-like planets
  across the habitable zone with volcanic CO₂ degassing (cited for the
  departure of #729 and the thaw search of #731; title and venue
  checked, not read).
- Karkoschka 2001, *Icarus* 151, 51, doi:10.1006/icar.2001.6596, albedos of the
  Uranian moons (Table VII read).
- Karwat 1924, NH₃'s sublimation pressure at 162.39 K, through Fray
  and Schmitt 2009 as Blakley et al. 2024 quote it.
- Kasting group, CLIMA, public as `VirtualPlanetaryLaboratory/atmos` on
  GitHub (`CLIMA/CONVEC/convec.f`): code, not a reviewed text; its
  pseudo-adiabat over an air saturated at most (Wiki study 85).
- Kasting 1988, *Icarus* 74, 472, doi:10.1016/0019-1035(88)90116-9,
  runaway and moist greenhouses, § 3a, 3d and 4, Figs. 4, 7 and 13
  (read, Zenodo record 1253896).
- Kasting 1991, Appendix B, CO₂'s pseudo-adiabat.
- Kaula 1999, *Icarus* 139, 32, Venus's ⁴⁰Ar, (1.61 ± 0.54)e16 kg (as
  Warren and Kite 2023 quote it).
- Kelemen and Manning 2015, doi:10.1073/pnas.1507889112,
  carbon recycling.
- Kennedy and Kenyon 2008, *ApJ* 673, doi:10.1086/524130,
  arXiv:0710.1065, p. 3 and Fig. 1: the snow line at 170 K moving inward
  with time, and why it differs from Ida & Lin's.
- Kiehl and Trenberth 1997, *Bull. Am. Meteorol. Soc.* 78, 197,
  doi:10.1175/1520-0477(1997)078<0197:EAGMEB>2.0.CO;2, Table 3, the
  clear-sky longwave by gas (read; study 32).
- Kite and Ford 2018, *ApJ* 864, 75,
  doi:10.3847/1538-4357/aad6e0, waterworlds.
- Kite, Fegley, Schaefer and Gaidos 2016, *ApJ* 828, 80,
  doi:10.3847/0004-637X/828/2/80, arXiv:1606.06740 (read).
- Kite, Manga and Gaidos 2009,
  doi:10.1088/0004-637X/700/2/1732, the outgassing of lids and plates.
- Kivelson et al. 2004, in *Jupiter: The Planet, Satellites and
  Magnetosphere*, ch. 21.
- Koll and Cronin 2018, *PNAS* 115, 10293, doi:10.1073/pnas.1809868115,
  Earth's clear-sky feedback near 2.2 W/m²/K (read; study 32).
- Kopparapu et al. 2013, doi:10.1088/0004-637X/765/2/131.
- Kopparapu et al. 2014, doi:10.1088/2041-8205/787/2/L29, the
  runaway limit and the maximum-greenhouse row (the outer edge).
- Korenaga 2010, plate tectonics against planet size.
- Korenaga, Planavsky and Evans 2017, *Phil. Trans. R. Soc. A* 375,
  20150393, doi:10.1098/rsta.2015.0393, §2a: Earth's water by
  reservoir.
- Kossert et al. 2022, *Appl. Radiat. Isot.* 188, 110362, the
  electron-capture branch of ⁴⁰K (as Mougeot 2025 cites it).
- Krasnopolsky 2012, doi:10.1016/j.icarus.2011.10.019, Mars's SO₂
  limit.
- Krissansen-Totton, Fortney and Nimmo 2021, *Planet. Sci. J.* 2, 216,
  doi:10.3847/PSJ/ac2580, the argon degassing law of their Appendix A.3
  (read, open access).
- Kronrod, Dunaeva, Gudkova and Kuskov 2020, *Solar System Research* 54,
  405, doi:10.1134/S0038094620050044, Titan's rock of L/LL type (abstract
  read).
- Kurokawa and Nakamoto 2014, *ApJ* 783, 54, arXiv:1401.2511, runaway
  escape of close giants with small cores (read).
- Kuskov and Kronrod 2006, COSPAR2006-A-00761, the Galilean moons' rock
  close to L/LL chondrites (abstract read).
- Lacis and Oinas 1991, *J. Geophys. Res.* 96, 9027,
  doi:10.1029/90JD01945, the random overlap of the g-points.
- Lacis et al. 2010, doi:10.1126/science.1190653.
- Lainey et al. 2009, doi:10.1038/nature08108, Io's tidal
  dissipation.
- Lammer et al. 2014, *MNRAS*, arXiv:1401.2765, nebula-captured
  hydrogen envelopes of 0.1 to 5 M⊕: Tables 1 to 3 (the largest
  envelope of a 1 M⊕ core, 2.5 % of the planet's mass, Table 1) and
  Table 5 (read).
- Lay, Hernlund and Buffett 2008, doi:10.1038/ngeo.2007.44,
  the core's heat flow.
- Lange et al. 2026, arXiv:2604.14374, Europa's Bond albedo from Galileo's
  photopolarimeter-radiometer (abstract read).
- Lebonnois and Schubert 2017, "The deep atmosphere of Venus and the
  possible role of density-driven separation of CO2 and N2", *Nature
  Geoscience* 10, 473, doi:10.1038/ngeo2971: Venus's supercritical air
  (*The CO₂ a surface keeps*; Wiki study 85).
- Lefèvre et al. 2026, *JGR Planets* 131, e2025JE009614,
  arXiv:2610.35251 (§§ 2 and 3 read).
- Lecavelier des Etangs 2007, *A&A* 461, 1185, doi:10.1051/0004-6361:20065014,
  arXiv:astro-ph/0609744, energy-limited escape and evaporation remnants.
- Leconte, Forget, Charnay, Wordsworth, Selsis, Millour and Spiga 2013,
  *A&A* 554, A69, doi:10.1051/0004-6361/201321317, arXiv:1303.7079,
  water cold-trapped on land planets (full text read; study 60).
- Lee, Marti, Severinghaus, Kawamura et al. 2006, *Geochim. Cosmochim.
  Acta* 70, 4507, doi:10.1016/j.gca.2006.06.1563, the air's argon
  isotopes (as Avice and Marty 2020 quote it).
- Lellouch, de Bergh, Sicardy, Ferron and Käufl 2010, *Astron.
  Astrophys.* 512, L8, doi:10.1051/0004-6361/201014339, arXiv:1003.2866,
  Triton's CO and the pictures of surface-atmosphere exchange, § 3
  (read).
- Leming and Pollack 1970, Lee, Fuks and Bigeleisen 1970, Levenson
  1967, Chen et al. 1978, Ancsin 1973, Boato et al. 1961, Clark et al.
  1951, Flubacher et al. 1961, Freeman and Halsey 1956, Regnier 1972:
  argon's sublimation pressures (as Xiao et al. 2025, Table 6, list
  them).
- Lemmon et al. 2013, ethane's triple point (90.4 K), as Richardson,
  Hartwig and Leachman 2019 quote it (not re-read).
- Lichtenberg, Bower, Hammond, Boukrouche, Sanan, Tsai and
  Pierrehumbert 2021, *J. Geophys. Res. Planets* 126, e2020JE006711,
  doi:10.1029/2020JE006711, arXiv:2101.10991, a magma ocean under its
  atmosphere, k-tables over 1-30 000 cm⁻¹ and 100-4000 K, and where
  its steam and CO₂ cool (§ 2 and 3 read).
- Lichtenegger, Dyadechkin, Scherf, Lammer et al. 2022,
  arXiv:2105.09789, Mars's non-thermal escape and its argon isotopes,
  eq. 32 (read).
- Lillis et al. 2013, Mars's dynamo.
- Lineweaver and Davis 2002, *Astrobiology* 2, 293,
  doi:10.1089/153110702762027871, arXiv:astro-ph/0205014, the rapidity
  of biogenesis (read).
- Lipiński et al. 2007, *Int. J. Thermophys.* 28, 1904,
  doi:10.1007/s10765-007-0267-y, nitrogen's alpha-beta transition
  (closed).
- Lisse et al. 2021, *Icarus* 356, 114072,
  doi:10.1016/j.icarus.2020.114072, supplementary Table 2 (read, and
  its appendix Table 2 in arXiv:2009.02277, argon's row read
  2026-11-25).
- Lodders 2021, *Space Sci. Rev.* 217, 44, Table 1, U, Th and K of the L and
  LL chondrites (read).
- Loeb et al. 2020, *J. Climate* 33, 61, doi:10.1175/JCLI-D-19-0381.1,
  Table 3, CERES's clear sky of the same air without its clouds
  (read; study 32).
- Lopez and Fortney 2014, *ApJ* 792, 1, arXiv:1311.0329, eq. 1 (a
  rocky core's radius, `R ∝ M^(1/4)`) and Tables 2 to 4 (the envelope's
  thickness, through `science::envelope`).
- Lora and Ádámkovics 2017, arXiv:1610.06277, Titan's near-surface
  methane humidity (read).
- Lyons, Reinhard and Planavsky 2014, *Nature* 506, 307,
  doi:10.1038/nature13068, the Great Oxidation Event and the
  Proterozoic's low O₂ (read in full, the authors' lab copy through the
  Internet Archive; study 27).
- Lyubetskaya and Korenaga 2007; McDonough and Arevalo 2008; Palme and
  O'Neill 2014: models of the primitive mantle's potassium (as Wang,
  Lineweaver and Ireland 2018 combine them).
- Madeleine, Forget, Head, Levrard, Montmessin and Millour 2009,
  *Icarus* 203, 390, doi:10.1016/j.icarus.2009.04.037, Mars's
  glaciations with obliquity (full text read; study 60).
- Mahaffy, Webster, Atreya, Franz et al. 2013, *Science* 341, 263,
  doi:10.1126/science.1237966, Mars's air from Curiosity (abstract
  read).
- Mandt, Waite, Teolis et al. 2012, *ApJ* 749, 160,
  doi:10.1088/0004-637X/749/2/160, Titan's methane ¹²C/¹³C from Cassini
  INMS and the age of its present methane.
- Mandt, Mousis, Lunine and Gautier 2014, *ApJ Letters*
  788, L24, doi:10.1088/2041-8205/788/2/L24.
- Manabe and Wetherald 1967, *J. Atmos. Sci.* 24, 241,
  doi:10.1175/1520-0469(1967)024<0241:TEOTAW>2.0.CO;2 (read in study 33
  in the scan GFDL hosts: eq. 2, the surface humidity 0.77 fitted to
  observed hemispheric means, Fig. 3).
- Marcq et al. 2008, Venus's SO₂ below the clouds.
- Marty 2012, *Earth Planet. Sci. Lett.* 313-314, 56-66,
  doi:10.1016/j.epsl.2011.10.040, carbon in the mantle; Earth's bulk
  water, p. 18 of the arXiv author copy (arXiv:1405.6336); Earth's
  nitrogen chondritic (as cited by Scherf et al. 2020, § 1); the air's
  ³⁸Ar/³⁶Ar (p. 9) and the ⁴⁰Ar mass balance (p. 15, read).
- Lellouch, Stansberry, Emery, Grundy and Cruikshank 2011, "Thermal
  properties of Pluto's and Charon's surfaces from Spitzer
  observations", *Icarus* 214, 701-716, the N₂ ice emissivity 0.8 (not
  read; cited through Meza et al. 2019).
- Li et al. 2023, *Icarus* 394, 115429, Enceladus's Bond albedo.
- Levi, Sasselov and Podolak 2014, arXiv:1407.7779, the melting of methane
  clathrate under pressure (eq. 12) and its dissociation pressure at 150 K,
  about 6 kPa.
- Levi, Sasselov and Podolak 2017, arXiv:1609.08185, a CO₂ clathrate
  holds 5.75 H₂O per CO₂ at full occupancy (read).
- McDonough 2003, *Treatise on Geochemistry* 2.15.
- McEwen et al. 1998, *Science* 281, 87, Io's lavas.
- McGehee and Lehman 2012, *SIAM J. Appl. Dyn. Syst.* 11(2), 684,
  the annual insolation integral (cited by Nadeau and McGehee).
- McKay, Pollack and Courtin 1991,
  doi:10.1126/science.11538492, Titan's greenhouse.
- Meador and Weaver 1980, *J. Atmos. Sci.* 37, 630,
  doi:10.1175/1520-0469(1980)037<0630:TSATRT>2.0.CO;2, the two-stream
  layer whose conservative limit lets the ground's light out past
  0.6 µm.
- Menou 2013, as Turbet et al. 2016 quote it: the basal-melting limit of a
  locked planet's ice.
- Menou 2015, *Earth Planet. Sci. Lett.* 429, 20,
  doi:10.1016/j.epsl.2015.07.046, climate stability of habitable
  Earth-like planets (cited for the departure of #729 and the thaw
  search of #731; title and venue checked, not read).
- Meza et al. 2019, "Pluto's lower atmosphere and pressure evolution
  from ground-based stellar occultations, 1988-2016", *A&A* 625, A42,
  doi:10.1051/0004-6361/201834281, arXiv:1903.02315 (§ 4 read).
- Min, Mundil, Renne and Ludwig 2000; Renne, Balco, Ludwig, Mundil and
  Min 2011; Steiger and Jäger 1977: the decay constants of ⁴⁰K (as
  Schaen et al. 2020, Table 1, tabulate them).
- Misener, Schulik, Schlichting and Owen 2025, *ApJ*,
  doi:10.3847/1538-4357/ada777, arXiv:2405.15221, the non-isothermal
  core-powered wind (abstract read).
- Mitani et al. 2021, arXiv:2005.08676, the escape of close giants
  round hot stars by far ultraviolet (searched for a law; read for
  study 72).
- Mittelholz et al. 2020, a late field on Mars.
- Modirrousta-Galian and Korenaga 2026, *Icarus* 444, 116827,
  doi:10.1016/j.icarus.2025.116827, arXiv:2509.16046, the energy-limited
  cap of core-powered loss (abstract read).
- Moody et al. 2024, *Nat. Ecol. Evol.* 8, 1654,
  doi:10.1038/s41559-024-02461-1, the age of the last universal common
  ancestor (abstract read).
- Moore and Webb 2013, doi:10.1038/nature12473, "Heat-pipe
  Earth".
- Miller, Glein and Waite 2019, *ApJ* 871, 59,
  doi:10.3847/1538-4357/aaf561, organic nitrogen in Titan's N₂ (read).
- Miller, Foustoukos, Cody and Alexander 2025, *Geochim. Cosmochim. Acta*
  390, doi:10.1016/j.gca.2024.12.026, arXiv:2412.14045, the nitrogen that
  heated organics release (§§ 1, 3.3, 4.3 and 5 read).
- Mougeot 2025, DDEP evaluation of ⁴⁰K, ICRM 2025 poster, HAL
  cea-05087440, the half-life 1.2522(27) Gyr and the branches (read).
- Mougeot et al. 2026, *Metrologia* 63, 019001,
  doi:10.1088/1681-7575/ae3733, the DDEP evaluation of ⁴⁰K as the
  LNE-LNHB table of ⁴⁰K publishes it (read on lnhb.fr; the paper itself
  was not read): the decay energies of potassium's heat.
- Mousis, Lunine, Mandt et al. 2013, *Icarus* 225, 856,
  doi:10.1016/j.icarus.2013.03.008, arXiv:1303.4595, noble gases in
  Pluto's air and their condensation (read).
- Mousis, Lunine, Thomas et al. 2009, *ApJ* 691, 1780,
  doi:10.1088/0004-637X/691/2/1780, arXiv:0810.0308, the clathration of
  Titan's building blocks (read).
- Mousis, Gautier and Bockelée-Morvan 2002, *Icarus* 156, 162,
  doi:10.1006/icar.2001.6782.
- Mumma and Charnley 2011,
  doi:10.1146/annurev-astro-081309-130811.
- Myhre, Highwood, Shine and Stordal 1998, *GRL* 25, 2715,
  doi:10.1029/98GL01908, the preindustrial 280 ppm of CO₂ (as
  `docs/science/radiative-transfer.md`).
- Nadeau and McGehee 2017, *Icarus* 291, 46,
  doi:10.1016/j.icarus.2017.01.040, the mean annual insolation by
  latitude (read in arXiv:1510.04542).
- Nadeau and McGehee 2021, *J. Math. Anal. Appl.*, 125129,
  doi:10.1016/j.jmaa.2021.125129, the Legendre series of the annual
  insolation (read in arXiv:1810.10081).
- Nakajima, Hayashi and Abe 1992,
  doi:10.1175/1520-0469(1992)049<2256:ASOTGE>2.0.CO;2, the
  Simpson-Nakajima limit.
- NASA NSSDC Earth fact sheet, the composition of Earth's air and its
  mean radius; the Moon, Mercury and Mars fact sheets, their Bond albedos
  (read); the Mars fact sheet also for its air (6.36 mb, 95.1 % CO₂,
  2.59 % N₂, 0.16 % O₂) and its "Average temperature: ~214 K" (read,
  May 2025); the Venus fact sheet for its Bond albedo; the Neptune fact
  sheet for Triton's orbit-mean flux (1.508 W/m²) (read); the Earth,
  Venus and Mars fact sheets for their argon, the mass and the mean
  molecular weight of their air, the Pluto fact sheet for its mass,
  radius and air, the Neptunian satellite fact sheet for Triton's mass
  and radius (read 2026-11-25); the Earth fact sheet for its CO₂
  (420 ppm) and the Venus fact sheet for its surface pressure (92 bar),
  the archetypes' targets (read 2026-12-09).
- Naumenko et al. 2013, *Geochim. Cosmochim. Acta* 122, 353, ⁴⁰K's
  share of potassium (as Mougeot 2025 quotes it).
- Neukum, Ivanov and Hartmann 2001, the crater
  chronology.
- Neish et al. 2015, *Geophys. Res. Lett.* 42, 3746,
  doi:10.1002/2015GL063824, how thin a layer of aerosols hides Titan's
  ground.
- Nicholls, Pierrehumbert, Lichtenberg, Soucasse and Smeets 2024,
  *MNRAS* 536, 2957, doi:10.1093/mnras/stae2772, arXiv:2412.11987,
  convective shutdown over lava worlds, HD 63433 d (§ 3 read).
- Niemann et al. 2005, *Nature* 438, 779, Titan's ³⁶Ar/¹⁴N (as
  Mousis et al. 2009 quote it).
- Niemann et al. 2010, *J. Geophys. Res.* 115, E12006,
  doi:10.1029/2010JE003659, Titan's methane at the Huygens site
  (abstract read; supersedes their 2005 results); its argon, eq. 7 and
  10 and § 4.5 (read in the NASA author copy, NTRS 20110008599).
- Nimmo, Lunine, Zahnle and Stixrude 2024, *Planet. Sci. J.* 5, 109,
  doi:10.3847/PSJ/ad3b93, potassium chondritic beyond 10 au (section 3 read).
- Nimmo 2015, the core's heat flow.
- Nimmo and Stevenson 2000, doi:10.1029/1999JE001216.
- NIST Atomic Spectra Database, the H I Lyman α multiplet.
- NIST Chemistry WebBook, the Henry constants of CH₄ and N₂ in water
  (R. Sander's compilation).
- NIST CODATA, the Planck constant (exact).
- NOAA Global Monitoring Laboratory, trends in atmospheric methane,
  gml.noaa.gov/ccgg/trends_ch4/ (read 2026-11-24): 1936 ppb, August
  2026.
- Noack et al. 2016, *Icarus* 277, 215,
  doi:10.1016/j.icarus.2016.05.009.
- North, Cahalan and Coakley 1981, *Rev. Geophys. Space Phys.* 19, 91,
  doi:10.1029/RG019i001p00091, energy balance climate models (read).
- NSIDC, the sea ice pages (quick facts; sea ice), read 2026-11-24.
- Nutman, Bennett, Friend, Van Kranendonk and Chivas 2016, *Nature*
  537, 535, doi:10.1038/nature19355, Isua structures and the Dresser
  Formation as the generally accepted oldest life (abstract read).
- O'Rourke and Korenaga 2015, *Icarus* 260, 128, Venus's argon
  degassing (as Warren and Kite 2023 and Krissansen-Totton et al. 2021
  quote it).
- Ohtani 2021, *Annu. Rev. Earth Planet. Sci.* 49, 253,
  doi:10.1146/annurev-earth-080320-062509, the large and small water
  budgets (abstract, through study 22).
- Tokano et al. 2006, *Nature* 442, 432, doi:10.1038/nature04948,
  Titan's precipitable methane (as Birch, Hayes and Perron 2025 quote
  it).
- Öberg, Murray-Clay and Bergin 2011, *ApJL* 743, L16, arXiv:1110.5567,
  the disc temperature profile and its snowlines, eq. 1 and Table 1
  (read).
- O'Reilly and Davies 1981, *Geophys. Res. Lett.* 8, 313.
- Overstreet and Giauque 1937, NH₃'s sublimation enthalpy, through
  the NIST Chemistry WebBook.
- Owen 1982, Titan's ⁴⁰Ar for an Earth-like rock (as Niemann et al.
  2010 quote it).
- Owen and Schlichting 2024, *MNRAS*, arXiv:2308.00020, photoevaporation
  against core-powered loss (§ 1 to 4 read).
- Owen and Lai 2018, *MNRAS*, doi:10.1093/mnras/sty1760,
  arXiv:1807.00012, no runaway for close giants at their lower loss
  rates, without radius inflation in their lower-mass models (read).
- Owen and Wu 2016, *ApJ* 817, 107, doi:10.3847/0004-637X/817/2/107,
  arXiv:1506.02049, the boil-off (read).
- Owen and Jackson 2012, *MNRAS* 425, 2931, arXiv:1206.2367, eq. 1
  (read through study 69).
- Owen and Wu 2017, doi:10.3847/1538-4357/aa890a, eq. 19, footnote 6
  and § 4.5.
- Ozima and Podosek 2002, *Noble Gas Geochemistry*, the air's 1.6e18
  mol of ⁴⁰Ar (as Marty 2012, p. 15, quotes it).
- Payne 1972, *J. Atmos. Sci.* 29, 959,
  doi:10.1175/1520-0469(1972)029<0959:AOTSS>2.0.CO;2, the albedo of
  the sea (abstract read).
- Perovich et al. 2002, *J. Geophys. Res.* 107(C10),
  doi:10.1029/2000JC000438, the albedo of Arctic sea ice (abstract
  read).
- Petigura et al. 2022, *AJ*, doi:10.3847/1538-3881/ac51e3,
  arXiv:2201.10020, the radius gap against stellar mass (abstract, and
  Table 3 read through study 75).
- Picard, Davis, Gläser and Fujii 2008, *Metrologia* 45, 149,
  doi:10.1088/0026-1394/45/2/004, the CIPM-2007 formula for the density
  of moist air, Table 1, the composition of dry air and its argon (read,
  NIST copy).
- Pierrehumbert 2010, section 4.4.
- Pierrehumbert 2023, *ApJ* 944, 20, doi:10.3847/1538-4357/acafdf,
  arXiv:2212.02644, the supercritical column of a post-runaway
  waterworld, § 1 and 2 (read).
- Pincus, Forster and Stevens 2016, *Geosci. Model Dev.* 9, 3447,
  doi:10.5194/gmd-9-3447-2016, the 100 RFMIP profiles (read in
  RRTMGP's data; study 32).
- Plaut et al. 2007, *Science* 316, 92, doi:10.1126/science.1139672,
  Mars's south polar layered deposits (full text read; study 60).
- Polyansky, Kyuberis, Zobov, Tennyson, Yurchenko and Lodi 2018,
  *MNRAS* 480, 2597, doi:10.1093/mnras/sty1877, POKAZATEL, ExoMol's hot
  water line list (Wiki study 41).
- Prather, Holmes and Hsu 2012, *GRL* 39, L09803,
  doi:10.1029/2012GL051440, methane's lifetime, 9.1 ± 0.9 years
  (read).
- Quirico et al. 1999, *Icarus* 139, 159, Triton's CO₂ ice.
- Rappaport et al. 2013, *ApJL* 773, L15, the Roche period `12.6 h (ρ /
  1 g cm⁻³)^-½` (through `science::orbit`).
- Reynard and Sotin 2023, *Earth Planet. Sci. Lett.* 612, 118172,
  doi:10.1016/j.epsl.2023.118172, the organics of icy moons (abstract
  read).
- Ribas et al. 2005, *ApJ* 622, 680, doi:10.1086/427977, Table 5.
- Robinson and Catling 2012, *ApJ* 757, 104, section 4.3.
- Robinson and Catling 2014, doi:10.1038/ngeo2020, the
  tropopause.
- Rogers 2015, *ApJ* 801, 41, doi:10.1088/0004-637X/801/1/41,
  arXiv:1407.4457, most planets over 1.6 R⊕ are not rocky (read).
- Rogers, Gupta, Owen and Schlichting 2021, *MNRAS* 508, 5886,
  doi:10.1093/mnras/stab2897, arXiv:2105.03443, the valley's slopes
  predicted by each loss (read in part).
- Rubin et al. 2015, *Science* 348, 232, doi:10.1126/science.aaa6100,
  N₂ in comet 67P and its formation under about 30 K (abstract read).
- Rubin et al. 2019, doi:10.1093/mnras/stz2086, Table 2, comet 67P.
- Rubin, Altwegg, Balsiger, Bar-Nun et al. 2018, *Sci. Adv.* 4,
  eaar6297, doi:10.1126/sciadv.aar6297, the noble gases of comet 67P,
  Table 2 (read in PMC6031375).
- Salz, Schneider, Czesla and Schmitt 2016, *A&A* 585, L2,
  arXiv:1511.09348, "Energy-limited escape revised", eqs. 1, 2, 4, 5, 6
  and Table A.1 (read through studies 69 and 75).
- Sato et al. 2005, "The N2K Consortium. II. A Transiting Hot Saturn
  around HD 149026 with a Large Dense Core", *ApJ* 633, 465,
  arXiv:astro-ph/0507009, its mass, orbit and core (abstract read
  through Wiki study 73).
- Sasaki and Tajika 1995, AIP Conf. Proc., doi:10.1063/1.48741, the
  long-term degassing of Venus and Mars from their ⁴⁰Ar (abstract read).
- Schaefer and Fegley 2009, *ApJ* 703, L113,
  doi:10.1088/0004-637X/703/2/L113, arXiv:0906.1204, the silicate
  vapour of a volatile-free hot rocky planet (read).
- Schaen, Jicha, Hodges, Vermeesch et al. 2020, *GSA Bulletin* 133,
  461, doi:10.1130/B35560.1, Table 1, the ⁴⁰K decay constants (read in
  HAL hal-02903663).
- Scherf, Lammer, Erkaev, Mandt, Thaller and Marty 2020, *Space Sci.
  Rev.* 216, 123, doi:10.1007/s11214-020-00752-0, arXiv:2011.00973,
  nitrogen atmospheres of the icy bodies, Titan's § 3 (read).
- Schmidt, Ruedy, Miller and Lacis 2010, *JGR* 115, D20106,
  doi:10.1029/2010JD014287, Table 1, the greenhouse by absorber
  (read; study 32).
- Schröder and Keller 2008, *Planet. Space Sci.* 56, 753,
  doi:10.1016/j.pss.2007.10.011, the Huygens landing site's reflectance
  (read in arXiv:1702.00653).
- Schröder and Schmitt 2007, X-rays of A stars.
- Scott 1976, *Phys. Rep.* 27, 89, doi:10.1016/0370-1573(76)90032-6,
  nitrogen's alpha-beta transition (closed; through Tegler et al. 2019).
- Selsis, Leconte, Turbet, Chaverot and Bolmont 2023, *Nature* 620,
  287, doi:10.1038/s41586-023-06258-3, arXiv:2311.08444, a runaway's
  steam is not convective; its convective and radiative-convective
  surfaces (read in full).
- Setzmann and Wagner 1991, "A New Equation of State and Tables of
  Thermodynamic Properties for Methane Covering the Range from the
  Melting Line to 625 K at Pressures up to 1000 MPa", *J. Phys. Chem.
  Ref. Data* 20, 1061-1155, doi:10.1063/1.555898, methane's critical
  point, triple point and saturation curve (as `volatiles.rs` and
  `volatiles_tests.rs` cite it).
- Showman, Wordsworth, Merlis and Kaspi 2013, "Atmospheric circulation
  of terrestrial exoplanets", in *Comparative Climatology of Terrestrial
  Planets* (Arizona Space Science Series), arXiv:1306.2418, § 2 (read).
- Sicardy et al. 2024, arXiv:2402.02476 (accepted by *A&A*), Triton's
  air from occultations 1989 to 2022 (read).
- Simonelli and Veverka 1988, Io's Bond albedo.
- Sohl et al. 2003, *J. Geophys. Res.*
  108, doi:10.1029/2003JE002044, Titan's rock and iron, 50 to 60 wt %
  (as Mosqueira 2026, arXiv:2610.34081, Table A1, tabulates it).
- Span and Wagner 1996, *J. Phys. Chem. Ref. Data* 25, 1509,
  doi:10.1063/1.555991: CO₂'s critical point, 304.1282 K and
  73.773 bar, the bound of the surface's CO₂ (*The CO₂ a surface keeps*).
- Span, Lemmon, Jacobsen, Wagner and Yokozeki 2000, "A reference
  equation of state for the thermodynamic properties of nitrogen for
  temperatures from 63.151 to 1000 K and pressures to 2200 MPa", *J.
  Phys. Chem. Ref. Data* 29, 1361, doi:10.1063/1.1349047 (read in full
  in the NIST reprint): the critical point (Sec. 2.1, eq. 2), the triple
  point (Sec. 2.2, eq. 3), the vapour-pressure ancillary (Sec. 2.6,
  eq. 4) and the saturation tables (pp. 1405-1407).
- Spencer 1987, dark moons.
- Spiegel and Turner 2012, *PNAS* 109, 395,
  doi:10.1073/pnas.1111694108, arXiv:1107.3835, life's early emergence
  and its probability (read).
- Squyres and Veverka 1982, *Icarus* 52, 117,
  doi:10.1016/0019-1035(82)90172-5, the Bond albedos of Ganymede and Callisto
  (abstract read).
- Stansberry, Pisano and Yelle 1996,
  *Planet. Space Sci.* 44, 945, doi:10.1016/0032-0633(96)00001-3;
  Pluto's pure CH₄ deposits (as Lellouch et al. 2010 quote it).
- Steffl, Young, Strobel et al. 2020, *Astron. J.* 159, 274,
  doi:10.3847/1538-3881/ab8d1c, Pluto's ultraviolet airglow and its
  argon limit, § 5.2 (read).
- Stevenson, Spohn and Schubert 1983,
  doi:10.1016/0019-1035(83)90241-5, the thermal history of the core.
- Stewart, Jacobsen et al. 1986, nitrogen's properties
  through the NIST Chemistry WebBook.
- Tan, Kargel and Marion 2013, *Icarus* 222, 53,
  doi:10.1016/j.icarus.2012.10.032, Titan's seas (closed; through Glein
  and Shock 2013, Table 4).
- Tang, Fortney and Murray-Clay 2024, arXiv:2410.08577, boil-off and
  the core-powered loss after it, Table 2 (read).
- Tashiro et al. 2017, *Nature* 549, 516, doi:10.1038/nature24019,
  Saglek graphite (abstract read).
- Tegeler, Span and Wagner 1999, *J. Phys. Chem. Ref. Data* 28, 779,
  doi:10.1063/1.556037, argon's reference equation of state, its triple
  point (as Xiao et al. 2025 and CoolProp take it).
- Tegler et al. 2019, arXiv:1905.13250, nitrogen's alpha-beta
  transition as Scott 1976 gives it (read).
- Thomas et al. 2004, *Jupiter*, ch. 23, Io's plasma loss.
- Thorngren, Fortney, Murray-Clay and Lopez 2016, "The Mass-Metallicity
  Relation for Giant Planets", *ApJ* 831, 64, arXiv:1511.07854, Table 2,
  the heavy-element fractions of giants of 30 to 150 M⊕ (read through
  Wiki study 73).
- Thorngren, Lee and Lopez 2023, "Removal of Hot Saturns in Mass-Radius
  Plane by Runaway Mass Loss", arXiv:2211.11770v2, the 0.1 g/cm³ edge of
  the runaway and its orbits (read).
- Tikoo et al. 2017, the lunar dynamo.
- Tobie, Gautier and Hersant 2012, *ApJ* 752, 125,
  doi:10.1088/0004-637X/752/2/125.
- Tobie, Lunine and Sotin 2006, *Nature* 440, 61,
  doi:10.1038/nature04497.
- Tosi et al. 2017, *A&A* 605, A71, doi:10.1051/0004-6361/201730728,
  the habitability of a stagnant-lid Earth (through study 22).
- Trafton 1990; Trafton, Matson and Stansberry 1998: the detailed
  balancing layer (as Lellouch et al. 2010 quote them).
- Trenberth and Smith 2005, *J. Climate* 18, 864,
  doi:10.1175/JCLI-3299.1, the mass of Earth's dry air.
- Tu et al. 2015, the saturation of a star's X-ray emission.
- Turbet, Bolmont, Ehrenreich, Gratier, Leconte, Selsis, Hara and
  Lovis 2020, *A&A* 638, A41, doi:10.1051/0004-6361/201937151,
  arXiv:1911.08878v3, Eqs. 2 and 3, Table 2, Appendices A, C and D (read
  in full; v1 and v2 read for Eq. 2 and Table 2).
- Turbet, Leconte, Selsis, Bolmont, Forget, Ribas, Raymond and
  Anglada-Escudé 2016, *A&A* 596, A112, doi:10.1051/0004-6361/201629577,
  arXiv:1608.06827, Proxima b's water in cold traps (full text read;
  study 60).
- Turbet, Ehrenreich, Lovis, Bolmont and Fauchez 2019, *A&A* 628, A12,
  doi:10.1051/0004-6361/201935585, arXiv:1906.03527, Appendix A (read):
  the climate model behind Turbet et al. 2020's fits, run under the
  Sun's light.
- Tryka et al. 1993, "Spectroscopic determination of the phase
  composition and temperature of nitrogen ice on Triton", *Science*
  261, 751, doi:10.1126/science.261.5122.751 (abstract read); Tryka et
  al. 1994, "Temperature of nitrogen ice on Pluto and its implications
  for flux measurements", *Icarus* 112, 513-527 (abstract read).
- Tyler et al. 1989, *Science* 246, 1466,
  doi:10.1126/science.246.4936.1466, Voyager 2's radio occultation of
  Triton: 1.6 ± 0.3 Pa and 38 K (abstract read).
- U.S. Standard Atmosphere 1976 (NOAA, NASA and USAF), sea-level
  pressure 1013.25 hPa: the target of legacy `earth-like`'s NH₃ factor.
- Van Eylen et al. 2018, *MNRAS*, doi:10.1093/mnras/sty1783,
  arXiv:1710.05398, the valley's slope with period (abstract and
  conclusions read).
- Veeder et al. 2004, Io's heat flow, as quoted by Moore and Webb
  2013.
- Vogt and Pitzer 1976, methane's enthalpy of fusion (0.9392 kJ/mol),
  through the NIST Chemistry WebBook.
- von Paris et al. 2013, "Atmospheric constraints for the CO2 partial
  pressure on terrestrial planets near the outer edge of the habitable
  zone", *A&A* 549, A94, doi:10.1051/0004-6361/201219684: a surface
  keeps at most CO₂'s saturation (§2.2 eq. 5); Wiki study 85.
- Wagman et al. 1979, NBS Chemical Thermodynamics Data Center, as
  quoted by Giles et al. 2024.
- Wagner and Pruss 1993, IAPWS SR1-86(1992), the vapour pressure over
  liquid water and its critical pressure, as `crates/science/src/water.rs`
  cites it.
- Wagner et al. 2011, IAPWS R14-08(2011), eq. 6, the sublimation
  pressure of ice Ih, and eqs. 2 and 3, the melting curves of ices III
  and V, as `crates/science/src/water.rs` cites it.
- Walker, Hays and Kasting 1981,
  doi:10.1029/JC086iC10p09776, the carbonate thermostat.
- Wang, Lineweaver and Ireland 2018,
  doi:10.1016/j.icarus.2017.08.024, Table 1; its potassium, Table 1
  and p. 4 (read in arXiv:1708.08718).
- Ward 1974, *J. Geophys. Res.* 79(24), 3375, the annual insolation
  of a rapid rotator (cited by Nadeau and McGehee).
- Warren 1982, *Rev. Geophys.* 20, 67, doi:10.1029/RG020i001p00067,
  the optical properties of snow (abstract read).
- Warren and Kite 2023, *Proc. Natl. Acad. Sci.* 120, e2209751120,
  doi:10.1073/pnas.2209751120, Venus's ⁴⁰Ar and its degassing (read in
  PMC10089166).
- Way et al. 2016, "Was Venus the first habitable world of our solar
  system?", *Geophys. Res. Lett.* 43, doi:10.1002/2016GL069790,
  arXiv:1608.00706 (abstract read).
- Weber et al. 2011, the Moon's core.
- Weiss and Tikoo 2014, the lunar dynamo.
- Wiki study 74, the present air an archetype promises (#1079):
  measured response of the air to the volatile factors, and the targets.
- Wiki study 103, the nitrogen pressure of an asked Titan (#1441).
- Wiki study 76, potassium in the radiogenic draw (#1092): why the air's
  ⁴⁰Ar no longer follows the radiogenic abundance.
- Wiki study 94, the chondritic rock of moons (#1354): why a giant's moons
  take L/LL's potassium, and Titan's argon with it.
- Wiki study 82, a convective layer cut off from the ground, and a
  balance that returns its lower bound (#850): why the grey body is no
  balance under an upper profile, and when it still is.
- Wilson and Atreya 2003, *Planet. Space Sci.* 51, 1017,
  doi:10.1016/j.pss.2003.06.003, the haze Titan's photochemistry makes.
- Winn, Sanchis-Ojeda and Rappaport 2018, *New Astron. Rev.* 83, 37,
  doi:10.1016/j.newar.2019.03.006, arXiv:1803.03303 (abstract read),
  ultra-short-period planets as the exposed rocky cores of gas dwarfs.
- Witt and Kemp 1937, *J. Am. Chem. Soc.* 59, 273, ethane's enthalpy
  of vaporisation, through the NIST Chemistry WebBook.
- Wolf and Toon 2014, doi:10.1089/ast.2013.1112.
- Wordsworth, Forget, Millour, Head, Madeleine and Charnay 2013,
  *Icarus* 222, 1, doi:10.1016/j.icarus.2012.09.036, arXiv:1207.3993,
  where early Mars's ice migrates (full text read; study 60).
- Wright et al. 2011, *ApJ* 743, 48.
- Wright et al. 2012, *ApJ* 753, 160, doi:10.1088/0004-637X/753/2/160,
  the frequency of hot Jupiters and their period under 10 days.
- Wyttenbach et al. 2020, *A&A*, arXiv:2004.13733, KELT-9 b's mass-loss
  rate from the Balmer lines and its Table 1 (read).
- Xiao, Sriskandaruban and Maynard-Casely 2025, *Int. J. Thermophys.*
  46, 14, doi:10.1007/s10765-024-03469-2, solid argon's equation of
  state and its sublimation pressure, eq. 55 (read in the Research
  Square preprint rs-5370077).
- Yan et al. 2021, *A&A*, arXiv:2011.07888, the Balmer lines and mass
  loss of WASP-33 b (read for study 72).
- Yang, Boué, Fabrycky and Abbot 2014, "Strong dependence of the inner
  edge of the habitable zone on planetary rotation rate", *ApJ* 787,
  L2, doi:10.1088/2041-8205/787/1/L2, arXiv:1404.4992 (read).
- Yantsevich, Prokhvatilov and Krupskii 1986, doi:10.1063/10.0031462,
  N₂-Ar solid solutions (abstract read).
- Young, Kammer, Steffl et al. 2018, *Icarus* 300, 174,
  doi:10.1016/j.icarus.2017.09.006, Pluto's atmosphere from the solar
  occultation (as Steffl et al. 2020 quote it).
- Yung, Allen and Pinto 1984, *ApJS* 55, 465,
  doi:10.1086/190963, Titan's photochemistry, Tables 2A and 5B.
- Zahnle, Claire and Catling 2006, *Geobiology* 4, 271,
  doi:10.1111/j.1472-4669.2006.00085.x, methane and the rise of oxygen
  (read).
- Zeng, Sasselov and Jacobsen 2016, *ApJ* 819, 127,
  doi:10.3847/0004-637X/819/2/127, the mass-radius tables of rocky
  planets Turbet et al. build on (the MgSiO₃ and Earth-like tables of
  the author's site, read).
- Zahnle and Catling 2017, *ApJ* 843, 122,
  doi:10.3847/1538-4357/aa7846, the cosmic shoreline.
- Zahnle et al. 2003, doi:10.1016/S0019-1035(03)00048-4.
- Zhang 2024, arXiv:2410.04595, a review of the atmospheres of the
  moons and Pluto, the lack of noble-gas data on Triton (read).
- Zhang et al. 2026, arXiv:2606.23899, KELT-9 b's Hα airglow, its Roche
  filling factor 0.39 and mass loss (read for study 72).
- Ziegler, Mullins et al. 1962, Georgia Institute of Technology,
  Project A-460, Technical Report 2, argon's sublimation below one
  atmosphere (record only, listed by the NIST Chemistry WebBook).
