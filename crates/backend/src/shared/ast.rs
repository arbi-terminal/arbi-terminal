use std::collections::HashMap;

use anyhow::{Context, Result};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AST(pub Box<Expression>);

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Expression {
    Placeholder(String),
    Number(Decimal),
    UnaryMinus(Box<Expression>),
    BinaryOperation {
        lhs: Box<Expression>,
        operator: Operator,
        rhs: Box<Expression>,
    },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Operator {
    Add,
    Sub,
    Mul,
    Div,
}

impl Expression {
    fn eval(&self, placeholders: &HashMap<String, Decimal>) -> Result<Decimal> {
        match self {
            Self::Placeholder(name) => placeholders
                .get(name)
                .copied()
                .context("placeholder value is missing"),
            Self::Number(value) => Ok(*value),
            Self::UnaryMinus(expr) => Ok(-expr.eval(placeholders)?),
            Self::BinaryOperation { lhs, operator, rhs } => {
                let lhs = lhs.eval(placeholders)?;
                let rhs = rhs.eval(placeholders)?;

                match operator {
                    Operator::Add => lhs.checked_add(rhs).context("addition overflow"),
                    Operator::Sub => lhs.checked_sub(rhs).context("subtraction overflow"),
                    Operator::Mul => lhs.checked_mul(rhs).context("multiplication overflow"),
                    Operator::Div => {
                        if rhs.is_zero() {
                            anyhow::bail!("division by zero");
                        }
                        lhs.checked_div(rhs).context("division overflow")
                    }
                }
            }
        }
    }
}

impl AST {
    pub fn eval(&self, placeholders: &HashMap<String, Decimal>) -> Result<Decimal> {
        self.0.eval(placeholders)
    }
}
