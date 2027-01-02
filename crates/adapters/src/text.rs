//! The English text catalogue: the words the exports show for the
//! codes of the contract.
//!
//! Only what the exports print today is here: the labels of interior
//! layers and their phases, the names of the map's biomes, and the
//! legend of the fields that hold class codes. A variant
//! added to the contract later and missing here falls back to its
//! contract code, so an export never fails on it.

use science::biome::Biome;
use science::koppen::Class;
use science::surface::Material as Ground;
use timeline::{Layer, LayerPhase, Material, MatterState, Transport};
use world::FieldId;
use world::climate;
use world::surface::{self, LIQUID, LIQUIDS, MATERIAL};

/// The English name of a named biome of the map, lowercase.
pub fn biome(biome: Biome) -> &'static str {
    match biome {
        Biome::None => "none",
        Biome::Ocean => "ocean",
        Biome::SeaIce => "sea ice",
        Biome::HydrocarbonSea => "hydrocarbon sea",
        Biome::NitrogenSea => "nitrogen sea",
        Biome::LavaSea => "lava sea",
        Biome::IceSheet => "ice sheet",
        Biome::SaltFlat => "salt flat",
        Biome::LavaFlows => "lava flows",
        Biome::RegolithPlain => "regolith plain",
        Biome::Desert => "desert",
        Biome::BareGround => "bare ground",
        Biome::TropicalRainforest => "tropical rainforest",
        Biome::Savanna => "savanna",
        Biome::Steppe => "steppe",
        Biome::MediterraneanScrub => "mediterranean scrub",
        Biome::SubtropicalForest => "subtropical forest",
        Biome::OceanicForest => "oceanic forest",
        Biome::ContinentalForest => "continental forest",
        Biome::Taiga => "taiga",
        Biome::Tundra => "tundra",
        Biome::Lake => "lake",
    }
}

/// The English name of a material, lowercase.
pub fn material(material: Material) -> &'static str {
    match material {
        Material::Iron => "iron",
        Material::Rock => "rock",
        Material::RockIce => "rock and ice",
        Material::Water => "water",
        Material::Ice => "ice",
        Material::Steam => "steam",
        Material::Envelope => "envelope",
        Material::Plasma => "plasma",
        other => other.code(),
    }
}

/// The English name of a state of matter, lowercase.
pub fn state(state: MatterState) -> &'static str {
    match state {
        MatterState::Solid => "solid",
        MatterState::Liquid => "liquid",
        MatterState::Gas => "gas",
        MatterState::Plasma => "plasma",
        MatterState::PartlyMolten => "partly molten",
        MatterState::Porous => "porous",
        other => other.code(),
    }
}

/// The English name of a star's zone by its energy transport,
/// lowercase.
pub fn transport(transport: Transport) -> &'static str {
    match transport {
        Transport::Radiative => "radiative zone",
        Transport::Convective => "convective zone",
        other => other.code(),
    }
}

/// The words a layer's phase adds to its label: the minerals of a
/// mantle ("olivine, pyroxene"), the numeral of an ice ("VII"); `None`
/// when the material and state already say it (a core's alloy, liquid
/// water).
pub fn phase(phase: LayerPhase) -> Option<&'static str> {
    match phase {
        LayerPhase::OlivinePyroxene => Some("olivine, pyroxene"),
        LayerPhase::BridgmanitePericlase => Some("bridgmanite, periclase"),
        LayerPhase::HydratedSilicate => Some("hydrated silicate"),
        LayerPhase::IceIh => Some("Ih"),
        LayerPhase::IceIii => Some("III"),
        LayerPhase::IceV => Some("V"),
        LayerPhase::IceVi => Some("VI"),
        LayerPhase::IceVii => Some("VII"),
        LayerPhase::LiquidIronAlloy | LayerPhase::SolidIronAlloy | LayerPhase::LiquidWater => None,
        other => Some(other.code()),
    }
}

/// The label of a layer, capitalised: the material with its phase when
/// the phase adds something (bare after "Ice", in parentheses after any
/// other), then the zone when the layer has a transport (a star's
/// layers, all plasma, differ only by it), else the state: "Iron,
/// liquid", "Rock (olivine, pyroxene), solid", "Ice VII, solid",
/// "Plasma, convective zone".
pub fn layer_label(layer: &Layer) -> String {
    let material = *layer.material.value();
    let mut name = self::material(material).to_owned();
    if let Some(words) = layer.phase.and_then(|p| phase(*p.value())) {
        if material == Material::Ice {
            name = format!("{name} {words}");
        } else {
            name = format!("{name} ({words})");
        }
    }
    let detail = match &layer.transport {
        Some(zone) => transport(*zone.value()),
        None => state(*layer.state.value()),
    };
    let mut chars = name.chars();
    let capital: String = chars
        .next()
        .into_iter()
        .flat_map(char::to_uppercase)
        .collect();
    format!("{capital}{}, {detail}", chars.as_str())
}

/// The legend's class names: the 30 of `climate.koppen`, the materials
/// of `surface.material`, the renewals of `surface.terrain`, the liquids
/// of `surface.liquid`, the bands of `wind.band`, the clouds of `cloud.top`, the storms of `storm.kind` and
/// the English names of the biomes of `surface.biome`, none for another
/// field.
pub fn field_labels(field: &FieldId) -> Vec<(f32, &'static str)> {
    match field.0.as_str() {
        climate::KOPPEN => Class::ALL
            .iter()
            .map(|c| (f32::from(climate::class_code(*c)), c.symbol()))
            .collect(),
        MATERIAL => std::iter::once((0.0, "water"))
            .chain(
                Ground::ALL
                    .iter()
                    .map(|m| (f32::from(surface::material_code(*m)), m.name())),
            )
            .collect(),
        world::relief::TERRAIN => world::relief::TERRAINS
            .iter()
            .map(|&r| (f32::from(world::relief::terrain_code(r)), r.code()))
            .collect(),
        LIQUID => std::iter::once((0.0, "land"))
            .chain(
                LIQUIDS
                    .iter()
                    .map(|&k| (f32::from(surface::liquid_code(k)), k.code())),
            )
            .collect(),
        surface::BIOME => surface::BIOMES
            .iter()
            .map(|&b| (f32::from(surface::biome_code(b)), biome(b)))
            .collect(),
        world::wind::BAND => vec![(0.0, "none"), (1.0, "belt"), (2.0, "zone")],
        world::cloud::TOP => vec![
            (0.0, "clear air"),
            (1.0, "methane"),
            (2.0, "ammonia"),
            (3.0, "water"),
            (4.0, "haze"),
            (5.0, "deep silicates"),
            (6.0, "silicates"),
        ],
        world::storm::KIND => vec![
            (0.0, "none"),
            (1.0, "great spot"),
            (2.0, "white oval"),
            (3.0, "large oval"),
            (4.0, "great white spot"),
            (5.0, "hexagon"),
            (6.0, "polar cyclone"),
            (7.0, "dark spot"),
        ],
        _ => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use science::giant_clouds::Cloud;
    use science::giant_winds::Band;
    use timeline::fixtures::leaf;
    use timeline::{Code, Trace};
    use world::relief::HEIGHT;
    use world::storm::StormKind;

    const MATERIALS: [Material; 8] = [
        Material::Iron,
        Material::Rock,
        Material::RockIce,
        Material::Water,
        Material::Ice,
        Material::Steam,
        Material::Envelope,
        Material::Plasma,
    ];
    const STATES: [MatterState; 6] = [
        MatterState::Solid,
        MatterState::Liquid,
        MatterState::Gas,
        MatterState::Plasma,
        MatterState::PartlyMolten,
        MatterState::Porous,
    ];

    fn layer(material: Material, state: MatterState, transport: Option<Transport>) -> Layer {
        layer_in(material, state, transport, None)
    }

    fn layer_in(
        material: Material,
        state: MatterState,
        transport: Option<Transport>,
        phase: Option<LayerPhase>,
    ) -> Layer {
        let mut trace = Trace::new();
        Layer {
            outer_radius: leaf(&mut trace, "test.radius", science::units::Metre(1.0)),
            mass: leaf(&mut trace, "test.mass", science::units::Kilogram(1.0)),
            material: leaf(&mut trace, "test.material", material),
            state: leaf(&mut trace, "test.state", state),
            transport: transport.map(|t| leaf(&mut trace, "test.transport", t)),
            phase: phase.map(|p| leaf(&mut trace, "test.phase", p)),
        }
    }

    fn label(material: Material, state: MatterState, phase: LayerPhase) -> String {
        layer_label(&layer_in(material, state, None, Some(phase)))
    }

    #[test]
    fn a_mantle_layer_names_its_minerals() {
        let rock = |phase| label(Material::Rock, MatterState::Solid, phase);
        assert_eq!(
            rock(LayerPhase::OlivinePyroxene),
            "Rock (olivine, pyroxene), solid"
        );
        assert_eq!(
            rock(LayerPhase::BridgmanitePericlase),
            "Rock (bridgmanite, periclase), solid"
        );
        assert_eq!(
            rock(LayerPhase::HydratedSilicate),
            "Rock (hydrated silicate), solid"
        );
    }

    #[test]
    fn an_ice_layer_names_its_ice() {
        for (phase, name) in [
            (LayerPhase::IceIh, "Ice Ih, solid"),
            (LayerPhase::IceIii, "Ice III, solid"),
            (LayerPhase::IceV, "Ice V, solid"),
            (LayerPhase::IceVi, "Ice VI, solid"),
            (LayerPhase::IceVii, "Ice VII, solid"),
        ] {
            assert_eq!(label(Material::Ice, MatterState::Solid, phase), name);
        }
    }

    #[test]
    fn a_phase_the_state_already_says_adds_nothing() {
        assert_eq!(
            label(
                Material::Iron,
                MatterState::Liquid,
                LayerPhase::LiquidIronAlloy
            ),
            "Iron, liquid"
        );
        assert_eq!(
            label(
                Material::Iron,
                MatterState::Solid,
                LayerPhase::SolidIronAlloy
            ),
            "Iron, solid"
        );
        assert_eq!(
            label(
                Material::Water,
                MatterState::Liquid,
                LayerPhase::LiquidWater
            ),
            "Water, liquid"
        );
    }

    #[test]
    fn every_known_code_has_an_english_label() {
        for m in MATERIALS {
            assert!(!material(m).is_empty(), "{m:?}");
        }
        for s in STATES {
            assert!(!state(s).is_empty(), "{s:?}");
        }
        for t in [Transport::Radiative, Transport::Convective] {
            assert!(!transport(t).is_empty(), "{t:?}");
        }
    }

    #[test]
    fn labels_are_words_not_codes() {
        assert_eq!(material(Material::RockIce), "rock and ice");
        assert_eq!(state(MatterState::PartlyMolten), "partly molten");
        assert_eq!(transport(Transport::Radiative), "radiative zone");
    }

    #[test]
    fn a_planet_layer_names_its_material_and_state() {
        let iron = layer(Material::Iron, MatterState::Liquid, None);
        assert_eq!(layer_label(&iron), "Iron, liquid");
    }

    #[test]
    fn a_star_layer_names_its_zone() {
        let zone = layer(
            Material::Plasma,
            MatterState::Plasma,
            Some(Transport::Convective),
        );
        assert_eq!(layer_label(&zone), "Plasma, convective zone");
    }

    #[test]
    fn the_koppen_legend_names_its_classes() {
        let koppen = field_labels(&FieldId(Code::of(climate::KOPPEN)));
        assert_eq!(koppen.len(), 30);
        let symbols: Vec<_> = Class::ALL.iter().map(|c| c.symbol()).collect();
        assert_eq!(koppen.iter().map(|l| l.1).collect::<Vec<_>>(), symbols);
        assert!(
            koppen
                .iter()
                .enumerate()
                .all(|(i, l)| l.0 == (i + 1) as f32)
        );
        assert!(field_labels(&FieldId(Code::of(HEIGHT))).is_empty());
    }

    #[test]
    fn the_material_legend_names_every_code() {
        let material = field_labels(&FieldId(Code::of(MATERIAL)));
        assert_eq!(material.len(), 7);
        assert_eq!(material[0].1, "water");
        assert!(material.iter().enumerate().all(|(i, l)| l.0 == i as f32));
        let terrain = field_labels(&FieldId(Code::of(world::relief::TERRAIN)));
        assert_eq!(terrain[4], (5.0, "ice-lid"));
        assert_eq!(terrain[7], (8.0, "tidal-episode"));
        let liquid = field_labels(&FieldId(Code::of(LIQUID)));
        assert_eq!(liquid.len(), 5);
        assert_eq!(liquid[0].1, "land");
        assert!(liquid.iter().enumerate().all(|(i, l)| l.0 == i as f32));
        let band = field_labels(&FieldId(Code::of(world::wind::BAND)));
        let code = |band| f32::from(world::wind::band_code(band));
        assert_eq!(
            band,
            [
                (code(None), "none"),
                (code(Some(Band::Belt)), "belt"),
                (code(Some(Band::Zone)), "zone"),
            ]
        );
        let clouds = field_labels(&FieldId(Code::of(world::cloud::TOP)));
        let code = |cloud| f32::from(world::cloud::cloud_code(cloud));
        assert_eq!(
            clouds,
            [
                (code(Cloud::Clear), "clear air"),
                (code(Cloud::Methane), "methane"),
                (code(Cloud::Ammonia), "ammonia"),
                (code(Cloud::Water), "water"),
                (code(Cloud::Haze), "haze"),
                (code(Cloud::DeepSilicate), "deep silicates"),
                (code(Cloud::Silicate), "silicates"),
            ]
        );
        let storms = field_labels(&FieldId(Code::of(world::storm::KIND)));
        let code = |kind| f32::from(world::storm::storm_code(kind));
        assert_eq!(
            storms,
            [
                (code(None), "none"),
                (code(Some(StormKind::GreatSpot)), "great spot"),
                (code(Some(StormKind::WhiteOval)), "white oval"),
                (code(Some(StormKind::LargeOval)), "large oval"),
                (code(Some(StormKind::GreatWhiteSpot)), "great white spot"),
                (code(Some(StormKind::Hexagon)), "hexagon"),
                (code(Some(StormKind::PolarCyclone)), "polar cyclone"),
                (code(Some(StormKind::DarkSpot)), "dark spot"),
            ]
        );
        let biome = field_labels(&FieldId(Code::of(surface::BIOME)));
        assert_eq!(biome.len(), 22);
        assert_eq!(biome[17], (17.0, "oceanic forest"));
        assert!(biome.iter().enumerate().all(|(i, l)| l.0 == i as f32));
    }
}
