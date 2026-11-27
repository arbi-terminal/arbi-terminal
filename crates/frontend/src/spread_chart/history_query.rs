use backend::api::si::{queries::GetFormulaHistory, results::Spread};
use chrono::{DateTime, Utc};

use super::timeframe::Timeframe;

/// Points back from `start`: more than the plot fits at first, so there is
/// history to the left before more has to be loaded.
const COUNT: u32 = 900;

/// The spread formula's history: `COUNT` points of `timeframe` ending at `start`.
pub(super) fn history_query(
    spread: &Spread,
    timeframe: Timeframe,
    start: DateTime<Utc>,
) -> GetFormulaHistory {
    GetFormulaHistory {
        asset_ids: spread.assets.iter().map(|asset| asset.id).collect(),
        timeframe: timeframe.query(),
        start,
        count: COUNT,
        formula: spread.formula.clone(),
    }
}
