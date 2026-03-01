use super::errors::ParseError;
use std::fs::File;
use std::io::Read;
use std::path::Path;

/// Known paths where the 3D model XML may live inside the .3mf ZIP
const MODEL_PATHS: &[&str] = &[
    "3D/3dmodel.model",
    "3D/3DModel.model",
    "3d/3dmodel.model",
];

/// A wrapper around a ZipArchive that can read model files by path.
pub struct Archive3MF {
    archive: zip::ZipArchive<File>,
}

impl Archive3MF {
    /// Open a .3mf file (ZIP archive).
    pub fn open(path: &Path) -> Result<Self, ParseError> {
        let file = File::open(path)?;
        let archive = zip::ZipArchive::new(file)?;
        Ok(Self { archive })
    }

    /// Read the root 3D model XML.
    pub fn read_root_model(&mut self) -> Result<String, ParseError> {
        // Try well-known paths first
        for &model_path in MODEL_PATHS {
            if let Ok(mut entry) = self.archive.by_name(model_path) {
                let mut xml = String::new();
                entry.read_to_string(&mut xml)?;
                return Ok(xml);
            }
        }

        // Fall back: search for any .model file inside a 3D/ directory (not in subdirs)
        for i in 0..self.archive.len() {
            let name = self.archive.by_index(i)?.name().to_string();
            let lower = name.to_lowercase();
            if lower.starts_with("3d/") && lower.ends_with(".model") && lower.matches('/').count() == 1 {
                let mut entry = self.archive.by_name(&name)?;
                let mut xml = String::new();
                entry.read_to_string(&mut xml)?;
                return Ok(xml);
            }
        }

        Err(ParseError::NoModelFound)
    }

    /// Read a sub-model XML by its path within the archive (e.g. "/3D/Objects/Foo.model").
    /// 3MF paths may have a leading "/" which we strip for ZIP lookup.
    pub fn read_model_by_path(&mut self, path: &str) -> Result<String, ParseError> {
        let zip_path = path.strip_prefix('/').unwrap_or(path);

        if let Ok(mut entry) = self.archive.by_name(zip_path) {
            let mut xml = String::new();
            entry.read_to_string(&mut xml)?;
            return Ok(xml);
        }

        Err(ParseError::NoModelFound)
    }
}
