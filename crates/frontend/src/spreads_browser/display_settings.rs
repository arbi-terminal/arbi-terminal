use std::collections::{BTreeSet, HashMap};

use serde::Deserialize;
use tracing::warn;

use super::sort::{Direction, Sort};

const DEFAULT_PRECISION: u32 = 2;
/// The spread's name column.
pub(super) const NAME_FIELD: &str = "name";
/// The spread's status column.
pub(super) const STATUS_FIELD: &str = "_status";
/// Fields the web client shows as fixed columns, not as spread variables.
const SPECIAL_FIELDS: [&str; 2] = [NAME_FIELD, STATUS_FIELD];

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub(super) enum FormatKind {
    Percent,
    Rubles,
    /// Also any format this client does not know.
    #[default]
    #[serde(other)]
    Number,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct ValueFormat {
    pub(super) kind: FormatKind,
    pub(super) precision: u32,
}

/// A visible column of a spread variable, as the collection describes it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct ValueColumn {
    pub(super) field: String,
    pub(super) title: String,
    pub(super) tooltip: Option<String>,
    pub(super) format: ValueFormat,
}

/// How a collection asks to show its spreads.
pub(super) struct DisplaySettings {
    pub(super) columns: Vec<ValueColumn>,
    pub(super) sort: Option<Sort>,
}

impl DisplaySettings {
    pub(super) fn new<'a>(
        display_settings: &str,
        variable_names: impl IntoIterator<Item = &'a str>,
    ) -> Self {
        let raw_columns = parse(display_settings);
        let columns = columns(&raw_columns, variable_names);
        let sort = sort(&raw_columns, &columns);
        Self { columns, sort }
    }
}

/// Columns stay raw JSON so that one unreadable column drops only itself.
#[derive(Default, Deserialize)]
struct RawSettings {
    #[serde(default)]
    columns: Vec<serde_json::Value>,
}

#[derive(Deserialize)]
struct RawColumn {
    field: String,
    title: Option<String>,
    tooltip: Option<String>,
    format: Option<FormatKind>,
    precision: Option<u32>,
    visible: Option<bool>,
    order: Option<i64>,
    /// Text, so that an unknown word does not make the column unreadable.
    sort: Option<String>,
}

impl RawColumn {
    /// Those with `order` first, by order.
    fn order_key(&self) -> (bool, Option<i64>) {
        (self.order.is_none(), self.order)
    }
}

/// Visible columns for `variable_names`: those with `order` first, by order,
/// then the rest by name. A column the settings describe but no variable has
/// is dropped; `name` and `_status` are never value columns.
fn columns<'a>(
    raw_columns: &[RawColumn],
    variable_names: impl IntoIterator<Item = &'a str>,
) -> Vec<ValueColumn> {
    let described: HashMap<&str, &RawColumn> = raw_columns
        .iter()
        .map(|column| (column.field.as_str(), column))
        .collect();
    let names: BTreeSet<&str> = variable_names
        .into_iter()
        .filter(|name| !SPECIAL_FIELDS.contains(name))
        .collect();
    let mut visible: Vec<(&str, Option<&RawColumn>)> = names
        .into_iter()
        .map(|name| (name, described.get(name).copied()))
        .filter(|(_, raw)| raw.and_then(|raw| raw.visible) != Some(false))
        .collect();
    // Stable: names stay alphabetical within equal keys.
    visible.sort_by_key(|(_, raw)| raw.map_or((true, None), RawColumn::order_key));
    visible
        .into_iter()
        .map(|(name, raw)| value_column(name, raw))
        .collect()
}

/// The first sorted column among the name and the visible `columns`.
fn sort(raw_columns: &[RawColumn], columns: &[ValueColumn]) -> Option<Sort> {
    let is_shown =
        |field: &str| field == NAME_FIELD || columns.iter().any(|column| column.field == field);
    raw_columns
        .iter()
        .filter(|raw| is_shown(&raw.field))
        .filter_map(|raw| {
            let direction = match raw.sort.as_deref()? {
                "asc" => Direction::Ascending,
                "desc" => Direction::Descending,
                _ => return None,
            };
            Some((raw, direction))
        })
        .min_by_key(|(raw, _)| raw.order_key())
        .map(|(raw, direction)| Sort {
            field: raw.field.clone(),
            direction,
        })
}

fn parse(display_settings: &str) -> Vec<RawColumn> {
    if display_settings.trim().is_empty() {
        return Vec::new();
    }
    let settings: RawSettings = serde_json::from_str(display_settings).unwrap_or_else(|error| {
        warn!(%error, "display_settings unreadable, showing all variables");
        RawSettings::default()
    });
    settings
        .columns
        .into_iter()
        .filter_map(|column| {
            serde_json::from_value(column)
                .inspect_err(|error| warn!(%error, "display_settings column unreadable, skipped"))
                .ok()
        })
        .collect()
}

fn value_column(name: &str, raw: Option<&RawColumn>) -> ValueColumn {
    let non_empty = |text: &Option<String>| text.clone().filter(|text| !text.is_empty());
    ValueColumn {
        field: name.to_owned(),
        title: raw
            .and_then(|raw| non_empty(&raw.title))
            .unwrap_or_else(|| name.to_owned()),
        tooltip: raw.and_then(|raw| non_empty(&raw.tooltip)),
        format: ValueFormat {
            kind: raw.and_then(|raw| raw.format).unwrap_or_default(),
            precision: raw
                .and_then(|raw| raw.precision)
                .unwrap_or(DEFAULT_PRECISION),
        },
    }
}
