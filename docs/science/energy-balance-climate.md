# How warm is each latitude, and how much do the seasons swing?

Seen from: the climate of every planet with a surface, through its ice
line (the share of its disc under ice, which sets its albedo) and, once
W3 lands, through the temperature of each latitude and each season on
the map. The study behind this page is
[Wiki study 42](https://github.com/cyboooooorg/map-generator/wiki/42-seasonal-energy-balance)
(issue #795); the code that will follow it is issue #796, not written
yet: [In the app](#in-the-app) says what the engine does today and what
issue #796 will change.

## Short answer

A planet's global climate sets one number, its mean surface temperature.
How that warmth is shared between the equator and the poles comes from
two things: where the light falls (the tilt) and how much heat the air
carries poleward. A diffusive energy balance model (EBM) writes the
second as a diffusion along the meridian, with one coefficient `D`. On
Earth it gives the observed 42 K between the equator and the poles in
the annual mean.

The model separates cleanly from the global solver. The transport only
moves heat around, so the global mean depends on the absorbed light
alone, never on `D`. The engine keeps its own mean and adds the model's
shape on top of it, an anomaly of zero mean.

`D` grows with the air's pressure and heat capacity, and falls with the
square of the molar mass and of the rotation rate (Williams & Kasting
1997). A thick, slowly turning air flattens the profile; a thin one,
like Mars's, leaves each latitude close to its own radiative balance.

Seasons follow from the same model once each latitude gets a heat
capacity: a thin one over land (the air and half a metre of rock), a
thick one over the sea (a 75 m mixed layer). The land swings and the sea
lags. On Earth this gives the northern hemisphere's observed seasonal
swing, with the right lag.

## The science

### One equation, mode by mode

North, Cahalan & Coakley (1981, eq. 22) write the annual-mean
temperature `T(x)`, with `x = sin φ` the sine of the latitude, as a
balance at each latitude:

```text
−d/dx [ D (1 − x²) dT/dx ] + A + B T(x) = Q S(x) a(x, x_s)
```

The first term is the heat carried poleward, a diffusion. `A + B T` is
the outgoing infrared, linear in the temperature (Budyko 1969). `Q` is
the global-mean light, `S(x)` its share by latitude (mean 1), and `a`
the co-albedo, the share of light absorbed, which drops at the ice edge
`x_s`.

Written in even Legendre polynomials, `T = Σ Tₙ Pₙ(x)`, each mode solves
on its own:

```text
Tₙ = Q Hₙ(x_s) / (n(n + 1) D + B)    for n ≥ 2
T₀ = (Q H₀ − A) / B
Hₙ(x_s) = (2n + 1) ∫₀¹ Pₙ(x) S(x) a(x, x_s) dx
```

(eqs. 28–31). The mean `T₀` holds "for any term that is the divergence
of a flux which itself satisfies a zero condition at the endpoints"
(p. 96): the transport never changes the mean. So the engine can keep
its own non-linear mean, from its radiative column, and take from the
model only the shape `Σₙ≥₂ Tₙ Pₙ(x)`. The one approximation is the
linear infrared around that mean, and its slope `B` is the only
parameter that sets the sensitivity (NCC81, p. 103). The engine takes
`B` from its own column: the slope of its outgoing infrared at the
mean, 1.98 W m⁻² K⁻¹ for Earth, against NCC81's fit of 2.09.

Diffusion weighs `n(n + 1)`: six times more on the second mode than
on the first. That is why the annual profile (mostly `P₂`) feels the
transport, and the seasons (mostly `P₁`) feel the heat capacity more.

### Earth's 42 K

NCC81 take Earth's observed `T₂ = −28.0 °C` and fit `D` to it. The
equator-to-pole contrast of the two modes is then `−1.5 T₂ = 42 K`
(derived). The 42 K the engine uses today is therefore this model's
Earth, not a separate measurement. Adding the modes 4 and 6 gives
41.2 K (derived). The real tropics are flatter than the modes: the
model gives `T₄ = 0.5 °C` where Earth has −3.5 °C, "probably due to
mean motions in the tropical atmosphere (Hadley cell)" (NCC81, p. 97).

### The heat transport

Williams & Kasting (1997, eq. 9) scale `D` from the eddy heat flux of
baroclinic waves:

```text
D / D₀ = (p / p₀) (c_p / c_p₀) (m / m₀)⁻² (Ω / Ω₀)⁻²
```

with `p` the surface pressure, `c_p` the air's heat capacity, `m` its
molar mass and `Ω` the rotation rate, each against Earth's. Their own
worked case at 3.12 bar gives `D = 1.56 D₀`, which the formula
reproduces. Vladilo et al. (2013) use the same form.

Its tested range is narrow: WK97 keep a 24 h day and test up to about
3 bar; Vladilo et al. run 1/3 to 3 bar. Spiegel, Menou & Scharf (2008)
warn that GCMs "do not necessarily support the extreme simplicity" of
the `Ω⁻²` law, and Ferreira et al. (2014) find in a GCM that `D` "is
itself a function of the climate" (0.7–0.8 W m⁻² K⁻¹ at 23° and 90° of
tilt, 0.15 at 54°). No source gives an exponent for the radius.

Earth's `D₀` is fitted in every model to Earth's gradient: 0.649 (NCC81),
0.58 (WK97), 0.54 (Spiegel et al. 2008), 0.600 (Vladilo et al. 2013),
each with its own `B` and albedo.

### The ice line

The ice edge is where the annual-mean profile crosses a fixed
temperature, −10 °C in NCC81 after Budyko (1969):

```text
T₀ + Σₙ≥₂ Q Hₙ(x_s) Pₙ(x_s) / (n(n + 1) D + B) = T_ice
```

a root in `x_s`. The ice makes the forcing `Hₙ` depend on `x_s`, so the
ice line and the profile are solved together. A step albedo can give
a spurious second root near the pole, which NCC81 call "an artifact of
the mathematically convenient but physically unrealistic step function
albedo" (p. 99); Spiegel et al. (2008) smooth the step over 263–273 K.

Two means follow: the one at which the ice reaches the equator (the
whole planet is white) and the one at which it leaves the pole (no ice
at all). On Earth's two modes they are about 254 K and 296 K.

Past a tilt of 54.7°, the poles receive more light in the annual mean
than the equator (`s₂ = −(5/8) P₂(cos β)` changes sign), and ice forms
as an equatorial belt instead of polar caps (Rose, Cronin & Bitz 2017;
Ferreira et al. 2014).

### The seasons

NCC81 (§ 3, eqs. 54–59) give each latitude two columns, land and sea,
because their heat capacities differ by thirty times: "about 0.16 B
years (C_L) over land and about 4.7 B years (C_W) over the ocean mixed
layer (75 m)". A coupling `ν` exchanges heat between the two. The
other EBMs (WK97, Spiegel et al., Dressing et al. 2010, Vladilo et al.,
Bhatnagar et al. 2026) average the capacity over the band, which
WK97 say makes them "underestimate the amplitude of the seasonal cycle
over the continents".

- **Land** holds the heat of its air column, `c_p p / g`, plus a thin
  layer of ground: Vladilo et al. (eqs. A1–A2) give 10.1 × 10⁶ J m⁻² K⁻¹
  for Earth's air and `C_solid ≈ 1 × 10⁶` for "a layer of rock or ice
  with Δl = 0.5 m". So an airless body keeps a capacity.
- **The sea** holds a mixed layer, 75 m in NCC81 and North, Mengel &
  Short (1983): 3.1 × 10⁸ J m⁻² K⁻¹ (derived). WK97 take 50 m, fitted
  to their seasonal amplitudes.

With the ice line held at its annual place, the seasonal problem is
linear. Each mode `n` and each harmonic `k` of the year responds as a
damped slab:

```text
T̂ₙₖ = Q Ĥₙₖ / (n(n + 1) D + B + i k ω C)
```

so a large capacity shrinks the swing and delays it (the slab response,
amplitude `1/√(B² + (Cω)²)`, lag `arctan(Cω/B)`). Solved this way, by a
discrete Fourier transform over equal-time steps of the year, there is
no time stepping and no spin-up, where the EBMs that step in time spin
up for 100 to more than 200 model years.

On Earth, NCC81's Table I gives the northern hemisphere's observed
seasonal mode: 15.5 °C, lagging the sun by 32 days (derived from
`−13.2 cos 2πt − 8.1 sin 2πt`).

### Eccentric orbits

Vladilo et al. (2013, appendix A.5) give the recipe: the light scales as
`1/(r/a)²`, the distance and the true anomaly come from Kepler's
equation over a mean anomaly uniform in time, and the sun's declination
is `sin δ = sin ε sin λ`, with `λ` counted from the northern spring
equinox through the longitude of perihelion. Equal-time steps recover
the orbit's mean light `1/√(1 − e²)` exactly enough with 12 steps up to
`e = 0.3`, 24 up to 0.5 and 96 at 0.7 (study 42, § 8, derived).

### Where the model stops

- **Slow rotators.** The diffusion is a picture of mid-latitude eddies.
  Showman et al. (2013) find that planets turning slower than about 10
  Earth days may be "all tropics" worlds, with "minimal equator-pole
  temperature differences"; Haqq-Misra et al. (2018) put the slow regime
  of synchronous rotators at about 5 days or more for an Earth-sized
  planet. `D ∝ Ω⁻²` already flattens a slow rotator, the right way. A
  tidally locked planet is not zonal at all: its light falls on one
  face.
- **Thin air.** `D ∝ p` goes to zero, and each latitude tends to its own
  radiative balance. For Mars at 6 mbar the scaling gives
  `D ≈ 0.001 W m⁻² K⁻¹` (derived), against the 0.004 James & North
  (1982) used for its clear sky (as quoted by Hoffert 1984): both make
  Mars nearly in radiative balance by latitude, two to three orders
  below Earth.

### What we do not know

- How `D` scales with radius, and with rotation far from a 24 h day.
- How the albedo of clouds and of a low sun changes with latitude on a
  planet other than Earth (issue #801).
- A published rule for when the day-averaged light stops being valid on
  a slow rotator that is not locked.
- An observed zonal-mean surface temperature of Mars by latitude, as
  numbers, to check the model's Mars against.

## In the app

### What the engine does today

The ice line uses one fixed profile for every planet:
`T₀ − 42 K (x² − 1/3)`, Earth's two-mode contrast
(`ICE_LINE_CONTRAST` in
[`crates/science/src/surface/cover.rs`](https://github.com/cyboooooorg/map-generator/blob/main/crates/science/src/surface/cover.rs)).
The ice covers the disc where that profile is below the ice-line
temperature, −5 °C (`ice_line_share`). The planet is white once its mean
falls to `T_ice − 42 K / 3`, about 254 K (`ICE_COVERED_TEMPERATURE`),
and free of ice above `T_ice + 2/3 × 42 K`, about 296 K
(`ICE_FREE_TEMPERATURE`). The climate solver
(`crates/system/src/planet/climate/settle.rs`) iterates the albedo and
the mean temperature to a fixed point. The tilt, the air and the
rotation do not change the contrast; the tilt changes only where the
light falls on the cap (`sunlit_cap`, see
[Planet atmospheres, "Ice weighted by sunlight"](planet-atmospheres.md)).
There is no profile by latitude or season in the timeline, and no map
temperature yet.

### What #796 will do

Not written yet. The plan, from the W3 design
(`docs/superpowers/specs/2026-11-28-w3-spatial-climate-design.md`) and
study 42:

1. **The law in `science`**: the mode solution above, with `D` from
   WK97's scaling and `D₀` fitted on Earth (see
   [Calibrations](#calibrations)).
2. **Inside the albedo fixed point**: only the annual-mean shape, with
   `B` the solver's own infrared slope at its mean. The ice line is the
   root of the profile at the ice-line temperature; the ice share feeds
   the albedo as today. The 42 K constant goes.
3. **The two temperatures become the planet's own**: the frozen
   threshold and the ice-free one are the means at which its profile
   puts the ice line at the equator and at the pole, so the frozen
   branch and the ice line agree on every planet.
4. **After convergence, once**: the seasonal profile, land and sea
   apart, by latitude band and by equal-time season step from the
   northern spring equinox, solved in closed form. The timeline
   publishes it with the ice line and the ice share, for the map (W3a,
   #797) to lay out.
5. **Every planet with a surface** gets a profile. An airless body gets
   local radiative balance (`D = 0`). A tidally locked planet keeps
   today's behaviour until #604 brings the lock flag.

Left to the plan of #796: the number of modes, bands and internal season
steps (the steps follow the eccentricity), smoothing the albedo step
only if the ice-line root is not unique, and the ice-belt search past
54.7° of tilt.

### Calibrations

Each has, in study 42, what was searched and not found.

- **`D₀ = 0.496 W m⁻² K⁻¹`.** Fitted so that Earth's `T₂` is NCC81's
  observed −28.0 °C, with the solver's `B` (1.98) and a co-albedo that
  steps at the ice edge (0.70 ice-free, 0.38 under ice, `x_s = 0.898`).
  It sits inside the published range (0.54 to 0.649), below NCC81's
  because the step carries less of the albedo's latitude shape than
  Earth's observed co-albedo. Every source fits `D₀` the same way;
  none gives it from first principles.
- **`ν = 0.5 W m⁻² K⁻¹`, the land–sea coupling.** NCC81 give no
  number. Fitted on the northern hemisphere's seasonal amplitude,
  15.5 °C. Two checks it was not fitted on: the lag comes out at 33 days
  (observed 32) and the southern hemisphere at 7.4 °C (NCC81: "about
  8 °C").
- **The 75 m mixed layer.** A modelling choice in every source (WK97
  take 50 m); NCC81's value, with which `ν` was fitted. The observed
  global mean depth (de Boyer Montégut et al. 2004) was not reached.
- **`C_solid ≈ 1 × 10⁶ J m⁻² K⁻¹`.** Vladilo et al.'s order of
  magnitude for half a metre of rock or ice.
- **The ice-line temperature, −5 °C.** Fitted today with the 42 K so
  that Earth keeps about a tenth of its disc under ice
  ([Planet atmospheres, "Calibration of the ice line"](planet-atmospheres.md)).
  #796 prints Earth's ice share with the new profile and refits it only
  if the share leaves its target.

### Where it departs from the science

These hold once #796 lands:

- **`D` outside its tested range.** WK97's scaling is applied beyond
  1/3–3 bar and a 24 h day, with no radius term and no guard.
- **Tropics as steep as the modes.** No Hadley cell flattens them
  (NCC81's `T₄`).
- **No seasonal snow in the albedo.** The ice line is the annual one;
  `ν` absorbs Earth's seasonal snow.
- **One co-albedo for land and sea**, as NCC81 take it; ice-covered sea
  counts as land.
- **No latitude shape of the albedo** but the ice step: a warm planet
  with no ice is somewhat flatter than its clouds would make it (#801).
- **Slow rotators that are not locked keep the zonal form**: no
  published guard was found.
- **Mars's CO₂ caps are not part of the profile**: the profile draws a
  water-ice edge; the frosts stay in the surface cover.

## Sources

1. North, G. R., Cahalan, R. F. & Coakley, J. A. 1981, "Energy balance
   climate models", *Reviews of Geophysics and Space Physics* 19, 91–121,
   [doi:10.1029/RG019i001p00091](https://doi.org/10.1029/RG019i001p00091).
   The mode solution (eqs. 22–31), Earth's `T₂`, the ice edge (eqs. 15,
   37), land and sea columns (§ 3, eqs. 54–59), Table I.
2. Williams, D. M. & Kasting, J. F. 1997, "Habitable planets with high
   obliquities", *Icarus* 129, 254–267,
   [doi:10.1006/icar.1997.5759](https://doi.org/10.1006/icar.1997.5759).
   The scaling of `D` (eq. 9).
3. Spiegel, D. S., Menou, K. & Scharf, C. A. 2008, "Habitable climates",
   *The Astrophysical Journal* 681, 1609–1623,
   [doi:10.1086/588089](https://doi.org/10.1086/588089), preprint
   [arXiv:0711.4856](https://arxiv.org/abs/0711.4856).
4. Spiegel, D. S. et al. 2010, "Generalized Milankovitch cycles and
   long-term climatic habitability", *The Astrophysical Journal* 721,
   1308–1318,
   [doi:10.1088/0004-637X/721/2/1308](https://doi.org/10.1088/0004-637X/721/2/1308).
5. Dressing, C. D. et al. 2010, "Habitable climates: the influence of
   eccentricity", *The Astrophysical Journal* 721, 1295–1307,
   [doi:10.1088/0004-637X/721/2/1295](https://doi.org/10.1088/0004-637X/721/2/1295).
6. Vladilo, G. et al. 2013, "The habitable zone of Earth-like planets
   with different levels of atmospheric pressure", *The Astrophysical
   Journal* 767, 65,
   [doi:10.1088/0004-637X/767/1/65](https://doi.org/10.1088/0004-637X/767/1/65),
   preprint [arXiv:1302.4566](https://arxiv.org/abs/1302.4566). Heat
   capacities (eqs. A1–A2) and eccentric seasons (appendix A.5).
7. Rose, B. E. J., Cronin, T. W. & Bitz, C. M. 2017, "Ice caps and ice
   belts: the effects of obliquity on ice-albedo feedback", *The
   Astrophysical Journal* 846, 28,
   [doi:10.3847/1538-4357/aa8306](https://doi.org/10.3847/1538-4357/aa8306).
8. Showman, A. P., Wordsworth, R. D., Merlis, T. M. & Kaspi, Y. 2013,
   "Atmospheric circulation of terrestrial exoplanets", in *Comparative
   Climatology of Terrestrial Planets*, University of Arizona Press,
   preprint [arXiv:1306.2418](https://arxiv.org/abs/1306.2418).
9. Haqq-Misra, J. et al. 2018, "Demarcating circulation regimes of
   synchronously rotating terrestrial planets within the habitable zone",
   *The Astrophysical Journal* 852, 67,
   [doi:10.3847/1538-4357/aa9f1f](https://doi.org/10.3847/1538-4357/aa9f1f).
10. Koll, D. D. B. & Abbot, D. S. 2016, "Temperature structure and
    atmospheric circulation of dry tidally locked rocky exoplanets",
    *The Astrophysical Journal* 825, 99,
    [doi:10.3847/0004-637X/825/2/99](https://doi.org/10.3847/0004-637X/825/2/99).
11. Ferreira, D. et al. 2014, "Climate at high-obliquity", *Icarus* 243,
    236–248,
    [doi:10.1016/j.icarus.2014.09.015](https://doi.org/10.1016/j.icarus.2014.09.015).
12. Kaspi, Y. & Showman, A. P. 2015, "Atmospheric dynamics of terrestrial
    exoplanets over a wide range of orbital and atmospheric parameters",
    *The Astrophysical Journal* 804, 60,
    [doi:10.1088/0004-637X/804/1/60](https://doi.org/10.1088/0004-637X/804/1/60).
13. Bhatnagar, S. et al. 2026, "Gen-EBM: an energy balance model for
    terrestrial planets", preprint
    [arXiv:2610.12267](https://arxiv.org/abs/2610.12267).
14. North, G. R., Mengel, J. G. & Short, D. A. 1983, "Simple energy
    balance model resolving the seasons and the continents", *Journal of
    Geophysical Research* 88, 6576–6586,
    [doi:10.1029/JC088iC11p06576](https://doi.org/10.1029/JC088iC11p06576).
    Abstract only; known through sources 1 and 2.
15. Budyko, M. I. 1969, "The effect of solar radiation variations on the
    climate of the Earth", *Tellus* 21, 611–619,
    [doi:10.3402/tellusa.v21i5.10109](https://doi.org/10.3402/tellusa.v21i5.10109).
16. James, P. B. & North, G. R. 1982, "The seasonal CO₂ cycle on Mars:
    an application of an energy balance climate model", *Journal of
    Geophysical Research* 87, 10271–10283,
    [doi:10.1029/JB087iB12p10271](https://doi.org/10.1029/JB087iB12p10271).
    Not reached; quoted through source 17.
17. Hoffert, M. I. 1984, final report of NASA grant NAGW-573,
    [NTRS 19870002240](https://ntrs.nasa.gov/citations/19870002240).
18. Battisti, D. S., *The Energy Balance Model*, lecture notes. The slab
    response to a periodic forcing; a textbook cross-check.

The derived values (the 42 K, `D₀`, `ν`, the season steps, Mars's `D`)
were computed for study 42 from these sources; its sources list says
how far each was read.

## See also

- [42-seasonal-energy-balance (Wiki)](https://github.com/cyboooooorg/map-generator/wiki/42-seasonal-energy-balance):
  the study, with every number's derivation and what was not found.
- [Planet atmospheres, climate and surface](planet-atmospheres.md):
  the global solver, the ice line and its calibration today.
- [How does axial tilt make climate zones and seasons?](axial-tilt-climate.md):
  where the light falls.
- [What does an eccentric orbit change?](eccentric-orbits.md): the
  orbit's light over a year.
- [Why does a world always show the same face to its host?](tidal-locking.md):
  the locked planets the zonal model does not cover.
