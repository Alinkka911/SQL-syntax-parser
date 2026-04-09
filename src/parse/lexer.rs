use std::collections::HashSet;

#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    Identifier(String),
    Keyword(String),
    Integer(i64),
    StringLiteral(String),
    Delimiter(char),
    Eof,
}

pub struct Lexer {
    input: Vec<char>,
    pos: usize,
    current_token: Token,
    keywords: HashSet<String>,
}

impl Lexer {
    pub fn new() -> Self {
        let keywords = vec![
            "select", "from", "where", "and", "insert", "into", "values",
            "delete", "update", "set", "create", "table", "view", "index",
            "on", "as", "int", "varchar",
        ].into_iter().map(String::from).collect();

        Lexer {
            input: Vec::new(),
            pos: 0,
            current_token: Token::Eof,
            keywords,
        }
    }

    pub fn analyze(&mut self, sql: &str) -> Result<(), String> {
        self.input = sql.chars().collect();
        self.pos = 0;
        self.next_token();
        Ok(())
    }

    fn next_token(&mut self) {
        self.skip_whitespace();
        if self.pos >= self.input.len() {
            self.current_token = Token::Eof;
            return;
        }
        let ch = self.input[self.pos];
        if ch.is_ascii_alphabetic() || ch == '_' {
            self.read_word();
        } else if ch.is_ascii_digit() {
            self.read_number();
        } else if ch == '\'' {
            self.read_string();
        } else {
            self.current_token = Token::Delimiter(ch);
            self.pos += 1;
        }
    }

    fn read_word(&mut self) {
        let start = self.pos;
        while self.pos < self.input.len() && (self.input[self.pos].is_ascii_alphanumeric() || self.input[self.pos] == '_') {
            self.pos += 1;
        }
        let word: String = self.input[start..self.pos].iter().collect();
        let lower = word.to_lowercase();
        if self.keywords.contains(&lower) {
            self.current_token = Token::Keyword(lower);
        } else {
            self.current_token = Token::Identifier(word);
        }
    }

    fn read_number(&mut self) {
        let start = self.pos;
        while self.pos < self.input.len() && self.input[self.pos].is_ascii_digit() {
            self.pos += 1;
        }
        let num_str: String = self.input[start..self.pos].iter().collect();
        let num = num_str.parse::<i64>().unwrap_or(0);
        self.current_token = Token::Integer(num);
    }

    fn read_string(&mut self) {
        self.pos += 1;
        let start = self.pos;
        while self.pos < self.input.len() && self.input[self.pos] != '\'' {
            self.pos += 1;
        }
        let content: String = self.input[start..self.pos].iter().collect();
        self.pos += 1;
        self.current_token = Token::StringLiteral(content);
    }

    fn skip_whitespace(&mut self) {
        while self.pos < self.input.len() && self.input[self.pos].is_whitespace() {
            self.pos += 1;
        }
    }

    pub fn match_keyword(&self, word: &str) -> bool {
        matches!(&self.current_token, Token::Keyword(kw) if kw == word)
    }

    pub fn consume_keyword(&mut self, word: &str) -> Result<(), String> {
        if self.match_keyword(word) {
            self.next_token();
            Ok(())
        } else {
            Err(format!("Expected keyword '{}'", word))
        }
    }

    pub fn match_identifier(&self) -> bool {
        matches!(self.current_token, Token::Identifier(_))
    }

    pub fn consume_identifier(&mut self) -> Result<String, String> {
        if let Token::Identifier(id) = &self.current_token {
            let id = id.clone();
            self.next_token();
            Ok(id)
        } else {
            Err("Expected identifier".to_string())
        }
    }

    pub fn match_delimiter(&self, ch: char) -> bool {
        matches!(&self.current_token, Token::Delimiter(c) if *c == ch)
    }

    pub fn consume_delimiter(&mut self, ch: char) -> Result<(), String> {
        if self.match_delimiter(ch) {
            self.next_token();
            Ok(())
        } else {
            Err(format!("Expected delimiter '{}'", ch))
        }
    }

    pub fn match_str_constant(&self) -> bool {
        matches!(self.current_token, Token::StringLiteral(_))
    }

    pub fn consume_string(&mut self) -> Result<String, String> {
        if let Token::StringLiteral(s) = &self.current_token {
            let s = s.clone();
            self.next_token();
            Ok(s)
        } else {
            Err("Expected string literal".to_string())
        }
    }

    pub fn consume_integer(&mut self) -> Result<i64, String> {
        if let Token::Integer(n) = self.current_token {
            let val = n;
            self.next_token();
            Ok(val)
        } else {
            Err("Expected integer".to_string())
        }
    }
}