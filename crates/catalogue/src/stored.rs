//! A system as stored: its inputs, the only truth.

use serde::{Deserialize, Serialize};
use system::{INPUTS_SCHEMA, Inputs};
use timeline::EngineVersion;

use crate::{CatalogueError, SystemId, SystemRepository};

/// The stored record of a system.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct StoredSystem {
    pub id: SystemId,
    pub inputs: Inputs,
    /// The engine version that first generated it. Read by nothing yet:
    /// kept as a trace for a future migration notice (#1192).
    pub engine: EngineVersion,
}

impl StoredSystem {
    /// A new system for `inputs`: its id is assigned here, once.
    pub fn new(inputs: Inputs, engine: EngineVersion) -> StoredSystem {
        StoredSystem {
            id: SystemId::of(&inputs),
            inputs,
            engine,
        }
    }

    /// Refuses inputs whose schema this build does not read.
    pub fn check_schema(&self) -> Result<(), CatalogueError> {
        if self.inputs.schema == INPUTS_SCHEMA {
            Ok(())
        } else {
            Err(CatalogueError::UnknownSchema {
                found: self.inputs.schema,
                expected: INPUTS_SCHEMA,
            })
        }
    }
}

/// The id of `inputs` and whether `repo` already stores them: the stored
/// system's id when it holds them, else the id a new system gets
/// ([`SystemId::of`]). Equal inputs are one system, so a rerun finds its
/// caches.
///
/// shortcut: a migrated system keeps its old id while its migrated inputs
/// hash to another, so a rerun after an `Inputs` migration makes a second
/// system; add an inputs-to-id index with the first migration (#941).
///
/// # Errors
///
/// `CatalogueError::IdTaken` when that id holds other inputs, or the
/// repository's error.
pub fn resolve<R>(repo: &R, inputs: &Inputs) -> Result<(SystemId, bool), R::Error>
where
    R: SystemRepository,
    R::Error: From<CatalogueError>,
{
    let id = SystemId::of(inputs);
    match repo.get(id)? {
        Some(stored) if stored.inputs != *inputs => Err(CatalogueError::IdTaken { id }.into()),
        found => Ok((id, found.is_some())),
    }
}
