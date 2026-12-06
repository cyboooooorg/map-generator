# Sublimation of the snowpack (#979): design

Issue: [#979](https://github.com/cyboooooorg/map-generator/issues/979).
Study: [Wiki study 50, § 2.5](https://github.com/cyboooooorg/map-generator/wiki/50-surface-layers#25-sublimation-of-the-pack-issue-979).
Reference page: `docs/science/surface-layers.md`, "Snow that turns to
vapour". Decisions: user, 2026-12-05 (study 50, § 8, decision 13).

## Problem

`science::surface::snowpack::snow_year` marks a cell perennial when its
pack ends the year larger than it started. Below 0 °C nothing melts and
the pack has no other loss, so any snowfall makes ice: 10 Mars-like
bodies of 12 have ice on 99 % of their land or more in the W4b oracle.

## Decision

Add the free-convection sublimation of Schorghofer (2020), Eqs. 19 and
29-30 (his adopted buoyancy, which diverges as p_w nears p₀), C = 0.14,
to the pack (user, 2026-12-05, after review):

- dry far field: the vapour density is the saturation density over ice
  at the temperature (`science::water::sublimation_pressure`);
- no thermal buoyancy, no wind, no diurnal cycle;
- the flux is zero when the dry air is lighter than water vapour
  (Δρ/ρ ≤ 0) or when the air has no dry gas (its vapour is
  supersaturated over the ice); it grows without bound as the vapour
  pressure nears the surface pressure, and is unbounded (the whole pack
  goes) at and beyond it;
- each step sublimates the expectation of the flux over the days below
  0 °C of its logistic temperature (σ = 3 °C), times its length; melt
  keeps the days above.

Transport properties of the dry air (the partial pressures without
water, renormalised):

- viscosity of each gas: Chapman-Enskog, Svehla (1962) Eq. 1, with the
  collision integral of Neufeld, Janzen & Aziz (Poling et al. 2001,
  Eq. 9-4.3) and Svehla's Table I(a) σ and ε/k; the air's by Wilke
  (Poling Eqs. 9-5.13 to 9-5.15); ν = η / ρ with ρ = p M / (R T);
- diffusivity of vapour: Burgess (2024) fits for N₂ (also used for O₂
  and Ar) and CO₂; Fuller (Poling Eq. 11-4.4, Table 11-1) as a ratio to
  N₂ for CH₄ and NH₃ and to CO₂ for SO₂; Blanc's law (Poling Eq.
  11-7.4) in the mixture; D ∝ 1/p.

No factor is fitted to the laboratory rates. Without wind and the
diurnal cycle the law is low; its dry far field makes it high near the
frost point (about a fifth at 210 K on Mars): it is a bound neither
way.

## Where the code goes

| Piece | Crate, module |
| --- | --- |
| Gas viscosity, Wilke mixture, vapour diffusivity, Blanc | `science`, new `science::transport` |
| Free-convection flux, the per-planet table of the step's expected sublimation | `science::surface::sublimation` (new) |
| The pack's loss | `science::surface::snowpack` (`SnowStep` carries the step's sublimation) |
| Wiring: the table built once per world from `Forcing` (pressure, air, gravity) | `world::surface::fields` |

`world` reads only physical forcings (pressure, the air's partial
pressures, gravity), never the kind of the central object, and sends
nothing back to the system engine.

### The table

The flux depends on the temperature only, for a given planet, so the
step's expected sublimation per day depends only on the step's mean
temperature. `Sublimation::new(pressure, air, gravity)` tabulates it
once over the range of step temperatures and `per_day_mm(celsius)`
interpolates; this keeps the per-cell cost to a lookup. The table's
step is a `Definition:` with its interpolation error checked in a test
against the direct quadrature. The quadrature (points over the
logistic's cold side) is a `Definition:` too.

### The pack

Each `SnowStep` carries `sublimation_mm`, the step's expected
sublimation, filled by the caller from the table. In each step:
`pack += snowfall`, then `pack -= min(pack, melt +
sublimation)`. The snow-day share of a step that empties uses the sum as
its potential loss. A step with an unbounded sublimation empties the
pack and counts no snow day after the snowfall.

## Versions and compatibility

- World engine version: 12 (#634 took 9 and #984 11 before this merged;
  10 was reserved for #979 and left unused).
  System engine unchanged.
- Stored worlds are caches, invalidated by the version; nothing is
  migrated.

## Tests (tier 1, expected values from sources)

- Viscosities against Svehla's Table III (computed values for N₂, CO₂,
  at the table's temperatures), Lemmon & Jacobsen (2004) for N₂ and air
  and Fenghour et al. (1998) for CO₂ at 300 K, within the sources'
  stated accuracy.
- Diffusivities against Hellmann's (2019) H₂O-CO₂ values (his Table 4,
  250 to 298.15 K) and the single H₂O-N₂ value Burgess (2024) prints at
  298 K, not the fit evaluated against itself (the TN has no table of
  Hellmann's values).
- Flux: zero for an air lighter than vapour; unbounded at p_w ≥ p_0;
  below Chittenden et al.'s (2008) 0.68 mm h⁻¹ at −15 °C, at 600 and
  1000 Pa (the chamber's pressure was not read), and above a tenth of
  it; in Earth's air at −10 °C, the same order as Stockert et al.'s
  (2025) 0.08-0.15 mm d⁻¹.
- Snowpack: a cold year whose snowfall is below its sublimation is not
  perennial; the existing tests still pass (`a_cold_wet_year_is_perennial`).

## Checks at the end of the branch

- The vegetation fit (AI₅₀ 0.135, slope 4.23) is on WorldClim and CGLS,
  not on the engine: it does not move. Check the constants and the
  appendix scripts are untouched.
- Tier-3 census: the perennial ice of the reference Earth-like worlds
  (21.0 % before, Earth 12.5 %).
- Oracle: the Mars-like ice share (10 of 12 at ≥ 99 % before), and 2:1
  projections of Mars-like and Earth-like bodies.

## Departures (in the page)

No wind, no diurnal cycle, dry far field; outside about 10 Pa to a few
tens of bars; H₂O-CO₂ below 250 K extrapolates Burgess's fit; the
Lennard-Jones model fits polar gases worse. The snowfall excess on
Mars-like bodies stays for #983.
