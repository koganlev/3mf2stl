use super::types::Point3D;

/// A 4x4 row-major affine transform matrix.
/// 3MF specifies 12 values (the last column is always [0, 0, 0, 1]).
/// Storage: m[row][col]
#[derive(Debug, Clone, Copy)]
pub struct Matrix4x4 {
    pub m: [[f64; 4]; 4],
}

impl Matrix4x4 {
    /// Identity matrix
    pub fn identity() -> Self {
        Self {
            m: [
                [1.0, 0.0, 0.0, 0.0],
                [0.0, 1.0, 0.0, 0.0],
                [0.0, 0.0, 1.0, 0.0],
                [0.0, 0.0, 0.0, 1.0],
            ],
        }
    }

    /// Parse from the 3MF 12-value string: "m00 m01 m02 m10 m11 m12 m20 m21 m22 m30 m31 m32"
    pub fn from_3mf_string(s: &str) -> Result<Self, String> {
        let vals: Vec<f64> = s
            .split_whitespace()
            .map(|v| v.parse::<f64>().map_err(|e| format!("Invalid matrix value '{}': {}", v, e)))
            .collect::<Result<Vec<_>, _>>()?;

        if vals.len() != 12 {
            return Err(format!("Expected 12 matrix values, got {}", vals.len()));
        }

        Ok(Self {
            m: [
                [vals[0], vals[1], vals[2], 0.0],
                [vals[3], vals[4], vals[5], 0.0],
                [vals[6], vals[7], vals[8], 0.0],
                [vals[9], vals[10], vals[11], 1.0],
            ],
        })
    }

    /// Apply this transform to a 3D point
    pub fn transform_point(&self, p: &Point3D) -> Point3D {
        let x = p.x as f64;
        let y = p.y as f64;
        let z = p.z as f64;

        Point3D {
            x: (self.m[0][0] * x + self.m[1][0] * y + self.m[2][0] * z + self.m[3][0]) as f32,
            y: (self.m[0][1] * x + self.m[1][1] * y + self.m[2][1] * z + self.m[3][1]) as f32,
            z: (self.m[0][2] * x + self.m[1][2] * y + self.m[2][2] * z + self.m[3][2]) as f32,
        }
    }

    /// Multiply two matrices: self * other
    pub fn multiply(&self, other: &Matrix4x4) -> Matrix4x4 {
        let mut result = [[0.0f64; 4]; 4];
        for i in 0..4 {
            for j in 0..4 {
                for k in 0..4 {
                    result[i][j] += self.m[i][k] * other.m[k][j];
                }
            }
        }
        Matrix4x4 { m: result }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_identity_transform() {
        let m = Matrix4x4::identity();
        let p = Point3D { x: 1.0, y: 2.0, z: 3.0 };
        let r = m.transform_point(&p);
        assert!((r.x - 1.0).abs() < 1e-6);
        assert!((r.y - 2.0).abs() < 1e-6);
        assert!((r.z - 3.0).abs() < 1e-6);
    }

    #[test]
    fn test_parse_3mf_matrix() {
        let m = Matrix4x4::from_3mf_string("1 0 0 0 1 0 0 0 1 10 20 30").unwrap();
        let p = Point3D { x: 0.0, y: 0.0, z: 0.0 };
        let r = m.transform_point(&p);
        assert!((r.x - 10.0).abs() < 1e-4);
        assert!((r.y - 20.0).abs() < 1e-4);
        assert!((r.z - 30.0).abs() < 1e-4);
    }
}
