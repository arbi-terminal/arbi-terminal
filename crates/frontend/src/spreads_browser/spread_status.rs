use tracing::debug;

/// A spread's state, from `status` and `is_ready`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum SpreadStatus {
    Active,
    /// Active, but its values are not ready yet.
    Loading,
    Paused,
    Error,
}

impl SpreadStatus {
    /// An unknown `status` is shown as paused and logged: the exact strings
    /// are not confirmed yet.
    pub(super) fn new(status: &str, is_ready: bool) -> Self {
        match (status, is_ready) {
            ("Error", _) => Self::Error,
            ("Active", true) => Self::Active,
            ("Active", false) => Self::Loading,
            ("Paused", _) => Self::Paused,
            _ => {
                debug!(status, "unknown spread status, shown as paused");
                Self::Paused
            }
        }
    }
}
