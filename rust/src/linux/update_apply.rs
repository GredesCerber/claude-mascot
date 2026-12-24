//! Putting a new version in place. The next step on Linux; until then nothing
//! is downloaded, see `update.rs`.
use crate::update::StagedUpdate;
use std::path::Path;

pub fn schedule(_staged: &StagedUpdate, _target: &Path, _args: &[String]) -> Result<(), String> {
    Err("This version does not update itself on Linux yet".into())
}

/// Only an installation by an MSI leaves a result behind.
pub fn last_msi_result() -> Option<serde_json::Value> {
    None
}

pub fn failed_version(_result: Option<&serde_json::Value>) -> Option<&str> {
    None
}
