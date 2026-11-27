use backend::api::si::results::FormulaHistory;
use chrono::{DateTime, Utc};
use rust_decimal::Decimal;

/// The formula variable the chart draws.
pub(super) const SPREAD_VARIABLE: &str = "spread";
/// Room above and below the line, as a share of its range: 0.08.
const PADDING_SHARE: Decimal = Decimal::from_parts(8, 0, 0, false, 2);
/// A flat line has no range, so its room is a share of the value: 0.0001.
const FLAT_PADDING_SHARE: Decimal = Decimal::from_parts(1, 0, 0, false, 4);
/// Room is never less than 0.0001.
const MIN_PADDING: Decimal = Decimal::from_parts(1, 0, 0, false, 4);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Point {
    pub(super) timestamp: DateTime<Utc>,
    pub(super) value: Decimal,
}

/// The spread's history in time order, one point per timestamp.
#[derive(Default)]
pub(super) struct Series {
    points: Vec<Point>,
}

impl Series {
    /// `None` if the history has no `spread` variable. Of points with one
    /// timestamp the last one received is kept.
    pub(super) fn from_history(mut history: FormulaHistory) -> Option<Self> {
        let mut points: Vec<Point> = history
            .variables
            .remove(SPREAD_VARIABLE)?
            .into_iter()
            .map(|point| Point {
                timestamp: point.timestamp,
                value: point.value,
            })
            .collect();
        points.sort_by_key(|point| point.timestamp);
        points.dedup_by(|later, earlier| {
            let is_same = later.timestamp == earlier.timestamp;
            if is_same {
                *earlier = *later;
            }
            is_same
        });
        Some(Self { points })
    }

    pub(super) fn points(&self) -> &[Point] {
        &self.points
    }

    /// The points strictly earlier than `timestamp`: what an older batch adds
    /// in front of points starting there, whether or not it repeats the edge.
    pub(super) fn before(&self, timestamp: DateTime<Utc>) -> &[Point] {
        let end = self
            .points
            .partition_point(|point| point.timestamp < timestamp);
        self.points.get(..end).unwrap_or_default()
    }
}

/// The value axis for `values`: their range with room above and below. Never
/// empty — nothing could be drawn on an empty one. `None` without values or
/// on overflow.
pub(super) fn value_range(
    values: impl Iterator<Item = Decimal> + Clone,
) -> Option<(Decimal, Decimal)> {
    let min = values.clone().min()?;
    let max = values.max()?;
    let range = max.checked_sub(min)?;
    let padding = if range.is_zero() {
        max.abs().checked_mul(FLAT_PADDING_SHARE)?
    } else {
        range.checked_mul(PADDING_SHARE)?
    }
    .max(MIN_PADDING);
    Some((min.checked_sub(padding)?, max.checked_add(padding)?))
}
