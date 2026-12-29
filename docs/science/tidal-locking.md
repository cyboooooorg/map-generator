# Why does a world always show the same face to its host?

Seen from: the planet view of a moon or of a planet close to a red dwarf:
the world card ("tidally locked", or "3:2 spin–orbit resonance"), the body
card in the **Info** panel ("Day: locked to its parent", or "3:2
resonance"), the *Light and season* panel, and the **Rotation dial**, whose
figures read "Synchronous rotation · Libration" or "3:2 spin–orbit
resonance · Rotation".

## Short answer

A planet raises tides on its moon, and a star on a close planet. The tidal
bulges lag a little behind, so the host's gravity pulls on them like a brake
and slows the spin. The spin stops slowing when one turn takes exactly one
orbit: the body then keeps the same face towards its host. The brake is
fierce close in and feeble far out, which is why the Moon is locked to the
Earth but the Earth is not locked to the Sun. Locked bodies on an
elliptical orbit still turn at a steady pace while their orbital speed
changes, so their host swings a little back and forth in their sky: the
libration. A markedly eccentric orbit can trap the spin in another rhythm
instead, like Mercury's three turns every two years. The same tides also
round the orbit, but far more slowly than they brake the spin, so only the
closest planets lose their eccentricity.

## The science

![A locked moon on an eccentric orbit at eight moments, its marked meridian turning steadily while the planet's direction swings by up to 29 degrees either side](images/tidal-locking-libration.svg)

### Tides brake the spin

A host of mass $M$ stretches a body along the line between them. If the
body were perfectly elastic, its bulges would point straight at the host.
Real bodies are not: "Frictional forces inside the planet prevent the bulges
from aligning perfectly with the host star and result in torques that alter
the planet's rotational angular momentum. Eventually the tidal torques fix
the rotation rate at a specific frequency, a process called tidal locking"
(Barnes 2017). A body that spins faster than it orbits carries its bulges
ahead of the host, and the host pulls them back: the spin slows. The end
point for a circular orbit is synchronous rotation, one turn per orbit.

For a body of radius $R$, moment of inertia $I$ and initial spin rate
$\omega$, on an orbit of semi-major axis $a$ round a host of mass $M$, the
time to despin is (Gladman et al. 1996, as quoted by Thirouin et al. 2014):

$$
t_\text{lock} \approx \frac{\omega\,a^6\,I\,Q}{3\,G\,M^2\,k_2\,R^5}
$$

$G$ is the gravitational constant. $Q$ measures how much tidal energy the
body loses as heat each cycle (a low $Q$ loses more), and the Love number
$k_2$ how far it deforms. For a solid body of density $\rho$, surface
gravity $g$ and rigidity $\mu$ (Thirouin et al. 2014, after Gladman et al.
1996):

$$
k_2 \approx \frac{1.5}{1 + \dfrac{19\,\mu}{2\,\rho\,g\,R}}
$$

**In words.** The time grows as the sixth power of the distance: a body
twice as far out takes 64 times as long to lock. It shrinks as the square of
the host's mass. With $I$ proportional to the body's mass times $R^2$, the
body's own size drops out at a given density, except through $k_2$: small,
rigid bodies deform less and lock more slowly.

**Orders of magnitude.** With an initial day of 12 hours, $Q = 100$,
$k_2 = 0.3$ and Earth's moment of inertia ($0.33\,mR^2$, NASA), the formula
gives:

| Body and host | Distance | Time to lock |
| --- | --- | --- |
| Earth, the Sun | 1 AU | about 166 Gyr, 36 times the Sun's age |
| Mercury's distance, the Sun | 0.387 AU | about 0.56 Gyr |
| Any rocky planet, a 0.2 M☉ red dwarf | 0.1 AU | a few thousand years |

These are this article's evaluations of the formula, not measured values:
$Q$ and $k_2$ are uncertain by factors of several. For the Moon at its
present distance from the Earth, with its own moment of inertia
($0.394\,mR^2$, NASA), they give about 4 million years with $k_2 = 0.3$,
and about 24 million years with $k_2 \approx 0.05$ from
the rigidity of rock ($\mu = 3 \times 10^{10}$ Pa, the value Thirouin et
al. 2014 take from Gladman et al. 1996). The Moon formed much closer than
that (Canup 2005), where the brake is stronger still: it locked early.

### The Moon, and close-in planets

The Moon turns once in 27.32 days, exactly its orbital period round the
Earth (NASA Moon fact sheet): we always see the same hemisphere. The tide it
raises in turn on the Earth pushes it outwards (Canup 2005), now by 3.8 cm a
year (NASA).

Pluto and Charon went one step further: each keeps the same face to the
other. Pluto's day of 6.387 days equals Charon's orbit (NASA Pluto fact
sheet; JPL satellite elements).

Round other stars, the brake is strongest where planets orbit closest to
light, low-mass stars. Barnes (2017) finds "tidal locking is possible for
most planets in the habitable zones of GKM dwarf stars", and that the
habitable-zone planets of the smallest M dwarfs are "very likely to be
circularized within 1 Gyr and hence those planets will be synchronous
rotators". Close-in giants lock too: the hot Jupiter HD 209458 b "was
likely tidally spun down to synchronous rotation very quickly" (Barnes &
O'Brien 2002).

The same tides also stand a locked body upright. Heller, Leconte & Barnes
(2011) find that "Earth-like obliquities of terrestrial planets in the IHZ
around <0.25 solar mass (M_sun) stars are eroded in <0.1 Gyr". A tilted
axis would make the host climb and sink in the sky over a year.

### Libration: a steady spin on an uneven orbit

A locked body turns at a steady rate, the mean motion of its orbit. On an
elliptical orbit, though, it moves fast near periapsis and slowly near
apoapsis (Kepler's second law: equal areas in equal times). Its position
on the orbit is given by the true anomaly $\nu$; the mean anomaly $M_a$
grows steadily with time and is what the spin follows. The host's direction
seen from the body therefore drifts from the face that points to it on
average by (Murray & Dermott 1999, ch. 2, the equation of the centre):

$$
\nu - M_a \approx 2e\,\sin M_a + \tfrac{5}{4}\,e^2 \sin 2M_a
$$

where $e$ is the eccentricity.

**In words.** Out of periapsis the body runs ahead of its steady spin, so
the host drifts one way in its sky; past apoapsis it lags and the host
drifts back. The swing, about $\pm 2e$ radians, is the optical libration in
longitude. Nothing wobbles: the body's spin is steady, its orbital speed is
not.

**Orders of magnitude.** The Moon's eccentricity, 0.0549 (NASA), gives
$\pm 6.3°$: from the Earth we see a little round each limb in turn. Io's,
0.004 (JPL), gives $\pm 0.5°$. The Moon's spin axis also leans 6.68° from
its orbit's axis (NASA), which tips the Earth north and south in its sky:
the libration in latitude.

### Spin–orbit resonances: Mercury's three turns in two years

A body that is not quite round, on an eccentric orbit, can be caught
before it reaches one turn per orbit. Mercury turns in 58.65 days and
orbits in 87.97 (NASA): three turns every two orbits, a 3:2 resonance. Its
solar day lasts 176 days, two of its years. The rhythm holds because "the
axis of minimum moment of inertia is always aligned with the direction to
the Sun when Mercury is at the perihelion of its orbit" (Correia & Laskar
2009).

How it got there is a matter of chance. Mercury's eccentricity has varied
chaotically, between near zero and more than 0.45, and in simulations of its
history the 3:2 state is the most likely outcome, "occurring about 55.4% of
the time" (Correia & Laskar 2009, summarising Correia & Laskar 2004). Barnes
(2017) puts the general case plainly: locked planets "on eccentric orbits
will either librate or rotate super-synchronously".

Where is the line between one turn per orbit and three turns every two?
Ribas et al. (2016) follow the spin of Proxima b, an Earth-mass planet of
a red dwarf, with a tidal model (a Maxwell rheology, as in Makarov 2012).
"the ω≈3n/2 rotation becomes stable for an eccentricity greater than
0.06–0.07", and "capture is rather unlikely for an eccentricity below
0.06": "At eccentricities lower than 0.06, the most probable state becomes
the synchronous one". Capture into 3:2 gets likelier as the eccentricity
grows: Makarov (2012) finds "entrapment in the 3:2 resonance is inevitable
at eccentricities between 0.2 and 0.41" for a Mercury-like planet. Above
$e = 0.16$ the 2:1 rhythm becomes stable too (Ribas et al. 2016). The
0.06 line is for Proxima b's orbital period and one tidal model.

### Tides round the orbit too, but slowly

The tides raised on a planet also damp its orbital eccentricity. For a
planet of mass $m$ and radius $R$ on an orbit of semi-major axis $a$ and
mean motion $n$ round a star of mass $M$, with the modified quality factor
$Q' = 3Q/2k_2$, the time to round the orbit is (Goldreich & Soter 1966,
as written by Jackson, Greenberg & Barnes 2008):

$$
\tau_e = \frac{4}{63}\,Q'\,\frac{m}{M}\left(\frac{a}{R}\right)^5\frac{1}{n}
$$

**In words.** It grows as the 6.5th power of the distance, against the
sixth for the spin: the tides round an orbit a hundred thousand to a
million times more slowly than they despin the planet.

**Orders of magnitude.** For an Earth with $Q = 100$ and $k_2 = 0.3$
($Q' = 500$), this article's evaluation is about $10^8$ Gyr at 1 AU from
the Sun. Only planets within about 0.05 AU of a red dwarf, or 0.07 AU of
the Sun, are circularised in 4.6 Gyr (the Sun's age; the generator uses the age
of each system). The habitable zone of a red dwarf is
despun but keeps its eccentricity, which is why Mercury-like and
red-dwarf planets can be in 3:2. The formula is the planetary term of
Jackson et al.'s equation 4, read in their preprint; it is rewritten here
with $Q'$ for their $Q_p$ (they fold the Love number into $Q$, "similar to
the $Q'$ of Goldreich & Soter").

```mermaid
flowchart LR
  A["A fast-spinning body<br/>close to its host"]
  B["Tides raise a bulge<br/>that lags behind"]
  C["The host pulls the bulge<br/>back: the spin slows"]
  D{"Eccentricity<br/>under about 0.06?"}
  E["One turn per orbit:<br/>synchronous, with<br/>a libration of ±2e"]
  F["Likely held in a<br/>resonance such as<br/>3:2 (Mercury)"]
  A --> B --> C --> D
  D -- yes --> E
  D -- "no, and the body<br/>is not quite round" --> F
```

### What we do not know

- **$Q$ and $k_2$.** They depend on a body's interior and on the tidal
  frequency, and the common models disagree. Barnes (2017) compares two
  of them and finds, for example, that one predicts "the Earth's rotation
  rate would have synchronized after 4.5 Gyr if its initial rotation period
  was 3 days, it had no satellites, and it always maintained the modern
  Earth's tidal properties". Locking times are good to orders of magnitude
  at best.
- **Atmospheres.** A star heats an atmosphere unevenly, and the resulting
  thermal tide pushes against the solid tide: thermal tides "cause Venus to
  rotate retrogradely" (Leconte et al. 2015). The same authors find that
  "even a relatively thin atmosphere can drive terrestrial planets' rotation
  away from synchronicity" round stars more massive than about 0.5 to 0.7
  solar masses. Habitable-zone planets of K stars may not be locked at
  all.
- **Which resonance.** Capture into 1:1, 3:2 or 2:1 depends on the
  eccentricity's history, which is chaotic for Mercury and unknown for
  exoplanets (Correia & Laskar 2009). Ribas et al. (2016) add: "This
  highlights the need for further constraints on the eccentricity of the
  planet, its possible evolution, and the existence of additional
  planets".

## In the app

*The rewrite brakes every planet's spin with its star's tides (track T2,
#604), and a giant's regular moons' with their giant's (#1296): a moon
locked to its giant publishes obliquity 0. A rocky planet's giant-impact
moon brakes it first, then the star's tides (#1297); the viewer's dial
comes with T5 (#607); the legacy app's rules are in `legacy-final`.*

### What you see

- **A planet's spin state.** Every planet's spin in the timeline carries
  a state: `free` (still turning, or a fluid planet at its
  pseudo-synchronous rate), `synchronous` (one turn per orbit, its
  longitude 0° facing the star on average), `resonant` (3:2 or 2:1,
  three turns every two orbits or two per orbit) or `corotating` (one
  turn per orbit of its impact moon, which the planet's tides stopped
  there, as Pluto with Charon). Its rotation period is then exactly the
  orbit's, two thirds of it, half of it or the moon's.
- **A synchronous planet has no seasons by latitude.** Its climate reads
  it locked: the ice forms on its night side, the lava rule reads the
  temperature under the star, and it publishes no zonal profile; its
  world says "no zonal profile" (`world.climate.no-zonal-profile`).
  Rocky planets on orbits of one to three days round a Sun-like star,
  the lava worlds, end there.
- **A planet in 3:2 or 2:1 keeps a rotating climate**, with the slow
  day its resonance gives.
- **A planet far out keeps almost its birth spin.** The Sun slows a fast
  Earth at 1 au by about 0.3 % in 4.6 Gyr: tides from the star alone
  never make an Earth's day 24 hours.
- **Giants and mini-Neptunes never lock.** Once despun they turn a little
  faster than their orbit, pseudo-synchronously.

### How it computes them

**The brake.** [science/src/tides.rs](https://github.com/cyboooooorg/map-generator/blob/main/crates/science/src/tides.rs)
holds Barnes (2017)'s constant-phase-lag law (his equations 1 to 5):

$$
\frac{d\Omega}{dt} = -\frac{Z'}{8 M r_g^2 R^2 n}\left(4\varepsilon_0 + e^2\left[-20\varepsilon_0 + 49\varepsilon_1 + \varepsilon_2\right] + 2\sin^2\psi\left[-2\varepsilon_0 + \varepsilon_8 + \varepsilon_9\right]\right),
\qquad Z' = \frac{3 G^2 k_2 M_\star^2 (M + M_\star) R^5}{a^9 n Q}
$$

where the $\varepsilon$ are the signs of $2\Omega - 2n$, $2\Omega - 3n$,
$2\Omega - n$, $\Omega - 2n$ and $\Omega$, and $\psi$ the obliquity. At
$e = 0$ and $\psi = 0$ it is
$|d\Omega/dt| = \tfrac32 G (k_2/Q) M_\star^2 R^3 / (r_g^2 M a^6)$, half
the rate of Gladman et al.'s formula above. Between two sign flips the
rate is constant, so the spin falls in a straight line: the app
integrates it exactly, from the spin the planet was born with to the
system's age, first above $2n$, then between $1.5n$ and $2n$. The body
reaches the end of the brake at $1.5n$: below it this law has a known
flaw (its bracket $4 - 68e^2$ vanishes near $e = 0.24$; Barnes's
equation 6 gives the CPL equilibrium as the orbital period below
$e = \sqrt{1/19}$ and $2P/3$ above it, printed "for $e \le \sqrt{1/19}$",
a typo for $\ge$), so a planet
there is despun, and a planet born slower than $1.5n$ is despun from the
start. Its $k_2/Q$ is the one its tidal heat uses
([planet interiors](planet-interiors.md#the-heat-inside)); its moment of
inertia is its own structure's for a rocky or icy planet, Jupiter's
0.254 for every planet wrapped in hydrogen and helium.

**The asked day.** An asked `earth-like` or `mars-like` takes its body's
measured rotation period against the stars, as it takes its obliquity:
23.9345 h for the Earth and 24.6229 h for Mars (NASA fact sheets, source 27
below). It is the day the planet has now, so neither its moon nor its star
brakes it again. The star's tides still decide whether it can have that
day: the engine brakes a planet born at break-up, the fastest birth
there is, over the age. If it still turns at least as fast as the asked
day, a slower birth left that day, and the day stands. If not, the
star's tides win: an `earth-like` asked round a 0.2 $M_\odot$ star is
synchronous. An asked Earth with its own day also has a heat transport
near the Earth's, which goes as the period squared (#1533).

The other asked planets of the Solar System take their body's measured spin
the same way (#1535):

| Asked | Spin | Tilt | Source |
| --- | --- | --- | --- |
| `mercury-like` | 3:2 | 0.03° | 27 |
| `venus-like` | 5832.6 h | 177.36° | 27 |
| `jupiter-like` | 9.925 h | 3.1° | 27 |
| `saturn-like` | 10.561 h | 26.7° | 27 (tilt), 28 |
| `uranus-like` | 17.248 h | 97.77° | 27 (tilt), 29 |
| `neptune-like` | 16.11 h | 28.3° | 27 |

A tilt above 90° is a spin against the orbit: Venus and Uranus turn
backwards. For Saturn the rotation is its interior's, read in the waves its
oscillations raise in the rings, "significantly faster" than the radio
periods (10.656 h in the fact sheet). A giant follows the Earth's rule. A
Mercury is asked for its resonance and not for its 58.65 days, because its
orbit is drawn in a band: it is held in 3:2 whatever its seed, with no
capture draw. Without this, 3 of the first 8 seeds were in 3:2, 2 in 2:1 and
3 turned freely.

**The end state** ([system/src/spin.rs](https://github.com/cyboooooorg/map-generator/blob/main/crates/system/src/spin.rs)):

- a fluid (enveloped) planet never turns slower than
  $\omega/n = N(e)/\Omega(e)$, about $1 + 6e^2$ (Leconte et al. 2010,
  equation 12, after Hut 1981), the rate it settles at once despun: its
  state stays `free`;
- a rocky or icy planet draws its captures from the seed as it slows
  past them: crossing $2n$, it is caught in 2:1 with the 2:1 chance;
  reaching $1.5n$ uncaught, in 3:2, else it is synchronous, with the
  chances below. Between the two crossings, uncaught, it turns freely.

| $e$ | synchronous | 3:2 | 2:1 |
| --- | --- | --- | --- |
| up to 0.06 | 1 | 0 | 0 |
| 0.10 | 0.63 | 0.37 | 0 |
| 0.15 | 0.28 | 0.61 | 0.11 |
| 0.2056 (Mercury) | 0 | 0.77 | 0.23 |
| 0.25 | 0 | 0.52 | 0.48 |
| 0.30 | 0 | 0.23 | 0.77 |
| from 0.34 | 0 | 0 | 1 |

**Calibration.** No source gives the capture chance as a law. The two
ramps behind the table, piecewise linear in $e$, were fitted by hand on
the curves of Makarov (2012, figure 8) and Ribas et al. (2016,
figure 4), read by pixel: P(3:2) is 0 to $e = 0.06$ (Ribas: capture
"rather unlikely for an eccentricity below 0.06"), 0.37 at 0.10
(Makarov's curve) and 1 from 0.20 (Makarov: capture "inevitable for
0.2 < e < 0.41"); P(2:1) is 0 to 0.10, 0.23 at 0.2056 (Makarov's
simulations of a Mercury-like planet) and 1 from 0.34 ("inevitable for
0.34 < e < 0.49"). Searched and not found: a closed-form capture
probability usable for any planet (Goldreich & Peale's, in Correia &
Laskar 2009, gives Mercury 7 % with a linear torque).

**Calibration, what was searched.** The capture chances: a closed-form
probability for any planet was searched and not found (above); the
ramps are hand fits on two figures for one rheology, a Mercury-like
planet (Makarov) and Proxima b (Ribas). The moment of inertia of an
enveloped planet: only Jupiter's (0.254, the NSSDCA fact sheet) was
read; no value for Saturn, Uranus, Neptune or a sub-Neptune was looked
up, so every enveloped planet takes Jupiter's (#1307 tracks a sourced
value).

**Mini-Neptunes.** They take the giants' birth spin, 0.07 to 0.40 of
their break-up rate, for want of a law of their own (the only measure,
Kepler-51d, is at most 42 % of break-up, Lammers & Winn 2024). Every
planet with an envelope spins below $\sqrt{8/27} \approx 0.544$ of
$\sqrt{GM/R^3}$, the break-up of a body whose mass sits at its centre:
the pole and the equator on one equipotential give an equator 1.5 times
the polar radius, so $\Omega^2 R^3 / GM = 1/1.5^3 = 8/27$.

**The substellar longitude** of a synchronous planet is 0°, a
convention, as the Moon's prime meridian is its mean sub-Earth point
(LRO Project 2008).

### Where it departs from the science

- **One $k_2/Q$ per kind of body.** Rocky, icy and enveloped planets each
  take one value; real ones vary by orders of magnitude (Barnes 2017), so
  the line between locked and free is a rough one.
- **No atmospheric tides.** The thermal tides that may keep
  habitable-zone planets of K stars, and Venus, turning (Leconte et al.
  2015) are not modelled.
- **A cold mantle's odds.** Both figures behind the capture chances
  assume a mantle's Maxwell time of 500 years; Makarov warns that a
  hotter interior changes them. The chance is drawn at today's
  eccentricity, not at the one the planet had when it despun; a giant's
  drawn moon reads the one it starts on, before its tides damp it (#1520).
- **No 5:2 and nothing above 2:1.** Makarov gives 5:2 a chance from
  $e \approx 0.12$; the app lets the planet pass it, and above
  $e = 0.49$, where higher resonances take over, it stays in 2:1.
- **The obliquity is kept.** Tides would also stand a despun planet's
  axis upright (Heller et al. 2011); the drawn tilt stays. A synchronous
  planet can so keep an obliquity above 90°, turning backwards against
  its orbit while it faces its star, which a real one would not.
- **The spin stops at $1.5n$.** Below it the app does not follow the
  spin further: a despun planet takes its end state at once.
- **One moment of inertia for every enveloped planet,** Jupiter's 0.254
  (Saturn's is 0.210).
- **An asked spin at every date.** An asked planet of the Solar System keeps
  its measured spin at another date or with another present; the real
  Earth's day was shorter in the past (#1534). A young `saturn-like`, still
  swollen, can so turn a little faster than the 0.544 of break-up that
  bounds a drawn giant.
- **An asked Venus's spin is given, not explained.** Atmospheric tides hold
  the real one, and the app has none (#1305): its own tides would leave a
  planet so slow locked. Its heat transport goes as the period squared, far
  outside the range its authors tested (about 1/3 to 3 bar, a 24 h day): the
  ground comes out even within 0.03 K from equator to pole, which confirms
  nothing about the law.
- **The star, and one impact moon.** Only a rocky planet's impact moon
  brakes its planet, before the star's tides and not together with them
  (#1297); a giant's moons do not, and a planet's orbit is not
  circularised by the tides.
- **A rotating climate for 3:2 and 2:1 worlds**, whose solar day lasts
  two orbits or one.

## Sources

1. Gladman, B., Quinn, D. D., Nicholson, P. & Rand, R. 1996, "Synchronous
   locking of tidally evolving satellites", *Icarus* 122, 166–192,
   [doi:10.1006/icar.1996.0117](https://doi.org/10.1006/icar.1996.0117).
   The despinning time and the rigidity of rock.
2. Thirouin, A., Noll, K. S., Ortiz, J. L. & Morales, N. 2014, "Rotational
   properties of the binary and non-binary populations in the
   Trans-Neptunian belt", *Astronomy & Astrophysics* 569, A3,
   [doi:10.1051/0004-6361/201423567](https://doi.org/10.1051/0004-6361/201423567),
   preprint [arXiv:1407.1214](https://arxiv.org/abs/1407.1214). Quotes
   Gladman et al.'s locking time (eq. 7) and Love number (eq. 6).
3. Barnes, R. 2017, "Tidal locking of habitable exoplanets", *Celestial
   Mechanics and Dynamical Astronomy* 129, 509–536,
   [doi:10.1007/s10569-017-9783-7](https://doi.org/10.1007/s10569-017-9783-7),
   preprint [arXiv:1708.02981](https://arxiv.org/abs/1708.02981).
4. Barnes, J. W. & O'Brien, D. P. 2002, "Stability of satellites around
   close-in extrasolar giant planets", *The Astrophysical Journal* 575,
   1087–1093, [doi:10.1086/341477](https://doi.org/10.1086/341477),
   preprint [arXiv:astro-ph/0205035](https://arxiv.org/abs/astro-ph/0205035).
5. Heller, R., Leconte, J. & Barnes, R. 2011, "Tidal obliquity evolution of
   potentially habitable planets", *Astronomy & Astrophysics* 528, A27,
   [doi:10.1051/0004-6361/201015809](https://doi.org/10.1051/0004-6361/201015809),
   preprint [arXiv:1101.2156](https://arxiv.org/abs/1101.2156).
6. Leconte, J., Wu, H., Menou, K. & Murray, N. 2015, "Asynchronous rotation
   of Earth-mass planets in the habitable zone of lower-mass stars",
   *Science* 347, 632–635,
   [doi:10.1126/science.1258686](https://doi.org/10.1126/science.1258686),
   preprint [arXiv:1502.01952](https://arxiv.org/abs/1502.01952).
7. Correia, A. C. M. & Laskar, J. 2004, "Mercury's capture into the 3/2
   spin-orbit resonance as a result of its chaotic dynamics", *Nature* 429,
   848–850, [doi:10.1038/nature02609](https://doi.org/10.1038/nature02609).
8. Correia, A. C. M. & Laskar, J. 2009, "Mercury's capture into the 3/2
   spin–orbit resonance including the effect of core–mantle friction",
   *Icarus* 201, 1–11,
   [doi:10.1016/j.icarus.2008.12.034](https://doi.org/10.1016/j.icarus.2008.12.034),
   preprint [arXiv:0901.1843](https://arxiv.org/abs/0901.1843).
9. Canup, R. M. 2005, "A giant impact origin of Pluto-Charon", *Science*
   307, 546–550,
   [doi:10.1126/science.1106818](https://doi.org/10.1126/science.1106818).
   The Moon and Charon formed closer in and were pushed out by tides.
10. Murray, C. D. & Dermott, S. F. 1999, *Solar System Dynamics*, Cambridge
    University Press, ch. 2 (the equation of the centre).
11. NASA Space Science Data Coordinated Archive, [Moon fact
    sheet](https://nssdc.gsfc.nasa.gov/planetary/factsheet/moonfact.html),
    [Mercury fact
    sheet](https://nssdc.gsfc.nasa.gov/planetary/factsheet/mercuryfact.html),
    [Pluto fact
    sheet](https://nssdc.gsfc.nasa.gov/planetary/factsheet/plutofact.html)
    and [Earth fact
    sheet](https://nssdc.gsfc.nasa.gov/planetary/factsheet/earthfact.html).
12. JPL Solar System Dynamics, [planetary satellite mean
    elements](https://ssd.jpl.nasa.gov/sats/elem/) (Io's eccentricity,
    Charon's period).
13. Ribas, I., Bolmont, E., Selsis, F., Reiners, A., Leconte, J., Raymond,
    S. N. et al. 2016, "The habitability of Proxima Centauri b. I.
    Irradiation, rotation and volatile inventory from formation to the
    present", *Astronomy & Astrophysics* 596, A111,
    [doi:10.1051/0004-6361/201629576](https://doi.org/10.1051/0004-6361/201629576),
    preprint [arXiv:1608.06813](https://arxiv.org/abs/1608.06813). Section
    4.6: the eccentricity above which the 3:2 resonance is likely (read
    in the preprint).
14. Makarov, V. V. 2012, "Conditions of passage and entrapment of
    terrestrial planets in spin-orbit resonances", *The Astrophysical
    Journal* 752, 73,
    [doi:10.1088/0004-637X/752/1/73](https://doi.org/10.1088/0004-637X/752/1/73).
    Capture into 3:2 and 2:1 for a Mercury-like planet (quoted from the
    abstract).
15. Goldreich, P. & Soter, S. 1966, "Q in the solar system", *Icarus* 5,
    375–389,
    [doi:10.1016/0019-1035(66)90051-0](https://doi.org/10.1016/0019-1035(66)90051-0).
    The circularisation time. Not read (paywalled, no open copy found):
    the formula is taken from equation 4 of source 16, which cites it.
16. Jackson, B., Greenberg, R. & Barnes, R. 2008, "Tidal evolution of
    close-in extrasolar planets", *The Astrophysical Journal* 678,
    1396–1406,
    [doi:10.1086/529187](https://doi.org/10.1086/529187). The
    circularisation time (equation 4, with the Love number folded into
    $Q$) and the best-fit planetary $Q'$ of about $10^{6.5}$ (abstract),
    read in the preprint
    [arXiv:0801.0716](https://arxiv.org/abs/0801.0716).
17. Kipping, D. M. 2013, "Parametrizing the exoplanet eccentricity
    distribution with the beta distribution", *Monthly Notices of the Royal
    Astronomical Society: Letters* 434, L51–L55,
    [doi:10.1093/mnrasl/slt075](https://doi.org/10.1093/mnrasl/slt075).
    The eccentricity distribution the app draws from.
18. Durante, D. et al. 2020, "Jupiter's gravity field halfway through the
    Juno mission", *Geophysical Research Letters* 47, e2019GL086572,
    [doi:10.1029/2019GL086572](https://doi.org/10.1029/2019GL086572).
    Jupiter's $k_2 = 0.565 \pm 0.006$ at perijove 17. Not read (the
    publisher refuses automated access): the value is quoted from Idini &
    Stevenson 2021, [arXiv:2102.09072](https://arxiv.org/abs/2102.09072),
    which gives it as Juno's Love number and attributes it to this paper.
19. Lainey, V., Arlot, J.-E., Karatekin, Ö. & Van Hoolst, T. 2009, "Strong
    tidal dissipation in Io and Jupiter from astrometric observations",
    *Nature* 459, 957–959,
    [doi:10.1038/nature08108](https://doi.org/10.1038/nature08108).
    Jupiter's $k_2/Q = (1.102 \pm 0.203) \times 10^{-5}$, read in the
    abstract.

20. Leconte, J., Chabrier, G., Baraffe, I. & Levrard, B. 2010, "Is
    tidal heating sufficient to explain bloated exoplanets? Consistent
    calculations accounting for finite initial eccentricity", *Astronomy
    & Astrophysics* 516, A64,
    [doi:10.1051/0004-6361/201014337](https://doi.org/10.1051/0004-6361/201014337),
    preprint [arXiv:1004.0463](https://arxiv.org/abs/1004.0463). The
    pseudo-synchronous rate (equations 3, 11 and 12) and fluid bodies.
21. Hut, P. 1981, "Tidal evolution in close binary systems", *Astronomy
    & Astrophysics* 99, 126–140. The pseudo-synchronous rate, read
    through source 20 (equation 42 there).
22. Lammers, C. & Winn, J. N. 2024, preprint
    [arXiv:2409.06697](https://arxiv.org/abs/2409.06697). Spins of
    giants and of Kepler-51d as fractions of break-up.
23. Agol, E. et al. 2021, "Refining the transit-timing and photometric
    analysis of TRAPPIST-1", *The Planetary Science Journal* 2, 1,
    [doi:10.3847/psj/abd022](https://doi.org/10.3847/psj/abd022). The
    planets' masses, radii and orbits the tests check.
24. Guillot, T., Burrows, A., Hubbard, W. B., Lunine, J. I. & Saumon, D.
    1996, "Giant planets at small orbital distances", *The Astrophysical
    Journal* 459, L35,
    preprint [arXiv:astro-ph/9511109](https://arxiv.org/abs/astro-ph/9511109).
    The despinning time of a hot Jupiter (equation 1).
25. LRO Project and LGCWG 2008, "A Standardized Lunar Coordinate System
    for the Lunar Reconnaissance Orbiter", NASA white paper, section 6.1:
    the Moon's prime meridian at its mean sub-Earth point.
26. NASA Space Science Data Coordinated Archive, [Jupiter fact
    sheet](https://nssdc.gsfc.nasa.gov/planetary/factsheet/jupiterfact.html):
    Jupiter's moment of inertia, 0.254.
27. NASA Space Science Data Coordinated Archive, [Earth fact
    sheet](https://nssdc.gsfc.nasa.gov/planetary/factsheet/earthfact.html)
    and [Mars fact
    sheet](https://nssdc.gsfc.nasa.gov/planetary/factsheet/marsfact.html):
    sidereal rotation periods, 23.9345 h and 24.6229 h. The sheets of
    [Mercury](https://nssdc.gsfc.nasa.gov/planetary/factsheet/mercuryfact.html),
    [Venus](https://nssdc.gsfc.nasa.gov/planetary/factsheet/venusfact.html),
    [Jupiter](https://nssdc.gsfc.nasa.gov/planetary/factsheet/jupiterfact.html),
    [Saturn](https://nssdc.gsfc.nasa.gov/planetary/factsheet/saturnfact.html),
    [Uranus](https://nssdc.gsfc.nasa.gov/planetary/factsheet/uranusfact.html)
    and
    [Neptune](https://nssdc.gsfc.nasa.gov/planetary/factsheet/neptunefact.html):
    rotation periods and obliquities to the orbit.
28. Mankovich, C., Marley, M. S., Fortney, J. J. & Movshovitz, N. 2019,
    "Cassini ring seismology as a probe of Saturn's interior I: Rigid
    rotation", *The Astrophysical Journal* 871, 1,
    [doi:10.3847/1538-4357/aaf798](https://doi.org/10.3847/1538-4357/aaf798),
    preprint [arXiv:1805.10286](https://arxiv.org/abs/1805.10286).
    Saturn's rotation, 10 h 33 min 38 s (+1 min 52 s, −1 min 19 s).
29. Lamy, L. et al. 2025, "A new rotation period and longitude system for
    Uranus", *Nature Astronomy*,
    [doi:10.1038/s41550-025-02492-z](https://doi.org/10.1038/s41550-025-02492-z).
    Uranus's rotation, 17.247864 ± 0.000010 h, read in the abstract.

## See also

- [10-stars (Wiki)](https://github.com/cyboooooorg/map-generator/wiki/10-stars), step 5: the study
  behind locked planets and their climate.
- [11-moons (Wiki)](https://github.com/cyboooooorg/map-generator/wiki/11-moons): locked moons and
  binaries.
- [docs/backlog.md](https://github.com/cyboooooorg/map-generator/blob/main/docs/backlog.md), item 19: what the tides and moons
  fixes left open (higher resonances, a gradual capture, the slow-rotator
  climate of 3:2 worlds).
- [The rotation dial spec](https://github.com/cyboooooorg/map-generator/blob/main/docs/superpowers/specs/2026-11-06-rotation-dial-design.md):
  the steady spin of locked bodies and how the dial shows the libration.
- [docs/system-spec.md](https://github.com/cyboooooorg/map-generator/blob/main/docs/system-spec.md): how a body's spin is stored.
- [How many moons can a planet keep, and how large?](how-many-moons.md)
- [What does an eccentric orbit change?](eccentric-orbits.md)
