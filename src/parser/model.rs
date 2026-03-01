use super::errors::ParseError;
use super::zip_reader::Archive3MF;
use crate::geometry::normals::triangle_with_normal;
use crate::geometry::transform::Matrix4x4;
use crate::geometry::types::{Mesh, Point3D, Scene};
use log::{debug, info, warn};
use quick_xml::events::Event;
use quick_xml::Reader;
use std::collections::{HashMap, HashSet};

/// An intermediate object parsed from XML before component resolution
#[derive(Debug, Clone)]
struct Object3MF {
    id: u32,
    name: Option<String>,
    /// If this object has a mesh directly
    vertices: Vec<Point3D>,
    triangle_indices: Vec<[u32; 3]>,
    /// If this object is composed of components
    components: Vec<ComponentRef>,
}

#[derive(Debug, Clone)]
struct ComponentRef {
    object_id: u32,
    transform: Option<Matrix4x4>,
    /// Production Extension: path to external model file (p:path attribute)
    path: Option<String>,
}

#[derive(Debug, Clone)]
struct BuildItem {
    object_id: u32,
    transform: Option<Matrix4x4>,
}

/// Objects keyed by (model_path, object_id) to handle multi-model files.
/// Root model uses "" as its path key.
type ObjectMap = HashMap<String, HashMap<u32, Object3MF>>;

/// Parse the root model XML and resolve external model references from the archive.
pub fn parse_model_xml_with_archive(
    root_xml: &str,
    archive: &mut Archive3MF,
) -> Result<Scene, ParseError> {
    let root_path = String::new(); // "" = root model

    let mut all_objects: ObjectMap = HashMap::new();
    let mut loaded_paths: HashSet<String> = HashSet::new();

    // Parse root model
    let (objects, build_items, external_paths) = parse_single_model_xml(root_xml)?;
    all_objects.insert(root_path.clone(), objects);
    loaded_paths.insert(root_path.clone());

    // Load any external model files referenced by components (BFS)
    let mut paths_to_load: Vec<String> = external_paths;
    while let Some(ext_path) = paths_to_load.pop() {
        if loaded_paths.contains(&ext_path) {
            continue;
        }
        info!("Loading external model: {}", ext_path);
        match archive.read_model_by_path(&ext_path) {
            Ok(xml) => {
                let (objects, _items, more_paths) = parse_single_model_xml(&xml)?;
                all_objects.insert(ext_path.clone(), objects);
                loaded_paths.insert(ext_path);
                // Queue any further external references
                for p in more_paths {
                    if !loaded_paths.contains(&p) {
                        paths_to_load.push(p);
                    }
                }
            }
            Err(e) => {
                warn!("Failed to load external model '{}': {}", ext_path, e);
            }
        }
    }

    // Resolve build items into final meshes
    let mut meshes = Vec::new();

    for item in &build_items {
        let transform = item.transform.unwrap_or_else(Matrix4x4::identity);
        resolve_object(
            item.object_id,
            "",  // root model path
            &transform,
            &all_objects,
            &mut meshes,
            0,
        )?;
    }

    // If no build items, try to export all objects with meshes from all models
    if build_items.is_empty() {
        warn!("No <build> items found; exporting all objects with mesh data");
        for (_path, objects) in &all_objects {
            for obj in objects.values() {
                if !obj.triangle_indices.is_empty() {
                    let mesh = build_mesh(obj, &Matrix4x4::identity())?;
                    meshes.push(mesh);
                }
            }
        }
    }

    Ok(Scene { meshes })
}

/// Parse a single model XML file. Returns:
/// - HashMap of objects in this file
/// - Build items (only meaningful for root model)
/// - List of external model paths referenced by components
fn parse_single_model_xml(
    xml: &str,
) -> Result<(HashMap<u32, Object3MF>, Vec<BuildItem>, Vec<String>), ParseError> {
    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(true);

    let mut objects: HashMap<u32, Object3MF> = HashMap::new();
    let mut build_items: Vec<BuildItem> = Vec::new();
    let mut external_paths: Vec<String> = Vec::new();

    // Current parsing state
    let mut current_object: Option<Object3MF> = None;
    let mut in_vertices = false;
    let mut in_triangles = false;
    let mut in_build = false;

    let mut buf = Vec::new();

    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(ref e) | Event::Empty(ref e)) => {
                let local_name = e.local_name();
                let name = std::str::from_utf8(local_name.as_ref()).unwrap_or("");
                match name {
                    "object" => {
                        let id = get_attr_u32(e, "id")?;
                        let obj_name = get_attr_str(e, "name").ok();
                        current_object = Some(Object3MF {
                            id,
                            name: obj_name,
                            vertices: Vec::new(),
                            triangle_indices: Vec::new(),
                            components: Vec::new(),
                        });
                    }
                    "vertices" => {
                        in_vertices = true;
                    }
                    "triangles" => {
                        in_triangles = true;
                    }
                    "vertex" if in_vertices => {
                        if let Some(ref mut obj) = current_object {
                            let x = get_attr_f32(e, "x")?;
                            let y = get_attr_f32(e, "y")?;
                            let z = get_attr_f32(e, "z")?;
                            obj.vertices.push(Point3D { x, y, z });
                        }
                    }
                    "triangle" if in_triangles => {
                        if let Some(ref mut obj) = current_object {
                            let v1 = get_attr_u32(e, "v1")?;
                            let v2 = get_attr_u32(e, "v2")?;
                            let v3 = get_attr_u32(e, "v3")?;
                            obj.triangle_indices.push([v1, v2, v3]);
                        }
                    }
                    "component" => {
                        if let Some(ref mut obj) = current_object {
                            let object_id = get_attr_u32(e, "objectid")?;
                            let transform = get_attr_str(e, "transform")
                                .ok()
                                .map(|s| Matrix4x4::from_3mf_string(&s))
                                .transpose()
                                .map_err(ParseError::InvalidTransform)?;

                            // Production Extension: check for p:path attribute
                            let path = get_attr_any_ns(e, "path");
                            if let Some(ref p) = path {
                                external_paths.push(p.clone());
                            }

                            obj.components.push(ComponentRef {
                                object_id,
                                transform,
                                path,
                            });
                        }
                    }
                    "build" => {
                        in_build = true;
                    }
                    "item" if in_build => {
                        let object_id = get_attr_u32(e, "objectid")?;
                        let transform = get_attr_str(e, "transform")
                            .ok()
                            .map(|s| Matrix4x4::from_3mf_string(&s))
                            .transpose()
                            .map_err(ParseError::InvalidTransform)?;
                        build_items.push(BuildItem {
                            object_id,
                            transform,
                        });
                    }
                    _ => {
                        // Skip unknown elements
                        debug!("Skipping element: <{}>", name);
                    }
                }
            }
            Ok(Event::End(ref e)) => {
                let local_name = e.local_name();
                let name = std::str::from_utf8(local_name.as_ref()).unwrap_or("");
                match name {
                    "object" => {
                        if let Some(obj) = current_object.take() {
                            objects.insert(obj.id, obj);
                        }
                    }
                    "vertices" => in_vertices = false,
                    "triangles" => in_triangles = false,
                    "build" => in_build = false,
                    _ => {}
                }
            }
            Ok(Event::Eof) => break,
            Err(e) => return Err(ParseError::Xml(e)),
            _ => {} // Skip comments, text, etc.
        }
        buf.clear();
    }

    Ok((objects, build_items, external_paths))
}

/// Recursively resolve an object (which may be composed of components) into meshes.
/// `model_path` identifies which model file the object lives in ("" = root).
fn resolve_object(
    object_id: u32,
    model_path: &str,
    parent_transform: &Matrix4x4,
    all_objects: &ObjectMap,
    meshes: &mut Vec<Mesh>,
    depth: usize,
) -> Result<(), ParseError> {
    if depth > 100 {
        return Err(ParseError::InvalidMesh(
            "Component reference depth exceeds 100 — possible cycle".into(),
        ));
    }

    let objects = all_objects
        .get(model_path)
        .ok_or_else(|| ParseError::InvalidMesh(format!("Model '{}' not loaded", model_path)))?;

    let obj = objects
        .get(&object_id)
        .ok_or_else(|| {
            ParseError::InvalidMesh(format!(
                "Object id={} not found in model '{}'",
                object_id,
                if model_path.is_empty() { "<root>" } else { model_path }
            ))
        })?;

    // If this object has direct mesh data, emit it
    if !obj.triangle_indices.is_empty() {
        let mesh = build_mesh(obj, parent_transform)?;
        meshes.push(mesh);
    }

    // Recurse into components
    for comp in &obj.components {
        let comp_transform = comp.transform.unwrap_or_else(Matrix4x4::identity);
        let combined = parent_transform.multiply(&comp_transform);

        // Determine which model file contains the referenced object
        let target_path = comp.path.as_deref().unwrap_or(model_path);

        resolve_object(comp.object_id, target_path, &combined, all_objects, meshes, depth + 1)?;
    }

    Ok(())
}

/// Convert an Object3MF's raw vertices + indices into a Mesh with computed normals.
fn build_mesh(obj: &Object3MF, transform: &Matrix4x4) -> Result<Mesh, ParseError> {
    let mut triangles = Vec::with_capacity(obj.triangle_indices.len());

    for indices in &obj.triangle_indices {
        let [i0, i1, i2] = *indices;
        let v0 = obj.vertices.get(i0 as usize).ok_or_else(|| {
            ParseError::InvalidMesh(format!("Vertex index {} out of range", i0))
        })?;
        let v1 = obj.vertices.get(i1 as usize).ok_or_else(|| {
            ParseError::InvalidMesh(format!("Vertex index {} out of range", i1))
        })?;
        let v2 = obj.vertices.get(i2 as usize).ok_or_else(|| {
            ParseError::InvalidMesh(format!("Vertex index {} out of range", i2))
        })?;

        // Apply transform to each vertex
        let tv0 = transform.transform_point(v0);
        let tv1 = transform.transform_point(v1);
        let tv2 = transform.transform_point(v2);

        triangles.push(triangle_with_normal(tv0, tv1, tv2));
    }

    Ok(Mesh {
        name: obj.name.clone(),
        triangles,
    })
}

// --- Attribute helpers ---

fn get_attr_str(e: &quick_xml::events::BytesStart, name: &str) -> Result<String, ParseError> {
    for attr in e.attributes().flatten() {
        if attr.key.as_ref() == name.as_bytes() {
            return String::from_utf8(attr.value.to_vec())
                .map_err(|_| ParseError::InvalidAttribute(name.to_string(), "invalid UTF-8".into()));
        }
    }
    Err(ParseError::MissingAttribute(
        name.to_string(),
        String::from_utf8_lossy(e.name().as_ref()).to_string(),
    ))
}

fn get_attr_u32(e: &quick_xml::events::BytesStart, name: &str) -> Result<u32, ParseError> {
    let s = get_attr_str(e, name)?;
    s.parse::<u32>().map_err(|err| {
        ParseError::InvalidAttribute(name.to_string(), format!("'{}': {}", s, err))
    })
}

fn get_attr_f32(e: &quick_xml::events::BytesStart, name: &str) -> Result<f32, ParseError> {
    let s = get_attr_str(e, name)?;
    s.parse::<f32>().map_err(|err| {
        ParseError::InvalidAttribute(name.to_string(), format!("'{}': {}", s, err))
    })
}

/// Get an attribute value by local name, ignoring any namespace prefix.
/// For example, `get_attr_any_ns(e, "path")` matches both `path="..."` and `p:path="..."`.
fn get_attr_any_ns(e: &quick_xml::events::BytesStart, local_name: &str) -> Option<String> {
    let target = local_name.as_bytes();
    for attr in e.attributes().flatten() {
        let key = attr.key.as_ref();
        // Check exact match (no prefix) or match after ':'
        let matches = if key == target {
            true
        } else if let Some(pos) = key.iter().position(|&b| b == b':') {
            &key[pos + 1..] == target
        } else {
            false
        };
        if matches {
            return String::from_utf8(attr.value.to_vec()).ok();
        }
    }
    None
}
