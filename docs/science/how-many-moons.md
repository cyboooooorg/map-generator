# How many moons can a planet keep, and how large?

Seen from: the world card's **Moons** row and the body card in the **Info**
panel (which list a planet's moons), the **Moons** field of the generation
form, and the star view, where **Hill spheres** draws how far each planet's
gravity holds moons against the star's.

## Short answer

A moon can only last in a shell round its planet. Too close, inside the Roche
limit, the planet's tides tear a loose body apart. Too far, beyond about a
third to a half of the Hill radius, the star's pull wins and the orbit does not
last; moons going round backwards can stay a little farther out. Tides then
move moons inwards or outwards, and a planet its star has despun loses all but
its lightest. Rocky planets get their big moons from giant impacts, which can
leave a moon of a hundredth (the Moon) to a tenth (Charon) of the planet's
mass; about one rocky planet in twelve may have one. Giant planets grow whole
families of moons in a disk, which together weigh about a ten-thousandth of the
planet.

## The science

![Distances from Earth, Mars and Jupiter in units of their Hill radius, log scale: the Roche limit, the synchronous orbit, the moons, and the outer limits of stable prograde and retrograde orbits](images/how-many-moons-zones.svg)

### The outer edge: the Hill sphere

A planet of mass $m$ on an orbit of semi-major axis $a$ round a star of mass
$M$ controls a region of radius (Barnes & O'Brien 2002, eq. 5):

$$
r_H = a\left(\frac{m}{3M}\right)^{1/3}
$$

Not all of it is safe. The outermost stable orbit "has been generally
thought to lie between 1/3 and 1/2 the radius of the Hill sphere" (Barnes &
O'Brien 2002, after Burns 1986). Barnes & O'Brien take 0.36 $r_H$ for
prograde moons and 0.50 $r_H$ for retrograde ones, which go round against
the planet's motion. Longer integrations find that "many prograde and
retrograde satellites can survive out to radii ∼ 0.5rH and ∼ 0.7rH,
respectively" (Shen & Tremaine 2008). Tilt matters too: orbits inclined
between 55° and 130° to the planet's orbit are generally unstable (Carruba
et al. 2002, as summarised by Shen & Tremaine 2008).

**In words.** The Hill radius grows with the planet's distance from its
star and, slowly, with its mass. Only the inner third to half of it holds
moons for long, a little more for retrograde ones.

**Orders of magnitude.** The Earth's Hill radius is 1.5 million km
(from NASA's masses and orbit); the Moon, at 384,400 km, sits at 0.26 of
it. Jupiter's is 53 million km, 760 Jupiter radii. Its four large moons all
orbit within 0.04 of it. Its small outer moons reach 0.22 $r_H$ on prograde
orbits (Himalia) and 0.45 on retrograde ones (Sinope, JPL elements), as
Shen & Tremaine (2008) note: retrograde irregular moons "extend to larger
semi-major axes than prograde ones".

### The inner edge: the Roche limit

A body held together by its own gravity, of density $\rho_m$, is torn apart
inside the Roche limit of a planet of radius $R$ and density $\rho_p$
(Murray & Dermott 1999):

$$
d_\text{fluid} \approx 2.44\,R\left(\frac{\rho_p}{\rho_m}\right)^{1/3}
\qquad
d_\text{rigid} \approx 1.26\,R\left(\frac{\rho_p}{\rho_m}\right)^{1/3}
$$

**In words.** A loose body (the fluid limit) must stay about two and a half
planet radii out; a solid one, held by its strength too, can go closer.
[Why are ring moons so small?](ring-moons.md) tells the rest.

**Orders of magnitude.** For the Moon (3.34 g/cm³) round the Earth
(5.51 g/cm³), the fluid limit is 2.9 Earth radii, 18,400 km (NASA
densities). The Moon orbits twenty times farther out.

### Tides move moons: the synchronous orbit

A planet that turns in a time $T$ has a synchronous orbit, where a moon
would go round in exactly one planetary day (Kepler's third law):

$$
a_\text{sync} = \left(\frac{G\,m\,T^2}{4\pi^2}\right)^{1/3}
$$

Above it, the planet turns faster than the moon goes round, and its spin
carries the tidal bulge ahead of the moon, which pulls the moon forwards
and outwards. Below it, the bulge lags behind and the moon is pulled down
(Barnes & O'Brien 2002).

**In words.** The planet's spin sets a dividing line. Moons outside it
slowly recede; moons inside it spiral in until they hit the planet or break
up at the Roche limit.

**Orders of magnitude.** The Earth's synchronous orbit is at 42,200 km; the
Moon, far above it, recedes by 3.8 cm a year (NASA). Mars's is at
20,400 km. Phobos, at 9,375 km, is below it and Deimos, at 23,457 km, above
it (JPL elements). Phobos's orbit is decaying: it will break into a ring or
strike Mars (Black & Mittal 2015).

A planet close to its star is slowed by the star's tides. As its spin
slows, its synchronous orbit moves outwards past its moons, which then
spiral in: "Stellar tides brake a planet's rotation and, together with
tidal migration, act to remove satellites; this process limits the
lifetimes of larger moons in extrasolar planetary systems" (Barnes &
O'Brien 2002). Heavier moons go first: "more massive satellites are removed
more quickly than less massive ones". A planet locked to its star turns
once a year; by Kepler's third law its synchronous orbit then lies at
$a\,(m/M)^{1/3}$, which is $3^{1/3} \approx 1.44$ Hill radii, outside its
Hill sphere: every moon it could hold is below it.

Time is what saves the lightest. A moon starting at the edge of the stable
zone, a share $f$ of the Hill radius, spirals in at a rate that grows
steeply with its mass. Setting its lifetime to the age $T$ of the system,
Barnes & O'Brien (2002, eq. 8) get the heaviest moon that is still there:

$$
M_m \le \frac{2}{13}
\left(\frac{(f\,a_p)^3}{3\,M_\star}\right)^{13/6}
\frac{M_p^{8/3}\,Q_p}{3\,k_{2p}\,T\,R_p^5\sqrt{G}}
$$

$a_p$ is the planet's orbital distance, $M_\star$ the star's mass, $M_p$,
$R_p$, $Q_p$ and $k_{2p}$ the planet's mass, radius, tidal quality factor
and Love number. Barnes & O'Brien wrote it for close-in giants; the app
applies it to rocky planets too, with their own $Q_p$ and $k_{2p}$.

**In words.** The farther the planet from its star, the larger the Hill
sphere and the longer the fall: the limit climbs as the 6.5th power of the
distance, and the heavier the planet, the heavier the moons that last.
Close in, only moonlets remain.

**Orders of magnitude.** With the app's $Q_p = 100$ and $k_{2p}$ of rock, this
article's evaluation gives about $2 \times 10^{18}$ kg for an Earth at 0.07 AU
from a red dwarf of type M5V: a moonlet of about 60 km at Phobos's density,
nowhere near the Moon's $7 \times 10^{22}$ kg (NASA). With a giant's own tides
(Juno's $k_2$, $Q \approx 5 \times 10^4$), a Jupiter locked to the Sun at 0.12
AU keeps moons up to about $10^{22}$ kg: lighter than every Galilean moon.

### How large: giant impacts, debris and capture

Rocky planets get moons in three ways.

```mermaid
flowchart LR
  P["A rocky planet"]
  P --> I["Giant impact"]
  P --> D["Smaller impact"]
  P --> C["Capture of a<br/>passing body"]
  I --> I2["One large moon,<br/>a hundredth to a<br/>tenth of its mass"]
  D --> D2["A debris disk: small<br/>moons, close in"]
  C --> C2["Small moons far out,<br/>eccentric, inclined,<br/>often retrograde"]
```

**Giant impacts.** A large oblique collision throws debris into orbit, or
sends the impactor's remains off as a moon in one piece. Models of the
Moon-forming impact leave a disk of about 1 to 3 % of the planet's mass
(Canup 2005). For Pluto, low-velocity oblique impacts by a body of 30 to
50 % of the system's mass give a moon of 10 to 15 % of the planet's mass;
"such an impact probably produced an intact Charon" (Canup 2005). These two
systems stand apart: every other moon in the Solar System is below about
2 × 10⁻⁴ of its planet's mass (Canup 2005).

The barycentre of a planet and a moon of mass ratio $q$ (moon over planet)
at a distance $a$ lies at

$$
d_\text{bary} = a\,\frac{q}{1+q}
$$

from the planet's centre.

**In words.** A heavy enough moon, far enough out, moves the balance point
outside the planet: the two then orbit a point in empty space, a binary.

**Orders of magnitude.** The Moon is 0.0123 of the Earth's mass (NASA): the
barycentre is 4,670 km from the Earth's centre, inside the Earth. Charon is
0.122 of Pluto's mass (JPL's GM for Charon, NASA's mass for Pluto), 19,600
km out: the barycentre is 2,130 km from Pluto's centre, outside its radius
of 1,188 km.

**Debris disks.** "Phobos and Deimos are likely remnants of a low-mass disk
generated by the impact of a Vesta to Ceres-sized body with Mars" (Canup &
Salmon 2018). Rosenblatt et al. (2016) accrete them in the outer part of
such a disc, with larger moons forming in its denser inner part.

**Capture.** A passing body must lose energy to stay. The giants' small
outer moons, on distant, inclined and eccentric orbits, "are thought to be
captured objects" (Canup & Ward 2006). Triton orbits Neptune backwards,
inclined 157° to its equator (JPL). It may have been one of a pair of
bodies passing Neptune, whose gravity broke the pair up, ejecting one
member and keeping the other (Agnor & Hamilton 2006).

### How often: large moons are not rare

Of the four rocky planets, only the Earth has a large moon; Mars has two
small ones, Mercury and Venus none (NASA fact sheets). The sample is too
small for odds. Elser et al. (2011) followed the collisions in simulations
of Earth-like planets forming in the habitable zone and find "more than 1
in 12 terrestrial planets hosting a massive moon, with a low-end estimate
of 1 in 45 and a high-end estimate of 1 in 4".

Small worlds have companions often. Among the four brightest Kuiper belt
objects, three have satellites. Brown et al. (2006) find this "is
inconsistent with the fraction of satellites in the Kuiper belt at large at
the 99.1% confidence level", which suggests the largest bodies got theirs
in a different way.

### Giant planets: a fixed share of mass

Giants grow their regular moons in a disk of gas and solids round them. The
moons of Jupiter, Saturn and Uranus "each contain a similar fraction of
their respective planet's mass (∼10⁻⁴)", from 1.1 × 10⁻⁴ to 2.5 × 10⁻⁴.
Canup & Ward (2006) explain it as a balance: the disk feeds the moons while
its gas drags them into the planet, so

$$
\frac{M_T}{M_P} \sim 10^{-4}
$$

where $M_T$ is the total mass of the regular moons and $M_P$ the planet's.
The same process "could limit the largest moons of extrasolar Jupiter-mass
planets to Moon-to-Mars size".

**In words.** However much material passes through the disk, the moons
that survive weigh about a ten-thousandth of their planet. A larger planet
has larger moons, never an Earth round a Jupiter.

**Orders of magnitude.** Io, Europa, Ganymede and Callisto together weigh
2.1 × 10⁻⁴ of Jupiter; Titan alone 2.4 × 10⁻⁴ of Saturn; Uranus's five
large moons 1.0 × 10⁻⁴ of Uranus (JPL GMs, NASA masses). Io, Europa and
Ganymede turn in 1.77, 3.53 and 7.16 days (JPL): each period twice the
last, a 1:2:4 chain, which by Kepler's third law puts each orbit
$2^{2/3} \approx 1.59$ times the last.

### What we do not know

- **No exomoon is confirmed.** Teachey & Kipping (2018) report evidence for
  a Neptune-sized moon round Kepler-1625b and write that exomoons are
  bodies "of which there are currently no confirmed examples". Every
  frequency above comes from the Solar System and from simulations.
- **The odds of a giant impact.** Elser et al. (2011) give a range of a
  factor of eleven, and they modelled planets like the Earth round a star
  of one solar mass, with Jupiter and Saturn. The paper says these systems
  "do not represent general systems with terrestrial planets", and neither
  its abstract nor its conclusion gives a dependence of the odds on the
  star, the planet's mass or its distance.
- **Where small moons come from.** Phobos and Deimos, impact debris or
  captured asteroids, is still argued; the disk models above are the
  current favourite.

## In the app

The rewrite draws the regular moons of giant planets (#1296, step 2a of
track T2, #604) and the giant-impact moon of rocky planets (#1297, #953):
a rocky planet draws one impact moon at most, which brakes its spin. A
rocky planet without an envelope also draws debris moons like Phobos and
Deimos and captured moons (#1297). An ice giant may also capture a large
moon like Triton (#1316).

### What you see

*Legacy only: the viewer (`web/`) is paused during the engine phase, and
this list describes the legacy app (`legacy-final`). The rewrite
publishes each moon as a timeline of its own, `MGS 12345 c I` for the
first moon of planet `c`, which `map-generator system` prints after the
planets and `map-generator world --body "c I"` maps as it maps a
planet.*

- The world card's **Moons** row counts the moons and names them; the body
  card in the **Info** panel links to each. Each moon is a body of its own,
  opened in the planet view.
- In the star view the moons circle their planet on orbits not to scale,
  retrograde ones backwards. The **Hill spheres** switch draws each
  planet's Hill sphere at periapsis.

### How it computes them

The giants are the gas giants and hot Jupiters, and the ice giants and hot
Neptunes. Their moons are drawn in
[moons.rs](https://github.com/cyboooooorg/map-generator/blob/main/crates/system/src/moons.rs),
once the planet is modelled: the draw reads its mass, radius, obliquity
and equilibrium temperature. The disc's draws use the planet's
`moons/disc` stream, the orbits its `moons/orbits` stream.

1. **The disc's mass.** A gas giant's regular moons weigh 1.0 to
   2.5 × $10^{-4}$ of it: Canup & Ward's ~$10^{-4}$, Jupiter's
   2.07 × $10^{-4}$ and Saturn's 2.47 × $10^{-4}$ (JPL). An ice giant's
   weigh 0.9 to 1.2 × $10^{-4}$, about Uranus's 1.04 × $10^{-4}$ (JPL; Ida
   et al. 2020 give ≃1.0 × $10^{-4}$ for its impact disc). Both are drawn
   uniformly: the shape and the ice giants' width are calibrations.
2. **The disc's type.** A gas giant's disc has an inner cavity (Jupiter's
   type) or none (Saturn's). Sasaki et al. (2010) derive the two outcomes
   from the disc but give no usable mass threshold, so the type is drawn
   with $P(\text{no cavity}) = 1/(1 + (M/174\,M_\oplus)^2)$, a
   calibration: 174 Earth masses is the geometric mean of Saturn's and
   Jupiter's, which gives Saturn no cavity 77 % of the time and Jupiter
   23 %. An ice giant's disc was raised by a giant impact (Ida et al.
   2020): it has no type to draw.
3. **The moons and their masses.**
   - A cavity disc leaves 4 or 5 moons with equal odds (Sasaki et al.
     2010, § 4.2: "4 or 5 large bodies … in about 80% of the runs"; the
     equal odds are a calibration).
   - Any other disc leaves 2 to 5, uniformly (a calibration; Uranus has
     5).
   - Without a cavity, one dominant moon holds most of the mass in 70 %
     of the discs (Sasaki et al. 2010, § 4.1). Its share is drawn in
     Sasaki's three bins: 0.95 to 0.97 with odds 31/67, 0.90 to 0.95 with
     21/67, 0.80 to 0.90 with 15/67; uniform inside a bin, with 0.97
     (above Titan's 0.957) and 0.80 as calibrations. It sits in the
     chain's outer half, as Titan, the sixth of Saturn's seven regular
     moons.
   - The other moons share the rest by weights drawn uniformly from 0.3
     to 1.7 and normalised (a calibration: the Galilean masses over their
     mean run from 0.49 to 1.51, JPL).
4. **Resonances.** A cavity disc traps its inner three moons in 2:1
   resonances every time, and its fourth in half the discs (Sasaki et al.
   2010, § 4.2). A disc without a cavity and without a dominant moon traps
   each neighbouring pair with odds 8.5 % (Cilibrasi et al. 2021). A
   dominant disc and an ice giant's disc trap none (Ida et al. 2020).
5. **The orbits.**
   - The first moon orbits 4 to 8 giant radii out, uniformly (a
     calibration, inside Fujii et al. 2017's 3.4 to 8.5).
   - A moon in resonance with the one inside it orbits with exactly twice
     its period.
   - Any other moon sits $\Delta$ mutual Hill radii beyond its inner
     neighbour, periapsis against apoapsis, with $\Delta$ uniform from 10
     to 28: the Solar System's neighbours not in resonance sit 9.9 to
     28.2 apart (JPL).
   - The chain stops at its count, or before a moon whose apoapsis
     reaches 0.36 of the giant's Hill radius at its periapsis (Barnes
     & O'Brien 2002, the prograde share). The disc's mass then goes to the moons that fit:
     their shares and the dominant moon's place are drawn again on them.
   - The star's tides then remove every moon heavier than Barnes &
     O'Brien's bound (eq. 8 above) over the system's age, with
     $f = 0.36$ (their eq. 6, prograde) and the giant's $k_2/Q$ of
     $1.102 \times 10^{-5}$ (Lainey et al. 2009 and 2016, the app's tides
     of an enveloped planet), not the locked value of the resonance heat
     ([planet interiors](planet-interiors.md#the-heat-inside) says
     why). The others stay where they were placed, and
     the mass of a removed moon is lost, not shared again among them: a
     declared choice. After 4.6 Gyr a Jupiter at 0.05 AU from the Sun
     keeps moons below about $8 \times 10^{-6}$ Earth masses, far below
     any its disc makes, so a hot Jupiter loses all of them; a Jupiter at
     5.2 AU keeps moons up to about $10^8$ Earth masses, and loses none.
   - Eccentricities: log-uniform from 0.001 to 0.01 among other moons
     (Ganymede 0.0013, Io 0.0041, Europa 0.009, JPL), uniform up to 0.03
     for a dominant moon (Titan 0.0288). They are the orbits the moons
     start on: the tides then move them over the system's age, to 0 or
     to the one a resonance forces
     ([planet interiors](planet-interiors.md#the-heat-inside)). The perihelion longitude is
     uniform over a full turn.
   - A regular moon orbits in its planet's equator: its inclination to the
     planet's orbit is the planet's obliquity.
   - The rigid Roche limit $R_p\,(2\rho_p/\rho_m)^{1/3}$ stays inside the
     usual lowest first orbit, 4 giant radii, as long as the giant is less
     than 32 times as dense as the moon, which every giant and moon the
     engine makes is. After a capture the first orbit starts at 2 giant
     radii (see below), so every giant moon is checked against the limit
     with the mean density its own chain computed: a moon whose periapsis
     lies inside it is removed, its mass lost, and the next one takes its
     number.
6. **Each moon is a body.** A moon runs the chain of the planets on its
   own orbit round its planet, with its own seed (the system's seed and
   its designation):
   - It is rocky inside the disc's ice line and icy beyond it. The line is
     $11\,(T_\mathrm{eq}/110\,\mathrm{K})^4$ giant radii of the giant's
     equilibrium temperature, a calibration that puts Jupiter's between
     Europa and Ganymede, and Saturn's at 3.50 Saturn radii, between Mimas
     (3.19) and Enceladus (3.95). A drawn moon never migrated in from
     beyond the line, unlike 10 % of the planets; an asked moon's ice is
     its archetype's, on either side of it (below).
   - A moon captures no hydrogen and helium envelope, whatever its mass: a
     declared rule. It grew in its giant's disc, not in the nebula, and the
     envelope law of the planets (Lammer et al. 2014) is for planets.
   - Its planet's tides heat it and brake its spin, the planet's Roche
     lobe bounds its escape. Its light, its year, its seasons and the
     impactors that crater it are those of its planet's orbit round the
     star.
   - The planet's tides lock it within the system's age (Barnes 2017's
     integration, as the star locks a planet), in practice every moon but
     the far ones of young systems. A synchronous moon's obliquity to its
     orbit is 0, an approximation of a Cassini state: Titan's is 0.3°
     (Stiles et al. 2008). Its equator then lies in its orbit, so its
     seasons read its planet's obliquity, and its climate is not locked to
     the star: it turns once per orbit round its planet under the Sun, as
     Titan does.

The placement of a chain, trimmed (from `crates/system/src/moons.rs`):

```rust
let a = match placed.last() {
    None => lo + (hi - lo) * draws.first, // 4 to 8 giant radii
    // A resonant pair: exactly twice the inner period.
    Some(inner) if resonant => {
        orbit::semi_major_axis(Day(RESONANT_RATIO * inner.period.0), host).0 / self.radius.0
    }
    // Δ mutual Hill radii out, Δ uniform in [10, 28].
    Some(inner) => {
        let delta = spacing(draws.spacing[k - 1]);
        match outer_axis(inner, mass, e, delta, self.mass) {
            Some(a) => a.0 / self.radius.0,
            None => break,
        }
    }
};
let a = AstronomicalUnit(a * self.radius.0);
// The chain ends before an apoapsis at 0.36 of the Hill radius.
if a.0 * (1.0 + e) >= self.reach.0 {
    break;
}
```

### How it computes a rocky planet's impact moon

A rocky planet (one with a surface and no envelope kept) draws its impact
moon inside the spin chain, before the climate, in
[impact.rs](https://github.com/cyboooooorg/map-generator/blob/main/crates/system/src/impact.rs),
because the moon decides the planet's day. The draws use the planet's
`moons/impact` stream.

1. **Whether there is a moon.** The odds are 1/2, the share of rocky
   planets with an impact satellite in Elser et al. (2011), times a factor
   that falls linearly from 1 at 1.3 $R_\oplus$ to 0 at 1.6 $R_\oplus$:
   Nakajima et al. (2022) find that the impacts onto bigger planets
   vaporise the disc. The ramp's shape is a calibration.
2. **The moon's mass.** Elser et al. (2011) find 15 massive moons (above
   half a lunar mass, $q = 0.0062$ of the planet) in 88 satellites. A
   moon is massive with that share. A light moon's $q$ is log-uniform
   from 0.001 (a calibration) to 0.0062. A massive moon's is log-uniform
   from 0.0062 to 0.06 in one law. Below 0.4 $R_\oplus$ the ceiling rises
   linearly to 0.15 at 0.25 $R_\oplus$, the legacy ramp, anchored on
   Charon (Canup 2005); the ramp is a calibration.
3. **Where it forms.** It starts on a circular orbit in the planet's
   equator ($e = 0$, so inclined to the planet's orbit by the planet's
   obliquity) at 1.3 times the fluid Roche limit
   (Kokubo et al. 2000, who find a single moon accreting there), with the
   fluid limit
   $a_R = 2.456\,(\rho_p/\rho_m)^{1/3} R_p$ (Chandrasekhar 1969). The
   moon's density is 3.3 g/cm³, a calibration anchored on the Moon
   (3.344 g/cm³, JPL). A rigid limit, 1.26 in the same form, is for
   irregular bodies and is kept for the debris moons.
4. **How far it migrates.** The planet's tides lift the moon over the age
   by the constant-Q law (Goldreich 1966; Murray & Dermott 1999, § 4.9),
   the model the app already uses for the spin (Barnes 2017):

   $$a^{13/2} - a_0^{13/2} = \frac{39}{2}\,\frac{k_2}{Q}\,\frac{m}{M}\,\sqrt{G M}\,R^5\,t$$

   with the rocky planet's $k_2/Q = 6 \times 10^{-3}$ (Henning et al. 2009, as in
   [the planet interiors page](planet-interiors.md)). Check: an Earth whose Moon starts at 3.77 $R_\oplus$ reaches
   56.8 $R_\oplus$ in 4.5 Gyr; the Moon is at 60.3. The moon is lost past
   0.36 of the Hill radius (Barnes & O'Brien 2002), at once when it is born
   past it (a planet very close to a small star), and falls if the planet
   spins more slowly than the moon orbits.
5. **The planet's spin.** Right after the impact the planet spins at
   $\omega_0$, drawn uniform from 0.279 to 0.316 of its critical spin
   $\omega_\mathrm{cr} = \sqrt{GM/R^3}$. The range is derived from the
   Earth-Moon system: all the scenarios in the literature end near 1.0 to
   1.1 times its angular momentum $L_\mathrm{EM}$ (Canup 2008 starts at
   about 1.1 $L_\mathrm{EM}$; Ćuk et al. 2016 at 1.8 before a loss; Meier
   et al. 2024 at an excess of 1 to 2 $L_\mathrm{EM}$ cut by a factor of 2
   to 3; a start above about 2 $L_\mathrm{EM}$ does not end at today's
   value, Rufu & Canup 2020), which with the Moon at 1.3 $a_R$ leaves the
   Earth 0.279 to 0.316 $\omega_\mathrm{cr}$. Taking the same share of
   the critical spin for every planet is a calibration (the user,
   2026-12-13). The system's angular momentum is then
   $L = C\,\omega_0 + m\sqrt{G M a_0}$, and once the moon has migrated,
   what its orbit does not hold is the planet's spin. For an Earth at
   1 au after 4.5 Gyr:

   | Moon ($q = m/M$) | Day at $0.279\,\omega_\mathrm{cr}$ | Day at $0.316\,\omega_\mathrm{cr}$ |
   |---|---|---|
   | 0.001 | 5.3 h | 4.6 h |
   | 0.0123 (the Moon) | 19.8 h | 13.0 h |
   | 0.06 | 52 h, corotating at 11 $R_\oplus$ | 64 h, corotating at 13 $R_\oplus$ |
   | 0.15 | 19.5 h, corotating at 6 $R_\oplus$ | 22 h, corotating at 6 $R_\oplus$ |

   A moon falls back if the planet spins more slowly than the moon's birth
   orbit; with this draw that no longer happens at the usual densities.
6. **A moon that holds the planet.** When the planet's spin falls to the
   moon's mean motion, migration stops and the planet turns once per orbit
   of the moon: its state is `SpinState::Corotating { moon }`, with the
   moon's period as its day (Pluto-Charon's end state), heavy moons such
   as $q = 0.06$ and 0.15 in the table above.
7. **The star's tides.** The star's tides then brake the spin the moon
   left, as they brake a planet without a moon. A planet they leave
   `Free` keeps that braked spin, or its corotation. A planet they despin
   or capture in a resonance takes their spin; it keeps its moon at the
   formation orbit only if the moon stays under the heaviest the star's
   tides leave (Barnes & O'Brien 2002, eq. 8, read with the rocky
   $k_2/Q$).

An asked `earth-like` or `mars-like` has its body's measured day now
([the asked day](tidal-locking.md#how-it-computes-them)), so its impact
moon is judged by that day, not by a drawn $\omega_0$: the moon's orbit
after its migration and the day give $L$, and $L$ gives the spin the
planet was born with. The moon is kept only if that spin is below
$\omega_\mathrm{cr}$ and faster than the moon's birth orbit, and if the
moon still migrates inside the reach of step 4. A planet its star locks
does not have the asked day, and follows steps 5 to 7. Round the Sun, at
their own distances, that leaves $q$ from about 0.005 to 0.048 for the
Earth and 0.0065 to 0.052 for Mars: a lighter moon brakes too little to
leave a 24-hour day, a heavier one asks for a birth spin past break-up.
With the Moon's $q$ the Earth is born with a day of 5.3 h. The other
drawn moons are left out, so about an eighth of asked Earths and a
twelfth of asked Mars have an impact moon, instead of half; the others
may draw debris moons. An asked `venus-like` turns too slowly for any impact
moon to have migrated out: it has none (#1535). It can still draw the tiny
debris moons, which the app does not migrate: inside the synchronous orbit of
so slow a planet, its tides would have brought most of them down.

### How it computes a rocky planet's debris and captured moons

A rocky planet that keeps no envelope (a mini-Neptune draws neither kind)
draws these moons after its impact moon, in
[moons.rs](https://github.com/cyboooooorg/map-generator/blob/main/crates/system/src/moons.rs),
from two streams of its own, `moons/debris` and `moons/capture`. Every
candidate's uniforms are drawn whatever the odds and the count, so a
change to one moon never shifts the draws of another.

1. **Debris moons.** A planet without an impact moon has debris moons
   like Phobos and Deimos with odds 1/5 (the legacy app's); a second one
   follows with odds 1/2, so one or two in all. The first orbits at 2.2
   to 4 planet radii, log-uniform, the second at 5 to 9 (the legacy
   app's; Phobos sits at 2.76 and Deimos at 6.92 Mars radii, JPL). A
   moon's mass is log-uniform from $10^{-9}$ to $10^{-7}$ of the planet's:
   Canup & Salmon (2018) find debris moons under $10^{-7}$, and the floor
   is anchored on Phobos's $1.7 \times 10^{-8}$ (JPL). Its eccentricity
   is uniform from 0 to 0.02 and its tilt to the planet's equator uniform
   from 0 to 2° (the legacy app's). Its inclination to the planet's orbit
   is the planet's obliquity plus that tilt, capped at 180°, a shortcut
   that adds the two as if their nodes lined up (at most 2° off). A
   planet with an impact moon draws none: the impact's debris went into
   that moon.
2. **Captured moons.** A rocky planet captures moons with odds 15 % (the
   legacy app's), one to three of them. A moon's radius is log-uniform
   from 1 to 30 km and its semi-major axis log-uniform from 0.05 to 0.3
   of the planet's Hill radius (the legacy app's). Its eccentricity is
   uniform from 0.1 to 0.45. Half of them are retrograde, with an
   inclination uniform from 130° to 170°; the others are prograde, from
   10° to 55°. Both bands avoid the 55° to 130° orbits that the Kozai
   cycles and the star's tide destabilise (Carruba et al. 2002).
3. **Density.** A captured moon's mass is its drawn radius at 2.0
   g/cm³, a calibration anchored on Phobos (1.86) and Deimos (1.47, JPL),
   and the Roche check below takes that density for every debris or
   captured moon. The density and radius a moon publishes come from its
   own planet chain, as for any moon.
4. **What lasts.** A moon is dropped when its apoapsis passes 0.36 of the
   Hill radius at the planet's periapsis if prograde, 0.5 if retrograde
   (Barnes & O'Brien 2002), retrograde meaning an inclination to the
   planet's orbit past 90°, so a debris moon of a planet tipped past 90°
   counts as one; when its periapsis falls inside the rigid
   Roche limit (1.26 in the form above), since bodies under about 40 km
   are far below the size of a round body; or, for a planet its star has
   despun, when it is heavier than Barnes & O'Brien's bound with the rocky
   $k_2/Q$. A dropped moon is not drawn again.
5. **Spacing.** The regular moons (impact and debris) keep at least the
   $K_{50}$ spacing of the planets between neighbours, from the system's
   age, the innermost moon's period and the RMS of their eccentricities
   and tilts to the equator. A captured moon keeps the same $K_{50}$ from every
   regular moon, taken from its periapsis to its apoapsis, and the
   heavier of two keeps its place. The impact moon is never dropped, by
   these checks or by the spacing: its chain already braked the planet
   with it. Captured moons are not spaced among
   themselves: irregular satellites overlap in nature (Sheppard & Jewitt
   2003; Nesvorný et al. 2003).
6. **Numbering.** The moons are numbered closest first, whatever their
   kind. A planet that corotates with its impact moon names that moon's
   rank as its Corotating moon.

### How it computes an ice giant's captured moon

An ice giant may capture one large moon like Triton (#1316), drawn in
[moons.rs](https://github.com/cyboooooorg/map-generator/blob/main/crates/system/src/moons.rs)
from the planet's `moons/capture` stream. Gas giants, hot Jupiters and hot
Neptunes capture none (see the departures below). The seven uniforms are
always drawn, whatever the odds, so a giant that captures nothing keeps
its other draws, its trace and its moons unchanged.

1. **The odds.** An ice giant captures one with odds 0.35, a calibration:
   Neptune has Triton and Uranus has no such moon, so the capture "was at
   most a 50 % event" (Nogueira et al. 2011). No source gives a rate per
   giant.
2. **Its mass.** Uniform from 1.5 to 3 × $10^{-4}$ of the giant's, a
   calibration on Triton's 2.090 × $10^{-4}$ of Neptune's (JPL, from the
   two GM). The low end sits near the $10^{-4}$ of a regular disc, which a
   captured body must outweigh to clear it (Rufu & Canup 2017).
3. **Its orbit.** Circular, with an axis uniform from 12 to 16 giant
   radii. Tides circularise a capture at constant angular momentum, to
   about twice its pericentre $q_\mathrm{min}$ (Agnor & Hamilton 2006;
   Nogueira et al. 2011), but no source gives a distribution of
   $q_\mathrm{min}$: the band is a calibration on Triton's 14.3 Neptune
   radii (JPL), the same as $q_\mathrm{min}$ from 6 to 8 radii. The
   eccentricity is 0: Triton's is about $10^{-5}$, and the
   circularisation takes a few $10^8$ yr (Nogueira et al. 2011). The
   perihelion longitude is uniform like every moon's.
4. **Its sense.** It is retrograde with odds 2/3: Nogueira et al. (2011,
   § 3.3) find twice as many retrograde as prograde circular end states.
5. **Its tilt.** The tilt to the giant's equator is uniform from 140° to
   160° if retrograde (the peak of the end states, 140° to 150°, slightly
   below Triton's 157°) and from 20° to 70° if prograde, both bands read
   on Fig. 10 of Nogueira et al. (2011), which prints a histogram, not a
   law: calibrations. The node $\Omega$ on the equator is uniform over a
   full turn, and the inclination to the giant's orbit follows from the
   spherical relation of Nogueira et al. (2011, § 3.3)
   $\cos i = \cos\varepsilon \cos I - \sin\varepsilon \sin I \cos\Omega$,
   with $\varepsilon$ the giant's obliquity, $i$ the tilt to the equator
   and $I$ the inclination to the orbit: as the node turns, $I$ sweeps
   from $|i - \varepsilon|$ to $\min(i + \varepsilon,\ 360° - i - \varepsilon)$.
6. **Its composition.** It is icy whatever the disc: its ice line is 0 au,
   since it formed in the planetesimal disc, not round the giant (Agnor &
   Hamilton 2006; Vokrouhlický et al. 2008). It runs the chain of the
   planets like any moon.
7. **What is left of the regular moons.** A capture destroys or ejects
   the regular moons outside about 5 Neptune radii, and the inner ones
   re-form from debris (Ćuk & Gladman 2005; Rufu & Canup 2017). After a
   capture the regular moons weigh 1/200 of the disc (a calibration
   anchored on Neptune's inner moons, whose largest mass is uncertain:
   Proteus's GM is known to about 94 %, JPL), their first orbit is
   uniform from 2 to 4 giant radii (the lower bound anchored on Naiad at
   1.95 radii, JPL, the upper one the
   usual first orbit's floor), and the chain stops before a moon whose
   apoapsis reaches a third of the captured axis (Proteus over Triton is
   0.332, JPL), on top of the 0.36 Hill radius reach. The captured moon
   is numbered last, beyond every regular moon.
8. **Does it last.** Its axis must stay inside 0.5 of the giant's Hill
   radius if its inclination to the giant's orbit is above 90°, inside
   0.36 otherwise (Barnes & O'Brien 2002), and its mass must stay under
   their tidal bound (eq. 8, $f = 0.36$), as the regular moons'. A capture
   that fails either is not placed (declared choice): the trace says why,
   and the regular moons stay as they would be without a capture.
9. **The Roche limit.** The rigid limit is checked for the captured moon
   and for every regular moon, with the mean density that moon's own chain
   computes; one inside it is removed, its mass lost.

Its tidal decay is not modelled (see the departures below).

### How it computes an asked moon

A request may ask for the Solar System's moons by archetype (#1095): `io-like`,
`europa-like`, `ganymede-like`, `callisto-like`, `titan-like`,
`triton-like` and `enceladus-like`, ported from the legacy generator's
files, each with its source in
[archetype.rs](https://github.com/cyboooooorg/map-generator/blob/main/crates/system/src/archetype.rs).

1. **Its giant.** Asking a moon asks its host archetype too (`saturn-like`
   for `titan-like`) when the request has none, and the moons asked for one
   host archetype share one planet: Io, Europa and Ganymede go round one
   Jupiter. The giant's disc is drawn as usual.
2. **Its orbit.** Its mass, its axis in giant radii and its eccentricity
   are uniform in the archetype's ranges, taken from the moon's present
   values (JPL, NASA fact sheets); Titan's mass is fixed, since the weight
   of its air hangs on it. The eccentricity is pinned: no tide damps it,
   and the heat is the larger of its tide and its pair's, if it has one.
3. **The drawn moon it replaces.** An asked moon takes the place of the
   drawn moon closest to its axis, or is added when the giant drew none.
   The drawn moon's mass is lost with it, not shared again, and the trace
   records it (`system.moons.replaced`).
4. **The drawn moons it crowds out.** A drawn moon closer to an asked one
   than the low end of the spacing, 10 mutual Hill radii, is removed, and
   the trace says it is unstable (`system.moons.unstable`).
5. **Its mass is its own.** The asked mass is not taken from the disc's
   mass: the drawn moons keep their shares, whatever the asked moon weighs.
6. **A captured moon.** `triton-like` takes the place of the ice giant's
   captured moon, read on the same uniforms, and is always retrograde.
7. **Its composition.** Its ice share is the archetype's, whatever its
   host's ice line (a capture, `triton-like` has none: 0 au), and that
   ice is a layer over the rock on either side of the line (#1462).
   Inside the line, where Europa orbits, the trace says so by an input:
   the migration flag (`planet.migrated`), true for a moon that has ice,
   false for `io-like`, which has none. For a moon the flag means that
   its ice comes from beyond the line. While its water was counted in the
   mantle, as a dry planet's is, an asked Europa had a mean density of
   3.83 g/cm³ on average and no ocean; it now has 3.10 g/cm³ on average
   (asked alone, seeds 1 to 8), and the ice shell and ocean the
   planet-interiors chapter measures. Its uranium and thorium are the
   chondritic rock's own values, not Earth's (0 dex of the abundance
   draw), and its potassium is that rock's too: every moon of a giant,
   drawn, asked or captured, has the uranium 13 ng/g, thorium 43 ng/g
   and potassium 870 µg/g of an L/LL chondrite, per kilogram of rock and
   iron (the planet-interiors chapter says why, #1354).
8. **Does it last.** An asked moon goes through the checks of a drawn one:
   its reach, the Roche limit and the tidal bound. One that fails them
   cannot be placed, and the request fails with `system.asked-moon-lost`
   rather than dropping it. So does a host that is not a giant, or not an
   ice giant for `triton-like`.

### Where it departs from the science

- **Gas giants capture no large moon.** Only ice giants draw a
  Triton-like capture. Williams (2013) finds that binary exchange is
  possible round gas giants but harder, as encounters are faster, and no
  source gives a rate (#1345). Mini-Neptunes are left out too (#1337).
- **A prograde capture clears the regular moons like a retrograde one.**
  This choice has no source: it is a declared calibration. No simulation
  of prograde captures among regular moons exists, and a prograde capture
  near the moons' plane might merge with them instead. Merging is not
  modelled.
- **Asked moons have no placed resonance partners.** Legacy's
  `[moon.resonance]` named the moons that hold an asked moon in a Laplace
  or 2:1 resonance. The rewrite draws its chains from the disc, so no
  asked moon has a pinned neighbour in the system. `enceladus-like`, `io-
  like` and `europa-like` draw the mass ratio of their outer partner
  (Dione, Europa, Ganymede); the partner heats them at the 2:1
  commensurability and is not placed (#1371). An asked Io's pinned
  eccentricity stands where the resonance forced it (#1095). `europa-like`
  and `ganymede-like` carry the Laplace-chain flag as an input (#566).
- **The origin of Europa's water is not modelled.** The ice share of an
  asked Europa is imposed, and its flag only says that the ice comes from
  beyond the line. Its real share, about 8 %, is inferred from its density
  (Schubert et al. 2004), and where that water came from is not settled.
  In two pebble models, among other explanations, it comes from pebbles
  that lost part of their ice as they drifted in, accreted just inside the
  snowline (Ronnet et al. 2017), or from a few icy pebbles accreted at the
  very end, once the snowline had moved inside Europa's orbit (Shibaike et
  al. 2019). Schneeberger et al. (2026) add a cold trap near Europa's
  orbit, which they call speculative, and hydrated minerals. Drawn moons
  keep a sharp line, dry inside and icy beyond, with no moon of a few per
  cent of water between the two (#1482).
- **Titan's air is pinned by its methane stock.** Legacy's `titan-like`
  set Titan's methane and nitrogen factors. The rewrite pins the
  nitrogen factor and aims the methane at 1.3 times the stock seen on
  Titan (#1550), solving the outgassed inventory backwards through the
  photolysis (#1372), and aims the surface pressure at Titan's 1.467 bar by solving
  the ammonia (#1441), which is therefore not predicted, at the cost of
  one more chain run. The moon's age is its host's, not an archetype's.
- **Outer irregular moons are not drawn.** Nereid ($a$ = 222.7 Neptune
  radii, $e$ = 0.751, JPL), whose origin is debated (a captured moon or a
  regular one scattered by Triton), has no counterpart, nor do the giants'
  small irregular moons.
- **A retrograde capture does not spiral in.** Triton reaches Neptune's
  Roche limit in about 3.6 Gyr (Chyba et al. 1989, abstract). Scaled by
  $a^{13/2}$ (Nogueira et al. 2011, eq. 10, $t \propto a^{13/2} / (m \cos i)$),
  a captured moon at 12 to 16 planet radii would take about 1.2 to 7 Gyr
  at Triton's mass and inclination (derived, not a published figure). The
  inward tidal evolution waits for #1357 (split from #1095), so the low end
  of the axis is not safe for very old systems.
- **Calibrated capture.** The odds, the mass, the axis band and the tilt
  bands are calibrations on Triton and on a histogram of one set of
  simulations of Neptune; none comes from a population of captures.
- **One circular capture.** The capture is drawn at its end state, on a
  circular orbit: the eccentric phase before the circularisation, and the
  capture mechanism itself, are not modelled.
- **Captured moons are not spaced among themselves.** Only the reach and
  the Roche limit bound them, and only the regular moons space them:
  $K_{50}$, fitted on regular orbits, would extrapolate far outside its
  range for eccentricities of 0.3 and inclinations of 2.6 rad.
- **The rigid Roche limit for every small moon.** A debris or captured
  moon takes the rigid limit, 1.26, as a body of a few tens of kilometres
  is not fluid; the impact moon keeps its fluid-limit birth. A giant's
  moons take it too, with their own density, since a capture brings the
  first orbit inside the old floor of 4 radii.
- **One density.** A captured moon's mass comes from its radius at one
  density, 2.0 g/cm³, which also sets every debris or captured moon's
  Roche limit, a calibration anchored on Phobos and Deimos, not drawn per
  body; the density a moon publishes comes from its own chain.
- **Mini-Neptunes have none.** A planet that keeps an envelope draws no
  debris or captured moon: they are for rocky planets.
- **The moon's tides, then the star's.** A rocky planet with an impact
  moon is braked by the moon over the whole age, then by the star over the
  whole age, one after the other rather than together: a sequential
  approximation (the star's share is at most 0.65 % of the spin at 1 au,
  study E1). A corotating planet the star does not lock keeps the moon's
  period.
- **The planet's mass alone.** The moon's mean motion $n$ and orbital
  angular momentum $m\sqrt{G M a}$ take the planet's mass $M$, not
  $M + m$ and the reduced mass: about 3 % on the day for the Moon
  ($q = 0.0123$), more for heavier moons.
- **Circular and equatorial at birth.** The impact moon starts with
  $e = 0$ and $i = 0$ (a disc accretes it, Kokubo et al. 2000), and the
  migration does not raise them.
- **An asked Earth's birth spin is not drawn.** It is what today's day
  and the moon need, 0.14 to 1 of the critical spin, not the 0.279 to
  0.316 of a drawn planet (#1533).
- **No evection.** The evection resonance, which can take angular momentum
  from the system (Rufu & Canup 2020; Ćuk et al. 2016), is not modelled:
  the draw takes the end state of the angular momentum, near 1
  $L_\mathrm{EM}$.
- **Binary planets are moons.** A moon as massive as Charon is drawn as a
  moon, not as a binary planet orbiting a common point (#1329).
- **A moon kept at its formation orbit.** When the star has despun the
  planet, its impact moon stays where it formed: it does not migrate.
- **Calibrated shapes.** The uniform disc masses, the disc type's curve,
  the counts, the weights, the dominant moon's place and the bins' ends
  (0.97 and 0.80) fit the Solar System's three or four giants and
  Sasaki's runs; none comes from a population, since no exomoon is
  confirmed.
- **Resonances drawn, not migrated.** A resonance is drawn from the
  disc type's odds, not reached by migration in the disc: the rewrite does
  not model the disc's migration time. Saturn's resonances between moons
  that are not neighbours (Mimas-Tethys, Enceladus-Dione) are left to a
  later step on tidal migration.
- **Present places.** The moons kept sit where they formed, as the Solar
  System's are now: no tidal migration moves them over the age, and a
  moon inside the synchronous orbit does not fall in. Eq. 8 only says
  which moons are gone; a moon it removes leaves its neighbours' orbits
  as they were, and its mass to no one.
- **No stability check of the spacing.** $\Delta$ is drawn from the Solar
  System's moons, without the age-dependent survival ($K_{50}$) the
  planets face.
- **The planet's light on its moons.** The planet's eclipses of its moons,
  and the sunlight it reflects and the heat it radiates onto them, are not
  modelled: a moon sees only the star.
- **A temperature for the ice line.** The disc's ice line follows the
  giant's equilibrium temperature today, a proxy for the nebula it formed
  in, with a steep power fitted to Jupiter and Saturn; the disc's own
  accretion heating, which sets the line in the models, is not computed.
- **Impacts without focusing.** A moon's impact rates are its planet's
  heliocentric ones: the giant's gravity, which focuses impactors on its
  moons, is left out.
- **One obliquity for a synchronous moon.** A Cassini state's small
  obliquity (Titan's 0.3°) is set to 0; a moon the tides left unlocked
  keeps its drawn obliquity for its seasons, its node against its orbit
  undrawn.

## Sources

1. Barnes, J. W. & O'Brien, D. P. 2002, "Stability of satellites around
   close-in extrasolar giant planets", *The Astrophysical Journal* 575,
   1087–1093, [doi:10.1086/341477](https://doi.org/10.1086/341477),
   preprint [arXiv:astro-ph/0205035](https://arxiv.org/abs/astro-ph/0205035).
   The Hill radius (eq. 5), the stability limits, moon loss by stellar
   tides and the heaviest moon that lasts (eq. 8).
2. Shen, Y. & Tremaine, S. 2008, "Stability of the distant satellites of the
   giant planets in the solar system", *The Astronomical Journal* 136,
   2453–2467,
   [doi:10.1088/0004-6256/136/6/2453](https://doi.org/10.1088/0004-6256/136/6/2453),
   preprint [arXiv:0806.2882](https://arxiv.org/abs/0806.2882). Also
   summarises Carruba et al. 2002 on unstable inclinations.
3. Murray, C. D. & Dermott, S. F. 1999, *Solar System Dynamics*, Cambridge
   University Press, §4.7 (Roche limits).
4. Canup, R. M. 2005, "A giant impact origin of Pluto-Charon", *Science*
   307, 546–550,
   [doi:10.1126/science.1106818](https://doi.org/10.1126/science.1106818).
5. Canup, R. M. & Salmon, J. 2018, "Origin of Phobos and Deimos by the
   impact of a Vesta-to-Ceres sized body with Mars", *Science Advances* 4,
   eaar6887,
   [doi:10.1126/sciadv.aar6887](https://doi.org/10.1126/sciadv.aar6887).
6. Rosenblatt, P. et al. 2016, "Accretion of Phobos and Deimos in an
   extended debris disc stirred by transient moons", *Nature Geoscience* 9,
   581–583, [doi:10.1038/ngeo2742](https://doi.org/10.1038/ngeo2742).
7. Black, B. A. & Mittal, T. 2015, "The demise of Phobos and development of
   a Martian ring system", *Nature Geoscience* 8, 913–917,
   [doi:10.1038/ngeo2583](https://doi.org/10.1038/ngeo2583).
8. Agnor, C. B. & Hamilton, D. P. 2006, "Neptune's capture of its moon
   Triton in a binary–planet gravitational encounter", *Nature* 441,
   192–194, [doi:10.1038/nature04792](https://doi.org/10.1038/nature04792).
9. Elser, S., Moore, B., Stadel, J. & Morishima, R. 2011, "How common are
   Earth–Moon planetary systems?", *Icarus* 214, 357–365,
   [doi:10.1016/j.icarus.2011.05.025](https://doi.org/10.1016/j.icarus.2011.05.025),
   preprint [arXiv:1105.4616](https://arxiv.org/abs/1105.4616).
10. Brown, M. E. et al. 2006, "Satellites of the largest Kuiper belt
    objects", *The Astrophysical Journal* 639, L43–L46,
    [doi:10.1086/501524](https://doi.org/10.1086/501524), preprint
    [arXiv:astro-ph/0510029](https://arxiv.org/abs/astro-ph/0510029).
11. Canup, R. M. & Ward, W. R. 2006, "A common mass scaling for satellite
    systems of gaseous planets", *Nature* 441, 834–839,
    [doi:10.1038/nature04860](https://doi.org/10.1038/nature04860).
12. Teachey, A. & Kipping, D. M. 2018, "Evidence for a large exomoon
    orbiting Kepler-1625b", *Science Advances* 4, eaav1784,
    [doi:10.1126/sciadv.aav1784](https://doi.org/10.1126/sciadv.aav1784).
13. NASA Space Science Data Coordinated Archive, planetary fact sheets:
    [Earth](https://nssdc.gsfc.nasa.gov/planetary/factsheet/earthfact.html),
    [Moon](https://nssdc.gsfc.nasa.gov/planetary/factsheet/moonfact.html),
    [Mars](https://nssdc.gsfc.nasa.gov/planetary/factsheet/marsfact.html),
    [Jupiter](https://nssdc.gsfc.nasa.gov/planetary/factsheet/jupiterfact.html),
    [Saturn](https://nssdc.gsfc.nasa.gov/planetary/factsheet/saturnfact.html),
    [Uranus](https://nssdc.gsfc.nasa.gov/planetary/factsheet/uranusfact.html)
    and [Pluto](https://nssdc.gsfc.nasa.gov/planetary/factsheet/plutofact.html).
14. JPL Solar System Dynamics, [planetary satellite mean
    elements](https://ssd.jpl.nasa.gov/sats/elem/) and [physical
    parameters](https://ssd.jpl.nasa.gov/sats/phys_par/) (orbits, periods,
    GMs).
15. Zeng, L., Sasselov, D. D. & Jacobsen, S. B. 2016, "Mass–radius
    relation for rocky planets based on PREM", *The Astrophysical Journal*
    819, 127,
    [doi:10.3847/0004-637X/819/2/127](https://doi.org/10.3847/0004-637X/819/2/127).
    The mass–radius relation the app gives a rocky planet, read in the
    preprint [arXiv:1512.08827](https://arxiv.org/abs/1512.08827): $R/R_\oplus =
    (1.07 - 0.21\,\mathrm{CMF})\,(M/M_\oplus)^{1/3.7}$ for 1 to 8 Earth
    masses and a core mass fraction of 0 to 0.4. Earth's fraction, 0.33,
    gives $M = R^{3.7}$, the app's form; the app also uses it below 1 Earth
    mass, out of the range the authors give.
16. Sasaki, T., Stewart, G. R. & Ida, S. 2010, "Origin of the different
    architectures of the Jovian and Saturnian satellite systems", *The
    Astrophysical Journal* 714, 1052,
    [doi:10.1088/0004-637X/714/2/1052](https://doi.org/10.1088/0004-637X/714/2/1052).
17. Ida, S., Ueta, S., Sasaki, T. & Ishizawa, Y. 2020, "Uranian satellite
    formation by evolution of a water vapour disk generated by a giant
    impact", *Nature Astronomy* 4, 880,
    [doi:10.1038/s41550-020-1049-8](https://doi.org/10.1038/s41550-020-1049-8).
18. Cilibrasi, M., Flock, M., Szulágyi, J. et al. 2021, "Satellites form
    fast and late: a population synthesis for the Galilean moons",
    *Monthly Notices of the Royal Astronomical Society* 504, 5455,
    preprint [arXiv:2011.11513](https://arxiv.org/abs/2011.11513). The
    share of massive moons in a resonant pair, 8.5 % (conclusions).
19. Fujii, Y. I., Kobayashi, H., Takahashi, S. Z. & Gressel, O. 2017,
    "Orbital evolution of moons in weakly accreting circumplanetary
    disks", *The Astronomical Journal* 153, 238,
    preprint [arXiv:1703.03759](https://arxiv.org/abs/1703.03759), § 4.
    The first moon stops 3.4 to 8.5 planet radii out.
20. Stiles, B. W. et al. 2008, "Determining Titan's spin state from Cassini
    RADAR images", *The Astronomical Journal* 135, 1669,
    [doi:10.1088/0004-6256/135/5/1669](https://doi.org/10.1088/0004-6256/135/5/1669).
    Titan's obliquity, 0.3°, close to a Cassini state.
21. Pu, B. & Wu, Y. 2015, "Spacing of Kepler Planets: Sculpting by
    Dynamical Instability", *The Astrophysical Journal* 807, 44,
    [doi:10.1088/0004-637X/807/1/44](https://doi.org/10.1088/0004-637X/807/1/44).
    $K_{50}$, eq. 12 and 14.
22. Barnes, R. 2017, "Tidal locking of habitable exoplanets", *Celestial
    Mechanics and Dynamical Astronomy* 129, 509–536,
    [doi:10.1007/s10569-017-9783-7](https://doi.org/10.1007/s10569-017-9783-7).
    The constant-phase-lag spin-down that locks the moons.
23. Lammer, H. et al. 2014, "Origin and loss of nebula-captured hydrogen
    envelopes from sub- to super-Earths in the habitable zone of Sun-like
    stars", *Monthly Notices of the Royal Astronomical Society*,
    [arXiv:1401.2765](https://arxiv.org/abs/1401.2765). The planets'
    envelope law, which moons do not take.
24. Goldreich, P. 1966, "History of the lunar orbit", *Reviews of
    Geophysics* 4, 411–439,
    [doi:10.1029/RG004i004p00411](https://doi.org/10.1029/RG004i004p00411).
    The constant-Q tidal migration of a moon.
25. Chandrasekhar, S. 1969, *Ellipsoidal Figures of Equilibrium*, Yale
    University Press. The fluid Roche limit, 2.456 $(\rho_p/\rho_m)^{1/3}
    R_p$.
26. Kokubo, E., Ida, S. & Makino, J. 2000, "Evolution of a circumterrestrial
    disk and formation of a single Moon", *Icarus* 148, 419–436,
    [doi:10.1006/icar.2000.6496](https://doi.org/10.1006/icar.2000.6496).
    A moon accretes at about 1.3 fluid Roche limits. Read through Elser et
    al. 2011.
27. Canup, R. M. 2008, "Lunar-forming collisions with pre-impact rotation",
    *Icarus* 196, 518–538,
    [doi:10.1016/j.icarus.2008.03.011](https://doi.org/10.1016/j.icarus.2008.03.011).
    The post-impact angular momentum, about 1.1 $L_\mathrm{EM}$. Read
    secondhand, through Elser et al. 2011 (§ 1).
28. Ćuk, M., Hamilton, D. P., Lock, S. J. & Stewart, S. T. 2016, "Tidal
    evolution of the Moon from a high-obliquity, high-angular-momentum
    Earth", *Nature* 539, 402–406,
    [doi:10.1038/nature19846](https://doi.org/10.1038/nature19846). A start
    at 1.8 $L_\mathrm{EM}$, before the loss (Methods).
29. Meier, T., Reinhardt, C., Timpe, M. L., Stadel, J. & Moore, B. 2024,
    "A Systematic Survey of Moon-forming Giant Impacts. II. Rotating
    Bodies", *The Astrophysical Journal* 978, 11,
    [doi:10.3847/1538-4357/ad9248](https://doi.org/10.3847/1538-4357/ad9248),
    preprint [arXiv:2409.02746](https://arxiv.org/abs/2409.02746). An
    excess of 1 to 2 $L_\mathrm{EM}$ cut by a factor of 2 to 3 (§ 1).
30. Rufu, R. & Canup, R. M. 2020, "Tidal evolution of the evection
    resonance/quasi-resonance and the angular momentum of the Earth-Moon
    system", *Journal of Geophysical Research: Planets* 125, e2019JE006312,
    [doi:10.1029/2019JE006312](https://doi.org/10.1029/2019JE006312),
    preprint [arXiv:2008.02968](https://arxiv.org/abs/2008.02968).
    A start above about 2 $L_\mathrm{EM}$ does not end at today's value.
31. Nakajima, M., Genda, H., Asphaug, E. & Ida, S. 2022, "Large planets may
    not form fractionally large moons", *Nature Communications* 13, 568,
    [doi:10.1038/s41467-022-28063-8](https://doi.org/10.1038/s41467-022-28063-8).
    Impacts on planets above 1.6 $R_\oplus$ vaporise the disc.
32. Sheppard, S. S. & Jewitt, D. C. 2003, "An abundant population of small
    irregular satellites around Jupiter", *Nature* 423, 261–263,
    [doi:10.1038/nature01584](https://doi.org/10.1038/nature01584).
    Irregular satellites' orbits overlap.
33. Nesvorný, D., Alvarellos, J. L. A., Dones, L. & Levison, H. F. 2003,
    "Orbital and collisional evolution of the irregular satellites", *The
    Astronomical Journal* 126, 398–429,
    [doi:10.1086/375461](https://doi.org/10.1086/375461).
34. Carruba, V., Burns, J. A., Nicholson, P. D. & Gladman, B. J. 2002, "On
    the inclination distribution of the Jovian irregular satellites",
    *Icarus* 158, 434–449,
    [doi:10.1006/icar.2002.6896](https://doi.org/10.1006/icar.2002.6896).
    Orbits inclined between 55° and 130° are unstable.
35. Nogueira, E., Brasser, R. & Gomes, R. 2011, "Reassessing the origin of
    Triton", *Icarus* 214, 113,
    preprint [arXiv:1105.1179](https://arxiv.org/abs/1105.1179). The
    capture odds' bound, the 2:1 retrograde end states, the tilts and the
    tide (§ 1.2, § 3.3, § 3.4, Fig. 10).
36. Rufu, R. & Canup, R. M. 2017, "Triton's evolution with a primordial
    Neptunian satellite system", *The Astronomical Journal* 154, 208,
    [doi:10.3847/1538-3881/aa9184](https://doi.org/10.3847/1538-3881/aa9184),
    preprint [arXiv:1711.01581](https://arxiv.org/abs/1711.01581). What
    survives of a regular system after a capture.
37. Ćuk, M. & Gladman, B. J. 2005, "Constraints on the orbital evolution
    of Triton", *The Astrophysical Journal* 626, L113–L116,
    [doi:10.1086/431743](https://doi.org/10.1086/431743), preprint
    [arXiv:astro-ph/0505235](https://arxiv.org/abs/astro-ph/0505235). The
    regular moons outside 5 Neptune radii are lost.
38. Vokrouhlický, D., Nesvorný, D. & Levison, H. F. 2008, "Irregular
    satellite capture by exchange reactions", *The Astronomical Journal*
    136, 1463–1476,
    [doi:10.1088/0004-6256/136/4/1463](https://doi.org/10.1088/0004-6256/136/4/1463).
    A capture forms in the planetesimal disc.
39. Tremaine, S., Touma, J. & Namouni, F. 2009, "Satellite dynamics on the
    Laplace surface", *The Astronomical Journal* 137, 3706,
    preprint [arXiv:0809.0237](https://arxiv.org/abs/0809.0237). At
    14 Neptune radii the Laplace plane is the equator (eq. 24, Table 1).
40. Williams, D. M. 2013, "Capture of terrestrial-sized moons by gas giant
    planets", *Astrobiology* 13, 315–323 (abstract only). Binary exchange
    round gas giants.
41. Chyba, C. F., Jankowski, D. G. & Nicholson, P. D. 1989, "Tidal
    evolution in the Neptune-Triton system", *Astronomy & Astrophysics*
    219, L23 (abstract only). Triton reaches the Roche limit in about
    3.6 Gyr.
42. Ronnet, T., Mousis, O. & Vernazza, P. 2017, "Pebble accretion at the
    origin of water in Europa", *The Astrophysical Journal* 845, 92,
    [doi:10.3847/1538-4357/aa80e6](https://doi.org/10.3847/1538-4357/aa80e6),
    preprint [arXiv:1707.05496](https://arxiv.org/abs/1707.05496)
    (abstract, § 1, 4 and 5 read). Europa's water from pebbles that keep
    part of their ice just inside the snowline.
43. Shibaike, Y., Ormel, C. W., Ida, S., Okuzumi, S. & Sasaki, T. 2019,
    "The Galilean satellites formed slowly from pebbles", *The
    Astrophysical Journal* 885, 79,
    [doi:10.3847/1538-4357/ab46a7](https://doi.org/10.3847/1538-4357/ab46a7),
    preprint [arXiv:1909.00285](https://arxiv.org/abs/1909.00285)
    (abstract, § 1, 2.1, 3.1 and 3.2, Table 2 read). Europa accretes dry
    pebbles, then a few icy ones at the end, once the snowline has moved
    inside its orbit: 11 % or 2.9 % of ice in its two models.
44. Schubert, G., Anderson, J. D., Spohn, T. & McKinnon, W. B. 2004,
    "Interior composition, structure and dynamics of the Galilean
    satellites", in *Jupiter: The Planet, Satellites and Magnetosphere*,
    Cambridge University Press, 281–306. Europa's density and its about
    8 % of water. Read secondhand, through Ronnet et al. 2017 (§ 1).
45. Schneeberger, A., Bennacer, Y. & Mousis, O. 2026, "Iceline enrichment
    and shadow-induced cold traps in Jupiter's circumplanetary disk",
    *Astronomy & Astrophysics*, preprint
    [arXiv:2612.14767](https://arxiv.org/abs/2612.14767) (abstract, § 1
    and the part of § 4 on Europa read). The explanations of Europa's
    water side by side.

## See also

- [11-moons (Wiki)](https://github.com/cyboooooorg/map-generator/wiki/11-moons): the study behind
  the app's moons, their odds and the stable zone.
- [12-gas-giants (Wiki)](https://github.com/cyboooooorg/map-generator/wiki/12-gas-giants), "On their
  own moons": a giant's regular moons and the $10^{-4}$ scaling.
- [Why does a world always show the same face to its
  host?](tidal-locking.md)
- [Why are ring moons so small?](ring-moons.md)
- [Why are small moons shaped like potatoes?](moon-shapes.md)
- [docs/system-spec.md](https://github.com/cyboooooorg/map-generator/blob/main/docs/system-spec.md): moons as bodies of a system.
