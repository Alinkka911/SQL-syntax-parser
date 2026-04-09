use crate::query::expression::Expression;

#[derive(Debug, Clone, PartialEq)]
pub enum Operator {
    Eq,    // =
    Lt,    // <
    Gt,    // >
    Le,    // <=
    Ge,    // >=
    Ne,    // <>
}

impl Operator {
    pub fn to_string(&self) -> &'static str {
        match self {
            Operator::Eq => "=",
            Operator::Lt => "<",
            Operator::Gt => ">",
            Operator::Le => "<=",
            Operator::Ge => ">=",
            Operator::Ne => "<>",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Term {
    pub lhs: Expression,
    pub op: Operator,
    pub rhs: Expression,
}

impl Term {
    pub fn new(lhs: Expression, op: Operator, rhs: Expression) -> Self {
        Term { lhs, op, rhs }
    }

    pub fn to_string(&self) -> String {
        format!("{} {} {}", self.lhs.to_string(), self.op.to_string(), self.rhs.to_string())
    }
}