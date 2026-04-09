use std::fmt;

#[derive(Debug, Clone)]
pub struct BadSyntaxException {
    message: String,
}

impl BadSyntaxException {
    pub fn new(msg: String) -> Self {
        BadSyntaxException { message: msg }
    }
}

impl fmt::Display for BadSyntaxException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Bad syntax: {}", self.message)
    }
}

impl std::error::Error for BadSyntaxException {}

impl From<String> for BadSyntaxException {
    fn from(msg: String) -> Self {
        BadSyntaxException::new(msg)
    }
}

impl From<&str> for BadSyntaxException {
    fn from(msg: &str) -> Self {
        BadSyntaxException::new(msg.to_string())
    }
}