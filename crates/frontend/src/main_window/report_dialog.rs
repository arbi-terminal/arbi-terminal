use std::{env, io, path::PathBuf};

use backend::api::service::commands::SaveDiagnosticData;
use gpui_kit::{
    assets::IconName,
    component::{
        ActiveTheme as _, Disableable as _, Sizable as _, WindowExt as _,
        button::{Button, ButtonVariants as _},
        dialog::DialogEntrance,
        h_flex,
        notification::Notification,
        v_flex,
    },
    prelude::FluentBuilder as _,
    *,
};
use rust_i18n::t;
use tracing::warn;
use url::Url;

use crate::BackendAPI;

const DIALOG_WIDTH: Rems = rems(28.);
const SUGGESTED_FILE_NAME: &str = "diagnostics.zip";

#[derive(PartialEq)]
enum Status {
    Idle,
    /// Choosing the file or writing the archive.
    Busy,
    Failed,
}

/// Explains the report and saves it. Lives as long as its dialog.
pub(super) struct ReportDialog {
    backend_api: BackendAPI,
    status: Status,
    _task: Option<Task<()>>,
}

impl ReportDialog {
    /// Closed while busy, the dialog would leave the result unseen.
    pub(super) fn open(backend_api: BackendAPI, window: &mut Window, cx: &mut App) {
        // An order form may open while the menu is open; `close_dialog` closes
        // the top dialog, so two must not stack.
        if window.has_active_dialog(cx) {
            return;
        }
        let report = cx.new(|_| Self {
            backend_api,
            status: Status::Idle,
            _task: None,
        });
        window.open_dialog(cx, move |dialog, window, _| {
            let closing_report = report.clone();
            dialog
                .title(t!("Help.report").to_string())
                .w(DIALOG_WIDTH.to_pixels(window.rem_size()))
                .centered()
                .entrance(DialogEntrance::Fade)
                // The dialog takes Enter whatever is focused, «Cancel» too.
                .on_ok(|_, _, _| false)
                .on_cancel(move |_, _, cx| !closing_report.read(cx).is_busy())
                .child(report.clone())
        });
    }

    fn is_busy(&self) -> bool {
        self.status == Status::Busy
    }

    fn save(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // A second click before the button is drawn loading.
        if self.is_busy() {
            return;
        }
        self.status = Status::Busy;
        cx.notify();
        let backend_api = self.backend_api.clone();
        let directory = env::home_dir().unwrap_or_default();
        let selection = cx.prompt_for_new_path(&directory, Some(SUGGESTED_FILE_NAME));
        self._task = Some(cx.spawn_in(window, async move |report, cx| {
            let result: Result<Option<PathBuf>> = async {
                let Some(path) = selection.await?? else {
                    return Ok(None);
                };
                let url = Url::from_file_path(&path)
                    .map_err(|()| io::Error::from(io::ErrorKind::InvalidFilename))?;
                backend_api
                    .save_diagnostic_data(&SaveDiagnosticData { url })
                    .await?;
                Ok(Some(path))
            }
            .await;
            // Fails only when the window was closed meanwhile.
            let _ = report.update_in(cx, |report, window, cx| report.saved(result, window, cx));
        }));
    }

    /// `None` when the user closed the file dialog without choosing.
    fn saved(
        &mut self,
        result: Result<Option<PathBuf>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match result {
            Ok(None) => self.status = Status::Idle,
            Ok(Some(path)) => {
                self.status = Status::Idle;
                window.close_dialog(cx);
                window.push_notification(saved_notification(path), cx);
            }
            Err(error) => {
                // The backend does not log a failure of this call.
                warn!(error = %format_args!("{error:#}"), "report not saved");
                self.status = Status::Failed;
            }
        }
        cx.notify();
    }
}

/// The button is content, not kit's action: an action stands beside the path
/// and narrows it.
fn saved_notification(path: PathBuf) -> Notification {
    Notification::success(path.display().to_string())
        .title(t!("Help.report_saved").to_string())
        .autohide(false)
        .content(move |_, _, cx| {
            let path = path.clone();
            let show_in_folder = Button::new("report-show-in-folder")
                .small()
                .label(t!("Help.report_show_in_folder").to_string())
                .on_click(cx.listener(move |notification, _, window, cx| {
                    cx.reveal_path(&path);
                    notification.dismiss(window, cx);
                }));
            h_flex().pt_2().child(show_in_folder).into_any_element()
        })
}

impl Render for ReportDialog {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let busy = self.is_busy();
        let cancel = Button::new("report-cancel")
            .label(t!("Help.report_cancel").to_string())
            .disabled(busy)
            .on_click(cx.listener(|report, _, window, cx| {
                // The button may not be drawn disabled yet.
                if !report.is_busy() {
                    window.close_dialog(cx);
                }
            }));
        let save = Button::new("report-save")
            .primary()
            // The loading spinner takes the icon's place: the width stays.
            .icon(IconName::Download)
            .label(t!("Help.report_save").to_string())
            .loading(busy)
            .on_click(cx.listener(|report, event: &ClickEvent, window, cx| {
                // The second click of a double click on the menu item.
                if event.click_count() <= 1 {
                    report.save(window, cx);
                }
            }));
        v_flex()
            .gap_3()
            .child(
                div()
                    .text_sm()
                    .child(t!("Help.report_description").to_string()),
            )
            .when(self.status == Status::Failed, |this| {
                this.child(
                    div()
                        .text_sm()
                        .text_color(cx.theme().danger)
                        .child(t!("Help.report_failed").to_string()),
                )
            })
            .child(h_flex().gap_2().justify_end().child(cancel).child(save))
    }
}
