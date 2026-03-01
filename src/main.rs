use anyhow::{Context, Result};
use clap::Parser as ClapParser;
use log::{info, warn};

mod geometry;
mod parser;
mod writer;

/// Convert 3MF (3D Manufacturing Format) files to STL
#[derive(ClapParser, Debug)]
#[command(name = "threemf2stl", version, about)]
struct Cli {
    /// Input .3mf file path
    #[arg(value_name = "INPUT")]
    input: std::path::PathBuf,

    /// Output .stl file path (defaults to input name with .stl extension)
    #[arg(short, long, value_name = "OUTPUT")]
    output: Option<std::path::PathBuf>,

    /// Write ASCII STL instead of binary
    #[arg(long, default_value_t = false)]
    ascii: bool,

    /// Verbose output (show warnings for skipped elements)
    #[arg(short, long, default_value_t = false)]
    verbose: bool,
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    // Initialize logging
    let log_level = if cli.verbose { "debug" } else { "warn" };
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or(log_level)).init();

    info!("Opening 3MF file: {}", cli.input.display());

    // Step 1: Parse the .3mf file (ZIP + XML) into mesh data
    let scene = parser::parse_3mf(&cli.input)
        .with_context(|| format!("Failed to parse 3MF file: {}", cli.input.display()))?;

    let total_triangles: usize = scene.meshes.iter().map(|m| m.triangles.len()).sum();
    info!(
        "Parsed {} mesh(es) with {} total triangle(s)",
        scene.meshes.len(),
        total_triangles
    );

    if total_triangles == 0 {
        warn!("No triangles found in the 3MF file — output STL will be empty");
    }

    // Step 2: Determine output path
    let output_path = cli.output.unwrap_or_else(|| cli.input.with_extension("stl"));

    // Step 3: Write STL
    if cli.ascii {
        writer::write_ascii_stl(&output_path, &scene)
            .with_context(|| format!("Failed to write ASCII STL: {}", output_path.display()))?;
    } else {
        writer::write_binary_stl(&output_path, &scene)
            .with_context(|| format!("Failed to write binary STL: {}", output_path.display()))?;
    }

    println!(
        "Converted {} triangle(s) → {}",
        total_triangles,
        output_path.display()
    );

    Ok(())
}
