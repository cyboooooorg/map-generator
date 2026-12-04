//! The identity of a stored system: assigned once, then stored with it.

use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Deserializer, Serialize, Serializer};
use system::Inputs;
use timeline::fnv1a64;

/// What the catalogue refuses.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CatalogueError {
    /// The stored inputs have a schema this build does not read.
    UnknownSchema { found: u32, expected: u32 },
    /// Text that is not a system id.
    BadId(String),
    /// New inputs whose id is already held by a stored system with other
    /// inputs (a hash collision, or a system migrated under that id).
    IdTaken { id: SystemId },
}

impl fmt::Display for CatalogueError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CatalogueError::UnknownSchema { found, expected } => {
                write!(
                    f,
                    "catalogue.unknown-schema: found={found}, expected={expected}"
                )
            }
            CatalogueError::BadId(text) => write!(f, "catalogue.bad-id: text={text:?}"),
            CatalogueError::IdTaken { id } => write!(f, "catalogue.id-taken: id={id}"),
        }
    }
}

impl std::error::Error for CatalogueError {}

/// The id of a system, assigned when it is created and stored with it: it
/// is never recomputed, so a change of the [`Inputs`] schema leaves stored
/// systems where they are. The text form is 16 lowercase hex digits.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SystemId(u64);

impl SystemId {
    /// The id a new system with `inputs` gets: FNV-1a 64 of their JSON.
    /// Use [`crate::resolve`] to find the id of inputs already stored.
    pub fn of(inputs: &Inputs) -> SystemId {
        // Inputs are plain data: serialising them cannot fail.
        let json = serde_json::to_string(inputs).expect("inputs serialise to JSON");
        SystemId(fnv1a64(json.as_bytes()))
    }
}

impl fmt::Display for SystemId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:016x}", self.0)
    }
}

impl FromStr for SystemId {
    type Err = CatalogueError;

    fn from_str(text: &str) -> Result<SystemId, CatalogueError> {
        let valid = text.len() == 16
            && text
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b));
        if !valid {
            return Err(CatalogueError::BadId(text.to_string()));
        }
        u64::from_str_radix(text, 16)
            .map(SystemId)
            .map_err(|_| CatalogueError::BadId(text.to_string()))
    }
}

impl Serialize for SystemId {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

impl<'de> Deserialize<'de> for SystemId {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<SystemId, D::Error> {
        let text = String::deserialize(deserializer)?;
        text.parse().map_err(serde::de::Error::custom)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use science::assert_error_codes;

    #[test]
    fn every_variant_displays_its_code() {
        assert_error_codes!(CatalogueError {
            CatalogueError::UnknownSchema { .. }
                => CatalogueError::UnknownSchema { found: 4, expected: 3 }
                => "catalogue.unknown-schema: found=4, expected=3",
            CatalogueError::BadId(_)
                => CatalogueError::BadId("xyz".into())
                => r#"catalogue.bad-id: text="xyz""#,
            CatalogueError::IdTaken { .. }
                => CatalogueError::IdTaken { id: SystemId(0xab) }
                => "catalogue.id-taken: id=00000000000000ab",
        });
    }
}
