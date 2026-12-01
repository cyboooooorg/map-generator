# W3 spatial climate: design

Part of the world and catalogue track of slice 1 (#602, roadmap #427).
Parent designs: [world and catalogue](2026-11-21-world-catalogue-design.md)
(lot W3) and [architecture rewrite](2026-11-20-architecture-rewrite-design.md)
(sections Map generator, Timeline). Owner: mapgen2; mapgen1 reviews every
change to `system`, `science::surface` and the timeline contract.
Decided with the user on 2026-11-28.

## Intent

W4 (Köppen-Geiger, surface layers, named biomes) needs, for each cell of
a solid-surface world, a temperature with its seasons and a
precipitation with its seasons. W3 produces them.

The legacy map generator turned light into temperature with a curve
fitted to Earth, and set the seasons, the coast's reach and nearly all
the rain by calibrations without source
([axial tilt](../../science/axial-tilt-climate.md) and
[rain shadows](../../science/rain-shadows.md), "Where it departs from the
science"). Porting it would break the No invented data rule. W3 instead
starts from studies and derives the latitudinal structure physically.

The system engine already makes a latitudinal assumption: its ice line
uses a fixed Earth contrast, `T(x) = T_mean − 42 K (x² − 1/3)`
(`science::surface::cover::ice_line_share`, `ICE_LINE_CONTRAST`, North,
Cahalan & Coakley 1981), whatever the obliquity, pressure or rotation. A
map generator with its own latitudinal model would put its ice somewhere
else than the ice that sets the planet's albedo: two code paths for one
value.

## Goals

- One latitudinal, seasonal temperature profile per planet keyframe,
  computed in the system engine and published in the timeline, from
  which both the planet's albedo (ice share) and the map read.
- On the map: a temperature per cell and per season step, from the
  published profile, land and sea, altitude and continentality.
- Seasonal statistics per cell, the ones Köppen needs (W4): about ten
  fields, not full months (parent design).
- A precipitation per cell with its seasonality (W3b).
- A sea mask on the world, which also fixes the dry-planet ramp (#790).

## Non-goals

- Tidally locked and slow rotators: the contract has no lock flag (the
  engine imposes `locked = false` until #604). Their day-night patterns
  (#322-#325) wait for #604.
- Ice-shell and giant-atmosphere worlds, moons, past keyframes.
- Ocean currents as a dynamic model, hydrology, rivers, erosion.
- Köppen classes, biomes and surface layers (W4).
- A full one-dimensional climate solver ("A1", below).

## Anti-goals

- `world` writes anything back into the system engine, or recomputes the
  zonal profile or the ice line.
- The map's ice edge and the albedo's ice edge differ.
- A number without `Source:`, `Calibration:` or `Definition:`; a
  calibration where data exists.
- Legacy calibrations ported as they are because they "worked".

## Constraints

- Dependencies (`tools/guardrails`): `world` reads only `timeline` and
  `science`; the energy balance model lives in `science` (the law) and
  `system` (its wiring into the climate).
- Cost: since #771 the climate runs once per kept planet on its eccentric
  trial inside the draw (`planet::Chain`), plus two circular probes of
  the compact slope, and the model reuses that chain (mapgen1,
  2026-11-28). An energy balance model inside the albedo fixed point sits
  on that path, several times per planet: it must stay cheap (a few
  latitude bands, a closed form or a short relaxation), and
  `generation-profiler` measures the draw before and after.
- Engine versions: the system change bumps `system::ENGINE_VERSION`
  (5 after #771); the map changes bump `world::ENGINE_VERSION`.
- The timeline contract change is its own step, announced to mapgen1
  and mapgen3 before it is written.

## Approaches

Where the latitudinal profile lives (user's choice: A):

- **A. In the system engine** (chosen). The timeline publishes the
  profile and the ice line; `world` only lays it out. One source of
  truth, and the albedo responds to obliquity. A change of contract and
  of `system`.
- B. In `world`, matched to the engine's mean and to an ice share the
  timeline would export. Rejected: the ice share would force the
  contrast, a half-physical model, and the map would still disagree with
  the albedo wherever the fixed 42 K is wrong.

How far the profile enters the solver (user's choice: A2):

- **A2. Plugged into the current solver** (chosen). The global solver
  keeps the mean. A seasonal diffusive energy balance model, constrained
  to that mean, replaces the fixed contrast in `ice_line_share` and
  `sunlit_cap` inside the existing albedo fixed point (`climate/settle.rs`
  `albedo_fixed_point`). Planet 2d-3's solver and thermostat stay; its
  snowball threshold follows the profile (below).
- A1. The model becomes the solver (zonal energy balance with local
  ice-albedo feedback, the mean follows). Rejected for now: it reopens
  2d-3 (`SNOWBALL_WARM_BAR`, `THAW_STEPS`, the thermostat, the Earth,
  Venus and Titan validations) just merged. It stays possible later in
  track T2 if the study shows A2 is not enough.

Who writes the system change: mapgen2 (user's choice), mapgen1 reviews,
since mapgen1 is on #771.

## The work, in order

1. **Sea mask** (small PR, `world` + `cli` + `adapters`, independent).
   The relief writes a categorical field `relief.sea` (1 where the
   surface is under a liquid, 0 elsewhere): the relief owns the sea level,
   so it owns the mask. All zeros when `ocean_share` is `None` or 0. The
   export picks a dry ramp (no blues) when the world has no sea cell.
   Closes #790. W3 reads the mask for heat capacity and moisture sources.
2. **Studies** (Wiki, then `docs/science` pages with their sources):
   - seasonal energy balance model: diffusion coefficient against
     pressure, rotation and radius; heat capacities of land, mixed-layer
     sea and ice; the ice-edge rule; eccentric seasons (perihelion
     longitude); what it gives for Earth, Mars and high obliquity;
   - spatial temperature: lapse rate (moist and dry, thin air),
     continentality, coastal reach;
   - precipitation: what sets its zonal pattern and global intensity,
     the orographic effect, and how much of legacy's rain can be derived.
   No code before its study (No invented data, science-debt-first).
3. **System PR** (`science`, `system`, `timeline`): the model as a law
   in `science` with its tests against published values; wired into the
   albedo fixed point; the timeline publishes the profile. Bumps
   `system::ENGINE_VERSION`. Tier-2 regression net on the shared
   reference systems; `mise run test:heavy` output in the description.
4. **W3a, temperature** (`world`): per cell and season step, from the
   profile, the sea mask, the relief and continentality; the seasonal
   statistics fields; export ramps.
5. **W3b, precipitation** (system engine, timeline, `world`): after its
   study; separate because that study may take longer, and temperature
   does not wait for it. Study 44 decided that the system engine
   computes the evaporation $E$ and $P - E$ per band and step and the
   timeline publishes them; `world` spreads $P$ over the cells.
   PR 1 (the engine and the timeline: the zonal water cycle, engine
   version 11) and PR 2 (`world`: the precipitation fields, the
   tier-3 census) are done (#798).

Each of 3 to 5 gets its own short plan; steps 1 and 2 can run in
parallel.

## How the model meets the solver (my calls)

- **The solver's mean wins.** The model gives the shape of the profile,
  an anomaly of zero area mean, added to the solver's mean (in a
  diffusive model with outgoing radiation linear in temperature, the
  shape does not depend on the mean, North et al. 1981). With ice the
  shape depends on the ice edge, so the anomaly is solved with the albedo
  of the current iteration's ice edge (the two-mode solution with an ice
  edge, North 1975, not the bare `P₂` form). The radiative damping `B` is
  the solver's own `dOLR/dT` at its mean, not a Budyko constant (one code
  path per value). The ice line is where the profile crosses the ice-edge
  temperature; the ice share feeds the albedo; the fixed point iterates
  as today (mapgen1's review, 2026-11-28).
- **Cost** (mapgen1): the annual-mean shape with an ice edge inside the
  fixed point, re-solved only when the ice edge has moved past a
  tolerance; the seasonal profile solved once, after convergence, for
  publication. Whether a relaxation is needed (land and sea apart, the
  seasons) is the study's to say.
- **Eccentric orbits:** the seasonal insolation, averaged over the
  equal-time steps, equals the orbit-mean flux the solver already uses
  (eccentricity factor, plus tidal heat as the solver counts it). A test
  pins it; "the solver's mean wins" is never a renormalisation hiding a
  mismatch.
- **Synchronous and very slow rotators:** a zonal profile is wrong there
  (substellar against antistellar, not latitude). The study gives a
  validity guard (rotation against orbital period, or a Rossby-radius
  criterion) and what is published past it; until #604 brings the lock
  flag, such planets keep today's behaviour.
- **What changes in the engine's output.** Earth's contrast should come
  out near the 42 K it replaces; the study checks it, and
  `ICE_LINE_TEMPERATURE` (a calibration fitted with 42 K, `cover.rs`
  102-107, study 24 §6) is refitted if not, with its doc comment and the
  study's section. Away from Earth's tilt, pressure and rotation the
  ice share moves: that is the point of A2. The 2d-3 validations (Earth,
  Venus, Titan, snowball thresholds) are re-run, not re-tuned; any that
  moves is shown to the user.
- **The two temperatures derived from the contrast follow the profile**
  (user's decision, 2026-11-29, after mapgen1's review).
  `ICE_COVERED_TEMPERATURE` (`T_ice − C/3`, about 254 K) and
  `ICE_FREE_TEMPERATURE` (`T_ice + 2C/3`, about 296 K), `cover.rs`
  116-128, come from the 42 K too; `settle.rs` uses them for the wet
  solve's warm start (:559) and the frozen branch (:843-851: the
  thermostat's CO₂ at the ice-covered temperature, the snowball threshold
  of 2d-3). They become the planet's own: the means at which its profile
  puts the ice line at the equator and at the pole. The ice line and the
  entry into the frozen branch then always agree; the snowball thresholds
  move for planets whose tilt, air or rotation differ from Earth's.
- **Every planet with a surface gets a profile**, ice or not, dry or
  wet. `sunlit_cap` reads it only when there is ice. Without an
  atmosphere the diffusion goes to zero and the profile is local
  radiative equilibrium; the study gives the limit and any validity
  guard (very slow rotation, very thin air). The profile sits in
  `Surface`, which is already `None` for giants.
- **Land share** in the engine is `1 − ocean_share`, the published value
  the relief's mask is also cut from: the two agree by construction, up
  to the grid's discreteness.
- **Season steps are equal in time** (equal steps of mean anomaly), as
  calendar months are, starting at the northern spring equinox, with the
  perihelion longitude the `Orbit` already carries (a test with
  `e > 0` pins the convention). The profile is computed once, inside the
  planet's chain: since #771 the published planet is the kept eccentric
  trial's chain, which `model` reuses, so no second computation is added
  in `model`. The compact slope's probes run it too (the cost above) and
  their result is dropped.
- **Contract fields are mandatory.** Cached timelines are invalidated by
  the engine version, never migrated (CLAUDE.md).

## What the timeline publishes (my call, to settle in step 3)

On `GlobalClimate` (or a sibling struct of `Surface`), traced, each value
with the cause node of the computation that derives it:

- zonal temperature `T[band][step]` for a fixed number of latitude bands
  (equal in `x = sin φ`, so equal area) and season steps over the orbit,
  over sea and over land separately (their heat capacities differ);
- the ice line (`x_s`, or latitude) and the ice share by area, the
  values the albedo used.

Not published: winds and humidity (the evaporation and $P - E$ of the
water cycle are published too, per band and step: study 44, W3b), and the
diffusion coefficient (an internal of the law, visible in the cause
tree).

## What `world` does (W3a, my calls)

- Each cell's temperature at each season step is the zonal value of its
  latitude (interpolated between bands), over sea or land by the mask,
  cooled with height above the sea by the lapse rate of the study, with
  the land's seasonal swing damped toward the sea's near the coast over
  the study's distance (`stats::distance_to` gives the distance).
- The profile is at the datum (sea level, or the relief's mean on a dry
  world). The map's annual mean, brought back to the datum by the lapse
  rate, is checked against the timeline's global mean (a tier-2
  assertion, within a tolerance the study sets), not forced to it; the
  map's raw mean is lower by the lapse rate times the mean height of the
  land, which is real.
- Sea ice and the zonal ice edge on the map follow the published ice
  line; the map does not choose its own. Ice on land at altitude
  (glaciers, caps on high ground) follows from the cell's own
  temperature, and its layer is W4's (surface layers).
- **Frozen oceans.** Today a snowball's water is published without a
  `SurfaceLiquid` (`science::surface::liquid` returns water only between
  melting and boiling), so its `ocean_share` is `None` and the sea mask
  is empty: the frozen sea would get land's heat capacity. The system PR
  (step 3) publishes the ocean share of a frozen ocean too, so the relief
  cuts its sea level and mask as for a liquid one and W3 puts sea ice
  over it (#794).
- The mask is the authority on what is sea, not the sign of a cached
  height: the height is quantised for storage (a step under a metre) and
  the cell at the sea level may read slightly above 0 once decoded.
- Only water seas for now: `ocean_share` is 0 for hydrocarbons,
  nitrogen and lava (#773), so such worlds are dry on the
  mask and in W3 until the relief reads them.
- The four climate states: Temperate as above; Snowball and Frozen give
  the profile the solver settled (ice-covered); Runaway has no liquid
  and its profile is near uniform, with no special case in `world`
  beyond what the profile says.

## Tests

- Tier 1: the energy balance law against published values (North et
  al. 1981 Earth profile, a high-obliquity case from the study); the
  sea-mask rule on hand-built fields; the spatial rules on hand-built
  profiles.
- Tier 2: the shared reference systems at the 60 km test grid: map mean
  against the timeline's mean, ice edge against the published ice line;
  regression nets on the new timeline fields.
- Tier 3: 15 km worlds of the oracle seeds (seed 15 planet c is the only
  liquid-water planet in seeds 1-40), projections for the user.

## Left to the builder

- The number of latitude bands and season steps (within the cost
  constraint), and the interpolation between bands.
- The exact seasonal statistics fields, within Köppen's needs (parent
  design).
- The names and codes of the new fields and timeline values.
- Whether the land/sea split of the profile is two profiles or one
  profile plus a land swing, as the study suggests.

## Documentation

- New or extended `docs/science` pages from step 2 (the energy balance
  model, spatial temperature, precipitation), each with `## Sources`,
  and the departures sections of
  [axial tilt](../../science/axial-tilt-climate.md) and
  [rain shadows](../../science/rain-shadows.md) updated to what the
  rewrite does.
- `planet-atmospheres.md`, "Ice weighted by sunlight": the 42 K contrast
  replaced by the model.
- The CLI help and README for any new field or ramp of the export.
