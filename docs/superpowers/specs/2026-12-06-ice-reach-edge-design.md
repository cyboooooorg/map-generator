# Ice at the coldest end, as far as the water reaches (#1018)

## Context

The system caps a planet's water ice by the reach of its ice sheets,
`inventory / (ρ_ice · 4πR² · ICE_SHEET_THICKNESS)` ("The ice reach",
`docs/science/planet-atmospheres.md`). Until now it applied that reach as
a uniform thinning:

- `science::surface::cover` multiplied the climate's ice area and its
  share of the light by the reach;
- the energy balance's co-albedo "under ice" (`Ice::Full` in
  `ClimateBody::linear`) went through the same `cover`, so it was diluted
  by the reach;
- the published `ZonalClimate.ice_edge` was the uncapped edge, the
  published `ice_share` the capped share.

The map reads the edge. When no water cycle runs, `world::surface::layers`
ices every land cell inside it, so a Mars-like with a `Global` edge and a
reach of 2.1 % ices all of its land (#1018). No body on main takes that
path today (study 60 of the Wiki: the 100 bodies without a cycle are all
in a runaway), so the fault is latent. It still matters for #855's worlds
and for airless bodies with water.

Study 60 (`60-ice-reach-placement`) holds the sources, the measurements
and the user's decisions of 2026-12-06: option S, in depth (S2), with two
edges.

## Decision

1. **The ice lies at the coldest end.** When the climate's ice extent
   covers more than the reach, the ice is one zonal region of area
   `reach` at the coldest end of the annual-mean profile:
   - polar caps `Cap(1 − reach)` when the extent is a cap, or when it is
     `Global` and the ice-free profile's colder end is the pole
     (`Annual::orientation`);
   - an equatorial belt `Belt(reach)` otherwise.

   Its share of the light is the exact moment of the annual insolation
   over that region (`AnnualInsolation::moment`), as for any extent.
   Sources: Leconte et al. 2013, Turbet et al. 2016, Wordsworth et al.
   2013 ("the primary factor in the H2O ice distribution is the annual
   mean surface temperature distribution").
2. **The ice is pure.** The co-albedo under ice is the albedo of a disc
   wholly under ice, not diluted by the reach. The ice-albedo feedback
   then acts on a cap of pure ice, and the rest of the region the climate
   would ice is cold bare ground. The co-albedo steps at the sheets'
   edge, not at the line, in the branch of edges too (`Annual::mean_at`):
   past the reach the line moves with no more feedback, so a planet with
   little water has no unstable branch and no snowball threshold of its
   own.
3. **Two edges.**
   - `ice_edge` becomes the profile's **ice line**: where the annual-mean
     profile solved under the capped ice crosses the ice-line temperature
     (`ICE_LINE_TEMPERATURE`, -5 °C, a calibration of study 24). Sea ice and the ocean
     transport read it: a sea freezes where it is cold, whatever the
     sheets.
   - A new `ice_sheet_edge` is the edge of the ice sheets (the capped
     region). The albedo, the seasonal profile and the land ice of a
     world with no water cycle read it.
   - When the water reaches farther than the climate's ice, both edges
     are the extent's edge, bit for bit. A body whose reach is 1 is
     unchanged.
4. **One code path for the reach.** `science::surface::ice_reach(water,
   radius)` computes it, once. The annual balance caps its extent with
   it, and `cover` caps only the ice it is given whole (`Ice::Full`, the
   frozen start, and `Ice::Locked`).

## Design

### science

- `surface::ice_reach(water: Kilogram, radius: Metre) -> Fraction`,
  moved out of `cover` (same law, same `Source:`).
- `energy_balance::annual`:
  - `Annual` gains `reach: Fraction` (1 for the tests' Earth).
  - `Annual::ice(&self, mean, ins) -> AnnualIce` returns
    `AnnualIce { sheets: IceExtent, line: Edge }`.
  - `line` is the root of `T₀(x_s) = mean` on the stable branch, with
    the co-albedo stepping at `sheet(x_s)`: `x_s` itself within the
    reach, `max(x_s, 1 − reach)` for caps and `min(x_s, reach)` for a
    belt past it. One code path gives the branch, `T_cov`, `T_free` and
    the line.
  - `sheets` is the region under the line cut to the reach at its colder
    end, with its exact moment of the light; `extent` is `ice(..).sheets`.
  - With a reach of 1 every value is unchanged, bit for bit.
- `energy_balance::seasonal` takes the `AnnualIce`: the sheets set the
  co-albedo, the sea takes the land column's capacity inside the line.
- `surface::cover`:
  - `Ice::Extent` is taken as given, since it is already capped.
  - `Ice::Full` lays `(reach, reach)`, as today.
  - `Ice::Locked` lays `min(ice_line_share, reach)` weighted by
    `locked_sunlit_ice` of that capped area: the night side first.
  - A new `Ice::Pure` lays `(1, 1)` uncapped on a wet body: the ground
    of the co-albedo under ice.

### system (engine 37)

- `ClimateBody::linear` takes its ice co-albedo from `Ice::Pure`.
- `ClimateBody::annual` sets the reach (`ice_reach(water, radius)`);
  `ClimateBody::ice_extent` returns `annual.ice(t, ins)`, and `ice()`
  wraps `sheets` in `Ice::Extent`.
- `ZonalInputs` gains `line: Edge`. `extent` is the sheets, with no
  second `cover` call.
- `chain.rs` gives `ocean_transport` the line, and the seasonal solve
  the sheets and the line.
- `record::zonal` records:
  - `ice_sheet_edge` (`planet.surface.zonal.ice-sheet-edge`, caused by
    the balance's inputs, as the edge was, plus the water and the
    radius);
  - `ice_edge` (the line, caused by the same inputs plus
    `ice_sheet_edge`: the profile it crosses is solved under the
    sheets);
  - `ice_share` (caused by `[ice_sheet_edge]`); the profile and the
    water cycle's surface light cite `ice_sheet_edge`.
- `frozen_start` keeps `Ice::Full`, so its numbers are unchanged.

### timeline

- `ZonalClimate.ice_sheet_edge: Traced<IceEdge>`, in `traced_fields!`.
  The docs of `ice_edge` (the profile's ice line) and `ice_share` (the
  sheets' area) are updated, and so is the timeline README. Timelines
  are caches invalidated by the engine version: no migration.

### world (engine 15)

- `climate::Forcing` gains `ice_sheet_edge`. The `else` branch of
  `surface::layers` reads it. `climate.sea-ice` keeps `ice_edge`.

## Tests (first)

Tier 1:

- `science`:
  - A `Global` extent at a reach of 0.02 becomes `Cap(0.98)` under a
    tilt whose profile is cap-oriented, and `Belt(0.02)` under one that
    is belt-oriented. In both, share = 0.02 and sunlit = the moment over
    the region (definitions).
  - An extent within the reach is returned bit for bit, with line =
    edge.
  - A reach of 0 gives no ice.
  - The line of a capped profile is where the profile crosses the line
    temperature, checked by evaluating the profile on either side.
  - `cover`: `Pure` is not capped, `Extent` is taken as given, and
    `Locked` is capped at the reach.
- `system`: `earth_ice_share_stays_in_its_band` is unchanged (reach 1).
- `world`:
  - With no cycle and `ice_sheet_edge = Cap(0.98)`, only the cells past
    0.98 are ice, even under a `Global` `ice_edge`.
  - Sea ice follows `ice_edge`.
  - `Forcing::read` reads the new field.

Tier 2: `PINNED_ICE` (134/768, MGS 20230 b, reach 1), the vegetation fit
and the references are expected not to move: their ice-bearing body has
a reach of 1, and the other bodies are in a runaway. Any move is
explained in the PR. The contract test of `ZonalClimate`'s fields is
updated.

Tier 3: the boil tests' planets (`heavy_tests.rs`) had small polar
caps that the reach used to thin; pure, they raise the first runs' Bond
albedo out of the boil band. The tests move to a 50° obliquity, a test
definition (`BOIL_OBLIQUITY`), where the profile at 288 K holds no ice.

Tier 3 also gets a census `the_ice_reach_census` prints, for the Mars-likes 1 to
12 and the default seeds' bodies with an ice edge, the line, the sheets,
the share and the reach, before and after. The probe of study 60 stays
the reference for the cut-cycle case.

## Documentation

- `docs/science/planet-atmospheres.md`: "The ice reach", "Bond albedo"
  and "Ice weighted by sunlight" (the cap at the coldest end, the pure
  ice, the two edges, the departures), citing study 60.
- `docs/science/energy-balance-climate.md`: the ice line against the
  sheets' edge.
- `docs/science/surface-layers.md`: the land ice with no cycle.
- `crates/timeline/README.md`, `crates/system/README.md`,
  `crates/world/README.md`.

## Out of scope

- Ice on cold high ground under a thick air (zonal profile only).
- Basal melting and ice flow.
- The vapour-pressure criterion (open, study 60).
- The locked rotator's own profile (#604).
