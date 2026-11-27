use rust_decimal::{Decimal, RoundingStrategy};

use super::display_settings::{FormatKind, ValueFormat};

const MINUS: char = '\u{2212}';
const DECIMAL_COMMA: char = ',';
/// Between digit groups and before `%` / `₽`.
const NARROW_NO_BREAK_SPACE: char = '\u{202F}';

/// `value` as the collection asks: `percent` is ×100 with `%`, `rubles` gets
/// `₽`; both group digits, `number` does not. Half rounds away from zero.
/// `None` if ×100 overflows.
pub(super) fn format_value(value: Decimal, format: ValueFormat) -> Option<String> {
    let (value, suffix) = match format.kind {
        FormatKind::Number => (value, None),
        FormatKind::Percent => (value.checked_mul(Decimal::ONE_HUNDRED)?, Some('%')),
        FormatKind::Rubles => (value, Some('₽')),
    };
    let precision = format.precision.min(Decimal::MAX_SCALE);
    let rounded = value.round_dp_with_strategy(precision, RoundingStrategy::MidpointAwayFromZero);
    let digits = format!("{:.*}", precision as usize, rounded.abs());
    let (integer, fraction) = digits.split_once('.').unwrap_or((&digits, ""));

    let mut text = String::with_capacity(digits.len() + 8);
    if rounded.is_sign_negative() && !rounded.is_zero() {
        text.push(MINUS);
    }
    if suffix.is_some() {
        push_grouped(&mut text, integer);
    } else {
        text.push_str(integer);
    }
    if !fraction.is_empty() {
        text.push(DECIMAL_COMMA);
        text.push_str(fraction);
    }
    if let Some(suffix) = suffix {
        text.push(NARROW_NO_BREAK_SPACE);
        text.push(suffix);
    }
    Some(text)
}

fn push_grouped(text: &mut String, integer: &str) {
    let len = integer.len();
    for (ix, digit) in integer.chars().enumerate() {
        if ix > 0 && (len - ix).is_multiple_of(3) {
            text.push(NARROW_NO_BREAK_SPACE);
        }
        text.push(digit);
    }
}
