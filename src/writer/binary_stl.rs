use crate::geometry::Scene;
use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::Path;

/// Write a binary STL file.
/// Format: 80-byte header + u32 triangle count + 50 bytes per triangle (little-endian).
pub fn write(path: &Path, scene: &Scene) -> anyhow::Result<()> {
    let file = File::create(path)?;
    let mut w = BufWriter::new(file);

    // 80-byte header
    let header = format!(
        "Binary STL from threemf2stl — {} meshes",
        scene.meshes.len()
    );
    let mut header_bytes = [0u8; 80];
    let src = header.as_bytes();
    let len = src.len().min(80);
    header_bytes[..len].copy_from_slice(&src[..len]);
    w.write_all(&header_bytes)?;

    // Total triangle count across all meshes
    let total: u32 = scene
        .meshes
        .iter()
        .map(|m| m.triangles.len() as u32)
        .sum();
    w.write_all(&total.to_le_bytes())?;

    // Write each triangle: normal (3×f32) + v0,v1,v2 (9×f32) + attribute (u16) = 50 bytes
    for mesh in &scene.meshes {
        for tri in &mesh.triangles {
            // Normal
            w.write_all(&tri.normal.x.to_le_bytes())?;
            w.write_all(&tri.normal.y.to_le_bytes())?;
            w.write_all(&tri.normal.z.to_le_bytes())?;
            // Vertex 0
            w.write_all(&tri.v0.x.to_le_bytes())?;
            w.write_all(&tri.v0.y.to_le_bytes())?;
            w.write_all(&tri.v0.z.to_le_bytes())?;
            // Vertex 1
            w.write_all(&tri.v1.x.to_le_bytes())?;
            w.write_all(&tri.v1.y.to_le_bytes())?;
            w.write_all(&tri.v1.z.to_le_bytes())?;
            // Vertex 2
            w.write_all(&tri.v2.x.to_le_bytes())?;
            w.write_all(&tri.v2.y.to_le_bytes())?;
            w.write_all(&tri.v2.z.to_le_bytes())?;
            // Attribute byte count (unused)
            w.write_all(&0u16.to_le_bytes())?;
        }
    }

    w.flush()?;
    Ok(())
}
