use std::rc::Rc;

use bae_gpui_bae_kit::{
    bridge_words::{queued_files_text, DisplayError, DownloadWords, StatusTone, StorageWords},
    strings::Strings,
    text,
    text_direction::TextDirection,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, ThemeSpace},
    BridgeDownloadKind, BridgeDownloadOp, BridgeDownloadState,
};
use bae_gpui_bae_kit_views::{
    control::Control, error_details_alert, GpuiDivider, GpuiErrorDetailsText, GpuiNotice,
    NoticeAction, NoticeButtons, NoticeDetails, NoticeHeading, NoticeLook, NoticeOpening,
    NoticeRow, Presentations, WindowAction,
};
use gpui::{
    div, AnyElement, App, Div, Entity, FocusHandle, IntoElement, ParentElement, SharedString,
    Styled, Window,
};

use crate::{queue_row::row_line, QueueRow};

/// A transfer that stopped.
pub enum FailedTransfer {
    /// A pin or a move to this computer that failed.
    Download(BridgeDownloadOp),
    /// An upload that waits for the file `missing`, whose original is gone, with the release's
    /// album title and its files' count and size.
    UploadWaiting { title: String, file_count: u64, total_size: u64, missing: String },
    /// A move to the cloud that failed because the original of the file `changed` is no longer
    /// what was imported, with the release's album title and its files' count and size, and the
    /// text of the error behind the failure when coven kept one.
    MoveFailed {
        title: String,
        file_count: u64,
        total_size: u64,
        changed: String,
        detail: Option<String>,
    },
}

/// The controls of one failed row, which keep their focus from one draw to the next.
#[derive(Clone)]
pub struct FailedTransferFocus {
    pub cancel: FocusHandle,
    pub action: FocusHandle,
    pub details: FocusHandle,
}

impl FailedTransferFocus {
    pub fn new(cx: &App) -> Self {
        Self { cancel: cx.focus_handle(), action: cx.focus_handle(), details: cx.focus_handle() }
    }
}

/// A transfer that stopped, at the top of the Storage Manager's inspector: the release's title,
/// file count and size, and a cancel button, with a notice under them.
pub struct GpuiFailedTransferRow {
    pub transfer: FailedTransfer,
    pub focus: FailedTransferFocus,
    /// What the row's cancel button does, and the notice's Cancel upload.
    pub on_cancel: WindowAction,
    /// What the notice's Retry or Restore source file does.
    pub on_action: WindowAction,
    /// The window's stack, which Details opens its alert in.
    pub presentations: Entity<Presentations>,
}

impl GpuiFailedTransferRow {
    pub fn element(
        self,
        theme: GpuiTheme,
        entity: &Entity<Strings>,
        window: &Window,
        cx: &App,
    ) -> Div {
        let strings = entity.read(cx);
        let direction = TextDirection::translated(strings);
        let (icon, title, files, id) = match &self.transfer {
            FailedTransfer::Download(op) => {
                let icon = match op.kind {
                    BridgeDownloadKind::Pin => "keep.svg",
                    BridgeDownloadKind::MoveToThisDevice => "folder.svg",
                };
                let title = op.title_text(strings).into_owned();
                (icon, title, op.detail_text(strings), "storage-failed-download")
            }
            FailedTransfer::UploadWaiting { title, file_count, total_size, .. } => {
                let files = queued_files_text(*file_count, *total_size, None, strings);
                ("arrow_upward.svg", title.clone(), files, "storage-waiting-upload")
            }
            FailedTransfer::MoveFailed { title, file_count, total_size, .. } => {
                let files = queued_files_text(*file_count, *total_size, None, strings);
                ("arrow_upward.svg", title.clone(), files, "storage-failed-move")
            }
        };
        let heading = direction
            .row(div())
            .w_full()
            .items_baseline()
            .gap(ThemeSpace::RELATED)
            .child(div().min_w_0().child(row_line(title, cx)))
            .child(
                GpuiThemeTextStyle::CELL
                    .styled_div(true)
                    .font(GpuiThemeTextStyle::CELL.tabular_font())
                    .flex_none()
                    .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY))
                    .child(row_line(files, cx)),
            )
            .into_any_element();
        let cancel = QueueRow::cancel_button(
            SharedString::from(format!("{id}-cancel")),
            text!(strings, Localizable, "Cancel").into_owned().into(),
            &self.focus.cancel,
            theme,
            self.on_cancel.clone(),
            cx,
        );
        let below = self.notice(id, theme, entity, cx);
        let row =
            QueueRow { icon, content: vec![heading], queued: None, cancel: Some(cancel), below }
                .element(theme, direction, cx);
        div().w_full().child(row).child(GpuiDivider::horizontal().element(theme, window))
    }

    /// The failed download's notice, the waiting upload's, or the failed move's.
    fn notice(
        &self,
        id: &'static str,
        theme: GpuiTheme,
        entity: &Entity<Strings>,
        cx: &App,
    ) -> Option<AnyElement> {
        let strings = entity.read(cx);
        let button = |label: std::borrow::Cow<'static, str>, press: WindowAction| {
            let control = Control::new(
                SharedString::from(format!("{id}-action")),
                label.into_owned(),
                &self.focus.action,
            );
            NoticeAction::new(control, move |window, cx| press(window, cx))
        };
        let (title, advice, tone, buttons, action, error) = match &self.transfer {
            FailedTransfer::Download(op) => {
                let BridgeDownloadState::Failed { error } = &op.state else { return None };
                let title = match op.kind {
                    BridgeDownloadKind::Pin => text!(strings, Localizable, "Could not pin"),
                    BridgeDownloadKind::MoveToThisDevice => StorageWords::failed(strings),
                };
                let retry = text!(strings, Localizable, "Retry");
                (
                    title,
                    None,
                    StatusTone::Danger,
                    NoticeButtons::Inline,
                    button(retry, self.on_action.clone()),
                    Some(DisplayError::new(error.clone())),
                )
            }
            FailedTransfer::UploadWaiting { missing, .. } => {
                let restore = text!(strings, Localizable, "Restore source file…");
                (
                    text!(strings, Localizable, "Waiting for a file"),
                    Some(absence(missing, strings)),
                    StatusTone::Warning,
                    NoticeButtons::Below,
                    button(restore, self.on_action.clone()),
                    None,
                )
            }
            FailedTransfer::MoveFailed { changed, detail, .. } => {
                let title = text!(strings, Localizable, "Could not move to the cloud");
                let mut reason = DisplayError::new(title.clone().into_owned());
                reason.detail = detail.clone();
                let cancel = text!(strings, Localizable, "Cancel upload");
                (
                    title,
                    Some(SharedString::from(
                        text!(strings, Localizable, "%@ changed since import.", changed.as_str())
                            .into_owned(),
                    )),
                    StatusTone::Danger,
                    NoticeButtons::Below,
                    button(cancel, self.on_cancel.clone()),
                    Some(reason),
                )
            }
        };
        let title: SharedString = title.into_owned().into();
        let details = error.and_then(|error| {
            notice_details(
                error,
                title.clone(),
                advice.clone(),
                &self.focus.details,
                &self.presentations,
                entity,
            )
        });
        let mut notice = GpuiNotice::new(
            SharedString::from(format!("{id}-notice")),
            NoticeHeading::Titled { title, advice, listed: Vec::new() },
            tone,
            NoticeLook::Quiet(NoticeRow { buttons, dismiss: None }),
        );
        notice.action = Some(action);
        notice.details = details;
        Some(notice.element(theme, strings, cx).into_any_element())
    }
}

/// What the waiting upload's notice and its sheet say of the file `missing`.
pub(crate) fn absence(missing: &str, strings: &Strings) -> SharedString {
    text!(strings, Localizable, "%@ is no longer where you imported it from.", missing)
        .into_owned()
        .into()
}

/// The Details of a notice titled `title`, when `error` says more than the title does.
pub(crate) fn notice_details(
    error: DisplayError,
    title: SharedString,
    advice: Option<SharedString>,
    focus: &FocusHandle,
    presentations: &Entity<Presentations>,
    strings: &Entity<Strings>,
) -> Option<NoticeDetails> {
    let causes = GpuiErrorDetailsText::from_failure(&error, &title)?;
    let (presentations, strings) = (presentations.clone(), strings.clone());
    Some(NoticeDetails {
        opening: NoticeOpening::Button,
        focus: focus.clone(),
        tab_stop: true,
        open: Rc::new(move |window, cx| {
            let strings = strings.read(cx);
            let request =
                error_details_alert(causes.clone(), title.clone(), advice.clone(), strings);
            presentations.update(cx, |stack, cx| stack.open_alert(request, window, cx));
        }),
    })
}
