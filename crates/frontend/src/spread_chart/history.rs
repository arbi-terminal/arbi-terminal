use std::cmp::Ordering;

use chrono::{DateTime, Local, Utc};
use gpui_kit::SharedString;
use rust_decimal::Decimal;

use super::{
    series::{Point as SeriesPoint, Series, value_range},
    timeframe::Timeframe,
    viewport::Viewport,
};

const DAY_LABEL: &str = "%d.%m.%y";
const TIME_LABEL: &str = "%d.%m %H:%M";

/// A loaded point; its axis label is formatted once per load, not on every paint.
pub(super) struct ChartPoint {
    pub(super) label: SharedString,
    pub(super) timestamp: DateTime<Utc>,
    pub(super) value: Decimal,
}

pub(super) fn local_time(timestamp: DateTime<Utc>, format: &str) -> SharedString {
    timestamp
        .with_timezone(&Local)
        .format(format)
        .to_string()
        .into()
}

pub(super) enum History {
    Loading,
    Failed,
    Loaded(Loaded),
}

/// Whether history older than the loaded can still be fetched.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Older {
    Available,
    Loading,
    /// The service had nothing older.
    Exhausted,
    /// Not retried by itself, or every move would send a request; a reload
    /// starts over.
    Failed,
}

/// The loaded points and how they are viewed.
pub(super) struct Loaded {
    points: Vec<ChartPoint>,
    /// Set freely by the gestures: the points never depend on it.
    pub(super) viewport: Viewport,
    older: Older,
    /// Index of the first point of the first load: time labels count
    /// their steps from it, so older points put in front do not move them.
    first_loaded: usize,
}

impl Loaded {
    /// Shown from the latest points, values fitted.
    pub(super) fn new(series: &Series, timeframe: Timeframe) -> Self {
        let points = chart_points(series.points(), timeframe);
        Self {
            viewport: Viewport::reset(points.len()),
            points,
            older: Older::Available,
            first_loaded: 0,
        }
    }

    pub(super) fn points(&self) -> &[ChartPoint] {
        &self.points
    }

    pub(super) fn first_loaded(&self) -> usize {
        self.first_loaded
    }

    /// The user's value range, or one fitted to the points between the edges.
    pub(super) fn values_shown(&self) -> Option<(Decimal, Decimal)> {
        self.viewport.values().or_else(|| {
            let inside = self.points.get(self.viewport.inside(self.points.len())?)?;
            value_range(inside.iter().map(|point| point.value))
        })
    }

    /// The live value at `at` updates the last bar or, past its end, opens a
    /// new one. `false` when nothing changed.
    pub(super) fn apply_live(
        &mut self,
        value: Decimal,
        at: DateTime<Utc>,
        timeframe: Timeframe,
    ) -> bool {
        let (Some(bar), Some(last)) = (timeframe.bar_start(at), self.points.last_mut()) else {
            return false;
        };
        match bar.cmp(&last.timestamp) {
            Ordering::Less => false,
            Ordering::Equal if last.value == value => false,
            Ordering::Equal => {
                last.value = value;
                true
            }
            Ordering::Greater => {
                self.points.push(ChartPoint {
                    label: local_time(bar, label_format(timeframe)),
                    timestamp: bar,
                    value,
                });
                self.viewport = self.viewport.appended(self.points.len());
                true
            }
        }
    }

    /// Once the view nears the earliest point and older history may exist:
    /// marks it loading and gives the earliest point's time, where the older
    /// history ends. `None` when no load is due.
    pub(super) fn start_older_load(&mut self) -> Option<DateTime<Utc>> {
        if self.older != Older::Available || !self.viewport.is_near_start() {
            return None;
        }
        let earliest = self.points.first()?.timestamp;
        self.older = Older::Loading;
        Some(earliest)
    }

    /// Puts the points before the earliest loaded in front, keeping the
    /// picture where it was. If the view is still near the start, the next
    /// move asks again.
    pub(super) fn prepend_older(&mut self, series: &Series, timeframe: Timeframe) {
        let Some(earliest) = self.points.first().map(|point| point.timestamp) else {
            return;
        };
        let added = series.before(earliest);
        if added.is_empty() {
            self.older = Older::Exhausted;
            return;
        }
        let mut merged = chart_points(added, timeframe);
        merged.append(&mut self.points);
        self.points = merged;
        self.viewport = self.viewport.shifted(added.len());
        self.first_loaded += added.len();
        self.older = Older::Available;
    }

    pub(super) fn older_failed(&mut self) {
        self.older = Older::Failed;
    }
}

fn label_format(timeframe: Timeframe) -> &'static str {
    match timeframe {
        Timeframe::Day => DAY_LABEL,
        _ => TIME_LABEL,
    }
}

fn chart_points(points: &[SeriesPoint], timeframe: Timeframe) -> Vec<ChartPoint> {
    let format = label_format(timeframe);
    points
        .iter()
        .map(|point| ChartPoint {
            label: local_time(point.timestamp, format),
            timestamp: point.timestamp,
            value: point.value,
        })
        .collect()
}
