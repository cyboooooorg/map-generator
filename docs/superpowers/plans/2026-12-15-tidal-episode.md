# Tidal-Episode Terrain Unit Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** A moon of a 2:1 chain of three or more moons, not its innermost, gets a second terrain unit renewed by a past tidal episode (Ganymede's light terrain); an asked `ganymede-like` gets it alone (#965, #566).

**Architecture:** The moon layout already knows each drawn moon's 2:1 link to its inner neighbour (`Placed.resonant`, `crates/system/src/moons.rs:617`) and drops it. Keep it as a traced flag `Trial.laplace` (drawn moons from the chain, asked moons from an archetype flag), then let `terrain()` (`crates/system/src/terrain.rs:111`) split an ice lid into a `TidalEpisode` unit and an `IceLid` unit. Port of `legacy-final:crates/mapgen/src/planet/surface_age.rs:162-286` (`tidal_episode`, `icy_estimate`), minus `TIDAL_EPISODE_AGE_SPREAD` and the capture dating.

**Tech Stack:** Rust (crates `system`, `regression`), mdBook + gettext (`docs/science`, `docs/science/po/fr.po`).

**Spec:** the decisions on #965 (comment of 2026-12-15, <https://github.com/cyboooooorg/map-generator/issues/965#issuecomment-7749315850>) and #566's; legacy reference: tag `legacy-final`.

## Global Constraints

- Work only in this worktree, branch `feat/tidal-episode`, from `origin/main` (b1fd6b97). Never write in `~/Developer/cyboooooorg/map-generator`.
- **Execution starts only once the main session says mapgen2's rest window is closed**: no build, test or profiler before.
- No change in `crates/science`, `crates/world` or `crates/timeline`: no contract change (`Renewal::TidalEpisode` already exists).
- Every new number of `system` has a doc comment that begins `Source:` or `Calibration:` (guardrail, as `STAGNANT_AGE_SHARE` in `terrain.rs`). Constants stay in `system` (they tune the generator; the science-vs-system rule of #914). Values, verbatim:
  - `TIDAL_EPISODE_ECCENTRICITY = 0.07`, Source: Showman & Malhotra 1997, Icarus 127, 93, doi:10.1006/icar.1996.5669, abstract ("can pump Ganymede's eccentricity to ∼0.07").
  - `TIDAL_EPISODE_SHARE = 0.65`, Calibration on Ganymede: its light terrain; dark materials cover 35 % of the surface, nearly all the rest is light (Collins et al. 2013, USGS SIM 3237); no law says why the episode stopped short of the whole surface.
  - `TIDAL_EPISODE_AGE_SHARE = 0.44`, Calibration on Ganymede, no law: 0.44 of 4.57 Ga is 2.0 Ga, the grooved-terrain age legacy took from Zahnle et al. 2003 model A (doi:10.1016/S0019-1035(03)00048-4), not checked (the paper could not be read; a 2023 reading of Z03 quotes about 0.8 Ga for Gilgamesh, case A). Applied to every moon: the rewrite has no capture model (T4 #606 may replace it).
  - `TIDAL_EPISODE_MIN_SHARE = 0.01`, Calibration, no source: a smaller patch is not a unit.
  - Flux: `science::heat::tidal(host, radius, a, TIDAL_EPISODE_ECCENTRICITY, science::heat::ICY_K2_OVER_Q)` over `4πR²`; share `TIDAL_EPISODE_SHARE × (1 − ice_lid_age_share(flux))`.
- `TIDAL_EPISODE_AGE_SPREAD` is not ported.
- System engine becomes **79** (agreed with mapgen1, who holds 78; whoever merges second renumbers and retakes the digests).
- Commits: Conventional Commits, no emoji, with the session's `Co-Authored-By` and `Claude-Session` trailers.
- Tests: `mise run test` (tiers 1 and 2), and `mise run ci` before the PR (CLAUDE.md). Tier-3 tests only in an announced window, run by the main session.
- Asked archetypes carry no age (#1095 did not port `age_gyr`): tests state ages as shares of the moon's age, never absolute Ga, except a bound legacy states as young (Europa's `< 0.3` Ga).

## Review Focus

1. A drawn moon whose inner neighbour was replaced or removed by an asked moon keeps `Placed.resonant = true` but is no longer in a chain: its link must come from the final slot list, not from the layout alone (Task 1 test `a_replaced_neighbour_breaks_the_link`).
2. A moon whose episode would be older than its own ice lid's age (Europa, young lid) keeps one unit (Task 2 test `young_lid_keeps_one_unit`).
3. Shares of a two-unit surface sum to exactly 1 and the units are ordered largest share first (Task 2 and Task 3 tests).
4. A non-icy moon (rocky, Io) in a chain gets no episode: the episode lives only in the ice-crust branch (Task 2 test `rocky_moon_in_a_chain_has_one_unit`).
5. A young system (age under 0.75 / 0.44 = 1.7 Ga) gives an episode younger than `science::surface::YOUNG_LAVA` (0.75 Ga), which `crates/world/src/surface/forcing.rs:52` counts as young lava on an icy moon. World code is out of this PR: #1360, no test here.
6. A chain member later lost (Roche, tidal loss) still had its links counted when the chain was read, before the loop: legacy read the chain from the moons kept. Rare (a regular moon inside the Roche limit); document it with a `shortcut:` comment, no test.

---

### Task 1: The Laplace-chain flag on a moon's trial

**Files:**
- Modify: `crates/system/src/placement.rs:38-57` (`Trial`)
- Modify: `crates/system/src/moons.rs` (codes module, `with_asked` callers near L1960-2090, `placed_moon` L1660)
- Modify: `crates/system/src/archetype.rs:430-506` (`MoonPlacement`, `MOONS`)
- Modify: the 17 other `Trial { .. }` literals (`placement.rs`'s `impl Trial` and the `-> Trial {` signatures are not literals): `draw/place.rs:476,711`, `planet/{boil_off.rs:118, water.rs:281, escape.rs:218}`, and the test fixtures in `planet/{tests.rs:114,1516,1598, air_tests.rs:889, escape_tests.rs:421, water_tests.rs:99, chain_tests.rs:198,344,418,898,1128}`, `families/tests.rs:154`: add `laplace: None` (the copies in `with_fluence`/`with_star` copy `t.laplace`)
- Test: `crates/system/src/moons.rs` test module (or its `*_tests.rs` sibling, as the file already does)

**Interfaces:**
- Produces: `Trial.laplace: Option<Traced<bool>>`, doc: "Whether this moon went through Laplace-like resonances: a moon of a 2:1 chain of three or more, not its innermost (Showman & Malhotra 1997's scope). `None` for a planet and a moon in no such chain." Only ever `Some(true)` (a leaf is recorded only for a member).
- Produces: `pub(crate) fn slot_links(slots: &[(Placed, Source)]) -> Vec<bool>` in `moons.rs`: slot `i` is linked to slot `i-1` iff it is `Source::Drawn(k)`, `placed.resonant`, and slot `i-1` is `Source::Drawn(k-1)`; slot 0 and asked slots are never linked.
- Produces: `pub(crate) fn laplace_members(links: &[bool]) -> Vec<bool>` in `moons.rs`: a chain is a maximal run of moons each linked to the one inside it; output `true` for every moon of a chain of three moons or more, except its innermost (legacy `resonance.rs:493-498`).
- Produces: code `moons.laplace` (`codes::LAPLACE`), doc "Whether the moon went through Laplace-like resonances (a 2:1 chain of three or more, not its innermost): drawn from the chain, or an archetype's input."
- Produces: `MoonPlacement.laplace: bool`, doc "In a Laplace chain, not its innermost: the archetype names resonant partners inside and around it (legacy-final `[moon.resonance]`)". `true` for `europa-like` (Io inside, Ganymede outside) and `ganymede-like` (Europa and Io inside); `false` for the others.

- [ ] **Step 1: Write the failing tests** (tier 1, pure)

```rust
#[test]
fn laplace_members_of_a_three_chain() {
    // Io-Europa-Ganymede, then Callisto out of resonance.
    assert_eq!(laplace_members(&[false, true, true, false]), [false, true, true, false]);
}
#[test]
fn a_pair_alone_has_no_laplace_member() {
    assert_eq!(laplace_members(&[false, true, false, true]), [false; 4]);
}
#[test]
fn a_replaced_neighbour_breaks_the_link() {
    // Drawn 0-1-2 all `resonant`; an asked moon took drawn 1's slot.
    // slots: [Drawn(0), Asked(0), Drawn(2) resonant] -> links [false, false, false]
    assert_eq!(slot_links(&slots), [false, false, false]);
}
#[test]
fn only_europa_and_ganymede_archetypes_are_laplace() {
    // over archetype::MOONS ids: laplace == matches!(id, "europa-like" | "ganymede-like")
}
```

- [ ] **Step 2: Implement** `laplace_members`, the `Trial.laplace` field, `MoonPlacement.laplace`, and the wiring:
  - In the giant regular-moon loop (moons.rs ~L2013), before the loop: `laplace_members(&slot_links(&slots))` gives the drawn members.
  - For each slot, the flag: drawn member → `trace.leaf(Code::of(codes::LAPLACE), true, Provenance::Drawn)`; asked moon whose `archetype::moon(id).laplace` → same leaf with `Provenance::Input`; else `None`.
  - `placed_moon` gains a `laplace: Option<Traced<bool>>` parameter, put on the `Trial`. Every other caller (rocky moons ~L1543, the captured moon ~L2128) passes `None`.
  - `archetype.rs` module doc (L46-48): `[moon.resonance]` is now ported as the `laplace` flag; the partners stay undrawn (D2).
- [ ] **Step 3 (after the window closes): run** `cargo nextest run -p system laplace` → PASS; `cargo build --workspace` → OK.
- [ ] **Step 4: Commit** `feat(system): keep a moon's Laplace-chain membership on its trial`

### Task 2: The tidal-episode unit in `terrain()`

**Files:**
- Modify: `crates/system/src/terrain.rs` (module doc L1-5, constants, `terrain()` ice branch L168-208, `codes::TERRAIN_SHARE` doc)
- Test: `tidal_episode` in a `#[cfg(test)]` module of `terrain.rs`; the `terrain()` cases next to the existing ones in `crates/system/src/planet/classify_tests.rs:355-420` (they build a `Bare` and call `crate::terrain::terrain`)

**Interfaces:**
- Consumes: `Trial.laplace` (Task 1).
- Produces: the four constants of Global Constraints, `pub const`, in `terrain.rs`.
- Produces: `pub(crate) fn tidal_episode(host: Kilogram, radius: Metre, a: Metre, age: Gyr, lid: Gyr) -> Result<Option<(Gyr, Fraction)>, InteriorError>`: episode age `age × TIDAL_EPISODE_AGE_SHARE`; `None` when that is `>= lid` or when the share is `< TIDAL_EPISODE_MIN_SHARE`; `NotAFraction` from `ice_lid_age_share`.

- [ ] **Step 1: Write the failing tests** (tier 1, inputs are published values: Jupiter 1.8982e27 kg, Ganymede R = 2634.1 km, a = 1.0704e9 m; Europa R = 1560.8 km, a = 6.709e8 m; NASA fact sheets)

```rust
#[test]
fn ganymede_episode_renews_its_light_terrain() {
    let (age, share) = tidal_episode(JUPITER, GANYMEDE_R, GANYMEDE_A, Gyr(4.57), Gyr(4.4)).unwrap().unwrap();
    assert!((age.0 - 2.0108).abs() < 1e-3);          // 0.44 × 4.57
    assert!((share.get() - 0.65).abs() < 1e-3);      // the tide at e = 0.07, about 0.30 W/m², is far above F½ (10 mW/m²)
}
#[test]
fn young_lid_keeps_one_unit() {
    // Europa's lid (< 0.1 Ga) is younger than any episode.
    assert_eq!(tidal_episode(JUPITER, EUROPA_R, EUROPA_A, Gyr(4.57), Gyr(0.09)).unwrap(), None);
}
#[test]
fn a_faint_episode_is_no_unit() {
    // A 100 km moon at 100 Jupiter radii: share under TIDAL_EPISODE_MIN_SHARE.
    assert_eq!(tidal_episode(JUPITER, Metre(1.0e5), Metre(7.1492e9), Gyr(4.57), Gyr(4.4)).unwrap(), None);
}
```

  Plus two `terrain()` tests on a hand-built icy moon `Bare` (follow the existing terrain test fixtures): with `laplace: Some(true)` → two units, `[TidalEpisode, IceLid]` when the episode share > 0.5, shares sum to 1 exactly, episode age < lid age; `rocky_moon_in_a_chain_has_one_unit` → a rocky `Bare` with `laplace: Some(true)` keeps one unit.

- [ ] **Step 2: Implement.** In the ice branch, once `(Renewal::IceLid, years)` is known and `bare.trial.laplace` is `Some`, call `tidal_episode(Kilogram::from(*trial.host_mass.value()), Metre::from(*radius.value()), Metre(trial.orbit.semi_major_axis.value().0 * ASTRONOMICAL_UNIT.0), *age.value(), no_older(years, *age.value()))` (the conversions of `planet/heat.rs:110-118`). With an episode:
  - episode unit: renewal recorded `TidalEpisode` from `[laplace]`; age recorded from `[renewal, age, laplace]`; share recorded (not a leaf) from `[laplace, host_mass, orbit.semi_major_axis, radius]`;
  - lid unit: as today, but its share recorded `1 − episode share` from `[episode share]`;
  - units ordered by share, largest first (legacy `icy_estimate`); the terrain draw leaf stays the lid's.
  - Without an episode: today's single unit, byte for byte.
  - Module doc: drop "and its tidal episode (a moon's, T2): every surface is one unit"; say an icy moon of a Laplace chain has two. `TERRAIN_SHARE` doc: "the whole surface, or a tidal episode's share and the rest".
- [ ] **Step 3 (after the window): run** `cargo nextest run -p system terrain tidal_episode` → PASS.
- [ ] **Step 4: Commit** `feat(system): leave a tidal-episode terrain unit on resonant icy moons`

### Task 3: Regression tests, engine 79, digests

**Files:**
- Modify: `crates/regression/tests/planets.rs:1758-1803` (`every_surface_has_one_terrain_unit`)
- Modify: `crates/regression/tests/moons_census.rs` (new tier-3 test)
- Modify: `crates/system/src/lib.rs:288` (ladder + `EngineVersion(79)`)
- Modify: `crates/regression/data/engine-digests.csv` (`system,79,macos,…` from tier 2; Linux lines from CI, by the main session)

- [ ] **Step 1:** Rename the tier-2 test to `every_surface_has_its_terrain_units`: one unit, or two when they are exactly `{TidalEpisode, IceLid}`; shares sum to 1 within 1e-12; ordered by share, largest first; no unit older than its planet. Keep its other assertions.
- [ ] **Step 2:** Add tier-3 `asked_moon_terrain` (`#[ignore = "heavy: draws 4 moon archetypes over 8 seeds"]`) over `MOON_SEEDS`, ported from legacy `ganymede_has_grooved_terrain`, `callisto_has_one_old_unit`, `europa_and_io_stay_young` (legacy `surface_age.rs:491-539`), legacy's 3.0 Ga of 4.57 written as the share 0.65 of the moon's age (asked systems carry no age): ganymede-like two units, the `TidalEpisode` share in `0.4..=0.8`, its age `0.44 ×` the moon's age (1e-9), the other's `>= 0.65 ×` it; callisto-like one unit `>= 0.65 ×` its age; europa-like one `IceLid` unit `< 0.3` Ga; io-like one unit, not `TidalEpisode`. Also print, over `FREE_SEEDS`, how many drawn icy moons carry an episode (legacy: 58 of 449, 13 %). If the europa/io legacy bounds fail for reasons outside this change, report it, do not loosen them.
- [ ] **Step 3:** `ENGINE_VERSION = EngineVersion(79)` with the ladder line `/// 79: #965/#566: a tidal-episode terrain unit on icy moons of a Laplace chain (asked europa-like and ganymede-like included). (78 is another change's.)`
- [ ] **Step 4 (after the window): run** `mise run test` → tiers 1 and 2 pass except the digests; update the `system,79,macos` line as the failing tier-2 digest test prints it (`golden_digests` in `tests/planets.rs`); `mise run engine:digests` → OK. Note whether the world digest moved (it should not: no world code change).
- [ ] **Step 5: Commit** `test(regression): pin the tidal-episode unit and raise the system engine to 79`

### Task 4: Science docs and translation

**Files:**
- Modify: `docs/science/impact-craters.md:948-1002` (and the mentions at L220, L944)
- Modify: `docs/science/po/fr.po` (the matching msgids, ~L68845, L70550-70651)

- [ ] **Step 1:** Rewrite the section "A past tidal episode renews part of a resonant moon (Ganymede)" for the rewrite: drop "Legacy only"; the which/how-much as in Global Constraints with their sources; the when is now the declared calibration 0.44 for every moon, its source unchecked (say so), and T4 (#606) may replace it; no `AGE_SPREAD`; asked `europa-like` and `ganymede-like` carry the flag as an input (#566); give the tier-3 census numbers the main session pastes (Ganymede's ages, the drawn share). Point code references at `system::terrain`.
- [ ] **Step 2:** Update `fr.po` for every changed msgid (same glossary as the book; `mise run docs:check` passes).
- [ ] **Step 3 (after the window): run** `mise run docs:check` and markdownlint → OK.
- [ ] **Step 4: Commit** `docs(science): document the rewrite's tidal-episode unit`

### After the tasks (main session)

- `branch-reviewer` on the branch against this plan and the #965 comment.
- In an announced window: `mise run test:heavy` (paste the oracle and the census into the PR), `mise run test:heavy:reference` for generation-time.
- `pr-shepherd`: PR into `main`, `Closes #965`, `Closes #566`; Linux digest lines from CI.
