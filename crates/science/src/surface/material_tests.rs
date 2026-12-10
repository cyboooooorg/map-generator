//! Tests of the material codes.

use super::*;

#[test]
fn material_codes_are_distinct_and_named() {
    for (i, m) in Material::ALL.iter().enumerate() {
        assert_eq!(usize::from(m.code()), i + 1);
        assert_ne!(m.code(), 0, "0 is the sea's code");
        assert!(!m.name().is_empty() && m.name().chars().all(|c| c.is_ascii_lowercase()));
    }
    assert_eq!(Material::Regolith.name(), "regolith");
}
