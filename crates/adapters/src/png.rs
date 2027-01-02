//! A raster as an 8-bit RGB PNG.

use science::surface::Material;
use timeline::Code;
use world::climate::{
    COLDEST, KOPPEN, MEAN, PRECIPITATION_DRIEST, PRECIPITATION_MEAN, PRECIPITATION_SUMMER_DRIEST,
    PRECIPITATION_SUMMER_MEAN, PRECIPITATION_SUMMER_WETTEST, PRECIPITATION_WETTEST,
    PRECIPITATION_WINTER_DRIEST, PRECIPITATION_WINTER_WETTEST, SEA_ICE, SUMMER, WARM_SEASON,
    WARMEST,
};
use world::cloud::{BLUE, GREEN, RED, TOP};
use world::relief::{HEIGHT, SEA, TERRAIN, TERRAINS, terrain_code};
use world::storm::KIND;
use world::surface::{
    BIOME, BIOMES, LIQUID, LIQUIDS, MATERIAL, SNOW_SEASON, VEGETATION, biome_code, liquid_code,
    material_code,
};
use world::wind::{BAND, ZONAL};
use world::{FieldId, Raster, World};

/// The value of a land pixel on the sea ice's ramp: the field is 0 on
/// land, like open sea, so the export marks land apart.
pub const LAND: f32 = 2.0;

/// The value of a sea pixel on the ramps of the layers that are 0 on the
/// sea as on a bare land cell (`surface.snow-season`,
/// `surface.vegetation`): the export sets it, the ramps draw it in the
/// sea colour.
pub const SEA_PIXEL: f32 = -1.0;

/// Definition: the freezing point of water at standard pressure, 0 °C in
/// kelvin, where the temperature ramp is white.
const FREEZING: f32 = 273.15;

/// A colour ramp: stops sorted by value, linear between them, clamped at
/// the ends.
#[derive(Clone, Debug)]
pub struct Ramp {
    stops: Vec<(f32, [u8; 3])>,
    /// Whether the export draws a giant's own colours, cell by cell, the
    /// stops being the legend alone ([`Ramp::true_band`]).
    own_colours: bool,
}

/// How `surface.biome` and the bands of a giant (`wind.band`) are drawn.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BiomeStyle {
    /// The ground's or the clouds' own colours, as seen from orbit.
    #[default]
    Realistic,
    /// Colours chosen to tell every two biomes, or bands, apart.
    Schematic,
}

impl Ramp {
    /// A ramp through `stops`.
    ///
    /// # Panics
    ///
    /// Panics unless `stops` is non-empty and sorted by value.
    pub fn new(stops: Vec<(f32, [u8; 3])>) -> Ramp {
        assert!(!stops.is_empty(), "a ramp needs at least one stop");
        assert!(
            stops.windows(2).all(|pair| pair[0].0 <= pair[1].0),
            "the stops of a ramp must be sorted by value"
        );
        Ramp {
            stops,
            own_colours: false,
        }
    }

    /// Black at `min`, white at `max`.
    pub fn grey(min: f32, max: f32) -> Ramp {
        Ramp::new(vec![(min, [0, 0, 0]), (max, [255, 255, 255])])
    }

    /// The relief ramp of the exports, for heights in metres: deep sea to
    /// shallows in blues, lowlands green, then ochre, brown and snow.
    ///
    /// A display choice, not a physical value: a cartographic
    /// hypsometric tint chosen for legibility.
    pub fn relief() -> Ramp {
        Ramp::new(vec![
            (-8000.0, [8, 29, 88]),
            (-200.0, [44, 127, 184]),
            (-0.5, [161, 218, 236]),
            (0.0, [57, 135, 64]),
            (1000.0, [201, 188, 109]),
            (3000.0, [140, 90, 50]),
            (6000.0, [250, 250, 250]),
        ])
    }

    /// The relief ramp of a world without a sea, for heights in metres
    /// from its datum: no blue, a tint from dark brown in the lows to
    /// pale in the highs, as the topographic maps of Mars.
    ///
    /// A display choice, not a physical value.
    pub fn dry() -> Ramp {
        Ramp::new(vec![
            (-8000.0, [62, 44, 34]),
            (-2000.0, [118, 86, 62]),
            (0.0, [166, 128, 88]),
            (2000.0, [204, 170, 122]),
            (5000.0, [232, 214, 180]),
            (10000.0, [250, 250, 246]),
        ])
    }

    /// The sea mask's two colours: land 0, sea 1. A display choice.
    pub fn sea_mask() -> Ramp {
        Ramp::new(vec![(0.0, [166, 128, 88]), (1.0, [44, 127, 184])])
    }

    /// The temperature ramp, for kelvin on a fixed scale so worlds
    /// compare: deep blue far below freezing, white at the freezing point
    /// of water, then yellow, orange and dark red. [`ramp_for`] scales it
    /// to the body with [`Ramp::temperature_over`].
    ///
    /// A display choice, not a physical value.
    pub fn temperature() -> Ramp {
        Ramp::new(vec![
            (180.0, [49, 54, 149]),
            (250.0, [116, 173, 209]),
            (FREEZING, [250, 250, 250]),
            (290.0, [254, 224, 144]),
            (310.0, [244, 109, 67]),
            (350.0, [165, 0, 38]),
        ])
    }

    /// [`Ramp::temperature`] scaled to a body whose temperatures run from
    /// `low` to `high` kelvin, with the same colours:
    ///
    /// - inside the fixed scale (180 to 350 K): the fixed ramp, so that
    ///   Earth-like worlds compare;
    /// - across the freezing point of water but past the fixed scale: white
    ///   stays at 273.15 K and each side that overflows stretches about it
    ///   to `low` or `high`;
    /// - clear of the freezing point: the stops spread linearly over `low`
    ///   to `high` (white then marks no freezing);
    /// - a uniform body (`low == high`): the fixed ramp, which has a colour
    ///   for one temperature where a spread over no range has none.
    ///
    /// A display choice, not a physical value.
    ///
    /// # Panics
    ///
    /// Panics when `low > high` or either is NaN.
    pub fn temperature_over(low: f32, high: f32) -> Ramp {
        let fixed = Ramp::temperature();
        let (first, last) = (fixed.stops[0].0, fixed.stops[fixed.stops.len() - 1].0);
        if (low >= first && high <= last) || low == high {
            return fixed;
        }
        let across = low <= FREEZING && FREEZING <= high;
        let cold = (FREEZING - low.min(first)) / (FREEZING - first);
        let hot = (high.max(last) - FREEZING) / (last - FREEZING);
        let scale = |v: f32| {
            if !across {
                low + (v - first) / (last - first) * (high - low)
            } else if v < FREEZING {
                FREEZING + (v - FREEZING) * cold
            } else {
                FREEZING + (v - FREEZING) * hot
            }
        };
        Ramp::new(fixed.stops.iter().map(|&(v, c)| (scale(v), c)).collect())
    }

    /// The stops, sorted by value: what a legend of the ramp shows.
    pub fn stops(&self) -> &[(f32, [u8; 3])] {
        &self.stops
    }

    /// The sea ice's colours: open sea 0, ice 1, and [`LAND`] 2 for the
    /// cells the field leaves at 0 on land, which [`export`](crate::export)
    /// sets to [`LAND`]. A display choice.
    pub fn sea_ice() -> Ramp {
        Ramp::new(vec![
            (0.0, [44, 127, 184]),
            (1.0, [236, 244, 250]),
            (LAND, [166, 128, 88]),
        ])
    }

    /// The ramp of the precipitation fields, for fluxes in kg m⁻² s⁻¹ on
    /// a fixed scale so that worlds compare: dry tan at 0, through green,
    /// to deep blue at 25 mm a day (the stops are at 0, 1, 3, 6, 12 and
    /// 25 mm a day, each over 86 400 s).
    ///
    /// A display choice, not a physical value.
    pub fn precipitation() -> Ramp {
        const DAY: f32 = 86_400.0;
        Ramp::new(vec![
            (0.0, [222, 200, 150]),
            (1.0 / DAY, [196, 204, 120]),
            (3.0 / DAY, [96, 170, 84]),
            (6.0 / DAY, [38, 140, 120]),
            (12.0 / DAY, [44, 100, 180]),
            (25.0 / DAY, [8, 29, 88]),
        ])
    }

    /// The Köppen-Geiger classes: the sea colour of [`Ramp::sea_ice`] at
    /// code 0 (no class), then one colour per class at its code, 1 to 30
    /// in the order of `science::koppen::Class::ALL`. The projection takes
    /// the mode of a categorical field, so a pixel is exactly one colour.
    ///
    /// Source: Beck et al. (2023), legend.txt of koppen_geiger_tif.zip
    /// (figshare 10.6084/m9.figshare.21789074).
    pub fn koppen() -> Ramp {
        let mut stops = vec![Ramp::sea_ice().stops[0]];
        stops.extend([
            (1.0, [0, 0, 255]),
            (2.0, [0, 120, 255]),
            (3.0, [70, 170, 250]),
            (4.0, [255, 0, 0]),
            (5.0, [255, 150, 150]),
            (6.0, [245, 165, 0]),
            (7.0, [255, 220, 100]),
            (8.0, [255, 255, 0]),
            (9.0, [200, 200, 0]),
            (10.0, [150, 150, 0]),
            (11.0, [150, 255, 150]),
            (12.0, [100, 200, 100]),
            (13.0, [50, 150, 50]),
            (14.0, [200, 255, 80]),
            (15.0, [100, 255, 80]),
            (16.0, [50, 200, 0]),
            (17.0, [255, 0, 255]),
            (18.0, [200, 0, 200]),
            (19.0, [150, 50, 150]),
            (20.0, [150, 100, 150]),
            (21.0, [170, 175, 255]),
            (22.0, [90, 120, 220]),
            (23.0, [75, 80, 180]),
            (24.0, [50, 0, 135]),
            (25.0, [0, 255, 255]),
            (26.0, [55, 200, 255]),
            (27.0, [0, 125, 125]),
            (28.0, [0, 70, 95]),
            (29.0, [178, 178, 178]),
            (30.0, [102, 102, 102]),
        ]);
        Ramp::new(stops)
    }

    /// The summer half of the year: olive at 0 (the half of the steps 0
    /// to 5), pale yellow at 1 (steps 6 to 11). The field covers the sea
    /// too, so neither colour is a water colour.
    ///
    /// A display choice, not a physical value.
    pub fn summer() -> Ramp {
        Ramp::new(vec![(0.0, [128, 128, 64]), (1.0, [250, 230, 140])])
    }

    /// The time above the warm threshold, in days over a year of 365.25:
    /// pale at 0, through orange, to dark red at the whole year.
    ///
    /// A display choice, not a physical value.
    pub fn warm_season() -> Ramp {
        Ramp::new(vec![
            (0.0, [247, 247, 247]),
            (121.75, [253, 184, 99]),
            (365.25, [150, 20, 20]),
        ])
    }

    /// The material of the ground, one colour per code of
    /// `surface.material`: the sea colour of [`Ramp::sea_ice`] at
    /// `SEA_CODE` (0), then ice, regolith, rock, soil and salt. Sand (6)
    /// is reserved and never written. A display choice; salt is pink, a
    /// salt-lake playa's colour, so a salt flat is not read as ice (#996).
    pub fn material() -> Ramp {
        let mut stops = vec![Ramp::sea_ice().stops[0]];
        stops.extend(
            [
                (Material::Ice, [240, 244, 248]),
                (Material::Regolith, [150, 145, 138]),
                (Material::Rock, [74, 69, 64]),
                (Material::Soil, [139, 107, 74]),
                (Material::Salt, [240, 120, 180]),
            ]
            .map(|(m, c)| (f32::from(material_code(m)), c)),
        );
        Ramp::new(stops)
    }

    /// The wind along the parallels over `-top` to `top` m/s: blue against
    /// the spin, white at rest, red with it. A display choice.
    pub fn zonal_wind(top: f32) -> Ramp {
        Ramp::new(vec![
            (-top, [33, 102, 172]),
            (0.0, [247, 247, 247]),
            (top, [178, 24, 43]),
        ])
    }

    /// The bands of a giant, one colour per code of `wind.band`: grey where
    /// there is none, brown belts, cream zones, for contrast. A display
    /// choice; [`Ramp::true_band`] has the planet's colours.
    pub fn band() -> Ramp {
        Ramp::new(vec![
            (0.0, [150, 150, 150]),
            (1.0, [150, 100, 65]),
            (2.0, [240, 228, 200]),
        ])
    }

    /// The bands of the giant of `world` in its own colours under a white
    /// star, one per code of `wind.band` it has: 255 is a white sheet
    /// (`cloud.reflectance.*`, in sRGB), away from its storms, which the
    /// export draws in theirs. `None` without those fields.
    pub fn true_band(world: &World) -> Option<Ramp> {
        let field = |code| world.field(&FieldId(Code::of(code)));
        let band = field(BAND)?;
        let rgb = [field(RED)?, field(GREEN)?, field(BLUE)?];
        let calm = |k: usize| field(KIND).is_none_or(|storm| storm.values.get_f32(k) == 0.0);
        let mut stops: Vec<(f32, [u8; 3])> = Vec::new();
        for code in [0.0, 1.0, 2.0] {
            let cell = (0..band.values.len()).find(|&k| band.values.get_f32(k) == code && calm(k));
            if let Some(k) = cell {
                stops.push((code, rgb.map(|c| srgb(c.values.get_f32(k)))));
            }
        }
        (!stops.is_empty()).then(|| Ramp {
            own_colours: true,
            ..Ramp::new(stops)
        })
    }

    /// Whether the export draws a giant's own colours, cell by cell.
    pub(crate) fn own_colours(&self) -> bool {
        self.own_colours
    }

    /// The terrain units, one colour per code of `surface.terrain`: a
    /// display choice, for contrast.
    pub fn terrain() -> Ramp {
        let colours: [_; TERRAINS.len()] = [
            [110, 110, 110],
            [180, 120, 60],
            [190, 80, 60],
            [230, 180, 50],
            [88, 74, 62],
            [70, 140, 90],
            [150, 170, 220],
            [214, 222, 228],
        ];
        let codes = TERRAINS.map(|r| f32::from(terrain_code(r)));
        Ramp::new(codes.into_iter().zip(colours).collect())
    }

    /// The storm of a giant, one colour per code of `storm.kind`: a display
    /// choice, for contrast.
    pub fn storm() -> Ramp {
        let colours = [
            [225, 220, 205],
            [200, 70, 40],
            [90, 160, 220],
            [235, 150, 60],
            [120, 90, 170],
            [240, 205, 80],
            [30, 90, 90],
            [40, 50, 110],
        ];
        Ramp::new((0..8u8).map(f32::from).zip(colours).collect())
    }

    /// The cloud on top of a giant, one colour per code of `cloud.top`: a
    /// display choice, for contrast.
    pub fn cloud() -> Ramp {
        let colours = [
            [60, 90, 160],
            [110, 200, 220],
            [240, 225, 190],
            [255, 255, 255],
            [200, 140, 60],
            [70, 60, 80],
            [150, 145, 140],
        ];
        Ramp::new((0..7u8).map(f32::from).zip(colours).collect())
    }

    /// The liquid of the sea, one colour per code of `surface.liquid`:
    /// the land colour of [`Ramp::sea_ice`] at 0, then water,
    /// hydrocarbons, nitrogen and lava in the order of `LIQUIDS`. A
    /// display choice.
    pub fn liquid() -> Ramp {
        let mut stops = vec![(0.0, Ramp::sea_ice().colour(LAND))];
        stops.extend(
            LIQUIDS
                .iter()
                .zip([[40, 90, 170], [110, 70, 20], [170, 220, 230], [230, 90, 20]])
                .map(|(&k, c)| (f32::from(liquid_code(k)), c)),
        );
        Ramp::new(stops)
    }

    /// The named biomes, one colour per code of `surface.biome` in the
    /// order of `surface::BIOMES`, drawn in `style`. Display choices: the realistic
    /// style after the legacy's satellite-based colours, the schematic one
    /// for contrast.
    pub fn biome(style: BiomeStyle) -> Ramp {
        let colours = match style {
            // Flat colours of the ground from orbit, without light: the
            // albedo a renderer shades. Vegetation dark and olive, water
            // dark, after the legacy generator's surface colours
            // (`legacy-final`, `mapgen::biome::surface_color`, which follow
            // satellite imagery); hydrocarbon seas near black, Titan's
            // darkest radar and near-infrared surfaces (Stofan et al.
            // 2007). Two biomes may look alike, as they do from orbit.
            BiomeStyle::Realistic => [
                [166, 128, 88],  // none
                [18, 48, 86],    // ocean
                [200, 214, 226], // sea ice
                [22, 17, 12],    // hydrocarbon sea
                [40, 48, 60],    // nitrogen sea: clear, dark like water
                [196, 52, 12],   // lava sea
                [232, 238, 244], // ice sheet
                [222, 190, 178], // salt flat: a playa's pale pink, not ice (#996)
                [58, 52, 48],    // lava flows: cooled basalt
                [128, 118, 104], // regolith plain
                [212, 184, 138], // desert
                [138, 116, 88],  // bare ground
                [30, 58, 28],    // tropical rainforest
                [150, 132, 80],  // savanna
                [122, 124, 72],  // steppe
                [106, 104, 62],  // mediterranean scrub
                [48, 72, 34],    // subtropical forest
                [52, 74, 38],    // oceanic forest
                [42, 62, 32],    // continental forest
                [38, 56, 36],    // taiga
                [118, 112, 88],  // tundra
                [28, 60, 90],    // lake: the legacy's lake colour
            ],
            // Colours for telling the biomes apart, every two at least 80
            // apart in RGB (#1083): blues for water and ice, greens for
            // forests, yellows and browns for open and bare ground.
            BiomeStyle::Schematic => [
                [255, 0, 255],   // none
                [30, 60, 180],   // ocean
                [180, 210, 255], // sea ice
                [135, 30, 0],    // hydrocarbon sea
                [105, 225, 195], // nitrogen sea
                [255, 75, 0],    // lava sea
                [255, 255, 255], // ice sheet
                [240, 120, 180], // salt flat
                [60, 15, 30],    // lava flows
                [135, 165, 120], // regolith plain
                [240, 210, 120], // desert
                [180, 75, 60],   // bare ground
                [0, 105, 0],     // tropical rainforest
                [195, 165, 60],  // savanna
                [180, 255, 165], // steppe
                [120, 135, 45],  // mediterranean scrub
                [45, 180, 30],   // subtropical forest
                [60, 225, 120],  // oceanic forest
                [30, 150, 105],  // continental forest
                [15, 75, 75],    // taiga
                [165, 150, 195], // tundra
                [0, 150, 255],   // lake
            ],
        };
        Ramp::new(
            BIOMES
                .iter()
                .zip(colours)
                .map(|(b, c)| (f32::from(biome_code(*b)), c))
                .collect(),
        )
    }

    /// The days of snow cover: the sea colour at [`SEA_PIXEL`], then grey
    /// at 0 days to white at `max` days (the world's largest value, at
    /// least 1). A display choice.
    pub fn snow_season(max: f32) -> Ramp {
        Ramp::new(vec![
            (SEA_PIXEL, Ramp::sea_ice().stops[0].1),
            (0.0, [120, 120, 120]),
            (max.max(1.0), [255, 255, 255]),
        ])
    }

    /// The plant cover, 0 to 1: the sea colour at [`SEA_PIXEL`], then
    /// tan at 0 to green at 1. A display choice.
    pub fn vegetation() -> Ramp {
        Ramp::new(vec![
            (SEA_PIXEL, Ramp::sea_ice().stops[0].1),
            (0.0, [210, 190, 140]),
            (1.0, [30, 120, 40]),
        ])
    }

    /// The colour of `v`; NaN is black.
    pub fn colour(&self, v: f32) -> [u8; 3] {
        if v.is_nan() {
            return [0, 0, 0];
        }
        let (first_value, first_colour) = self.stops[0];
        if v <= first_value {
            return first_colour;
        }
        for pair in self.stops.windows(2) {
            let ((v0, c0), (v1, c1)) = (pair[0], pair[1]);
            if v <= v1 {
                let t = (v - v0) / (v1 - v0);
                return std::array::from_fn(|i| {
                    let a = f32::from(c0[i]);
                    let b = f32::from(c1[i]);
                    (a + (b - a) * t).round().clamp(0.0, 255.0) as u8
                });
            }
        }
        self.stops[self.stops.len() - 1].1
    }
}

/// The ramp a field of `world` is drawn with.
///
/// - `relief.height`: [`Ramp::relief`] when the world has a sea cell in
///   `relief.sea`, [`Ramp::dry`] otherwise (no mask counts as dry);
/// - `relief.sea`: [`Ramp::sea_mask`];
/// - the temperature fields (`climate.temperature.*`):
///   [`Ramp::temperature_over`] the body's range, from the lowest
///   finite value of `climate.temperature.coldest` to the highest of
///   `climate.temperature.warmest` (and of the field itself), so the
///   three share one scale; [`Ramp::temperature`] when none is finite;
/// - `climate.sea-ice`: [`Ramp::sea_ice`];
/// - the precipitation fields (`climate.precipitation.*`, the halves'
///   too): [`Ramp::precipitation`];
/// - `climate.koppen`: [`Ramp::koppen`]; `climate.summer`:
///   [`Ramp::summer`]; `climate.warm-season`: [`Ramp::warm_season`];
/// - `surface.material`: [`Ramp::material`]; `surface.liquid`:
///   [`Ramp::liquid`]; `surface.vegetation`: [`Ramp::vegetation`];
///   `surface.biome`: [`Ramp::biome`] in the `biome` style;
///   `surface.snow-season`: [`Ramp::snow_season`] up to its largest value;
/// - `wind.zonal`: [`Ramp::zonal_wind`] up to its strongest wind; `wind.band`:
///   [`Ramp::true_band`], or [`Ramp::band`] in the schematic style;
/// - `storm.kind`: [`Ramp::storm`]; `surface.terrain`: [`Ramp::terrain`];
/// - `cloud.top`: [`Ramp::cloud`]; `cloud.reflectance.*`: grey from 0 to 1;
/// - another field: grey over the min and max of its finite values (0
///   to 1 when it has none); an absent field gets [`Ramp::relief`], and
///   the export refuses it.
pub fn ramp_for(world: &World, field: &FieldId, biome: BiomeStyle) -> Ramp {
    match field.0.as_str() {
        HEIGHT => {
            let sea = world.field(&FieldId(Code::of(SEA)));
            let wet =
                sea.is_some_and(|sea| (0..sea.values.len()).any(|k| sea.values.get_f32(k) == 1.0));
            return if wet { Ramp::relief() } else { Ramp::dry() };
        }
        SEA => return Ramp::sea_mask(),
        MEAN | WARMEST | COLDEST => {
            let (low, high) = [
                FieldId(Code::of(COLDEST)),
                FieldId(Code::of(WARMEST)),
                field.clone(),
            ]
            .iter()
            .filter_map(|id| world.field(id))
            .map(finite_range)
            .fold((f32::INFINITY, f32::NEG_INFINITY), |(lo, hi), (l, h)| {
                (lo.min(l), hi.max(h))
            });
            return if low > high {
                Ramp::temperature()
            } else {
                Ramp::temperature_over(low, high)
            };
        }
        SEA_ICE => return Ramp::sea_ice(),
        KOPPEN => return Ramp::koppen(),
        SUMMER => return Ramp::summer(),
        WARM_SEASON => return Ramp::warm_season(),
        MATERIAL => return Ramp::material(),
        LIQUID => return Ramp::liquid(),
        VEGETATION => return Ramp::vegetation(),
        BIOME => return Ramp::biome(biome),
        BAND => {
            return match biome {
                BiomeStyle::Realistic => Ramp::true_band(world).unwrap_or_else(Ramp::band),
                BiomeStyle::Schematic => Ramp::band(),
            };
        }
        ZONAL => {
            let (low, high) = world.field(field).map_or((-1.0, 1.0), finite_range);
            return Ramp::zonal_wind(low.abs().max(high.abs()).max(1.0));
        }
        KIND => return Ramp::storm(),
        TERRAIN => return Ramp::terrain(),
        TOP => return Ramp::cloud(),
        RED | GREEN | BLUE => return Ramp::grey(0.0, 1.0),
        SNOW_SEASON => {
            let max = world.field(field).map_or(1.0, |f| finite_range(f).1);
            return Ramp::snow_season(max);
        }
        PRECIPITATION_MEAN
        | PRECIPITATION_WETTEST
        | PRECIPITATION_DRIEST
        | PRECIPITATION_SUMMER_MEAN
        | PRECIPITATION_SUMMER_DRIEST
        | PRECIPITATION_SUMMER_WETTEST
        | PRECIPITATION_WINTER_DRIEST
        | PRECIPITATION_WINTER_WETTEST => return Ramp::precipitation(),
        _ => {}
    }
    let Some(field) = world.field(field) else {
        return Ramp::relief();
    };
    let (min, max) = finite_range(field);
    if min > max {
        return Ramp::grey(0.0, 1.0);
    }
    Ramp::grey(min, max)
}

/// A reflectance, 0 to 1, as a level of sRGB (IEC 61966-2-1).
fn srgb(reflectance: f32) -> u8 {
    let level = if reflectance <= 0.003_130_8 {
        12.92 * reflectance
    } else {
        1.055 * reflectance.powf(1.0 / 2.4) - 0.055
    };
    (level * 255.0).round().clamp(0.0, 255.0) as u8
}

/// The lowest and highest finite values of `field`; (∞, −∞) when it has
/// none.
fn finite_range(field: &world::Field) -> (f32, f32) {
    (0..field.values.len())
        .map(|k| field.values.get_f32(k))
        .filter(|v| v.is_finite())
        .fold((f32::INFINITY, f32::NEG_INFINITY), |(lo, hi), v| {
            (lo.min(v), hi.max(v))
        })
}

/// The raster as a PNG file (8-bit RGB), coloured through `ramp`.
///
/// # Panics
///
/// When the raster holds other than `width * height` values, or when its
/// size is zero or beyond what PNG can hold: neither comes out of
/// `world::project`.
pub fn encode_png(raster: &Raster, ramp: &Ramp) -> Vec<u8> {
    let data: Vec<u8> = raster.values.iter().flat_map(|&v| ramp.colour(v)).collect();
    encode_rgb(raster.width, raster.height, &data)
}

/// The red, the green and the blue `channels` of a reflectance, 0 to 1 in
/// linear sRGB, as a PNG file (8-bit RGB).
///
/// # Panics
///
/// As [`encode_png`].
pub(crate) fn encode_reflectance([red, green, blue]: &[Raster; 3]) -> Vec<u8> {
    let data: Vec<u8> = (red.values.iter().zip(&green.values).zip(&blue.values))
        .flat_map(|((&r, &g), &b)| [r, g, b].map(srgb))
        .collect();
    encode_rgb(red.width, red.height, &data)
}

/// The 8-bit RGB pixels `data` as a PNG file.
fn encode_rgb(width: u32, height: u32, data: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut encoder = png::Encoder::new(&mut out, width, height);
    encoder.set_color(png::ColorType::Rgb);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder
        .write_header()
        .expect("a header into memory cannot fail");
    writer
        .write_image_data(data)
        .expect("the raster holds width * height values");
    writer.finish().expect("a PNG into memory cannot fail");
    out
}
