# threemf2stl

A fast, cross-platform CLI tool to convert [3MF](https://3mf.io) (3D Manufacturing Format) files to STL.

3MF is the modern open standard (ISO/IEC 25422:2025) for 3D printing, used by slicers like Bambu Studio, PrusaSlicer, Cura, and others. This tool extracts triangle mesh geometry from `.3mf` archives and writes binary or ASCII STL files.

## Features

- **Fast** — written in Rust, single-binary, no runtime dependencies
- **Multi-model support** — handles the 3MF Production Extension (`p:path` component references across multiple model files)
- **Cross-platform** — macOS (ARM64/x86), Windows (x64), Linux (x64)
- **Both STL formats** — binary (default, compact) and ASCII output
- **Component transforms** — correctly applies 4×4 affine transforms from components and build items
- **Robust** — graceful error handling for corrupt/invalid files, descriptive error messages

## Installation

### Download Pre-built Binaries

Download the latest release for your platform from the [Releases](https://github.com/koganlev/3dmftostl/releases) page.

### Build from Source

Requires [Rust](https://rustup.rs/) (1.85+ / edition 2024):

```bash
git clone https://github.com/koganlev/3dmftostl.git
cd 3dmftostl
cargo build --release
```

The binary will be at `target/release/threemf2stl` (or `threemf2stl.exe` on Windows).

## Usage

```bash
# Basic conversion (outputs binary STL alongside the input file)
threemf2stl model.3mf

# Specify output path
threemf2stl model.3mf -o output.stl

# ASCII STL output
threemf2stl model.3mf -o output.stl --ascii

# Verbose mode (debug logging)
threemf2stl model.3mf -v
```

### Options

| Flag | Description |
|------|-------------|
| `-o, --output <PATH>` | Output `.stl` file path (defaults to input name with `.stl` extension) |
| `--ascii` | Write ASCII STL instead of binary |
| `-v, --verbose` | Enable verbose/debug logging |
| `-h, --help` | Show help |
| `-V, --version` | Show version |

## Supported 3MF Features

- ✅ Core mesh data (vertices + triangles)
- ✅ Multiple objects with component references
- ✅ Affine transforms on components and build items
- ✅ Production Extension — multi-model files (`p:path` attribute)
- ✅ Build items resolution
- ⬜ Materials / colors (ignored — STL has no color support)
- ⬜ Beam lattice extension
- ⬜ Slice extension

## How It Works

1. Opens the `.3mf` file (a ZIP archive following Open Packaging Conventions)
2. Finds and parses the root 3D model XML (`/3D/3dmodel.model`)
3. Loads any external model files referenced by components (Production Extension)
4. Resolves build items → recursively resolves components with accumulated transforms
5. Computes triangle normals via cross product
6. Writes all meshes as a single STL file

## License

[MIT](LICENSE)

## Contributing

Contributions are welcome! See [CONTRIBUTING.md](CONTRIBUTING.md) for guidelines.
