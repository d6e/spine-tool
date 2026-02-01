use thiserror::Error;

#[derive(Error, Debug)]
pub enum Error {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Spine error: {0}")]
    SpineError(String),
}

pub type Result<T> = std::result::Result<T, Error>;
