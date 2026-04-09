use crate::query::constant::Constant;

#[derive(Debug, Clone, PartialEq)]
pub enum Expression {
    Field(String),
    Constant(Constant),
}

impl Expression {
    pub fn to_string(&self) -> String {
        match self {
            Expression::Field(f) => f.clone(),
            Expression::Constant(c) => c.to_string(),
        }
    }
}