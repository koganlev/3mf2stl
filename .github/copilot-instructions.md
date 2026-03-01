# Copilot Instructions for 3MF-to-STL Converter

## Project Context
This is a **Rust** CLI application that parses **.3MF (3D Manufacturing Format)** files and extracts triangle mesh geometry to **STL** format. 3MF is an open standard (ISO/IEC 25422:2025) for 3D printing by the 3MF Consortium. Website: https://3mf.io

## Key Technical Details

### 3MF File Format
- **Container**: ZIP archive following Open Packaging Conventions (OPC)
- **Content**: XML files inside the ZIP; primary model at `/3D/3dmodel.model`
- **XML namespace**: `http://schemas.microsoft.com/3dmanufacturing/core/2015/02`
- **Spec source**: https://github.com/3MFConsortium/spec_core
- **Reference lib**: https://github.com/3MFConsortium/lib3mf (C++)

### Mesh Data Structure in 3MF
The geometry lives in `<object>` → `<mesh>`:
```xml
<object id="1" type="model" name="MyPart">
  <mesh>
    <vertices>
      <vertex x="0" y="0" z="0"/>
      <vertex x="10" y="0" z="0"/>
      <vertex x="0" y="10" z="0"/>
      <vertex x="0" y="0" z="10"/>
    </vertices>
    <triangles>
      <triangle v1="0" v2="1" v3="2"/>
      <triangle v1="0" v2="3" v3="1"/>
      ...
    </triangles>
  </mesh>
</object>
```

- **Vertices**: `<vertex x y z/>` — 3D points, arbitrary decimal precision
- **Triangles**: `<triangle v1 v2 v3/>` — zero-based vertex indices
- **Winding**: counter-clockwise = outward-facing normals
- **Components**: objects can reference other objects via `<component objectid="N" transform="..."/>` with optional 4×4 affine transform
- **Build items**: `<build><item objectid="N" transform="..."/>` — the actual objects to manufacture
- **Transforms**: 12-value row-major string `"m00 m01 m02 m10 m11 m12 m20 m21 m22 m30 m31 m32"` (last column always 0,0,0,1)

### STL Output
- **Binary STL**: little-endian, 80-byte header + u32 triangle count + 50 bytes per triangle
- **ASCII STL**: `solid`/`endsolid` wrapper, `facet normal`/`outer loop`/`vertex` keywords
- **Normal vectors**: compute from cross product of triangle edges: `normalize(cross(v1-v0, v2-v0))`

## Architecture

### Module Organization
```
src/
  main.rs              — CLI (clap), orchestration
  parser/
    mod.rs             — parse_3mf() entry point
    errors.rs          — ParseError enum (thiserror)
    zip_reader.rs      — Open ZIP, find /3D/*.model XML
    model.rs           — Parse XML: objects, vertices, triangles, components, build items
  geometry/
    mod.rs             — Module root, re-exports
    types.rs           — Point3D, Vector3D, Triangle, Mesh, Scene
    transform.rs       — Matrix4x4, 3MF transform parsing + application
    normals.rs         — Normal computation from vertices
  writer/
    mod.rs             — Writer module root
    binary_stl.rs      — Binary STL writer (little-endian)
    ascii_stl.rs       — ASCII STL writer
```

### Data Flow
1. `zip_reader` opens the .3mf ZIP, finds and returns the model XML string
2. `model` parses XML into intermediate `Object3MF` structs (vertices + triangle indices + component refs)
3. `model` resolves build items → recursively resolves components with accumulated transforms
4. Each resolved object becomes a `Mesh` (Vec<Triangle> with computed normals)
5. `writer` outputs all meshes as a single STL file

### Coding Patterns
- Use `zip` crate for ZIP handling, `quick-xml` for streaming XML parsing
- Return `Result<T, Error>` everywhere — never panic on bad input
- Use `thiserror` for library errors, `anyhow` in main for context
- Unknown XML elements/attributes: skip silently (or log with --verbose)
- Component cycles: detect via depth limit (max 100)
- Missing vertices: return descriptive error with index info
- Empty meshes: warn but produce valid empty STL

### Error Handling Strategy
- Invalid/corrupt ZIP or XML: descriptive error
- No model found in archive: `ParseError::NoModelFound`
- Invalid vertex/triangle indices: error with details
- Unknown object types, extensions: skip gracefully
- Empty geometry: warn but output valid empty STL

### Testing Patterns
- Unit tests in each module (`#[cfg(test)]`)
- Integration tests with real .3mf files from `test_files/`
- Test files from: 3MF Consortium test suites, slicer exports, online repositories
- Property tests for geometry math (normals, transforms)

## Dependencies (Rust)
- `zip` — ZIP archive reading
- `quick-xml` — Streaming XML parser
- `clap` — CLI argument parsing (derive)
- `thiserror` — Error derive macros
- `anyhow` — Error context in main
- `log` + `env_logger` — Logging

## Cross-Platform Notes
- Primary development on macOS (ARM64)
- Windows builds via `cargo build --target x86_64-pc-windows-gnu` (requires `mingw-w64`)
- Or use `cross` tool / GitHub Actions for CI cross-compilation
- Release binaries: use `cargo build --release` (LTO + strip enabled in Cargo.toml)

## Development Phases
1. **Phase 1** ✓ — Project scaffold, ZIP extraction, XML parsing, basic mesh output
2. **Phase 2** — Handle components with transforms, multiple build items
3. **Phase 3** — CLI polish, verbose logging, error messages
4. **Phase 4** — Cross-platform builds (macOS + Windows), CI
5. **Phase 5** — Test with real-world .3mf files, edge cases
6. **Phase 6** — Extensions support (materials info, multi-model)

## Reference Materials
- 3MF Core Spec: https://github.com/3MFConsortium/spec_core/blob/master/3MF%20Core%20Specification.md
- 3MF Test Suites: https://github.com/3MFConsortium/test_suites
- lib3mf (reference C++): https://github.com/3MFConsortium/lib3mf
- 3MF Consortium: https://3mf.io/specification/
