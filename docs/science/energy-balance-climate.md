# How warm is each latitude, and how much do the seasons swing?

Seen from: the climate of every planet with a surface, through its ice
line and the ice sheets under it (the share of its disc under ice, as
far as its water reaches, which sets its albedo) and, once
W3 lands, through the temperature of each latitude and each season on
the map. The study behind this page is
[Wiki study 42](https://github.com/cyboooooorg/map-generator/wiki/42-seasonal-energy-balance)
(issue #795). The code that follows it is issue #796:
[In the app](#in-the-app) says what the engine runs.

## Short answer

A planet's global climate sets one number, its mean surface temperature.
How that warmth is shared between the equator and the poles comes from
two things: where the light falls (the tilt) and how much heat the air
carries poleward. A diffusive energy balance model (EBM) writes the
second as a diffusion along the meridian, with one coefficient $D$.
Fitted to Earth's observed profile, it reproduces the 42 K between
Earth's equator and poles in the annual mean.

The model separates cleanly from a global climate solver. The transport
only moves heat around, so the global mean depends on the absorbed light
alone, never on $D$. A solver can keep its own mean and add the model's
shape on top of it, an anomaly of zero mean.

$D$ grows with the air's pressure and heat capacity, and falls with the
square of the molar mass and of the rotation rate (Williams & Kasting
1997). A thick, slowly turning air flattens the profile; a thin one,
like Mars's, leaves each latitude close to its own radiative balance.

Seasons follow from the same model once each latitude gets a heat
capacity: a thin one over land (the air and half a metre of rock), a
thick one over the sea (a 75 m mixed layer). The land swings and the sea
lags. One coupling between the two, fitted on Earth's northern
hemisphere, sets the size of the swing; its timing and the southern
hemisphere are then checks.

## The science

### One equation, mode by mode

North, Cahalan & Coakley (1981, eq. 22; NCC81 below) write the
annual-mean temperature $T(x)$, with $x = \sin\varphi$ the sine of the
latitude, as a balance at each latitude:

$$
-\frac{d}{dx}\left[D\,(1 - x^2)\,\frac{dT}{dx}\right] +
  A + B\,T(x) = Q\,S(x)\,a(x, x_s)
$$

The first term is the heat carried poleward, a diffusion. $A + BT$ is
the outgoing infrared, linear in the temperature (Budyko 1969). $Q$ is
the global-mean light (with what a haze's disc adds to it,
[radiative transfer](radiative-transfer.md#the-light-a-hazy-disc-intercepts)),
$S(x)$ its share by latitude (mean 1), and $a$
the co-albedo, the share of light absorbed, which drops at the ice edge
$x_s$ (at the edge of the ice sheets when the water does not reach that
far, see the ice line below).

Written in even Legendre polynomials, $T = \sum T_n P_n(x)$, each mode
solves on its own (eqs. 28–31):

$$
T_n = \frac{Q\,H_n(x_s)}{n(n+1)\,D + B} \quad (n \ge 2), \qquad
T_0 = \frac{Q\,H_0 - A}{B}, \qquad
H_n(x_s) = (2n+1)\int_0^1 P_n(x)\,S(x)\,a(x, x_s)\,dx
$$

The mean $T_0$ holds "for any term that is the divergence of a flux
which itself satisfies a zero condition at the endpoints" (p. 96): the
transport never changes the mean. So a solver can keep its own
non-linear mean, from its radiative column, and take from the model
only the shape $\sum_{n \ge 2} T_n P_n(x)$. The one approximation is the
linear infrared around that mean, and its slope $B$ is the only
parameter that sets the sensitivity (NCC81, p. 103). NCC81 fit
$B = 2.09$ W m⁻² K⁻¹ across Earth's latitudes; the slope of the
engine's own column for Earth is 1.98 (see
[Planet atmospheres](planet-atmospheres.md)).

Diffusion weighs $n(n+1)$: $6D$ on the second mode against $2D$ on the
first, three times more. That is why the annual profile (mostly $P_2$)
feels the transport, and the seasons (mostly $P_1$) feel the heat
capacity more.

### Earth's 42 K

NCC81 take Earth's observed $T_2 = -28.0$ °C and fit $D$ to it. The
equator-to-pole contrast of the two modes is then $-1.5\,T_2 = 42$ K
(derived): the 42 K of the fixed profile is the two-mode contrast of
Earth's observed profile. With more modes the contrast grows: the full
fit North & Coakley (1979) made to Earth's zonal means is
$302.3\text{ K} - 45.3\text{ K}\sin^2\varphi$ (as quoted by Spiegel,
Menou & Scharf 2008, eq. 4). NCC81's own model gives $T_4 = 0.5$ °C
where Earth has −3.5 °C: the real tropics are flatter, "probably due to
mean motions in the tropical atmosphere (Hadley cell)" (p. 97).

### The heat transport

Williams & Kasting (1997, eq. 9; WK97) scale $D$ from the eddy heat
flux of baroclinic waves:

$$
\frac{D}{D_0} = \frac{p}{p_0}\,\frac{c_p}{c_{p0}}
\left(\frac{m}{m_0}\right)^{-2}\left(\frac{\Omega}{\Omega_0}\right)^{-2}
$$

with $p$ the surface pressure, $c_p$ the air's heat capacity, $m$ its
molar mass and $\Omega$ the rotation rate, each against a reference
state. Their worked case at 3.12 bar gives $D = 1.56\,D_0$, which the
formula reproduces. Vladilo et al. (2013) use the same form. The engine
takes $p$, $c_p$ and $m$ of the dry air: the vapour is left out of all
three, against Earth's own dry air (`EARTH_AIR`:
[the CIPM-2007 air](radiative-transfer.md#earths-reference-air),
argon included, at the weight of Earth's dry air (0.98731 bar),
0.98728 bar in all; Wiki study 77, #1229), and out of the air column's heat
capacity $c_p\,p/g$ in the seasons too. Since issue #828, $c_p$ is read
at the global mean surface temperature the solver already holds, and
Earth's reference at 298.15 K (`DIFFUSION_REFERENCE_TEMPERATURE`), so
that Earth at 288 K gets 0.035 % under $D_E$
([gas heat capacity](gas-heat-capacity.md)).

Its tested range is narrow: WK97 keep a 24 h day and test up to about
3 bar; Vladilo et al. (2013) run 1/3 to 3 bar. Spiegel et al. (2008) warn that
GCMs "do not necessarily support the extreme simplicity" of the
$\Omega^{-2}$ law, and Ferreira et al. (2014) find in a GCM that $D$
"is itself a function of the climate" (0.7–0.8 W m⁻² K⁻¹ at 23° and 90°
of tilt, 0.15 at 54°). No source gives an exponent for the radius.

Earth's value is fitted in every model to Earth's gradient: 0.649
(NCC81), 0.58 (WK97), 0.54 (Spiegel et al. 2008), 0.600 (Vladilo et al.
2013) W m⁻² K⁻¹, each with its own $B$ and albedo.
Fitted so, $D$ carries the whole transport, the ocean's with the air's;
the water cycle takes the ocean's share back out of the tropics'
available energy (study 53,
[the ocean's share](precipitation.md#the-oceans-share-of-the-transport)).

### The ice line

The ice edge is where the annual-mean profile crosses a fixed
temperature, −10 °C in NCC81 after Budyko (1969):

$$
T_0 + \sum_{n \ge 2} \frac{Q\,H_n(s(x_s))\,P_n(x_s)}{n(n+1)\,D + B} = T_\text{ice}
$$

a root in $x_s$, with $s(x_s)$ the edge of the ice sheets under the line:
$x_s$ itself while the water reaches that far, $\max(x_s, 1 - r)$ for
caps and $\min(x_s, r)$ for a belt past the reach $r$ (#1018,
[Planet atmospheres, "Where the reach puts the ice"](planet-atmospheres.md#climate-and-surface-liquid)).
The ice makes the forcing $H_n$ depend on $x_s$, so the
ice line and the profile are solved together, and the mean at which
the edge sits at $x_s$ is not monotone. Going poleward from an
ice-covered equator, it first falls, then rises: two edges solve the
same mean over a range of temperatures. The branch where the mean falls
as the ice retreats (a large ice cap) is the unstable one of every
model of this family (NCC81, § 2). Near the pole a step albedo also
gives a small cusp, "an artifact of the mathematically convenient but
physically unrealistic step function albedo" (p. 99).

So the edge is the root on the stable branch, where the mean rises as
the ice retreats. Below that branch's lowest mean, no partial-ice state
exists and the planet freezes over; above its highest mean, it keeps no
ice. Past the reach the line moves with no more feedback: a planet with
little water has no unstable branch, and below its lowest mean the line
is global over cold, bare ground, the sheets still covering only the
reach.

Past a tilt of 53.9°, the poles receive more light in the annual mean
than the equator (derived: the pole's $\sin\beta/\pi$ against the
equator's $(2/\pi^2)\,E(\sin\beta)$, $E$ the complete elliptic
integral of the second kind; Nadeau & McGehee 2017, Fig. 2b, show the
two about equal at 54°), and ice can form as an equatorial belt instead
of polar caps (Rose, Cronin & Bitz 2017; Ferreira et al. 2014). The
54.7° often quoted is only where the second Legendre term
$s_2 = -\tfrac{5}{8} P_2(\cos\beta)$ changes sign; the engine chooses
caps or a belt from the full profile, the colder end of its ice-free
profile (`Annual::orientation`).

### The seasons

NCC81 (§ 3, eqs. 54–59) give each latitude two columns, land and sea,
because their heat capacities differ by thirty times: "about 0.16 B
years (C_L) over land and about 4.7 B years (C_W) over the ocean mixed
layer (75 m)". A coupling $\nu$ exchanges heat between the two, in
NCC81's form $(\nu/f)(T_L - T_W)$ per unit area of each column of share
$f$. The
other EBMs (WK97, Spiegel et al. 2008, Dressing et al. 2010, Vladilo et
al. 2013, Bhatnagar et al. 2026) average the capacity over the band,
which WK97 say makes them "underestimate the amplitude of the seasonal
cycle over the continents".

- **Land** holds the heat of its air column, $c_p p / g$, plus a thin
  layer of ground. Vladilo et al. (2013, eqs. A1–A2) give
  10.1 × 10⁶ J m⁻² K⁻¹ for Earth's air, and $C_\text{solid} \approx 1
  \times 10^6$ for "a layer of rock or ice with Δl = 0.5 m". So an
  airless body keeps a capacity.
- **The sea** holds a mixed layer: 75 m in NCC81 and in North, Mengel &
  Short (1983), 3.1 × 10⁸ J m⁻² K⁻¹ (derived). WK97 take 50 m, fitted to
  their seasonal amplitudes. The model writes it $\rho_0 c_{p0} h$ with
  TEOS-10's constants. TEOS-10 defines
  $c_{p0} = 3991.867\,957\,119\,63$ J kg⁻¹ K⁻¹ exactly ("We adopt the
  exact definition for $c_p^0$ to be the 15-digit value", eq. 3.3.3), and
  "$c_{p0}\Theta$ can be regarded as the 'heat content' per unit mass of
  seawater" (appendix A.14). It divides the continuity equation of an
  ocean model by "a constant density $\rho_0$ (usually taken to be
  1035 kg m⁻³, see Griffies (2004))" (appendix A.21). Over 75 m that is
  3.10 × 10⁸ J m⁻² K⁻¹ (derived), NCC81's 4.7 B years (Julian year) to
  0.04 %. Applying that whole-ocean reference density to the mixed layer
  is the model's choice: it reproduces NCC81's capacity, the value the
  75 m layer was fitted with. The model adds the air column above the
  sea: 3.20 × 10⁸ J m⁻² K⁻¹ for Earth, the value $\nu$
  is fitted with. Ice-covered sea takes the land column's capacity (ice
  is a solid), and the step sits at the ice line $x_s$ itself, where the
  co-albedo steps when the water reaches that far (past the reach the
  co-albedo steps at the sheets' edge and the sea still freezes to the
  line, #1018), not at a band edge: $\nu$ depends on it (1.02 or
  0.61 with the step on the band edge below or above, study 42, § 7).
- **One co-albedo per band.** Land and sea share the band's co-albedo,
  as in NCC81 ("For simplicity we have assumed the co-albedos for land
  and ocean areas to be the same"). With nothing else that acts on one
  column alone, their annual means are then equal for any land share,
  and only their seasonal swings differ (study 42, § 7).
- **The sea's share** is the planet's `Water::ocean_share`: the share
  `ocean_fraction` gives its water inventory in its basins, recorded
  once with the published climate, for liquid water and for a water sea
  frozen over (no liquid, water that did not run away, a surface under
  the melting point of its stable ice: the test the frozen and snowball
  states read, here whatever the plates, so that a cold body without
  plates, labelled temperate, keeps its frozen sea, #794). A body with
  no sea has none, and the solve runs it as land.

With the ice line held at its annual place, the seasonal problem is
linear. Each mode $n$ and each harmonic $k$ of the year responds as a
damped slab (NCC81 eq. 58; Battisti's lecture notes, eqs. 34–36):

$$
\hat{T}_{nk} = \frac{Q\,\hat{H}_{nk}}{n(n+1)\,D + B + i\,k\,\omega\,C}
$$

so a large capacity shrinks the swing and delays it (amplitude
$1/\sqrt{B^2 + (C\omega)^2}$, lag $\arctan(C\omega/B)$ for a lone
slab). That form holds for a capacity uniform in latitude. Where the
sea freezes, its capacity steps at the ice line (see the sea above),
and the capacity becomes a matrix over the modes,
$C_{nm} = \frac{2n+1}{2}\int P_n\,C(x)\,P_m\,dx$ per column (a
Galerkin projection, study 42, § 7): the modes then couple for every
harmonic $k \geq 1$, and each harmonic is one complex linear solve.
Solved this way, by a discrete Fourier transform over equal-time steps
of the year, there is no time stepping and no spin-up. The EBMs
that step in time need one: Spiegel et al. (2008) "at least 130 years",
Vladilo et al. (2013) "fewer than 100 orbits", Bhatnagar et al. "at least 200
model years".

On Earth, NCC81's Table I gives the northern hemisphere's observed
seasonal mode: 15.5 °C, lagging the sun by 32 days (derived from
$-13.2\cos 2\pi t - 8.1\sin 2\pi t$).

The profile also carries the transport the water cycle needs, at the 37
band edges (the poles included), south to north. With the zonal mean
$\bar T = f_L T_L + f_W T_W$, the northward transport over $2\pi a^2$ is
$-D (1 - x^2)\,\partial\bar T/\partial x$, built from the identity
$(1 - x^2) P_n' = n (P_{n-1} - x P_n)$: it is zero at the poles, and its
divergence over a band is the model's own transport
$D \sum n(n+1) \bar T_n P_n$. The absorbed sunlight per band is the band
mean of the forcing itself (insolation times co-albedo), not of its
seven-mode projection, which rings in the polar night.

### Eccentric orbits

Vladilo et al. (2013, appendix A.5) give the recipe: the light scales as
$1/(r/a)^2$, the distance and the true anomaly come from Kepler's
equation over a mean anomaly uniform in time, and the sun's declination
is $\sin\delta = \sin\varepsilon\sin\lambda$, with $\lambda$ counted
from the northern spring equinox through the longitude of perihelion.
Equal-time steps recover the orbit's mean light $1/\sqrt{1 - e^2}$ to
2 × 10⁻⁵ with 12 steps up to $e = 0.3$, 48 up to 0.5 and 96 at 0.7
(study 42, § 8, derived).

### Where the model stops

- **Slow rotators.** The diffusion is a picture of mid-latitude eddies.
  Showman et al. (2013) find that planets turning slower than about 10
  Earth days may be "all tropics" worlds, with "minimal equator-pole
  temperature differences"; Kaspi & Showman (2015) find the
  equator-to-pole contrast growing with the rotation rate. Haqq-Misra et
  al. (2018) put the slow regime of synchronous rotators at about 5 days
  or more for an Earth-sized planet. $D \propto \Omega^{-2}$ already
  flattens a slow rotator, the right way. A tidally locked planet is not
  zonal at all: its light falls on one face (Koll & Abbot 2016 give the
  onset of its day–night contrast).
- **Thin air.** $D \propto p$ goes to zero, and each latitude tends to
  its own radiative balance. For Mars at 6 mbar the scaling gives
  $D \approx 0.0011$ W m⁻² K⁻¹ (derived) with CO₂'s heat capacity near
  298 K (0.84 J g⁻¹ K⁻¹, study 42, § 9). At Mars's mean surface, about
  214 K ([atmospheres](atmospheres.md)), CO₂'s is 33.04 J mol⁻¹ K⁻¹
  against 37.129 at 298.15 K (the JANAF table, linear between its 200
  and 298.15 K rows; [gas heat capacity](gas-heat-capacity.md)), 11 %
  less, so $D \approx 0.0010$ W m⁻² K⁻¹ (derived), what the engine
  gives a Mars at that temperature since issue #828. Both stand against
  the 0.004 James & North (1982) used for its clear sky (as quoted by
  Hoffert 1984): all make Mars nearly in radiative balance by latitude,
  two to three orders below Earth.

- **A flat outgoing flux, a fast rotation.** The pole-to-equator
  contrast grows as $Q / (B + 6D)$. $B$ is the solver's slope at its
  mean: on a column at a shoulder or a plateau of its outgoing flux
  (thick CO₂, a steam atmosphere) it falls one to two orders of
  magnitude below Earth's, and $D \propto \Omega^{-2}$ does the same on
  a fast rotator. The line then runs hundreds of kelvin from where it
  was taken, and the profile's poles fall below 0 K: a super-Earth of
  14 bar of CO₂ turning in 1.8 h reaches −6 to −10 K, a steam world
  −1 334 K (Wiki study 78, derived). More modes make it colder, not
  warmer. The linear flux is a fit across Earth's zones (NCC81, § 4);
  the balances that leave Earth solve a nonlinear $I(T)$ on a latitude
  grid (WK97; Spiegel et al. 2008; Vladilo et al. 2015), and WK97 and
  Vladilo et al. 2015 declare a domain they do not leave. The engine
  publishes no profile with a temperature at or below 0 K (below); a
  nonlinear grid is left to a track of its own (issue #1251). Its poles
  may also sit below the condensation of the air's CO₂ (Turbet et al.
  2017), which the model does not hold by latitude.

### What we do not know

- How $D$ scales with radius, and with rotation far from a 24 h day:
  Vladilo et al. (2015, § 3.1.1) find $\Omega^{-4/5}$ in a 3D model over
  0.5 to 2 times Earth's rate, not WK97's $\Omega^{-2}$ (issue #816).
- How the albedo of clouds and of a low sun changes with latitude on a
  planet other than Earth (issue #801).
- A published rule for when the day-averaged light stops being valid on
  a slow rotator that is not locked.
- A published land–sea coupling $\nu$.
- An observed zonal-mean surface temperature of Mars by latitude, as
  numbers, to check the model's Mars against.

## In the app

### What the engine does

**The law** is in `science`: the mode solution above, with $D$ from
WK97's scaling written against Earth's own air,
$D = D_E\,(p/p_E)(c_p/c_{pE})(m/m_E)^{-2}(\Omega/\Omega_E)^{-2}$, and
$D_E$ fitted on Earth (see [Calibrations](#calibrations)). It runs with
modes 2 to 6.

**Inside the albedo fixed point**, only the annual-mean shape runs. $B$
is the solver's own infrared slope at its mean, a finite difference of
its outgoing infrared with the relative humidity held (Earth's 1.98).
The co-albedos on either side of the ice edge come from the solver's own
albedo, not from NCC81's. The ice line is the root on the stable branch;
the share of the ice sheets under it, as far as the water reaches
(#1018), feeds the albedo, weighted by the light the ice receives
([Planet atmospheres, "Ice weighted by sunlight"](planet-atmospheres.md)).
The fixed 42 K profile no longer sets the ice of a planet with a profile
(a tidally locked rotator still uses it, below). A body that keeps no
water, dry or in a runaway, lays no ice: its ground holds no water to
freeze, so its profile is not solved for its albedo, and the timeline
publishes no ice for it (its temperatures are still published).
`ICE_LINE_TEMPERATURE`, −5 °C, was not refitted.

**The two thresholds are the planet's own.** The mean at which the planet
is white ($T_\text{cov}$, the lowest mean of the stable branch; with
little water, the mean at which the line goes global over bare ground,
above) and the
mean above which it keeps no ice ($T_\text{free}$, the highest) are
computed for the body and for the air the solve uses; the frozen branch
swaps its CO₂ in. Each is a bracketed root, found by regula falsi with
the Illinois rule, to `ALBEDO_TOLERANCE_K` = 0.1 K, in at most 60 probes
or evaluations. A search that does not bracket its turning point keeps
its last finite probe, marked as not converged: a threshold is only the
start of the fixed point. Only a search with no finite probe at all, not
even at the ice line, fails with `system.interior.threshold-unbracketed`,
which carries only the threshold (`covered` or `free`): the probe is
always the ice line. The warm start reads only
the warmer of its own temperature and $T_\text{free}$, so its search
stops once its bracket lies at or under that temperature
(`regula_falsi_over`): the maximum is the same to the bit. A body that
keeps no water lays no ice, so its warm start is its own temperature,
with no $T_\text{free}$ floor (two dry super-earths of seed 15 settle
0.0001 and 0.0002 K colder than from the floor). On Earth they are
255.082 K and 291.876 K, where the fixed profile gave 254.15 K and
296.15 K (derived: $T_\text{ice} - 42\text{ K}/3$ and
$T_\text{ice} + \tfrac{2}{3}\,42\text{ K}$ at $T_\text{ice}$ = 268.15 K),
so the snowball threshold rises by 0.93 K and the ice-free threshold
falls by 4.27 K. The engine's Earth numbers on this page (these two
thresholds, the 10.57 % of the calibrations and the saddle-node below)
are those of the climate tests' Earth, whose fixture turns in one day of
86 400 s, not in the sidereal day: its $D$ is
$(86\,400 / 86\,164.10)^2 = 1.0055\,D_E$. They differ from study
42's 255.7 K and 292.7 K, which hold Earth's law inputs at 288 K ($B$ =
1.98, co-albedos 0.720 and 0.473, $D_E$): the engine takes $B$ and the
co-albedos at each threshold itself (at 255.082 K, $B$ = 1.64
W m⁻² K⁻¹ and co-albedos 0.692 and 0.418), and its fixture's $D$ is
1.0055 $D_E$. The ice of the branch's coldest end covers 80.1 % of the
disc on that body at 255.082 K ($x_s$ = 0.199), against study 42's
80.8 % ($x_s$ = 0.192) with modes 2 to 6 on the fixed inputs. A tidally locked
rotator, synchronous since #604, keeps the fixed
`ICE_COVERED_TEMPERATURE` and `ICE_FREE_TEMPERATURE` until its own
profile (#325).

**The frozen branch** starts from global ice, as far as its water
reaches, at the planet's own
$T_\text{cov}$, on the air inventory the planet holds, not from the
fixed 254 K. On the climate tests' Earth that start is 248.92 K, below
the 255.082 K above, mostly because the inventory air holds no vapour:
with the CO₂ its temperate branch froze with (0.0132 bar), dry, its
clouds go and its ice-free co-albedo rises from 0.677 to 0.838, and
$T_\text{cov}$ falls to 248.92 K; the same air with the 288 K vapour
gives 253.31 K. The rest, 1.8 K, is that air against the one of the
thresholds above (more CO₂, no O₂ and so no ozone, argon). Its branch's
coldest end holds 79.3 % of the disc there ($x_s$ = 0.207), the cap the
icy start would have taken; it starts under global ice instead.

**Where Earth's saddle-node sits.** With the air held and no thermostat,
sweeping the flux from 0.860 to 0.920 S⊕ in steps of 0.005, each solve
from the warm start, Earth is white at 0.865 S⊕ (226.87 K) and wears a
cap at 0.870 S⊕: 267.85 K, a cap of 44.0 % of the disc. That is where
the stable branch ends, warmer than $T_\text{cov}$ and well short of the
80.1 % of the disc the branch's coldest end holds at $T_\text{cov}$. At 0.920 S⊕
the planet is at 279.61 K with a cap of 25.9 %.

**After convergence, once**, the seasonal profile, land and sea apart,
by latitude band and by equal-time season step from the northern spring
equinox, is solved in closed form. The timeline publishes it with the
ice line and the ice share; the map lays it out in W3a (#797), with the
height and coast of
[How cold is a mountaintop?](surface-temperature.md). Every
planet with a surface gets a profile. An airless body gets local
radiative balance ($D = 0$). A tidally locked (synchronous) planet keeps
the older single-mean behaviour until its own profile (#325).

**What the timeline publishes (engine 6).** `Surface.zonal:
Option<ZonalClimate>` holds the profile's ice line
(`planet.surface.zonal.ice-edge`: none, a cap poleward of $x_s$, a belt
equatorward of it, or global), the edge of the ice sheets the albedo
used (`ice-sheet-edge`, the extent as far as the water reaches, at the
coldest end, since system engine 37, #1018; the ice line when the water
reaches that far; see "Where the reach puts the ice" in
[planet-atmospheres.md](planet-atmospheres.md)), their area share
(`ice-share`) and the seasonal profile (`profile`): the temperature of
the land and of the sea
in 36 bands equal in $x = \sin\varphi$, south to north, at 12 equal-time
steps from the northern spring equinox, each the mean of its band and of
its step. The 12-step mean of a band is the same for land and sea. The
diffusion $D$ and the slope $B$ are cause nodes (`diffusion`,
`longwave-slope`), not fields. The seasonal solve runs once per
published planet, never in the trials or the probes. A tidally locked
(synchronous) rotator publishes none (#604, until #325), nor does a
planet whose profile has a band of land or sea, or a band edge, at or
below 0 K at any step, out
of the linear model's domain (#1145, "Where the model stops"): no temperature is
clamped. Since engine 11, `ZonalClimate.water`
(`planet.surface.zonal.water`) holds the zonal water cycle over a water
sea under air: the evaporation and $P - E$ by band and step, the
available energy $A$ by band and step, and the Hadley cell's edge, a
partition of the same transport $F$; see [Where does the rain fall, and
how much?](precipitation.md).

**What it checks on Earth.** With modes 2 to 6, the annual
equator-to-pole contrast is 44.5 K and $T_4$ is −3.0 °C at the ice edge
(tier-1 test `earth_annual_contrast_is_a_check`).

### Calibrations

- **$D_E$, Earth's diffusion coefficient.** Fitted so that Earth's $T_2$
  is NCC81's observed −28.0 °C at its 288 K mean, with
  $Q = 1361/4 = 340.25$ W m⁻² (the NASA Earth fact sheet), the solver's
  $B = 1.98$ and the solver's co-albedos for Earth (0.720 ice-free, 0.473
  under ice: its Bond albedo at 288 K under its clouds with no ground ice
  and with ice everywhere), the ice edge fitted with it. It gives
  0.495 W m⁻² K⁻¹ with two modes and 0.494 with modes 2 to 6, which the
  engine runs. That is 8 % below the lowest published value (0.54): our $B$ is
  lower, and a co-albedo that only steps at the ice edge carries less of the
  latitude shape than Earth's observed one, so less transport is needed.
  Every source fits this value to Earth; none derives it. The fit reads
  no air: the air it holds for is the ratio's reference, `EARTH_AIR`,
  legacy's 0.78/0.21 bar without argon until #1229 and the CIPM-2007 air
  at the weight of Earth's dry air since, which raises every body's $D$
  by 1.644 % (Wiki study 77). A check it was
  not fitted on: with modes 2 to 6 the model gives $T_4 = -3.0$ °C at
  Earth's edge, against the observed −3.5 °C; the contrast is then
  44.5 K (42.0 K with two modes).
- **$\nu = 0.97$ W m⁻² K⁻¹, the land–sea coupling.** Fitted, in the same
  model, with ice-covered sea counted as land, on the northern
  hemisphere's seasonal amplitude, 15.5 °C (0.54 in the first fit, which
  kept the sea's capacity under ice, study 42, § 7). The southern
  hemisphere then comes out at 8.7 °C (NCC81: "about 8 °C"), but the lag at 38 days
  against the observed 32: that check fails (see
  [Where it departs](#where-it-departs-from-the-science)). Searched and
  not found: NCC81 give no number ("ν very nearly zero"); Paul (1996,
  Table I) lists every parameter of a seasonal model and has no land–sea
  term; North, Mengel & Short (1983) and North & Kim (2017) were not
  reached.
- **The 75 m mixed layer.** A modelling choice in every source (WK97
  take 50 m, which made the lag worse in the first fit of $\nu$);
  NCC81's value. With the air column above it, the sea's capacity is
  3.20 × 10⁸ J m⁻² K⁻¹, the value $\nu$ was fitted with. The observed
  global mean depth
  (de Boyer Montégut et al. 2004) was not reached.
- **$C_\text{solid} \approx 1 \times 10^6$ J m⁻² K⁻¹.** Vladilo et al. 2013's
  order of magnitude for half a metre of rock or ice. No other value of
  the ground's seasonal capacity was searched for a planet in general.
- **The ice-line temperature, −5 °C, and its band.** Fitted with the
  fixed 42 K profile so that Earth keeps 10.2 % of its disc under ice
  ([Planet atmospheres, "Calibration of the ice line"](planet-atmospheres.md)).
  With the profile (modes 2 to 6) Earth keeps 10.57 % (tier-1 test
  `earth_ice_share_stays_in_its_band`, the engine's Earth body: its own
  $B$ and co-albedos under its air's vapour, on the one-day period).
  The 10.70 % of [Planet atmospheres](planet-atmospheres.md) is the
  science fixture `test_points::earth_ice`, on the fixed law inputs
  ($B$ = 1.98, co-albedos 0.720 and 0.473, $D_E$): two setups, not a
  drift. No source gives one annual-mean
  share of Earth under ice and snow, so the band is a calibration too:
  −5 °C is kept while Earth's share stays within 9.2 % to 11.2 %, and
  is refitted on 10.2 % otherwise. It was not refitted.

### Where it departs from the science

The engine departs from the science in these ways:

- **$D$ outside its tested range.** WK97's scaling is applied beyond
  1/3–3 bar and a 24 h day, with no radius term and no guard.
- **Earth's seasons lag by 38 days, not 32.** With the solver's
  co-albedos and its lower $D$ and $B$, Earth's seasonal mode is less
  damped than in NCC81's model. The ice-covered polar sea, counted as
  land, both enlarges the swing and lengthens the lag (36 to 38.5 days
  at $\nu = 0.54$); the first fit also differed in its truncation, edge
  and land capacity (study 42, § 7). No coupling brings the lag below
  38 days (scanned from 0 to 3 W m⁻² K⁻¹). $\nu$ also absorbs what the
  model leaves out: the engine uses one land share per planet (its
  ocean share), and only the fit of $\nu$ used NCC81's 0.40 north and
  0.20 south; and no seasonal snow in the albedo.
- **No Hadley cell.** Only the ice step flattens the tropics. On Earth
  that is enough ($T_4 = -3.0$ °C against the observed −3.5 °C), but a
  planet with no ice keeps the rounder tropics of NCC81's smooth model
  ($T_4 = 0.5$ °C).
- **No seasonal snow in the albedo.** The ice line is the annual one.
- **One co-albedo for land and sea**, as NCC81 take it; ice-covered sea
  counts as land. Land and sea share the band's co-albedo, so their
  annual means are equal for any land share (study 42, § 7), which the
  map (W3a, #797) relies on. The sea's capacity is the 75 m mixed layer
  plus the air column, 3.20 × 10⁸ J m⁻² K⁻¹, the value $\nu$ was fitted
  with.
- **One ice line and one sheet edge per planet.** The albedo and the
  profile share one sheet edge, the frozen sea one ice line, for the
  whole planet, and the shape is built from the even
  modes only, so the cap (or belt) is symmetric about the equator: the
  two hemispheres have the same edge. A planet whose orbit or land and
  sea split would ice the hemispheres differently (a strongly eccentric
  orbit with the perihelion in one hemisphere's summer, land and sea
  spread unevenly between north and south) gets one edge standing for
  both, set by the annual mean.
- **A companion's light rides the planet's orbit.** The seasonal solve
  takes one orbit-mean flux per star at the planet's semi-major axis and
  eccentricity (the same sources the rest of the climate reads) and
  modulates every one of them by the planet's own $(a/r)^2$ over the
  year. A companion star therefore has no season of its own: its
  distance to the planet is taken to change with the planet's distance
  to its host, and its own orbit adds nothing. For a companion the
  planet does not orbit (an S-type orbit around one star of a binary)
  that is not true even on a circular orbit: the planet's distance to
  the companion swings by about $\pm a$ around their separation over
  the planet's year, and the companion follows its own orbit, with its
  own period, eccentricity and separation. The error is small when $a$
  is much smaller than the separation and the companion gives a small
  share of the light; it grows with $a$ over the separation, with the
  companion's share and with the eccentricities of both orbits.
- **Past $e \approx 0.95$ the perihelion passage is resolved more
  coarsely** (768 steps, the most the season grid takes).
- **No hysteresis near the turning points.** Where an ice-free state and a
  cap or belt at the end of the stable branch both balance, the engine
  keeps the ice. At 90° of tilt that is a belt of 17 % or more, over 2.5
  to 2.9 K (smaller belts are unstable: Rose et al. 2017's small
  ice-belt instability); on Earth, 0.1 K at the cusp near the pole
  (study 42, § 10). A
  planet that came from a warmer past would stay ice-free.
- **No latitude shape of the albedo** but the ice step: a warm planet
  with no ice is somewhat flatter than its clouds would make it (#801).
  On the reference Earth the global absorbed sunlight is CERES's within
  1 %, but the tropics absorb 9 to 24 W m⁻² less and the bands centred
  44° to 59° 18 to 42 W m⁻² more (`docs/science/surface-layers.md`, "Earth's A against
  CERES").
- **Slow rotators that are not locked keep the zonal form**: no
  published guard was found.
- **Mars's CO₂ caps are not part of the profile**: the profile draws a
  water-ice edge; the frosts stay in the surface cover.

## Sources

1. North, G. R., Cahalan, R. F. & Coakley, J. A. 1981, "Energy balance
   climate models", *Reviews of Geophysics and Space Physics* 19, 91–121,
   [doi:10.1029/RG019i001p00091](https://doi.org/10.1029/RG019i001p00091).
   The mode solution (eqs. 22–31), Earth's $T_2$ and $T_4$, the ice edge
   (eqs. 15, 37), land and sea columns (§ 3, eqs. 54–59), Table I, the
   infrared parameterisation and Cess's zonal fit (§ 4).
2. Williams, D. M. & Kasting, J. F. 1997, "Habitable planets with high
   obliquities", *Icarus* 129, 254–267,
   [doi:10.1006/icar.1997.5759](https://doi.org/10.1006/icar.1997.5759).
   The scaling of $D$ (eq. 9); appendix E, an outgoing flux polynomial in
   $T$ over 190–380 K solved on 18 zones, read for Wiki study 78.
3. Spiegel, D. S., Menou, K. & Scharf, C. A. 2008, "Habitable climates",
   *The Astrophysical Journal* 681, 1609–1623,
   [doi:10.1086/588089](https://doi.org/10.1086/588089), preprint
   [arXiv:0711.4856](https://arxiv.org/abs/0711.4856). A latitude grid
   (§ 2.2, read for study 78; its § 2.1 cooling read in a summary).
4. Dressing, C. D. et al. 2010, "Habitable climates: the influence of
   eccentricity", *The Astrophysical Journal* 721, 1295–1307,
   [doi:10.1088/0004-637X/721/2/1295](https://doi.org/10.1088/0004-637X/721/2/1295).
5. Vladilo, G. et al. 2013, "The habitable zone of Earth-like planets
   with different levels of atmospheric pressure", *The Astrophysical
   Journal* 767, 65,
   [doi:10.1088/0004-637X/767/1/65](https://doi.org/10.1088/0004-637X/767/1/65),
   preprint [arXiv:1302.4566](https://arxiv.org/abs/1302.4566). Heat
   capacities (eqs. A1–A2) and eccentric seasons (appendix A.5).
6. Rose, B. E. J., Cronin, T. W. & Bitz, C. M. 2017, "Ice caps and ice
   belts: the effects of obliquity on ice-albedo feedback", *The
   Astrophysical Journal* 846, 28,
   [doi:10.3847/1538-4357/aa8306](https://doi.org/10.3847/1538-4357/aa8306).
7. Showman, A. P., Wordsworth, R. D., Merlis, T. M. & Kaspi, Y. 2013,
   "Atmospheric circulation of terrestrial exoplanets", in *Comparative
   Climatology of Terrestrial Planets*, University of Arizona Press,
   preprint [arXiv:1306.2418](https://arxiv.org/abs/1306.2418).
8. Haqq-Misra, J. et al. 2018, "Demarcating circulation regimes of
   synchronously rotating terrestrial planets within the habitable zone",
   *The Astrophysical Journal* 852, 67,
   [doi:10.3847/1538-4357/aa9f1f](https://doi.org/10.3847/1538-4357/aa9f1f).
9. Koll, D. D. B. & Abbot, D. S. 2016, "Temperature structure and
   atmospheric circulation of dry tidally locked rocky exoplanets",
   *The Astrophysical Journal* 825, 99,
   [doi:10.3847/0004-637X/825/2/99](https://doi.org/10.3847/0004-637X/825/2/99).
10. Ferreira, D. et al. 2014, "Climate at high-obliquity", *Icarus* 243,
    236–248,
    [doi:10.1016/j.icarus.2014.09.015](https://doi.org/10.1016/j.icarus.2014.09.015).
11. Kaspi, Y. & Showman, A. P. 2015, "Atmospheric dynamics of terrestrial
    exoplanets over a wide range of orbital and atmospheric parameters",
    *The Astrophysical Journal* 804, 60,
    [doi:10.1088/0004-637X/804/1/60](https://doi.org/10.1088/0004-637X/804/1/60).
12. Bhatnagar, S. et al. 2026, "Gen-EBM: an energy balance model for
    terrestrial planets", preprint
    [arXiv:2610.12267](https://arxiv.org/abs/2610.12267).
13. North, G. R., Mengel, J. G. & Short, D. A. 1983, "Simple energy
    balance model resolving the seasons and the continents: application
    to the astronomical theory of the ice ages", *Journal of Geophysical
    Research* 88, 6576–6586,
    [doi:10.1029/JC088iC11p06576](https://doi.org/10.1029/JC088iC11p06576).
    Abstract only; known through sources 1 and 2.
14. Budyko, M. I. 1969, "The effect of solar radiation variations on the
    climate of the Earth", *Tellus* 21, 611–619,
    [doi:10.3402/tellusa.v21i5.10109](https://doi.org/10.3402/tellusa.v21i5.10109).
15. James, P. B. & North, G. R. 1982, "The seasonal CO₂ cycle on Mars:
    an application of an energy balance climate model", *Journal of
    Geophysical Research* 87, 10271–10283,
    [doi:10.1029/JB087iB12p10271](https://doi.org/10.1029/JB087iB12p10271).
    Not reached; quoted through source 16.
16. Hoffert, M. I. 1984, final report of NASA grant NAGW-573,
    [NTRS 19870002240](https://ntrs.nasa.gov/citations/19870002240).
17. Battisti, D. S., *The Energy Balance Model*, lecture notes
    (University of Bergen copy). The slab response to a periodic forcing
    (eqs. 34–36); a textbook cross-check.
18. Paul, A. 1996, "A seasonal energy-balance climate model for coupling
    to ice-sheet models", *Annals of Glaciology* 23, 174. Table I: the
    parameters of a seasonal model, with no land–sea coupling.
19. North, G. R. & Kim, K.-Y. 2017, *Energy Balance Climate Models*,
    Wiley-VCH,
    [doi:10.1002/9783527698844](https://doi.org/10.1002/9783527698844).
    Not reached (no open copy); searched for a land–sea coupling.
20. de Boyer Montégut, C. et al. 2004, the global climatology of the
    ocean's mixed-layer depth, *Journal of Geophysical Research* 109,
    C12003. Not reached.
21. NASA Space Science Data Coordinated Archive,
    [Earth fact sheet](https://nssdc.gsfc.nasa.gov/planetary/factsheet/earthfact.html):
    solar irradiance 1361.0 W m⁻².
22. IOC, SCOR & IAPSO 2010, *The international thermodynamic equation of
    seawater – 2010: Calculation and use of thermodynamic properties*,
    Intergovernmental Oceanographic Commission, Manuals and Guides
    No. 56, UNESCO, 196 pp.,
    [TEOS-10 manual](https://www.teos-10.org/pubs/TEOS-10_Manual.pdf).
    Read: § 3.3 (eq. 3.3.3, $c_{p0}$, p. 27), appendix A.14 ($c_{p0}\Theta$
    as heat content, p. 99) and appendix A.21 ($\rho_0$, p. 117), printed
    page numbers (PDF pages 37, 109 and 127).
23. Griffies, S. M. 2004, *Fundamentals of Ocean Climate Models*,
    Princeton University Press. Not reached; cited by TEOS-10 for
    $\rho_0 = 1035$ kg m⁻³.
24. Nadeau, A. & McGehee, R. 2017, "A simple formula for a planet's
    mean annual insolation by latitude", *Icarus* 291, 46–50,
    doi:10.1016/j.icarus.2017.01.040. Full text read in arXiv:1510.04542:
    the annual-mean insolation by latitude, and Fig. 2b, poles and
    equator about equal at a tilt of 54°.
25. Nadeau, A. & McGehee, R. 2021, "Approximating annual mean incoming
    solar radiation", *Journal of Mathematical Analysis and Applications*
    500, 125129, doi:10.1016/j.jmaa.2021.125129. Full text read in
    arXiv:1810.10081: the Legendre series of the annual-mean insolation
    (Theorem 1.1) and Fig. 8b, the same 54°.
26. Petit, G. & Luzum, B. (eds.) 2010, *IERS Conventions (2010)*, IERS
    Technical Note 36, Verlag des Bundesamts für Kartographie und
    Geodäsie, Table 1.2: Earth's nominal mean angular velocity
    ω = 7.292115 × 10⁻⁵ rad/s (GRS80), whose 2π / ω (about 86 164.10 s)
    is the rotation $D_E$ holds for.
27. Vladilo, G., Silva, L., Murante, G., Filippi, L. & Provenzale, A.
    2015, "Modeling the surface temperature of Earth-like planets",
    *ApJ* 804, 50, arXiv:1504.07474: an outgoing flux tabulated by
    column and read at each zone's temperature, and the domain it is
    tested over (§§ 2.2, 3.1; abstract).
28. Turbet, M., Forget, F., Leconte, J., Charnay, B. & Tobie, G. 2017,
    "CO₂ condensation is a serious limit to the deglaciation of
    Earth-like planets", *Earth Planet. Sci. Lett.* 476, 11,
    arXiv:1703.04624: fast rotation steepens the pole-to-equator
    contrast and CO₂ condenses at the poles (§§ 3.1, 3.4.2).

The values marked "derived" were computed for study 42 from these
sources and, for the solver's $B$ and co-albedos, from the engine's own
column. $D_E$, $\nu$, the 75 m layer, $C_\text{solid}$ and the ice-share
band are calibrations (see [Calibrations](#calibrations)). Study 42's
sources list says how far each source was read.

## See also

- [42-seasonal-energy-balance (Wiki)](https://github.com/cyboooooorg/map-generator/wiki/42-seasonal-energy-balance):
  the study, with every number's derivation and what was not found.
- [78-zonal-balance-out-of-its-domain (Wiki)](https://github.com/cyboooooorg/map-generator/wiki/78-zonal-balance-out-of-its-domain):
  where the linear profile falls below 0 K, and the rule the engine
  keeps.
- [Planet atmospheres, climate and surface](planet-atmospheres.md):
  the global solver, the ice line and its calibration today.
- [How does axial tilt make climate zones and seasons?](axial-tilt-climate.md):
  where the light falls.
- [How cold is a mountaintop, and how far inland do the seasons
  grow?](surface-temperature.md): how the map lays this profile out on
  the relief.
- [Where does the rain fall, and how much?](precipitation.md): the
  water cycle that partitions this profile's energy flux.
- [What does an eccentric orbit change?](eccentric-orbits.md): the
  orbit's light over a year.
- [Why does a world always show the same face to its host?](tidal-locking.md):
  the locked planets the zonal model does not cover.
