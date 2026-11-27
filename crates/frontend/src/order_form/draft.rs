use backend::api::{OrderKind, service::commands::OrderDescription};
use rust_decimal::Decimal;

/// A group's nominal volumes: entries (E), take profits (T), stop losses (S).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Totals {
    pub(super) entry: Decimal,
    pub(super) take_profit: Decimal,
    pub(super) stop_loss: Decimal,
}

impl Totals {
    /// What the entries leave for exits of this kind: E − T or E − S.
    /// `None` for an entry: the cycle's limit holds it, not the group.
    pub(super) fn free(self, kind: OrderKind) -> Option<Decimal> {
        let taken = match kind {
            OrderKind::Open => return None,
            OrderKind::TakeProfit => self.take_profit,
            OrderKind::StopLoss => self.stop_loss,
        };
        self.entry.checked_sub(taken)
    }
}

/// One order's fields as typed.
#[derive(Clone, Copy)]
pub(super) struct Line<'a> {
    pub(super) level: &'a str,
    pub(super) qty: &'a str,
}

#[derive(Clone, Copy)]
pub(super) enum FieldError {
    Required,
    NotANumber,
    NotPositive,
}

#[derive(Clone, Copy, Default)]
pub(super) struct LineErrors {
    pub(super) level: Option<FieldError>,
    pub(super) qty: Option<FieldError>,
}

/// What stops a new cycle, field by field; `exits` follows the rows.
pub(super) struct NewCycleProblems {
    pub(super) entry: LineErrors,
    pub(super) exits: Vec<LineErrors>,
}

/// One order as typed. The backend holds it against the group's rules.
pub(super) fn check_order(line: Line, kind: OrderKind) -> Result<OrderDescription, LineErrors> {
    let (price, qty) = parse_line(line)?;
    Ok(OrderDescription {
        opder_kind: kind,
        price,
        qty,
    })
}

/// A new cycle's orders: the entry first, then the exits as typed.
pub(super) fn check_new_cycle(
    entry: Line,
    exits: &[(OrderKind, Line)],
) -> Result<Vec<OrderDescription>, NewCycleProblems> {
    let entry = check_order(entry, OrderKind::Open);
    let exits: Vec<_> = exits
        .iter()
        .map(|&(kind, line)| check_order(line, kind))
        .collect();
    if entry.is_ok() && exits.iter().all(Result::is_ok) {
        return Ok(entry
            .into_iter()
            .chain(exits.into_iter().flatten())
            .collect());
    }
    Err(NewCycleProblems {
        entry: entry.err().unwrap_or_default(),
        exits: exits
            .into_iter()
            .map(|exit| exit.err().unwrap_or_default())
            .collect(),
    })
}

/// What a new take profit or stop loss row starts with: the entry's volume
/// less the rows of its kind already typed. `None` when the entry's volume
/// does not read or nothing is left.
pub(super) fn exit_start_qty(
    kind: OrderKind,
    entry_qty: &str,
    exits: &[(OrderKind, Line)],
) -> Option<Decimal> {
    let entry = parse_qty(entry_qty).ok()?;
    let free = exits
        .iter()
        .filter(|(row_kind, _)| *row_kind == kind)
        .filter_map(|(_, line)| parse_qty(line.qty).ok())
        .try_fold(entry, |free, qty| free.checked_sub(qty))?;
    (free > Decimal::ZERO).then_some(free)
}

fn parse_line(line: Line) -> Result<(Decimal, Decimal), LineErrors> {
    match (parse_number(line.level), parse_qty(line.qty)) {
        (Ok(level), Ok(qty)) => Ok((level, qty)),
        (level, qty) => Err(LineErrors {
            level: level.err(),
            qty: qty.err(),
        }),
    }
}

/// A spread level may be zero or negative; a volume may not.
fn parse_qty(text: &str) -> Result<Decimal, FieldError> {
    let qty = parse_number(text)?;
    if qty > Decimal::ZERO {
        Ok(qty)
    } else {
        Err(FieldError::NotPositive)
    }
}

/// A point or a comma before the fraction.
fn parse_number(text: &str) -> Result<Decimal, FieldError> {
    let text = text.trim();
    if text.is_empty() {
        return Err(FieldError::Required);
    }
    text.replace(',', ".")
        .parse::<Decimal>()
        .map_err(|_| FieldError::NotANumber)
}
