# W4a: seasonal statistics and the Köppen-Geiger class

Issue #861, step 45 of T0 (#602). The rules are those of
[What climate class is it, on a year that is not Earth's?](../../science/climate-classes.md)
and [Wiki study 48](https://github.com/cyboooooorg/map-generator/wiki/48-koppen-off-earth),
settled by #827 (PR #906). This design does not revisit them. It only
decides what the map stores and how it shows it.

## Intent

Give every land cell of a world its Köppen-Geiger class, so that W4b
(surface layers) and W4c (named biomes) have something to derive from,
and the legacy oracle can compare climates. Store the seasonal
statistics the class is computed from too: the viewer will show them
later (the user's choice, 2026-12-02).

## Goals

- A categorical field `climate.koppen` per cell: the 30 classes of
  Beck et al. (2023), Table 1, under the rules of the page.
- The seasonal statistics the class needs and the map does not store
  yet, stored per cell.
- A PNG ramp and a legend in Beck et al. (2023)'s colours.
- Tier-1 tests on constructed cases, tier-2 checks on the shared
  reference planets, a tier-3 census of the main groups on the
  earth-like worlds against Beck et al. (2023)'s 1991-2020 map.

## Non-goals

- No air temperature: the ground's stands for it (#907).
- No class for a tidally locked world (#604) or a world without a water
  cycle.
- No change to the season of 121.75 days on long years (#908).
- No named biome, no surface layer (W4b, W4c).
- No translation of the class names: the symbols (`Af`, `Cfb`) are
  international codes, emitted as they are.

## Anti-goals

- A second code path for a value already stored: the class reads the
  same per-cell reduction as the stored fields.
- A threshold without `Source:` or `Definition:`.
- A tolerance invented for the census: it prints, it does not judge.

## Approaches

1. **The class only.** One field. MAT, Thot, Tcold, the mean and the
   driest precipitation are already stored. The other inputs would be
   computed and dropped. The smallest change.
2. **The class and the statistics it needs** (chosen by the user,
   2026-12-02). Six more fields, so the viewer can later show why a
   cell has its class (the warm season, which half is summer, the dry
   season).
3. **The twelve steps in full.** Twelve temperature and twelve
   precipitation fields per cell. Rejected by the architecture design
   (§ Surface layers: "about ten fields, not twelve full months").

## What is stored

New fields, next to the six of W3 (`climate.temperature.mean`,
`.warmest`, `.coldest`, `climate.precipitation.mean`, `.wettest`,
`.driest`), which keep their meaning:

| Code | Type, storage | Unit | Meaning |
| --- | --- | --- | --- |
| `climate.summer` | U8, categorical, exact | — | 0 when steps 0-5 are the cell's summer, 1 when steps 6-11 are (also at an exact tie) |
| `climate.warm-season` | F32, exact | day | t10 = n10 × max(P, 365.25 d)/12, n10 the steps above 10 °C |
| `climate.precipitation.summer-mean` | F32, U16 over `PRECIPITATION_RANGE` | kg m⁻² s⁻¹ | mean flux over the summer half |
| `climate.precipitation.summer-driest` | same | kg m⁻² s⁻¹ | driest step of the summer half (Psdry) |
| `climate.precipitation.summer-wettest` | same | kg m⁻² s⁻¹ | wettest step of the summer half (Pswet) |
| `climate.precipitation.winter-driest` | same | kg m⁻² s⁻¹ | driest step of the winter half (Pwdry) |
| `climate.precipitation.winter-wettest` | same | kg m⁻² s⁻¹ | wettest step of the winter half (Pwwet) |
| `climate.koppen` | U8, categorical, exact | — | 0 no class, 1-30 Beck et al. (2023)'s codes |

Notes:

- The summer share of the 70 % rule is
  `summer-mean / (2 × precipitation.mean)`; the winter mean is
  `2 × mean − summer-mean`. Storing the summer mean rather than a share
  needs no rule for a cell with no rain at all.
- `climate.warm-season` is stored exactly in `f32`: no published range
  bounds it (it scales with the orbital period), so no U16 range is
  invented.
- `climate.summer` and `climate.warm-season` need only the temperature:
  they are stored on a world without a water cycle too. The five
  precipitation fields and the class need the rain.
- The stored precipitation fields are clamped to `PRECIPITATION_RANGE`
  as W3b's are, and counted in the same clamp note. The class is
  computed from the unclamped values (the clamp is a storage limit).

## The class codes

Beck et al. (2023)'s `legend.txt` (archive `koppen_geiger_tif.zip`,
figshare 10.6084/m9.figshare.21789074), with its colours:

| Code | Class | RGB | Code | Class | RGB |
| --- | --- | --- | --- | --- | --- |
| 1 | Af | 0 0 255 | 16 | Cfc | 50 200 0 |
| 2 | Am | 0 120 255 | 17 | Dsa | 255 0 255 |
| 3 | Aw | 70 170 250 | 18 | Dsb | 200 0 200 |
| 4 | BWh | 255 0 0 | 19 | Dsc | 150 50 150 |
| 5 | BWk | 255 150 150 | 20 | Dsd | 150 100 150 |
| 6 | BSh | 245 165 0 | 21 | Dwa | 170 175 255 |
| 7 | BSk | 255 220 100 | 22 | Dwb | 90 120 220 |
| 8 | Csa | 255 255 0 | 23 | Dwc | 75 80 180 |
| 9 | Csb | 200 200 0 | 24 | Dwd | 50 0 135 |
| 10 | Csc | 150 150 0 | 25 | Dfa | 0 255 255 |
| 11 | Cwa | 150 255 150 | 26 | Dfb | 55 200 255 |
| 12 | Cwb | 100 200 100 | 27 | Dfc | 0 125 125 |
| 13 | Cwc | 50 150 50 | 28 | Dfd | 0 70 95 |
| 14 | Cfa | 200 255 80 | 29 | ET | 178 178 178 |
| 15 | Cfb | 100 255 80 | 30 | EF | 102 102 102 |

Code 0 is "no class": every sea cell (`relief.sea` = 1), since Beck et
al. classify land only and the map's sea temperature is the water's.
A land cell of a world with a class always gets one of 1-30: the
criteria cover every case.

## Where the code goes

- **`science::koppen`** (new): the criteria as a pure function of a
  cell's statistics in Earth units (°C, mm per Earth month, mm per
  year, days), returning a `Class` (an enum with Beck's code and its
  symbol). Every threshold of Table 1 (18, 10, 0, 22, −38, 60, 100,
  25, 40, 3, 10, 70 %, 2, 14, 28, 5, 10 and the 121.75 days) carries
  `Source:` (Beck et al. 2023, Table 1, or the page's rule); the
  conversions (273.15 K, 30.4375 d = 365.25/12, 1 kg m⁻² = 1 mm) carry
  `Definition:`. `JULIAN_YEAR_DAYS` is reused.
- **`world::climate`**: `Forcing` gains the orbital period, read in
  `Forcing::read` from `state.orbit.period`. The per-cell reduction of
  `fields.rs` is extended so that one pass over a cell's twelve steps
  gives the stored statistics and the inputs of `science::koppen`;
  `fields`, `precipitation_fields` and the class all read it. Nothing
  recomputes a mean, an extreme or a half.
- **`cli`** (`climate_outcome`, `crates/cli/src/world.rs`): inserts the
  new fields; the `--field` help lists them.
- **`adapters::png`**: `Ramp::koppen()`, 31 stops at the integers 0-30
  (0 the sea colour of `Ramp::sea_ice`, 1-30 Beck's colours with a
  `Source:` comment); `ramp_for` maps `climate.koppen` to it and
  `climate.summer` to a two-colour ramp. The projection already takes
  the mode of a categorical field, so a pixel is always one class.
  Ramps for the new continuous fields: the precipitation fields reuse
  `Ramp::precipitation()`; `climate.warm-season` gets its own ramp
  (a display choice).
- **Legend**: the CLI's legend (the ramp's stops) gains the class
  symbol for each stop of `climate.koppen`, taken from
  `science::koppen::Class`, so the symbols have one source.

## What the map shows where the class means nothing

- A sea cell: code 0, the sea colour.
- A tidally locked world: no climate field at all, the existing note
  `world.climate.no-zonal-profile`.
- A world without a water cycle: no precipitation field and no class,
  the existing note `world.climate.no-water-cycle`; `climate.summer`
  and `climate.warm-season` are stored. Asking for `climate.koppen`
  there gives the existing missing-field error.

## Versions

- `world::ENGINE_VERSION` goes from 6 to 7 (its History line: "7 =
  seasonal statistics and the Köppen-Geiger class"). Cached worlds of
  engine 6 are evicted, never migrated.
- The world codec (`MGWORLD2`) already stores U8 categorical and F32
  exact fields: its format does not change. No system engine change.

## Tests

- **Tier 1** (`science::koppen`): one case per class built from
  published values, and the edges of the page: Thot exactly 10 °C (E),
  Tcold exactly 0 °C (D) and 18 °C (A if not B), the summer halves
  exactly as warm (steps 6-11), s and w both true (w when the summer is
  wetter, s at a tie), t10 at exactly 121.75 days, a short year
  (40 days: the window is 365.25 days) and a long year (30 years: one
  warm step is enough for b). A world without seasons ends in f.
- **Tier 1** (`world::climate`): the reduction on constructed `Steps`
  and `Rain` (the halves, the summer mean, t10 from the period).
- **Tier 2** (`crates/regression/tests/planets.rs`, the shared
  references on `CHECK_GRID`): every land cell of a world with a class
  has a code 1-30, every sea cell 0; the class agrees with the stored
  statistics (an E cell has Thot ≤ 10 °C, a D cell Tcold ≤ 0 °C, and so
  on); a world without a water cycle has the temperature statistics and
  no class.
- **Tier 3** (`crates/regression/tests/climate_census.rs`,
  `the_koppen_census`): on the earth-like 15 km worlds, the
  area-weighted share of land in A, B, C, D and E, printed next to Beck
  et al. (2023)'s 1991-2020 map. No assertion on the shares beyond their
  sum. The reference, computed from the archive's 0.1° map with cos φ
  area weights (the 1 km map agrees within 0.6 points):

  | Group | Share of land, % |
  | --- | --- |
  | A | 20.7 |
  | B | 28.5 |
  | C | 12.3 |
  | D | 24.1 |
  | E | 14.4 |

  Without the land south of 60° S (Antarctica) the shares are A 22.5,
  B 31.1, C 13.5, D 26.3, E 6.7. The census prints
  both, since an earth-like world need not have a polar continent.

## Documentation

- `docs/science/climate-classes.md`: "Left to W4a" becomes "In the map",
  with the stored fields, the codes and the colours, and the census
  reference with its computation; Beck et al. (2023)'s data archive
  under Sources.
- `crates/world/README.md`: the new fields, engine 7.
- CLI `--field` help and its test.

## Calls made after the builder check

My calls, settled after a builder's read of this design:

- **Temperature out of range.** When `climate::fields` fails with
  `TemperatureOutOfRange`, no temperature field is stored today. Then
  none of the eight new fields is stored either (the halves need the
  temperature); the existing out-of-range note explains it. No new note.
- **Data flow.** Two reductions and a combiner. The temperature
  reduction gives, per cell, the mean, the extremes, the summer half and
  t10 (it needs the period). The rain reduction takes the summer halves
  and gives the mean, the extremes, the summer mean and the half
  extremes. The class combines the two reductions' unclamped values.
  `fields` and `precipitation_fields` change shape accordingly.
- **Every cell.** All statistics are stored for every cell, sea
  included; only the class is 0 on the sea.
- **MAT** is the mean of the twelve step temperatures, in °C.
- **The period.** `PlanetState.orbit.period` is always present; no new
  error.
- **The clamp note** still counts the cells whose wettest step is
  clamped: a half's wettest step is never above the year's, so it
  covers the new fields.
- **Tier-2 agreement** checks the class against the in-memory reduction
  (unclamped, unquantized), not against stored fields: the 16-bit step
  (0.065 K) would blur the 10 °C and 0 °C edges.
- **Cache hit.** The world is cached whole; nothing is re-derived.
- **Legend.** The CLI's summary gains a `labels` array,
  `[value, "Af"]`, present only for `climate.koppen` and skipped when
  empty, so the other fields' JSON does not change. The CLI looks the
  symbol up in `science::koppen::Class`.

## Left to the builder

- The ramp of `climate.warm-season` (a display choice).
- The exact shape of the shared reduction in `fields.rs`.

## Departures from this design

Recorded when the code was written:

- **The period** goes from `state.orbit.period` to `climate::seasons`
  as an argument; it does not travel through `Forcing`, which the map
  generator reads for physical forcings only and which would then change
  the timeline contract for one number.
- **The rain** is reduced by two functions: `wetness` (the year: mean,
  wettest, driest) and `halves` (the half-years, which need the summer
  from the temperature reduction). A world whose temperature is out of
  range has no summer, so it keeps its three year precipitation fields
  and gets none of the five half-year fields nor a class.
- **The dry-world case** (no water cycle: temperature statistics, no
  class) is checked by the CLI's tier-1 test, not in tier 2: no shared
  reference is known to have a zonal profile without a water cycle, and
  tier 2 may not generate a system of its own.
