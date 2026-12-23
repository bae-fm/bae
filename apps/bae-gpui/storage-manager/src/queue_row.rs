use std::{
    rc::Rc,
    time::{Duration, SystemTime},
};

use bae_gpui_bae_kit::{
    bridge_words::{percent_points, queued_files_text, OutputWords, StatusTone},
    strings::Strings,
    text,
    text_direction::TextDirection,
    theme::{
        GpuiTheme, GpuiThemeColor, GpuiThemeIcon, GpuiThemeTextStyle, GpuiWindowTheme, ThemeSpace,
    },
    BridgeOutputKind, BridgeOutputOp, BridgeOutputState,
};
use bae_gpui_bae_kit_store::{LatestSource, ValueFollowing};
use bae_gpui_bae_kit_views::{
    control::{help_tip, symbol, Control},
    shot_elements::{shot_painted_text, shot_text},
    view_work_counter::ViewWorkCounter,
    ButtonAction, GpuiItem, StatusChip, TickingLabel, WindowAction,
};
use bae_gpui_components::{GpuiIconButton, IconButtonLook};
use gpui::{
    div, prelude::FluentBuilder, AnyElement, App, AppContext, Context, Div, ElementId, Entity,
    FocusHandle, InteractiveElement, IntoElement, ParentElement, Render, SharedString,
    StatefulInteractiveElement, Styled, TextAlign, Window,
};

/// The layout shared by the download, export and failed rows of the inspector: the content with
/// its enqueue time and cancel button, then what sits under the row.
pub struct QueueRow {
    /// The row's symbol, which a screen reader skips.
    pub icon: &'static str,
    pub content: Vec<AnyElement>,
    /// When the entry was queued, in words.
    pub queued: Option<SharedString>,
    pub cancel: Option<AnyElement>,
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
            icon_size: GpuiThemeIcon::SMALL,
            help: None,
            look: IconButtonLook::Small,
            theme,
        }
        .element(ButtonAction::Press, move |window, cx| cancel(window, cx), cx);
        // The button reaches past its line, so the glyph sits at the row's edge and the line
        // stays as high as its words.
        div().my(-ThemeSpace::LINE).mx(-ThemeSpace::ROW).child(button).into_any_element()
    }

    pub fn element(self, theme: GpuiTheme, direction: TextDirection, cx: &App) -> Div {
        let icon = symbol(
            self.icon,
            GpuiThemeIcon::LARGE.symbol_size(),
            theme.color(GpuiThemeColor::TEXT_SECONDARY),
        );
        let queued = self.queued.map(|queued| {
            GpuiThemeTextStyle::FINE.styled_div(true).flex_none().child(shot_text(queued, cx))
        });
        let trail = (queued.is_some() || self.cancel.is_some()).then(|| {
            direction
                .row(div())
                .items_center()
                .gap(ThemeSpace::RELATED)
                .children(queued)
                .children(self.cancel)
                .into_any_element()
        });
        let content =
            div().w_full().min_w_0().flex().flex_col().gap(ThemeSpace::LINE).children(self.content);
        let item = GpuiItem {
            lead: Some(icon.into_any_element()),
            trail,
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
/// its state and a cancel button.
pub struct OutputRow<'a> {
    pub op: &'a BridgeOutputOp,
    /// The moment the row words its queued time against.
    pub now: SystemTime,
    /// The label of the percent the export has reached, while it runs.
    pub percent: Option<Entity<ExportPercentLabel>>,
    pub cancel_focus: FocusHandle,
    pub on_cancel: WindowAction,
}

impl OutputRow<'_> {
    pub fn element(self, theme: GpuiTheme, strings: &Strings, cx: &App) -> Div {
        let op = self.op;
        let direction = TextDirection::translated(strings);
        let preset = match &op.kind {
            BridgeOutputKind::Save { preset_name } => Some(preset_name.as_str()),
            BridgeOutputKind::Export => None,
        };
        let files = queued_files_text(op.file_count, op.total_size, preset, strings);
        let content = vec![
            row_line(op.title_text(strings).into_owned(), cx).into_any_element(),
            GpuiThemeTextStyle::DETAIL
                .styled_div(true)
                .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY))
                .child(row_line(files, cx))
                .into_any_element(),
            self.state(theme, direction, strings, cx),
        ];
        let queued_at = SystemTime::UNIX_EPOCH
            + Duration::from_millis(u64::try_from(op.created_at).unwrap_or_default());
        QueueRow {
            icon: "ios_share.svg",
            content,
            queued: Some(strings.relative_time(queued_at, self.now).into()),
            cancel: Some(QueueRow::cancel_button(
                "storage-cancel-output",
                text!(strings, Localizable, "Cancel this export").into_owned().into(),
                &self.cancel_focus,
                theme,
                self.on_cancel,
                cx,
            )),
            below: None,
        }
        .element(theme, direction, cx)
    }

    /// The chip of the entry's state, with the percent beside it while it runs.
    fn state(
        &self,
        theme: GpuiTheme,
        direction: TextDirection,
        strings: &Strings,
        cx: &App,
    ) -> AnyElement {
        let save = matches!(self.op.kind, BridgeOutputKind::Save { .. });
        let (label, tone, icon) = match &self.op.state {
            BridgeOutputState::Queued => (
                if save {
                    text!(strings, Localizable, "Queued to save")
                } else {
                    text!(strings, Localizable, "Queued to export")
                },
                StatusTone::Neutral,
                "schedule.svg",
            ),
            BridgeOutputState::Active => {
                if save {
                    (text!(strings, Localizable, "Saving"), StatusTone::Accent, "download.svg")
                } else {
                    (text!(strings, Localizable, "Exporting"), StatusTone::Accent, "ios_share.svg")
                }
            }
            BridgeOutputState::Failed { .. } => {
                (text!(strings, Localizable, "Failed"), StatusTone::Danger, "error.svg")
            }
        };
        let chip =
            StatusChip { label: label.into_owned().into(), tone, icon: Some(icon), solid: false }
                .element(theme, strings, cx);
        let chip = div().flex_none().child(chip);
        let chip = match &self.op.state {
            BridgeOutputState::Failed { error } => chip
                .id("storage-output-failure")
                .tooltip(help_tip(error.clone().into(), theme))
                .into_any_element(),
            BridgeOutputState::Queued | BridgeOutputState::Active => chip.into_any_element(),
        };
        direction
            .row(div())
            .items_center()
            .gap(ThemeSpace::INLINE)
            .child(chip)
            .when_some(self.percent.clone(), |row, percent| row.child(percent))
            .into_any_element()
    }
}

/// The percent an export has reached, which its stream hands this label alone.
pub struct ExportPercentLabel {
    label: Entity<TickingLabel>,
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
        let style = GpuiThemeTextStyle::DETAIL;
        let widest = percent_points(Some(100), strings.read(cx));
        let color = theme.read(cx).theme().color(GpuiThemeColor::TEXT_SECONDARY);
        let label = cx.new(|_| {
            TickingLabel::new(
                widest.into(),
                style.tabular_font(),
                style.size,
                style.line_height.expect("detail line height"),
                color.into(),
                TextAlign::Left,
                move |bug| report_bug(bug),
            )
        });
        let view = cx.weak_entity();
        let words_strings = strings.clone();
        let (current, following) = source.follow(move |value, cx| {
            let words =
                percent_points(value.map(|&value| u64::from(value)), words_strings.read(cx));
            // A released label is no longer on screen.
            drop(view.update(cx, |view, cx| view.show(words.into(), cx)));
        });
        let mut view = Self { label, words: SharedString::default(), _following: following };
        let words = percent_points(current.map(u64::from), strings.read(cx));
        view.show(words.into(), cx);
        view
    }

    fn show(&mut self, words: SharedString, cx: &mut Context<Self>) {
        if self.words != words {
            self.words = words.clone();
            cx.notify();
        }
        self.label.update(cx, |label, cx| label.show(words, cx));
    }
}

impl Render for ExportPercentLabel {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        shot_painted_text(self.label.clone(), self.words.clone(), cx)
    }
}
