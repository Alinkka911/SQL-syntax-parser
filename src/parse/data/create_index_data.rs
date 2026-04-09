#[derive(Debug)]
pub struct CreateIndexData {
    idx_name: String,
    tbl_name: String,
    fld_name: String,
}

impl CreateIndexData {
    pub fn new(idx_name: String, tbl_name: String, fld_name: String) -> Self {
        Self { idx_name, tbl_name, fld_name }
    }

    pub fn index_name(&self) -> &str {
        &self.idx_name
    }

    pub fn table_name(&self) -> &str {
        &self.tbl_name
    }

    pub fn field_name(&self) -> &str {
        &self.fld_name
    }
}