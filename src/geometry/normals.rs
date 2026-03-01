use super::types::{Point3D, Triangle, Vector3D};

/// Compute the face normal of a triangle via cross product of edges.
/// Returns a unit (normalized) vector, or a zero vector for degenerate triangles.
pub fn compute_normal(v0: &Point3D, v1: &Point3D, v2: &Point3D) -> Vector3D {
    let edge1 = Vector3D {
        x: v1.x - v0.x,
        y: v1.y - v0.y,
        z: v1.z - v0.z,
    };
    let edge2 = Vector3D {
        x: v2.x - v0.x,
        y: v2.y - v0.y,
        z: v2.z - v0.z,
    };

    let cross = Vector3D {
        x: edge1.y * edge2.z - edge1.z * edge2.y,
        y: edge1.z * edge2.x - edge1.x * edge2.z,
        z: edge1.x * edge2.y - edge1.y * edge2.x,
    };

    let len = (cross.x * cross.x + cross.y * cross.y + cross.z * cross.z).sqrt();
    if len < 1e-12 {
        // Degenerate triangle
        Vector3D {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        }
    } else {
        Vector3D {
            x: cross.x / len,
            y: cross.y / len,
            z: cross.z / len,
        }
    }
}

/// Compute and assign the normal for a triangle from its vertices.
pub fn triangle_with_normal(v0: Point3D, v1: Point3D, v2: Point3D) -> Triangle {
    let normal = compute_normal(&v0, &v1, &v2);
    Triangle {
        v0,
        v1,
        v2,
        normal,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_unit_normal_z() {
        let v0 = Point3D { x: 0.0, y: 0.0, z: 0.0 };
        let v1 = Point3D { x: 1.0, y: 0.0, z: 0.0 };
        let v2 = Point3D { x: 0.0, y: 1.0, z: 0.0 };
        let n = compute_normal(&v0, &v1, &v2);
        assert!((n.x).abs() < 1e-6);
        assert!((n.y).abs() < 1e-6);
        assert!((n.z - 1.0).abs() < 1e-6);
    }

    #[test]
    fn test_degenerate_triangle() {
        let v = Point3D { x: 1.0, y: 2.0, z: 3.0 };
        let n = compute_normal(&v, &v, &v);
        assert!((n.x).abs() < 1e-6);
        assert!((n.y).abs() < 1e-6);
        assert!((n.z).abs() < 1e-6);
    }
}
