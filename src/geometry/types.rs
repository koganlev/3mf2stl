/// A point in 3D space
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point3D {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

/// A direction vector in 3D space
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vector3D {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

/// A single triangle with three vertices and an optional normal
#[derive(Debug, Clone, Copy)]
pub struct Triangle {
    pub v0: Point3D,
    pub v1: Point3D,
    pub v2: Point3D,
    pub normal: Vector3D,
}

/// A triangle mesh extracted from a single 3MF object
#[derive(Debug, Clone)]
pub struct Mesh {
    pub name: Option<String>,
    pub triangles: Vec<Triangle>,
}

/// The complete parsed scene — all meshes ready for STL output
#[derive(Debug, Clone)]
pub struct Scene {
    pub meshes: Vec<Mesh>,
}
