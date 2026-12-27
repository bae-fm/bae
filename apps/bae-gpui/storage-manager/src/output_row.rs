use std::{
    rc::Rc,
    time::{Duration, SystemTime},
};

use bae_gpui_bae_kit::{
    bridge_words::{percent_points, queued_files_text, LocalizedFailure, OutputWords, StatusTone},
    strings::Strings,
    text,
    text_direction::TextDirection,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, GpuiWindowTheme, ThemeSpace},
    BridgeError, BridgeOutputKind, BridgeOutputOp, BridgeOutputState,
};
use bae_gpui_bae_kit::{diagnostics::AppBug, unless_released::UpdateUnlessReleased};
use bae_gpui_bae_kit_store::{LatestSource, ValueFollowing};
use bae_gpui_bae_kit_views::{
    control::Control,
    shot_elements::{shown_painted_text, shown_text},
    view_work_counter::ViewWorkCounter,
    GpuiDivider, GpuiNotice, NoticeAction, NoticeButtons, NoticeHeading, NoticeLook, NoticeRow,
    Presentations, TickingLabel, WindowAction,
};
use gpui::{
    div, AnyElement, App, Context, Div, Entity, FocusHandle, IntoElement, ParentElement, Render,
    SharedString, Styled, Window,
};

use crate::{
    failed_transfer_row::notice_details, queue_row::row_line,
    transfer_readout::detail_ticking_label, QueueRow,
};

/// One export or save in the queue: album title, file count, size, the preset's name for a save,
/// its state in words and a cancel button, with a notice under a failed one.
pub struct GpuiOutputRow<'a> {
    pub op: &'a BridgeOutputOp,
    /// The moment the row words its queued time against.
    pub now: SystemTime,
    /// The label of the percent the export has reached, while it runs.
    pub percent: Option<Entity<ExportPercentLabel>>,
    pub cancel_focus: FocusHandle,
    /// The focus of a failure's Details.
    pub details_focus: FocusHandle,
    /// The focus of a failure's cancel button, which does what the row's does.
    pub failure_cancel_focus: FocusHandle,
    pub on_cancel: WindowAction,
    /// The window's stack, which Details opens its alert in.
    pub presentations: Entity<Presentations>,
}

impl GpuiOutputRow<'_> {
    pub fn element(
        self,
        theme: GpuiTheme,
        entity: &Entity<Strings>,
        window: &Window,
        cx: &App,
    ) -> Div {
        let strings = entity.read(cx);
        let op = self.op;
        let preset = match &op.kind {
            BridgeOutputKind::Save { preset_name } => Some(preset_name.as_str()),
            BridgeOutputKind::Export => None,
        };
        let files = queued_files_text(op.file_count, op.total_size, preset, strings);
        let secondary = |content: AnyElement| {
            GpuiThemeTextStyle::DETAIL
                .styled_div(true)
                .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY))
                .child(content)
                .into_any_element()
        };
        let mut content = vec![
            row_line(op.title_text(strings).into_owned(), cx).into_any_element(),
            secondary(row_line(files, cx).into_any_element()),
        ];
        content.extend(self.state_words(strings).map(|words| {
            let state = div()
                .flex()
                .items_center()
                .gap(ThemeSpace::INLINE)
                .child(shown_text(SharedString::from(words.into_owned()), cx))
                .children(self.percent.clone());
            secondary(state.into_any_element())
        }));
        let below = match &op.state {
            BridgeOutputState::Failed { error } => Some(self.failure(error, theme, entity, cx)),
            BridgeOutputState::Queued | BridgeOutputState::Active => None,
        };
        let offset = Duration::from_millis(op.created_at.unsigned_abs());
        let queued_at = if op.created_at < 0 {
            SystemTime::UNIX_EPOCH - offset
        } else {
            SystemTime::UNIX_EPOCH + offset
        };
        let cancel = QueueRow::cancel_button(
            "storage-cancel-output",
            text!(strings, Localizable, "Cancel this export").into_owned().into(),
            &self.cancel_focus,
            theme,
            self.on_cancel,
            cx,
        );
        let row = QueueRow {
            icon: "ios_share.svg",
            content,
            queued: Some(strings.abbreviated_relative_time(queued_at, self.now).into()),
            cancel,
            below,
        }
        .element(theme, cx);
        div().w_full().child(row).child(GpuiDivider::horizontal().element(theme, window))
    }

    /// What the entry waits to do or does; a failed one says so in its notice.
    fn state_words(&self, strings: &Strings) -> Option<std::borrow::Cow<'static, str>> {
        let save = matches!(self.op.kind, BridgeOutputKind::Save { .. });
        Some(match (&self.op.state, save) {
            (BridgeOutputState::Queued, false) => text!(strings, Localizable, "Queued to export"),
            (BridgeOutputState::Queued, true) => text!(strings, Localizable, "Queued to save"),
            (BridgeOutputState::Active, false) => text!(strings, Localizable, "Exporting"),
            (BridgeOutputState::Active, true) => text!(strings, Localizable, "Saving"),
            (BridgeOutputState::Failed { .. }, _) => return None,
        })
    }

    /// The notice of a failed entry, which stays in the queue until it is cancelled.
    fn failure(
        &self,
        error: &BridgeError,
        theme: GpuiTheme,
        entity: &Entity<Strings>,
        cx: &App,
    ) -> AnyElement {
        let strings = entity.read(cx);
        let title: SharedString = text!(strings, Localizable, "Export failed").into_owned().into();
        let advice: SharedString =
            text!(strings, Core, "ui.storage.export_retry").into_owned().into();
        let details = error.display_error(strings).and_then(|error| {
            notice_details(
                error,
                title.clone(),
                Some(advice.clone()),
                &self.details_focus,
                &self.presentations,
                entity,
            )
        });
        let cancel = Control::new(
            "storage-output-notice-cancel",
            text!(strings, Localizable, "Cancel this export").into_owned(),
            &self.failure_cancel_focus,
        );
        let press = self.on_cancel.clone();
        let mut notice = GpuiNotice::new(
            "storage-output-notice",
            NoticeHeading::Titled { title, advice: Some(advice), listed: Vec::new() },
            StatusTone::Danger,
            NoticeLook::Quiet(NoticeRow { buttons: NoticeButtons::Below, dismiss: None }),
        );
        notice.action = Some(NoticeAction::new(cancel, move |window, cx| press(window, cx)));
        notice.details = details;
        notice.element(theme, strings, cx).into_any_element()
    }
}

/// The percent an export has reached, which its stream hands this label alone.
pub struct ExportPercentLabel {
    theme: Entity<GpuiWindowTheme>,
    strings: Entity<Strings>,
    report_bug: Rc<dyn Fn(AppBug)>,
    /// Made again with each language and theme, which change what it can show.
    label: Entity<TickingLabel>,
    percent: Option<u8>,
    words: SharedString,
    _following: ValueFollowing<u8>,
}

impl ExportPercentLabel {
    pub fn new(
        source: &LatestSource<u8>,
        theme: Entity<GpuiWindowTheme>,
        strings: Entity<Strings>,
        report_bug: Rc<dyn Fn(AppBug)>,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe(&theme, |view, _, cx| view.restyle(cx)).detach();
        cx.observe(&strings, |view, _, cx| view.restyle(cx)).detach();
        let label = Self::label(&theme, &strings, &report_bug, cx);
        let view = cx.weak_entity();
        let (current, following) = source.follow(move |value, cx| {
            // A released label is no longer on screen.
            view.update_unless_released(cx, |view, cx| view.show(value.copied(), cx));
        });
        let mut view = Self {
            theme,
            strings,
            report_bug,
            label,
            percent: current,
            words: SharedString::default(),
            _following: following,
        };
        view.word(cx);
        view
    }

    fn label(
        theme: &Entity<GpuiWindowTheme>,
        strings: &Entity<Strings>,
        report_bug: &Rc<dyn Fn(AppBug)>,
        cx: &mut App,
    ) -> Entity<TickingLabel> {
        let widest = percent_points(Some(100), strings.read(cx));
        let align = TextDirection::translated(strings.read(cx)).text_start();
        detail_ticking_label(widest, align, theme, report_bug, cx)
    }

    fn show(&mut self, percent: Option<u8>, cx: &mut Context<Self>) {
        self.percent = percent;
        self.word(cx);
    }

    fn word(&mut self, cx: &mut Context<Self>) {
        let words: SharedString =
            percent_points(self.percent.map(u64::from), self.strings.read(cx)).into();
        if self.words != words {
            self.words = words.clone();
            cx.notify();
        }
        self.label.update(cx, |label, cx| label.show(words, cx));
    }

    fn restyle(&mut self, cx: &mut Context<Self>) {
        self.label = Self::label(&self.theme, &self.strings, &self.report_bug, cx);
        self.word(cx);
        cx.notify();
    }
}

impl Render for ExportPercentLabel {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        shown_painted_text(self.label.clone(), self.words.clone(), cx)
    }
}
