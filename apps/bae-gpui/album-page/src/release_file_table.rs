//! A release's files in a table whose headings sort them.

use std::{ops::Range, rc::Rc};

use bae_gpui_bae_kit::unless_released::UpdateUnlessReleased;
use bae_gpui_bae_kit::{
    bridge_words::{BridgeText, ShownFileSize},
    strings::Strings,
    text,
    text_direction::TextDirection,
    theme::{
        GpuiTheme, GpuiThemeColor, GpuiThemeIcon, GpuiThemeTextStyle, GpuiWindowTheme, ThemeRadius,
        ThemeSpace,
    },
    BridgeFile, BridgeReleaseFileColumn, BridgeReleaseFileOrder,
};
use bae_gpui_bae_kit_views::{
    control::{symbol, Control, OnReturn},
    shot_elements::shown_text,
    view_work_counter::ViewWorkCounter,
};
use bae_gpui_components::LineCut;
use gpui::{
    div, prelude::FluentBuilder, px, uniform_list, AnyElement, App, Context, Div, Entity,
    FocusHandle, InteractiveElement, IntoElement, ParentElement, Pixels, Render, Role,
    SharedString, StatefulInteractiveElement, Styled, Subscription, TextOverflow,
    UniformListScrollHandle, Window,
};

/// What a press on a heading asks for: the files in this order.
pub type ReadInOrder = Rc<dyn Fn(BridgeReleaseFileOrder, &mut Window, &mut App)>;

const ROW_HEIGHT: Pixels = px(28.);

#[derive(Clone, Copy)]
enum Column {
    Name,
    Audio,
    Size,
    Kind,
}

impl Column {
    const ALL: [Self; 4] = [Self::Name, Self::Audio, Self::Size, Self::Kind];

    /// The sort core reads the files in for this column. Audio has none, as a file may have no
    /// audio.
    fn sort(self) -> Option<BridgeReleaseFileColumn> {
        match self {
            Self::Name => Some(BridgeReleaseFileColumn::Name),
            Self::Audio => None,
            Self::Size => Some(BridgeReleaseFileColumn::Size),
            Self::Kind => Some(BridgeReleaseFileColumn::Kind),
        }
    }

    fn title(self, strings: &Strings) -> SharedString {
        match self {
            Self::Name => text!(strings, Localizable, "Name"),
            Self::Audio => text!(strings, Core, "core.audio.label"),
            Self::Size => text!(strings, Localizable, "Size"),
            Self::Kind => text!(strings, Localizable, "Kind"),
        }
        .into_owned()
        .into()
    }

    /// The column's place in the row: the name takes what the others leave.
    fn place(self, cell: Div) -> Div {
        match self {
            Self::Name => cell.flex_1().min_w(px(200.)),
            Self::Audio => cell.flex_none().w(px(120.)),
            Self::Size => cell.flex_none().w(px(80.)),
            Self::Kind => cell.flex_none().w(px(130.)),
        }
    }
}

/// A release's files with their size and audio, in the order core read them in. A press on a
/// heading asks for the files sorted by it, and a second press reverses them.
pub struct GpuiReleaseFileTable {
    theme: Entity<GpuiWindowTheme>,
    strings: Entity<Strings>,
    files: Rc<[BridgeFile]>,
    /// The sort the headings mark. A press changes it at once, and the rows follow as core
    /// answers.
    order: BridgeReleaseFileOrder,
    read_in: ReadInOrder,
    name: FocusHandle,
    size: FocusHandle,
    kind: FocusHandle,
    scroll: UniformListScrollHandle,
    _subscriptions: [Subscription; 2],
}

impl GpuiReleaseFileTable {
    pub fn new(
        order: BridgeReleaseFileOrder,
        theme: Entity<GpuiWindowTheme>,
        strings: Entity<Strings>,
        read_in: ReadInOrder,
        cx: &mut Context<Self>,
    ) -> Self {
        let appearance = cx.observe(&theme, |_, _, cx| cx.notify());
        let language = cx.observe(&strings, |_, _, cx| cx.notify());
        Self {
            theme,
            strings,
            files: Rc::default(),
            order,
            read_in,
            name: cx.focus_handle(),
            size: cx.focus_handle(),
            kind: cx.focus_handle(),
            scroll: UniformListScrollHandle::new(),
            _subscriptions: [appearance, language],
        }
    }

    /// The sort the headings mark.
    pub fn order(&self) -> BridgeReleaseFileOrder {
        self.order
    }

    /// Show `files`, which core read in the order the headings mark.
    pub fn show(&mut self, files: Vec<BridgeFile>, cx: &mut Context<Self>) {
        self.files = files.into();
        cx.notify();
    }

    /// Mark the sort by `column`, and ask for the files in it.
    fn sort(
        &mut self,
        column: BridgeReleaseFileColumn,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let descending = self.order.column == column && !self.order.descending;
        self.order = BridgeReleaseFileOrder { column, descending };
        cx.notify();
        let (read_in, order) = (self.read_in.clone(), self.order);
        window.defer(cx, move |window, cx| read_in(order, window, cx));
    }

    fn heading(
        &self,
        column: Column,
        theme: GpuiTheme,
        strings: &Strings,
        cx: &Context<Self>,
    ) -> AnyElement {
        let title = column.title(strings);
        let direction = TextDirection::translated(strings);
        let mark = column.sort().filter(|&sort| sort == self.order.column).map(|_| {
            let path = match self.order.descending {
                true => "expand_more.svg",
                false => "expand_less.svg",
            };
            symbol(
                path,
                GpuiThemeIcon::BADGE.symbol_size(),
                theme.color(GpuiThemeColor::TEXT_SECONDARY),
            )
        });
        let cell = column.place(div()).h_full().flex().items_center().when(
            !matches!(column, Column::Name),
            |cell| {
                let cell = match direction.is_rtl() {
                    true => cell.border_r_1(),
                    false => cell.border_l_1(),
                };
                cell.border_color(theme.color(GpuiThemeColor::HAIRLINE))
            },
        );
        let words = direction
            .row(div())
            .size_full()
            .items_center()
            .gap(ThemeSpace::INLINE)
            .px(ThemeSpace::COMPACT)
            .whitespace_nowrap()
            .child(shown_text(title.clone(), cx))
            .children(mark);
        let Some(sort) = column.sort() else {
            return cell
                .child(words.id("release-files-audio").role(Role::ColumnHeader).aria_label(title))
                .into_any_element();
        };
        let (id, focus) = match column {
            Column::Name => ("release-files-name", &self.name),
            Column::Size => ("release-files-size", &self.size),
            Column::Audio | Column::Kind => ("release-files-kind", &self.kind),
        };
        let control = Control::new(id, title, focus);
        let view = control.element(words, Role::ColumnHeader, theme);
        let table = cx.weak_entity();
        let press = move |window: &mut Window, cx: &mut App| {
            // A released table is no longer on screen.
            table.update_unless_released(cx, |table, cx| table.sort(sort, window, cx));
        };
        cell.child(control.pressed_button(view, OnReturn::PassOn, press, cx)).into_any_element()
    }

    fn rows(
        &mut self,
        range: Range<usize>,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let theme = self.theme.read(cx).theme();
        let strings = self.strings.read(cx);
        let direction = TextDirection::translated(strings);
        range
            .map(|index| {
                let file = &self.files[index];
                let cells = Column::ALL.map(|column| {
                    let (words, style, color) = match column {
                        Column::Name => (
                            Some(SharedString::from(file.original_filename.clone())),
                            GpuiThemeTextStyle::BODY,
                            GpuiThemeColor::TEXT_PRIMARY,
                        ),
                        Column::Audio => (
                            file.audio_format.as_ref().map(|format| format.text(strings).into()),
                            GpuiThemeTextStyle::BODY,
                            GpuiThemeColor::TEXT_SECONDARY,
                        ),
                        Column::Size => (
                            Some(ShownFileSize::new(file.file_size).text(strings).into()),
                            GpuiThemeTextStyle::BODY,
                            GpuiThemeColor::TEXT_SECONDARY,
                        ),
                        Column::Kind => (
                            Some(SharedString::from(file.content_type.clone())),
                            GpuiThemeTextStyle::BODY,
                            GpuiThemeColor::TEXT_TERTIARY,
                        ),
                    };
                    let cell = column.place(div()).px(ThemeSpace::INLINE);
                    let Some(words) = words else { return cell.into_any_element() };
                    let cut = match column {
                        Column::Name => LineCut::FileName.overflow(),
                        Column::Audio | Column::Size | Column::Kind => {
                            TextOverflow::Truncate("…".into())
                        }
                    };
                    let mut text = style
                        .styled_div(true)
                        .id(("release-file-cell", column as usize))
                        .role(Role::Cell)
                        .aria_value(words.clone())
                        .w_full()
                        .whitespace_nowrap()
                        .overflow_hidden()
                        .text_overflow(cut)
                        .text_color(theme.color(color));
                    if matches!(column, Column::Size) {
                        text = text.font(style.tabular_font());
                    }
                    cell.child(text.child(shown_text(words, cx))).into_any_element()
                });
                let stripe = index % 2 == 1;
                direction
                    .row(div())
                    .id(("release-file", index))
                    .debug_selector(|| format!("release-file-{}", file.id))
                    .role(Role::Row)
                    .w_full()
                    .h(ROW_HEIGHT)
                    .items_center()
                    .rounded(ThemeRadius::CHIP)
                    .when(stripe, |row| row.bg(theme.color(GpuiThemeColor::HOVER)))
                    .children(cells)
                    .into_any_element()
            })
            .collect()
    }
}

impl Render for GpuiReleaseFileTable {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = self.theme.read(cx).theme();
        let strings = self.strings.read(cx);
        let headings = Column::ALL.map(|column| self.heading(column, theme, strings, cx));
        let header = TextDirection::translated(strings)
            .row(GpuiThemeTextStyle::DETAIL.styled_div(true))
            .flex_none()
            .h(ROW_HEIGHT)
            .border_b_1()
            .border_color(theme.color(GpuiThemeColor::HAIRLINE))
            .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY))
            .children(headings);
        let rows = uniform_list("release-files", self.files.len(), cx.processor(Self::rows))
            .track_scroll(&self.scroll)
            .flex_1()
            .min_h_0();
        div()
            .id("release-file-table")
            .debug_selector(|| "release-file-table".into())
            .role(Role::Table)
            .size_full()
            .flex()
            .flex_col()
            .px(ThemeSpace::FIELD_INSET)
            .overflow_hidden()
            .child(header)
            .child(rows)
    }
}
