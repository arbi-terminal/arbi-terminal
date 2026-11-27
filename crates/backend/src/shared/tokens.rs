use logos::Logos;
use rust_decimal::{Decimal, Error as DecimalError};
use std::fmt; // to implement the Display trait later
use strum::Display;

#[derive(Default, Debug, Clone, PartialEq, Display)]
pub enum LexicalError {
    InvalidDecimal(DecimalError),
    #[default]
    InvalidToken,
}

impl From<DecimalError> for LexicalError {
    fn from(err: DecimalError) -> Self {
        LexicalError::InvalidDecimal(err)
    }
}

#[derive(Logos, Clone, Debug, PartialEq)]
#[logos(skip r"[ \t\r\n\f]+", error = LexicalError)]
pub enum Token {
    #[regex(r#"\{\{[_a-zA-Z][_0-9a-zA-Z\.:]*\}\}"#, |lex| lex.slice().trim_matches(['{', '}']).to_string())]
    Placeholder(String),
    #[regex(r#"(0|[1-9][0-9]*)|([0-9]+\.[0-9]+)"#, |lex| lex.slice().parse())]
    Number(Decimal),

    #[token("(")]
    LParen,
    #[token(")")]
    RParen,

    #[token("+")]
    Plus,
    #[token("-")]
    Minus,
    #[token("*")]
    Multiply,
    #[token("/")]
    Divide,
}

impl fmt::Display for Token {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{:?}", self)
    }
}
