//! One cell of a release's row in the Storage Manager's table.

use bae_gpui_bae_kit::{
    bridge_words::{BridgeText, PressingText, ShownFileSize},
    strings::DesktopTimeZone,
    text,
    text_direction::TextDirection,
    theme::{GpuiThemeColor, GpuiThemeTextStyle},
    BridgeStorageRow,
};
use bae_gpui_bae_kit_services::{ImageCore, ImageStore};
use bae_gpui_bae_kit_views::{shot_elements::shot_text, view_work_counter::ViewWorkCounter};
use gpui::{
    div, AnyElement, AnyView, AppContext, Context, Entity, InteractiveElement, IntoElement,
    ParentElement, Render, Role, SharedString, StatefulInteractiveElement, StyleRefinement, Styled,
    Subscription, Window,
};

use crate::{
    GpuiReleaseCell, GpuiStorageChip, StorageChipParts, StorageChipRelease, StorageTableColumn,
};

/// What a cell draws with. Its chip follows the chip's stores, and `zone` is the device's, in
/// which the date a release was added reads.
#[derive(Clone)]
pub struct StorageCellParts<H: ImageCore> {
    images: ImageStore<H>,
    chips: StorageChipParts,
    zone: DesktopTimeZone,
}

impl<H: ImageCore> StorageCellParts<H> {
    pub fn new(images: ImageStore<H>, chips: StorageChipParts, zone: DesktopTimeZone) -> Self {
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
        let cell = Self { column, parts, row, chip, _subscriptions: [language, appearance] };
        cell.bind_chip(cx);
        cell
    }

    /// Show `row`, another release's included.
    pub fn bind(&mut self, row: BridgeStorageRow, cx: &mut Context<Self>) {
        if self.row == row {
            return;
        }
        self.row = row;
        self.bind_chip(cx);
        cx.notify();
    }

    fn bind_chip(&self, cx: &mut Context<Self>) {
        if let Some(chip) = &self.chip {
            let release = StorageChipRelease {
                release_id: &self.row.release.id,
                upload: self.row.release.upload.as_ref(),
                status: &self.row.status,
                long: false,
            };
            chip.update(cx, |chip, cx| chip.bind(release, cx));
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
        let words: SharedString = match self.column {
            StorageTableColumn::Artist => self.row.album.artist_line.text(strings).into(),
            StorageTableColumn::Media if release.media.is_empty() => "\u{2014}".into(),
            StorageTableColumn::Media => PressingText::line(&release.media_terms, strings).into(),
            StorageTableColumn::Files => strings.integer(release.file_count.into()).into(),
            StorageTableColumn::Size => ShownFileSize::new(release.total_size).text(strings).into(),
            StorageTableColumn::DateAdded => {
                match strings.calendar_date(self.row.date_added, &self.parts.zone) {
                    Some(date) => date.into(),
                    None => text!(strings, Core, "core.error.category.internal").into(),
                }
            }
            StorageTableColumn::Release | StorageTableColumn::Storage => {
                unreachable!("the release and storage columns are drawn above")
            }
        };
        let style = GpuiThemeTextStyle::BODY;
        let tabular = self.column.numeric() || self.column == StorageTableColumn::DateAdded;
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
        let line = if tabular { line.font(style.tabular_font()) } else { line };
        let row = TextDirection::translated(strings).row(div()).w_full();
        let row = if self.column.numeric() { row.justify_end() } else { row };
        centered(row.child(line.child(shot_text(words, cx))).into_any_element())
    }
}

/// `content` in the middle of the cell's height.
fn centered(content: AnyElement) -> AnyElement {
    div().h_full().w_full().min_w_0().flex().items_center().child(content).into_any_element()
}
