use backend::api::si::{queries::Timeframe as QueryTimeframe, results::Spread};
use chrono::{DateTime, DurationRound as _, TimeDelta, Utc};
use rust_i18n::t;
use serde::Deserialize;
use tracing::warn;

/// Moscow has no daylight saving time: its day starts at 21:00 UTC.
const MOSCOW_OFFSET: TimeDelta = TimeDelta::hours(3);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Timeframe {
    Minute,
    Minute5,
    #[default]
    Minute15,
    Minute30,
    Hour,
    Day,
}

#[derive(Default, Deserialize)]
struct RawSettings {
    timeframe: Option<String>,
}

impl Timeframe {
    /// In button order.
    pub(super) const ALL: [Self; 6] = [
        Self::Minute,
        Self::Minute5,
        Self::Minute15,
        Self::Minute30,
        Self::Hour,
        Self::Day,
    ];

    /// The spread's own timeframe from its `display_settings`; the default if
    /// it sets none or one this client does not know. `serde_json` errors
    /// quote the value, so only their category and position are logged.
    pub(super) fn from_spread(spread: &Spread) -> Self {
        let display_settings = &spread.display_settings;
        let settings: RawSettings = if display_settings.trim().is_empty() {
            RawSettings::default()
        } else {
            serde_json::from_str(display_settings).unwrap_or_else(|error| {
                warn!(
                    spread = %spread.id,
                    category = ?error.classify(),
                    line = error.line(),
                    column = error.column(),
                    "spread display_settings unreadable, default timeframe"
                );
                RawSettings::default()
            })
        };
        let Some(name) = settings.timeframe else {
            return Self::default();
        };
        Self::from_name(&name).unwrap_or_else(|| {
            warn!(spread = %spread.id, timeframe = name, "unknown timeframe, default used");
            Self::default()
        })
    }

    /// Names as the backend serializes its `Timeframe`.
    fn from_name(name: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|timeframe| timeframe.name() == name)
    }

    fn name(self) -> &'static str {
        match self {
            Self::Minute => "minute",
            Self::Minute5 => "minute_5",
            Self::Minute15 => "minute_15",
            Self::Minute30 => "minute_30",
            Self::Hour => "hour",
            Self::Day => "day",
        }
    }

    pub(super) fn query(self) -> QueryTimeframe {
        match self {
            Self::Minute => QueryTimeframe::Minute,
            Self::Minute5 => QueryTimeframe::Minute5,
            Self::Minute15 => QueryTimeframe::Minute15,
            Self::Minute30 => QueryTimeframe::Minute30,
            Self::Hour => QueryTimeframe::Hour,
            Self::Day => QueryTimeframe::Day,
        }
    }

    /// The start of the bar `at` falls in: a history point is stamped with
    /// its bar's start. Shorter bars start at whole multiples of their length
    /// in UTC (the same in Moscow time), a day at 00:00 Moscow time.
    /// `None` only for times outside about 1677–2262.
    pub(super) fn bar_start(self, at: DateTime<Utc>) -> Option<DateTime<Utc>> {
        let (length, offset) = match self {
            Self::Minute => (TimeDelta::minutes(1), TimeDelta::zero()),
            Self::Minute5 => (TimeDelta::minutes(5), TimeDelta::zero()),
            Self::Minute15 => (TimeDelta::minutes(15), TimeDelta::zero()),
            Self::Minute30 => (TimeDelta::minutes(30), TimeDelta::zero()),
            Self::Hour => (TimeDelta::hours(1), TimeDelta::zero()),
            Self::Day => (TimeDelta::days(1), MOSCOW_OFFSET),
        };
        at.checked_add_signed(offset)?
            .duration_trunc(length)
            .ok()?
            .checked_sub_signed(offset)
    }

    pub(super) fn element_id(self) -> &'static str {
        match self {
            Self::Minute => "spread-chart-timeframe-minute",
            Self::Minute5 => "spread-chart-timeframe-minute-5",
            Self::Minute15 => "spread-chart-timeframe-minute-15",
            Self::Minute30 => "spread-chart-timeframe-minute-30",
            Self::Hour => "spread-chart-timeframe-hour",
            Self::Day => "spread-chart-timeframe-day",
        }
    }

    /// Translated when drawn, never kept in state.
    pub(super) fn short_label(self) -> String {
        match self {
            Self::Minute => t!("SpreadChart.minute_short"),
            Self::Minute5 => t!("SpreadChart.minute_5_short"),
            Self::Minute15 => t!("SpreadChart.minute_15_short"),
            Self::Minute30 => t!("SpreadChart.minute_30_short"),
            Self::Hour => t!("SpreadChart.hour_short"),
            Self::Day => t!("SpreadChart.day_short"),
        }
        .to_string()
    }

    /// Translated when drawn, never kept in state.
    pub(super) fn label(self) -> String {
        match self {
            Self::Minute => t!("SpreadChart.minute"),
            Self::Minute5 => t!("SpreadChart.minute_5"),
            Self::Minute15 => t!("SpreadChart.minute_15"),
            Self::Minute30 => t!("SpreadChart.minute_30"),
            Self::Hour => t!("SpreadChart.hour"),
            Self::Day => t!("SpreadChart.day"),
        }
        .to_string()
    }
}
