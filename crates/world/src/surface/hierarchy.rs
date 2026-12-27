//! The lakes of one depression's floor: its hierarchy of sub-depressions
//! (Barnes, Callaghan & Wickert 2020), filled from the water each one
//! receives under the steady balance of its lake, spilling into its
//! siblings and merging with them when all are full (Fill–Spill–Merge,
//! Barnes, Callaghan & Wickert 2021; with evaporation, Gauvain et al.
//! 2026).
//!
//! Reference: `docs/science/rivers-and-lakes.md`, "Where a lake stands";
//! Wiki study 88 (#1313).

use std::collections::BTreeMap;

use science::surface::lake_area;

use super::Drainage;
use crate::grid::Grid;

/// A sub-depression of a floor.
#[derive(Debug)]
struct Node {
    /// The cells it adds to its children, in flood order (height, then
    /// index, a flat folded in coming after the cell that joined it): a
    /// parent's first cell is its children's outlet.
    cells: Vec<usize>,
    children: Vec<usize>,
    parent: Option<usize>,
    /// The height of its lowest cell.
    pit: f32,
}

/// The lake standing in a node, as far as its flood has gone.
#[derive(Clone, Copy, Debug, Default)]
struct Lake {
    /// The water reaching the lake less the runoff of its own cells, whose
    /// rain enters its balance as rain (study 80 § 8.4).
    supply: f64,
    area: f64,
    /// The area sums of the lake cells' precipitation and evaporation.
    rain: f64,
    evaporation: f64,
    /// How many of the node's own cells the flood has taken.
    taken: usize,
    /// Whether its lake is formed: a leaf's always, a parent's once all its
    /// children are full.
    formed: bool,
    /// Whether the flood took all its own cells (and, for a parent, its
    /// children are full): its lake stands at its outlet.
    full: bool,
    /// The part of its surplus already spilled into its siblings.
    spilled: f64,
}

impl Lake {
    /// What a full lake passes on: the water left over its own net
    /// evaporation (Gauvain et al. 2026, Appendix B, Eq. 11).
    fn surplus(&self) -> f64 {
        (self.supply - (self.evaporation - self.rain)).max(0.0) - self.spilled
    }
}

/// The per-cell inputs of the balance: each cell's runoff (its water,
/// a depth times an area), area, precipitation and evaporation (mm).
pub(super) struct Cells<'a> {
    pub runoff: &'a [[f64; 1]],
    pub precipitation_mm: &'a [f32],
    pub pet_mm: &'a [f32],
}

/// The lakes of one floor: `None` when it overflows; otherwise the cells
/// of its closed lakes (not full) and of its open ones (full, spilling
/// into a sibling), in flood order, and its playas: the lowest cell of
/// each hollow that receives water, but whose steady lake does not cover
/// that cell (Wiki study 101, #1317).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Held {
    pub closed: Vec<usize>,
    pub open: Vec<usize>,
    pub playas: Vec<usize>,
}

/// One floor's hierarchy and the state of its fill.
struct Floor<'a> {
    grid: &'a Grid,
    drainage: &'a Drainage<'a>,
    height: &'a [f32],
    cells: &'a Cells<'a>,
    d: usize,
    nodes: Vec<Node>,
    lakes: Vec<Lake>,
    /// Each floor cell's place in the floor (`place[k]`), shared by every
    /// floor (they are disjoint), and the node each holds.
    place: &'a mut [u32],
    node_of: Vec<usize>,
    buffer: Vec<(usize, f64)>,
}

/// The lakes of depression `d` of `drainage`, whose floor cells have
/// received `water` (the sums [`Drainage::accumulate`] passes its
/// `passes`): the floor's sub-depressions (Wiki study 88 §§ 5, 7) filled from
/// the water that runs down to each one's pits by Freeman's partition on
/// `height`.
///
/// A sub-depression's lake floods from its pit through its cells, lowest
/// first, while the steady lake of the water left for it (`lake_area`)
/// covers them, as a whole floor's did before (study 80 § 8.4). One
/// whose flood takes all its cells is full: it spills what is left over
/// its own net evaporation into its siblings, from its outlet down one
/// steepest path to a pit in each; once all of a parent's children are
/// full, the parent's lake floods on from theirs with their pooled
/// balance. The floor overflows when its top node is full: it passes on
/// what is left over its lake's net evaporation, the second value (0 for
/// a floor that holds its water; #1408). `place` holds one entry per cell
/// of the grid, `u32::MAX` off the floors already built.
pub(super) fn fill(
    grid: &Grid,
    drainage: &Drainage,
    height: &[f32],
    cells: &Cells,
    d: usize,
    water: &[[f64; 1]],
    place: &mut [u32],
) -> (Option<Held>, f64) {
    let mut floor = Floor::new(grid, drainage, height, cells, d, place);
    let floor_cells = &drainage.floors()[d];
    let poured: Vec<f64> = floor_cells.iter().map(|&k| water[k][0]).collect();
    let at_pits = floor.descend(poured);
    for (x, &supply) in at_pits.iter().enumerate() {
        if floor.nodes[x].children.is_empty() {
            floor.lakes[x].supply = supply;
            floor.lakes[x].formed = true;
            floor.grow(x);
        } else {
            floor.resolve(x, x);
        }
    }
    let root = floor.nodes.len() - 1;
    if floor.lakes[root].full {
        return (None, floor.lakes[root].surplus());
    }
    let mut held = Held::default();
    floor.emit(root, &mut held);
    (Some(held), 0.0)
}

impl<'a> Floor<'a> {
    /// The hierarchy of depression `d`'s floor: its cells in the floor's
    /// order (height, then index), joined by a disjoint set over the
    /// drainage's neighbours. A cell with no joined neighbour starts a
    /// leaf (a pit); one that joins two trees or more whose lowest cells
    /// are below it is their outlet and starts their parent (Barnes et
    /// al. 2020 § 3.4's lowest outlet; n children allowed, Barnes et al.
    /// 2021 § 2.1). Trees that meet at their own height are one flat and
    /// fold into one node (Barnes et al. 2020 § 3.3). The last node is
    /// the floor's top.
    fn new(
        grid: &'a Grid,
        drainage: &'a Drainage<'a>,
        height: &'a [f32],
        cells: &'a Cells<'a>,
        d: usize,
        place: &'a mut [u32],
    ) -> Floor<'a> {
        let floor = &drainage.floors()[d];
        let mut nodes: Vec<Node> = Vec::new();
        let mut node_of = vec![usize::MAX; floor.len()];
        let mut set: Vec<usize> = (0..floor.len()).collect();
        // The node each set's root stands for.
        let mut top = vec![usize::MAX; floor.len()];
        let find = |set: &mut [usize], mut x: usize| {
            while set[x] != x {
                set[x] = set[set[x]];
                x = set[x];
            }
            x
        };
        for (i, &k) in floor.iter().enumerate() {
            place[k] = i as u32;
            let mut roots: Vec<usize> = grid
                .neighbours(k)
                .filter(|&j| drainage.depression(j) == Some(d) && (place[j] as usize) < i)
                .map(|j| find(&mut set, place[j] as usize))
                .collect();
            roots.sort_unstable();
            roots.dedup();
            let h = height[k];
            let below: Vec<usize> = roots
                .iter()
                .map(|&r| top[r])
                .filter(|&x| nodes[x].pit < h)
                .collect();
            let flats: Vec<usize> = roots
                .iter()
                .map(|&r| top[r])
                .filter(|&x| nodes[x].pit >= h)
                .collect();
            let x = if below.len() >= 2 {
                nodes.push(Node {
                    cells: Vec::new(),
                    children: below.clone(),
                    parent: None,
                    pit: below.iter().map(|&c| nodes[c].pit).fold(h, f32::min),
                });
                let x = nodes.len() - 1;
                for &c in &below {
                    nodes[c].parent = Some(x);
                }
                x
            } else if let Some(&x) = below.first().or(flats.first()) {
                x
            } else {
                nodes.push(Node {
                    cells: Vec::new(),
                    children: Vec::new(),
                    parent: None,
                    pit: h,
                });
                nodes.len() - 1
            };
            nodes[x].cells.push(k);
            node_of[i] = x;
            // A flat met at its own height joins `x`: its cells stand at
            // `x`'s outlet level, after `k`, through which they touch it.
            for &f in flats.iter().filter(|&&f| f != x) {
                let moved = std::mem::take(&mut nodes[f].cells);
                for &c in &moved {
                    node_of[place[c] as usize] = x;
                }
                nodes[x].cells.extend(moved);
            }
            for &r in &roots {
                set[r] = i;
            }
            top[i] = x;
        }
        // Folded flats are left empty: renumber the others, children
        // before their parent as built.
        let keep: Vec<usize> = (0..nodes.len())
            .filter(|&x| !nodes[x].cells.is_empty())
            .collect();
        let mut new_id = vec![usize::MAX; nodes.len()];
        for (i, &x) in keep.iter().enumerate() {
            new_id[x] = i;
        }
        let nodes: Vec<Node> = keep
            .iter()
            .map(|&x| {
                let node = &mut nodes[x];
                Node {
                    cells: std::mem::take(&mut node.cells),
                    children: node.children.iter().map(|&c| new_id[c]).collect(),
                    parent: node.parent.map(|p| new_id[p]),
                    pit: node.pit,
                }
            })
            .collect();
        let node_of = node_of.into_iter().map(|x| new_id[x]).collect();
        let lakes = vec![Lake::default(); nodes.len()];
        Floor {
            grid,
            drainage,
            height,
            cells,
            d,
            nodes,
            lakes,
            place,
            node_of,
            buffer: Vec::new(),
        }
    }

    /// The water `poured` on floor cells (by place) once it has run down
    /// to the pits by Freeman's partition on the floor's heights: each
    /// leaf's share. A cell's lower neighbours are on its floor, below it
    /// in the floor's order, so the highest place goes first.
    fn descend(&mut self, mut poured: Vec<f64>) -> Vec<f64> {
        let floor = &self.drainage.floors()[self.d];
        let mut at_pits = vec![0.0; self.nodes.len()];
        for i in (0..poured.len()).rev() {
            let w = poured[i];
            if w == 0.0 {
                continue;
            }
            self.drainage
                .descent(floor[i], self.height, &mut self.buffer);
            if self.buffer.is_empty() {
                at_pits[self.leaf(self.node_of[i])] += w;
            }
            for &(j, s) in &self.buffer {
                poured[self.place[j] as usize] += w * s;
            }
        }
        at_pits
    }

    /// The leaf whose pit takes the water of a cell of node `x` with no
    /// neighbour below it: `x` itself for a leaf (its pit, or a flat of
    /// it).
    // shortcut: a cell of a parent with no neighbour below it (a bench at
    // exactly its outlet's height) sends its water to the parent's lowest
    // leaf, not across the bench; upgrade with a flat routing if such
    // benches show on real reliefs.
    fn leaf(&self, mut x: usize) -> usize {
        while let Some(&c) = self.nodes[x].children.iter().min_by(|&&a, &&b| {
            self.nodes[a]
                .pit
                .total_cmp(&self.nodes[b].pit)
                .then(a.cmp(&b))
        }) {
            x = c;
        }
        x
    }

    /// Floods node `x`'s own cells on from where its flood stopped, while
    /// the steady lake of the water left covers the cells taken (study 80
    /// § 8.4); `x` is full when it has taken them all.
    fn grow(&mut self, x: usize) {
        let lake = &mut self.lakes[x];
        for &k in &self.nodes[x].cells[lake.taken..] {
            let a = self.grid.area(k);
            let next = (
                lake.supply - self.cells.runoff[k][0],
                lake.area + a,
                lake.rain + a * f64::from(self.cells.precipitation_mm[k]),
                lake.evaporation + a * f64::from(self.cells.pet_mm[k]),
            );
            let fits = lake_area(next.0, next.2 / next.1, next.3 / next.1)
                .is_none_or(|area| area >= next.1);
            if !fits {
                return;
            }
            (lake.supply, lake.area, lake.rain, lake.evaporation) = next;
            lake.taken += 1;
        }
        lake.full = true;
    }

    /// Settles parent `x` once its children are settled: the full ones
    /// spill their surplus into the others, from `x`'s outlet down to
    /// one pit in each, until all are full (then `x`'s lake forms from
    /// theirs and floods on) or no surplus is left. A full `x` spills on into its
    /// own siblings, up to `limit`.
    fn resolve(&mut self, mut x: usize, limit: usize) {
        // A loop, not a call, up the parents: a chain of nested
        // depressions may be thousands of nodes deep.
        loop {
            debug_assert!(!self.lakes[x].formed, "a formed lake takes water itself");
            loop {
                let children = self.nodes[x].children.clone();
                let open: Vec<usize> = children
                    .iter()
                    .copied()
                    .filter(|&c| !self.lakes[c].full)
                    .collect();
                if open.is_empty() {
                    let mut lake = Lake {
                        formed: true,
                        ..Lake::default()
                    };
                    for &c in &children {
                        let child = &self.lakes[c];
                        lake.supply += child.supply - child.spilled;
                        lake.area += child.area;
                        lake.rain += child.rain;
                        lake.evaporation += child.evaporation;
                    }
                    self.lakes[x] = lake;
                    self.grow(x);
                    break;
                }
                let spare: f64 = children
                    .iter()
                    .map(|&c| {
                        if self.lakes[c].full {
                            self.lakes[c].surplus()
                        } else {
                            0.0
                        }
                    })
                    .sum();
                if spare <= 0.0 {
                    return;
                }
                for &c in &children {
                    if self.lakes[c].full {
                        let s = self.lakes[c].surplus();
                        self.lakes[c].spilled += s;
                    }
                }
                self.spill(x, &open, spare);
            }
            if !self.lakes[x].full || x == limit {
                return;
            }
            x = self.nodes[x]
                .parent
                .expect("a node below the limit has a parent");
        }
    }

    /// Pours `amount` from parent `x`'s outlet into its children `open`, by
    /// the outlet's shares towards each (all to the lowest when it has
    /// none); each child's share runs down its steepest descent to one pit
    /// (Barnes et al. 2021's geolink), whose lake takes it and spills on
    /// within its child when full.
    fn spill(&mut self, x: usize, open: &[usize], amount: f64) {
        let outlet = self.nodes[x].cells[0];
        self.drainage.descent(outlet, self.height, &mut self.buffer);
        // Per open child: its summed share, and its steepest entry cell.
        let mut entry: BTreeMap<usize, (f64, usize, f64)> = BTreeMap::new();
        let mut total = 0.0;
        for &(j, s) in &self.buffer {
            let c = self.child_of(x, self.node_of[self.place[j] as usize]);
            if open.contains(&c) {
                let e = entry.entry(c).or_insert((0.0, j, s));
                e.0 += s;
                if s > e.2 {
                    (e.1, e.2) = (j, s);
                }
                total += s;
            }
        }
        // shortcut: an outlet with no neighbour below it in an unfull child
        // (one it touches only at its own height) pours into the lowest
        // one; it never ran on the earth-like reference world at 60 and
        // 15 km (#1313); upgrade with a flat routing if it shows.
        if total <= 0.0 {
            let lowest = *open
                .iter()
                .min_by(|&&a, &&b| {
                    self.nodes[a]
                        .pit
                        .total_cmp(&self.nodes[b].pit)
                        .then(a.cmp(&b))
                })
                .expect("a child to spill into");
            let pit = self.leaf(lowest);
            self.receive(pit, amount, lowest);
            return;
        }
        for (c, (share, j, _)) in entry {
            let leaf = self.steepest(j);
            self.receive(leaf, amount * share / total, c);
        }
    }

    /// The leaf whose pit the steepest descent from floor cell `k` on the
    /// floor's heights ends at.
    fn steepest(&mut self, mut k: usize) -> usize {
        loop {
            self.drainage.descent(k, self.height, &mut self.buffer);
            match self
                .buffer
                .iter()
                .max_by(|a, b| a.1.total_cmp(&b.1).then(b.0.cmp(&a.0)))
            {
                Some(&(j, _)) => k = j,
                None => return self.leaf(self.node_of[self.place[k] as usize]),
            }
        }
    }

    /// The child of `x` whose subtree holds node `y`.
    fn child_of(&self, x: usize, mut y: usize) -> usize {
        while let Some(p) = self.nodes[y].parent.filter(|&p| p != x) {
            y = p;
        }
        y
    }

    /// Adds `amount` to the lake that holds leaf `leaf` (the highest formed
    /// node above it, up to `limit`), which floods on, and spills on up to
    /// `limit` once full.
    fn receive(&mut self, leaf: usize, amount: f64, limit: usize) {
        let mut y = leaf;
        while y != limit
            && let Some(p) = self.nodes[y].parent
            && self.lakes[p].formed
        {
            y = p;
        }
        self.lakes[y].supply += amount;
        if !self.lakes[y].full {
            self.grow(y);
        }
        if self.lakes[y].full && y != limit {
            let parent = self.nodes[y]
                .parent
                .expect("a node below the limit has a parent");
            self.resolve(parent, limit);
        }
    }

    /// The lakes standing in node `x`'s subtree, into `held`: a formed
    /// node's own lake (its children's cells and the cells its flood
    /// took), closed or open as it is full, or its playa when water reaches
    /// it but floods no cell; otherwise its children's.
    fn emit(&self, x: usize, held: &mut Held) {
        // A stack, not calls: the tree may be thousands of nodes deep.
        let mut stack = vec![x];
        while let Some(y) = stack.pop() {
            if !self.lakes[y].formed {
                stack.extend(self.nodes[y].children.iter().rev());
                continue;
            }
            let mut cells = Vec::new();
            self.flooded(y, &mut cells);
            // A parent's lake starts from its full children's: only a leaf
            // floods no cell.
            if cells.is_empty() && self.lakes[y].supply > 0.0 {
                held.playas.push(self.nodes[y].cells[0]);
            }
            if self.lakes[y].full {
                held.open.extend(cells);
            } else {
                held.closed.extend(cells);
            }
        }
    }

    /// The cells of a formed node's lake: all of its children's (they are
    /// full), then the ones its flood took.
    fn flooded(&self, x: usize, out: &mut Vec<usize>) {
        // Children first, in order, then the node: a stack of (node, next
        // child), not calls.
        let mut stack = vec![(x, 0)];
        while let Some((y, i)) = stack.pop() {
            if let Some(&c) = self.nodes[y].children.get(i) {
                stack.push((y, i + 1));
                stack.push((c, 0));
            } else {
                out.extend(&self.nodes[y].cells[..self.lakes[y].taken]);
            }
        }
    }
}

#[cfg(test)]
#[path = "hierarchy_tests.rs"]
pub(super) mod tests;
