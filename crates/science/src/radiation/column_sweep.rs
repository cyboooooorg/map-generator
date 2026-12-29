//! Infrared fluxes at every level of a column, up and down, for the
//! radiative-convective equilibrium that iterates on them (Wiki study 46
//! § 2, issue #852): one sweep up and one down per bin and g-point,
//! `F↑(i+1) = F↑(i) t + B̄ (1 − t)` with the layer's mean Planck flux
//! `B̄` and its transmission `t`, at [`DIFFUSIVITY`], ported from the
//! study's probe.
//!
//! The gases overlap within a bin as in [`radiate`] (at random, each
//! gas's g-points kept), but only the [`KEY_GASES`] deepest gases of a
//! bin are expanded as the product of their g-points, those whose slant
//! depth through the whole column exceeds [`KEY_DEPTH`]; a weaker gas over
//! [`WEAK_DEPTH`] passes each layer by its layer-mean transmission, and
//! the rest are dropped. A layer's slant depths are kept per layer (some
//! 3 MB for 80 layers), so that moving one level's temperature refreshes
//! only that level and the two layers around it ([`Sweep::set_temperature`]).
//!
//! The column's water clouds ([`Cloud`]) are a thin grey screen of weight
//! `w` (cover times emissivity) inside their layer, both ways: above it
//! the upward light is `(1 − w) F↑clear + w F↑cloud`, the cloudy share
//! leaving the screen as a black body at its temperature; below it the
//! downward light is `(1 − w) F↓clear + w F↓cloud` likewise (Manabe &
//! Wetherald 1967, Table 1, their clouds black in the infrared). The
//! screen sits in its layer as [`radiate`] places it: its Planck flux, and
//! the share of the layer's emission and transmission on its far side,
//! linear in `ln p` across the layer, so that the outgoing flux is
//! `radiate`'s.
//!
//! The ground is black unless [`Sweep::set_emissivity`] makes it grey: it
//! then sends up `ε B + (1 − ε) F↓` per stream (Kirchhoff's law, Wiki
//! study 86), so the sweep runs down first.
//!
//! The bins a cold column cannot send out ([`summed_bins`]) and the tail
//! band are the ground's, clear, as [`radiate`] takes them for a column
//! that leaves bins out. A column warm enough to sum every bin sends its
//! tail through the near infrared's absorption, as [`radiate`] does
//! (issue #910): each level's tail is the same sweep per stream on its
//! layer depths ([`beyond::level_fluxes`], [`sweep_streams`]), so that
//! the air takes the tail where its gases absorb it, and what leaves the
//! top is that sweep's, [`beyond::beyond`]'s to rounding, computed once. The tail adds nothing to the Λ
//! diagonal.

use super::spectrum::{self, BANDS, BINS, DIFFUSIVITY, FastLevel, G, LINE_GASES, POINTS};
use super::{Cloud, Column, Depths, OzoneProfile, PartialPressures, beyond, deepen, summed_bins};

#[cfg(test)]
#[path = "column_sweep_tests.rs"]
mod tests;

/// Calibration: the most gases of a bin whose g-points the sweep expands
/// as a product, 3: Wiki study 46 § 2 measured, on Earth's air, every
/// level's net flux within 3.26e-4 W/m² of every gas expanded with three
/// (16 ms a sweep), 1.14 W/m² off with two, exact with four (91 ms).
///
/// Page: `docs/science/radiative-transfer.md`, "Calibrations of the equilibrium".
const KEY_GASES: usize = 3;

/// Calibration: the slant depth through the whole column (the deepest
/// g-point of the bin) over which a gas is a key gas of its bin, 1e-2:
/// the probe's threshold of Wiki study 46 § 2, checked on Earth's air
/// against every gas expanded.
///
/// Page: `docs/science/radiative-transfer.md`, "Calibrations of the equilibrium".
const KEY_DEPTH: f32 = 1e-2;

/// Calibration: the slant depth through the whole column over which a gas
/// that is not a key gas is kept, by its layer-mean transmission, 1e-6;
/// a shallower one is dropped from the bin. The probe's threshold of Wiki
/// study 46 § 2, checked on Earth's air against every gas expanded.
///
/// Page: `docs/science/radiative-transfer.md`, "Calibrations of the equilibrium".
const WEAK_DEPTH: f32 = 1e-6;

/// Calibration: the span, K, of the central difference that gives each
/// band's `dB/dT` for [`LevelFluxes::lambda`], `B(T + ½) − B(T − ½)`, 1 K:
/// a numerical choice of the probe (Wiki study 46 § 2, "numerical
/// settings").
///
/// Page: `docs/science/radiative-transfer.md`, "Calibrations of the equilibrium".
const PLANCK_STEP_K: f64 = 1.0;

/// A layer's slant optical depth at each g-point of each gas with lines.
type LayerLines = [[f32; POINTS]; LINE_GASES];

/// A column's infrared state, ready to sweep: a copy of its levels, their
/// opacities, each layer's slant depths, each level's Planck flux and its
/// derivative, and its cloud screen.
pub(crate) struct Sweep {
    /// Index of the top level.
    n: usize,
    /// Bins summed ([`summed_bins`]).
    bins: usize,
    has: [bool; LINE_GASES],
    levels: Vec<spectrum::Level>,
    /// Span in `ln p` of each layer.
    span: Vec<f64>,
    fast: Vec<FastLevel>,
    /// Each layer's slant depths: the gases' lines and the smooth part.
    lines: Vec<Box<LayerLines>>,
    smooth: Vec<[f32; BINS]>,
    /// The slant depths of the air above the top, per gas with lines.
    above: Box<[Depths; LINE_GASES]>,
    planck: Vec<[f64; BANDS]>,
    /// `dB/dT` of each level, W/m²/K ([`PLANCK_STEP_K`]).
    dplanck: Vec<[f64; BANDS]>,
    /// The ground's flux in the bins left out and the tail, W/m².
    rest: f64,
    /// The ground's infrared emissivity, grey (1, black, unless
    /// [`Sweep::set_emissivity`]).
    emissivity: f64,
    cloud: Option<Cloud>,
    /// The column's temperatures and gases per level, and the rest of
    /// it, for the tail's sum past the longwave table ([`Sweep::column`]).
    temperature: Vec<f64>,
    gases: Vec<PartialPressures>,
    step: f64,
    last: f64,
    gravity_m_s2: f64,
    ozone: OzoneProfile,
    n2o: f64,
    haze: f64,
    skin_k: f64,
    /// What the haze and the ice above the top add to half the top
    /// level's rate ([`spectrum::haze_above`]).
    haze_above: [f64; 2],
    /// How many gases a bin expands ([`KEY_GASES`]; the tests expand
    /// every gas).
    key_gases: usize,
}

/// The infrared fluxes of a [`Sweep`], W/m², one per level (`middle` one
/// per layer), the ground first.
#[derive(Clone, Debug, Default)]
pub(crate) struct LevelFluxes {
    pub(crate) up: Vec<f64>,
    pub(crate) down: Vec<f64>,
    /// The net flux upward, `F↑ − F↓`, in the middle of each layer, half
    /// of its optical depth, where the levels' halves of it meet: a level's infrared
    /// gain is what passes one middle and not the next
    /// ([`super::super::rce`]).
    pub(crate) middle: Vec<f64>,
    /// What leaves the top of the column, the air above its top level
    /// included (as [`radiate`]'s sum).
    pub(crate) outgoing: f64,
    /// The diagonal of the approximate Λ operator, W/m²/K: what each
    /// level's own emission grows by per kelvin, the half-layers around
    /// it (and the air above the top level) included, for the
    /// equilibrium's iteration to divide by. Between the middles of its
    /// layers a level loses up to 1.5 times it, where they are thin.
    pub(crate) lambda: Vec<f64>,
}

/// The work buffers of [`Sweep::fluxes`], over the product of the key
/// gases' g-points: sized for [`KEY_GASES`], grown when a sweep expands
/// more (the tests that expand every gas).
pub(crate) struct SweepWork {
    weight: Vec<f64>,
    above: Vec<f64>,
    layers: Vec<f64>,
    streams: StreamWork,
    /// The tail's sweep ([`beyond::level_fluxes`]).
    beyond: beyond::Workspace,
}

impl SweepWork {
    pub(crate) fn new() -> SweepWork {
        let points = G.pow(KEY_GASES as u32);
        SweepWork {
            weight: vec![0.0; points],
            above: vec![0.0; points],
            layers: Vec::new(),
            streams: StreamWork::new(points),
            beyond: beyond::Workspace::new(),
        }
    }
}

impl Sweep {
    /// The sweep of `column`, its ground black at its lowest level's
    /// temperature (the climate's) until [`Sweep::set_emissivity`].
    pub(super) fn new(column: &Column) -> Sweep {
        let n = column.top();
        let mut sweep = Sweep {
            n,
            bins: summed_bins(column.temperature),
            has: column.has_lines,
            levels: (0..=n).map(|i| column.level(i)).collect(),
            span: (0..n).map(|i| column.span(i)).collect(),
            fast: (0..=n).map(|_| FastLevel::default()).collect(),
            lines: (0..n)
                .map(|_| Box::new([[0.0; POINTS]; LINE_GASES]))
                .collect(),
            smooth: vec![[0.0; BINS]; n],
            above: Box::new(std::array::from_fn(|_| Depths::new(POINTS))),
            planck: vec![[0.0; BANDS]; n + 1],
            dplanck: vec![[0.0; BANDS]; n + 1],
            rest: 0.0,
            emissivity: 1.0,
            cloud: column.cloud,
            temperature: column.temperature.to_vec(),
            gases: column.levels.to_vec(),
            step: column.step,
            last: column.last,
            gravity_m_s2: column.gravity_m_s2,
            ozone: column.ozone,
            n2o: column.n2o,
            haze: column.haze,
            skin_k: column.skin_k,
            haze_above: [0.0; 2],
            key_gases: KEY_GASES,
        };
        sweep.refresh_all();
        sweep
    }

    /// Its ground grey, of infrared emissivity `emissivity` (0 to 1) in
    /// every band (Wiki study 86).
    pub(crate) fn set_emissivity(&mut self, emissivity: f64) {
        self.emissivity = emissivity;
    }

    /// Moves level `level` to `t_k`, refreshing it and the layers on either
    /// side (the screen's Planck flux follows its layer's levels); all of
    /// it when the bins summed change.
    pub(crate) fn set_temperature(&mut self, level: usize, t_k: f64) {
        self.levels[level].temperature_k = t_k;
        self.temperature[level] = t_k;
        let bins = summed_bins(&self.temperature);
        if bins != self.bins {
            self.bins = bins;
            self.refresh_all();
            return;
        }
        self.refresh_level(level);
        if level > 0 {
            self.refresh_layer(level - 1);
        }
        if level < self.n {
            self.refresh_layer(level);
        }
    }

    fn refresh_all(&mut self) {
        for i in 0..=self.n {
            self.refresh_level(i);
        }
        for j in 0..self.n {
            self.refresh_layer(j);
        }
    }

    fn refresh_level(&mut self, i: usize) {
        let bins = self.bins;
        spectrum::fast_level(&self.levels[i], bins, &mut self.fast[i]);
        let t = self.levels[i].temperature_k;
        spectrum::planck_spectrum_upto(t, bins, &mut self.planck[i]);
        let (mut warm, mut cold) = ([0.0; BANDS], [0.0; BANDS]);
        spectrum::planck_spectrum_upto(t + 0.5 * PLANCK_STEP_K, bins, &mut warm);
        spectrum::planck_spectrum_upto(t - 0.5 * PLANCK_STEP_K, bins, &mut cold);
        for (d, (w, c)) in self.dplanck[i].iter_mut().zip(warm.iter().zip(&cold)) {
            *d = (w - c) / PLANCK_STEP_K;
        }
        if i == 0 {
            let mut ground = [0.0; BANDS];
            spectrum::planck_spectrum(t, &mut ground);
            self.rest = ground[bins..].iter().sum();
        }
        if i == self.n {
            self.haze_above = spectrum::haze_above(&self.levels[i], self.haze);
            let m = bins * G;
            for (k, gas) in self.above.iter_mut().enumerate() {
                if self.has[k] {
                    gas.above(&self.fast[i].lines[k][..m]);
                }
            }
        }
    }

    fn refresh_layer(&mut self, j: usize) {
        let m = self.bins * G;
        let slant = (DIFFUSIVITY * self.span[j]) as f32;
        let (bottom, top) = (&self.fast[j], &self.fast[j + 1]);
        for (k, depth) in self.lines[j].iter_mut().enumerate() {
            depth.fill(0.0);
            if self.has[k] {
                deepen(
                    &mut depth[..m],
                    (&top.lines[k][..m], &top.lines_ln[k][..m]),
                    (&bottom.lines[k][..m], &bottom.lines_ln[k][..m]),
                    slant,
                );
            }
        }
        let bins = self.bins;
        let smooth = &mut self.smooth[j];
        smooth.fill(0.0);
        deepen(
            &mut smooth[..bins],
            (&top.smooth[..bins], &top.smooth_ln[..bins]),
            (&bottom.smooth[..bins], &bottom.smooth_ln[..bins]),
            slant,
        );
    }

    /// The fluxes at every level, into `out`, with `work`'s buffers.
    pub(crate) fn fluxes(&self, work: &mut SweepWork, out: &mut LevelFluxes) {
        let n = self.n;
        for v in [&mut out.up, &mut out.down, &mut out.lambda] {
            v.clear();
            v.resize(n + 1, 0.0);
        }
        out.middle.clear();
        out.middle.resize(n, 0.0);
        out.outgoing = 0.0;
        for b in 0..self.bins {
            self.sweep_bin(b, work, out);
        }
        if self.bins == BINS {
            // A column that sums every bin sends its tail through the near
            // infrared's absorption, as `radiate` does (`with_tail`).
            let column = self.column();
            out.outgoing += beyond::level_fluxes(
                &column,
                self.emissivity,
                &mut work.beyond,
                &mut work.streams,
                &mut work.layers,
                out,
            );
        } else {
            // The column is clear there: nothing comes down to reflect.
            let sent = self.emissivity * self.rest;
            for up in out.up.iter_mut().chain(&mut out.middle) {
                *up += sent;
            }
            out.outgoing += sent;
        }
    }

    /// The column swept, at its current temperatures, its ground black
    /// at its lowest level's (the climate's): the tail takes the sweep's
    /// emissivity apart ([`beyond::level_fluxes`]).
    fn column(&self) -> Column<'_> {
        Column {
            temperature: &self.temperature,
            levels: &self.gases,
            step: self.step,
            last: self.last,
            gravity_m_s2: self.gravity_m_s2,
            has_lines: self.has,
            ozone: self.ozone,
            n2o: self.n2o,
            haze: self.haze,
            skin_k: self.skin_k,
            cloud: self.cloud,
            #[cfg(test)]
            ground: None,
        }
    }

    /// The gases of bin `b` with lines: the key gases, deepest first, and
    /// the weak ones, each list with its length.
    fn gases_of(&self, b: usize) -> (([usize; LINE_GASES], usize), ([usize; LINE_GASES], usize)) {
        let mut found = [(0.0f32, 0usize); LINE_GASES];
        let mut count = 0;
        for k in 0..LINE_GASES {
            if !self.has[k] {
                continue;
            }
            let mut deepest = 0.0f32;
            for p in b * G..(b + 1) * G {
                let mut depth: f32 = self.lines.iter().map(|layer| layer[k][p]).sum();
                depth += self.above[k].depth[p];
                deepest = deepest.max(depth);
            }
            if deepest > WEAK_DEPTH {
                found[count] = (deepest, k);
                count += 1;
            }
        }
        found[..count].sort_by(|a, b| b.0.total_cmp(&a.0));
        let (mut key, mut keys) = ([0; LINE_GASES], 0);
        let (mut weak, mut weaks) = ([0; LINE_GASES], 0);
        for &(depth, k) in &found[..count] {
            if depth > KEY_DEPTH && keys < self.key_gases {
                key[keys] = k;
                keys += 1;
            } else {
                weak[weaks] = k;
                weaks += 1;
            }
        }
        ((key, keys), (weak, weaks))
    }

    /// One bin's sweeps, added to `out`.
    fn sweep_bin(&self, b: usize, work: &mut SweepWork, out: &mut LevelFluxes) {
        let n = self.n;
        let wg = spectrum::weights();
        let ((key, keys), (weak, weaks)) = self.gases_of(b);
        let (key, weak) = (&key[..keys], &weak[..weaks]);
        let points = G.pow(keys as u32);
        if work.weight.len() < points {
            work.weight.resize(points, 0.0);
            work.above.resize(points, 0.0);
        }
        // The weights of the product of the key gases' g-points, the first
        // key gas the slowest index.
        work.weight[0] = 1.0;
        let mut len = 1;
        for _ in key {
            for c in (0..len).rev() {
                let v = work.weight[c];
                for (w, g) in work.weight[c * G..(c + 1) * G].iter_mut().zip(wg) {
                    *w = v * g;
                }
            }
            len *= G;
        }
        if work.layers.len() < n * points {
            work.layers.resize(n * points, 0.0);
        }
        // The share of the layer's weak gases and smooth part a ray keeps,
        // times the key gases' transmissions at each point of the product
        // into `through`; returns the layer's mean transmission.
        let transmit = |smooth: f32, depth: &dyn Fn(usize, usize) -> f32, through: &mut [f64]| {
            let mut mean = (-f64::from(smooth)).exp();
            for &k in weak {
                let m: f64 = (0..G)
                    .map(|g| wg[g] * (-f64::from(depth(k, b * G + g))).exp())
                    .sum();
                mean *= m;
            }
            through[0] = mean;
            let mut len = 1;
            for &k in key {
                let mut e = [0.0; G];
                let mut m = 0.0;
                for g in 0..G {
                    e[g] = (-f64::from(depth(k, b * G + g))).exp();
                    m += wg[g] * e[g];
                }
                mean *= m;
                for c in (0..len).rev() {
                    let v = through[c];
                    for g in 0..G {
                        through[c * G + g] = v * e[g];
                    }
                }
                len *= G;
            }
            mean
        };
        let mut mean = vec![0.0; n];
        for (j, (layer, mean)) in self.lines.iter().zip(&mut mean).enumerate() {
            let through = &mut work.layers[j * points..(j + 1) * points];
            *mean = transmit(self.smooth[j][b], &|k, p| layer[k][p], through);
        }
        // The uniform air above the top level.
        let smooth_above = (DIFFUSIVITY
            * spectrum::smooth_above_bin(f64::from(self.fast[n].smooth[b]), b, self.haze_above))
            as f32;
        let above = &self.above;
        let above_mean = transmit(
            smooth_above,
            &|k, p| above[k].depth[p],
            &mut work.above[..points],
        );
        for (j, mean) in mean.iter().enumerate() {
            let emitted = 1.0 - mean;
            out.lambda[j] += 0.5 * self.dplanck[j][b] * emitted;
            out.lambda[j + 1] += 0.5 * self.dplanck[j + 1][b] * emitted;
        }
        out.lambda[n] += 2.0 * self.dplanck[n][b] * (1.0 - above_mean);
        out.outgoing += sweep_streams(
            &Streams {
                weight: &work.weight[..points],
                layers: &work.layers[..n * points],
                above: &work.above[..points],
                planck: &|i| self.planck[i][b],
                cloud: self.cloud,
                emissivity: self.emissivity,
            },
            &mut work.streams,
            out,
        );
    }
}

/// One spectral part's streams through a column of `n` layers: each
/// stream's weight, its transmission through each layer (`n` times the
/// streams, the ground's layer first) and through the uniform air above
/// the top, each level's Planck flux, the column's cloud screen and its
/// ground's emissivity.
pub(super) struct Streams<'a> {
    pub(super) weight: &'a [f64],
    pub(super) layers: &'a [f64],
    pub(super) above: &'a [f64],
    pub(super) planck: &'a dyn Fn(usize) -> f64,
    pub(super) cloud: Option<Cloud>,
    /// The ground's infrared emissivity, grey: 1 for a black ground.
    pub(super) emissivity: f64,
}

/// The buffers of [`sweep_streams`], one value per stream.
pub(super) struct StreamWork {
    up: Vec<f64>,
    down: Vec<f64>,
    up_cloud: Vec<f64>,
    down_cloud: Vec<f64>,
}

impl StreamWork {
    fn new(points: usize) -> StreamWork {
        StreamWork {
            up: vec![0.0; points],
            down: vec![0.0; points],
            up_cloud: vec![0.0; points],
            down_cloud: vec![0.0; points],
        }
    }

    /// Grows each buffer to `points` if it is shorter.
    fn fit(&mut self, points: usize) {
        for v in [
            &mut self.up,
            &mut self.down,
            &mut self.up_cloud,
            &mut self.down_cloud,
        ] {
            if v.len() < points {
                v.resize(points, 0.0);
            }
        }
    }
}

/// The stream `entering` a layer of transmission `t` when it reaches its
/// middle: across half of its depth (transmission `√t`), a slab at that
/// half's mean Planck flux `half`.
fn to_middle(entering: f64, half: f64, t: f64) -> f64 {
    let through = t.sqrt();
    entering * through + half * (1.0 - through)
}

/// The mean over the sky of a flux `clear` where no cloud is and `cloudy`
/// under or over the screen.
fn over_the_sky(cloud: Option<Cloud>, clear: f64, cloudy: f64) -> f64 {
    cloud.map_or(clear, |cloud| {
        (1.0 - cloud.weight) * clear + cloud.weight * cloudy
    })
}

/// The cloud's `screen` seen from the middle of its own layer, through
/// the share `between` of the half-layer that parts them: that share's
/// transmission and emission, each linear in `ln p` as [`sweep_streams`]
/// takes the screen's across the whole layer. The screen's own flux at 0,
/// [`to_middle`] at 1.
fn screen_to_middle(screen: f64, between: f64, half: f64, t: f64) -> f64 {
    let absorbed = between * (1.0 - t.sqrt());
    screen * (1.0 - absorbed) + half * absorbed
}

/// Sweeps `s` down from space, then up from a grey ground at the lowest
/// level's Planck flux, `F(i+1) = F(i) t + B̄ (1 − t)` per stream, under
/// the cloud screen (the module's documentation), adding each level's
/// fluxes to `out.up` and `out.down`, and to `out.middle` the net flux in
/// each layer's middle, reached through a half-layer at its own mean
/// Planck flux ([`to_middle`]): two halves of one slab would send as much
/// up as down, and hide what the layer's own levels differ by. Returns what leaves the top, the air
/// above it included. The ground sends up `ε B + (1 − ε) F↓` per stream
/// (Kirchhoff's law for a grey surface, as RTE+RRTMGP's
/// `lw_solver_noscat_oneangle` and RRTMG_LW's `rtrnmc` write it; Wiki
/// study 86).
pub(super) fn sweep_streams(s: &Streams, work: &mut StreamWork, out: &mut LevelFluxes) -> f64 {
    let points = s.weight.len();
    work.fit(points);
    let n = s.layers.len() / points;
    let (weight, cloud) = (s.weight, s.cloud);
    // Down from space, through the uniform air above the top level.
    let top = (s.planck)(n);
    let mut below = 0.0;
    for (c, (&w, &t)) in weight.iter().zip(s.above).enumerate() {
        work.down[c] = top * (1.0 - t);
        below += w * work.down[c];
    }
    out.down[n] += below;
    // Down to the ground.
    for j in (0..n).rev() {
        let through = &s.layers[j * points..(j + 1) * points];
        let (low, high) = ((s.planck)(j), (s.planck)(j + 1));
        let mid = 0.5 * (low + high);
        let upper = 0.5 * (mid + high);
        let (mut clear, mut middle) = (0.0, 0.0);
        for c in 0..points {
            let t = through[c];
            middle += weight[c] * to_middle(work.down[c], upper, t);
            let down = work.down[c] * t + mid * (1.0 - t);
            work.down[c] = down;
            clear += weight[c] * down;
        }
        let mut cloudy_middle = middle;
        below = match cloud {
            Some(cloud) if j <= cloud.layer => {
                let mut cloudy = 0.0;
                if j == cloud.layer {
                    // The screen seen from under it: the part of the
                    // layer below it, `x` of its span.
                    let x = cloud.up;
                    let screen = low + x * (high - low);
                    // The screen over the middle hides the sky from it.
                    if x > 0.5 {
                        cloudy_middle = (0..points)
                            .map(|c| {
                                weight[c]
                                    * screen_to_middle(screen, 2.0 * x - 1.0, upper, through[c])
                            })
                            .sum();
                    }
                    for c in 0..points {
                        let t = through[c];
                        let down = screen * ((1.0 - x) + x * t) + x * mid * (1.0 - t);
                        work.down_cloud[c] = down;
                        cloudy += weight[c] * down;
                    }
                } else {
                    cloudy_middle = 0.0;
                    for c in 0..points {
                        let t = through[c];
                        cloudy_middle += weight[c] * to_middle(work.down_cloud[c], upper, t);
                        let down = work.down_cloud[c] * t + mid * (1.0 - t);
                        work.down_cloud[c] = down;
                        cloudy += weight[c] * down;
                    }
                }
                (1.0 - cloud.weight) * clear + cloud.weight * cloudy
            }
            _ => clear,
        };
        out.down[j] += below;
        out.middle[j] -= over_the_sky(cloud, middle, cloudy_middle);
    }
    // Up from the grey ground: it sends `ε B` and reflects `1 − ε` of
    // what comes down to it, per stream (Kirchhoff's law; Wiki study 86).
    // At ε = 1 the products are exact: a black ground's bits.
    let (e, ground) = (s.emissivity, (s.planck)(0));
    let mut sent = 0.0;
    for (c, &w) in weight.iter().enumerate() {
        let down = match cloud {
            Some(cloud) => (1.0 - cloud.weight) * work.down[c] + cloud.weight * work.down_cloud[c],
            None => work.down[c],
        };
        work.up[c] = e * ground + (1.0 - e) * down;
        sent += w * work.up[c];
    }
    out.up[0] += sent;
    for j in 0..n {
        let through = &s.layers[j * points..(j + 1) * points];
        let (low, high) = ((s.planck)(j), (s.planck)(j + 1));
        let mid = 0.5 * (low + high);
        let lower = 0.5 * (low + mid);
        let (mut clear, mut middle) = (0.0, 0.0);
        for c in 0..points {
            let t = through[c];
            middle += weight[c] * to_middle(work.up[c], lower, t);
            let up = work.up[c] * t + mid * (1.0 - t);
            work.up[c] = up;
            clear += weight[c] * up;
        }
        let mut cloudy_middle = middle;
        out.up[j + 1] += match cloud {
            Some(cloud) if j >= cloud.layer => {
                let mut cloudy = 0.0;
                if j == cloud.layer {
                    // The screen `x` up its layer: its own Planck flux,
                    // seen through the layer above it, and that part's
                    // emission, each linear in `ln p` as `radiate`
                    // takes them.
                    let x = cloud.up;
                    let screen = low + x * (high - low);
                    // The screen under the middle hides the ground from it.
                    if x <= 0.5 {
                        cloudy_middle = (0..points)
                            .map(|c| {
                                weight[c]
                                    * screen_to_middle(screen, 1.0 - 2.0 * x, lower, through[c])
                            })
                            .sum();
                    }
                    for c in 0..points {
                        let t = through[c];
                        let up = screen * (x + (1.0 - x) * t) + (1.0 - x) * mid * (1.0 - t);
                        work.up_cloud[c] = up;
                        cloudy += weight[c] * up;
                    }
                } else {
                    cloudy_middle = 0.0;
                    for c in 0..points {
                        let t = through[c];
                        cloudy_middle += weight[c] * to_middle(work.up_cloud[c], lower, t);
                        let up = work.up_cloud[c] * t + mid * (1.0 - t);
                        work.up_cloud[c] = up;
                        cloudy += weight[c] * up;
                    }
                }
                (1.0 - cloud.weight) * clear + cloud.weight * cloudy
            }
            _ => clear,
        };
        out.middle[j] += over_the_sky(cloud, middle, cloudy_middle);
    }
    // What leaves the top, the air above it included.
    let mut outgoing = 0.0;
    for (c, (&w, &t)) in weight.iter().zip(s.above).enumerate() {
        let up = match cloud {
            Some(cloud) => (1.0 - cloud.weight) * work.up[c] + cloud.weight * work.up_cloud[c],
            None => work.up[c],
        };
        outgoing += w * (up * t + top * (1.0 - t));
    }
    outgoing
}
