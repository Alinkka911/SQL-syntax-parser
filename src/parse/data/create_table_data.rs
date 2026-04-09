#[derive(Debug, Clone, PartialEq)]

pub enum FieldType {
    Int,
    Varchar(usize),
}
#[derive(Debug)]
pub struct CreateTableData {
    tbl_name: String,
    fields: Vec<(String, FieldType)>,
}

impl CreateTableData {
    pub fn new(tbl_name: String, fields: Vec<(String, FieldType)>) -> Self {
        Self { tbl_name, fields }
    }

    pub fn table_name(&self) -> &str {
        &self.tbl_name
    }

    pub fn fields(&self) -> &Vec<(String, FieldType)> {
        &self.fields
    }
}