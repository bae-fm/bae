//! One cell of a release's row in the Storage Manager's table.

use bae_gpui_bae_kit::{
    bridge_words::{BridgeText, PressingText, ShownFileSize},
    strings::Strings,
    text,
    text_direction::TextDirection,
    theme::{GpuiThemeColor, GpuiThemeTextStyle, ThemeSpace},
    BridgeStorageRow,
};
use bae_gpui_bae_kit_services::{DeviceTimeZone, ImageCore, ImageStore};
use bae_gpui_bae_kit_views::{shot_elements::shot_text, view_work_counter::ViewWorkCounter};
use bae_gpui_components::line_width;
use gpui::{
    div, AnyElement, AnyView, App, AppContext, Context, Entity, InteractiveElement, IntoElement,
    ParentElement, Pixels, Render, Role, SharedString, StatefulInteractiveElement, StyleRefinement,
    Styled, Subscription, Window,
};

use crate::{
    GpuiReleaseCell, GpuiStorageChip, StorageChipParts, StorageChipRelease, StorageTableColumn,
};

/// What a cell draws with. Its chip follows the chip's stores, and `zone` is the device's, in
/// which the date a release was added reads, `None` when it could not be read.
pub struct StorageCellParts<H: ImageCore> {
    images: ImageStore<H>,
    chips: StorageChipParts,
    zone: Entity<DeviceTimeZone>,
}

// A derived `Clone` would ask the core to be `Clone` too.
impl<H: ImageCore> Clone for StorageCellParts<H> {
    fn clone(&self) -> Self {
        let (images, chips) = (self.images.clone(), self.chips.clone());
        Self { images, chips, zone: self.zone.clone() }
    }
}

impl<H: ImageCore> StorageCellParts<H> {
    pub fn new(
        images: ImageStore<H>,
        chips: StorageChipParts,
        zone: Entity<DeviceTimeZone>,
    ) -> Self {
        Self { images, chips, zone }
    }
}

/// One column of one release's row: the cover and title, the artist, the media, the storage,
/// or one of the numbers. The table's cell has the side padding.
pub struct GpuiStorageCell<H: ImageCore> {
    column: StorageTableColumn,
    parts: StorageCellParts<H>,
    row: BridgeStorageRow,
    /// The storage column's chip, which follows the release's transfers.
    chip: Option<Entity<GpuiStorageChip>>,
    _subscriptions: [Subscription; 2],
    /// The date added follows the device's zone.
    _zone: Option<Subscription>,
}

impl<H: ImageCore> GpuiStorageCell<H> {
    pub fn new(
        column: StorageTableColumn,
        row: BridgeStorageRow,
        parts: StorageCellParts<H>,
        cx: &mut Context<Self>,
    ) -> Self {
        let chip = (column == StorageTableColumn::Storage).then(|| {
            let chips = parts.chips.clone();
            cx.new(|cx| GpuiStorageChip::new(chips, cx))
        });
        let language = cx.observe(&parts.chips.strings, |_, _, cx| cx.notify());
        let appearance = cx.observe(&parts.chips.theme, |_, _, cx| cx.notify());
        let zone = (column == StorageTableColumn::DateAdded)
            .then(|| cx.observe(&parts.zone, |_, _, cx| cx.notify()));
        let subscriptions = [language, appearance];
        let cell = Self { column, parts, row, chip, _subscriptions: subscriptions, _zone: zone };
        cell.bind_chip(cx);
        cell
    }

    /// Show `row`, another release's included.
    pub fn bind(&mut self, row: &BridgeStorageRow, cx: &mut Context<Self>) {
        if self.row == *row {
            return;
        }
        self.row = row.clone();
        self.bind_chip(cx);
        cx.notify();
    }

    fn bind_chip(&self, cx: &mut Context<Self>) {
        if let Some(chip) = &self.chip {
            let release = StorageChipRelease {
                release_id: &self.row.release.id,
                status: &self.row.status,
                long: false,
            };
            chip.update(cx, |chip, cx| chip.bind(release, cx));
        }
    }
}

impl<H: ImageCore> GpuiStorageCell<H> {
    /// How wide what the cell shows is on one line, without the table cell's side padding.
    pub fn content_width(&self, window: &Window, cx: &App) -> Pixels {
        if let Some(chip) = &self.chip {
            return chip.read(cx).content_width(window, cx);
        }
        let strings = self.parts.chips.strings.read(cx);
        let style = GpuiThemeTextStyle::BODY;
        let font = style.font_for(strings.locales().translation());
        match self.column {
            StorageTableColumn::Release => {
                let title = self.row.album.title.clone().into();
                let title = line_width(title, font, style.size, window);
                GpuiReleaseCell::COVER + ThemeSpace::RELATED + title
            }
            _ => {
                let font = if self.tabular() { style.tabular_font() } else { font };
                line_width(self.words(strings, cx), font, style.size, window)
            }
        }
    }

    /// Whether the column's values are set in figures of one width.
    fn tabular(&self) -> bool {
        self.column.numeric() || self.column == StorageTableColumn::DateAdded
    }

    /// The text of a column that shows one line of it: every column but the release's and the
    /// storage's.
    fn words(&self, strings: &Strings, cx: &App) -> SharedString {
        let release = &self.row.release;
        match self.column {
            StorageTableColumn::Artist => self.row.album.artist_line.text(strings).into(),
            StorageTableColumn::Media if release.media.is_empty() => "\u{2014}".into(),
            StorageTableColumn::Media => PressingText::line(&release.media_terms, strings).into(),
            StorageTableColumn::Files => strings.integer(release.file_count.into()).into(),
            StorageTableColumn::Size => ShownFileSize::new(release.total_size).text(strings).into(),
            StorageTableColumn::DateAdded => {
                let zone = self.parts.zone.read(cx).snapshot();
                let zone = zone.as_ref();
                match zone.and_then(|zone| strings.calendar_date(self.row.date_added, zone)) {
                    Some(date) => date.into(),
                    None => text!(strings, Core, "core.error.category.internal").into(),
                }
            }
            StorageTableColumn::Release | StorageTableColumn::Storage => {
                unreachable!("the release and storage columns are drawn apart")
            }
        }
    }
}

impl<H: ImageCore> Render for GpuiStorageCell<H> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        if let Some(chip) = &self.chip {
            return AnyView::from(chip.clone())
                .cached(StyleRefinement::default().size_full())
                .into_any_element();
        }
        let theme = self.parts.chips.theme.read(cx).theme();
        let release = &self.row.release;
        if self.column == StorageTableColumn::Release {
            let cell = GpuiReleaseCell {
                title: self.row.album.title.clone().into(),
                cover: release.cover.as_ref(),
            };
            let images = &self.parts.images;
            return centered(
                self.parts
                    .chips
                    .strings
                    .update(cx, |strings, cx| cell.element(images, strings, theme, window, cx)),
            );
        }
        let strings = self.parts.chips.strings.read(cx);
        let words = self.words(strings, cx);
        let style = GpuiThemeTextStyle::BODY;
        let line = style
            .styled_div(true)
            .id("storage-cell")
            .role(Role::Label)
            .aria_value(words.clone())
            .min_w_0()
            .whitespace_nowrap()
            .overflow_hidden()
            .text_ellipsis()
            .text_color(theme.color(GpuiThemeColor::TEXT_PRIMARY));
        let line = if self.tabular() { line.font(style.tabular_font()) } else { line };
        let row = TextDirection::translated(strings).row(div()).w_full();
        let row = if self.column.numeric() { row.justify_end() } else { row };
        centered(row.child(line.child(shot_text(words, cx))).into_any_element())
    }
}

/// `content` in the middle of the cell's height.
fn centered(content: AnyElement) -> AnyElement {
    div().h_full().w_full().min_w_0().flex().items_center().child(content).into_any_element()
}
