use std::rc::Rc;

use backend::api::si::{queries::GetSpread, results::Spread};
use gpui_kit::*;
use tracing::warn;
use uuid::Uuid;

use crate::BackendAPI;

pub(crate) enum Selection {
    None,
    /// Chosen and being fetched.
    Loading(Uuid),
    Loaded(Rc<Spread>),
    Failed(Uuid),
    /// SI answered that it has no such spread.
    Missing(Uuid),
}

/// The spread the user works with; the chart, the DOM and a new cycle follow it.
///
/// A snapshot: its variable values go stale, so nobody reads them here; live
/// values are a model of their own.
pub(crate) struct SelectedSpread {
    backend_api: BackendAPI,
    selection: Selection,
    /// Replacing it drops the answer of a fetch no longer wanted.
    _load_task: Option<Task<()>>,
}

impl SelectedSpread {
    pub(crate) fn new(backend_api: BackendAPI) -> Self {
        Self {
            backend_api,
            selection: Selection::None,
            _load_task: None,
        }
    }

    pub(crate) fn selection(&self) -> &Selection {
        &self.selection
    }

    /// Only once loaded.
    pub(crate) fn spread(&self) -> Option<&Rc<Spread>> {
        match &self.selection {
            Selection::Loaded(spread) => Some(spread),
            _ => None,
        }
    }

    /// Known from the moment it is chosen, loaded or not.
    pub(crate) fn id(&self) -> Option<Uuid> {
        match &self.selection {
            Selection::None => None,
            Selection::Loading(id) | Selection::Failed(id) | Selection::Missing(id) => Some(*id),
            Selection::Loaded(spread) => Some(spread.id),
        }
    }

    /// Fetches the spread; the same one loaded or on its way is not fetched
    /// again, one that failed or was missing is. So a view that shows the
    /// selection and reports it back does not loop.
    pub(crate) fn select_id(&mut self, id: Uuid, cx: &mut Context<Self>) {
        let wanted = match &self.selection {
            Selection::Loading(current) => *current != id,
            Selection::Loaded(spread) => spread.id != id,
            Selection::None | Selection::Failed(_) | Selection::Missing(_) => true,
        };
        if wanted {
            self.fetch(id, cx);
        }
    }

    /// Fetches the loaded spread afresh: SI may have changed it since.
    pub(crate) fn reload(&mut self, cx: &mut Context<Self>) {
        if let Some(id) = self.spread().map(|spread| spread.id) {
            self.fetch(id, cx);
        }
    }

    fn fetch(&mut self, id: Uuid, cx: &mut Context<Self>) {
        self.selection = Selection::Loading(id);
        let backend_api = self.backend_api.clone();
        self._load_task = Some(cx.spawn(async move |selected_spread, cx| {
            let result = backend_api.get_si_spread(&GetSpread { id }).await;
            // Fails only when the model is gone: nobody follows it any more.
            let _ = selected_spread.update(cx, |selected_spread, cx| {
                selected_spread.selection = match result {
                    Ok(Some(spread)) => Selection::Loaded(Rc::new(spread)),
                    Ok(None) => {
                        warn!(spread = %id, "SI has no such spread");
                        Selection::Missing(id)
                    }
                    Err(error) => {
                        warn!(spread = %id, %error, "loading SI spread failed");
                        Selection::Failed(id)
                    }
                };
                cx.notify();
            });
        }));
        cx.notify();
    }
}
