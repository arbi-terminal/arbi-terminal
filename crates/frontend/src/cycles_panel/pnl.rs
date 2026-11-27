use std::cmp::Ordering;

use gpui_kit::{App, Div, ParentElement as _, Styled as _, component::ActiveTheme as _, div};
use rust_decimal::Decimal;

use super::labels::{money, rounded_money};

/// Rounded as shown, so the sign is the one the user sees.
pub(super) enum Pnl {
    /// The backend has no value.
    Unknown,
    Loss(Decimal),
    Zero,
    Profit(Decimal),
}

impl Pnl {
    pub(super) fn new(value: Option<Decimal>) -> Self {
        let Some(value) = value.map(rounded_money) else {
            return Self::Unknown;
        };
        match value.cmp(&Decimal::ZERO) {
            Ordering::Less => Self::Loss(value),
            Ordering::Equal => Self::Zero,
            Ordering::Greater => Self::Profit(value),
        }
    }

    /// A profit green, a loss red.
    pub(super) fn label(&self, cx: &App) -> Div {
        let label = div().child(self.text());
        match self {
            Self::Profit(_) => label.text_color(cx.theme().success),
            Self::Loss(_) => label.text_color(cx.theme().danger),
            Self::Zero | Self::Unknown => label,
        }
    }

    fn text(&self) -> String {
        match self {
            Self::Unknown => money(None),
            Self::Loss(value) => money(Some(*value)),
            Self::Zero => money(Some(Decimal::ZERO)),
            Self::Profit(value) => format!("+{}", money(Some(*value))),
        }
    }
}
