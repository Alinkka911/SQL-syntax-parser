use crate::query::expression::Expression;
use crate::query::predicate::Predicate;
#[derive(Debug)]
pub struct ModifyData {
    tbl_name: String,
    target_field: String,
    new_val: Expression,
    pred: Predicate,
}

impl ModifyData {
    pub fn new(tbl_name: String, target_field: String, new_val: Expression, pred: Predicate) -> Self {
        Self { tbl_name, target_field, new_val, pred }
    }

    pub fn table_name(&self) -> &str {
        &self.tbl_name
    }

    pub fn target_field(&self) -> &str {
        &self.target_field
    }

    pub fn new_value(&self) -> &Expression {
        &self.new_val
    }

    pub fn predicate(&self) -> &Predicate {
        &self.pred
    }
}