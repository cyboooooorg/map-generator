# Per-level sunlight (#851) Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** The shortwave column gives the net solar flux at every level of the levels it is handed, through a direct beam at the insolation-weighted zenith angle and with ozone in every layer, and the Bond albedo comes from those same layers.

**Architecture:** One builder walks each g-point path's layers (Rayleigh, CO₂, water, the continua and now ozone as a fourth random-overlap axis) and folds them two ways: into the stacks that `Paths::budget` reads (the albedo, called many times by the balance, so it stays O(1) per path), and into the interface fluxes of `Paths::fluxes` (one pass down, one recursion up from the ground), which #852's RCE will read. Each layer is a two-stream layer under a collimated beam (Meador & Weaver 1980, as ecRad implements it), lit at cos θ = 2/3 (Cronin 2014). The albedo's grid (`Profile::SHORTWAVE`, up to 1 % of the surface pressure) does not change here: `fluxes` works on whatever `Levels` it is given, and the tests give it RFMIP's real profiles up to 0.01 Pa.

**Tech Stack:** Rust, crate `science` (`crates/science/src/radiation/`), nextest tiers.

**Spec:** Wiki study 46 (`46-column-upper-atmosphere`, § 1, § 7 and § 8 item 1) and issue #851. Decisions taken by the user on 2026-11-30:

- the direct beam is used everywhere, for both the albedo and the heating, through one code path (option A);
  - **superseded at the end of the branch (2026-12-01, the user's option B):** the albedo is lit by diffuse light at the top, the exact set-up of a Bond albedo (a single beam at μ₀ = 2/3 biases it, #727), and only the heating (`Paths::fluxes`) by the beam, through the same layers and paths; `CLOUD_ALBEDO` was refitted once more (0.321), and the absorption the two lightings differ by is a departure for #852;
- tier 1 grows by at most 5 s over the whole of T11;
- `system::ENGINE_VERSION` 9 is reserved for this pull request; mapgen2 and mapgen3 agreed.

## Global Constraints

- Every new number in `science` has a doc comment starting with `Source:`, `Calibration:` or `Definition:`.
- Expected test values come from sources (LBLRTM, published limits), never from the code's output. Tier-1 tests run under the 10 s per-test cap.
- `docs/science/radiative-transfer.md` documents the direct beam before the code uses it, with its sources under `## Sources`. This is CLAUDE.md's "missing science stops the work".
- One code path per value: the albedo and the fluxes come from the same layers.
- The model Sun's ultraviolet excess (+31 % at 0.20 to 0.32 µm against TSIS-1) stays the documented departure of `crates/science/data/SPECTRA.md`. Nothing is fitted to hide it.
- Out of scope, by the main session's call (said to the user, commented on #851):
  - **The haze stays one pair of reflectance and transmission on top**, so Titan does not move. Laying it by height needs Doose et al. 2016's profile, which #750 reads.
  - **Ozone's cross-sections stay at 223 K**, a departure kept by study 46 § 7. The interpolating accessor in temperature comes with #852, the first change to give the upper levels real temperatures; the shortwave levels have none above the adiabat today.
  - **Methane's near-infrared share** is #852's, spread by mass, until #721.
  - **The albedo's grid up to the infrared column's top** moves to #852 (commented there).
    - The shortwave levels are built with no stratosphere (`levels`, `column.rs:950`, skin 0: "the albedo is solved before the skin it sets"), so above today's top their adiabat runs to temperatures no table covers: about 20 K at 0.1 hPa on Earth.
    - They get real temperatures only from the RCE.
    - The ozone above today's top is not lost: it folds into the top piece, as the air's mass does.
- The `budget` API seen by `albedo.rs` keeps its shape: `Budget { albedo, air }`. `crates/system` changes only its engine version.

## Review Focus

1. **A body with no air or an empty column.** `Paths::fluxes` returns two interfaces, the top and the ground, and its top value equals `budget`'s albedo. Test in Task 4.
2. **A very thick column** (Venus at 92 bar, a 3000 K steam runaway). The beam's `exp(−τ/μ₀)` and the `1 / (1 − (kμ₀)²)` factor stay finite, with no NaN in the albedo. Test in Task 1.
3. **A white ground under a conservative air** (ground albedo 1, no absorption). The denominators `1 − R·R_below` reach 0: the albedo must be 1 and the air's share 0, not NaN. Test in Task 2.
4. **kμ₀ = 1 exactly** (the singularity of the collimated solution). The layer stays continuous across it. Test in Task 1.
5. **The haze and the clouds are pairs that keep the beam** (`Stack::over(r, t)`: the beam reflected at `r` into the diffuse light and passed on as a beam at `t`; ruling of Task 2, so that the albedo has no step as the haze or the cloud cover leaves zero). Their reflectance is unchanged from today. Test in Task 2: Titan's albedo test keeps its window.

---

### Task 0: The direct beam's science (main session, before any code)

Done by the main session (mapgen1) itself, not delegated: it is a literature step.

**Files:**

- Modify: `docs/science/radiative-transfer.md`. Add a paragraph "The direct beam" after "The two-stream solution" (line ~528), and its sources under `## Sources`.

- [ ] **Step 1: Read the sources.**
  - ecRad's `radiation/radiation_two_stream.F90`, `calc_reflectance_transmittance_sw`: the collimated-beam reflectance `R_dir`, the direct transmission `T_dir_dir = e^{−τ/μ₀}` and the diffuse transmission of the beam `T_dir_diff`.
  - ecRad's `radiation/radiation_adding_ica_sw.F90`: the adding method with a beam source.
  - Meador & Weaver 1980, the collimated equations, if the article can be opened; otherwise say "quoted from ecRad", as the existing `layer` doc does.
  - Toon et al. 1989, Table 1: γ₃ for the hemispheric mean, γ₄ = 1 − γ₃.
  - Cronin 2014, § 2 and Table 1: μ₀ = 2/3 with flux · μ₀ = S₀/4. The PDF is already read for study 46.

- [ ] **Step 2: Write the paragraph.** It gives the formulas, the limits used as tests (pure absorber, conservative scatterer), the singularity at kμ₀ = 1 and how ecRad avoids it, and why μ₀ = 2/3. It also records the departure: the haze and the cloud layers stay pairs with no angle, which keep the beam (`over(r, t)`).

- [ ] **Step 3: Commit** with `docs(science): document the shortwave's direct beam (#851)`.

### Task 1: A two-stream layer under a collimated beam

**Files:**

- Modify: `crates/science/src/radiation/shortwave.rs`, next to `layer` and `layer_fast` (:228-298).
- Test: `crates/science/src/radiation/shortwave_tests.rs`.

**Interfaces:**

- Consumes: `DIFFUSIVITY` and the γ₁, γ₂ of `layer`.
- Produces:

  ```rust
  /// Source: Cronin 2014 (insolation-weighted cosine of the zenith angle).
  pub(crate) const INSOLATION_WEIGHTED_COS: f64 = 2.0 / 3.0;

  #[derive(Clone, Copy, Debug, PartialEq)]
  pub(crate) struct Beam { pub ref_diff: f64, pub trans_diff: f64,
                           pub ref_dir: f64, pub trans_dir_dir: f64, pub trans_dir_diff: f64 }
  pub(crate) fn beam_layer(absorption: f64, scattering: f64, mu0: f64) -> Beam;
  pub(crate) fn beam_layer_fast(absorption: f32, scattering: f32, mu0: f32) -> Beam; // fields widened to f64
  ```

- [ ] **Step 1: Write the failing tests** in `shortwave_tests.rs`:
  - `the_beam_layer_keeps_the_diffuse_layer`: for (absorption, scattering) in {(0.01, 0.1), (1, 1), (5, 0.2)} and μ₀ = 2/3, `(ref_diff, trans_diff)` equals `layer(a, s)` within 1e-12.
  - `a_pure_absorber_transmits_the_beam_as_beer_says`: scattering 0 gives `trans_dir_dir == exp(−τ/μ₀)` (1e-12), `ref_dir == 0` and `trans_dir_diff == 0`.
  - `a_conservative_layer_loses_no_beam`: absorption 0 and scattering in {0.01, 1, 30} gives `ref_dir + trans_dir_dir + trans_dir_diff == 1` (1e-9).
  - `the_beam_layer_is_continuous_at_its_singularity`: choose τ and ω so that kμ₀ = 1 ± 1e-6. Both sides agree within 1e-6, all finite.
  - `a_thick_layer_stays_finite`: τ = 1e4, ω in {0, 0.5, 1}. Every field is finite and in [0, 1].
  - `the_fast_beam_layer_is_the_beam_layer`: the same grid as `the_fast_layer_is_the_layer` (:63), within 1e-5.

- [ ] **Step 2: Run them to see them fail.** Run `cargo nextest run -p science beam_layer`. Expected: compile errors, since `beam_layer` is not defined.

- [ ] **Step 3: Implement `beam_layer` and `beam_layer_fast`** as Task 0's paragraph gives them, with its citation in the doc comment. Handle the singularity the way ecRad does. `layer` and `layer_fast` stay: `Stack` and `column_beyond.rs` use them.

- [ ] **Step 4: Run the tests.** Run `cargo nextest run -p science shortwave`. Expected: PASS.

- [ ] **Step 5: Commit** with `feat(science): add the two-stream layer under a collimated beam (#851)`.

### Task 2: Stacks and the albedo under the beam

**Files:**

- Modify: `crates/science/src/radiation/shortwave.rs`.
  - `Stack` (:301-350) gains the beam: its direct reflectance, its direct transmission and its beam-to-diffuse transmission.
  - `Air` (:467) gains `mu0: f64`.
  - `Paths::through` (:565) builds its layers with `beam_layer_fast`.
  - `Paths::budget` (:641) keeps its signature.
- Modify: `crates/science/src/radiation/albedo.rs:175`. Pass `mu0: INSOLATION_WEIGHTED_COS`.
- Create: `crates/science/data/rfmip-sun.tsv`, each RFMIP site's μ₀ and total irradiance.
  - Take it from the probe's `sites.tsv` in `/private/tmp/claude-501/-Users-cyborg-Developer-map-generator/29e9e0f0-324d-41c7-a753-fe643bb28396/scratchpad/probe-sw/`.
  - Source: the RFMIP input file `multiple_input4MIPs_radiation_RFMIP_UColorado-RFMIP-1-2_none.nc` on ESGF.
  - The probe's insolation matches the repository's within 0.1 %.
  - Documented in `crates/science/data/RFMIP.md`: where it comes from and how it was extracted.
  - The field tests compare with LBLRTM run at each site's own zenith angle (Pincus et al. 2016). Under a single μ₀ they would leave their windows for the wrong reason.
- Modify: `crates/science/src/radiation/rfmip_tests.rs:214`. The field tests read each site's `mu0` from `rfmip-sun.tsv`.
- Modify: every other `Air { … }` literal in the tests (`albedo_tests.rs`, `shortwave_tests.rs`). Each takes `mu0: INSOLATION_WEIGHTED_COS`.
- Test: `crates/science/src/radiation/shortwave_tests.rs`, `albedo_tests.rs` (existing).

**Interfaces:**

- Consumes: `Beam` and `beam_layer_fast` (Task 1).
- Produces:
  - `Stack::over_beam(self, layer: Beam) -> Stack`.
  - `Stack::over(self, r, t)` stays for the pairs with no angle (the haze, the cloud). They keep the beam: `ref_dir = r`, `trans_dir_dir = t`, `trans_dir_diff = 0` (Task 2's ruling; the plan first turned the beam diffuse, which made the albedo jump as a pair vanished).
  - `Stack::then` and `Stack::on(ground) -> (reflected, ground_absorbed)` both carry the beam.
  - The ground reflects the beam and the diffuse light at the same albedo.

- [ ] **Step 1: Write the failing tests:**
  - `stacking_two_halves_gives_the_whole_beam_layer`: extends `:78` to the beam fields (1e-9).
  - `a_white_ground_under_a_conservative_air_reflects_everything`: ground 1 and absorption 0 everywhere give `albedo == 1`, `air == 0` (1e-9) and no NaN.
  - `a_pair_passes_the_beam_at_its_transmission`: a stack topped with `over(0.3, 0.6)` has `ref_dir == 0.3`, `trans_dir_dir == 0.6` and `trans_dir_diff == 0` (renamed from `a_haze_turns_the_beam_diffuse` with Task 2's ruling).

- [ ] **Step 2: Run them to see them fail.** Run `cargo nextest run -p science stacking white_ground haze_turns`.

- [ ] **Step 3: Implement** the beam's adding rules from Task 0's paragraph in `Stack`, and switch `through` to `beam_layer_fast` (the airless branch's Rayleigh layer too, :568-580, with `beam_layer`).

- [ ] **Step 4: Run the albedo tests.** Run `cargo nextest run -p science albedo shortwave rfmip`. Expected: PASS, in particular:
  - `earth_keeps_its_bond_albedo` (0.293 ± 0.0015);
  - `the_tables_sun_lights_earth_as_the_measured_sun`;
  - `titans_air_is_brighter_than_earths`;
  - the three RFMIP field tests.

  **Stop rule (the user's):** if a test that compares with a measurement leaves its window, stop. Report to the main session the measured value, the window and the source. Never widen a window and never fit a value.

- [ ] **Step 5: Commit** with `feat(science): light the shortwave column with a direct beam (#851)`.

### Task 3: Ozone in every layer

**Files:**

- Modify: `crates/science/src/radiation/column.rs`.
  - `levels(gases, surface_k, gravity_m_s2, profile)` (:950) takes `ozone: DobsonUnit` and builds through `Column::with_ozone` (:1346), so each `Level.ozone_bar` follows `OzoneProfile::of`.
  - Update its test callers too.
- Modify: `crates/science/src/radiation/shortwave.rs`.
  - Ozone becomes a third `Points` axis per piece. A piece's ozone column, in molecules/cm², is the mean of its two levels' `molecules_per_ln_p(ozone_bar)` times its span times 1e-4, from the probe in `~/Developer/mg-t11-sw`, `shortwave_tests.rs`, `probe_site`. That probe is reference only, never to be merged.
  - Its g-point depths are `CROSS_SECTIONS.at(OZONE_LAYER_K)[band][g] × column`, merged with the ozone table's weights.
  - The overlap loop becomes ozone × CO₂ × water. In the transparent bands it is ozone × Rayleigh.
  - Delete `Air::ozone`, `struct Ozone`, `Ozone::of/stack/push` and the free `push` (:482-555).
  - The ozone above the top level folds into the top piece, as the mass does (`pieces`, :391).
- Modify: `crates/science/src/radiation/albedo.rs:174-181`, `ShortwaveCache::paths`. Pass the ozone to `levels` instead of `Air`.
- Test: `albedo_tests.rs` (existing) and `shortwave_tests.rs`.

**Interfaces:**

- Consumes: Task 2's `Air { haze, rayleigh_550, column, mu0 }`, now without `ozone`.
- Produces: `levels(gases, surface_k, gravity_m_s2, ozone: DobsonUnit, profile) -> Option<Levels>`, with ozone in its levels.

- [ ] **Step 1: Write the failing test** `the_ozone_in_the_layers_is_the_column`: for 300 DU on Earth's levels, the pieces' ozone columns sum to `molecules_per_cm2(DobsonUnit(300.0))` within 1e-6 relative.

- [ ] **Step 2: Run it to see it fail.** Run `cargo nextest run -p science ozone_in_the_layers`.

- [ ] **Step 3: Implement** as listed in Files.

- [ ] **Step 4: Run the tests.** Run `cargo nextest run -p science`. Expected: PASS, in particular:
  - `earths_ozone_takes_its_share_of_the_measured_sun` (10 to 14 W/m²);
  - `the_shortwave_column_is_converged` (16 against 3 levels per decade, `CONVERGED_ALBEDO` 1e-3);
  - `earth_keeps_its_bond_albedo`.

  The same stop rule as Task 2 applies, the convergence test included: if it fails at 3 levels per decade, stop and report, since the grid is a calibration.

- [ ] **Step 5: Measure the cost.** Ozone's points multiplied in every layer, instead of one top stack, cost more per path.
  - Time `ShortwaveCache::paths` for Earth on `main` and on the branch, with `cargo nextest run -p science the_shortwave_column_is_converged` and an ad-hoc timing print, removed afterwards.
  - Time tier 1 whole on both: `cargo nextest run --profile tier1` twice each, and take the second runs.
  - Report both numbers in the commit body. **Stop rule (the user's):** if tier 1 grows by more than 2 s, stop and report before going on.

- [ ] **Step 6: Commit** with `feat(science): lay ozone in every shortwave layer (#851)`.

### Task 4: Fluxes at every interface

**Files:**

- Modify: `crates/science/src/radiation/shortwave.rs`.
  - Factor the per-path layer walk of `through` into one private function that both `through` (folding into stacks) and `fluxes` (the recursion) call.
  - Add `Paths::fluxes`.
- Modify: `crates/science/src/radiation/rfmip_tests.rs`: the 29 LBLRTM layer heatings above 200 hPa as a cited `const` table (no LBLRTM-derived data file, as decided in 0d90c410; documented in `crates/science/data/RFMIP.md`).
- Test: `crates/science/src/radiation/rfmip_tests.rs` and `shortwave_tests.rs`.

**Interfaces:**

- Consumes: Tasks 1 to 3.
- Produces, for #852:

  ```rust
  /// Net downward shortwave flux at each interface of the column, from the
  /// ground (index 0) to the top, as a share of the light at the top.
  pub(crate) struct Fluxes { pub pressure_bar: Vec<f64>, pub down: Vec<f64>, pub up: Vec<f64> }
  impl Paths { pub(crate) fn fluxes(air: &Air, bands: &[(f64, f64)], ground: f64, cloud: f64) -> Fluxes; }
  ```

  With no air, it returns two interfaces, the ground and the top.

- [ ] **Step 1: Write the failing tests:**
  - `the_fluxes_close_on_the_budget`: Earth's air and the clear-sky and cloudy cases of `albedo_tests`. `up[top]` equals `budget.albedo` and `(down−up)[top] − (down−up)[0]` equals `budget.air`, both within 1e-6.
  - `an_airless_body_has_two_interfaces`: `column: None` gives `pressure_bar.len() == 2` and `up[1] == budget.albedo`.
  - `the_heating_above_200_hpa_follows_line_by_line`: the 51 sunlit RFMIP sites at their own μ₀ and irradiance (`rfmip-sun.tsv`, Task 2), on their own levels up to 0.01 Pa, with ozone from `rfmip-longwave.tsv` in each level's `ozone_bar`, as in the probe. The global-mean heating `(g / c_p) ΔF_net / Δp`, with g = 9.80665 and c_p = 1004 as study 46 § 1 and the references use, is compared on LBLRTM's layers above 200 hPa, the top layer (above 0.2 hPa) left out.
    - The mean absolute error is ≤ 0.6 K/day. Study 46 measured 0.448 with the model Sun and a scaled slant.
    - The layer 0.956 to 1.345 hPa is within +25 % / −15 % of LBLRTM's 9.107 K/day: the model Sun's documented +31 % ultraviolet against an unexplained −9.8 % (study 46 § 1).
    - Each tolerance's doc comment says it is the study's measured departure, not a fit.

- [ ] **Step 2: Run them to see them fail.** Run `cargo nextest run -p science fluxes heating_above`.

- [ ] **Step 3: Implement `Paths::fluxes`.**
  - Per path, run the adding method's recursion up from the ground (the beam and the diffuse reflectances below each interface), then one pass down for the direct and diffuse fluxes.
  - Sum them with the path weights.
  - Insert the cloud as Task 2's pair with no angle at `cloud_at`.

- [ ] **Step 4: Run the tests.** Run `cargo nextest run -p science`. Expected: PASS.

  If the heating test leaves its window, stop and report: the window is the study's measurement, not a tolerance to widen.

  Check the new tests' times under 5 s each with `cargo nextest run -p science --profile tier1 heating_above`.

- [ ] **Step 5: Commit** with `feat(science): give the shortwave column its fluxes at every level (#851)`.

### Task 5: Engine version, documentation, measurements

**Files:**

- Modify: `crates/system/src/lib.rs:50-56`. `ENGINE_VERSION` goes to `EngineVersion(12)`, with the history line: "12: the shortwave lights the column with a direct beam at cos θ = 2/3 and lays ozone in every layer (#851)."
- Modify: `docs/science/radiative-transfer.md`, "The shortwave half" (:516) and "Where it departs" (:1081):
  - ozone per layer instead of on top;
  - the per-level fluxes;
  - the departures kept: the haze and the clouds as pairs with no angle, ozone at 223 K, the model Sun's ultraviolet, the albedo's grid still stopping at 1 % of the surface pressure (until #852).
- Modify: `crates/regression/tests/planets.rs:588`, `the_reference_planets_are_pinned`. Re-pin the rows the change moves, and list the moves in the PR description.
- Modify: any README or `docs/` page that describes the ozone top layer or `Ozone::of`: `grep -rn 'Ozone::of\|ozone.*on top\|OZONE_LAYER' docs crates --include=*.md`.

- [ ] **Step 1: Bump the version and re-pin.**
  - Run `cargo nextest run -p regression`.
  - Update only the pinned rows that moved, recording each old → new surface temperature and Bond albedo for the PR.

- [ ] **Step 2: Run `mise run docs:figures`** if a figure draws the shortwave or the albedo. Expected: no stale figure in `mise run docs:check`.

- [ ] **Step 3: Run `mise run ci`.** Expected: all green, tier 1 within its 2 min and tier 2 within its 8 min. Report tier 1's total and its growth over `main` (Task 3's measurement).

- [ ] **Step 4: Run `mise run test:heavy`** and save its output for the PR description, since the engines' output changes.

- [ ] **Step 5: Commit** with `feat(system)!: bump the engine for the per-level sunlight (#851)`. The body says why worlds change, and the commit carries the `BREAKING CHANGE:` footer: caches are invalidated.

Then the end-of-branch agents (CLAUDE.md, "Branches and pull requests"): `branch-reviewer`, `test-reviewer`, `science-coherence-checker`, then `issue-auditor`. The PR says `Closes #851` and `Refs #757`.
