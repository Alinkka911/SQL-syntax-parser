// src/main.rs

mod exceptions; // если есть модуль с исключениями
mod parse;
mod query;

use parse::parser::Parser;
use parse::data::update_cmd::UpdateCmd;

fn main() {
    let mut parser = Parser::new();

    // Примеры SQL-запросов
    let sql_queries = vec![
        "select name, age from users where id = 10",
        "insert into students (id, name) values (1, 'Alice')",
        "delete from logs where created_at = 2024-01-01",
        "update products set price = 100 where category = 'electronics'",
        "create table person (id int, name varchar(100))",
        "create view active_users as select id, name from users where status = 'active'",
        "create index idx_name on employees (last_name)",
        "select * from orders where total > 100 and status = 'paid'",
        "select name, age from users where age >= 18",
        "select id from products where price <> 0",
    ];

    for sql in sql_queries {
        println!("\n=== Parsing: {} ===", sql);
        match parser.parse(sql) {
            Ok(stmt) => {
                println!("Parsed statement: {:?}", stmt);
                // Дополнительно можно вывести информацию в зависимости от типа команды
                match stmt {
                    UpdateCmd::Query(q) => println!("Query: {}", q.to_string()),
                    UpdateCmd::Insert(i) => println!("Insert into: {}", i.table_name()),
                    UpdateCmd::Delete(d) => println!("Delete from: {}", d.table_name()),
                    UpdateCmd::Modify(m) => println!("Update table: {}", m.table_name()),
                    UpdateCmd::CreateTable(t) => println!("Create table: {}", t.table_name()),
                    UpdateCmd::CreateView(v) => println!("Create view: {}", v.view_name()),
                    UpdateCmd::CreateIndex(i) => println!("Create index: {} on {}.{}", i.index_name(), i.table_name(), i.field_name()),
                }
            }
            Err(e) => println!("Error: {}", e),
        }
    }

    // Отдельный пример с where-условием
    let sql = "select * from orders where total > 100 and status = 'paid'";
    println!("\n=== Advanced query: {} ===", sql);
    match parser.parse(sql) {
        Ok(stmt) => {
            if let UpdateCmd::Query(q) = stmt {
                println!("Fields: {:?}", q.fields());
                println!("Tables: {:?}", q.tables());
                println!("Predicate: {}", q.predicate().to_string());
            }
        }
        Err(e) => println!("Error: {}", e),
    }
}