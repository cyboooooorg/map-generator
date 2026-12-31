# Why do gas giants have bands?

Seen from: the planet view of a giant world (the `gas-giant`, `ice-giant`
and `hot-jupiter` presets): its banded globe, the **Clouds** and **Winds**
rows of its **Info** panel, the **Wind** and **Cloud tops** layers, and the
**Band drift** switch.

## Short answer

A giant planet spins fast, and on a fast-spinning sphere large eddies cannot
grow freely in the north–south direction: the turbulence organises itself
into east–west jets. The faster and larger the planet, and the slower its
winds, the more jets it has. Between the jets the air rises in some bands
and sinks in others. Where it rises, it carries ammonia up into high white
clouds (the zones); where it sinks, the air is dry and we see deeper, darker
clouds (the belts). Each gas condenses at its own depth, so the colour of a
giant depends on its temperature: cream and brown with ammonia clouds, blue
when methane absorbs the red light, white, azure or nearly black on hotter
giants.

## The science

![Jupiter-like belts and zones on a globe, with a jet on every band edge, and the northern bands seen edge-on, air rising in the zones and sinking in the belts](images/gas-giant-bands-circulation.svg)

### Jets: what a fast spin does to turbulence

On a rotating planet, the Coriolis effect depends on latitude. Its change
with latitude $\varphi$, for a planet of radius $a$ turning at the angular
rate $\Omega$, is $\beta = 2\Omega\cos\varphi / a$. Eddies smaller than a
certain size behave like ordinary turbulence. Larger ones turn into waves
that travel east and west, and their energy piles up in zonal jets. That
size is the Rhines scale, for winds of speed $U$ (Rhines 1975; Ingersoll
et al. 2004):

$$
L_\beta = \left(\frac{U}{\beta}\right)^{1/2},
\qquad
\beta = \frac{2\Omega\cos\varphi}{a}
$$

**In words.** Jets are about as wide as the Rhines scale. A faster spin or
a smaller planet (a larger $\beta$) makes the jets narrower; faster winds
make them wider. Rhines (1975) showed that zonal jets grow out of decaying
turbulence this way. In shallow-water models of the giants on a sphere,
zonal jets "are verified to scale closely with the Rhines scale" (Scott &
Polvani 2007).

**Orders of magnitude.** Jupiter turns in 9.925 hours and has an
equatorial radius of 71,492 km (NASA fact sheet). With $U = 100$ m/s, a
typical speed of its jets, many of which "exceed 100 m s⁻¹" (Ingersoll
et al. 2004), $L_\beta$ is about 4,500 km at the equator, 3.6° of latitude.

Counting how many jets of that width fit from pole to pole gives the number
of jets (Showman et al. 2010, eq. 39):

$$
N_\text{jet} \sim \left(\frac{2\Omega a}{U}\right)^{1/2}
$$

**In words.** The number of jets grows as the square root of the spin and
of the size, and falls as the square root of the wind speed. Rapidly
rotating planets "will tend to exhibit numerous strongly banded jets,
whereas slowly rotating planets will exhibit fewer jets with weaker
banding" (Showman et al. 2010).

**Orders of magnitude.** For Jupiter, the formula gives about 16 jets; for
Neptune (16.11 hours, 24,764 km, winds of 400 m/s), about 4. Jupiter and
Saturn each have about 20 jets, Uranus and Neptune three broad ones, with
peak speeds from about 150 m/s on Jupiter to over 400 m/s on Saturn and
Neptune (Showman et al. 2010). On the ice giants the equatorial jet blows
westward, against the spin, and the two high-latitude jets eastward; in the
shallow-water models, equatorial jets become "increasingly and consistently
retrograde" as the deformation radius shrinks (Scott & Polvani 2007).

### Belts and zones: where the air rises and sinks

On Jupiter, "the white bands are called zones and the dark bands are called
belts", and the jets are strongest on the boundaries between them
(Ingersoll et al. 2004). The zones are anticyclonic: in the northern
hemisphere they have an eastward jet on their poleward edge and a westward
jet on their equatorward edge. The belts turn the other way. The
Equatorial Zone lies between the eastward jets at ±7° of latitude.

The traditional view is that the air in the zones is slowly rising and the
air in the belts slowly sinking (Ingersoll et al. 2004). Several
observations agree with it:

- the visible cloud deck is higher in the zones and lower in the belts
  (Ingersoll et al. 2004), or at least the zones carry thicker high clouds
  and haze (Sudarsky et al. 2000);
- the belts hold less ammonia and thinner clouds, and the holes in the
  clouds that let heat through from below (the 5-µm hot spots) lie in the
  belts (Ingersoll et al. 2004);
- "the belts represent relatively dry, downwelling regions" (Atreya &
  Wong 2005).

The colours do not come from the height alone. The colour differences of
belts and zones are thought to come mostly from "chromophores", coloured
compounds probably made by sunlight in the upper atmosphere, within the
ammonia cloud deck and seen better where the clouds and haze are thinner
(Sudarsky et al. 2000). What they are is not known. For
the Great Red Spot, the products of ammonia and acetylene under ultraviolet
light match its colour in the laboratory (Carlson et al. 2016).

### Clouds at different depths

![The base of each cloud deck of Jupiter, Saturn and Neptune by pressure, on a log scale](images/gas-giant-bands-clouds.svg)

Rising air cools. Each gas condenses where its partial pressure reaches its
saturation pressure, which sets the base of its cloud. For a giant of the
Sun's composition the decks stack, from the top: ammonia ice, ammonium
hydrosulphide (NH₄SH, from ammonia and hydrogen sulphide) and water. In
Jupiter's equilibrium cloud models, ammonia condenses at 0.72 bar (0.84 bar
for three times the Sun's nitrogen), NH₄SH near 2 bar and water at 5.7 bar
for the Sun's oxygen, 5 to 8 bar for one to three times it (Atreya & Wong
2005).

**In words.** On a colder planet each gas reaches its condensation
temperature deeper down, so the same clouds form at higher pressures.

**Orders of magnitude.** Saturn is colder than Jupiter, so its decks sit
deeper: NH₄SH near 5 bar, water at 12.6 bar for the Sun's oxygen, 21 bar
for five times it (Atreya & Wong 2005). On Neptune, colder still, the top
cloud at about 1 bar is methane ice, and water condenses only near 40 bar.
The winds measured by tracking clouds come from the levels at 0.5 to 4 bar
(Showman et al. 2010).

The clouds end at the tropopause, the coldest level of the atmosphere. On
Jupiter the Voyager radio occultations put it near 140 mbar, at 110 K, with
165 ± 5 K at 1 bar (Lindal et al. 1981); the Galileo probe found it at
260 mbar (Seiff et al. 1998).

### Why ice giants are blue

Uranus and Neptune hold far more methane than Jupiter. Methane absorbs red
light. In the words of Atreya & Wong (2005), "the aqua-marine color of
Uranus and Neptune ... is a direct consequence of the scattering of the
Sun's bluish-green light by their atmospheres in which the Sun's red light
is absorbed effectively by the large quantities of methane", and their white
clouds are methane ice.

Neptune is often shown deep blue and Uranus pale cyan. The difference is
smaller than those images suggest: Uranus is less blue, because of a
thicker haze, but "it is much less significant than is commonly believed due
to a long-standing misperception of Neptune's 'true' colour" (Irwin et al.
2024).

### Storms

Long-lived vortices sit in the bands. The Great Red Spot is an anticyclone,
a high-pressure centre, from 17°S to 27.5°S. Its oval shape appears in
drawings from 1831. It was 39,000 km long from east to west in 1880 and
17,000 km around 2000 (Ingersoll et al. 2004), and it keeps shrinking: by
0.194° of longitude a year in length and 0.048° a year in width (Simon et
al. 2018). Its 2017 length in their fit, about 14° of longitude, is still
some 16,000 km at its latitude, more than Earth's diameter. It drifts
westward, by about 0.36° of longitude a day (Simon et al. 2018). Many
smaller
anticyclones, the white ovals, sit in the zones (Ingersoll et al. 2004).

### Hotter giants: the cloud classes

Close to a star, a giant is too warm for some of these clouds. Sudarsky,
Burrows & Pinto (2000) sorted giant planets by their effective temperature
$T_\text{eff}$, the temperature at which they radiate, into five classes by
the clouds that form high in their atmosphere:

| Class | $T_\text{eff}$ | Top clouds | The light |
| --- | --- | --- | --- |
| I, "Jovian" | ≲ 150 K | ammonia ice | methane absorption |
| II, "water cloud" | ~250 K | water ice | highest visible albedo |
| III, "clear" | ≳ 350 K | none high up | sodium and potassium absorb |
| IV | 900–1500 K | silicates, deep | lowest albedo |
| V | ≳ 1500 K | silicates, high | far brighter than IV |

A class III giant reflects much of the blue light, with a spherical albedo
up to about 0.6, but under a tenth of the red (Sudarsky et al. 2000): it
would look blue. Class IV giants are as dark as the darkest bodies of the
Solar System. In class V, or in giants of low surface gravity (below
10 m/s²), the silicate cloud forms high enough to reflect much of the light
before the alkali metals absorb it.

### The heat a giant gives off

A giant radiates both the starlight it absorbs and heat from its interior,
left over from its formation. Jupiter absorbs $6.613 \pm 0.160$ W/m² and
makes $7.485 \pm 0.160$ W/m² of its own (Li et al. 2018), so it radiates
about 14.1 W/m², an effective temperature of about 125.6 K. The interior
cools with time and a heavier giant keeps more heat. In the evolution tables
of Baraffe et al. (2003), an object of 0.01 solar masses (10.5 Jupiter
masses) has an effective temperature of 953 K at 0.1 Gyr, 491 K at 1 Gyr
and 322 K at 5 Gyr; one of 0.001 solar masses (1.05 Jupiter masses) has
160 K at 1 Gyr.

**In words.** A heavy, young giant glows from within, wherever it orbits.
For one far from its star, this internal heat alone decides the cloud
class.

### What we do not know

- **How deep the bands go.** Juno's microwave radiometer sees the banded
  structure throughout the troposphere, but the contrast between belts and
  zones changes sign between 4 and 10 bar, near the water clouds (Fletcher
  et al. 2021). The simple picture of rising zones and sinking belts may
  hold only above that level. In the upper troposphere the observed
  circulation, with cold air rising, must itself be driven mechanically
  (Ingersoll et al. 2004).
- **How high the zones' clouds stand.** Some analyses find no appreciable
  difference in altitude between belts and zones, only thicker high clouds
  and haze over the zones (Sudarsky et al. 2000, citing Chanover et al.
  1997).
- **Which wind speed sets the scale.** The jet count depends on $U$, and a
  giant's winds span a wide range. With Saturn's 400 m/s equatorial jet the
  formula gives about 7 jets, a third of what Saturn shows. Nor do the winds
  follow the energy: Neptune "has
  significantly stronger winds than Jupiter ... despite absorbing only 4%
  the solar flux absorbed by Jupiter", and "This is not well understood"
  (Showman et al. 2010).
- **Why the equatorial jet goes one way or the other.** It blows eastward
  on Jupiter and Saturn, westward on Uranus and Neptune. Shallow-water
  models get both, depending on their parameters (Scott & Polvani 2007).
- **What colours the clouds.** The chromophores are still unidentified
  (Sudarsky et al. 2000; Carlson et al. 2016).

## In the app

*Legacy only: this part describes the legacy app (`legacy-final`) and
its viewer (`web/`, paused during the engine phase). A giant's world in
the rewrite holds its winds and its bands: see [The winds and bands of the
rewrite](#the-winds-and-bands-of-the-rewrite), and its clouds and its
colours: see [The clouds and colours of the
rewrite](#the-clouds-and-colours-of-the-rewrite), and its storms: see [The
storms of the rewrite](#the-storms-of-the-rewrite). Two inputs already differ: the internal heat (see
[The heat of the rewrite](#the-heat-of-the-rewrite)), which replaces the
power law of step 1, and the spin of step 2, which it draws as a fraction of the
break-up rate (`system::spin`), then braked by the star's tides to a
pseudo-synchronous rate at most, never locked; an asked giant of the Solar
System takes its measured day instead (#1535).*

### What you see

A giant world is all clouds. Its globe shows pale zones and dark belts from
an equatorial zone to the polar regions, wavy edges where neighbouring jets
shear, white ovals, and on some a great spot (gas giants) or a dark spot
with bright companion clouds (ice giants). With **Band drift** on, each band
turns at the pace of its own wind, some backwards; the great spot barely
moves. The **Info** panel gives its cloud class (**Clouds**: "ammonia
clouds, banded cream and brown", "water clouds, bright white", and so on)
and **Winds**: the eastward jets in each hemisphere and the strongest
westward and eastward winds. The **Wind** layer shows the eastward wind, and
**Cloud tops** the height of the clouds, "deep belts" to "high storms". The
star view draws giants not yet generated as spheres with bands in the same
colours, between the band edges they will be generated with.

### How it computes them

[`giant_world.rs`](https://github.com/cyboooooorg/map-generator/blob/legacy-final/crates/mapgen/src/giant_world.rs) draws the look
of a giant (`Look::draw`), then samples it on every pixel:

1. **The cloud class.** The effective temperature combines the starlight
   (its equilibrium temperature) and the heat of the interior:
   $T_\text{eff} = (T_\text{eq}^4 + T_\text{int}^4)^{1/4}$.
   `internal_temperature` in
   [`giants.rs`](https://github.com/cyboooooorg/map-generator/blob/legacy-final/crates/mapgen/src/giants.rs) cools a gas giant with
   its mass and the age of the system (`age_gyr` of the star, drawn
   between 0.5 and 10 Gyr, or up to the lifetime of a shorter-lived star;
   4.6 Gyr, Jupiter's age, is the normalisation):

   $$T_\text{int} = 107.2\,\text{K} \left(\frac{M}{M_J}\right)^{0.5} \left(\frac{t}{4.6\,\text{Gyr}}\right)^{-0.29}$$

   The exponents are a least-squares fit, in the logs, to the tables of
   Baraffe et al. (2003) for 1 to 10.5 Jupiter masses and 0.5 to 10 Gyr
   (within 10 % of every entry); the constant is Jupiter's 7.485 W/m²
   (Li et al. 2018). Ten Jupiter masses give 340 K at 4.6 Gyr (Baraffe:
   322 K at 5 Gyr), about 1,000 K at 0.1 Gyr (953 K) and 530 K at 1 Gyr
   (491 K). An ice giant keeps 40 K.

   [`giant_clouds.rs`](https://github.com/cyboooooorg/map-generator/blob/legacy-final/crates/mapgen/src/giant_clouds.rs) turns
   $T_\text{eff}$ into a class (`Clouds::of`). Classes I to III come from
   cloud decks. The temperature profile is a dry adiabat,
   $T = 1.31\,T_\text{eff}\,P^{2/7}$ with $P$ in bar (1.31 is Jupiter's
   165 K at 1 bar over its $T_\text{eff}$ of 125.6 K). A deck forms where its gas
   reaches saturation: ammonia, ammonium hydrosulphide and water, each with
   the Sun's nitrogen, sulphur and oxygen (Asplund et al. 2009). A deck
   that still reaches the tropopause, taken at 0.085 bar, is a top deck:
   ammonia makes class I (below about 205 K), water class II (to 350 K),
   neither class III (to 900 K). Then IV to 1,500 K and V above, or V above
   900 K when the gravity is under 10 m/s². Near a bound the top deck is
   thin and the palette blends into the next class's, so no bound is a step.
   Each class, and the kind of giant, has its palette of zone, belt, storm
   and polar colours. A cold ice giant gets cyan to deep blue; an ice giant
   of class II or III keeps a tinge of methane (red × 0.85); class V is
   pale.
2. **The jets.** The spin is drawn (9 to 12 hours for a gas giant, 14 to 19
   for an ice giant; a hot giant, or one its star's tides have locked, turns
   once a year). The jets in each hemisphere follow the Rhines count,
   $0.45\sqrt{\Omega R/U}$, between 1 and 8, with an eddy speed $U$ that
   scales with the energy the giant radiates, $F = \sigma T_\text{eff}^4$,
   and with $\beta = 2\Omega/R$:
   $U = U_0\,(F/F_0)^{2/5}\,(\beta/\beta_0)^{-1/5}$. The reference is
   Jupiter's (100 m/s, 14.1 W/m², Li et al. 2018) for a gas giant and an ice giant's
   (300 m/s, a $T_\text{eff}$ of 60 K, Neptune's $\beta$) for an ice giant.
   A hot giant takes 2,000 m/s scaled by $T_\text{eq}/1500$ K.
3. **The bands.** An equatorial zone (±6° to 11° on a gas giant, ±18° to
   28° on an ice giant), then $2J-1$ bands in each hemisphere for $J$
   jets, belts and zones in turn, narrower towards the poles, up to the
   polar regions (58° to 70° on a gas giant, 62° to 74° on an ice giant).
4. **The winds.** The peak wind is set separately from the count, by a
   calibration on the four giants of the Solar System: the Rossby number
   $U/\Omega R$ of a gas giant is
   $0.0119\,(7.485\,\text{W/m}^2/F_\text{int})^{0.5}$ (Jupiter's 150 m/s;
   the app's Saturn analogue gets 410 to 510 m/s), that of an ice giant is
   0.11 (about 290 m/s on Neptune). A giant warm from its star has at least
   $2000\,(T_\text{eq}/1500\,\text{K})^2$ m/s, and no wind in the whole
   profile passes 0.75 times the speed of sound at $T_\text{eff}$ (the
   profile is scaled down when it would). Then:
   - A gas giant gets a jet on every band edge, eastward on the poleward
     edge of a zone, westward on its equatorward edge, each 0.3 to 0.7 of
     the peak and weaker towards the poles, and an eastward equatorial jet
     of 0.9 to 1.2 of the peak.
   - An ice giant with one jet gets Neptune's profile from Voyager 2,
     $u(\varphi) = -398 + 0.188\,\varphi^2 - 1.2\times10^{-5}\varphi^4$ m/s
     (Sromovsky et al. 1993, as tabulated by Fitzpatrick et al. 2014),
     scaled to the peak wind: westward at the equator, eastward beyond
     about 50°. With two or more jets it gets the band-edge jets and a
     westward equatorial jet.
   - A hot giant gets one broad eastward jet at the equator.
5. **Each pixel.** The latitude it samples is shifted by noise stretched
   along the bands, more on the band edges. Storms swirl the bands around
   them. Zones are high and cool, belts low and 6 K warmer at the cloud
   tops. The height difference is proportional to the scale height times
   the log of the ratio of the base pressures of the top deck and the one
   below, relative to Jupiter's.

The jets, trimmed (from `crates/mapgen/src/giant_world.rs`):

```rust
const JUPITER_WIND: f64 = 100.0; // m/s, Jupiter's eddies
const JUPITER_FLUX: f64 = 14.098; // W/m2 radiated
const JET_FACTOR: f64 = 0.45;
const MAX_MACH: f64 = 0.75;

// Eddy speed, from the energy radiated and the spin.
let flux = 5.670_374e-8 * f64::from(effective_k).powi(4);
let beta = 2.0 * omega / radius_m;
let (u0, f0, b0) = match kind {
    GiantKind::Gas => (JUPITER_WIND, JUPITER_FLUX, JUPITER_BETA),
    GiantKind::Ice => (ICE_WIND, ICE_FLUX, ICE_BETA),
};
let eddies = (u0 * (flux / f0).powf(0.4) * (beta / b0).powf(-0.2))
    .clamp(20.0, 3000.0);
let jets = ((JET_FACTOR * (omega * radius_m / eddies).sqrt()).round() as u32)
    .clamp(1, 8);

// Peak wind: a Rossby number, bounded by the speed of sound.
let law = match kind {
    GiantKind::Gas => {
        let flux = 5.670_374e-8 * f64::from(internal_k).powi(4);
        GAS_ROSSBY * (JUPITER_INTERNAL_FLUX / flux).powf(ROSSBY_EXPONENT)
            * omega * radius_m
    }
    GiantKind::Ice => ICE_ROSSBY * omega * radius_m,
};
let ceiling = MAX_MACH * sound_speed(f64::from(effective_k));
law.max(irradiated).min(ceiling).clamp(20.0, 3000.0)
```

With Jupiter's spin and radius the count gives five jets in each
hemisphere, counted as the eastward ones: the wind profile has nine
alternating jets in each hemisphere and one at the equator, 19 in all, close
to Jupiter's "∼20". A Saturn-like giant (95 Earth masses, 9.5 AU) gets five
to seven eastward jets, 19 to 27 in all, like Saturn's "about 20". Neptune's
spin and size give one, sometimes two.

The storms are drawn with the bands. A great spot on 45 % of gas giants
sits in a zone of the southern hemisphere between 12° and 45° of latitude,
chosen at random (the Great Red Spot lies at 17° to 27.5° S). It is up to
29° of longitude long and is shrunk to fit a narrow zone, never under 0.7
of its size, so that it stays the largest storm. Then two to eight white
ovals between 20° and 50°, and a dark spot with bright companion clouds
at 18° to 45° S on half the ice giants. Hot giants get none.

The viewer moves each band with its wind, read from `wind_profile` every
2° of latitude (`giantColour` in
[`shaders.ts`](https://github.com/cyboooooorg/map-generator/blob/main/web/src/lib/viewer/shaders.ts)). The fastest band goes
round in two minutes, the others in proportion. Each storm drifts whole at
the wind of its centre, except the great spot (`world.json` stores its
longitude and latitude in `great_spot_at`, and the viewer takes the storm
nearest to it). It drifts westward at 3.5 % of the fastest band, the ratio
of the real spot's 0.36° a day (Simon et al. 2018) to the 10.4° a day of
Jupiter's 150 m/s. A giant not generated yet is drawn from its
preview ([`previewTexture.ts`](https://github.com/cyboooooorg/map-generator/blob/main/web/src/lib/viewer/previewTexture.ts)):
the zone, belt and polar colours between the band edges the generated giant
will have, in linear colours like the globe's. A system saved before the
edges were stored gets evenly spaced bands.

### The winds and bands of the rewrite

These laws are in `science::giant_winds` (study 117 of the Wiki, issues
#1605, #294 and #295). They replace steps 2 to 4 above, most of whose
numbers had no source.

`map-generator world` lays them on the map of a giant or a mini-Neptune,
which has no ground, as two fields: `wind.zonal`, the wind in m/s (eastward
above zero, seen from the turning interior), and `wind.band` (0 none, 1
belt, 2 zone). Both follow the latitude alone. The temperature $T$ below is
that of a body that reflects nothing, under all its stars.

**A cold gas giant.** Its winds blow down to where hydrogen begins to
conduct, near $10^5$ bar: about 3,000 km on Jupiter and three times more on
Saturn (Kaspi et al. 2020). The law takes that depth as the inverse of the
gravity $GM/a^2$, which gives Saturn 7,120 km, and holds it at 0.16 of the
radius, Saturn's share, the deepest measured:

$$
d = 3000\,\text{km} \times \frac{24.79\,\text{m/s}^2}{g},
\qquad
\cos\varphi_e = 1 - \frac{d}{a}
$$

**In words.** The equatorial jet fills the cylinder that touches the bottom
of the winds, and $\varphi_e$ is the latitude where that cylinder comes
out. A light giant has deep winds and a wide jet.

The speed of that jet is proportional to its depth in simulations (Duer et
al. 2024): 126 m/s for 3,000 km, fitted on Jupiter. It holds between two
peaks at 0.37 of the way to the edge, for both planets have "a similar
double-peaked wind structure about the equator" (Fletcher et al. 2020).
The wind changes sign at the edge. Beyond, jets alternate at the Rhines
scale $\pi(2U/\beta)^{1/2}$, which simulated jets follow within a factor of
two (Lian & Showman 2010), taken between two jets of the same sign: eastward at 0.22 of the
equatorial speed and westward at 0.15. $U$ is the mean of these two speeds.
The equator always blows eastward, as on both planets, though a theory
allows either way for winds as deep as Jupiter's (Duer-Milner et al. 2025).

| | Jupiter, law | Jupiter, measured | Saturn, law | Saturn, measured |
| --- | --- | --- | --- | --- |
| Peaks of the equatorial jet | 126 m/s | 144 and 109 | 299 m/s | 280 and 298 |
| Its edge | 16.7° | 15 to 16° | 28.1° | 28 to 29° |
| Eastward jets, pole to pole | 15 | 13 | 7 | at least 10 |

The equatorial jet counts as one, for all its two peaks. Saturn's speeds are
those of a day of 10 h 33 min 38 s, from the waves in its rings (Mankovich et
al. 2019); the 400 m/s given above are those of the older radio day.

**A cold ice giant.** No law gives its speed. It takes one of the two
measured profiles, times the ratio of the speeds of rotation at the
equator: Uranus's (Sromovsky et al. 2015, -40 m/s at the equator, 260 at
56°) or Neptune's (step 4 above, brought to zero from 75° to the pole,
as Soyuer et al. 2023 do; the straight line is a choice of this project).
The system engine draws which one, once for each planet
(`planet.wind-profile`), at even odds; an asked Uranus or Neptune keeps its
own.

**A hot giant.** One eastward jet, as a heat engine drives it (Koll &
Komacek 2018), with $\eta = 0.2$ and $p = 1$ bar:

$$
U = 1.1\left(2\pi a\,\eta\,\sigma T^4\,\frac{g}{p}\right)^{1/3}
$$

**In words.** The star's heat does work on the air, and the work is lost
over a length as long as the equator. The authors trust it to a factor of
two. For HD 189733b it gives 1,540 m/s, measured at 1,900 (+700, -600). The
jet falls to $1/e$ over the equatorial Rossby radius (26° there), which is
comparable to its half-width (Showman et al. 2015), and a cosine of the
latitude brings it to nothing at the pole.

**Between the two.** The regime changes where the air's radiative time
equals the solar day (Showman et al. 2015):

$$
\tau = \frac{p\,c_p}{4 g \sigma T^3},
\qquad
\text{hot share} = \frac{1}{1 + \tau / \text{solar day}}
$$

Here $p = 0.25$ bar and $c_p = 1.3 \times 10^4$ J/kg/K, the values of
Showman et al. (2015), and the solar day is
$1 / |1/P_\text{spin} - 1/P_\text{year}|$.

**Orders of magnitude.** The hot share is 0.001 for Jupiter, 0.07 for a
Jupiter at 500 K that turns in 10 hours, and 1 for a planet that keeps one
face to its star. Its solar day grows without a jump as it slows, so the
wind has no step at the locking limit.

**The bands.** "Eastward (prograde) jets are observed on the equatorward
side of belts, and westward (retrograde) jets on their poleward sides"
(Fletcher et al. 2020): each band runs from the peak of one jet to the
next, a zone where the wind grows eastward towards the pole, a belt where
it falls. Between the two peaks of the equatorial jet lies the equatorial
zone. The bands are read on the cold wind alone, and a giant whose hot
share is half or more has none: no band was ever observed on a hot giant.

**A mini-Neptune.** It is treated as an ice giant when cold and by the hot
law when hot. This is a guess: no wind of a mini-Neptune was ever measured,
and the simulations of a same planet disagree.

**Calibrations.** No source was found for a law of: the speed of 126 m/s
(the mean of Jupiter's two peaks); the peaks' place, 0.37 (0.44 on Jupiter,
0.31 on Saturn); the shares 0.22 and 0.15 (0.23 and 0.13 on Jupiter without
its jet at 24° N, 0.21 and 0.17 on Saturn); the speed $U$ of the spacing,
and the spacing taken between jets of the same sign; the limit of the depth;
the form of the hot share; the limit of the hot jet at the speed of sound,
beyond which winds can end in shocks; the even odds of the two ice giants'
profiles, for the Solar System has one of each.

**Limits.** The laws give neither the dip of Jupiter's wind at the equator
(69 m/s) nor its lone jet at 24° N, and too few jets on Saturn. The bands of
an ice giant are three broad ones, not the fine pale ones seen. A giant of
10 Jupiter masses gets 13 m/s, an extrapolation. Warm giants (300 to 1,000
K) were never measured, and their simulations have mid-latitude jets that
this mix does not give. Above about 1,400 K the magnetic field should brake
the winds; no law of it was found.

### The clouds and colours of the rewrite

These laws are in `science::giant_clouds` (study 119 of the Wiki, issue #298).
They give the cloud a giant or a mini-Neptune shows and the colour of each
belt and zone. `map-generator world` lays them beside the winds: `cloud.top`,
the cloud (0 a clear air, 1 methane, 2 ammonia, 3 water, 4 haze, 5 deep
silicates, 6 high ones), and `cloud.reflectance.red`, `.green` and `.blue`,
the share of a white light sent back, in linear sRGB. The map of `wind.band`
is drawn in these colours; with `--biome-style schematic`, in brown and cream.

**The temperature.** A giant radiates its starlight, less the 30 % it
reflects, and its own heat $F$:

$$
T_\text{eff}^4 = 0.7\,T_0^4 + \frac{F}{\sigma}
$$

$T_0$ is the temperature of a body that reflects nothing. Below the coldest
level of the air, near 0.1 bar on six thick atmospheres of the Solar System
(Robinson & Catling 2014), the air warms with the pressure $P$, in bar:

$$
T(P) = \max\left(1.31\,T_\text{eff}\,P^{0.306},\ 0.90\,T_\text{eff}\right)
$$

**In words.** Every giant has the same air as the four we know, colder or
warmer. The two factors are the means of the four, whose own values run from
1.21 to 1.42 and from 0.88 to 0.93 (Guillot & Gautier 2014; NASA fact sheets).

**The gases.** The lighter the giant, the more methane it holds, against the
Sun's share (Welbanks et al. 2019, fitted on our four giants):

$$
\log_{10} E = 0.38 - 1.11 \log_{10}\frac{M}{M_J}
$$

This gives 2.4 times the Sun's share to Jupiter, 9 to Saturn, 74 to Uranus and
61 to Neptune.

**The clouds.** A gas makes a cloud where the air holds more of it than its
vapour pressure allows. The base is the deepest such level, and the cloud that
shows is that of the coldest gas that has one. The vapour pressures are those
the climates use for methane, ammonia and water.

| | Law | Published |
| --- | --- | --- |
| Jupiter, ammonia | 0.81 bar | 0.72 to 0.84 bar |
| Saturn, ammonia | 2.8 bar | ammonia |
| Uranus, methane | 1.3 bar | about 1.5 bar |
| Neptune, methane | 1.2 bar | about 1.5 bar |

The published bases are those of Atreya & Wong (2005) and Irwin et al. (2022).
Nothing is fitted on them. With the mass, methane clouds end at 69 to 85 K,
ammonia's at 163 to 188 K and water's at 277 to 325 K, from Jupiter to Uranus.
Sudarsky et al. (2000) put ammonia below about 150 K, water near 250 K and a
clear air above about 350 K.

Past the last of these ices, the temperature $T$ of a body that reflects
nothing, its own heat included, decides. Silicates make the clouds above 950
K, and their signs are the strongest above 1,600 K (Gao et al. 2020). In
between they lie deep, under a dark air. The spectra of Neptune-size planets
are the flattest from 500 to 700 K, a sign of haze or of high clouds (Brande
et al. 2024): a mini-Neptune or an ice giant is hazy there.

**The colours.** Each look has one colour, that of its light under a white
star. 255 is a white sheet.

| Look | Red, green, blue | From |
| --- | --- | --- |
| Jupiter, zones | 197, 201, 191 | measured |
| Jupiter, belts | 178, 168, 148 | measured |
| Saturn, zones | 198, 186, 157 | measured, contrast chosen |
| Saturn, belts | 192, 180, 151 | measured, contrast chosen |
| Uranus | 162, 196, 202 | measured |
| Neptune | 141, 183, 202 | measured |
| Water clouds | 225, 226, 225 | a model |
| Clear and warm | 54, 119, 184 | a model |
| Hot, to 1,600 K | 35, 69, 128 | a cooler model, chosen |
| Hotter | 103, 103, 103 | brightness measured, grey assumed |
| Hazy mini-Neptune | 144, 128, 97 | a guess: Titan's |

The measured colours come from the spectra of the discs (Karkoschka 1994) and,
for Jupiter's bands, from Hubble's maps (OPAL). The models are a grid of
giants around a Sun-like star (Batalha et al. 2018): 2 to 5 au from it for the
water clouds, 0.5 au for the clear air. The hot look is that last giant with
ten times the Sun's metals, near 400 K only. It is chosen because HD 189733b
was seen "deep blue" (Evans et al. 2013), with measures too uncertain to give
a colour. Above 1,600 K the brightness is the median of 26 measured albedos
(Jones et al. 2026).

One look fades into the next over the last tenth of its range of temperatures.
A gas giant goes from Jupiter's colours to Saturn's as its ammonia sinks from
0.81 to 2.8 bar. A colder one keeps Saturn's, even under a methane cloud. An
ice giant or a mini-Neptune keeps the colour of Uranus or of Neptune, with
whose winds it goes, until its ammonia clouds end: the methane that makes it
blue is there with or without a cloud.

**Calibrations.** No law was found for: the factors 1.31 and 0.90 and the
exponent 0.306, taken from Galileo's 166 K at 1 bar and 428 K at 22 bar (both
in Guillot & Gautier 2014); the 30 % reflected, close to the 0.29 to 0.34 of
the four giants; ammonia and water as enriched as methane, and a gas held at
half of the air; the contrast of Saturn's bands; the passage from Jupiter's
colours to Saturn's, and Saturn's kept below; the colour of an ice giant,
which goes with its winds; the fading; the bounds of 950 and 1,600 K, which
Gao et al. (2020) give for the clouds, not for the colours; the dark blue of
the hot look; the grey of silicates; the colour of the haze.

**Limits.** What tints Jupiter's belts is not known well enough to predict it
on another giant. The law of the gases rests on four planets, from Uranus to
Jupiter. Elsewhere it is an extrapolation: it gives a giant of 10 Jupiter
masses less than the Sun's share, and a planet of 5 Earth masses 240 times it.
The water measured on exoplanets does not follow it (Welbanks et al. 2019),
and no law was found for mini-Neptunes. The deeper clouds, hidden, are left
out: ammonium hydrosulphide, hydrogen sulphide, and water near 40 bar on the
ice giants. Hot giants vary far more than the law: Kepler-7b reflects 0.25 of
the light and TrES-2b 0.01 (Jones et al. 2026). Above about 2,300 K, by this
project's estimate, a giant's own glow outshines what it reflects; it is not
counted here.

### The heat of the rewrite

These rules are in `science::giants` and `science::heat` (study 120 of the
Wiki, issue #297). They give the heat a planet with a deep hydrogen envelope
makes itself. Only its clouds read it: the pressure where they form and,
between two cloud classes, their colour.

**A gas giant** starts from the evolution tables of Fortney et al. (2007),
which leave out helium rain. Inside a giant that has cooled enough, helium no
longer mixes with the metallic hydrogen and falls as drops. The fall releases
heat, and the planet cools more slowly. The rewrite puts the numbers of
Fortney & Hubbard (2004) on these tables:

- The rain starts at an age $t_0$ of 0.7 Gyr for 0.15 Jupiter masses, 3.25
  for 1 and 10 for 3. Below 0.15 there is no metallic hydrogen, so no rain.
- Starlight delays $t_0$: by 0.3 Gyr at 10 au from the Sun, by 2 Gyr at 5 au.
- Near a star, a light giant cools to the temperature of the starlight before
  its helium separates, and has no rain: below 0.7 Jupiter masses at 5 au.
- The planet then cools 4.5 times more slowly:

$$
L(t) = L_\text{table}\left(t_0 + \frac{t - t_0}{4.5}\right)
$$

- It never shines more than 2.25 times the tables' value up to 0.3 Jupiter
  masses, nor more than 1.7 times from 0.5.

**In words.** Saturn, light and far from the Sun, has had rain for three
billion years and gives off twice the heat it would have without it: 2.0 W/m²,
as measured (Guillot & Gautier 2014), instead of 0.9. By this rule Jupiter's
starts at 5.1 Gyr, a little after its present age. A hot Jupiter never has
any.

**An ice giant, a hot Neptune or a mini-Neptune** gives off the heat of its
rocky core and that of its envelope, which contracts as it cools. Mordasini
(2020) fits both together, for a core $M_c$ under an envelope $M_e$, in Earth
masses:

$$
\frac{L}{L_\text{Jupiter}} = a_0 + b_1 M_c + b_2 M_c^2 + c_1 M_e + c_2 M_e^2
$$

The five coefficients are given at 14 ages from 0.1 to 10 Gyr. The planet
never gets less than its core alone makes, as `science::heat` computes it.

**In words.** The law gives the real Neptune 0.29 W/m² against 0.43 measured,
and the real Uranus 0.26 against 0.078 (Wang et al. 2025). Nobody knows why
Uranus is so cold. A planet drawn with Uranus's winds and colours, one in
two, therefore gets 0.30 of the law, and the others the whole of it.

**Calibrations** (study 120). Searched and not found: a law or a table of the
luminosity with helium rain, how often a planet is as cold as Uranus, the heat
of a mini-Neptune near its star. Chosen instead: the straight lines between
the published masses and temperatures and past their ends; the 0.30, on Uranus
alone, and its tie to the winds; the law of Mordasini past 20 Earth masses of
core or of envelope, and below 1 of core in proportion to it; both rules held
at the ends of their tables' ages, 10 Gyr at most.

**Limits.** Fortney & Hubbard chose their helium diagram so that Saturn and
Jupiter come out right: Saturn is no proof of the rule. A newer measure gives
Saturn 2.84 W/m² (Wang et al. 2024), which the rule does not reach. Jupiter's
rain has probably started already. The paper's giants have a core of 10 Earth
masses, and are 1,000 to 2,000 km larger with the rain; the rule reads any
core and keeps the tables' radius. Mordasini fits rocky cores, under the
envelopes his own planets grew: an icy core gives more heat. With another
treatment of convection, the rain cools the outside instead of warming it
(Sur et al. 2026).

### The storms of the rewrite

These rules are in `science::giant_storms` (study 121 of the Wiki, issue
#1606). `map-generator world` lays the storms over the clouds: `storm.kind`
gives the storm of each place (0 none, 1 a great spot, 2 a white oval, 3 a
large oval, 4 a great white spot, 5 a hexagon, 6 a polar cyclone, 7 a dark
spot), and `cloud.reflectance.*` the colour of those that have a known one,
shown by the map of `wind.band`.

**Which giant has what.** Jupiter has a great spot, and rings of cyclones
round its poles. Saturn has neither: it has a hexagon round one pole, and a
Great White Spot now and then. No law found says why. A gas giant therefore
takes after one or the other, at even odds, drawn once
(`planet.storm.profile`), with the side of its spots, that of the hexagon
too, and where it is in their cycle. An asked Jupiter or Saturn keeps its
own, as in 2026. No storm was ever seen on a hot giant: one whose star's jet
makes half of its wind or more shows none, whatever it takes after.

**The great spot at a date.** Simon et al. (2018) fitted its size from 1979
to 2017, with $Y$ the year:

$$
\text{length} = 405.0 - 0.1939\,Y \qquad \text{width} = 107.2 - 0.0483\,Y
$$

in degrees of longitude and of latitude. A spot is born 50° long, as the line
gives for 1831, when the present one was first seen. It shrinks along the line
for 214 years, until it is round, and ends. None follows for 118 years, the
one gap on record, from 1713 to 1831 (Sánchez-Lavega et al. 2024). Then the
cycle starts again.

**In words.** Jupiter's spot is 12° long in 2026, against 21° in 1979. By
this rule it ends in 2045, which nobody predicts: it could also settle at a
rounder size.

**Saturn's Great White Spots** broke out in 1876, 1903, 1933, 1960, 1990 and
2010, one every 27 years. The one of 2010 was active for 7 months, the only
duration given (Sánchez-Lavega et al. 2018): the rule takes it for all.

**The ring of cyclones** round a pole lies where the push of the planet's
rotation, towards the pole, balances that of the cyclone on the pole itself,
away from it (Gavriel & Kaspi 2021):

$$
\frac{V}{R^2}\,e^{-(r-R)/2R}\left(\frac{1}{4} - \frac{R}{2r} - \frac{R^2}{r^2}\right) = \frac{2\Omega}{a}\sin\frac{r}{a}
$$

$V$ is the fastest wind of the polar cyclone and $R$ its distance to the
centre, $r$ the distance of the ring to the pole, $a$ the planet's radius and
$\Omega$ its rotation. Two neighbours are at least 5.87 times their own $R$
apart.

| Polar cyclone | $V$, m/s | $R$, km | $R$ of the ring's, km |
| --- | --- | --- | --- |
| Jupiter, north | 80 | 900 | 900 |
| Jupiter, south | 85 | 1,100 | 1,467 |
| Saturn, north | 136 | 1,728 | 1,728 (a choice) |
| Saturn, south | 174 | 2,541 | 2,541 (a choice) |

The law gives where the ring is and how many cyclones fit: 8.5 and 5.6 at
Jupiter's poles, where eight and five are seen, and no ring on Saturn. The
map shows as many as fit. Saturn's north pole is just short of a ring: a
planet 2 % wider, with the same day, gets four cyclones there. The radius the
engine draws for an asked Saturn varies more than that: about one in three
has a ring of 4 or 5, which the real one has not. On a giant whose spots are on
the other side, the two poles are swapped.

**Where the storms lie.** Jets hold the large ovals of Jupiter, so each lies
in the middle of a zone of the [law of the winds](#the-winds-and-bands-of-the-rewrite),
counted from the equatorial jet:

| Storm | On Jupiter | On the map | Length, width |
| --- | --- | --- | --- |
| Great spot | 22° S | first zone, side of the spot | by date |
| Large oval, "BA" | 33° S | second zone, same side | 11.0°, 6.8° |
| Chain of 6 to 9 white ovals | 40.5° S | third zone, same side | 3.6°, 2.7° |
| Lone white oval | 19° N | first zone, other side | 8.9°, 4.6° |

On another giant they are as many times smaller as its first zone is
narrower than Jupiter's, 4.0° by the same law, and never larger. One that has
fewer zones lacks the storms of the missing ones. Saturn's hexagon has its
corners at 74.7° (planetocentric), on any planet. Its Great White Spots circle the planet: each fills
one of the six bands of latitude that the known ones filled, drawn anew.

**Neptune's dark spots.** An ice giant with Neptune's winds gets a new dark
spot every 5 years (4 to 6 in Hsu et al. 2019). Each lasts 1 to 6
years and has the latitude and the size of one of the six known ones (Wong
et al. 2018, 2022; Simon et al. 2019). One shows about half of the time. Uranus and the
mini-Neptunes get none.

**The colours of the storms** are those measured on Jupiter and on Neptune.
On a planet of another colour, they keep their ratio to Jupiter's equatorial
zone or to Neptune's disc:

| Storm | Red, green, blue | Ratio to |
| --- | --- | --- |
| Great spot | 193, 178, 142 | Jupiter's zones, 197, 201, 191 |
| Large oval | 197, 193, 167 | the same |
| White ovals | 201, 204, 192 | the same |
| Dark spot | 140, 172, 187 | Neptune, 141, 183, 202 |

Jupiter's come from Hubble's map of 2015 (OPAL). The air round its ovals was
191, 190, 174 there, darker than the equatorial zone that gives the map its
zones: the white ovals barely show on it. The dark spot is the one of
2018, 10 % darker than its surroundings at 390 nm, 17 % at 467 and 12 % at
547 (Wong et al. 2022). No colour was found for the White Spots, the hexagon
and the polar cyclones: they show in `storm.kind` only.

**Calibrations** (study 121). Searched and not found: how often a giant has a
great spot, a hexagon or a ring; what ends a spot. Chosen instead: the even
odds between Jupiter and Saturn; the end of a spot once round; the gap of 118
years, seen once; the line held outside the years it was fitted on; even odds
between north and south, one side for the hexagon and the White Spots; the
cyclones of a ring on a planet like Saturn, as large as the polar one; the
ovals sized by the zone, no larger than on Jupiter; the width of a chain
oval, drawn round; the hexagon at the same latitude on every planet;
the lives of the dark spots, even in the logarithm; the dark spot no darker
in the red, at 657 nm, where it was not measured; the same contrasts on a
planet of another colour.

**Limits.** The line of 1979 to 2017 is 0.7° too long for 2024 (Simon et al.
2024), and 3 to 7° too long for 1879. The wind and the size of a polar cyclone
are Jupiter's or Saturn's, whatever the planet: no law gives them. The
large oval, the chain and the lone oval are there at every date, though the
real ones have only been known for 20 to 40 years. The storms stay at one longitude: their
drift is not followed. The winds of the map pass through them unchanged.

### Where it departs from the science

*This list is about the legacy app.*

- **The jet count rests on a scaling derived for the app.** The eddy speed
  $U$ comes from an energy balance (a share of the radiated flux feeds the
  eddies, carried at the Rhines scale), not from a published law. It is
  normalised to Jupiter, with an ice-giant reference that is a calibration,
  no source. It gives the counts of Jupiter and Neptune, and a Saturn-like
  giant a count in line with Saturn's. But the count uses an eddy speed
  of about 100 m/s on Jupiter and the peak wind another, 150 m/s, so
  the two are not the one speed $U$ of the formula above.
- **The peak wind is a calibration, not a result.** Showman et al. (2010)
  call the strong winds of Neptune and Saturn, on less energy than
  Jupiter's, not understood, and the app does not explain them: it fits the
  four giants. The Rossby numbers (0.0119 with the internal flux, 0.11 for
  ice giants), the irradiation floor and the 0.75 sound-speed ceiling have
  no source. With Saturn's real internal flux the law would give about
  230 m/s, a third under its winds. Uranus comes out at about 290 m/s
  against 200. A Saturn-like giant's westward flank (-130 to -170 m/s) is
  stronger than the real one.
- **Every ice giant has Neptune's profile.** Uranus's eastward peak is the
  larger and its westward flow weaker; the rewrite gives
  Uranus's own to half of them.
- **Odd corners of the calibration.** A giant that tidal locking stops
  (the rule locks a Jupiter-mass giant at 0.5 AU of a G2V star, which is
  doubtful) loses its Rossby wind and keeps the irradiation floor, a drop
  of several hundred m/s. A super-Jupiter (10 Jupiter masses at 40 AU)
  blows at only 20 to 30 m/s, because its large internal flux gives a tiny
  Rossby number. A hot giant's superrotation, 2,000 m/s scaled by the
  equilibrium temperature, has no source either.
- **The bands are colours, not cloud layers.** Zones and belts are pale and
  dark colours, with cloud tops 0.06 elevation units above or below the deck,
  scaled by the relief of the decks. The decks set the class, the blend of
  colours and the relief, but no cloud is drawn at its depth, nor the thinner
  clouds that let the deeper ones show in the belts. The palettes are chosen
  by eye for each class.
- **The decks are a rough model.** The composition is the Sun's: no
  methane deck on an ice giant, no enrichment, no water near 40 bar. The
  profile is a dry adiabat from a 1-bar temperature fixed at 1.31 times
  $T_\text{eff}$, and the tropopause pressure, 0.085 bar, is a knob set so
  that water leaves at 350 K (the profile puts Jupiter's tropopause at
  81 K, against about 110 K near 140 mbar, Lindal et al. 1981). The
  saturation laws of ammonia and of NH₄SH are not read from the original
  papers: the NH₄SH one is Lewis (1969) as quoted by Li, Ingersoll &
  Oyafuso (2018), extended in a straight line outside 180 to 300 K (a
  range the app chose, not the paper's), and both are checked only by the
  bases they give Jupiter.
  The relief of classes IV and V (0.5) and the 100 K blends are
  calibrations.
- **Class boundaries.** The model puts the end of class I at about 205 K,
  between Sudarsky et al.'s "≲ 150 K" and "~250 K"; class II ends at 350 K
  as they have it. A 300 K giant is white and thinning towards clear, not
  a step.
- **Class V below 1,500 K.** Sudarsky et al. (2000) lower the temperature of
  class V for low gravity but give no number; 900 K is the app's.
- **The methane tinge is a share.** An ice giant of class II or III keeps
  the gas giant palettes with red × 0.85 and green × 0.97, a calibration
  that follows the qualitative sources only (Atreya & Wong 2005; Sudarsky
  et al. 2000).
- **The internal heat is a fit.** The cooling law follows Baraffe et al.
  (2003) for 1 to 10.5 Jupiter masses, so Saturn comes out at 59 K, under
  its real internal heat (helium rain is not modelled), and ice giants keep
  a fixed 40 K, a calibration, against the very different heat of Uranus and
  Neptune.
- **Only the cloud tops.** The app has nothing below them, so the reversal
  Juno sees below 4 to 10 bar never shows. It would matter only in a view of
  the depths, which the app does not have.
- **The Great Red Spot.** It sits in a southern zone, not on a real band,
  and it does not shrink with time (the real one loses 0.19° of longitude a
  year); the viewer has no date. The map's copy of the spot is hidden by a
  hole that still follows the band wind while the spot drifts slowly, so a
  patch of plain band rides along the zone (not checked in a browser). The
  dark spot of an ice giant is not tied to a band either.
- **Band drift is a sight.** The fastest band turns in two minutes; the
  relative speeds are kept, not the true pace. The help text says so.

## Sources

1. Rhines, P. B. 1975, "Waves and turbulence on a beta-plane", *Journal of
   Fluid Mechanics* 69, 417–443,
   [doi:10.1017/S0022112075001504](https://doi.org/10.1017/S0022112075001504).
2. Scott, R. K. & Polvani, L. M. 2007, "Forced-dissipative shallow-water
   turbulence on the sphere and the atmospheric circulation of the giant
   planets", *Journal of the Atmospheric Sciences* 64, 3158–3176,
   [doi:10.1175/JAS4003.1](https://doi.org/10.1175/JAS4003.1).
3. Showman, A. P., Cho, J. Y-K. & Menou, K. 2010, "Atmospheric circulation
   of exoplanets", in Seager, S. (ed.), *Exoplanets*, University of Arizona
   Press, 471–516, preprint
   [arXiv:0911.3170](https://arxiv.org/abs/0911.3170). The jet count
   (eq. 39), the jets and wind speeds of the four giants, the pressures of
   cloud tracking.
4. Ingersoll, A. P. et al. 2004, "Dynamics of Jupiter's atmosphere", in
   Bagenal, F., Dowling, T. E. & McKinnon, W. B. (eds), *Jupiter: The
   Planet, Satellites and Magnetosphere*, Cambridge University Press,
   105–128,
   [CaltechAUTHORS](https://authors.library.caltech.edu/records/8wqax-apm75).
   Belts and zones, the Rhines scale, rising zones and sinking belts, the
   Great Red Spot.
5. Atreya, S. K. & Wong, A. S. 2005, "Coupled clouds and chemistry of the
   giant planets: a case for multiprobes", *Space Science Reviews* 116,
   121–136,
   [doi:10.1007/s11214-005-1951-5](https://doi.org/10.1007/s11214-005-1951-5).
   Cloud bases of Jupiter, Saturn and Neptune; the colour of the ice giants.
6. Sudarsky, D., Burrows, A. & Pinto, P. 2000, "Albedo and reflection
   spectra of extrasolar giant planets", *The Astrophysical Journal* 538,
   885–903, [doi:10.1086/309160](https://doi.org/10.1086/309160), preprint
   [arXiv:astro-ph/9910504](https://arxiv.org/abs/astro-ph/9910504).
7. Fletcher, L. N. et al. 2021, "Jupiter's temperate belt/zone contrasts
   revealed at depth by Juno microwave observations", *Journal of
   Geophysical Research: Planets* 126, e2021JE006858,
   [doi:10.1029/2021JE006858](https://doi.org/10.1029/2021JE006858),
   preprint [arXiv:2110.14620](https://arxiv.org/abs/2110.14620).
8. Irwin, P. G. J. et al. 2024, "Modelling the seasonal cycle of Uranus's
   colour and magnitude, and comparison with Neptune", *Monthly Notices of
   the Royal Astronomical Society* 527, 11521–11538,
   [doi:10.1093/mnras/stad3761](https://doi.org/10.1093/mnras/stad3761).
9. Simon, A. A. et al. 2018, "Historical and contemporary trends in the
   size, drift, and color of Jupiter's Great Red Spot", *The Astronomical
   Journal* 155, 151,
   [doi:10.3847/1538-3881/aaae01](https://doi.org/10.3847/1538-3881/aaae01).
10. Carlson, R. W. et al. 2016, "Chromophores from photolyzed ammonia
    reacting with acetylene: application to Jupiter's Great Red Spot",
    *Icarus* 274, 106–115,
    [doi:10.1016/j.icarus.2016.03.008](https://doi.org/10.1016/j.icarus.2016.03.008).
11. NASA Space Science Data Coordinated Archive, [Jupiter fact
    sheet](https://nssdc.gsfc.nasa.gov/planetary/factsheet/jupiterfact.html)
    and [Neptune fact
    sheet](https://nssdc.gsfc.nasa.gov/planetary/factsheet/neptunefact.html)
    (radii, rotation periods).
12. Li, L. et al. 2018, "Less absorbed solar energy and more internal heat
    for Jupiter", *Nature Communications* 9, 3709,
    [doi:10.1038/s41467-018-06107-2](https://doi.org/10.1038/s41467-018-06107-2).
    Absorbed power 6.613 W/m², internal heat 7.485 W/m².
13. Baraffe, I., Chabrier, G., Barman, T. S., Allard, F. & Hauschildt, P. H.
    2003, "Evolutionary models for cool brown dwarfs and extrasolar giant
    planets. The case of HD 209458", *Astronomy & Astrophysics* 402,
    701–712,
    [doi:10.1051/0004-6361:20030252](https://doi.org/10.1051/0004-6361:20030252),
    preprint [arXiv:astro-ph/0302293](https://arxiv.org/abs/astro-ph/0302293).
    The evolution tables (effective temperature by mass and age).
14. Asplund, M., Grevesse, N., Sauval, A. J. & Scott, P. 2009, "The chemical
    composition of the Sun", *Annual Review of Astronomy and Astrophysics*
    47, 481–522,
    [doi:10.1146/annurev.astro.46.060407.145222](https://doi.org/10.1146/annurev.astro.46.060407.145222).
    Solar nitrogen, oxygen and sulphur for the decks.
15. Lewis, J. S. 1969, "The clouds of Jupiter and the NH₃–H₂O and NH₃–H₂S
    systems", *Icarus* 10, 365–378,
    [doi:10.1016/0019-1035(69)90091-8](https://doi.org/10.1016/0019-1035(69)90091-8).
    Not read (paywalled, no open copy found). The NH₄SH law, $\log_{10} K =
    14.82 - 4705/T$ with $K$ in atm², is quoted from equation 30 of Li, C.,
    Ingersoll, A. P. & Oyafuso, F. 2018, "Moist adiabats with multiple
    condensing species: a new theory with application to giant-planet
    atmospheres", *Journal of the Atmospheric Sciences* 75, 1063–1072,
    [doi:10.1175/JAS-D-17-0257.1](https://doi.org/10.1175/JAS-D-17-0257.1),
    preprint [arXiv:1801.05529](https://arxiv.org/abs/1801.05529), read for
    that equation, which attributes it to Lewis. Neither the temperature
    range of the fit nor the ammonia constants are in that preprint.
16. Fitzpatrick, P. J., de Pater, I., Luszcz-Cook, S., Wong, M. H. & Hammel,
    H. B. 2014, "Dispersion in Neptune's zonal wind velocities from NIR
    Keck AO observations in July 2009", *Astrophysics and Space Science*
    350, 65–88,
    [doi:10.1007/s10509-013-1737-2](https://doi.org/10.1007/s10509-013-1737-2),
    preprint [arXiv:1312.2676](https://arxiv.org/abs/1312.2676). Table 1,
    the Voyager fit of Sromovsky et al. (1993).
17. Soyuer, D., Neuenschwander, B. & Helled, R. 2023, "Zonal winds of
    Uranus and Neptune: gravitational harmonics, dynamic self-gravity,
    shape, and rotation", *The Astronomical Journal* 165, 27,
    [doi:10.3847/1538-3881/aca08d](https://doi.org/10.3847/1538-3881/aca08d),
    preprint [arXiv:2210.17389](https://arxiv.org/abs/2210.17389). Winds
    of up to 200 and 400 m/s on Uranus and Neptune, and Neptune's wind
    brought to zero past 75°.
18. Lindal, G. F. et al. 1981, "The atmosphere of Jupiter: an analysis of
    the Voyager radio occultation measurements", *Journal of Geophysical
    Research* 86, 8721–8727,
    [doi:10.1029/JA086iA10p08721](https://doi.org/10.1029/JA086iA10p08721).
    Read in the abstract: temperature of 165 ± 5 K at 1 bar, and "the
    tropopause, which was detected near the 140-mbar level, had a
    temperature of 110 K".
19. Seiff, A. et al. 1998, "Thermal structure of Jupiter's atmosphere near
    the edge of a 5-μm hot spot in the north equatorial belt", *Journal of
    Geophysical Research: Planets* 103, 22857–22889,
    [doi:10.1029/98JE01766](https://doi.org/10.1029/98JE01766). Read in the
    abstract: the Galileo probe found the tropopause at 260 mbar, with an
    isothermal layer of about 112 K just above it.
20. Kaspi, Y. et al. 2020, "Comparison of the deep atmospheric dynamics of
    Jupiter and Saturn in light of the Juno and Cassini gravity
    measurements", *Space Science Reviews* 216, 84, preprint
    [arXiv:1908.09613](https://arxiv.org/abs/1908.09613). The depth of the
    winds. This source and the next ones were read in part (study 117).
21. Duer, K. et al. 2024, *Geophysical Research Letters* 51,
    [doi:10.1029/2023GL107354](https://doi.org/10.1029/2023GL107354),
    preprint [arXiv:2410.21929](https://arxiv.org/abs/2410.21929). The wind
    against its depth.
22. Duer-Milner, K. et al. 2025, "From gas to ice giants: a unified
    mechanism for equatorial jets", *Science Advances*,
    [doi:10.1126/sciadv.ads8899](https://doi.org/10.1126/sciadv.ads8899),
    preprint [arXiv:2510.08020](https://arxiv.org/abs/2510.08020). Saturn's
    depth as a share of its radius.
23. Fletcher, L. N. et al. 2020, *Space Science Reviews* 216, 30,
    [doi:10.1007/s11214-019-0631-9](https://doi.org/10.1007/s11214-019-0631-9),
    preprint [arXiv:1907.01822](https://arxiv.org/abs/1907.01822). Belts,
    zones and jets of gas giants.
24. Lian, Y. & Showman, A. P. 2010, "Generation of equatorial jets by
    large-scale latent heating on the giant planets", *Icarus*,
    [doi:10.1016/j.icarus.2009.10.006](https://doi.org/10.1016/j.icarus.2009.10.006),
    preprint [arXiv:0910.3065](https://arxiv.org/abs/0910.3065). The spacing
    of the jets.
25. Sromovsky, L. A. et al. 2015, *Icarus* 258, 192,
    [doi:10.1016/j.icarus.2015.05.029](https://doi.org/10.1016/j.icarus.2015.05.029),
    preprint [arXiv:1512.05009](https://arxiv.org/abs/1512.05009). Uranus's
    profile, "Fit 1".
26. Koll, D. D. B. & Komacek, T. D. 2018, *The Astrophysical Journal* 853,
    133, [doi:10.3847/1538-4357/aaa3de](https://doi.org/10.3847/1538-4357/aaa3de),
    preprint [arXiv:1712.07643](https://arxiv.org/abs/1712.07643). The winds
    of hot giants, and the measurement of HD 189733b (Louden & Wheatley
    2015).
27. Showman, A. P., Lewis, N. K. & Fortney, J. J. 2015, preprint
    [arXiv:1411.4731](https://arxiv.org/abs/1411.4731). The radiative time
    against the solar day, and the width of the hot jet.
28. Jupiter's and Saturn's measured profiles: Tollefson, J. et al. 2017,
    *Icarus* 296, 163,
    [doi:10.1016/j.icarus.2017.06.007](https://doi.org/10.1016/j.icarus.2017.06.007),
    and García-Melendo, E. et al. 2011, *Icarus* 215, 62 (its data, not the
    paper), in the frame of a day of 10 h 33 min 38 s: Mankovich, C. et al.
    2019, [doi:10.3847/1538-4357/aaf798](https://doi.org/10.3847/1538-4357/aaf798),
    preprint [arXiv:1805.10286](https://arxiv.org/abs/1805.10286).

29. Guillot, T. & Gautier, D. 2014, "Giant planets", preprint
    [arXiv:1405.3752](https://arxiv.org/abs/1405.3752), Tables 2 and 3. The
    temperatures, the heat and the gases of the four giants. This source and
    the next ones were read in part (study 119).
30. Robinson, T. D. & Catling, D. C. 2014, *Nature Geoscience* 7, 12,
    preprint [arXiv:1312.6859](https://arxiv.org/abs/1312.6859) (abstract).
    The coldest level near 0.1 bar.
31. Welbanks, L. et al. 2019, *The Astrophysical Journal Letters* 887, L20,
    preprint [arXiv:1912.04904](https://arxiv.org/abs/1912.04904). Methane
    against the mass.
32. Irwin, P. G. J. et al. 2022, *Journal of Geophysical Research: Planets*,
    preprint [arXiv:2201.04516](https://arxiv.org/abs/2201.04516). The
    clouds of Uranus and Neptune.
33. Gao, P. et al. 2020, *Nature Astronomy* 4, 951, preprint
    [arXiv:2005.11939](https://arxiv.org/abs/2005.11939). Silicates and
    haze.
34. Brande, J. et al. 2024, preprint
    [arXiv:2310.07714](https://arxiv.org/abs/2310.07714). The haze of
    Neptune-size planets.
35. Karkoschka, E. 1994, *Icarus* 111, 174, [tables of the PDS Atmospheres
    node](https://atmos.nmsu.edu/planetary_datasets/infraredjupiter.txt).
    The spectra of the four giants and of Titan.
36. OPAL, the Hubble maps of the giants,
    [doi:10.17909/T9G593](https://doi.org/10.17909/T9G593), and the CIE 1931
    observer,
    [doi:10.25039/CIE.DS.xvudnb9b](https://doi.org/10.25039/CIE.DS.xvudnb9b).
37. Batalha, N. E. et al. 2018, *The Astrophysical Journal Letters* 856, L34,
    preprint [arXiv:1807.08453](https://arxiv.org/abs/1807.08453), grid
    [doi:10.5281/zenodo.2003949](https://doi.org/10.5281/zenodo.2003949).
    The colours of giants with water clouds and of clear ones.
38. Evans, T. M. et al. 2013, *The Astrophysical Journal Letters* 772, L16,
    preprint [arXiv:1307.3239](https://arxiv.org/abs/1307.3239). The colour
    of HD 189733b.
39. Jones, K. D., Morris, B. M. & Heng, K. 2026, preprint
    [arXiv:2603.02409](https://arxiv.org/abs/2603.02409), Table 1. The
    albedos of hot Jupiters; the median is computed here.
40. Fortney, J. J., Marley, M. S. & Barnes, J. W. 2007, *The Astrophysical
    Journal* 659, 1661,
    [doi:10.1086/512120](https://doi.org/10.1086/512120). The evolution
    tables. This source and the next ones were read in part (study 120).
41. Fortney, J. J. & Hubbard, W. B. 2004, *The Astrophysical Journal* 608,
    1039, preprint
    [arXiv:astro-ph/0402620](https://arxiv.org/abs/astro-ph/0402620). Helium
    rain by mass, age and starlight.
42. Mordasini, C. 2020, *Astronomy & Astrophysics* 638, A52, preprint
    [arXiv:2002.02455](https://arxiv.org/abs/2002.02455), appendix A. The
    luminosity of a planet under a hydrogen envelope.
43. Wang, X. et al. 2025, preprint
    [arXiv:2502.20722](https://arxiv.org/abs/2502.20722). The heat of Uranus.
44. Wang, X. et al. 2024, *Nature Communications* 15, 5045. The heat of
    Saturn.
45. Sur, A. et al. 2026, preprint
    [arXiv:2510.08681](https://arxiv.org/abs/2510.08681). Helium rain and
    convection.
46. Simon, A. et al. 2024, *The Planetary Science Journal* 5, 223,
    [doi:10.3847/PSJ/ad71d1](https://doi.org/10.3847/PSJ/ad71d1). The great
    spot in 2023 and 2024.
47. Sánchez-Lavega, A. et al. 2024, *Geophysical Research Letters* 51,
    preprint [arXiv:2406.13222](https://arxiv.org/abs/2406.13222). The great
    spot since 1665.
48. Sánchez-Lavega, A. et al. 2018, in *Saturn in the 21st Century*, preprint
    [arXiv:1611.07669](https://arxiv.org/abs/1611.07669), table 13.1. The
    Great White Spots.
49. Gavriel, N. & Kaspi, Y. 2021, *Nature Geoscience* 14, 559, preprint
    [arXiv:2110.09422](https://arxiv.org/abs/2110.09422). The rings of
    cyclones.
50. Choi, D. S., Showman, A. P. & Vasavada, A. R. 2010, *Icarus* 207, 359,
    preprint [arXiv:1301.6126](https://arxiv.org/abs/1301.6126). Oval BA.
51. Barrado-Izagirre, N. et al. 2021, *Icarus* 361, 114394, preprint
    [arXiv:2103.13168](https://arxiv.org/abs/2103.13168). The lone oval of
    the north.
52. Rogers, J. H. et al. 2006, *Icarus* 185, 244,
    [doi:10.1016/j.icarus.2006.05.022](https://doi.org/10.1016/j.icarus.2006.05.022),
    and Rogers, J. & Hansen, C. 2024, EPSC2024-378 (abstract). The chain of
    white ovals.
53. Sánchez-Lavega, A. et al. 2014, *Geophysical Research Letters* 41, 1425,
    preprint [arXiv:2402.06371](https://arxiv.org/abs/2402.06371). Saturn's
    hexagon.
54. Hsu, A. I., Wong, M. H. & Simon, A. A. 2019, *The Astronomical Journal*
    157, 152, [doi:10.3847/1538-3881/ab0747](https://doi.org/10.3847/1538-3881/ab0747).
    The rate and the lives of Neptune's dark spots.
55. Wong, M. H. et al. 2018, *The Astronomical Journal* 155, 117,
    [doi:10.3847/1538-3881/aaa6d6](https://doi.org/10.3847/1538-3881/aaa6d6),
    and 2022, *Icarus* 387, 115123,
    [doi:10.1016/j.icarus.2022.115123](https://doi.org/10.1016/j.icarus.2022.115123).
    Their places, sizes and contrasts.
56. Simon, A. A. et al. 2019, *Geophysical Research Letters* 46, 3108,
    [doi:10.1029/2019GL081961](https://doi.org/10.1029/2019GL081961)
    (abstract). The size of the dark spot of 2018.

## See also

- [12-gas-giants (Wiki)](https://github.com/cyboooooorg/map-generator/wiki/12-gas-giants): the study
  behind the app's giant planets and giant worlds.
- [117-giant-winds-and-bands
  (Wiki)](https://github.com/cyboooooorg/map-generator/wiki/117-giant-winds-and-bands):
  the study behind the rewrite's winds and bands.
- [119-giant-clouds-and-colours
  (Wiki)](https://github.com/cyboooooorg/map-generator/wiki/119-giant-clouds-and-colours):
  the study behind the rewrite's clouds and colours.
- [120-internal-heat-of-the-giants
  (Wiki)](https://github.com/cyboooooorg/map-generator/wiki/120-internal-heat-of-the-giants):
  the study behind the rewrite's internal heat.
- [121-storms-and-poles-of-the-giants
  (Wiki)](https://github.com/cyboooooorg/map-generator/wiki/121-storms-and-poles-of-the-giants):
  the study behind the rewrite's storms.
- [Why are giant planets far from their star, and what is a hot
  Jupiter?](giant-planet-placement.md)
- [How far can rings reach?](ring-extent.md) and [Why are ring moons so
  small?](ring-moons.md)
- The README's **giant worlds** and **giants** paragraphs, for the options
  and the data stored in `world.json`.
