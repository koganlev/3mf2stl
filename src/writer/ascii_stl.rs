use crate::geometry::Scene;
use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::Path;

/// Write an ASCII STL file.
pub fn write(path: &Path, scene: &Scene) -> anyhow::Result<()> {
    let file = File::create(path)?;
    let mut w = BufWriter::new(file);

    writeln!(w, "solid threemf2stl")?;

    for mesh in &scene.meshes {
        for tri in &mesh.triangles {
            writeln!(
                w,
                "  facet normal {} {} {}",
                tri.normal.x, tri.normal.y, tri.normal.z
            )?;
            writeln!(w, "    outer loop")?;
            writeln!(w, "      vertex {} {} {}", tri.v0.x, tri.v0.y, tri.v0.z)?;
            writeln!(w, "      vertex {} {} {}", tri.v1.x, tri.v1.y, tri.v1.z)?;
            writeln!(w, "      vertex {} {} {}", tri.v2.x, tri.v2.y, tri.v2.z)?;
            writeln!(w, "    endloop")?;
            writeln!(w, "  endfacet")?;
        }
    }

    writeln!(w, "endsolid threemf2stl")?;
    w.flush()?;
    Ok(())
}
