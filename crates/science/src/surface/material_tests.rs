//! Tests of the material names.

use super::*;

#[test]
fn materials_are_named() {
    for m in Material::ALL {
        assert!(!m.name().is_empty() && m.name().chars().all(|c| c.is_ascii_lowercase()));
    }
    assert_eq!(Material::Regolith.name(), "regolith");
}
