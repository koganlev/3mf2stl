// STL writers: binary and ASCII

pub mod ascii_stl;
pub mod binary_stl;

use crate::geometry::Scene;
use std::path::Path;

pub fn write_binary_stl(path: &Path, scene: &Scene) -> anyhow::Result<()> {
    binary_stl::write(path, scene)
}

pub fn write_ascii_stl(path: &Path, scene: &Scene) -> anyhow::Result<()> {
    ascii_stl::write(path, scene)
}
