use crate::exceptions::BadSyntaxException;
use crate::parse::data::update_cmd::UpdateCmd;
use crate::parse::data::create_index_data::CreateIndexData;
use crate::parse::data::create_table_data::CreateTableData;
use crate::parse::data::create_view_data::CreateViewData;
use crate::parse::data::query_data::QueryData;
use crate::parse::data::delete_data::DeleteData;
use crate::parse::data::insert_data::InsertData;
use crate::parse::data::modify_data::ModifyData;
use crate::parse::lexer::Lexer;
use crate::query::constant::Constant;
use crate::query::expression::Expression;
use crate::query::predicate::Predicate;
use crate::query::term::Term;
use crate::query::term::Operator;
use crate::parse::data::create_table_data::FieldType;

pub struct Parser {
    lexer: Lexer,
}

impl Parser {
    pub fn new() -> Self {
        Self {
            lexer: Lexer::new(),
        }
    }
    pub fn parse(&mut self, sql: &str) -> Result<UpdateCmd, BadSyntaxException> {
        self.analyze(sql)?;
        self.update_cmd()
    }

    pub fn analyze(&mut self, sql: &str) -> Result<(), BadSyntaxException> {
        self.lexer.analyze(sql).map_err(|e| BadSyntaxException::new(e.to_string()))
    }

    // ---------- базовые элементы ----------
    fn get_field(&mut self) -> Result<String, BadSyntaxException> {
        self.lexer.consume_identifier().map_err(|e| BadSyntaxException::new(e))
    }

    fn constant(&mut self) -> Result<Constant, BadSyntaxException> {
        if self.lexer.match_str_constant() {
            let s = self.lexer.consume_string().map_err(|e| BadSyntaxException::new(e))?;
            Ok(Constant::String(s))
        } else {
            let n = self.lexer.consume_integer().map_err(|e| BadSyntaxException::new(e))?;
            Ok(Constant::Int(n))
        }
    }

    fn expression(&mut self) -> Result<Expression, BadSyntaxException> {
        if self.lexer.match_identifier() {
            Ok(Expression::Field(self.get_field()?))
        } else {
            Ok(Expression::Constant(self.constant()?))
        }
    }

    fn term(&mut self) -> Result<Term, BadSyntaxException> {
        let lhs = self.expression()?;
        let op = self.parse_operator()?;
        let rhs = self.expression()?;
        Ok(Term::new(lhs, op, rhs))
    }

    fn parse_operator(&mut self) -> Result<Operator, BadSyntaxException> {
        if self.lexer.match_delimiter('=') {
            self.lexer.consume_delimiter('=')?;
            Ok(Operator::Eq)
        } else if self.lexer.match_delimiter('<') {
            self.lexer.consume_delimiter('<')?;
            if self.lexer.match_delimiter('=') {
                self.lexer.consume_delimiter('=')?;
                Ok(Operator::Le)
            } else if self.lexer.match_delimiter('>') {
                self.lexer.consume_delimiter('>')?;
                Ok(Operator::Ne)
            } else {
                Ok(Operator::Lt)
            }
        } else if self.lexer.match_delimiter('>') {
            self.lexer.consume_delimiter('>')?;
            if self.lexer.match_delimiter('=') {
                self.lexer.consume_delimiter('=')?;
                Ok(Operator::Ge)
            } else {
                Ok(Operator::Gt)
            }
        } else {
            Err(BadSyntaxException::new("Expected comparison operator".to_string()))
        }
}

    fn predicate(&mut self) -> Result<Predicate, BadSyntaxException> {
        let mut pred = Predicate::new(self.term()?);
        while self.lexer.match_keyword("and") {
            self.lexer.consume_keyword("and").map_err(|e| BadSyntaxException::new(e))?;
            let next = self.predicate()?;
            pred.conjoin_with(next);
        }
        Ok(pred)
    }

    // ---------- SELECT ----------
    fn select_list(&mut self) -> Result<Vec<String>, BadSyntaxException> {
        if self.lexer.match_delimiter('*') {
            self.lexer.consume_delimiter('*')?;
            return Ok(vec!["*".to_string()]); // или специальное значение
        }
        let mut fields = vec![self.get_field()?];
        while self.lexer.match_delimiter(',') {
            self.lexer.consume_delimiter(',')?;
            fields.push(self.get_field()?);
        }
        Ok(fields)
    }

    fn table_list(&mut self) -> Result<Vec<String>, BadSyntaxException> {
        let mut tables = vec![self.lexer.consume_identifier().map_err(|e| BadSyntaxException::new(e))?];
        while self.lexer.match_delimiter(',') {
            self.lexer.consume_delimiter(',').map_err(|e| BadSyntaxException::new(e))?;
            tables.push(self.lexer.consume_identifier().map_err(|e| BadSyntaxException::new(e))?);
        }
        Ok(tables)
    }

    pub fn query(&mut self) -> Result<QueryData, BadSyntaxException> {
        self.lexer.consume_keyword("select").map_err(|e| BadSyntaxException::new(e))?;
        let fields = self.select_list()?;
        self.lexer.consume_keyword("from").map_err(|e| BadSyntaxException::new(e))?;
        let tables = self.table_list()?;
        let predicate = if self.lexer.match_keyword("where") {
            self.lexer.consume_keyword("where").map_err(|e| BadSyntaxException::new(e))?;
            self.predicate()?
        } else {
            Predicate::empty()
        };
        Ok(QueryData::new(fields, tables, predicate))
    }

    // ---------- INSERT ----------
    fn field_list(&mut self) -> Result<Vec<String>, BadSyntaxException> {
        let mut fields = vec![self.get_field()?];
        while self.lexer.match_delimiter(',') {
            self.lexer.consume_delimiter(',').map_err(|e| BadSyntaxException::new(e))?;
            fields.push(self.get_field()?);
        }
        Ok(fields)
    }

    fn const_list(&mut self) -> Result<Vec<Constant>, BadSyntaxException> {
        let mut vals = vec![self.constant()?];
        while self.lexer.match_delimiter(',') {
            self.lexer.consume_delimiter(',').map_err(|e| BadSyntaxException::new(e))?;
            vals.push(self.constant()?);
        }
        Ok(vals)
    }

    fn insert(&mut self) -> Result<InsertData, BadSyntaxException> {
        self.lexer.consume_keyword("insert").map_err(|e| BadSyntaxException::new(e))?;
        self.lexer.consume_keyword("into").map_err(|e| BadSyntaxException::new(e))?;
        let tbl_name = self.lexer.consume_identifier().map_err(|e| BadSyntaxException::new(e))?;
        self.lexer.consume_delimiter('(').map_err(|e| BadSyntaxException::new(e))?;
        let fields = self.field_list()?;
        self.lexer.consume_delimiter(')').map_err(|e| BadSyntaxException::new(e))?;
        self.lexer.consume_keyword("values").map_err(|e| BadSyntaxException::new(e))?;
        self.lexer.consume_delimiter('(').map_err(|e| BadSyntaxException::new(e))?;
        let vals = self.const_list()?;
        self.lexer.consume_delimiter(')').map_err(|e| BadSyntaxException::new(e))?;
        Ok(InsertData::new(tbl_name, fields, vals))
    }

    // ---------- DELETE ----------
    fn delete_cmd(&mut self) -> Result<DeleteData, BadSyntaxException> {
        self.lexer.consume_keyword("delete").map_err(|e| BadSyntaxException::new(e))?;
        self.lexer.consume_keyword("from").map_err(|e| BadSyntaxException::new(e))?;
        let tbl_name = self.lexer.consume_identifier().map_err(|e| BadSyntaxException::new(e))?;
        let predicate = if self.lexer.match_keyword("where") {
            self.lexer.consume_keyword("where").map_err(|e| BadSyntaxException::new(e))?;
            self.predicate()?
        } else {
            Predicate::empty()
        };
        Ok(DeleteData::new(tbl_name, predicate))
    }

    // ---------- UPDATE ----------
    fn modify(&mut self) -> Result<ModifyData, BadSyntaxException> {
        self.lexer.consume_keyword("update").map_err(|e| BadSyntaxException::new(e))?;
        let tbl_name = self.lexer.consume_identifier().map_err(|e| BadSyntaxException::new(e))?;
        self.lexer.consume_keyword("set").map_err(|e| BadSyntaxException::new(e))?;
        let target_field = self.get_field()?;
        self.lexer.consume_delimiter('=').map_err(|e| BadSyntaxException::new(e))?;
        let new_val = self.expression()?;
        let predicate = if self.lexer.match_keyword("where") {
            self.lexer.consume_keyword("where").map_err(|e| BadSyntaxException::new(e))?;
            self.predicate()?
        } else {
            Predicate::empty()
        };
        Ok(ModifyData::new(tbl_name, target_field, new_val, predicate))
    }

    // ---------- CREATE TABLE ----------
    fn field_def(&mut self) -> Result<(String, FieldType), BadSyntaxException> {
        let fld_name = self.get_field()?;
        if self.lexer.match_keyword("int") {
            self.lexer.consume_keyword("int").map_err(|e| BadSyntaxException::new(e))?;
            Ok((fld_name, FieldType::Int))
        } else {
            self.lexer.consume_keyword("varchar").map_err(|e| BadSyntaxException::new(e))?;
            self.lexer.consume_delimiter('(').map_err(|e| BadSyntaxException::new(e))?;
            let len = self.lexer.consume_integer().map_err(|e| BadSyntaxException::new(e))?;
            self.lexer.consume_delimiter(')').map_err(|e| BadSyntaxException::new(e))?;
            Ok((fld_name, FieldType::Varchar(len as usize)))
        }
    }

    fn field_defs(&mut self) -> Result<Vec<(String, FieldType)>, BadSyntaxException> {
        let mut fields = vec![self.field_def()?];
        while self.lexer.match_delimiter(',') {
            self.lexer.consume_delimiter(',').map_err(|e| BadSyntaxException::new(e))?;
            fields.push(self.field_def()?);
        }
        Ok(fields)
    }

    fn create_table(&mut self) -> Result<CreateTableData, BadSyntaxException> {
        self.lexer.consume_keyword("table").map_err(|e| BadSyntaxException::new(e))?;
        let tbl_name = self.lexer.consume_identifier().map_err(|e| BadSyntaxException::new(e))?;
        self.lexer.consume_delimiter('(').map_err(|e| BadSyntaxException::new(e))?;
        let fields = self.field_defs()?;
        self.lexer.consume_delimiter(')').map_err(|e| BadSyntaxException::new(e))?;
        Ok(CreateTableData::new(tbl_name, fields))
    }

    // ---------- CREATE VIEW ----------
    fn create_view(&mut self) -> Result<CreateViewData, BadSyntaxException> {
        self.lexer.consume_keyword("view").map_err(|e| BadSyntaxException::new(e))?;
        let view_name = self.lexer.consume_identifier().map_err(|e| BadSyntaxException::new(e))?;
        self.lexer.consume_keyword("as").map_err(|e| BadSyntaxException::new(e))?;
        let query = self.query()?;
        Ok(CreateViewData::new(view_name, query))
    }

    // ---------- CREATE INDEX ----------
    fn create_index(&mut self) -> Result<CreateIndexData, BadSyntaxException> {
        self.lexer.consume_keyword("index").map_err(|e| BadSyntaxException::new(e))?;
        let idx_name = self.lexer.consume_identifier().map_err(|e| BadSyntaxException::new(e))?;
        self.lexer.consume_keyword("on").map_err(|e| BadSyntaxException::new(e))?;
        let tbl_name = self.lexer.consume_identifier().map_err(|e| BadSyntaxException::new(e))?;
        self.lexer.consume_delimiter('(').map_err(|e| BadSyntaxException::new(e))?;
        let fld_name = self.get_field()?;
        self.lexer.consume_delimiter(')').map_err(|e| BadSyntaxException::new(e))?;
        Ok(CreateIndexData::new(idx_name, tbl_name, fld_name))
    }

    // ---------- точка входа ----------
    pub fn update_cmd(&mut self) -> Result<UpdateCmd, BadSyntaxException> {
        if self.lexer.match_keyword("insert") {
            Ok(UpdateCmd::Insert(self.insert()?))
        } else if self.lexer.match_keyword("delete") {
            Ok(UpdateCmd::Delete(self.delete_cmd()?))
        } else if self.lexer.match_keyword("update") {
            Ok(UpdateCmd::Modify(self.modify()?))
        } else if self.lexer.match_keyword("create") {
            self.lexer.consume_keyword("create").map_err(|e| BadSyntaxException::new(e))?;
            if self.lexer.match_keyword("table") {
                Ok(UpdateCmd::CreateTable(self.create_table()?))
            } else if self.lexer.match_keyword("view") {
                Ok(UpdateCmd::CreateView(self.create_view()?))
            } else if self.lexer.match_keyword("index") {
                Ok(UpdateCmd::CreateIndex(self.create_index()?))
            } else {
                Err(BadSyntaxException::new("Unknown create command".to_string()))
            }
        } else {
            // возможно SELECT
            let query = self.query()?;
            Ok(UpdateCmd::Query(query))
        }
    }
}