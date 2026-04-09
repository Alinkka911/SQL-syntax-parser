# Синтаксический разбор
## Описание

Модуль для осуществления синтаксического разбора запросов к базе данных, поддерживающий подмножество DDL- и DNL-команд. 
Демонстрирует идиоматичные для Rust подходы к лексическому анализу, рекурсивному спуску и построению AST (abstract syntax tree).

## Запуск 

```
cargo build # сборка
cargo run # запуск
```

## Требования 

Rust 1.70 или новее

## Поддерживаемый синтаксис

```
SELECT * | поле1, поле2, ... FROM таблица1, таблица2, ... [WHERE условие]
# select name, age from users where id = 10
INSERT INTO таблица (поле1, поле2, ...) VALUES (конст1, конст2, ...)
# insert into students (id, name) values (1, 'Alice')
DELETE FROM таблица [WHERE условие]
# delete from logs where created_at = 2024-01-01
UPDATE таблица SET поле = выражение [WHERE условие]
# update products set price = 100 where category = 'electronics'
CREATE TABLE таблица (поле INT, поле VARCHAR(длина), ...)
# create table person (id int, name varchar(100))
CREATE VIEW представление AS SELECT ...
# create view active_users as select id, name from users where status = 'active'
CREATE INDEX имя_индекса ON таблица (поле)
# create index idx_name on employees (last_name)
```