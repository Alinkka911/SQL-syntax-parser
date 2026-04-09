use crate::query::constant::Constant;
#[derive(Debug)]
pub struct InsertData {
    tbl_name: String,
    fields: Vec<String>,
    vals: Vec<Constant>,
}

impl InsertData {
    pub fn new(tbl_name: String, fields: Vec<String>, vals: Vec<Constant>) -> Self {
        Self { tbl_name, fields, vals }
    }

    pub fn table_name(&self) -> &str {
        &self.tbl_name
    }

    pub fn fields(&self) -> &Vec<String> {
        &self.fields
    }

    pub fn vals(&self) -> &Vec<Constant> {
        &self.vals
    }
}