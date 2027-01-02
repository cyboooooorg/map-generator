# `system`: the system engine

Computes a system from its birth to its horizon: a hierarchical tree of
orbits, stars with phases, the planets' interiors, atmospheres and global
climate, events. Publishes one timeline per body. Owns the inputs: the
request, the archetype targets, the present date.

## Modules and owners

| Module | Owner | Content |
| --- | --- | --- |
| `inputs` | shared | `Inputs`, `Request`, `SystemRequest`, `BodyRequest` |
| `archetype` | mapgen3, mapgen1 | `ArchetypeId`; placement half (draw; `ocean-world` and `super-earth` cut their insolation band at the host's runaway limit, `Band::BelowRunaway`, #1066, and `super-earth` also raises its low end to the flux at the host's ice line, `Band::Dry`, #1065), composition half (`composition(id)`, read by the planet chain: the values an archetype imposes replace the draws as input leaves; `earth-like`, `mars-like`, `mercury-like` and `venus-like` set their core (the last two stay dry), `ocean-world` and `super-earth` no envelope and their migration flag, `earth-like`, `mars-like` and `venus-like` the volatile factors their backward search starts from and the present air it aims at (`AirTarget`, #1079, Wiki study 74: `planet::chain` scales the factors until the air lands within 1 %, at most three runs, and publishes each target's outcome in `PlanetState::targets`), the eight Solar System planets their body's measured spin (`AskedRotation` in the placement half: a day, or a resonance for `mercury-like`, #1533, #1535), `earth-like` and `ocean-world` their temperate state, `earth-like` its radiogenic abundance, #695, #985; `mini-neptune` only a floor of 0.01 under its envelope draw, still a drawn leaf, #1100; `uranus-like` and `neptune-like` their own measured winds, #1605, `jupiter-like` and `saturn-like` their own storms, #1606; `host_classes` bounds an asked `super-earth`'s host to M, K and G and an asked `hot-neptune`'s to M, K, G and F (#1100); `kept_classes` names the classes an asked archetype must end with: `hot-jupiter` (#701), `hot-neptune` (#1111), `lava-world`, `ocean-world`, `super-earth` (a super-Earth or an ocean world) and `venus-like` (a runaway greenhouse, #1134)) |
| `placement` | shared | `Trial` (with the mass of the host whose tides heat and brake it and whose Roche lobe bounds its escape, that host's radius for a moon, and a moon's heliocentric orbit, `Trial::star_orbit`, which the year, the seasons, the disc's temperature, the impactors and the hot-giant test read), `Placement`, `TrialOutcome`, `Classified`, `Classify`: the seam (the outcome holds plain values, since the chain runs on a scratch trace; `Classified` adds the kept chain, `Placement::chain` carries it to `planet::model`) |
| `draw` | mapgen3 | `draw_with(inputs, trace, classify: impl Classify) -> Drawn`: the star, its system number, the family and one `Placement` per planet; a body request is `BodyRequestNotDrawn` |
| `families` | mapgen3 | `Family`: the five system architectures, untraced engine data carried by `Drawn`; `families::table` holds every count range |
| `spin` | mapgen3 | the primordial spin of a planet (period, obliquity), drawn from its trial seed; `rocky` draws the rocky period (from the formed radius) and obliquity, and `rocky_period` the period alone, for a `model` run without a carried chain; an archetype's asked day (`AskedRotation::Day`, #1533, #1535) replaces the drawn one as an input leaf, and `asked_day` publishes it as it is when a planet born at break-up would still turn at least that fast under its star's tides, the star's tides winning otherwise; an asked resonance (`mercury-like`'s 3:2) is an imposed state; `tidal` brakes it by the primary's tides to the system's age and sets its `SpinState` (synchronous, 3:2, 2:1 drawn by the capture ramps for a despun rocky body; pseudo-synchronous and free for an enveloped one), the spin the planet chain's climate reads and the placement's spin then reuses; a rocky planet with an impact moon goes through `impact` instead |
| `impact` | mapgen3 | a rocky planet's giant-impact moon (#1297): `braked_by_moon` draws it on `derive("moons/impact")` (odds 1/2 up to 1.3 R⊕, none above 1.6 R⊕, massive or light mass ratio, post-impact spin 0.279 to 0.316 of the critical spin), migrates it from 1.3 fluid Roche limits by constant-Q tides over the age (fell, escaped, free or `SpinState::Corotating`), then brakes the spin it left with the star's tides (`spin::tidal`; a planet they despin keeps only a moon under `science::tides::max_moon_mass`); a planet asked with its own day keeps the moon only when a birth spin below break-up and faster than the moon's birth orbit leaves that day (#1533); codes `system.moons.impact-*` ([how many moons](../../docs/science/how-many-moons.md#how-it-computes-a-rocky-planets-impact-moon)) |
| `stand_in` | mapgen3 | `classify`: a provisional classifier for `draw_with` (mass steps, one radius law), compiled for the draw's own tests only: the CLI and the regression tests classify with `planet::Chain` |
| `star` | mapgen3 | `star(...) -> Star`: the asked or drawn host, its values and its interior, traced |
| `planet` | mapgen1 | `group_of`, `Chain`, `ClassRead` (`class_of` and `class_read`, which build it, are compiled for tests only), `KeptChain`, `model`: wired since engine 4; since engine 5 `Chain` classifies the draw in two steps (`group_of` on the circular trial before its climate, then the chain once on the eccentric trial, kept) and `engine::generate_with` runs `model` once on each placement, reusing the carried chain (#771); `draws`, `envelope`, `enveloped`, `interior`, `boil_off`, `heat`, `escape`, `water`, `regime`, `core`, `air`, `bare`, `settled`, `codes`, `sources` (`Received`, each value combined over the stars as one cause node citing every star's: flux, equilibrium temperature, XUV and Balmer fluences, recorded once per trial in `Trial::received` when its sources are set, #1183): `bare::bare` chains a trial in legacy's order from its draws, structure (rocky, mini-Neptune, giant), the boil-off of a mini-Neptune's envelope down to Tang et al. 2024's ceiling, its XUV and Balmer escape and heat to, once the envelope is gone, its water, regime, core and bare air (the radiogenic argon of its mantle included), which runs to the photochemistry (outgassed, no CO₂ from a body whose ice stores it, shoreline, methane photolysis, cold trap, photochemistry); the sibling module `climate` is the climate solver (the body it settles, its albedo, the carbonate thermostat, the state branches, the snowball chance, `rce_loop` for the upper atmosphere's loop, `record` for its causes); since engine 16 `climate` ends with that loop: the radiative-convective equilibrium of `science` sets the surface temperature (`solve_rce_free`, Wiki study 83) and the feedbacks follow it, at most 30 passes, on every settled climate except a body with no air or whose ground lies above its exobase (#1374), a runaway with water, a surface above water's critical point and an unconverged climate; it ends settled, capped, skipped or failed by its reason (`failed-collapse`, `failed-light`, `failed-rce`), any end but settled and skipped restores the climate found before it, and the codes `planet.climate.upper.passes` and `planet.climate.upper.end` record it for every end (each level across a moved tropopause is compared; on a settled end the state is derived again on the loop's climate, the frozen branch keeps the CO₂ of the branch solved, and the boil's verdict reads the column held at its skin, #1326; [radiative transfer](../../docs/science/radiative-transfer.md)) and `settled::settled` chains it after `bare` with the boil loop (a wet planet with no wet balance boils: run again from the forced steam, its leftover condensed again when that run does not boil) and the steam world (a runaway past the steam world line gets a Turbet et al. 2020 steam envelope, `interior::steam_interior`, on which one more pass reads its steam loss and cosmic shoreline, without a climate; the line is read again on the water kept); `life` then gives a planet with liquid water its biosphere (`Lifeless`, `Anoxic`, `Oxidising` or `Modern`, from the planet's own life draw and its age), oxygenates its air and solves the climate a second time on that air, so the surface and the class read the climate under the air life left (no boil verdict in that second solve); `settled` and `life` are reached through `Chain` and `model` (laws, sources and limits: [interiors](../../docs/science/planet-interiors.md), [atmospheres](../../docs/science/planet-atmospheres.md#the-chain-and-the-surface-classes)) |
| `climate` | mapgen1 | the climate solver the planet chain runs (`settled`, `life`), a sibling of `planet` since #1194: of the planet it reads only `planet::Bare`, `planet::Leaf` and `planet::InteriorError`, and it records its causes with its own codes (`climate::codes`: `planet.climate.*`, `planet.surface.liquid`, `planet.surface.ocean-share`, `planet.surface.zonal.*`) |
| `terrain` | mapgen1 | the terrain unit of a planet's surface, its renewal and age, which `planet`'s `state_of` publishes; a sibling of `planet` since #1194, it reads `planet::Bare`, the icy crust's test and the liquid's node (`classify`), the draw's labels and uniform draw, the internal heat flux (`regime`) and the settled climate, with its own codes (`terrain::codes`: `planet.terrain.*`) |
| `impacts` | mapgen1 | the impact flux and crater size against the Moon's, which `planet`'s `state_of` publishes; a sibling of `planet` since #1194, it reads only `placement::Trial` and `planet::InteriorError`, with its own codes (`planet.impacts.*`) |
| `moons` | mapgen3 | the giants' regular moons (#1296) and each rocky planet's impact moon (`of_rocky`, round where `impact` left it, in the planet's equator: inclined by the planet's obliquity to its orbit; never dropped, the chain braked the planet with it), debris moons (`moons/debris`: odds 1/5 without an impact moon, one or two at 2.2 to 4 and 5 to 9 planet radii, $10^{-9}$ to $10^{-7}$ of the planet's mass) and captured moons (`moons/capture`: odds 15 %, one to three of 1 to 30 km, 0.05 to 0.3 of the Hill radius, half retrograde, weighed from their radius at 2.0 g/cm³), a debris moon inclined by the obliquity plus its drawn 0 to 2° tilt (#1297), checked against the reach (0.36 of the Hill radius prograde, 0.5 retrograde past 90° to the planet's orbit, on the apoapsis), the rigid Roche limit, the tidal bound and `k50` spacing (none among captured moons), numbered closest first, drawn by `engine::generate_with` once the planets are modelled (`moons::draw`, into `Drawn::moons`): a gas giant's or hot Jupiter's disc (cavity or open, by mass), an ice giant's or hot Neptune's (impact), its mass ratio, count, weights, dominant moon and 2:1 resonances on the planet's `moons/disc` stream, the orbits on `moons/orbits` (4 to 8 radii, then 2:1 or `U[10, 28]` mutual Hill radii, cut at 0.36 of the Hill radius), less the moons above Barnes & O'Brien's tidal bound (`science::tides::max_moon_mass`, their mass lost); each moon's trial (seed `derive(moon.seed_key())`, the planet's sources, its tides, the disc's ice line, no envelope, no migration) runs the planet chain (`planet::chained_in`), and a synchronous moon publishes obliquity 0 while its seasons read its planet's (`spin::moon_tilt`); an ice giant may also capture a Triton-like moon (`moons/capture`: odds, then 12 to 16 planet radii on a circular orbit, retrograde in two cases of three, last of its moons, dropped past its reach or above the tidal bound), which leaves the regular chain 1/200 of the disc, a first orbit at 2 to 4 planet radii and no moon past a third of the capture's axis, icy whatever the disc (its ice line is 0 au); every giant moon is checked against its own Roche limit; since engine 86 (#1371, `resonance`) the inner moon of a drawn 2:1 pair, and an asked moon whose archetype names its outer partner (Dione, Europa, Ganymede, by mass ratio, not placed), carries the pair's equilibrium heat under the giant's `k2/Q` that migrates its innermost moon in one age (at most 3e-3; Jupiter's when that moon is an asked member of a Laplace chain, #1395), recorded only round a giant with a pair; since engine 122 (#1520) the tides damp a drawn moon's eccentricity over its age, to 0 or to the one its pair's heat asks (`planet/heat.rs`, `planet.orbit.eccentricity-damped`); codes `system.moons.*`, `system.tide.cassini-obliquity` ([how many moons](../../docs/science/how-many-moons.md#how-it-computes-them)) |
| `random` | shared | `uniform`, the number every draw builds on, and the samplers on it (`normal`, `log_uniform`, `rayleigh`, `gamma`, `beta`, `broken_power_law`…), each reading its own stream |
| `marks` | mapgen4 | `marked_dates(mass, metallicity, thresholds) -> Vec<Gyr>`: the marked dates of a star (#1526), the dates of the star's keyframes, beside the present's (a body may be asked at any date of the star's life, not only at these): its ZAMS, each first date at which its bolometric or its XUV luminosity, the XUV or the Balmer-continuum energy it has emitted so far, or its light's distance to the chord at the middle has moved past its share of `Thresholds` since the last one (a scan of 1024 ages, then a bisection), and the end of its main sequence or of the tables; `KEYFRAME_THRESHOLDS` holds the calibrated values, 2 %, 10 %, 0.02 % and 2 % ([At which dates of a star's life is a planet computed?](../../docs/science/keyframes.md)); the draw reads them for the star's timeline (`engine::generate_with`) |
| `sources` | shared | the stars lighting a planet at its orbit (flux, equilibrium temperature, X-ray, XUV, Lyman α and Balmer light); one source for now, the host, whose high-energy history `light` computes once for every planet |
| `engine` | shared | `generate(inputs) -> Vec<Timeline>`: the draw with `planet::Chain`, `model` once per placement (reusing the chain the draw carried), then the giants' moons (`moons`) and one timeline per body (the star first, then the planets closest first, then the moons grouped by planet), a planet's or a moon's with one keyframe at the present and the star's with one per marked date plus the present's (`star_at(drawn, trace, date) -> Keyframe` builds one, #1526); `generate_with(inputs, classify: impl Classify) -> Generated` is the same with the classifier injected and keeps the draw and its trace (`Generated { drawn, trace, timelines }`), for the CLI report and the regression references; `planet_at(drawn, trace, body, date) -> Keyframe` computes one planet at a date other than the present, on demand (#1526): the star at that date (`star::at`, from the ZAMS to the end of its main sequence or of the tables, past the 13.8 Gyr that bound a drawn present), the planet's trial under that light on its kept orbit (`Trial::at`) and the planet chain run once on it (`planet::model_at`, `chain_at`: the composition drawn again with the birth inventories the present's backward search found, the same snowball and life draws, no search, the present's target outcomes), on a copy of the trace; nothing is carried from another date, so a keyframe does not depend on the others asked before it, and `planet_at` at the present gives the present keyframe's values; a moon is refused (#1527) |

`SystemError`, the engine's error type, lives in `src/error.rs`.

## Planet draw

`draw_with` draws the star, then the family on `seed.derive("family")`
(compact, solar-like, hot Jupiter, eccentric giants, sparse, evenly), then
the planets, sorted by distance (`b` the closest). `classify` is a parameter
implementing `Classify` (the planet model's `planet::Chain`, a closure in
tests, which answers both steps and carries no chain), in two steps: `group`
reads a circular trial before its climate (class, radius, mean density; for
a planet with a surface the class is `Rocky`, whose group is all the draw
reads), and `classify` reads the eccentric trial the draw keeps, returning a
`Classified`: the outcome and, for `planet::Chain`, the chain it ran on a
scratch trace, whose nodes the draw adopts (`Trace::adopt`) so
`planet::model` reuses the chain instead of running it again (#771).

- **Slots.** Asked archetypes first, never moved, then the family's slots. A
  moon archetype asks its host giant (`with_moon_hosts`, #1095). Each reads
  its own stream: `trial/<id>` (copy `k` of an asked archetype:
  `trial/<id>/<k>`), `trial/slot-<n>` for family slot `n`. A try proposes a
  mass and an axis, reads the group of a circular trial, draws the
  eccentricity from that group, and checks the star, the Roche floor, the
  spacing to every placed planet and the hot Jupiters' cleared zone; then it
  classifies the eccentric trial, spends the try when the group changed or,
  for an asked archetype that keeps its classes (`kept_classes`), when it
  ends another class (#1111, #1134), and runs the checks again on that
  outcome. 20 tries per slot: a drawn slot stays empty, an asked one fails
  with `NoRoom`. A compact try past 1071 d ends the chain: its slot and the
  later ones stay empty, with no retry. More than 649 planets is
  `TooManyPlanets`, before any allocation.
- **Classifier errors (#1101).** A drawn slot whose circular or
  eccentric read fails at the edge of the planet model's domain
  (`DOMAIN_EDGE` in `draw/place.rs`: `science.giant.out-of-table`,
  `science.envelope.out-of-table`, `system.interior.no-heavy-mass-range`,
  `system.interior.no-envelope`) spends the try and draws again; the try
  is recorded as a `system.draw.failed-try` node, valued by the code and
  caused by the trial's mass, axis and eccentricity, and kept in
  `Drawn::failed_tries` (the CLI's `failed_tries`). Any other error
  fails the system, as every error of an asked slot does. A compact
  system's slope probe follows the same rule: a domain edge leaves the
  masses unscattered and is recorded too, so its two circular trials
  (at the system mass and at the probe mass, both with e = 0) come first
  in `failed_tries`, before any slot's.
- **Streams.** The perihelion longitude draws from `orbit/<trial label>`;
  the body seed is `derive(designation.seed_key())`, a frozen text
  (`MGS 12345 b`) that stays put when `Display` changes, the spin
  `trial_seed.derive("spin")` (the trial seed, as the planet chain, so
  both see one obliquity); the system number comes from
  `derive("designation")`. Adding a draw never shifts another.
- **Constants.** Count ranges and chances live in `families/table.rs`, the
  sourced laws in `families/laws.rs`; each has a `Source:`,
  `Calibration:` or `Definition:`. Orbit laws (Kepler, ice line
  `2.7 au x M / Msun`, Roche floor, mutual Hill spacing, `K50`) are in
  `science::orbit`; the Jupiter to Earth mass ratio that turns a drawn
  giant into Earth masses is `science::constants::EARTH_MASSES_PER_JUPITER_MASS`.
- **Spin.** Rocky: Kokubo & Genda's Gaussian spin vector, drawn in units
  of the break-up rate (the obliquity depends on the seed alone); giants
  (ice giants and mini-Neptunes too, #478): a log-uniform fraction of
  break-up, 0.07 to 0.40; every enveloped planet below the Roche
  break-up, `sqrt(8/27)`; obliquity isotropic, kept. The primary's
  tides then brake it to the system's age (#604, `spin::tidal`, codes
  `system.tide.*`, capture drawn from `derive("spin/capture")`); a
  synchronous planet's climate reads it locked, with no zonal climate.
- **Cause codes** start with `system.draw.` (`system.tide.`: the spin). A
  planet's orbit lies at inclination 0 (`system.draw.coplanar`, until #503).

The sources, the choices that are the draw's own and where it departs from
the science are in [the science page](../../docs/science/system-architectures.md).

## Planet interior

A trial's composition is drawn from the trial seed, each value from its own
sub-seed, uniform in published bounds: core mass fraction 0 to 0.8 (0.156 or 0
for a giant's moon), water log-uniform 1e-5 to 1e-2 in the ice line, uniform 0.1
to 0.67 past it or when migrated (chance 0.1, calibrated), radiogenic abundance
±0.5 dex; at even odds, Uranus's or Neptune's winds (`planet/winds`), Jupiter's
or Saturn's storms. `planet::envelope` draws the hydrogen-helium share by mass
(none under 0.1 M⊕, Lammer et al. 2014 bounds up to 5 M⊕, capped at 0.20 under
30 M⊕, then a giant's heavy-element mass around the Thorngren et al. 2016 fit,
inside the cores of the Fortney et al. 2007 tables).

`planet::interior` dispatches on the envelope. Without one, the layers
are core alloy and mantle (holding a dry planet's water, 0.085 of which
`planet::water` puts at its surface), plus a water world's water layer
(all at its surface) at the trial's equilibrium temperature, integrated at
zero surface pressure with `science::structure`. A mini-Neptune is that
core (mass `(1 - f) M`) plus the Lopez & Fortney 2014 thickness
(`science::envelope`), under one gas layer. The envelope draw
(`planet::envelope`) keeps its bounds and regimes; the laws it reads,
Lammer et al. 2014's envelopes and Thorngren et al. 2016's heavy-element
fit, are in `science::envelope` and `science::giants`. A giant (from 30 M⊕)
takes its radius, core radius and internal luminosity from the Fortney tables
(`science::giants`, no inflation), with a metallic hydrogen layer only
above 50 M⊕ and a core under 25 % of its mass (`science::hydrogen`). A
water world's water beyond the law of `science::water` (355 K) stays an
inventory: the bulk is the condensed planet; `settled` gives a steam world
its steam envelope. The heat is radiogenic (L/LL rock for giants' moons, #1354),
secular and tidal; for giants and envelopes, [their own laws](../../docs/science/gas-giant-bands.md#the-heat-of-the-rewrite).

Every draw and constant carries its `Source:` or `Calibration:`. The laws,
bounds, known jumps and limits are on the page
[What are planets made of?](../../docs/science/planet-interiors.md#where-it-departs-from-the-science).

## The seam

The draw places orbits and produces a `Trial` per candidate body, with
its own seed. Once every orbit is placed and the letters assigned, a
trial becomes a `Placement` (designation, body seed, spin). The planet
model runs on the placement and draws from the trial seed, as `Chain`
does, and so does the spin (one braked spin: the chain's, from the
formed radius, reused by the placement's; a planet without a surface is
braked in the draw). A placement modelled without a carried chain keeps
its obliquity node, and the chain draws the period from the formed
radius as the carried chain does; the state publishes the rotation the
climate read. The orbit's period is the draw's, never recomputed.

Since engine 6 `state_of` publishes the surface's zonal climate
(`Surface::zonal`): the annual balance and ice extent the climate settled
with (`ZonalInputs`), then one seasonal solve
(`science::energy_balance::seasonal::seasonal`) on the placement's orbit
and spin, recorded as `planet.surface.zonal.{diffusion,longwave-slope,
ice-edge,ice-sheet-edge,ice-share,profile}` (the sheets as far as the
water reaches, the profile's ice line for the sea ice) and, on a hazy
body, `insolation`. The trials' and the probes' solves never run them.

Since engine 32, the water records whether liquid water can stand at the
surface, `Water::can_be_liquid` (`planet.water.can-be-liquid`, caused by
the surface pressure): the boiling point exists, at or above water's
triple point (#1011). The world lays no soil and no salt without it.

Since engine 11, over air and a water sea (`water_runs`: a pressure above 0 and
an ocean share above 0, a frozen sea included, below the triple point too, where
the cycle stands for sublimation and deposition), `zonal_of` also solves the
zonal water cycle (`science::energy_balance::moisture`): the Hadley edge and the
evaporation and P - E by band and month, published as `ZonalClimate::water`
(`None` when no band in any month can hold water, `e_s >= p_s` everywhere) and
recorded as `planet.surface.zonal.water{,.hadley-edge,.hadley-edge.clamped,
.hadley-edge.capped,.flux-equator,.surface-light,.efficiency,.available,
.capped,.clamped}`: one `.hadley-edge.clamped` node per input the Hadley law
clamped, `.hadley-edge.capped` when the pole capped it, and on every cycle
`.capped` (whether the evaporation cap scaled E) and `.clamped` (the number of
band-months raised to P = 0). Since engine 19 every cycle also has
`.water.bounded` (the number of band-steps where the ocean's divergence took all
of `A`, bounded at 0), a cause of `.available`. Since engine 22 it also has
`.water.limited` (the number of band-steps where the bulk formula bounded E
below the Penman share), a cause of `.capped`, `.clamped` and the water node.
The flux equator's node holds the annual mean latitude (the trace has no list).

Since engine 21 `state_of` publishes the surface's terrain (`terrain`,
`Surface::terrain`): one unit over the whole surface (two on an icy moon of a
Laplace chain, a tidal episode and an ice lid, the larger share first, #965),
what last renewed each and its age, recorded as
`planet.terrain.{renewal,age,share}`. A liquid cycle under a stagnant lid (air
of 0.01 bar or more over water, hydrocarbons or nitrogen) ages it by Titan's
law; then an ice crust, whatever the silicate regime (since engine 39, #560),
keeps 0.80 to 0.95 of the planet's age (`STAGNANT_AGE_SHARE`) shortened by the
ice lid's share of its internal heat flux; otherwise the regime does: plates at
the ocean floor's mean 64.2 Myr, episodic within Venus's 0.3 to 0.8 Ga, a heat
pipe within Io's 0 to 1 Myr, and a stagnant lid at 0.80 to 0.95 of the planet's
age. With 5 % of water or more, a layer of water and ice tens to hundreds of km
deep covers the silicates, so their plates do not reach the surface; a mobile
ice shell (Europa) renews it through its heat flux, which the ice lid's share
already reads. The crust is ice by the ice world's own test
(`classify::ice_crust`: at least 5 % water and ices, surface water of at least
3 km of global equivalent layer, `classify::ICY_MIN_WATER` and
`ICE_CRUST_MIN_LAYER`, no liquid water at the surface and the surface under
water's melting point; since engine 30, #1006, and for the class too since
engine 35, #1015). Since engine 26 every age but the plates' is drawn within its
range from the body's `planet/terrain` sub-seed (`planet.terrain.draw`, #982); a
liquid cycle's share slides from the stagnant lid's range at 0.01 bar to Titan's
0.2 to 1 at 0.1 bar (`science::surface_age`,
[impact craters](../../docs/science/impact-craters.md#where-it-departs-from-the-science)).
Since engine 130 they also set the albedo of an airless ice crust (`aged_ice`, #560).
Not ported: legacy's volatile ice.

Since engine 24 `state_of` publishes the surface's impacts (`impacts`,
`Surface::impacts`): the impact flux per unit area and the crater size of the
same impactor, both against the Moon's, from the primary's mass, the
semi-major axis, the surface gravity and the radius
(`science::impacts::rates`), recorded as `planet.impacts.{flux,crater-scale}`.
The impactors are the Solar System's (the system's belts and their impact
factor come with T8) and their belt sits at the star's ice line; since engine
133 a moon adds its planet's focusing, from its mass and distance (#977)
([impact craters](../../docs/science/impact-craters.md#where-it-departs-from-the-science)).

Since engine 82 `state_of` publishes the surface's ice shell (`ice_shell`;
its vent cap, `vent_cap`, since 83, C-IS3) and cuts the water layers under it
(C-IS2, [interiors](../../docs/science/planet-interiors.md#the-ice-shell-and-the-ocean-beneath)).

`SystemError` (`error.rs`) is the error type of the engine, `non_exhaustive`;
it wraps `ContractError` and the host errors of `science::stellar`.

## Error codes

`SystemError` and the planet chain's `InteriorError` display a code with
named parameters ([format](../timeline/README.md#error-codes)); a variant
that carries a `ContractError` or a `science` error shows that error's own code.

| Code | Parameters | When |
| --- | --- | --- |
| `system.not-a-number` | `input` (`present`, `host-mass`, `metallicity`, `date`) | An asked input is NaN (`date`: the date of `planet_at`) |
| `system.host-mass-out-of-range` | `mass`, `min`, `max` (M☉), `above=#615` | A host outside the tables |
| `system.metallicity-out-of-range` | `metallicity`, `min`, `max` (dex) | A host metallicity outside the tables |
| `system.present-before-zams` | `present`, `zams` (Gyr) | The present before the host's main sequence |
| `system.present-after-life` | `present`, `end` (Gyr) | The present after the host's life (or 13.8 Gyr) |
| `system.no-room` | `archetype` | An asked archetype does not fit, or no try ended the class it keeps |
| `system.incompatible-host` | `archetype` | An asked archetype's host disagrees with the others |
| `system.unknown-archetype` | `archetype` | An asked archetype is not known |
| `system.asked-moon-lost` | `archetype` | An asked moon cannot last round its host (not a giant, past the reach, inside the Roche limit, above the tidal bound) |
| `system.body-request-not-drawn` | | A single-body request given to the system draw |
| `system.too-many-planets` | `count` | More planets asked than a system holds |
| `system.chain-adopted-twice` | | A kept chain adopted into the trace twice |
| `system.chain-never-adopted` | | A kept chain reached the model unadopted, or `planet_at` on a placement whose classifier kept no chain |
| `system.not-a-planet` | `body` | A body asked at a date (`planet_at`) is not a planet of the draw: the star, a moon (#1527) or no body of the system |
| `system.keyframes.threshold-out-of-range` | `threshold` (`flux`, `xuv`, `chord`, `fluence`) | A keyframe threshold of `marked_dates` is NaN, zero or negative |
| `system.interior.no-heavy-mass-range` | `mass` (M⊕) | A giant with no heavy-element mass its tables and fit share |
| `system.interior.no-envelope` | | A giant whose radius is not above its core's |
| `system.interior.threshold-unbracketed` | `turning` (`covered`, `free`) | An ice threshold's root search finds no finite gap at its first probe, the ice line (no sign change alone returns the last finite probe, not converged) |
| `system.climate.out-of-range` | `quantity`, `value` | A climate solve's `surface-temperature` (also when not above 0 K), `vapour`, moist `plateau` or profile's `annual-balance` coefficient is NaN or infinite, or its air holds more CO₂ than its surface keeps (`co2-saturation`, the value their ratio; Wiki study 85, #1368); the solver stops there (#1247) |

## Versions

- `INPUTS_SCHEMA` versions the shape of the stored `Inputs`. The inputs
  are the only stored truth.
- `ENGINE_VERSION` (each version and why it changed is listed on
  `ENGINE_VERSION` in `src/lib.rs`, the only place that keeps the current
  number) is bumped whenever a timeline or a world could change for the
  same inputs, a cause code included; it invalidates the caches, which
  are never migrated.

## Ports

None yet. A port for the galactic place and birth cluster
(`EnvironmentSource`) is planned with the external events track (T6, #608).

## Dependencies

`timeline`, `science`, `serde`, `rand_chacha` and `rand_core` (the
seeded draws of `planet::draws`, always from a sub-seed of the seed the
caller passes). Never `world`.

The direction of dependencies is checked by `tools/guardrails`
(`mise run test:tier1`). See the [architecture rewrite design](../../docs/superpowers/specs/2026-11-20-architecture-rewrite-design.md),
section Architecture > System engine.

## Star

`star(host_mass, classes, metallicity, present, seed, trace)` takes what
is asked and draws the rest from `seed.derive("star")`, on one ChaCha8
stream, in this order: class, mass, metallicity, date. The class (M, K,
G, F, A, B) is one chance in six each, or evenly among the `classes`
coolest when an asked archetype bounds its host
(`archetype::host_classes`: an asked `super-earth` keeps M, K and G), only
a bucket: the mass is log-uniform inside
the class (`CLASS_BOUNDS`, Pecaut & Mamajek 2013), and the temperature
comes from the stellar models. The metallicity is uniform from -1 to
+0.5 dex; the date uniform from the ZAMS to the end of the main sequence,
capped at 13.8 Gyr. The class is not traced (the trace has no node type
for an index).

A mass or metallicity outside the tables, a date before the ZAMS or after
the main sequence (or 13.8 Gyr) is refused with the matching
`SystemError`; a NaN input is refused with `system.not-a-number`, an
infinite one with the range errors. Nodes: `system.star.{mass, metallicity,
age}` (leaves, `Input` or `Drawn`), `lifetime-end`, `radius`, `luminosity`,
`effective-temperature` and `interior` (derived from the leaves), and per
layer `system.star.layer-N.{outer-radius, mass, material, state,
transport}` (a segment cannot start with a digit). Layers are plasma, in
metres and kilograms (the layer's own mass; a thin surface layer can weigh
0 kg). The laws and sources are in `science::stellar`.
