use crate::query::term::Term;

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Predicate {
    pub terms: Vec<Term>,
}

impl Predicate {
    pub fn empty() -> Self {
        Predicate { terms: vec![] }
    }

    pub fn new(term: Term) -> Self {
        Predicate { terms: vec![term] }
    }

    pub fn conjoin_with(&mut self, other: Predicate) {
        self.terms.extend(other.terms);
    }

    pub fn to_string(&self) -> String {
        if self.terms.is_empty() {
            return String::new();
        }
        let mut result = String::new();
        for (i, term) in self.terms.iter().enumerate() {
            if i > 0 {
                result.push_str(" and ");
            }
            result.push_str(&term.to_string());
        }
        result
    }
}