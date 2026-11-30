# Seasonal energy balance profile in system (#796) Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use
> superpowers:subagent-driven-development (recommended) or
> superpowers:executing-plans to implement this plan task-by-task. Steps use
> checkbox (`- [ ]`) syntax for tracking.

**Goal:** Replace the fixed 42 K contrast of the albedo fixed point with
each planet's own diffusive energy balance profile (North, Cahalan &
Coakley 1981), make the snowball and ice-free thresholds the planet's
own, and publish a latitude-by-season temperature profile, land and sea
apart, in the timeline.

**Architecture:** The laws go to a new `science::energy_balance` module:
the insolation (daily mean ported from `legacy-final`, Kepler, equal-time
season steps), the annual mode solution with its ice edge and branch
rule, and the seasonal two-column solve in closed form. `system` wires
them in: the climate body derives its co-albedos, its longwave slope `B`
and its diffusion `D` from its own models, the albedo fixed point reads
the ice share from the annual profile, and the seasonal profile is
solved once, in `state_of`, for the published planet only. The planet
chain now draws the rotation period and records the ocean share, which
`spin()` and `state_of` reuse.

**Tech Stack:** Rust, `cargo nextest` tiers (`.config/nextest.toml`),
the `Trace`/`Traced` cause API of `timeline`.

**Spec:** `docs/superpowers/specs/2026-11-28-w3-spatial-climate-design.md`
("How the model meets the solver", "What the timeline publishes",
"Tests"). Science:
[Wiki study 42](https://github.com/cyboooooorg/map-generator/wiki/42-seasonal-energy-balance)
at revision 14fd1a8 (§1, §3–§5, §7, §8, §11, §12) and its reader's page
`docs/science/energy-balance-climate.md`. Issue #796, with mapgen1's
reviews (comments 7261571472 and 7261910302) and the note on equal land
and sea annual means (7262241919). Legacy:
`legacy-final:crates/mapgen/src/climate.rs` l.70–127 (`daily_insolation`,
`declination`, `annual_insolation`) and its tests (l.1466 onwards).

## Decisions

These settle what study 42 §12 left to this plan. "Derived" numbers come
from the study; the tests below re-derive them.

### The model

- **Annual modes: n = 2, 4, 6**, on the exact annual insolation of the
  planet's obliquity (not its `P₂` truncation). Reasons: the `T₄` check
  passes only with them (−3.0 °C against the observed −3.5 °C, study §4),
  and the mode sum is a closed form, so the extra modes cost nothing that
  shows. **`D_E = 0.494 W m⁻² K⁻¹`** (study 42 corrected at Wiki
  86e8844, user's ruling of 2026-11-30), refitted in this truncation by a
  tier-1 test (Task 3) that re-derives it from NCC81's `T₂ = −28.0 °C`;
  the constant holds the fitted value to 3 decimals.
- **Seasonal modes: n = 0 to 6**, every parity (the seasons are
  antisymmetric between the hemispheres; `n = 0` at `k ≠ 0` carries an
  eccentric orbit's global swing).
- **Bands: 36, equal in `x = sin φ`** (18 per hemisphere), ordered south
  to north, published as band means (exact, from the integrals of `Pₙ`).
  The interpolation bound of study 43, `h² |T''| / 8`, is 0.03 K for
  Earth's `T₂` at `h = 1/18` (derived: `T'' = 3 T₂ = 84 K`); the payload is
  36 × 12 × 2 values per planet.
- **D** (`Source:` WK97 eq. 9, written against Earth's own air, study §4):
  `D = D_E (p/p_E)(c_p/c_pE)(m/m_E)⁻²(Ω/Ω_E)⁻²`. `p`, `c_p`, `m` are the
  dry air's (the solver's air at hand without its vapour); `p_E`, `c_pE`,
  `m_E` are the same functions on the model's `EARTH_AIR`, so Earth gets
  `D_E` exactly. `Ω = 2π / P` with `P` the sidereal rotation period drawn
  in the chain; `Ω_E` from Earth's sidereal day, 86 164.0905 s (`Source:`
  IERS Conventions 2010, Table 1.2). An airless body has `D = 0`.
- **Heat capacities** (study §7): land `c_p p / g + C_SOLID`; sea
  `ρ c_w h` with `h = 75 m` plus the air column; ice-covered sea counts as
  land. The capacity steps at the ice edge, so the seasonal solve is a
  Galerkin projection: per column a capacity matrix
  `Cₙₘ = (2n+1)/2 ∫ Pₙ C(x) Pₘ dx` over modes 0–6. At `k = 0` that term
  vanishes, so the annual part of the seasonal solve is exactly the
  fixed point's mode solution (one code path).

### The ice edge

- **B** is a central finite difference of the outgoing flux the balance
  solve at hand uses, `±1 K` about the temperature asked, with the
  relative humidity held: for a planet with air, the emissivity times
  `outgoing_longwave` of `with_vapour(air, T ± 1, water)` (the vapour at
  `RELATIVE_HUMIDITY` of saturation, capped by the water, as
  `wet.rs:23`/`:74` build it); for an airless body, the surface's
  `ε σ T⁴`. A test pins Earth's 1.98 W m⁻² K⁻¹ at 288 K within 0.03
  (the study's value is a secant over 284–290 K; the tolerance is that
  span's curvature). If it misses, stop and report: do not tune `h`.
- **Inside the fixed point** `B`, `D` and the two co-albedos are taken at
  the fixed point's current mean on the current air, every step (the
  mode solution on precomputed tables is cheap; Task 9 profiles the
  rest).
- **For the thresholds, `B` and the co-albedos are taken at the
  threshold itself**: `T_cov` solves `T = turning_min(B(T), a(T))`,
  iterated from `T_ice` until it moves less than `ALBEDO_TOLERANCE_K`
  (the same for `T_free` with the maximum). Then the fixed point at
  `T_cov` sees exactly the edge of the turning point, and the frozen
  branch's entry and the ice line agree, which taking `B` at `T_ice`
  would not give. The iteration stops after `ALBEDO_ITERATIONS` steps.
  If it has not converged by then, it returns its last iterate (a
  threshold is a start point, not a result) and counts the miss in a
  `Thresholds::converged` flag. A test asserts convergence on Earth's
  body, a 75° body and a dry body.
- **Cache.** `ClimateBody` caches `B` and the co-albedos keyed by the
  exact bits of the temperature and the air, as `ColumnCache` does, so a
  repeated temperature costs nothing and the results stay bit-identical.
  The cache matters most in the compact slope's probes, which run the
  fixed point too.
- **Co-albedos** from the body's own albedo model: `1 −` the Bond albedo
  `derived_albedo` gives at the temperature and air asked with no ground
  ice (`Ice::None`), and with the ice the cover allows over the whole
  disc (`Ice::Full`, capped by the water's reach, as `cover` caps it).
  Never NCC81's 0.70/0.38. A test pins Earth's 0.720 and 0.473 at 288 K
  (study §4). The ice is an argument of `underneath` and
  `derived_albedo`, so there is no recursion: `co_albedos` calls them
  with `Ice::None` and `Ice::Full`, and only the fixed point's `derived`
  computes `Ice::Extent` first.
- **Branch rule** (`Definition:`, study §5). Write the ice extent as its
  area share `s`. The mean at which the edge sits at `s` is
  `T₀(s) = T_ice − Σₙ₌₂,₄,₆ Q Hₙ(s) Pₙ(edge(s)) / Lₙ`. The ice extent is
  the root on the branch where more ice means a colder mean
  (`dT₀/dx_s > 0` for a cap). Below that branch's minimum the planet is
  ice-covered (`s = 1`); above its maximum it is ice-free (`s = 0`).
  `ICE_COVERED` and `ICE_FREE` become those turning points, as functions
  of the body and the air (study §5, user's decision of 2026-11-29). For
  Earth with fixed `B = 1.98` and the 288 K co-albedos, the turning points
  are 255.7 K and 292.7 K (derived, modes 2–6). Where an ice-free state
  and a small cap or belt both balance (0.1 K at Earth's cusp, about
  3 K at 90°), the branch rule keeps the ice: a departure (user, 2026-11-30).
- **Cap or belt.** The orientation comes from the ice-free profile (a
  uniform co-albedo): if the pole is colder than the equator, the ice is
  a polar cap pair (`s = 1 − x_s`); otherwise it is an equatorial belt
  (`s = x_b`). That is the case from 54.7° of obliquity, where
  `s₂ = −(5/8) P₂(cos ε)` changes sign (study §10). One extent per
  planet, symmetric in the hemispheres (departure: no cap and belt at
  once).
- **The fixed point at a turning point: no new rule, unless a test asks
  for one** (mapgen1's review of this plan, #796 comment 7264004204). The
  ice share jumps at the minimum (about 81 % to 100 %) and by about 1 %
  at the cusp's maximum, both upward as the planet cools. So the derived
  albedo jumps up as the albedo rises, and the two ends of a bracket
  across the jump push apart. `Bracket::attracts` (`settle.rs:159`)
  drops such a bracket (`settle.rs:687-689`), and the plain step goes on,
  away from the jump, towards the root on the side it started from. Each
  side usually holds a root, and the warm start reaches the stable cap
  first. `cycles = true` comes only from a downward jump (#729). Task 7
  writes the turning-point tests first and runs them on today's
  `albedo_fixed_point`. A rule goes in only if one of them fails, and the
  user decides it.
- **Stability is the coupled system's** (NCC81 `dQ/dx_s > 0`, Cahalan &
  North 1979). The solver's mean also depends on the ice share, so the
  composite fixed point is stable only where
  `|dT_solver/ds| < |dT₀/ds|`. Near the minimum of `T₀(s)`, `dT₀/ds → 0`,
  so the branch rule's roots there are unstable for the fixed point, and
  `probe_root` (`settle.rs:285`) already rejects them. The real
  saddle-node in flux is warmer than `T_cov` and has a smaller cap than
  78 %. `T_cov` and `T_free` stay what the branch rule gives: start
  points and the frozen branch's entry. Task 7 prints Earth's
  saddle-node (its flux, mean and largest stable cap) instead of
  asserting it.
- **`ICE_LINE_TEMPERATURE`** stays at −5 °C while Earth's ice share at
  288 K is within 9.2–11.2 % (a calibration band the user approved; the
  study gives 10.7 % with modes 2–6). If a test finds it outside, refit
  it on 10.2 % (the doc comment, the page's calibration section) and
  show the user before going on.
- **ν = 0.97 W m⁻² K⁻¹** (`Calibration:`, study §7, refitted with
  ice-covered sea as land, the step at `x_s`; user's ruling 2026-11-30),
  in NCC81's form,
  multiplied by each column's share so a missing column is a limit, not
  a division by zero:
  `f_L(Lₙ + i k ω C_L) T_L + ν (T_L − T_W) = f_L Q Ĥ` and the same for
  the sea. With `f_W = 0` the sea column equals the land's, and the
  reverse for a water world.

### The seasons

- **Steps.** `K` internal steps, equal in mean anomaly, the first
  starting at the northern spring equinox. The perihelion longitude of
  `Orbit` is measured from that equinox (`Definition:`, Vladilo et al.
  2013 eq. A25–A26; the draw makes it uniform, so the convention changes
  nothing drawn). Each step's light is its exact time mean, not the
  midpoint value. Since `dM = (r/a)² dν / √(1 − e²)` (Kepler's second
  law), the mean of `(a/r)²` over a step is
  `Δν / (ΔM √(1 − e²))` (derived). The steps then sum to the orbit mean
  exactly, at any `e` and any `K`. The step's declination is taken at the
  middle of its `Δν`. `K` sets only the seasonal resolution: the
  smallest `12 · 2ʲ` (j = 0 to 6) whose midpoint mean of `(a/r)²` is
  within `2 × 10⁻⁵` of `1/√(1 − e²)`, which gives 12 up to e = 0.3, 48
  at e = 0.5 and 96 at e = 0.7 (study §8 table). It is capped at 768.
  Beyond the cap, e ≳ 0.95, which the half-Gaussian draw of small planets
  (`families/laws.rs:386`, σ = 0.32) reaches for about 0.3 % of them,
  the perihelion passage is resolved more coarsely. That is a departure
  listed on the page, never an error. The published profile has 12
  steps, each the mean of `K/12` consecutive internal steps (equal time,
  so the annual mean holds).
- **Several stars.** Every source the climate reads rides the planet's
  orbit (`system/src/sources.rs:44-60`: one orbit-mean flux per star at
  the planet's `a` and `e`), so each one's step flux is its circular flux
  times `(a/r)²`. The step-mean test is summed over two sources. Tidal
  heat is uniform: it enters the solver's mean only, not the shape.
- **Which solve publishes it** (mapgen1 §1.3, §1.4). Only `state_of` runs
  the seasonal solve, on the published chain's final climate. The trial
  solves inside the chain and the compact slope's probes
  (`draw/place.rs:484-514`) run only the annual shape inside the fixed
  point, so they never pay for the seasons.

### The contract with engine 5 (mapgen1, study §12)

- **Rotation period in the chain.** The chain draws the rocky spin
  (period and obliquity, from the same stream as today) from the trial
  seed, with the **formed body's radius**, the one the climate reads
  (`ClimateInputs.radius`). `spin()` reuses both nodes for a planet with
  a surface. A steam world's published period then changes: it was drawn
  from the inflated final radius. The engine version bump covers it;
  Task 1 prints the reference planets whose period moves.
- **Ocean share in the chain.** It is recorded once with the published
  climate, for a water ocean liquid or frozen (#794: a snowball keeps its
  sea). `state_of` reuses that node for `SurfaceLiquid.ocean_share`, and
  publishes it on `Water.ocean_share` for a frozen sea too. The relief
  goes on reading `liquid.ocean_share`; moving it to the frozen sea is
  W3a's (#797), and #794 gets a `Refs`.
- **Locked rotators** keep today's 42 K path (`ice_line_share`,
  `locked_sunlit_ice`, the constant thresholds) and publish no zonal
  climate (`Surface.zonal = None`) until #604. Today `locked` is always
  `false`.

### What the timeline publishes

On `Surface`, `zonal: Option<ZonalClimate>` (`None` for a locked
rotator; a giant has no `Surface`):

```rust
pub struct ZonalClimate {
    /// The ice extent the albedo used (planet.surface.zonal.ice-edge).
    pub ice_edge: Traced<IceEdge>,
    /// Its area share (planet.surface.zonal.ice-share).
    pub ice_share: Traced<Fraction>,
    /// Temperature per band and season step (planet.surface.zonal.profile).
    pub profile: Traced<SeasonalProfile>,
}
pub enum IceEdge { None, Cap { x: f64 }, Belt { x: f64 }, Global }
pub struct SeasonalProfile {
    land: Vec<[Kelvin; SEASON_STEPS]>,
    sea: Vec<[Kelvin; SEASON_STEPS]>,
}
pub const ZONAL_BANDS: usize = 36;
pub const SEASON_STEPS: usize = 12;
```

`SeasonalProfile` checks `ZONAL_BANDS` rows on deserialisation
(`serde(try_from)`, as `StellarSources` does), and gives
`land(band, step)` and `sea(band, step)`. The diffusion `D` and the slope
`B` are cause nodes (`planet.surface.zonal.diffusion`,
`planet.surface.zonal.longwave-slope`), not fields. Profile parents: the
surface temperature, `D`, `B`, the ice edge, the ocean share, the
rotation period, the obliquity, the orbit's eccentricity and perihelion
longitude, the fluxes. The fields are mandatory, with no migration.
**`system::ENGINE_VERSION` goes from 5 to 6.**

### Tier-2 assertion asked by mapgen1

On every reference planet with a zonal climate, for each band the
12-step mean of land equals that of sea to 10⁻⁶ K. It holds by
construction only while three things stay true, and the test names them
in its doc comment: one co-albedo per band shared by both columns, no
non-linear term of a single column (no sea floor, no seasonal ice or
snow), and equal-time steps.

## Global Constraints

- Crate directions (`tools/guardrails`): laws in `science`, wiring in
  `system`, the contract in `timeline`; `world` unchanged.
- Every number in `science` has a doc comment starting `Source:`,
  `Calibration:` or `Definition:`. A solver numeric (quadrature nodes,
  table size, step tolerance, Kepler tolerance) is a `Definition:`.
- Calibrations of this PR: `D_E`, ν, the 75 m mixed layer, `C_SOLID`
  (≈ 1 × 10⁶ J m⁻² K⁻¹, Vladilo et al. 2013 eq. A2), and
  `ICE_LINE_TEMPERATURE` only if refitted. Each gets a line under its own
  heading in the PR description.
- Physics is ported, not rewritten: `daily_insolation` and `declination`
  come from `legacy-final` with their tests; every new law cites study
  42's source equation.
- If a constant (seawater density and heat capacity) is not in `science`
  with a source and `docs/science/` does not give one, stop and study
  first (CLAUDE.md "No invented data").
- No test generates a system outside `crates/regression` or tier 3.
- `mise run ci` before the PR; `mise run test:heavy` output in the PR
  description; `generation-profiler` before and after.

## Review Focus

1. **A planet whose mean sits near a turning point** (near 256.9 K for
   Earth-like air): it must settle on the side it started from, never
   report `cycles`, and keep only stable roots. Task 7 tests this on
   today's fixed point first, with a constructed map and a flux sweep on
   Earth's body.
2. **High obliquity (54.7° to 90°)**: the ice is a belt, `sunlit` is the
   belt's share of light, and the thresholds still order
   `T_cov < T_ice < T_free`. Task 3 covers the law and Task 6 the body at
   75°.
3. **Dry, airless and water-world planets**: `f_W = 0` or `1`, `D = 0`,
   equal co-albedos (no ice possible). They give a finite profile with no
   NaN, and an airless body gives local radiative equilibrium. Task 4
   covers the law and Task 8 the tier-2 planets.
4. **Very eccentric orbits** (e = 0.9 and 0.97) and two stars: the step
   count rule and its cap, the exact step-mean sum, and the perihelion
   convention. Task 2.
5. **The frozen branch with swapped CO₂**: `frozen_at` must start at
   the threshold of the swapped air, not of the inventory air. Task 7
   asserts that the two differ for a 1-bar CO₂ swap and that the start
   uses the swapped one.

---

### Task 1: The rotation period and the ocean share in the chain

**Files:**

- Modify: `crates/system/src/spin.rs:84-170` (`spin`, `rocky_draw`,
  `obliquity`)
- Modify: `crates/system/src/planet/chain.rs` (`chain_with` ~l.110-140,
  `state_of` l.170, `liquid` l.233-252)
- Modify: `crates/system/src/planet/climate/mod.rs:205-260` (`Rotation`,
  `ClimateInputs`)
- Modify: `crates/system/src/planet/climate/record.rs:471` (`sea_share`)
- Modify: `crates/system/src/draw/mod.rs:79`,
  `crates/system/src/planet/mod.rs` (`KeptChain`)
- Modify: `crates/timeline/src/planet.rs` (`Water`)
- Test: the spin module's tests, `crates/regression/tests/planets.rs`

**Interfaces:**

- Produces:
  - `spin::rocky(archetype: Option<&ArchetypePlacement>, seed: Seed,
    mass: &Traced<EarthMass>, radius: EarthRadius, trace: &mut Trace)
    -> Result<RockySpin, SystemError>`, with
    `RockySpin { rotation_period: Traced<Day>, obliquity: Traced<Degree> }`;
  - `spin(class, mass, radius, archetype, seed, rocky: Option<RockySpin>,
    trace)`, which returns the given nodes for a non-giant, as it does for
    the obliquity today;
  - `Rotation` gains `period: Traced<Day>`, and `ClimateInputs` gains
    `rotation_period: Second`;
  - `KeptChain::spin() -> Option<RockySpin>` replaces
    `KeptChain::obliquity`;
  - `timeline::Water` gains `ocean_share: Option<Traced<Fraction>>`;
  - `sea_share(water, liquid, frozen: bool, trace)` records for liquid
    water or a frozen water sea.

- [ ] **Step 1: Write the failing tests.**
  - `the_chain_draws_the_rotation_once`: on a tier-2 reference planet with
    a surface, the cause graph holds exactly one
    `system.draw.rotation-period` node for that planet, and
    `placement.spin.rotation_period` is it;
  - `a_frozen_sea_keeps_its_ocean_share`: a constructed `Water` in a
    frozen state gives `Some` share, equal to
    `ocean_fraction(inventory / OCEAN_MASS)`.
- [ ] **Step 2: Run them.**
  `cargo nextest run -p system -p regression rotation_once frozen_sea`.
  Expected: FAIL. Today the rotation is recorded in `draw/mod.rs:79` from
  the final radius, and a frozen sea has `None`.
- [ ] **Step 3: Implement.** Move the break-up fraction draw into
  `spin::rocky`, keeping the stream order of `rocky_draw` (fraction, then
  obliquity), so the obliquity drawn stays bit-identical. The chain
  (`Spun::Trial`) calls `rocky` with the formed radius; `Spun::Placed`
  reads both nodes from the placement. Record the ocean share once, after
  the published climate in the chain, carry it in `Chained`, and have
  `state_of` and `liquid` reuse the node.
- [ ] **Step 4: Run the tests and the tier-2 suite.**
  `cargo nextest run -p system -p regression`. Expected: the new tests
  pass. Golden digests move only where the period moved (steam worlds).
  Print the designations whose period changed, for the user, and do not
  update `EXPECTED` until Task 8.
- [ ] **Step 5: Commit**
  `feat(system): draw the rotation period and record the ocean share in
  the chain` (body: the steam-world period now comes from the formed
  radius; footers `Refs: #796`, `Refs: #794`).

### Task 2: Insolation by latitude and season in science

**Files:**

- Create: `crates/science/src/energy_balance/mod.rs`, `insolation.rs`,
  `insolation_tests.rs`
- Modify: `crates/science/src/lib.rs` (the module),
  `crates/science/src/units.rs` (`WattPerSquareMetreKelvin` "W/m2/K",
  `JoulePerSquareMetreKelvin` "J/m2/K")

**Interfaces:**

- Produces:
  - `daily_insolation(latitude: Radian, declination: Radian) -> f64`,
    relative to `S₀/4`, ported from legacy;
  - `declination(obliquity: Radian, longitude: Radian) -> Radian`, ported;
  - `eccentric_anomaly(mean: Radian, e: Fraction) -> Radian` (Newton,
    `Definition:` tolerance 1e-12);
  - `true_anomaly(eccentric: Radian, e: Fraction) -> Radian` (Vladilo
    A27);
  - `AnnualInsolation::new(obliquity: Radian)`: the exact annual mean
    `S(x)` relative to 1, tabulated once per body, with
    `fn at(&self, x: f64) -> f64` and
    `fn moment(&self, n: usize, from: f64, to: f64) -> f64`
    (`∫ Pₙ S dx`, from cumulative tables, `Definition:` 257 nodes);
  - `Seasons::new(obliquity, e: Fraction, perihelion: Radian) -> Seasons`
    (infallible), with `fn steps(&self) -> usize` (the `K` rule, capped
    at 768), `fn distance_factor(&self, k) -> f64` (the step's exact time
    mean of `(a/r)²`, `Δν / (ΔM √(1 − e²))`) and
    `fn declination(&self, k) -> Radian` (at the middle of the step's
    `Δν`);
  - `legendre(n: usize, x: f64) -> f64` and
    `legendre_integral(n, from, to) -> f64` (closed form,
    `(Pₙ₊₁ − Pₙ₋₁)/(2n+1)`).

- [ ] **Step 1: Port the legacy tests and write the new ones** in
  `insolation_tests.rs`:
  - legacy `annual_insolation_is_the_exact_mean_of_the_daily_one`, and
    the June-solstice pole value 1.59 (legacy l.1466–1510);
  - `the_annual_p2_moment_is_ward_s`: `5 · moment(2, 0, 1)` equals
    `−(5/8) P₂(cos ε)` to 1e-5 at ε = 0°, 23.44°, 54.7° and 90°;
  - `earth_seasonal_p1_is_ncc81_s`: the first harmonic of the `P₁` moment
    of the daily insolation over 12 circular steps at 23.44° is
    0.796 ± 0.002 (NCC81, study §7);
  - `step_count_follows_eccentricity`: `steps()` is 12, 12, 48 and 96 at
    e = 0, 0.3, 0.5 and 0.7, at most 768 at e = 0.9, and exactly 768 at
    e = 0.97 (the cap, no error);
  - `steps_mean_to_the_orbit_mean_over_two_stars`: with fluxes 0.7 and
    0.3 at e = 0.5, 0.9 and 0.97 and λ_P = 1 rad,
    `Σ_sources Σ_k flux · distance_factor(k) / K` equals
    `Σ flux / √(1 − e²)` within 1e-12 relative (the exact step means);
  - `perihelion_convention`: at e = 0.3 and λ_P = 90°, the step of
    largest `distance_factor` holds the northern summer solstice
    (declination near +ε); at λ_P = 0 it is next to step 0, the spring
    equinox.
- [ ] **Step 2: Run.**
  `cargo nextest run -p science energy_balance::insolation`.
  Expected: FAIL (the module is missing).
- [ ] **Step 3: Implement**, each law with its `Source:`: Nadeau &
  McGehee 2021 eq. 45–47 for the daily mean, Vladilo et al. 2013
  eq. A23–A29 for the seasons. Band means of `S` use composite
  Gauss–Legendre (`Definition:` 16 nodes, Abramowitz & Stegun
  Table 25.4, unless `science` already has a table), with breakpoints at
  the polar circles (`±cos ε`, `±cos δ`).
- [ ] **Step 4: Run** the same command, then
  `cargo nextest run -p guardrails` (the doc-comment check).
  Expected: PASS.
- [ ] **Step 5: Commit**
  `feat(science): add insolation by latitude and equal-time season steps`.

### Task 3: The annual profile, its ice edge and its turning points

**Files:**

- Create: `crates/science/src/energy_balance/annual.rs`,
  `annual_tests.rs`, `diffusion.rs`
- Modify: `crates/science/src/radiation/gases.rs` and
  `column.rs:329-370`: expose `PartialPressures::molar_mass(&self) -> f64`
  (kg/mol) and `PartialPressures::dry_heat_capacity(&self) -> f64`
  (J kg⁻¹ K⁻¹), the formulas of `Level::molar_mass_kg` and `DryAir::of`,
  which now call them with no change to any value (the column tests stay
  bit-exact)

**Interfaces:**

- Consumes: `AnnualInsolation` (Task 2).
- Produces:
  - `diffusion(air: &PartialPressures, rotation: Second)
    -> WattPerSquareMetreKelvin` (WK97 against `EARTH_AIR`), with the
    constants `D_E` and `EARTH_SIDEREAL_DAY`;
  - `Annual { q: WattPerSquareMetre, b: WattPerSquareMetreKelvin,
    d: WattPerSquareMetreKelvin, free: Fraction, ice: Fraction }`, the two
    co-albedos;
  - `Annual::shape(&self, s: Fraction, x: f64, ins: &AnnualInsolation)
    -> Kelvin`, the anomaly over modes 2–6;
  - `Annual::mean_at(&self, s, ins) -> Kelvin`, `T₀(s)`;
  - `Annual::branch(&self, ins) -> Branch`, with
    `Branch { covered: (Fraction, Kelvin), free: (Fraction, Kelvin),
    orientation: Orientation }` and `Orientation { Cap, Belt }`;
  - `Annual::extent(&self, mean: Kelvin, ins) -> IceExtent`, with
    `IceExtent { share: Fraction, sunlit: Fraction, edge: Edge }` and
    `Edge { None, Cap(f64), Belt(f64), Global }`. `sunlit` is the ice's
    share of the annual light, `∫_ice S dx`.

- [ ] **Step 1: Write the failing tests** in `annual_tests.rs`, on
  Earth's law inputs (`Q = 340.25`, `B = 1.98`, co-albedos 0.720 and
  0.473, `T_ice = 268.15 K`):
  - `d_e_is_fitted_on_ncc81_t2`: solving `T₂(D) = −28.0 K` at a 288 K
    mean, with the edge self-consistent, gives `D` within 0.001 of 0.4937,
    and `D_E` equals that fit within 5e-4;
  - `earth_t4_is_a_check`: `T₄` at that edge is −3.0 ± 0.15 K (observed
    −3.5, NCC81 p. 97);
  - `earth_edge_and_turning_points`: at 288 K the cap edge is
    `x_s = 0.893` ± 0.003; the turning points are 255.70 ± 0.05 K at
    `x_s = 0.192` ± 0.005 and 292.71 ± 0.05 K at `x_s = 0.991` ± 0.003
    (study §5 table, modes 2–6);
  - `the_branch_rule_picks_the_stable_root`: at 258 K, between the
    minimum and `T₀(0) = 260.6 K`, where two roots exist, `extent`
    returns the one with `x_s` above 0.192, and `dT₀/dx_s > 0` there
    (finite difference);
  - `outside_the_branch`: below 255.70 K the share is 1 (`Edge::Global`);
    above 292.71 K it is 0;
  - `one_stable_branch_at_every_tilt`: for ε = 0° to 90° in steps of 5°,
    `T₀(s)` has one increasing segment between its minimum and its
    maximum. If not, stop and report: the rule needs more than this plan;
  - `belts_past_54_7`: at ε = 75° the orientation is `Belt` and the ice
    sits at the equator;
  - `rose_2017_ice_free_thresholds`: in Rose et al. 2017's nondimensional
    form (eq. 21, δ = 0.31), an ice-free state exists for `q ≥ 1.2` at
    23.5° and `q ≥ 1.06` at 90°, to 0.02. Eq. 21 is the existence of the
    ice-free state (the coldest latitude at `T_ice` with no ice), not the
    branch maximum, which sits higher at 90° (1.084: the coexistence
    band, a departure); Read eq. 21 and its parameters
    (study 42 cites p. 8). If our step-albedo model cannot be put in
    their form, stop and report rather than adapt the test;
  - `mars_diffusion`: `diffusion` of 6 mbar of CO₂ (`c_p ≈ 0.84`,
    `m = 44`, Mars's sidereal day) is `0.0023 D_E` ± 10 % (study §9);
  - `earth_gets_d_e`: `diffusion(EARTH_AIR, EARTH_SIDEREAL_DAY)` equals
    `D_E` to 1e-12;
  - `airless_is_local_balance`: with `D = 0` each mode is `Q Hₙ / B`.
- [ ] **Step 2: Run.**
  `cargo nextest run -p science energy_balance::annual`. Expected: FAIL.
- [ ] **Step 3: Implement** NCC81 eqs. 28–31 and 37 as study 42 §1 and
  §5 write them, with
  `Hₙ(s) = (2n+1)[a_i M_n(ice) + a_f M_n(free)]` from
  `AnnualInsolation::moment`. The branch is scanned on a `Definition:`
  grid of 64 edges and refined by bisection; the root is a bisection on
  the increasing segment. Doc comments: `D_E` gets `Calibration:` (study
  §4, the page's section), WK97 gets `Source:`, the branch rule gets
  `Definition:`.
- [ ] **Step 4: Run** the same command, then
  `cargo nextest run -p science` (the column tests must not change).
  Expected: PASS.
- [ ] **Step 5: Commit**
  `feat(science): solve the annual energy balance profile and its ice
  edge`.

### Task 4: The seasonal two-column solve

**Files:**

- Create: `crates/science/src/energy_balance/seasonal.rs`,
  `seasonal_tests.rs`

**Interfaces:**

- Consumes: `Annual`, `IceExtent`, `Seasons`, `legendre_integral`
  (Tasks 2 and 3).
- Produces:
  - `Columns { land: JoulePerSquareMetreKelvin,
    sea: JoulePerSquareMetreKelvin }`, built by
    `Columns::of(air: &PartialPressures, gravity: MetrePerSecondSquared)`:
    land `c_p p/g + C_SOLID`, sea `ρ c_w MIXED_LAYER_DEPTH` plus the air;
  - `seasonal(annual: &Annual, ins: &AnnualInsolation, extent: &IceExtent,
    seasons: &Seasons,
    fluxes: &[f64], ocean: Fraction, columns: Columns, mean: Kelvin,
    year: Second) -> Profile`, with
    `Profile { land: Vec<[Kelvin; 12]>, sea: Vec<[Kelvin; 12]> }`: 36
    bands from south to north, the band means of `mean + anomaly`;
  - `NU`, the coupling constant.

- [ ] **Step 1: Write the failing tests:**
  - `ncc81_northern_mode`: Earth's law inputs (Task 3), the edge at
    288 K, `f_L = 0.40`, 12 circular steps, ν = 0.97: the first harmonic
    of the zonal-mean `P₁` mode has an amplitude of 15.5 ± 0.3 K and lags
    the sun by 38.1 ± 1.5 days. The lag pins the departure against the
    observed 32. If the amplitude misses, refit ν in the doc comment and
    the page, and show the user;
  - `ncc81_southern_mode`: `f_L = 0.20` gives 8.7 ± 0.4 K ("about 8 °C");
  - `land_and_sea_annual_means_are_equal`: for Earth, for e = 0.5 and for
    ε = 75°, the 12-step means of land and sea agree per band to 1e-9 K;
  - `the_annual_part_is_the_fixed_point_s`: the 12-step band mean equals
    `mean + Annual::shape` averaged over the band, to 1e-9 K;
  - `missing_columns_are_limits`: `ocean = 0` and `ocean = 1` give finite
    profiles, with the absent column equal to the present one;
  - `airless_body`: with `D = 0` and land `C_SOLID` only, the profile is
    finite, with no NaN;
  - `eccentric_global_swing`: at ε = 0 and e = 0.3, the band means swing
    in phase with the distance, warmest within one step of perihelion.
- [ ] **Step 2: Run.**
  `cargo nextest run -p science energy_balance::seasonal`.
  Expected: FAIL.
- [ ] **Step 3: Implement.**
  - Project each internal step's forcing,
    `fluxes · distance_factor · daily_insolation · a(x)`, on modes 0–6
    over `x ∈ [−1, 1]`, with breakpoints at the edge. `a(x)` is the
    co-albedo of the annual ice edge, the same at every step. A
    co-albedo that moved with the season would bring back NCC81's
    `a₁(t)` and break the equal annual means W3a (#797) relies on.
  - Take the DFT over the `K` steps.
  - Per harmonic `k ≥ 1`, solve the 14 × 14 complex Galerkin system:
    two columns times modes 0–6, with the capacity matrices that count
    the ice-covered sea as land. `k = 0` is `Annual`'s, with `n = 0`
    replaced by `mean`.
  - Take the inverse DFT and the band means, then average to 12 steps.
  - Doc comments: `NU`, `MIXED_LAYER_DEPTH` and `C_SOLID` get
    `Calibration:`; the seawater constants get `Source:`, or stop per the
    Global Constraints.
- [ ] **Step 4: Run** the same command. Expected: PASS.
- [ ] **Step 5: Commit**
  `feat(science): solve the seasonal land and sea profile in closed form`.

### Task 5: The cover reads the ice extent

**Files:**

- Modify: `crates/science/src/surface/cover.rs:189-330`
  (`ice_line_share`, `sunlit_cap`, `cover`)
- Modify: `crates/science/src/surface/cover_tests.rs:356-466`,
  `crates/science/src/radiation/albedo_tests.rs:169-200,356`

**Interfaces:**

- Consumes: `IceExtent` (Task 3).
- Produces:
  - `cover(t: Kelvin, water: Kilogram, radius: Metre, frost: &Weights,
    ice: Ice, …) -> Cover`, with
    `enum Ice { None, Full, Extent(IceExtent), Locked }`. `None` and
    `Full` give the two co-albedos (share 0, and share 1 with the light
    of the whole disc); `Locked` keeps today's `ice_line_share` and
    `locked_sunlit_ice`;
  - `sunlit_cap` goes: its `P₂` term is now the exact moment of
    `AnnualInsolation`, and its test moves to
    `the_annual_p2_moment_is_ward_s`;
  - `ICE_LINE_CONTRAST`, `ICE_COVERED_TEMPERATURE` and
    `ICE_FREE_TEMPERATURE` stay, documented as the locked rotator's until
    #604.

- [ ] **Step 1: Update the tests.** The cover tests pass an `IceExtent`.
  `earth_cover_ground` takes Earth's extent from `Annual::extent` at
  288 K. `earth_keeps_its_bond_albedo` must still pass its observed
  bound. If its pinned value moves, print the old and the new value for
  the user. If the observed bound fails, stop and report.
- [ ] **Step 2: Run.** `cargo nextest run -p science cover albedo`.
  Expected: FAIL to compile.
- [ ] **Step 3: Implement** the signature change. The ice area stays
  capped by the water's reach, as today.
- [ ] **Step 4: Run** `cargo nextest run -p science`. Expected: PASS.
  The `system` crate does not compile until Task 6: run Tasks 5 and 6
  back to back, and commit them together if needed.
- [ ] **Step 5: Commit**
  `refactor(science)!: take the ice extent in the surface cover`.

### Task 6: The climate body derives its profile

**Files:**

- Modify: `crates/system/src/planet/climate/body.rs` (`underneath`
  l.115, `derived_albedo` l.137, the `ClimateBody` struct)
- Test: `crates/system/src/planet/climate/wet_tests.rs` (or a new
  `body_tests.rs`), with the Earth body of the climate tests
  (`heavy_tests.rs:418 earth_at`, `wet_tests.rs:344`)

**Interfaces:**

- Consumes: Tasks 1 to 5.
- Produces, on `ClimateBody`:
  - `insolation: AnnualInsolation`, built once from `inputs.obliquity`;
  - `longwave_slope(&mut self, t: Kelvin, air: &Weights)
    -> WattPerSquareMetreKelvin`;
  - `co_albedos(&mut self, t, air) -> (Fraction, Fraction)` (free, ice);
  - `annual(&mut self, t, air) -> Annual`;
  - `ice_extent(&mut self, t, air) -> IceExtent`;
  - `thresholds(&mut self, air: &Weights) -> Thresholds`, with
    `Thresholds { covered: Kelvin, free: Kelvin, converged: bool }`;
  - `underneath(&mut self, t, air, ice: Ice) -> Underneath` and
    `derived_albedo(&mut self, t, air, ice: Ice) -> Fraction`, the ice
    now an argument. `co_albedos` calls them with `Ice::None` and
    `Ice::Full`. The fixed point's `AlbedoMap::derived` computes
    `ice_extent` first and passes `Ice::Extent`, or `Ice::Locked` when
    `inputs.locked`. No call goes back from `derived_albedo` to
    `co_albedos`;
  - a cache of `(B, free, ice)` keyed by the exact bits of `t` and the
    air (the Decisions).

- [ ] **Step 1: Write the failing tests:**
  - `earth_longwave_slope`: Earth's body at 288 K gives `B` = 1.98 ± 0.03;
  - `earth_co_albedos`: 0.720 ± 0.002 and 0.473 ± 0.002;
  - `earth_ice_share_stays_in_its_band`: the ice share at 288 K is within
    9.2–11.2 %, printed;
  - `earth_thresholds`: printed, with `covered < 268.15 K < free`, and the
    extent at `covered + 0.01 K` is the branch minimum's share (± 0.01);
  - `a_high_tilt_body_belts`: Earth's body at 75° gives `Edge::Belt` and
    ordered thresholds;
  - `a_dry_body_has_thresholds`: with no water the co-albedos are equal,
    and the thresholds are finite and ordered;
  - `thresholds_converge`: `converged` holds for Earth's body, the 75°
    body and the dry body;
  - `the_cache_changes_nothing`: the same `t` and air give bit-identical
    `B` and co-albedos with a cold and a warm cache.
- [ ] **Step 2: Run.** `cargo nextest run -p system climate`.
  Expected: FAIL.
- [ ] **Step 3: Implement** with the Decisions above. `B` comes from the
  outgoing flux the solve at hand uses (`wet.rs:23`, `:74`); `D` from
  `diffusion` of the air at hand and `inputs.rotation_period`; `Q` from
  `starlight` at albedo 0. `thresholds` iterates as the Decisions say.
- [ ] **Step 4: Run** the same command. Expected: PASS.
- [ ] **Step 5: Commit**
  `feat(system): derive the ice extent from the planet's energy balance
  profile`.

### Task 7: The fixed point and the thresholds

**Files:**

- Modify: `crates/system/src/planet/climate/settle.rs` (`AlbedoMap`
  l.222, `albedo_fixed_point` l.593, `warm_start` l.551, `frozen_at`
  l.846, `Settle` l.817)
- Modify: `crates/system/src/planet/climate/wet_tests.rs:295`,
  `heavy_tests.rs:676,2079` (the uses of `ICE_COVERED_TEMPERATURE`)
- Test: `crates/system/src/planet/climate/settle_tests.rs`

**Interfaces:**

- Consumes: `ClimateBody::{thresholds, ice_extent, annual}` (Task 6).
- Produces:
  - `Settle.zonal: ZonalInputs { annual: Annual, extent: IceExtent }`,
    the published climate's final values for Task 8.

  `warm_start` floors at `thresholds(&air).free`; `frozen_at` starts at
  `thresholds(&swapped_air).covered` (`inventory(body)` is already read
  after `co2.replace`, `settle.rs:846-853`).

- [ ] **Step 1: Write the turning-point tests and run them on today's
  `albedo_fixed_point`**, before any change to it:
  - `an_upward_jump_is_left_on_the_starting_side`: a constructed
    `AlbedoMap` (as in #767) whose derived albedo jumps up from 0.45 to
    0.62 at one albedo, with a root on each side (0.40 warm, 0.64 cold).
    Started warm of the jump, it settles at 0.40; started cold, at 0.64.
    Both are settled, with `cycles == false`;
  - `the_cusp_jump_is_left_on_the_starting_side`: the same with the
    small jump of the maximum, about 1 % of the ice share;
  - `earth_near_its_snowball_threshold`: Earth's body with its flux
    scaled from 0.86 to 0.92 in steps of 0.005 (print once to find the
    window, then pin it), each solve from the warm start. Every solve is
    settled, with no `cycles`. The test prints the saddle-node: the
    lowest flux that keeps a partial cap, its mean and its cap share,
    which mapgen1 expects to be warmer than `T_cov` and below 78 %. Keep
    it under 2 s, or mark it `#[ignore = "heavy: flux sweep"]`.

  If all three pass on today's code, no rule goes into
  `albedo_fixed_point` (mapgen1's review). If one fails, stop and show
  the user the failing case before writing any rule.
- [ ] **Step 2: Write the failing test of the thresholds:**
  `frozen_at_uses_the_swapped_air`. With 1 bar of CO₂ swapped in, the
  start temperature is the swapped air's threshold, which differs from
  the inventory air's. Run `cargo nextest run -p system settle`.
  Expected: FAIL (the start is still the constant 254 K).
- [ ] **Step 3: Implement** `warm_start` and `frozen_at` on the body's
  thresholds. Carry `ZonalInputs` through `Settle`, `Climate`
  (`record.rs`) and `Chained`, as plain values with no trace nodes.
- [ ] **Step 4: Run** `cargo nextest run -p system`. Expected: PASS,
  apart from the pinned 2d-3 validations (Earth, Venus, Titan, the
  snowball thresholds in `branches_tests.rs` and `heavy_tests.rs`).
  Re-run them without re-tuning them, and list for the user every one
  that moves, with its old and new values.
- [ ] **Step 5: Commit**
  `feat(system)!: take the planet's own ice thresholds in the fixed
  point`.

### Task 8: Publish the zonal climate

**Files:**

- Modify: `crates/timeline/src/planet.rs` (`Surface` l.293, the new
  `ZonalClimate`, `IceEdge` and `SeasonalProfile`, the constants), and
  the timeline tests
- Modify: `crates/system/src/planet/chain.rs` (`state_of` l.170),
  `crates/system/src/planet/climate/record.rs` (a new `zonal`
  recorder), `codes.rs` (the codes
  `planet.surface.zonal.{ice-edge,ice-share,profile,diffusion,longwave-slope}`),
  and wherever existing codes get a text (find any catalogue with
  `git grep -n 'surface.ocean-share' crates/`)
- Modify: `crates/system/src/lib.rs:45` (`ENGINE_VERSION` 6 and its
  history line), `crates/system/README.md:121` (the stale "4")
- Test: `crates/regression/tests/planets.rs` (the new tests, `EXPECTED`
  l.116, `PLANETS` l.530)

**Interfaces:**

- Consumes: `ZonalInputs` (Task 7), `seasonal` (Task 4), the placement's
  `trial.orbit` and `spin`, and the ocean share node (Task 1).
- Produces: the contract of "What the timeline publishes", and
  `zonal_of(placement: &Placement, chained: &Chained, trace: &mut Trace)
  -> Result<Option<ZonalClimate>, InteriorError>`, called only from
  `state_of`.

- [ ] **Step 1: Write the failing tests:**
  - timeline: `a_profile_needs_its_bands` (35 rows fail to deserialise);
  - regression: `land_and_sea_annual_means_are_equal`, the tier-2
    assertion above, with the three conditions in its doc comment;
  - `every_surface_has_a_zonal_climate`: `Some` for every unlocked
    reference planet with a surface;
  - `the_ice_edge_is_where_the_profile_crosses_t_ice` (the design's
    tier-2 check): for a `Cap` or a `Belt`, the band holding the edge is
    where the 12-step land mean crosses `ICE_LINE_TEMPERATURE`, to one
    band;
  - `the_seasonal_solve_runs_once_per_planet`: one
    `planet.surface.zonal.profile` node per published planet in the
    reference's trace, and none from the probes;
  - `the_earth_like_profile` (reference 6): an annual contrast from the
    equator to the pole of 44 ± 3 K, and northern land warmer in July
    than in January, printed.
- [ ] **Step 2: Run.** `cargo nextest run -p timeline -p regression`.
  Expected: FAIL.
- [ ] **Step 3: Implement.** `zonal_of` records `D` and `B`, then the
  edge and the share (from `ZonalInputs`), then the profile with its
  parents (Decisions). Bump `ENGINE_VERSION`. Update `EXPECTED` and
  `PLANETS` only after printing the old and new values: a regression net
  is re-pinned on purpose, never silently.
- [ ] **Step 4: Run** `mise run ci`. Expected: PASS within the tier
  budgets. Report the tier-1 and tier-2 times against 2 min and 8 min.
- [ ] **Step 5: Commit**
  `feat(timeline)!: publish the zonal and seasonal surface temperature`,
  with a `BREAKING CHANGE:` footer (the `Surface` contract gains `zonal`
  and `Water.ocean_share`, engine 6) and the footers `Refs: #796` and
  `Refs: #794`.

### Task 9: Documentation, profiling, heavy run

**Files:**

- Modify: `docs/science/energy-balance-climate.md`, section "In the app":
  - "What the engine does today" and "What #796 will do" become one
    section in the present tense;
  - the calibrations carry the values that ran, including ν or
    `ICE_LINE_TEMPERATURE` if Task 4 or Task 6 refitted them;
  - the departures add "one ice extent per planet", "a companion's light
    rides the planet's orbit" and "past e ≈ 0.95 the perihelion passage
    is resolved more coarsely (768 steps)";
  - the section on the ice line says where Earth's saddle-node sits, as
    Task 7 printed it;
  - from mapgen1's review of #802 (in #796's Fix list): "The seasons"
    and the departure "One co-albedo for land and sea" say that land and
    sea share the band's co-albedo, so their annual means are equal for
    any land share (study 42 §7); the sea's capacity is the 75 m mixed
    layer plus the air column, 3.20 × 10⁸ J m⁻² K⁻¹, the value ν was
    fitted with; next to the snowball threshold rising by 2 to 3 K, the
    ice-free threshold falling by 3 to 4 K.
- Modify: `docs/science/planet-atmospheres.md` l.2673, l.2693 and l.2713;
  `docs/science/axial-tilt-climate.md` l.213 and l.340;
  `docs/science/eccentric-orbits.md` l.329: from the future to the
  present, with the thresholds that ran.
- Modify: any doc that names the contract
  (`git grep -n 'GlobalClimate\|ocean_share' docs/ crates/*/README.md`).

- [ ] **Step 1: Write the docs**, then run `mise run docs:check` and
  `mise run md:lint`. Expected: PASS. If a law drawn by a figure
  changed, run `mise run docs:figures`.
- [ ] **Step 2: Profile.** Run `generation-profiler` on main against the
  branch, with the same inputs. Report the draw time and the climate's
  share of it. If the draw is more than 25 % slower, show the user before
  the PR. The levers are caching `B` and the co-albedos by temperature,
  or refreshing them only when the mean moves.
- [ ] **Step 3: Run** `mise run test:heavy` and keep its output (oracle
  report, censuses) for the PR description. Seed 15 planet c is the
  liquid-water case to look at.
- [ ] **Step 4: Commit**
  `docs(science): describe the energy balance profile the engine runs`.
- [ ] **Step 5: End of branch**, per CLAUDE.md. The PR text carries
  `Closes #796` and `Refs #794`, a heading per calibration, the 2d-3
  validations that moved, the profiler and heavy outputs, and the
  follow-up issue for the 36-day lag if the user wants one.
