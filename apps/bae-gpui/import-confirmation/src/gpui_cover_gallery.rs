//! The cover gallery: Change cover over each source's pictures in a section of its own, beside
//! the preview of the picture in view.

use std::{collections::HashMap, ops::Range, rc::Rc};

use bae_gpui_bae_kit::unless_released::UpdateUnlessReleased;
use bae_gpui_bae_kit::{
    bridge_words::DisplayError,
    text,
    text_direction::TextDirection,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, ThemeSpace},
    BridgeCoverChoice, BridgeCoverKey, BridgeCoverSelection, BridgePictureTurn,
};
use bae_gpui_bae_kit_services::{ImageCore, ImageStore, ImportAnswer};
use bae_gpui_bae_kit_views::{
    control::Control,
    shot_elements::{shown_text, unspoken},
    view_work_counter::ViewWorkCounter,
    ButtonAction, ButtonKind, ButtonSize, ButtonTone, FailureNotice, GpuiButton, GpuiDivider,
    GpuiSpinner, NoticeLook, NoticeRow, PresentationId, Presentations, WindowAction,
};
use bae_gpui_components::{Artwork, GpuiBalancedText, GpuiDiscogsDataNotice, GpuiModalHeader};
use bae_gpui_picture_gallery::{GpuiCoverLightbox, ShowPicture};
use bae_gpui_services::{
    cover_gallery_state::CoverGalleryState,
    gallery_content::{GalleryContent, GalleryPicture},
};
use gpui::{
    div, list, prelude::FluentBuilder, px, AnyElement, App, Bounds, Context, Div, ElementId,
    Entity, FocusHandle, InteractiveElement, IntoElement, KeyDownEvent, ListAlignment, ListOffset,
    ListState, ParentElement, Pixels, Point, Render, Role, SharedString,
    StatefulInteractiveElement, Styled, WeakEntity, Window,
};

mod sections;

use self::sections::Sections;
use crate::{
    cover_picker_state::CoverPickerState,
    gpui_cover_preview::{CoverPreviewFocus, CoverPreviewSource, CoverSteps, GpuiCoverPreview},
    gpui_cover_tile::GpuiCoverTile,
    CoverServices,
};

/// The width of the preview, which its padding and the hairline add to.
const PREVIEW: Pixels = px(400.);
/// How far past the view the list lays out rows.
const OVERDRAW: Pixels = px(136.);

/// What finds the release to link.
#[derive(Clone)]
pub struct FindRelease {
    pub find: WindowAction,
    /// True while no release can be asked for, as while a command runs on the form that would
    /// take it; none where one always can.
    pub held: Option<Entity<bool>>,
}

/// Stores the cover the person picks, and answers as core answers it.
pub type SaveCover = Rc<dyn Fn(BridgeCoverSelection, &mut Window, &mut App) -> ImportAnswer<()>>;

/// What the gallery's presses do.
pub struct CoverActions {
    pub save: SaveCover,
    /// Finds the release to link, where the owner can.
    pub find_release: Option<FindRelease>,
    pub done: WindowAction,
}

/// One row of the sections, which the list draws only while it is in view.
#[derive(Clone, PartialEq)]
enum Row {
    /// A section's heading. Once it reaches the top of the list, a second copy of it stays
    /// there over the section's pictures.
    Heading {
        section: usize,
    },
    Tiles {
        section: usize,
        tiles: Range<usize>,
        /// The pictures of the tiles. Rows are the same row only while they show the same
        /// pictures, so that each keeps its own focus through a regroup.
        pictures: Rc<[BridgeCoverKey]>,
        first: bool,
    },
    /// Discogs' data notice after a section's pictures.
    DiscogsDataNotice {
        section: usize,
    },
    /// A section that waits for its catalog's list.
    Waiting {
        section: usize,
    },
    Status(Status),
}

impl Row {
    /// Whether this row shows what `earlier` showed first, after the rows were grouped again.
    fn continues(&self, earlier: &Row) -> bool {
        match earlier {
            Row::Tiles { pictures, .. } => self.has_tile(&pictures[0]),
            _ => self == earlier,
        }
    }

    /// Whether this row has the tile of the picture `key` names.
    fn has_tile(&self, key: &BridgeCoverKey) -> bool {
        matches!(self, Row::Tiles { pictures, .. } if pictures.contains(key))
    }
}

/// What stands after the sections in place of a catalog's.
#[derive(Clone, Copy, PartialEq)]
enum Status {
    Unlinked,
    Failed,
    Fetching,
}

pub struct GpuiCoverGallery<H> {
    services: CoverServices<H>,
    /// Weak, as the stack keeps the sheet that draws the gallery.
    stack: WeakEntity<Presentations>,
    covers: Entity<CoverGalleryState>,
    picker: Entity<CoverPickerState>,
    actions: CoverActions,
    list: ListState,
    rows: Vec<Row>,
    /// Each row's focus, which the list knows too, so that it goes on drawing the row with the
    /// focused control after it scrolls out of view.
    row_focus: Vec<FocusHandle>,
    /// The width of the list of sections, which its rows of tiles fill.
    width: Pixels,
    /// The width of each picture that arrived, over its height.
    shapes: HashMap<BridgeCoverKey, f32>,
    tiles: HashMap<BridgeCoverKey, FocusHandle>,
    focus: FocusHandle,
    done_focus: FocusHandle,
    retry_focus: FocusHandle,
    find_focus: FocusHandle,
    read_retry_focus: FocusHandle,
    save_details_focus: FocusHandle,
    read_details_focus: FocusHandle,
    lookup_focus: FocusHandle,
    preview_focus: CoverPreviewFocus,
    /// The lightbox's sheet, while it is up.
    lightbox: Option<PresentationId>,
}

impl<H: ImageCore> GpuiCoverGallery<H> {
    /// The gallery of `covers`, whose saves `picker` runs. `stack` opens the alert with a
    /// failure's causes, and `list` holds the scroll of the sections.
    pub fn new(
        services: CoverServices<H>,
        stack: WeakEntity<Presentations>,
        covers: Entity<CoverGalleryState>,
        picker: Entity<CoverPickerState>,
        actions: CoverActions,
        list: ListState,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe(&covers, |_, _, cx| cx.notify()).detach();
        cx.observe(&picker, |_, _, cx| cx.notify()).detach();
        if let Some(held) = actions.find_release.as_ref().and_then(|find| find.held.as_ref()) {
            cx.observe(held, |_, _, cx| cx.notify()).detach();
        }
        cx.observe(services.lightbox.strings(), |_, _, cx| cx.notify()).detach();
        cx.observe(services.lightbox.theme(), |_, _, cx| cx.notify()).detach();
        Self {
            services,
            stack,
            covers,
            picker,
            actions,
            list,
            rows: Vec::new(),
            row_focus: Vec::new(),
            width: Pixels::ZERO,
            shapes: HashMap::new(),
            tiles: HashMap::new(),
            focus: cx.focus_handle(),
            done_focus: cx.focus_handle(),
            retry_focus: cx.focus_handle(),
            find_focus: cx.focus_handle(),
            read_retry_focus: cx.focus_handle(),
            save_details_focus: cx.focus_handle(),
            read_details_focus: cx.focus_handle(),
            lookup_focus: cx.focus_handle(),
            preview_focus: CoverPreviewFocus {
                view: cx.focus_handle(),
                previous: cx.focus_handle(),
                next: cx.focus_handle(),
                use_cover: cx.focus_handle(),
            },
            lightbox: None,
        }
    }

    /// The control that takes the keys when the gallery opens.
    pub fn focus_handle(&self) -> FocusHandle {
        self.focus.clone()
    }

    /// An empty list for the sections.
    pub fn sections_list() -> ListState {
        ListState::new(0, ListAlignment::Top, OVERDRAW)
    }

    fn theme(&self, cx: &App) -> GpuiTheme {
        self.services.lightbox.theme().read(cx).theme()
    }

    fn content<'a>(&self, cx: &'a App) -> Option<&'a GalleryContent> {
        self.covers.read(cx).content()
    }

    /// The selection Use as cover would save, none while the picture in view can't be saved.
    fn usable(&self, cx: &App) -> Option<BridgeCoverSelection> {
        if self.picker.read(cx).is_saving() {
            return None;
        }
        match &self.content(cx)?.shown.as_ref()?.picture.choice {
            BridgeCoverChoice::Cover => None,
            BridgeCoverChoice::Offered { selection } => Some(selection.clone()),
        }
    }

    fn use_cover(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(selection) = self.usable(cx) else { return };
        let save = self.actions.save.clone();
        let (ui, shown_in) = (self.services.ui.clone(), window.window_handle().window_id());
        self.picker.update(cx, |picker, cx| {
            picker.save(
                move |cx| save(selection, window, cx),
                move |failure, cx| {
                    ui.update(cx, |ui, cx| ui.show_error(shown_in, failure, None, cx));
                },
                cx,
            )
        });
    }

    /// Show the picture before or after the one in view, as core names it, unless a save runs.
    /// A tile that has the keyboard hands it to the new one's.
    fn step(&mut self, forward: bool, window: &mut Window, cx: &mut Context<Self>) {
        if self.picker.read(cx).is_saving() {
            return;
        }
        let Some(key) = self.covers.update(cx, |covers, cx| covers.step(forward, cx)) else {
            return;
        };
        if self.focused_tile(window).is_some() {
            // A click can run before the frame that draws a gallery that just arrived, so the
            // rows are grouped again to have the picture core named.
            self.regroup(window, cx);
            let focus = self.tile_focus(&key, cx);
            window.focus(&focus, cx);
            self.reveal(&key);
        }
    }

    /// The picture whose tile has the keyboard.
    fn focused_tile(&self, window: &Window) -> Option<BridgeCoverKey> {
        self.tiles.iter().find(|(_, focus)| focus.is_focused(window)).map(|(key, _)| key.clone())
    }

    fn tile_focus(&mut self, key: &BridgeCoverKey, cx: &mut Context<Self>) -> FocusHandle {
        self.tiles.entry(key.clone()).or_insert_with(|| cx.focus_handle()).clone()
    }

    /// Scroll the row of the picture `key` names into view, below the heading at the top.
    fn reveal(&mut self, key: &BridgeCoverKey) {
        let row = self
            .rows
            .iter()
            .position(|row| row.has_tile(key))
            .expect("each picture of the gallery has a tile's row");
        let top = self.list.logical_scroll_top().item_ix;
        // The list knows how far a row below is only once it has laid out each row up to it.
        let laid_out = row > top && (top..=row).all(|row| self.list.bounds_for_item(row).is_some());
        let below_heading = self.list.viewport_bounds().top() + heading_height();
        match self.list.bounds_for_item(row).filter(|_| laid_out) {
            // The list takes a row under the heading to be in view.
            Some(bounds) if bounds.top() < below_heading => {
                self.list.scroll_by(bounds.top() - below_heading)
            }
            Some(_) => self.list.scroll_to_reveal_item(row),
            // From the row before it, which the heading at the top covers in part. A section's
            // heading comes before its tiles, so a row of tiles has a row before it.
            None => {
                self.list.scroll_to(ListOffset { item_ix: row - 1, offset_in_item: Pixels::ZERO })
            }
        }
    }

    /// The rows of the sections at `width`, as many tiles to a row as fit.
    fn rows_at(&self, width: Pixels, cx: &App) -> Vec<Row> {
        let covers = self.covers.read(cx);
        let content = covers.content();
        let mut rows = Vec::new();
        let mut waiting = false;
        for (section, group) in content.iter().flat_map(|content| &content.groups).enumerate() {
            rows.push(Row::Heading { section });
            let tiles_row = |tiles: Range<usize>| Row::Tiles {
                section,
                pictures: group.items[tiles.clone()].iter().map(|item| item.id.clone()).collect(),
                first: tiles.start == 0,
                tiles,
            };
            let mut start = 0;
            let mut used = Pixels::ZERO;
            for (index, picture) in group.items.iter().enumerate() {
                let tile = self.tile_width(&picture.id, width, cx);
                let needed = if index == start { tile } else { used + ThemeSpace::EDGE + tile };
                if index > start && needed > available(width) {
                    rows.push(tiles_row(start..index));
                    start = index;
                    used = tile;
                } else {
                    used = needed;
                }
            }
            if start < group.items.len() {
                rows.push(tiles_row(start..group.items.len()));
            }
            if group.discogs_page.is_some() {
                rows.push(Row::DiscogsDataNotice { section });
            }
            if group.waiting {
                waiting = true;
                rows.push(Row::Waiting { section });
            }
        }
        let fetching = covers.is_refreshing() || content.is_none_or(|content| content.waiting);
        // A lookup that failed says so even where the lookup before it found no link.
        let status = if covers.failure().is_some() {
            Some(Status::Failed)
        } else if content.is_some_and(|content| !content.catalog_linked) {
            Some(Status::Unlinked)
        } else {
            // A section that waits says so in its own place.
            (fetching && !waiting).then_some(Status::Fetching)
        };
        rows.extend(status.map(Row::Status));
        rows
    }

    /// The width of a tile's picture, a square until the picture arrives.
    fn tile_width(&self, key: &BridgeCoverKey, width: Pixels, cx: &App) -> Pixels {
        let artwork = GpuiCoverTile::artwork(self.theme(cx), available(width));
        match self.shapes.get(key) {
            Some(shape) => artwork.shaped_width(*shape, available(width)),
            None => artwork.side,
        }
    }

    /// Note the shape of each picture that arrived, which the store keeps decoded.
    fn measure(&mut self, window: &Window, cx: &App) {
        let artwork = GpuiCoverTile::artwork(self.theme(cx), PREVIEW);
        let pixels =
            ImageStore::<H>::pixel_width(artwork.decode_side().into(), window.scale_factor());
        let Some(content) = self.covers.read(cx).content() else { return };
        for picture in content.groups.iter().flat_map(|section| &section.items) {
            if self.shapes.contains_key(&picture.id) {
                continue;
            }
            let images = self.services.lightbox.images();
            if let Some(image) = images.cached_image(&picture.image, pixels, artwork.picture_fit())
            {
                self.shapes.insert(picture.id.clone(), Artwork::shape(&image));
            }
        }
    }

    /// The list of sections laid out `width` wide.
    fn sections(&mut self, width: Pixels, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        self.width = width;
        self.measure(window, cx);
        self.regroup(window, cx);
        list(
            self.list.clone(),
            cx.processor(|gallery, index, window, cx| gallery.row(index, window, cx)),
        )
        .size_full()
        .into_any_element()
    }

    /// Group the sections' rows again at the list's width, and give the list the ones that
    /// changed.
    fn regroup(&mut self, window: &Window, cx: &mut Context<Self>) {
        let rows = self.rows_at(self.width, cx);
        if rows != self.rows {
            let before = self.rows.iter().zip(&rows).take_while(|(old, new)| old == new).count();
            let after = self.rows[before..]
                .iter()
                .rev()
                .zip(rows[before..].iter().rev())
                .take_while(|(old, new)| old == new)
                .count();
            let ListOffset { item_ix, offset_in_item } = self.list.logical_scroll_top();
            let at_top = item_ix == 0 && offset_in_item == Pixels::ZERO;
            let top = self.rows.get(item_ix);
            // The new row of the tile that has the keyboard takes over the focus of its old row,
            // which the list still knows to have it.
            let focused_row = self.row_focus.iter().find(|row| row.contains_focused(window, cx));
            let focused_row = focused_row.cloned().zip(self.focused_tile(window));
            let focus: Vec<FocusHandle> = rows[before..rows.len() - after]
                .iter()
                .map(|row| match &focused_row {
                    Some((focus, key)) if row.has_tile(key) => focus.clone(),
                    _ => cx.focus_handle(),
                })
                .collect();
            let replaced = before..self.rows.len() - after;
            self.list.splice_focusable(replaced.clone(), focus.iter().cloned().map(Some));
            self.row_focus.splice(replaced, focus);
            // The list at its top stays there. Scrolled, it keeps the top row's pictures in
            // place: a splice around that row would move the list to the splice's start.
            if at_top {
                self.list.scroll_to(ListOffset::default());
            } else if let Some(item_ix) =
                top.and_then(|top| rows.iter().position(|row| row.continues(top)))
            {
                self.list.scroll_to(ListOffset { item_ix, offset_in_item });
            }
            self.rows = rows;
        }
    }

    fn row(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let theme = self.theme(cx);
        let last = index + 1 == self.rows.len();
        let row = div()
            .w_full()
            .when(last, |row| row.pb(ThemeSpace::SECTION))
            .track_focus(&self.row_focus[index])
            // The row's handle only keeps the list drawing the row, so a press beside its
            // controls leaves the keyboard where it is, as on the Mac.
            .on_any_mouse_down(|_, window, _| window.prevent_default());
        let inset = |row: Div| row.px(ThemeSpace::SECTION);
        match self.rows[index].clone() {
            Row::Heading { section } => {
                let (title, count) = self.heading_words(section, cx);
                let strings = self.services.lightbox.strings().read(cx);
                let separator = text!(strings, Core, "core.label.list_separator");
                let name: SharedString = format!("{title}{separator}{count}").into();
                row.id(("cover-section", section))
                    .role(Role::Heading)
                    .aria_label(name)
                    .child(self.heading(section, false, cx))
                    .into_any_element()
            }
            Row::Tiles { section, tiles, first, .. } => {
                let top = if first { ThemeSpace::INLINE } else { ThemeSpace::SECTION };
                let tiles = self.tiles_of(section, tiles, window, cx);
                inset(row)
                    .pt(top)
                    .child(div().flex().items_start().gap(ThemeSpace::EDGE).children(tiles))
                    .into_any_element()
            }
            Row::DiscogsDataNotice { section } => {
                let content = self.content(cx).expect("a notice's row is built from the content");
                let page = content.groups[section].discogs_page.clone();
                let notice = GpuiDiscogsDataNotice {
                    id: ("cover-section-discogs-data-notice", section).into(),
                    page: page.expect("a notice's row is built for a section with a page"),
                    on_stage: false,
                    theme,
                    open: self.services.lightbox.open_web_page().clone(),
                };
                inset(row).pt(ThemeSpace::RELATED).child(notice).into_any_element()
            }
            Row::Waiting { .. } => {
                let spinner = self.fetching_spinner(theme, cx);
                inset(row)
                    .pt(ThemeSpace::INLINE + ThemeSpace::SECTION)
                    .child(spinner)
                    .into_any_element()
            }
            Row::Status(status) => {
                let status = match status {
                    Status::Unlinked => self.unlinked(theme, cx),
                    Status::Failed => self.lookup_failed(cx),
                    Status::Fetching => self.fetching_spinner(theme, cx),
                };
                inset(row).pt(ThemeSpace::SECTION).child(status).into_any_element()
            }
        }
    }

    fn heading_words(&self, section: usize, cx: &App) -> (SharedString, SharedString) {
        let content = self.content(cx).expect("a heading's row is built from the content");
        let group = &content.groups[section];
        let count = self.services.lightbox.strings().read(cx).ungrouped_integer(group.count.into());
        (group.title.clone().into(), count.into())
    }

    fn tiles_of(
        &mut self,
        section: usize,
        tiles: Range<usize>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let content = self.content(cx).expect("a tile's row is built from the content");
        let shown = content.shown.as_ref().map(|shown| shown.picture.id.clone());
        let pictures = content.groups[section].items[tiles].to_vec();
        pictures.into_iter().map(|picture| self.tile(picture, shown.as_ref(), window, cx)).collect()
    }

    fn tile(
        &mut self,
        picture: GalleryPicture,
        shown: Option<&BridgeCoverKey>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = self.theme(cx);
        let selected = shown == Some(&picture.id);
        let width = self.tile_width(&picture.id, self.width, cx);
        let focus = self.tile_focus(&picture.id, cx);
        let turn = if selected { BridgePictureTurn::Focused } else { BridgePictureTurn::Visible };
        let key = format!("{:?}", picture.id);
        let face = self.picture_face(
            GpuiCoverTile::artwork(theme, available(self.width)),
            format!("cover-picture:{key}"),
            &picture,
            turn,
            window,
            cx,
        );
        let gallery = cx.weak_entity();
        let id = picture.id.clone();
        let enabled = !self.picker.read(cx).is_saving();
        GpuiCoverTile {
            name: picture.label.into(),
            count_line: picture.count_line.map(Into::into),
            cover: picture.choice == BridgeCoverChoice::Cover,
            selected,
            width,
            open: Self::lightbox_opener(cx),
            theme,
        }
        .element(
            ElementId::Name(format!("cover-tile:{key}").into()),
            &focus,
            enabled,
            face,
            move |_, cx| {
                // A released gallery has closed.
                gallery.update_unless_released(cx, |gallery, cx| {
                    gallery.covers.update(cx, |covers, cx| covers.focus(id.clone(), cx));
                });
            },
            self.services.lightbox.strings().read(cx),
            cx,
        )
    }

    /// The picture as `artwork` draws it, which loads while the element named `id` is in view.
    fn picture_face(
        &self,
        artwork: Artwork,
        id: String,
        picture: &GalleryPicture,
        turn: BridgePictureTurn,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        self.services.lightbox.strings().update(cx, |strings, cx| {
            artwork.load(
                ElementId::Name(id.into()),
                Some(picture.image.clone()),
                turn,
                self.services.lightbox.images(),
                strings,
                window,
                cx,
            )
        })
    }

    fn fetching_spinner(&self, theme: GpuiTheme, cx: &App) -> AnyElement {
        let strings = self.services.lightbox.strings().read(cx);
        let label = text!(strings, Localizable, "Fetching pictures…").into_owned();
        div().flex().child(GpuiSpinner::new(label, theme)).into_any_element()
    }

    /// The block that says no catalog links the release.
    fn unlinked(&self, theme: GpuiTheme, cx: &App) -> AnyElement {
        let strings = self.services.lightbox.strings().read(cx);
        let title = text!(strings, Localizable, "No linked release").into_owned();
        let advice = text!(
            strings,
            Localizable,
            "Link a Discogs or MusicBrainz release to browse its artwork."
        )
        .into_owned();
        let find = self.actions.find_release.clone().map(|FindRelease { find, held }| {
            let label = text!(strings, Localizable, "Find release…").into_owned();
            let held = held.is_some_and(|held| *held.read(cx));
            let control = Control::new("cover-find-release", label, &self.find_focus)
                .enabled(!held && !self.picker.read(cx).is_saving());
            GpuiButton::new(ButtonKind::Secondary, ButtonSize::Regular, ButtonTone::Inherited)
                .element(
                    control,
                    theme,
                    ButtonAction::Press,
                    move |window, cx| find(window, cx),
                    cx,
                )
        });
        div()
            .flex()
            .flex_col()
            .items_start()
            .gap(ThemeSpace::RELATED)
            .child(GpuiThemeTextStyle::HEADING.styled_div(true).child(shown_text(title, cx)))
            .child(
                GpuiThemeTextStyle::BODY
                    .styled_div(true)
                    .w_full()
                    .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY))
                    .child(GpuiBalancedText {
                        text: advice.into(),
                        max_width: available(self.width),
                    }),
            )
            .children(find)
            .into_any_element()
    }

    fn lookup_failed(&self, cx: &App) -> AnyElement {
        let covers = self.covers.read(cx);
        let failure = covers.failure().expect("the failed status follows the failure");
        let state = self.covers.clone();
        let retry: WindowAction =
            Rc::new(move |_, cx| state.update(cx, |covers, cx| covers.retry(cx)));
        let retry = Some((retry, &self.retry_focus));
        let look = NoticeLook::Filled(NoticeRow::default());
        self.notice("cover-lookup-failure", failure, look, retry, &self.lookup_focus, cx)
    }

    /// A failure in the sheet, with its causes behind Details.
    fn notice(
        &self,
        id: &'static str,
        error: &DisplayError,
        look: NoticeLook,
        retry: Option<(WindowAction, &FocusHandle)>,
        details: &FocusHandle,
        cx: &App,
    ) -> AnyElement {
        let details_focus = details.clone();
        FailureNotice { id, title: None, error, look, retry, details_focus }.element(
            self.stack.clone(),
            self.services.lightbox.strings(),
            self.theme(cx),
            cx,
        )
    }

    /// What a read's Retry does, and its focus.
    fn retry_read(&self) -> (WindowAction, &FocusHandle) {
        let covers = self.covers.clone();
        let retry = move |_: &mut Window, cx: &mut App| {
            covers.update(cx, |covers, cx| covers.retry_read(cx))
        };
        (Rc::new(retry), &self.read_retry_focus)
    }

    /// The heading of the section at the top of the list at `bounds`, and where it goes, once
    /// the list has scrolled: it stays there while the section's pictures scroll under it,
    /// until the next section's pushes it up.
    fn stuck_heading(
        &self,
        bounds: Bounds<Pixels>,
        cx: &App,
    ) -> Option<(Point<Pixels>, AnyElement)> {
        let ListOffset { item_ix: top, offset_in_item } = self.list.logical_scroll_top();
        if top == 0 && offset_in_item == Pixels::ZERO {
            return None;
        }
        let above = self.rows.iter().enumerate().take(top + 1).rev();
        let (index, section) = above
            .filter_map(|(index, row)| match row {
                Row::Heading { section } => Some((index, *section)),
                _ => None,
            })
            .next()?;
        let next = self
            .rows
            .iter()
            .enumerate()
            .skip(top + 1)
            .find(|(_, row)| matches!(row, Row::Heading { .. }))
            .and_then(|(index, _)| self.list.bounds_for_item(index));
        let pushed = next.map(|next| next.origin.y - heading_height());
        let y = pushed.map_or(bounds.top(), |pushed| pushed.min(bounds.top()));
        let heading = self.heading(section, true, cx);
        // A screen reader hears the heading's own row while the list still draws it.
        let heading = if index == top { unspoken(heading) } else { heading };
        Some((Point { x: bounds.left(), y }, heading))
    }

    /// A section's heading, with a rule under it while it stays at the top.
    fn heading(&self, section: usize, stuck: bool, cx: &App) -> AnyElement {
        let theme = self.theme(cx);
        let (title, count) = self.heading_words(section, cx);
        let words = div()
            .flex()
            .items_baseline()
            .gap(ThemeSpace::COMPACT)
            .pt(ThemeSpace::SECTION)
            .pb(ThemeSpace::RELATED)
            .px(ThemeSpace::SECTION)
            .text_color(theme.color(GpuiThemeColor::TEXT_PRIMARY))
            .child(GpuiThemeTextStyle::HEADING.styled_div(true).child(shown_text(title, cx)))
            .child(
                GpuiThemeTextStyle::HEADING
                    .styled_div(true)
                    .font_weight(GpuiThemeTextStyle::BODY.weight)
                    .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY))
                    .child(shown_text(count, cx)),
            );
        div()
            .relative()
            .h(heading_height())
            .child(words)
            .when(stuck, |heading| {
                heading.child(
                    div()
                        .absolute()
                        .left_0()
                        .right_0()
                        .bottom(-ThemeSpace::HAIRLINE)
                        .h(ThemeSpace::HAIRLINE)
                        .bg(theme.color(GpuiThemeColor::HAIRLINE)),
                )
            })
            .into_any_element()
    }

    fn header(&self, cx: &App) -> GpuiModalHeader {
        let theme = self.theme(cx);
        let strings = self.services.lightbox.strings().read(cx);
        let label = text!(strings, Localizable, "Done").into_owned();
        let control = Control::new("cover-done", label, &self.done_focus)
            .enabled(!self.picker.read(cx).is_saving());
        let done = self.actions.done.clone();
        GpuiModalHeader {
            title: text!(strings, Localizable, "Change cover").into_owned().into(),
            subtitle: None,
            large: true,
            actions: vec![GpuiButton::new(
                ButtonKind::Secondary,
                ButtonSize::Regular,
                ButtonTone::Inherited,
            )
            .element(
                control,
                theme,
                ButtonAction::Press,
                move |window, cx| done(window, cx),
                cx,
            )],
            theme,
        }
    }

    /// The preview of the picture in view, with what a save says under it.
    fn preview(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let theme = self.theme(cx);
        let mut column = Vec::new();
        let shown = self.content(cx).map(|content| content.shown.clone());
        match shown {
            Some(Some(shown)) => {
                let picture = self.picture_face(
                    GpuiCoverPreview::artwork(theme, PREVIEW),
                    format!("cover-preview:{:?}", shown.picture.id),
                    &shown.picture,
                    BridgePictureTurn::Focused,
                    window,
                    cx,
                );
                let saving = self.picker.read(cx).is_saving();
                let step = |forward: bool| -> WindowAction {
                    let gallery = cx.weak_entity();
                    Rc::new(move |window, cx| {
                        // A released gallery has closed.
                        gallery.update_unless_released(cx, |gallery, cx| {
                            gallery.step(forward, window, cx)
                        });
                    })
                };
                let steps = (shown.neighbors.is_some() && !saving)
                    .then(|| CoverSteps { previous: step(false), next: step(true) });
                let use_cover = self.usable(cx).map(|_| -> WindowAction {
                    let gallery = cx.weak_entity();
                    Rc::new(move |window, cx| {
                        // A released gallery has closed.
                        gallery.update_unless_released(cx, |gallery, cx| {
                            gallery.use_cover(window, cx)
                        });
                    })
                });
                let source = match shown.discogs_page {
                    Some(page) => CoverPreviewSource::DiscogsDataNotice(GpuiDiscogsDataNotice {
                        id: "cover-preview-discogs-data-notice".into(),
                        page,
                        on_stage: false,
                        theme,
                        open: self.services.lightbox.open_web_page().clone(),
                    }),
                    None => CoverPreviewSource::Name(shown.picture.source_label.into()),
                };
                let preview = GpuiCoverPreview {
                    name: shown.picture.label.into(),
                    source,
                    position: shown.position,
                    total: shown.total,
                    steps,
                    use_cover,
                    view: Self::lightbox_opener(cx),
                    theme,
                };
                column.push(preview.element(
                    picture,
                    &self.preview_focus,
                    self.services.lightbox.strings().read(cx),
                    cx,
                ));
            }
            Some(None) => {
                let strings = self.services.lightbox.strings().read(cx);
                let focus = &self.preview_focus.use_cover;
                column.push(GpuiCoverPreview::empty(focus, theme, strings, cx));
            }
            None => {}
        }
        if self.picker.read(cx).is_saving() {
            let strings = self.services.lightbox.strings().read(cx);
            let label = text!(strings, Localizable, "Saving the cover…").into_owned();
            column.push(GpuiSpinner::new(label, theme).into_any_element());
        }
        // A save and a read fail apart, and each says why.
        if let Some(failure) = self.picker.read(cx).error() {
            let details = &self.save_details_focus;
            let look = NoticeLook::Filled(NoticeRow::default());
            column.push(self.notice("cover-failure", failure, look, None, details, cx));
        }
        if let Some(failure) = self.covers.read(cx).read_failure() {
            let retry = Some(self.retry_read());
            let details = &self.read_details_focus;
            let look = NoticeLook::Filled(NoticeRow::default());
            column.push(self.notice("cover-read-failure", failure, look, retry, details, cx));
        }
        column
    }

    /// The sections beside the preview, or why there is no gallery to show.
    fn body(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let theme = self.theme(cx);
        let body = div().flex_1().min_h_0().flex();
        let covers = self.covers.read(cx);
        if let Some(error) = covers.read_failure().filter(|_| covers.content().is_none()) {
            // The read failed before any gallery arrived, so the notice stands in place of
            // the sections and the preview.
            let look = NoticeLook::Centered(Default::default());
            let retry = Some(self.retry_read());
            let details = &self.read_details_focus;
            let notice = self.notice("cover-read-failure", error, look, retry, details, cx);
            return body.flex_col().child(notice);
        }
        let preview = self.preview(window, cx);
        let column = div()
            .flex_none()
            .w(PREVIEW + ThemeSpace::SECTION * 2.)
            .h_full()
            .p(ThemeSpace::SECTION)
            .flex()
            .flex_col()
            .items_center()
            .gap(ThemeSpace::COMPACT)
            .bg(theme.surfaces().well)
            .children(preview);
        body.child(div().flex_1().min_w_0().h_full().child(Sections::new(cx.entity())))
            .child(GpuiDivider::vertical().element(theme, window))
            .child(column)
    }
}

impl<H: ImageCore> GpuiCoverGallery<H> {
    /// What opens the lightbox at the picture in view.
    fn lightbox_opener(cx: &Context<Self>) -> WindowAction {
        let gallery = cx.weak_entity();
        Rc::new(move |window, cx| {
            // A released gallery has closed.
            gallery.update_unless_released(cx, |gallery, cx| gallery.open_lightbox(window, cx));
        })
    }

    /// Open the lightbox over the window at the picture in view, where there is one.
    pub(crate) fn open_lightbox(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.covers.read(cx).shows_picture() {
            return;
        }
        // A released stack's window is gone, with the gallery in it.
        let Some(stack) = self.stack.upgrade() else { return };
        let gallery = cx.weak_entity();
        let show: ShowPicture = Rc::new(move |key, cx| {
            // A released gallery's lightbox went with it.
            gallery.update_unless_released(cx, |gallery, cx| gallery.show(key, cx));
        });
        let gallery = cx.weak_entity();
        let dismiss: WindowAction = Rc::new(move |window, cx| {
            // A released gallery's lightbox went with it.
            gallery.update_unless_released(cx, |gallery, cx| gallery.close_lightbox(window, cx));
        });
        self.lightbox = Some(GpuiCoverLightbox::<H>::open(
            &stack,
            self.services.lightbox.clone(),
            self.covers.clone(),
            show,
            dismiss,
            window,
            cx,
        ));
    }

    /// Close the lightbox, and put the keys on the preview's picture, or on the gallery where
    /// there is none. An alert that stays over the lightbox keeps them until the person answers
    /// it.
    fn close_lightbox(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (Some(lightbox), Some(stack)) = (self.lightbox.take(), self.stack.upgrade()) else {
            return;
        };
        let shown = self.covers.read(cx).shows_picture();
        let keys = if shown { &self.preview_focus.view } else { &self.focus };
        stack.update(cx, |stack, cx| {
            stack.return_keys_to(lightbox, keys);
            stack.withdraw(lightbox, window, cx);
        });
    }

    /// Show the picture `key` names, unless a save runs.
    fn show(&mut self, key: BridgeCoverKey, cx: &mut Context<Self>) {
        if !self.picker.read(cx).is_saving() {
            self.covers.update(cx, |covers, cx| covers.focus(key, cx));
        }
    }
}

/// The height of a section's heading with the space around it.
fn heading_height() -> Pixels {
    let line = GpuiThemeTextStyle::HEADING.line_height.expect("a heading has a line height");
    ThemeSpace::SECTION + line + ThemeSpace::RELATED
}

/// The room for tiles in a list `width` wide.
fn available(width: Pixels) -> Pixels {
    (width - ThemeSpace::SECTION * 2.).max(Pixels::ZERO)
}

impl<H: ImageCore> Render for GpuiCoverGallery<H> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let rtl = TextDirection::translated(self.services.lightbox.strings().read(cx)).is_rtl();
        let header = self.header(cx);
        let body = self.body(window, cx);
        div()
            .id("cover-gallery")
            .size_full()
            .flex()
            .flex_col()
            .track_focus(&self.focus)
            .on_key_down(cx.listener(move |gallery, event: &KeyDownEvent, window, cx| {
                if event.keystroke.modifiers.modified() {
                    return;
                }
                let forward = match event.keystroke.key.as_str() {
                    // Space on a focused button presses it; with the keys on the gallery
                    // itself, it views the picture in view.
                    "space" if gallery.focus.is_focused(window) => {
                        gallery.open_lightbox(window, cx);
                        return cx.stop_propagation();
                    }
                    "left" => rtl,
                    "right" => !rtl,
                    _ => return,
                };
                gallery.step(forward, window, cx);
                cx.stop_propagation();
            }))
            .child(header)
            .child(body)
    }
}
