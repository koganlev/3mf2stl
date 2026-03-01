// 3MF parser: extract mesh data from .3mf (ZIP + XML) files

pub mod errors;
pub mod model;
pub mod zip_reader;

use crate::geometry::Scene;
use std::path::Path;

/// Parse a .3mf file and return a Scene containing all meshes.
/// Supports the Production Extension (multi-model files) where components
/// reference objects in separate .model files via p:path attributes.
pub fn parse_3mf(path: &Path) -> Result<Scene, errors::ParseError> {
    // Step 1: Open the ZIP archive
    let mut archive = zip_reader::Archive3MF::open(path)?;

    // Step 2: Read the root model XML
    let root_xml = archive.read_root_model()?;

    // Step 3: Parse root XML, discovering any external model paths needed
    let scene = model::parse_model_xml_with_archive(&root_xml, &mut archive)?;

    Ok(scene)
}
