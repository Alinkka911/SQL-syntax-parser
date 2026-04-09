use crate::parse::data::query_data::QueryData;
#[derive(Debug)]
pub struct CreateViewData {
    view_name: String,
    query: QueryData,
}

impl CreateViewData {
    pub fn new(view_name: String, query: QueryData) -> Self {
        Self { view_name, query }
    }

    pub fn view_name(&self) -> &str {
        &self.view_name
    }

    pub fn view_def(&self) -> String {
        self.query.to_string()
    }
}