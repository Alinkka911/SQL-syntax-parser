use crate::query::predicate::Predicate;
#[derive(Debug)]
pub struct DeleteData {
    tbl_name: String,
    pred: Predicate,
}

impl DeleteData {
    pub fn new(tbl_name: String, pred: Predicate) -> Self {
        Self { tbl_name, pred }
    }

    pub fn table_name(&self) -> &str {
        &self.tbl_name
    }

    pub fn predicate(&self) -> &Predicate {
        &self.pred
    }
}