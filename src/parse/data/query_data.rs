use crate::query::predicate::Predicate;
#[derive(Debug)]
pub struct QueryData {
    fields: Vec<String>,
    tables: Vec<String>,
    pred: Predicate,
}

impl QueryData {
    pub fn new(fields: Vec<String>, tables: Vec<String>, pred: Predicate) -> Self {
        Self { fields, tables, pred }
    }

    pub fn fields(&self) -> &Vec<String> {
        &self.fields
    }

    pub fn tables(&self) -> &Vec<String> {
        &self.tables
    }

    pub fn predicate(&self) -> &Predicate {
        &self.pred
    }

    pub fn to_string(&self) -> String {
        let mut result = String::from("select ");
        for f in &self.fields {
            result.push_str(&format!("{}, ", f));
        }
        if !self.fields.is_empty() {
            result.truncate(result.len() - 2);
        }
        result.push_str(" from ");
        for t in &self.tables {
            result.push_str(&format!("{}, ", t));
        }
        if !self.tables.is_empty() {
            result.truncate(result.len() - 2);
        }
        let pred_str = self.pred.to_string();
        if !pred_str.is_empty() {
            result.push_str(" where ");
            result.push_str(&pred_str);
        }
        result
    }
}