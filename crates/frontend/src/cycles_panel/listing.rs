use backend::api::{CycleStatus, service::results::Cycle};
use uuid::Uuid;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Tab {
    /// Still to be dealt with: running, or stopped by an error.
    Active,
    Finished,
}

impl Tab {
    /// In tab order; `index` is the position here.
    pub(super) const ALL: [Self; 2] = [Self::Active, Self::Finished];

    pub(super) fn index(self) -> usize {
        match self {
            Self::Active => 0,
            Self::Finished => 1,
        }
    }

    fn of(status: CycleStatus) -> Self {
        match status {
            CycleStatus::Active | CycleStatus::Failed => Self::Active,
            CycleStatus::Finished => Self::Finished,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum SpreadFilter {
    /// The selected spread's cycles only.
    Selected,
    All,
}

/// The cycles a tab shows under the filter, in the list's order. `Selected`
/// without a selected spread shows none.
pub(super) fn visible(
    cycles: &[Cycle],
    tab: Tab,
    filter: SpreadFilter,
    spread_id: Option<Uuid>,
) -> Vec<&Cycle> {
    cycles
        .iter()
        .filter(|cycle| Tab::of(cycle.status) == tab)
        .filter(|cycle| match filter {
            SpreadFilter::All => true,
            SpreadFilter::Selected => spread_id == Some(cycle.spread_id),
        })
        .collect()
}
