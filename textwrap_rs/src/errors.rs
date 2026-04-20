use thiserror::Error;

#[derive(Error, Debug)]
pub enum TextwrapRSError {
    #[error("placeholder too large for max width")]
    PlaceholderTooLarge,
}

pub type Result<T> = std::result::Result<T, TextwrapRSError>;
