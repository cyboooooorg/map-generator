//! The English text catalogue: the words the exports show for the
//! codes of the contract.
//!
//! Only what the exports print today is here: the labels of interior
//! layers. A variant added to the contract later and missing here
//! falls back to its contract code, so an export never fails on it.

use timeline::{Layer, Material, MatterState, Transport};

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

/// The label of a layer, capitalised: the material, then the zone
/// when the layer has a transport (a star's layers, all plasma, differ
/// only by it), else the state: "Iron, liquid", "Plasma, convective
/// zone".
pub fn layer_label(layer: &Layer) -> String {
    let name = material(*layer.material.value());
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

#[cfg(test)]
mod tests {
    use super::*;
    use timeline::Trace;
    use timeline::fixtures::leaf;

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
        let mut trace = Trace::new();
        Layer {
            outer_radius: leaf(&mut trace, "test.radius", science::units::Metre(1.0)),
            mass: leaf(&mut trace, "test.mass", science::units::Kilogram(1.0)),
            material: leaf(&mut trace, "test.material", material),
            state: leaf(&mut trace, "test.state", state),
            transport: transport.map(|t| leaf(&mut trace, "test.transport", t)),
            phase: None,
        }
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
}
