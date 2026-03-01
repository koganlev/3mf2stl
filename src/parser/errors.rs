use thiserror::Error;

#[derive(Error, Debug)]
pub enum ParseError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    #[error("ZIP error: {0}")]
    Zip(#[from] zip::result::ZipError),

    #[error("XML parsing error: {0}")]
    Xml(#[from] quick_xml::Error),

    #[error("No 3D model part found in the .3mf archive")]
    NoModelFound,

    #[error("Invalid mesh data: {0}")]
    InvalidMesh(String),

    #[error("Invalid transform matrix: {0}")]
    InvalidTransform(String),

    #[error("Missing required attribute '{0}' on element <{1}>")]
    MissingAttribute(String, String),

    #[error("Invalid attribute value for '{0}': {1}")]
    InvalidAttribute(String, String),
}
