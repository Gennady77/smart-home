use core::fmt;
use std::error::Error;

#[derive(Debug)]
pub struct NotFoundError {
    pub entity: String,
    pub key: String,
}

impl fmt::Display for NotFoundError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "entity '{}' with key '{}' id not found",
            self.entity, self.key
        )
    }
}

impl Error for NotFoundError {}
