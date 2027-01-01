use bae_gpui_bae_kit::{
    bridge_words::{
        queued_files_text, BridgeText, DisplayError, DownloadWords, LocalizedFailure, StatusTone,
        StorageWords,
    },
    strings::Strings,
    text,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, ThemeSpace},
    BridgeAwaitedOriginal, BridgeDownloadKind, BridgeDownloadOp, BridgeError,
    BridgeInspectedRelease, BridgeMoveFailure, LibraryHome,
};
use bae_gpui_bae_kit_views::{
    control::Control, error_details_opener, GpuiDivider, GpuiNotice, NoticeAction, NoticeButtons,
    NoticeDetails, NoticeHeading, NoticeLook, NoticeOpening, NoticeRow, Presentations,
    WindowAction,
};
use gpui::{
    div, AnyElement, App, Div, Entity, FocusHandle, IntoElement, ParentElement, SharedString,
    Styled, Window,
};

use crate::{queue_row::row_line, MoveFailureNotice, QueueRow};

/// A transfer that stopped.
pub enum FailedTransfer {
    /// A pin or a move to this computer that failed with `error`, and what Retry does.
    Download { operation: BridgeDownloadOp, error: BridgeError, retry: WindowAction },
    /// A pin that waits for `original` on the computer that keeps the library, and what Retry
    /// does.
    PinWaiting { operation: BridgeDownloadOp, original: BridgeAwaitedOriginal, retry: WindowAction },
    /// An upload of `release` that waits for the file `missing`, whose original is gone, and
    /// what Restore source file does.
    UploadWaiting { release: BridgeInspectedRelease, missing: String, restore: WindowAction },
    /// A move of `release` to the library's home that failed.
    MoveFailed { release: BridgeInspectedRelease, failure: BridgeMoveFailure },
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
    /// Where the library is kept.
    pub home: Entity<LibraryHome>,
    /// What the row's cancel button does, and the notice's Cancel upload.
    pub on_cancel: WindowAction,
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
        let (icon, title, files, id) = match &self.transfer {
            FailedTransfer::Download { operation: op, .. } => {
                let icon = match op.kind {
                    BridgeDownloadKind::Pin => "keep.svg",
                    BridgeDownloadKind::MoveToThisDevice => "folder.svg",
                };
                let title = op.title_text(strings).into_owned();
                (icon, title, op.detail_text(strings), "storage-failed-download")
            }
            FailedTransfer::PinWaiting { operation: op, .. } => {
                let title = op.title_text(strings).into_owned();
                ("keep.svg", title, op.detail_text(strings), "storage-waiting-pin")
            }
            FailedTransfer::UploadWaiting { release, .. } => {
                let files =
                    queued_files_text(release.file_count, release.total_size, None, strings);
                ("arrow_upward.svg", release.title.clone(), files, "storage-waiting-upload")
            }
            FailedTransfer::MoveFailed { release, .. } => {
                let files =
                    queued_files_text(release.file_count, release.total_size, None, strings);
                ("arrow_upward.svg", release.title.clone(), files, "storage-failed-move")
            }
        };
        let heading = div()
            .flex()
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
        let below = Some(self.notice(id, theme, entity, cx));
        let row = QueueRow { icon, content: vec![heading], queued: None, cancel, below }
            .element(theme, cx);
        div().w_full().child(row).child(GpuiDivider::horizontal().element(theme, window))
    }

    /// The notice of the failed download, the waiting pin, the waiting upload or the failed move.
    fn notice(
        &self,
        id: &'static str,
        theme: GpuiTheme,
        entity: &Entity<Strings>,
        cx: &App,
    ) -> AnyElement {
        let strings = entity.read(cx);
        let look: fn(NoticeRow) -> NoticeLook = NoticeLook::Quiet;
        let button = |label: std::borrow::Cow<'static, str>, press: WindowAction| {
            let control = Control::new(
                SharedString::from(format!("{id}-action")),
                label.into_owned(),
                &self.focus.action,
            );
            NoticeAction::new(control, move |window, cx| press(window, cx))
        };
        let (title, advice, tone, buttons, action, error) = match &self.transfer {
            FailedTransfer::Download { operation: op, error, retry: press } => {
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
                    button(retry, press.clone()),
                    error.display_error(strings),
                )
            }
            FailedTransfer::PinWaiting { original, retry: press, .. } => (
                StorageWords::waiting_to_pin(strings),
                Some(original.text(strings).into()),
                StatusTone::Warning,
                NoticeButtons::Inline,
                button(text!(strings, Localizable, "Retry"), press.clone()),
                None,
            ),
            FailedTransfer::UploadWaiting { missing, restore: press, .. } => {
                let restore = text!(strings, Localizable, "Restore source file…");
                (
                    text!(strings, Localizable, "Waiting for a file"),
                    Some(absence(missing, strings)),
                    StatusTone::Warning,
                    NoticeButtons::Below,
                    button(restore, press.clone()),
                    None,
                )
            }
            FailedTransfer::MoveFailed { failure, .. } => {
                let notice = MoveFailureNotice {
                    id,
                    failure,
                    home: self.home.read(cx),
                    cancel: &self.focus.action,
                    details: &self.focus.details,
                    on_cancel: self.on_cancel.clone(),
                    presentations: &self.presentations,
                };
                return notice
                    .notice(look, entity, cx)
                    .element(theme, strings, cx)
                    .into_any_element();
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
            look(NoticeRow { buttons, dismiss: None }),
        );
        notice.action = Some(action);
        notice.details = details;
        notice.element(theme, strings, cx).into_any_element()
    }
}

/// What the waiting upload's notice and its sheet say of the file `missing`.
pub(crate) fn absence(missing: &str, strings: &Strings) -> SharedString {
    text!(strings, Localizable, "%@ is no longer where you imported it from.", missing)
        .into_owned()
        .into()
}

/// The Details of a notice titled `title` over `advice`, when `error` says more than they do.
pub fn notice_details(
    error: DisplayError,
    title: SharedString,
    advice: Option<SharedString>,
    focus: &FocusHandle,
    presentations: &Entity<Presentations>,
    strings: &Entity<Strings>,
) -> Option<NoticeDetails> {
    let open = error_details_opener(&error, title, advice, presentations.downgrade(), strings)?;
    Some(NoticeDetails {
        opening: NoticeOpening::Button,
        focus: focus.clone(),
        tab_stop: true,
        open,
    })
}
