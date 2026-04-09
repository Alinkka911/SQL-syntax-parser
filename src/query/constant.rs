#[derive(Debug, Clone, PartialEq)]
pub enum Constant {
    Int(i64),
    String(String),
}

impl Constant {
    pub fn to_string(&self) -> String {
        match self {
            Constant::Int(i) => i.to_string(),
            Constant::String(s) => format!("'{}'", s),
        }
    }
}