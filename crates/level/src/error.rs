use thiserror::Error;

#[derive(Debug, Error)]
pub enum LevelError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("XML parse error: {0}")]
    Xml(#[from] roxmltree::Error),
    #[error("ZIP container error: {0}")]
    Zip(#[from] zip::result::ZipError),
    #[error("base64 decode error: {0}")]
    Base64(#[from] base64::DecodeError),
    #[error("UTF-8 decode error: {0}")]
    Utf8(#[from] std::string::FromUtf8Error),
    #[error("input is not a recognized Geometry Dash level container")]
    UnrecognizedContainer,
    #[error("plist root is not a dictionary")]
    RootNotDictionary,
    #[error("level data key k4 is missing")]
    MissingLevelData,
    #[error("compressed data could not be decompressed")]
    DecompressionFailed,
    #[error("ZIP container does not contain level.data")]
    MissingGmd2LevelData,
}

pub type Result<T> = std::result::Result<T, LevelError>;
