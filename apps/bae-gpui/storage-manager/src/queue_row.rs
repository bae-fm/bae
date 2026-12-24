use std::{
    rc::Rc,
    time::{Duration, SystemTime},
};

use bae_gpui_bae_kit::{
    bridge_words::{percent_points, queued_files_text, DisplayError, OutputWords, StatusTone},
    strings::Strings,
    text,
    text_direction::TextDirection,
    theme::{
        GpuiTheme, GpuiThemeColor, GpuiThemeIcon, GpuiThemeTextStyle, GpuiWindowTheme, ThemeSize,
        ThemeSpace,
    },
    BridgeOutputKind, BridgeOutputOp, BridgeOutputState,
};
use bae_gpui_bae_kit_store::{LatestSource, ValueFollowing};
use bae_gpui_bae_kit_views::{
    control::{symbol, Control},
    shot_elements::{shot_painted_text, shot_text},
    view_work_counter::ViewWorkCounter,
    ButtonAction, GpuiItem, GpuiNotice, NoticeAction, NoticeButtons, NoticeHeading, NoticeLook,
    NoticeRow, Presentations, TickingLabel, WindowAction,
};
use bae_gpui_components::{GpuiIconButton, IconButtonLook};
use gpui::{
    div, AnyElement, App, Context, Div, ElementId, Entity, FocusHandle, FontWeight, IntoElement,
    ParentElement, Render, SharedString, Styled, TextAlign, Window,
};

use crate::{failed_transfer_row::notice_details, transfer_readout::detail_ticking_label};

/// The layout shared by the download, export and failed rows of the inspector: the content with
/// its enqueue time and cancel button, then what sits under the row.
pub struct QueueRow {
    /// The row's symbol, which a screen reader skips.
    pub icon: &'static str,
    pub content: Vec<AnyElement>,
    /// When the entry was queued, in words.
    pub queued: Option<SharedString>,
    pub cancel: AnyElement,
    /// What sits under the row at its edge, such as a failure's notice.
    pub below: Option<AnyElement>,
}

impl QueueRow {
    /// The round cross button that cancels a row's entry or closes a file's details, named for
    /// what it does.
    pub fn cancel_button(
        id: impl Into<ElementId>,
        label: SharedString,
        focus: &FocusHandle,
        theme: GpuiTheme,
        cancel: WindowAction,
        cx: &App,
    ) -> AnyElement {
        let button = GpuiIconButton {
            control: Control::new(id, label, focus),
            icon: "cancel.svg",
            icon_size: GpuiThemeIcon::MEDIUM,
            help: None,
            value: None,
            look: IconButtonLook::Small,
            theme,
        }
        .element(ButtonAction::Press, move |window, cx| cancel(window, cx), cx);
        // The button reaches past its line, so the glyph sits at the row's edge and the line
        // stays as high as its words.
        div().my(-ThemeSpace::LINE).mx(-ThemeSpace::ROW).child(button).into_any_element()
    }

    pub fn element(self, theme: GpuiTheme, direction: TextDirection, cx: &App) -> Div {
        let lead = GpuiThemeIcon { size: ThemeSize::LEAD, weight: FontWeight::NORMAL };
        let icon =
            symbol(self.icon, lead.symbol_size(), theme.color(GpuiThemeColor::TEXT_SECONDARY));
        let queued = self.queued.map(|queued| {
            GpuiThemeTextStyle::FINE.styled_div(true).flex_none().child(shot_text(queued, cx))
        });
        let trail = direction
            .row(div())
            .items_center()
            .gap(ThemeSpace::RELATED)
            .children(queued)
            .child(self.cancel)
            .into_any_element();
        let content =
            div().w_full().min_w_0().flex().flex_col().gap(ThemeSpace::LINE).children(self.content);
        let item = GpuiItem {
            lead: Some(icon.into_any_element()),
            trail: Some(trail),
            ..GpuiItem::new(content.into_any_element())
        }
        .element(theme, direction);
        div()
            .w_full()
            .flex()
            .flex_col()
            .gap(ThemeSpace::COMPACT)
            .px(ThemeSpace::EDGE)
            .py(ThemeSpace::RELATED)
            .child(item)
            .children(self.below)
    }
}

/// One line of a queue row's words, cut at its end.
pub(crate) fn row_line(words: impl Into<SharedString>, cx: &App) -> Div {
    div()
        .w_full()
        .min_w_0()
        .overflow_hidden()
        .whitespace_nowrap()
        .text_ellipsis()
        .child(shot_text(words.into(), cx))
}

/// One export or save in the queue: album title, file count, size, the preset's name for a save,
/// its state in words and a cancel button, with a notice under a failed one.
pub struct OutputRow<'a> {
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

impl OutputRow<'_> {
    pub fn element(self, theme: GpuiTheme, entity: &Entity<Strings>, cx: &App) -> Div {
        let strings = entity.read(cx);
        let op = self.op;
        let direction = TextDirection::translated(strings);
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
            let state = direction
                .row(div())
                .items_center()
                .gap(ThemeSpace::INLINE)
                .child(shot_text(SharedString::from(words.into_owned()), cx))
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
        QueueRow {
            icon: "ios_share.svg",
            content,
            queued: Some(strings.relative_time(queued_at, self.now).into()),
            cancel,
            below,
        }
        .element(theme, direction, cx)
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
        error: &str,
        theme: GpuiTheme,
        entity: &Entity<Strings>,
        cx: &App,
    ) -> AnyElement {
        let strings = entity.read(cx);
        let title: SharedString = text!(strings, Localizable, "Export failed").into_owned().into();
        let advice: SharedString =
            text!(strings, Core, "ui.gpui.storage.export_retry").into_owned().into();
        let details = notice_details(
            DisplayError::new(error.to_owned()),
            title.clone(),
            Some(advice.clone()),
            &self.details_focus,
            &self.presentations,
            entity,
        );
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
    report_bug: Rc<dyn Fn(&str)>,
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
        report_bug: Rc<dyn Fn(&str)>,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe(&theme, |view, _, cx| view.restyle(cx)).detach();
        cx.observe(&strings, |view, _, cx| view.restyle(cx)).detach();
        let label = Self::label(&theme, &strings, &report_bug, cx);
        let view = cx.weak_entity();
        let (current, following) = source.follow(move |value, cx| {
            // A released label is no longer on screen.
            drop(view.update(cx, |view, cx| view.show(value.copied(), cx)));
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
        report_bug: &Rc<dyn Fn(&str)>,
        cx: &mut App,
    ) -> Entity<TickingLabel> {
        let widest = percent_points(Some(100), strings.read(cx));
        detail_ticking_label(widest, TextAlign::Left, theme, report_bug, cx)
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
        shot_painted_text(self.label.clone(), self.words.clone(), cx)
    }
}
