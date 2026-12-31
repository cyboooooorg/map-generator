# How does water find its way to the sea?

Seen from: the map's drainage, cell by cell, once #408 routes the rain
of [Where does the rain fall?](precipitation.md), less the evaporation
of [What covers the ground?](surface-layers.md), down the relief to
the sea. The study behind this page is study
[80](https://github.com/cyboooooorg/map-generator/wiki/80-flow-routing-and-runoff)
of the Wiki, the hydrology literature study of track T1 (#603).
[In the app](#in-the-app) says what the map does with it.

## Short answer

Water runs downhill, but a height grid has pits, flat floors and only
eight directions to choose from. The map first fills every pit to the
level where it spills (Barnes et al. 2014b), then gives each flat a
gentle slope towards its outlet and away from higher ground (Barnes et
al. 2014a), without changing a single height. Each cell then shares its
water among all its lower neighbours, more to the steeper ones
(Freeman 1991), so the flow does not lock onto the grid's rows and
diagonals, the stripes that a single-direction routing draws on flat
ice caps (#408).

The water each cell adds is its rain less what evaporates, from
Budyko's curve in Fu's form (Fu 1981; Zhang et al. 2004): wet places
run off most of their rain, dry ones almost none. Summed down the
drainage, it gives each cell's mean river discharge in m³ s⁻¹. Where a
river is drawn is left to the viewer.

The sea is the one body of water under the waterline that is connected
and largest; any other pit under the waterline is a depression like
the others. A depression whose water evaporates as fast as it arrives
holds a lake at its bottom; one that receives more spills over and is
full to its rim (Barnes, Callaghan & Wickert 2021). A depression with
several hollows fills each from its own water: a full hollow spills into
its neighbour, and two full hollows merge into one lake.

## The science

### Routing: many directions, weighted by slope

A single-direction routing (D8) sends all of a cell's water to its
steepest neighbour. On a surface not aligned with the grid "the D8
method gives straight lines following grid lines" (Tarboton 1997,
p. 316). A multiple-flow-direction (MFD) routing splits it. Freeman's
partition sends neighbour $j$ the share

$$
f_j = \frac{S_j^{\,p}}{\sum_i S_i^{\,p}}
$$

over the lower neighbours, with $S_j$ the slope to $j$ and $p = 1.1$
(Prescott et al. 2025, eq. 6; RichDEM, "Flow Metrics"). Freeman chose
1.1 "based on a trial-and-error minimization of the directional bias
of his algorithm": on an outward cone, "values of p higher than 1.1 bias
flow towards the cardinal and ordinal directions of the grid, while
values of p smaller than 1.1 bias flow away" (Prescott et al. 2025,
p. 240; also Qin et al. 2007, p. 448). Quinn et al. (1991) weight each
share by a contour length as well, 0.5 and 0.354 cell sizes for the
cardinal and diagonal neighbours of a square grid (Qin et al. 2007,
p. 445).

**In words.** Water spreads over every way down, a little more down
the steeper ones, so a smooth slope sends a smooth sheet of water
instead of a few straight lines.

**Orders of magnitude.** On a 101 × 101 grid, Freeman's MFD misses the
analytic specific catchment area of an outward cone by 0.33 cell sizes
on average and of a plane turned 30° off the grid by 3.55 (Prescott et
al. 2025, Table 2); it "overpredicts a values by less than 5 %
everywhere" on the cone (p. 247). The analytic values are
$a = \Delta x + r/2$ on the outward cone (eq. 1; eq. 2 is the inward
cone's) and the length upslope on the plane.

### Pits and flats

A priority-flood fill raises every pit to the level of its lowest
spill point: the sea seeds a priority queue, the lowest cell is taken
out, and each neighbour not yet reached gets the larger of its own
height and that level (Barnes, Lehman & Mulla 2014b). The fill leaves
flat floors. Raising each filled cell by a small $\varepsilon$ instead
has its own trouble: "if too small an ε is used, then adding it to a
cell may produce no change in its elevation; if too great an ε is used,
then large depressions may be converted into mesas" (Barnes et al.
2014b, p. 12), and it grows a gradient away from the outlet only.

Barnes, Lehman & Mulla (2014a) resolve a flat with two searches: one
from its lower edge (the cells off it at its level, its outlets) and
one from its higher edge (the cells above it), the second inverted so
that it falls away from the high ground. Their sum, the first counted
twice, is a mask that drains the flat: "By giving the gradient towards
lower terrain twice the weight as the gradient away from higher
terrain, all ambiguities are eliminated and convergent flow patterns
produced" (Fig. 3). "Using only the gradient towards lower terrain
results in parallel flows" (p. 2). The heights stay: "the DEM's
elevations themselves are left unaltered" (p. 3).

Filling is not the only way to drain a pit. Breaching cuts its outlet
down instead, and hybrids do both (Lindsay 2016; Soille 2004a, at the
least total change of height). The drainage only fills: the heights it
reads already went through the erosion, which cuts the outlets of the
depressions whose lakes overflow ([how depressions
end](erosion.md#how-depressions-end), #1420, #1468).

### Runoff

Over a long year a catchment's rain $P$ either evaporates ($E$) or runs
off ($Q = P - E$). Budyko-type curves give $E/P$ from the aridity
index $\varphi = \mathrm{PET}/P$. Fu's form is (Moussa & Lhomme 2016,
Table 1)

$$
\frac{E}{P} = 1 + \varphi - \left(1 + \varphi^{\omega}\right)^{1/\omega}
$$

and "the original formulation introduced by Budyko (1956, 1974) is best
represented by setting ω = 2.6 (Zhang et al., 2004)" (Greve et al.
2016, eq. 1). Zhang et al. (2004) fitted the curve on "over 470
catchments worldwide", with a mean absolute error of 54 mm. The curves
"are valid on long timescales under steady-state conditions" (Moussa &
Lhomme 2016, abstract): yearly means, not months.

**In words.** Where the air could evaporate much less than the rain
($\varphi \to 0$) it evaporates what it can, $E \to \mathrm{PET}$;
where it could evaporate much more ($\varphi \to \infty$) all the rain
goes back to the air, $E \to P$. In between the curve stays under both
limits.

### Where a river begins

Channel heads lie at a threshold of contributing area (Montgomery &
Dietrich 1992; Tarboton, Bras & Rodriguez-Iturbe 1991), found per
landscape and far below a 15 km cell. HydroRIVERS starts its streams
where the upstream area "exceeds 10 km², or where the long-term
average natural discharge exceeds 0.1 cubic meters per second"
(Lehner 2019, § 2.1), on a grid of about 500 m, and classes its rivers
by discharge in powers of ten, from ORD_FLOW 9 (0.001 to 0.01 m³ s⁻¹)
to ORD_FLOW 1 (100 000 m³ s⁻¹ and more) (§ 3.2). A 15 km cell already
covers about 225 km², more than the area threshold: on this grid a
river is a matter of display, by discharge class, not a physical
channel head.

### Sea or lake

Height alone does not tell the sea: "Since land close to the shoreline
can also be 0 or even negative, using elevation alone as a criterion
does not allow for a clean identification of the ocean shoreline", and
HydroSHEDS treats "all detached ocean surfaces (e.g. small estuaries
entirely surrounded by land cells)" as land (Lehner 2022, § 3.1.2).
HydroLAKES counts the Caspian Sea, below sea level and the largest
inland water, among its lakes (Messager et al. 2016). The sea is the
water connected to the ocean; what lies apart from it is a lake, or
dry ground.

### Where a lake stands

"As depressions fill, their water surfaces eventually reach a spill
elevation [...] at which they overflow into neighboring depressions"
(Barnes, Callaghan & Wickert 2021, § 2.1). A depression that holds less
than it can take floods from its pit upwards: a priority queue "returns
cells ordered from lowest to highest elevation", taking only the
neighbours of cells already flooded, until "the cells visited so far
collectively have enough volume to hold the water" (§ 3.3). Two
sub-depressions merge only "when both depressions are full" (Fig. 1).
Barnes et al. route a given runoff and leave out evaporation: the
closed lake's size comes from its balance, Huybers, Rupper & Roe
(2015)'s $A_L = Q_{in} / (E - P)$ ([Salt in closed
basins](surface-layers.md#salt-in-closed-basins)).

The depressions nest. Barnes, Callaghan & Wickert (2020) build "a
forest of binary trees" whose "leaves [...] are the smallest, most
deeply nested depressions", joined where two meet at their lowest
outlet. Fill–Spill–Merge fills the leaves first: "When a depression
spills, its water passes into the subtree rooted by its sibling", and a
parent holds water "only if both of its children are completely full"
(Barnes et al. 2021, § 2.1). Gauvain et al. (2026) run the same
hierarchy with evaporation to a steady state: "For a system of open
lakes connected by overflow pathways, there is always a closed lake
located downstream of the system"; the open lakes stand at their
largest area and the closed one balances what is left (their Eq. 11).
A chain of real basins behaves the same way: Owens Lake overflowed into
China Lake, and China and Searles Lakes "coalesced" once both reached
their common sill (Menking & Anderson, Fig. 3.2).

**Orders of magnitude.** HydroLAKES maps "1.42 million individual
polygons of natural lakes with a total surface area of
2.67 × 10⁶ km² (1.8% of global land area)" (Messager et al. 2016,
abstract), lakes of 10 ha and more. A 15 km cell covers about
225 km².

## Calibrations

None. Freeman's exponent, Fu's ω and the factor 2 of the flats come
from their sources; the rest are definitions.

## In the app

The rules #408, #1298, #1302, #1313, #1408 and #1317 implement, decided
on 2026-12-12, 2026-12-13, 2026-12-18, 2026-12-26 and 2026-12-27 (track
T1, #603; world engines 21 to 23, 27, 33 and 34), in `world::relief::sea_mask`,
`world::surface::Drainage`, the hierarchy of `world::surface` and
`world::surface::layers`:

- **sea**: the largest connected set, by area, of the cells at or
  under the waterline, through the grid's neighbours (eight, seven at
  the cube's corners), a tie going to the set with the lowest cell
  index (`relief.sea`). After the erosion, it is the set that holds the
  largest area of the sea before it (#1468). The other sets are land
  for the drainage and for the climate;

- **fill**: Barnes et al. (2014b)'s priority-flood from the sea, no
  $\varepsilon$; the depressions (land filled above its height) are the
  ones the salt reads ([Salt in closed
  basins](surface-layers.md#salt-in-closed-basins));
- **flats**: a land cell with no neighbour below its filled level is
  flat; its mask is $2t + (A - a)$, with $t$ the distance to the
  flat's lower edge, $a$ the distance to its higher edge and $A$ the
  largest $a$ of the flat (no $A - a$ on a flat with no higher edge).
  Barnes et al. count both distances in hops of a breadth-first search;
  the map measures them as great-circle steps between cell centres (a
  shortest-path search), because hop counts leave each cell on a
  flat's diagonals with a single lower neighbour, a straight line of
  the kind #408 removes;
- **routing**: Freeman's partition with $p = 1.1$ over the neighbours
  below a cell's filled level, $S_j$ the drop over the great-circle
  angle between the centres, no contour-length factor; on a flat, the
  mask's drop over the same angle, towards the neighbours of the same
  level with a lower mask. The cube's corners, where a cell has seven
  distinct neighbours, need no special case;
- **order**: sums are carried down with the filled level descending,
  then the mask descending, then the cell index, one cell after the
  other, so a world is the same bytes at any thread count;
- **runoff**: each land cell adds $Q \cdot A_k$ a year, with $Q$ Fu's
  runoff of its annual precipitation and PET (the vegetation's) and
  $A_k$ its area, on every land cell, perennial ice included;
- **basins**: the runoff is carried down in the order above, so a
  depression's floor has received all its water, the overflow of the
  depressions above included, when the pass leaves its last cell. Its
  sub-depressions (Barnes et al. 2020's hierarchy) are its cells taken
  lowest first and joined with their neighbours: a cell none of whose
  neighbours is taken yet starts one, a cell that joins two or more is their
  outlet and starts their parent, and hollows that meet at their own
  height are one flat. The water each floor cell received runs down to
  the hollows' pits by Freeman's partition on the floor's heights. Each
  sub-depression's lake floods from its pit (Barnes et al. 2021's
  traversal, below), and a cell joins while the steady lake
  $A_L = Q_{in} / (E - P)$ still covers the cells flooded so far, or
  while $E \le P$ over them (the lake must still grow), with
  $Q_{in}$ the water reaching the lake (its hollow's share of the
  floor's water, and what full neighbours spill into it) less the
  runoff of the lake's own cells, and $P$ and $E$ (the PET) the lake
  cells' area means
  ([Salt in closed basins](surface-layers.md#salt-in-closed-basins)):
  the rain on the lake enters its balance once, as rain, as in Huybers,
  Rupper & Roe (2015), whose inflow comes from the basin outside the
  lake. A sub-depression whose flood covers its cells is full: what is
  left over its net evaporation spills from its outlet, shared among
  its unfull siblings by the outlet's partition, and runs down each
  one's steepest descent to a single pit (Barnes et al. 2021's
  geolink), and once all the children of a parent are full, the
  parent floods on from their lakes with their pooled balance (Gauvain
  et al. 2026; #1313, world engine 27; Wiki study 88). A floor whose top
  is full overflows: it passes on, by its shares, what is left over the
  net evaporation of its lake, $Q_{in} - (E - P)\,A_L$ with $A_L$ its
  whole floor (Gauvain et al. 2026, Eq. 11; #1408, world engine 33); the
  others keep their water (#1302, world engine 23; Wiki study 80
  § 8.4). A cell is in a closed catchment when at least half of its
  water ends on a floor that keeps it, the water stopping only
  there and passing every overflowing floor by its shares: a lake
  with an outlet closes no catchment, however much it evaporates. Half is a
  definition ("most of its water"), not a sourced value;
- **discharge**: the same pass, in m³ s⁻¹: what passes through each
  cell, the floors that keep their water keeping what reaches them.
  Stored as `hydrology.discharge`, exact `f32`, 0 on the sea, only with
  a water cycle, a sea and liquid water at the surface;
- **lakes**: on a floor that keeps its water, each lake floods from its
  pit, the lowest neighbour first (Barnes et al. 2021's traversal), as
  long as its balance closes (**basins**, above); the flood stops at the
  first cell that would not fit. A lake that does not reach its outlet
  is closed: its salt takes the same cells, as the lake's bed; one that
  does not cover its first cell leaves a playa there, dry salt
  ([Material](surface-layers.md#material), #1317). A full
  sub-depression spilling into its sibling is an open lake standing at
  its outlet, without salt, like a floor that overflows, which is lake
  over its whole floor, filled to its spill level. Without that
  balance (no water cycle, or no liquid water) there is no lake: the
  basins off the sea stay dry, since the sea alone covers the ocean
  share (#773, study 95). A lake is a cell of `surface.liquid` off the sea: the
  surface's liquid code where `relief.sea` is 0. A closed lake's
  material is its salt, or ice where the ground is perennially iced; a
  lake without salt has 0 (water), like the sea; it has no vegetation,
  and its biome is `lake` ([biomes](biomes.md#in-the-app)). No minimum area or depth:
  one cell is already far above HydroLAKES' 10 ha.

The tier-1 tests run Prescott et al.'s cases on the cube-sphere grid
at a face's centre: the outward cone (50 cells of radius on a grid of
256 cells a face side) misses the analytic value by 1.7 % of its mean
against Prescott's 1.9 %, and overpredicts it by at most 3.3 %; the
plane turned 30° (50 cells of radius, 128 a side) by 6.4 % against
7.5 %. A flat cap, with or without a hill in its middle, drains every
cell to the sea, each through at least two neighbours.

### Where it departs from the science

- Freeman (1991) and Quinn et al. (1991) are read at second hand
  (Prescott et al. 2025, eq. 6; RichDEM; Qin et al. 2007, eq. 1):
  whether Freeman's slope divides a diagonal drop by $\sqrt{2}\,\Delta x$
  is not confirmed. The map divides every drop by the true distance.
- No source validates an MFD routing, or its exponent, on a cube-sphere
  grid; the tests above compare it with the square grid's benchmarks.
- Budyko's curve is fitted on long-term catchment means. Applying it to
  each 15 km cell is an extrapolation no source tests. It also runs off
  the perennial ice: the map assumes a steady state, the ice passing on
  as much water as falls on it. Measured on the one reference world
  with a discharge at 60 km (an `earth-like`, perennial ice on 11 % of
  its land), the ice gives 1.6 % of the water reaching the sea, and
  removing its runoff leaves the discharge of the ten largest mouths
  unchanged (#1303, measured before that world had Earth's day, #1533):
  the departure is kept.
- Study 80 offers to weight each share by a flow width, the length of
  the edge two cells share; the map keeps Freeman's own form, with no
  width (above). Measured at 128 and 256 cells a side (#1303):
  weighting by the shared edge made the cone and the plane worse
  everywhere on the face; a Quinn-like width made them worse at the
  face's centre and, elsewhere, lowered some errors (at a mid-edge, 256
  cells: the cone's 8.5 % of its mean against 9.3 %, the plane's 10.3 %
  against 14.6 %) without reaching Prescott's bounds.
- Away from a face's centre the routing misses Prescott's bounds, with
  or without a width (256 cells a side): at a face's mid-edge the
  cone's mean error is 9.3 % of its mean (bound 1.9 %), and the cone
  is over-predicted by 467 % at a cube corner and 492 % eight cells
  from it (bound 5 %). At 128 cells a side the face's centre misses
  the cone's bound too (2.2 %). The cause is the cells' shape (#1396):
  the mean step of Freeman's shares follows the slope only on square
  cells. On the stretched cells of a face's edges and the rhombic ones
  near the cube's corners, the mean step of the shares leaves the true
  downslope, by 0.7° on average at a face's centre, 7.7° at a mid-edge
  and 9.5° at a corner (up to 15.7° in a 15° sector). With a split
  between the two neighbours that bracket the downslope instead, the
  same cones' excess at the corners falls to that split's own level at a
  face's centre, itself high (93 %, against 3.3 % for Freeman's). On an
  `earth-like` world at 15 km (one seed, world engine 26) no river
  follows the cube's edges, but the median discharge per unit of cell
  width is about 45 % lower within some 15 cells of them than further
  in. No partition without this drift was chosen yet.
- The flats' distances are great-circle steps between centres, found
  by a shortest-path search (Dijkstra, $O(N \log N)$), not Barnes et
  al.'s hop counts of a breadth-first search (above).
- Two pits of one flat (a floor split by a rim at exactly the flat's
  level) are decided one after the other: water the second sends to the
  first, after the first was found to hold its water, would stay there
  without resizing its lake. Measured on the oracle's 26 worlds with
  lakes (seeds 1-16, world engine 22), again after the erosion (#635)
  and with the hollows' lakes (world engine 27, the earth-like
  reference world at 60 and 15 km, the erosion's steps included): no
  water ever reached a floor after its decision (#1302, #1313). A
  change of the routing or the flats (#1396) reopens it.
- The sub-depressions' lakes are steady: a lake's area, not its volume,
  follows its balance, and a full one spills only what is left over
  its net evaporation (Gauvain et al. 2026's steady state, not their
  time steps). Each lake rounds down by less than one cell, so a row of
  shallow hollows, such as a ring-shaped valley's floor on the grid,
  keeps ponds smaller than a cell; the map shows such a pond as a playa
  where it is its hollow's only water (#1317).
- The water runs down to the pits by Freeman's partition, the map's
  routing, where Barnes et al. (2021) and Gauvain et al. (2026) follow
  the single steepest descent: a cell on a divide between two hollows
  shares its water between them. A full hollow's spill follows their
  steepest descent past its outlet: spread by Freeman's partition, it
  reached hundreds of pits at once, each filling and spilling again,
  up to 6.8 million spills on one floor of the oracle's super-earths
  (8 to 11 s a floor, two such floors at every step of the erosion);
  the lakes of the earth-like reference world at 60 and 15 km did not
  change (#1313).
  A cell can join three hollows or more;
  their parent then has as many children, a tree Barnes et al. (2021,
  § 2.1) suggest, where theirs are binary. A cell of a parent with no
  neighbour below it (a bench exactly at its outlet's height) sends its
  water to the parent's lowest hollow, and an outlet that touches an
  unfull hollow only at its own height spills into the lowest one;
  neither ran on the earth-like reference world at 60 and 15 km
  (#1313).
- The climate reads the connected sea only: a lake neither tempers its
  shores' seasons nor counts in the distance to the sea, because the
  lakes are found after the climate whose rain they need (#1312). Its
  cells take the land's temperature at the height of their floor, not
  of their water: a deep pit's lake is as warm as its floor's lapse
  rate makes it (a dry pit is, like the Dead Sea's shores).
- The sea level is the height at which the connected sea alone covers
  the system's ocean share, or the nearest area it can reach where
  drowning a sill makes it jump. The basins apart from the sea take no
  part of that share: their floors may lie under the sea level, and
  their water follows its own balance, and they are dry
  where the world has none ([the sea level after the
  erosion](erosion.md#where-it-departs-from-the-science); #773, study
  95).
- The relief is eroded by its rivers before the lakes are found
  ([how rivers wear the land down](erosion.md#in-the-app), #635), but
  over 2.5 million years only: the pass breaches some pits and fills
  others with its sediment, overflowing lakes included (#1415), and opens
  the closed basins it has filled (#1582). An
  `earth-like` keeps lakes on about 3.2 % of its land at 15 km (13.7 %
  before the pass; world engine 59). It was 3.5 % at world engine 41,
  when too little rain reached the inland; the rain that now reaches it
  would make it 5.0 % if the filled basins stayed closed (#1582). It was
  5.6 % before the pass
  breached the relief's open depressions (#1420, #1468) and 7.5 % when
  the overflowing lakes lost their sediment (the census's medians at world
  engines 28 and 27).
  HydroLAKES' 1.8 % of the land is a yardstick for the oracle's report,
  not a target.
- Most of the excess comes from the relief, not from the lake map; the rain
  that reaches further inland since world engine 59 adds to it (#1631)
  ([study
  90](https://github.com/cyboooooorg/map-generator/wiki/90-open-lakes-and-the-reliefs-depressions)).
  Before any erosion the fill raises 19 % of an `earth-like`'s land at
  15 km (12 % at 60 km) and 53 % of a `super-earth`'s. On `earth-like` worlds at
  15 km the overflowing floors were about 450 m deep on average (world
  engine 27), where Earth's
  lakes average about 68 m by area (Messager et al. 2016's volume over
  their area). Real DEMs keep few natural sinks: HydroSHEDS flagged those
  deeper than 10 m and larger than 10 km² as potential sinks and checked
  them by hand (Lehner 2022, § 3.3), MERIT Hydro kept those above
  2.5 × 10⁶ m³ (Yamazaki et al. 2019). Such a threshold
  would remove a tenth of a point of the map's open lakes, so the map
  keeps none. The relief's open depressions are breached since #1420;
  the closed ones of a world like Earth keep a fifth of their depth
  ([why](mountains-and-gravity.md#depth-of-the-closed-hollows), #1433).

## Sources

- Study [80](https://github.com/cyboooooorg/map-generator/wiki/80-flow-routing-and-runoff)
  of the Wiki, "Flow routing and runoff": the study behind this page.
- Study [88](https://github.com/cyboooooorg/map-generator/wiki/88-depression-hierarchy-for-lakes)
  of the Wiki, "A depression hierarchy for the lakes": the
  sub-depressions and their fill (#1313).
- Study [90](https://github.com/cyboooooorg/map-generator/wiki/90-open-lakes-and-the-reliefs-depressions)
  of the Wiki, "Open lakes, the relief's depressions and the lakes'
  sediment": the depressions' share, depth and cause, and the
  overflowing lakes' sediment (#1415).
- Study [92](https://github.com/cyboooooorg/map-generator/wiki/92-breaching-the-reliefs-open-depressions)
  of the Wiki, "Breaching the relief's open depressions": the breach of
  the overflowing depressions in the erosion pass (#1420).
- Study [95](https://github.com/cyboooooorg/map-generator/wiki/95-sea-level-and-detached-basins)
  of the Wiki, "The sea level, the detached basins and the liquids other than
  water": whose area the ocean share is (#773).
- Study [104](https://github.com/cyboooooorg/map-generator/wiki/104-rock-of-the-breach-and-closed-basins)
  of the Wiki, "The rock of the breach, and the depth of the closed
  basins": the breach that only cuts (#1468).
- Barnes, R., Callaghan, K. L., Wickert, A. D. (2020). Computing water
  flow through complex landscapes – Part 2: Finding hierarchies in
  depressions and morphological segmentations. *Earth Surface Dynamics*
  8, 431-445.
  [doi:10.5194/esurf-8-431-2020](https://doi.org/10.5194/esurf-8-431-2020).
- Gauvain, A., Forget, F., Turbet, M., Clément, J.-B., Lange, L.,
  Vandemeulebrouck, R. (2026). A global high-resolution hydrological
  model to simulate the dynamics of surface liquid reservoirs:
  application on Mars. Preprint,
  [arXiv:2603.04206](https://arxiv.org/abs/2603.04206);
  [doi:10.5194/egusphere-2025-4992](https://doi.org/10.5194/egusphere-2025-4992).
- Menking, K. M., Anderson, R. S. A model of runoff, evaporation, and
  overspill in the Owens River system of lakes, eastern California.
  Chapter 3 of K. M. Menking's PhD dissertation, University of
  California, Santa Cruz; read in the
  [copy hosted by SERC](https://d32ogoqmya1dw8.cloudfront.net/files/quantskills/activities/lake_chapter.pdf).
- Barnes, R., Lehman, C., Mulla, D. (2014a). An efficient assignment of
  drainage direction over flat surfaces in raster digital elevation
  models. *Computers & Geosciences* 62, 128-135.
  [doi:10.1016/j.cageo.2013.01.009](https://doi.org/10.1016/j.cageo.2013.01.009);
  read in [arXiv:1511.04433](https://arxiv.org/abs/1511.04433).
- Barnes, R., Lehman, C., Mulla, D. (2014b). Priority-Flood: an optimal
  depression-filling and watershed-labeling algorithm for digital
  elevation models. *Computers & Geosciences* 62, 117-127.
  [doi:10.1016/j.cageo.2013.04.024](https://doi.org/10.1016/j.cageo.2013.04.024);
  read in [arXiv:1511.04463](https://arxiv.org/abs/1511.04463).
- Barnes, R., Callaghan, K. L., Wickert, A. D. (2021). Computing water
  flow through complex landscapes – Part 3: Fill–Spill–Merge: flow
  routing in depression hierarchies. *Earth Surface Dynamics* 9,
  105–121. doi:10.5194/esurf-9-105-2021.
- Budyko, M. I. (1974). *Climate and Life*. Academic Press. Not read;
  via Moussa & Lhomme (2016).
- Freeman, T. G. (1991). Calculating catchment area with divergent flow
  based on a regular grid. *Computers & Geosciences* 17(3), 413-422.
  [doi:10.1016/0098-3004(91)90048-I](https://doi.org/10.1016/0098-3004(91)90048-I).
  Not read; via Prescott et al. (2025) and RichDEM.
- Fu, B. P. (1981). On the calculation of the evaporation from land
  surface. *Scientia Atmospherica Sinica* 5, 23-31 (in Chinese). Not
  read; via Moussa & Lhomme (2016) and Greve et al. (2016).
- Greve, P., Gudmundsson, L., Orlowsky, B., Seneviratne, S. I. (2016).
  A two-parameter Budyko function to represent conditions under which
  evapotranspiration exceeds precipitation. *Hydrology and Earth System
  Sciences* 20, 2195-2205.
  [doi:10.5194/hess-20-2195-2016](https://doi.org/10.5194/hess-20-2195-2016).
- Huybers, K., Rupper, S., Roe, G. H. (2015). *Climate Dynamics*.
  [PDF](https://earthweb.ess.washington.edu/roe/GerardWeb/Publications_files/HuybersRupperRoe_Lakes_ClimDyn15.pdf).
- Lehner, B. (2019). HydroRIVERS Technical Documentation v1.0. Dataset:
  Lehner, B., Grill, G. (2013). Global river hydrography and network
  routing. *Hydrological Processes* 27, 2171-2186.
  [doi:10.1002/hyp.9740](https://doi.org/10.1002/hyp.9740).
- Lehner, B. (2022). HydroSHEDS Technical Documentation v1.4. Read in
  study 80, § 6, and study 90, § 2.
- Lindsay, J. B. (2016). Efficient hybrid breaching-filling sink
  removal methods for flow path enforcement in digital elevation
  models. *Hydrological Processes* 30, 846-857. Read.
  [doi:10.1002/hyp.10648](https://doi.org/10.1002/hyp.10648).
- Messager, M. L., Lehner, B., Grill, G., Nedeva, I., Schmitt, O.
  (2016). Estimating the volume and age of water stored in global lakes
  using a geo-statistical approach. *Nature Communications* 7, 13603.
  doi:10.1038/ncomms13603.
- Montgomery, D. R., Dietrich, W. E. (1992). Channel initiation and the
  problem of landscape scale. *Science* 255, 826-830.
  [doi:10.1126/science.255.5046.826](https://doi.org/10.1126/science.255.5046.826);
  abstract only.
- Moussa, R., Lhomme, J.-P. (2016). The Budyko functions under
  non-steady-state conditions. *Hydrology and Earth System Sciences* 20,
  4867-4879.
  [doi:10.5194/hess-20-4867-2016](https://doi.org/10.5194/hess-20-4867-2016).
- Prescott, A. B., Pelletier, J. D., Chataut, S., Ananthanarayan, S.
  (2025). An evaluation of flow-routing algorithms for calculating
  contributing area on regular grids. *Earth Surface Dynamics* 13,
  239-256.
  [doi:10.5194/esurf-13-239-2025](https://doi.org/10.5194/esurf-13-239-2025).
- Qin, C., Zhu, A.-X., Pei, T., Li, B., Zhou, C., Yang, L. (2007). An
  adaptive approach to selecting a flow-partition exponent for a
  multiple-flow-direction algorithm. *International Journal of
  Geographical Information Science* 21(4), 443-458.
  [doi:10.1080/13658810601073240](https://doi.org/10.1080/13658810601073240).
- Quinn, P., Beven, K., Chevallier, P., Planchon, O. (1991). The
  prediction of hillslope flow paths for distributed hydrological
  modelling using digital terrain models. *Hydrological Processes* 5,
  59-79. [doi:10.1002/hyp.3360050106](https://doi.org/10.1002/hyp.3360050106);
  via Qin et al. (2007).
- RichDEM documentation, "Flow Metrics" (Barnes, R.).
  [richdem.readthedocs.io](https://richdem.readthedocs.io/).
- Soille, P. (2004a). Optimal removal of spurious pits in grid digital
  elevation models. *Water Resources Research* 40, W12509. Abstract
  read. [doi:10.1029/2004WR003060](https://doi.org/10.1029/2004WR003060).
- Tarboton, D. G. (1997). A new method for the determination of flow
  directions and upslope areas in grid digital elevation models.
  *Water Resources Research* 33(2), 309-319.
  [doi:10.1029/96WR03137](https://doi.org/10.1029/96WR03137).
- Tarboton, D. G., Bras, R. L., Rodriguez-Iturbe, I. (1991). On the
  extraction of channel networks from digital elevation data.
  *Hydrological Processes* 5, 81-100.
  [doi:10.1002/hyp.3360050107](https://doi.org/10.1002/hyp.3360050107).
- Yamazaki, D., Ikeshima, D., Sosa, J., Bates, P. D., Allen, G. H.,
  Pavelsky, T. M. (2019). MERIT Hydro: a high-resolution global
  hydrography map based on latest topography dataset. *Water Resources
  Research* 55, 5053-5073.
  [doi:10.1029/2019WR024873](https://doi.org/10.1029/2019WR024873).
  Read via study 90, § 3.
- Zhang, L., Hickel, K., Dawes, W. R., Chiew, F. H. S., Western, A. W.,
  Briggs, P. R. (2004). A rational function approach for estimating
  mean annual evapotranspiration. *Water Resources Research* 40,
  W02502. [doi:10.1029/2003WR002710](https://doi.org/10.1029/2003WR002710);
  abstract only.

## See also

- [What covers the ground: rock, soil, ice, snow or plants?](surface-layers.md),
  the salt of the closed basins and the PET the runoff reads.
- [Where does the rain fall, and how much?](precipitation.md), the
  precipitation the runoff starts from.
