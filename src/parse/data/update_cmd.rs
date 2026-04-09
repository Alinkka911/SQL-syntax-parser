use crate::parse::data::create_index_data::CreateIndexData;
use crate::parse::data::create_table_data::CreateTableData;
use crate::parse::data::create_view_data::CreateViewData;
use crate::parse::data::delete_data::DeleteData;
use crate::parse::data::insert_data::InsertData;
use crate::parse::data::modify_data::ModifyData;
use crate::parse::data::query_data::QueryData;

#[derive(Debug)]
pub enum UpdateCmd {
    CreateIndex(CreateIndexData),
    CreateTable(CreateTableData),
    CreateView(CreateViewData),
    Delete(DeleteData),
    Insert(InsertData),
    Modify(ModifyData),
    Query(QueryData),
}