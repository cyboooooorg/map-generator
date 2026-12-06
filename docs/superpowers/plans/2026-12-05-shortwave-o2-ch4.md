# Plan: O₂ and CH₄ in the shortwave table (#955)

Issue #955 (track T11, #757); study: Wiki study 57
(`57-shortwave-missing-absorbers`). Branch `fix/955-shortwave-o2-ch4` from
main `0637749c`. System engine 27 (26 went to #995, merged first; 27 agreed with mapgen3).

## Why

On RFMIP's field and on CKDMIP's 50 profiles, the shortwave column heats
the lower stratosphere 3 % (10 hPa) to 17-19 % (100 hPa) under LBLRTM.
Study 57 splits the gap: O₂'s bands (A, B, 1.27 µm, about 0.05 K/day from
9 to 150 hPa) and CH₄'s bands (3.3, 2.3, 1.66 µm, about 0.022 K/day) are
not in the shortwave at all. Water's and CO₂'s near infrared are right.

## Decisions (the user's, 2026-12-05)

1. The shortwave table reaches 0.6 µm instead of 0.7 µm (O₂'s B band at
   688 nm, γ band at 628 nm; water's weak visible lines come with it).
2. Four more sets: CH₄ broadened by air, CH₄ by itself, O₂ by air, and
   ozone's lines by air (4 → 8; ozone's 4.7 and 3.3 µm bands heat 9 hPa
   by 0.017 K/day line by line, which the shortwave's cross-sections,
   0.2 to 1.1 µm, leave out). `shortwave.bin` grows from 1.8 MB to 4.3 MB.
3. O₂'s collision-induced pairs (HITRAN `O2-O2_2024`, `O2-N2_2024`) past
   5000 cm⁻¹ enter the smooth part of the shortwave.
4. The random overlap is generalised from three gases (ozone × CO₂ ×
   water) to a list, thin gases merged as today; its cost is measured
   early and brought to the user if it exceeds today's 62 ms per heating
   (release, Earth's clear column) clearly.

The light past 5 µm (#988) and the diffuse light's slant (#989, 1.66
against line-by-line codes' 2) are out of scope; ozone's Chappuis band
stays in its cross-sections, which hold within 1 % (Wiki study 57
§ 4b-4c).

## Tasks

### 1. The table (`tools/opacity-table`, data)

- `fetch.sh`: O₂ lines (HITRAN molecule 7, global ids 36-38) and their
  partition sums; CH₄'s lines to the new top; water's and CO₂'s lines to
  the new top (they stop at 14 250 cm⁻¹ today).
- `Set::O2` (air-broadened, flat pedestal as water and CH₄), O₂'s
  isotopologues, CH₄ and O₂ read under `--shortwave`,
  `SHORTWAVE_SETS` = CO₂, water foreign, water self, CO₂ self, CH₄,
  CH₄ self, O₂; `SHORTWAVE_FROM_UM` 0.6 and its edge test.
- O₂'s pairs per bin of the table, at the pairs' temperatures, as the
  water continuum is binned into it today (a new section of the file;
  the magic moves to `MGSWCK02`).
- Check: the old four sets on the old 147 bins come out as in the
  committed `shortwave.bin` (or the differences are explained: HITRAN
  serves updates).

### 2. The science crate

- `ktable.rs`: 7 sets, the set indices of the shortwave file, the pairs'
  section.
- `shortwave.rs`: `LevelAbsorption` and `fill` take CH₄ and O₂ from
  `Level.gases`; the smooth part takes O₂'s pairs; `walk` overlaps a list
  of gases.
- `column_beyond.rs`: the same gases and pairs in the infrared's sum past
  5000 cm⁻¹, so that one table gives one absorption.
- Tests first: the table's edges and sets; O₂'s and CH₄'s heating on
  CKDMIP's median profile against study 57 § 4's figures (to the
  attribution's precision); the RFMIP heating test prints the new gap.
  No test window and no fitted value moves without the user.

### 3. Measurements, docs, version

- Cost of a heating (release, three runs), tier 1 three times alternating
  with main, tier 2's rise.
- RFMIP's gap by layer, Earth settled on both loops, the upper-air census,
  `CLOUD_EMISSIVITY` and `CLOUD_ALBEDO` by their own methods.
- Study 57 completed (§ 6: the B band and the pairs measured, the
  branch's results), shown to the user before it is pushed.
- `OPACITY.md` (sources, SHA-256, size, layout), `docs/science/`
  (radiative-transfer, ozone, longwave-absorbers, planet-atmospheres),
  the READMEs; `ENGINE_VERSION` of `system` to 27 (26 went to #995).
- develop with the oracle (before and after, same base), 2:1
  projections, `mise run test:heavy` and the census in the PR.

## What was built (2026-12-06)

- The table reaches 0.6 µm (159 bins), on **9 g-points** (the shortwave
  only; the infrared keeps 8: CH₄'s 3.3 µm band needs the finer split
  near $g = 1$, +10.6 % with 8 points, +5.0 % with 0.995 added, -2.3 %
  converged), 8 line sets and O₂'s pairs (`MGSWCK02`, 4 559 492 bytes).
  The table's own g-points are read from the file.
- The shortwave's random overlap takes a list of gases.
- `CLOUD_ALBEDO` 0.317 to 0.323; the under-ice co-albedo is pinned again
  at 0.476; Earth's moist plateau is measured again; the steam window's
  test is now an upper bound. Wiki studies 57 and 41 are corrected.
- Cost: one heating 100 to 119 ms on the probe (61 ms on main by study
  56's measure). The release cost was brought to the user, as decision 4
  asks.
- System engine 27, with its doc comment. The science page is
  `docs/science/radiative-transfer.md`, "Oxygen, methane and ozone's
  lines in the shortwave (#955)".
- Still open: `SNOWBALL_WARM_BAR` and the other fits are measured in the
  PR, not changed here; the diffuse light's slant (#989) and the light
  past 5 µm (#988).
