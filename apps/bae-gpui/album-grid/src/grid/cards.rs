//! The elements the grid builds for the rows near the view.

use std::{collections::HashMap, mem, rc::Rc};

use bae_gpui_bae_kit::{
    bridge_words::BridgeText,
    text,
    theme::{GpuiTheme, GpuiThemeColor, ThemeRadius, ThemeSpace},
    BridgeAlbumAppearance, BridgeCoverImageSource, BridgeCreditLine, BridgeImageRef,
    BridgeLibraryBrowseSection, ImageTurn,
};
use bae_gpui_bae_kit_services::{AlbumCard, ImageContent, ImageCore, ImageResult, ImageStore};
use bae_gpui_bae_kit_views::{
    control::{help_tip, Control},
    next_frame::on_next_frame,
    shot_elements::{Role as ShotRole, Semantics},
    view_work_counter::{ElementWork, ViewWorkCounter},
    AnchorBounds, ContextMenu, MenuLines,
};
use bae_gpui_components::{Artwork, ArtworkShadow, GpuiPlaceholderLine, PictureLoad};
use bae_gpui_services::{drag_payload::AlbumDragPayload, header_collapse::HeaderCollapse};
use gpui::{
    div, point, prelude::FluentBuilder, px, size, AnyElement, AppContext, Bounds, Context,
    ElementId, FocusHandle, InteractiveElement, IntoElement, ParentElement, Pixels, Render,
    SharedString, SpringState, StatefulInteractiveElement, Styled, Window,
};

use super::{
    detail::{measure_shown, MeasuredDetail, ShownDetail, SHADOW_REACH as DETAIL_SHADOW_REACH},
    frame::Listed,
    menu::card_menu,
    AlbumGridScrolled, AlbumTargets, DrawnAt, GpuiAlbumGrid, ThumbDrag,
};
use crate::{
    motion::{Axes, GridMotion, MotionKey, Posed, SlotPlace, OPACITY},
    AlbumGridRow, AlbumGridRowHeights, AlbumGridRows, AlbumGridSpring, AlbumOrder, GpuiAlbumTile,
    GpuiArtistGroupHeading, TileLines,
};

/// A card drag: the albums it carries, resolved in the grid's order where it
/// drops.
pub type AlbumDrag = Rc<AlbumDragPayload>;

/// How far a cover's shadow reaches below its card.
const SHADOW_REACH: f64 = 23.;
/// How far an open card's ring stands above its card, which the view keeps
/// uncut over the heading.
pub(super) const RING_REACH: Pixels = px(2.);
/// The space a heading row takes back from the gap under it.
const HEADING_OVERLAP: f64 = 16.;
const THUMB_WIDTH: Pixels = px(6.);

#[derive(Clone, PartialEq, Eq, Hash)]
pub(super) enum SlotKey {
    Card(AlbumCard),
    Heading(String),
    Pinned(String),
}

impl SlotKey {
    fn element_id(&self, part: &str) -> ElementId {
        ElementId::Name(match self {
            Self::Card(AlbumCard { album_id, section_id }) => {
                format!("{part}-{album_id}-{}", section_id.as_deref().unwrap_or_default()).into()
            }
            Self::Heading(section) => format!("{part}-heading-{section}").into(),
            Self::Pinned(section) => format!("{part}-pinned-{section}").into(),
        })
    }
}

/// What a card's words were shaped from.
#[derive(PartialEq)]
struct WordsKey {
    title: String,
    credits: Option<BridgeCreditLine>,
    year: Option<i32>,
    unplayable: bool,
    width: Pixels,
    scale: f32,
}

struct Words {
    key: WordsKey,
    title: SharedString,
    artist: Option<SharedString>,
    year: Option<SharedString>,
    lines: Rc<TileLines>,
}

/// What a built card or heading keeps from one draw to the next.
pub(super) struct Slot<H> {
    focus: FocusHandle,
    retry_focus: FocusHandle,
    options_focus: FocusHandle,
    /// Where the card stands in the window, for a menu the keyboard opens.
    anchor: AnchorBounds,
    cover: Option<PictureLoad<H>>,
    words: Option<Words>,
}

impl<H> Slot<H> {
    fn new(cx: &mut gpui::App) -> Self {
        Self {
            focus: cx.focus_handle(),
            retry_focus: cx.focus_handle(),
            options_focus: cx.focus_handle(),
            anchor: AnchorBounds::default(),
            cover: None,
            words: None,
        }
    }

    pub(super) fn forget_words(&mut self) {
        self.words = None;
    }
}

impl<H: ImageCore> Slot<H> {
    /// Keep the request on the album's cover at the card's size.
    fn follow_cover(
        &mut self,
        key: &SlotKey,
        images: &ImageStore<H>,
        image: Option<&BridgeImageRef>,
        side: Pixels,
        scale: f32,
        cx: &mut Context<GpuiAlbumGrid<H>>,
    ) {
        let Some(image) = image.filter(|_| side > Pixels::ZERO) else {
            self.cover = None;
            return;
        };
        let source = cover_source(image.clone());
        let kept =
            self.cover.as_ref().is_some_and(|load| load.asks_for(images, &source, side, scale));
        if kept {
            return;
        }
        let answered = key.clone();
        self.cover = Some(PictureLoad::ask(
            images,
            source,
            side,
            scale,
            ImageTurn::Visible,
            cx,
            move |grid: &mut GpuiAlbumGrid<H>, answer, cx| {
                grid.cover_answered(&answered, answer, cx)
            },
        ));
    }
}

/// An element and where it goes in the grid's view.
pub(super) struct Placed {
    pub layer: Layer,
    pub bounds: Bounds<Pixels>,
    pub element: AnyElement,
    /// Whether the pinned strip covers what the element draws under it.
    pub under_pinned: bool,
    /// What the element is cut to, when it is larger than its slot.
    pub clip: Option<Bounds<Pixels>>,
}

impl Placed {
    /// An element that fills `bounds`.
    fn new(bounds: Bounds<Pixels>, element: AnyElement, under_pinned: bool) -> Self {
        Self { layer: Layer::Rows, bounds, element, under_pinned, clip: None }
    }
}

/// What the grid draws over what, from the bottom.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Layer {
    /// The pinned strip, the headings and the cards.
    Rows,
    /// The closing details, and the open one over them.
    Detail,
    Thumb,
}

/// What the draw before this one drew, which this draw's changes move from.
struct DrawnBefore {
    rows: AlbumGridRows,
    offset: f64,
    side_pane_open: bool,
    listed: Listed,
    detail: Option<ShownDetail>,
}

/// A change of layout the grid is moving through.
pub(super) struct Moving {
    springs: GridMotion,
    /// The details that close on it, which the rows no longer have.
    closing: Vec<ShownDetail>,
}

impl Moving {
    /// The person scrolls the grid `by` points.
    pub(super) fn scroll(&mut self, by: f64) {
        self.springs.scroll(by);
    }
}

/// What the grid draws this time.
#[derive(Default)]
pub(super) struct Drawn {
    /// In the order a screen reader reads them and Tab reaches them.
    pub elements: Vec<Placed>,
    /// The foot of the pinned strip, which the rows draw below.
    pub pinned_foot: Option<Pixels>,
}

/// The heights of the rows, which no width changes.
pub(super) fn row_heights() -> AlbumGridRowHeights {
    let text = |artist| {
        let width = px(200.);
        f64::from(f32::from(GpuiAlbumTile::height(width, artist) - width))
    };
    AlbumGridRowHeights {
        card_text: text(true),
        card_text_without_artists: text(false),
        heading: f64::from(f32::from(GpuiArtistGroupHeading::height())) - HEADING_OVERLAP,
    }
}

struct DragPreview {
    tile: GpuiAlbumTile,
    width: Pixels,
    theme: GpuiTheme,
    translation: SharedString,
}

impl Render for DragPreview {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        self.tile.clone().element(self.width, self.theme, self.translation.clone(), None)
    }
}

/// The values one draw shares between its cards.
struct Draw<H> {
    theme: GpuiTheme,
    scale: f32,
    /// The width the cards stand at once nothing moves, on whole device
    /// pixels.
    card_width: Pixels,
    /// The drag of the picked albums, made when a picked card is built.
    picked: Option<AlbumDrag>,
    /// The slots of the draw before. The ones this draw does not take go
    /// with it.
    before: HashMap<SlotKey, Slot<H>>,
}

impl<H: ImageCore> GpuiAlbumGrid<H> {
    /// Build the elements of the rows near the view.
    pub(super) fn draw(
        &mut self,
        view: gpui::Size<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Drawn {
        ViewWorkCounter::element(window, cx, "album grid", ElementWork::Layout);
        let before = self.frame.as_ref().map(|frame| DrawnBefore {
            rows: frame.rows.clone(),
            offset: self.offset,
            side_pane_open: frame.side_pane_open,
            listed: frame.listed.clone(),
            detail: self.drawn_detail().cloned(),
        });
        let mut detail = self.lay(view, window, cx);
        // The detail the draw before had, when these rows don't have it.
        let left = before
            .as_ref()
            .and_then(|before| before.detail.clone())
            .filter(|was| self.drawn_detail().is_none_or(|drawn| drawn.scope() != was.scope()));
        self.follow_motion(before, cx);
        let mut drawn = Drawn::default();
        let Some(frame) = &self.frame else { return drawn };
        let rows = frame.rows.clone();
        let height = frame.height;
        let near = rows.visible_rows((self.offset - SHADOW_REACH).max(0.)..self.offset + height);
        let mut near: Vec<_> = near.filter_map(|index| rows.row(index)).collect();
        // A slot on its way out of view is drawn until it arrives.
        if let Some(moving) = &self.motion {
            for row in moving.springs.places_before().filter_map(|place| place.row(&rows)) {
                if !near.contains(&row) {
                    near.push(row);
                }
            }
            near.sort_by(|a, b| a.top.total_cmp(&b.top));
        }
        if !self.waiting {
            self.load_cards(near.iter().cloned(), cx);
        }
        let scale = window.scale_factor();
        let mut draw = Draw {
            theme: self.look.theme.read(cx).theme(),
            scale,
            card_width: window.pixel_snap(px(rows.metrics().card_width as f32)),
            picked: None,
            before: mem::take(&mut self.slots),
        };
        // The pinned strip comes first, so that a screen reader reads it
        // before the cards.
        if let Some(pinned) = self.pinned(&rows, &mut draw, window, cx) {
            drawn.pinned_foot = Some(pinned.bounds.bottom());
            drawn.elements.push(pinned);
        }
        let metrics = rows.metrics();
        let open = rows.detail();
        // The open detail is read after its card's row: before the first
        // element of a row below it.
        let mut below_open = None;
        for row in near {
            if open.as_ref().is_some_and(|open| row.top > open.top) {
                below_open.get_or_insert(drawn.elements.len());
            }
            match &row.kind {
                &AlbumGridRow::Heading { section: index } => {
                    if let Some(section) = self.section(index) {
                        let place = SlotPlace::Heading(index);
                        let to = place.in_row(&row, metrics, self.offset);
                        let moved = MotionKey::Heading(section.id.clone());
                        let at = self.pose(moved, place, to, window);
                        let bounds = Bounds::new(
                            point(px(at[0]), px(at[1])),
                            size(px(at[2]), GpuiArtistGroupHeading::height()),
                        );
                        let key = SlotKey::Heading(section.id.clone());
                        let element = self.heading(key, &section, false, &mut draw, window, cx);
                        drawn.elements.push(Placed::new(bounds, element, true));
                    }
                }
                AlbumGridRow::Cards { positions, .. } => {
                    for position in positions.clone() {
                        let place = SlotPlace::Card(position);
                        let to = place.in_row(&row, metrics, self.offset);
                        let appearance = self
                            .frame
                            .as_ref()
                            .and_then(|frame| frame.cards.get(&position))
                            .cloned();
                        let placed = match appearance {
                            Some(appearance) => {
                                self.card(position, row.top, &appearance, to, &mut draw, window, cx)
                            }
                            None => {
                                let moved = MotionKey::Placeholder(position);
                                let at = self.pose(moved, place, to, window);
                                placeholder(position, at, &draw)
                            }
                        };
                        drawn.elements.push(placed);
                    }
                }
                // The detail is placed below, as its shadow reaches further
                // than a card's.
                AlbumGridRow::Detail { .. } => {}
            }
        }
        if let Some(left) = left {
            self.give_focus_back(&left, window, cx);
        }
        // The closing details go just under the open one.
        let mut details = self.place_closing(&rows, height, &draw, window, cx);
        if let Some(row) = open {
            let shown = self.shown.as_ref().expect("a detail row is a shown detail's");
            let place = SlotPlace::Detail(shown.position());
            let to = place.in_row(&row, metrics, self.offset);
            let moved = MotionKey::Detail(shown.album_id().to_owned());
            let at = self.pose(moved, place, to, window);
            if in_view(at, height) {
                let detail = detail.take().expect("rows with a detail row come with its view");
                details.extend(detail.placed(
                    bounds_of(at),
                    px(metrics.row_width as f32),
                    at[OPACITY],
                    false,
                    draw.theme,
                ));
            }
        }
        let at_reading = below_open.unwrap_or(drawn.elements.len());
        drawn.elements.splice(at_reading..at_reading, details);
        if let Some(thumb) = self.thumb(view, draw.theme, cx) {
            drawn.elements.push(thumb);
        }
        self.pose_heading(cx);
        if self.motion.as_ref().is_some_and(|moving| moving.springs.is_moving()) {
            let grid = cx.entity_id();
            on_next_frame(window, cx, "Move the album grid", move |_, cx| cx.notify(grid));
        } else {
            self.motion = None;
        }
        drawn
    }

    /// Begin the motion that a change since `before` takes, and take the time
    /// of this draw.
    fn follow_motion(&mut self, before: Option<DrawnBefore>, cx: &Context<Self>) {
        let now = cx.background_executor().now();
        if let Some(before) = before {
            self.begin_motion(before, cx);
        }
        if let Some(moving) = &mut self.motion {
            moving.springs.sample_at(now);
        }
        self.posed.clear();
    }

    /// A change of the grid's columns or of the side pane beside it moves it on
    /// a spring, and so does a detail that opens, closes, switches or takes
    /// another height. Any other change shows at once.
    fn begin_motion(&mut self, before: DrawnBefore, cx: &Context<Self>) {
        let frame = self.frame.as_ref().expect("a grid that drew before has a frame");
        let (rows, metrics) = (&frame.rows, frame.rows.metrics());
        let reordered = before.listed.order != frame.listed.order;
        let same_rows = before.listed.same_rows(&frame.listed);
        let relaid = before.rows.metrics() != metrics;
        let columns_or_pane = if reordered || !relaid {
            None
        } else if frame.side_pane_open != before.side_pane_open {
            Some(AlbumGridSpring::Pane)
        } else {
            (before.rows.metrics().columns != metrics.columns).then_some(AlbumGridSpring::Grid)
        };
        let switched = before.detail.as_ref().map(ShownDetail::album_id)
            != self.drawn_detail().map(ShownDetail::album_id);
        let height = |rows: &AlbumGridRows| rows.detail().map(|row| row.height);
        let grew = same_rows && !relaid && height(&before.rows) != height(rows);
        let spring = columns_or_pane.or((switched || grew).then_some(AlbumGridSpring::Grid));
        let Some(spring) = spring else {
            if reordered {
                self.motion = None;
            }
            return;
        };
        let velocity = self.motion.as_ref().map_or(0., |moving| moving.springs.heading().velocity);
        let mut closing = self.motion.take().map(|moving| moving.closing).unwrap_or_default();
        let mut from = mem::take(&mut self.posed);
        if cx.reduce_motion() {
            return;
        }
        let is = self.drawn_detail();
        // Albums that come or go move to their places at once, so only the
        // details move from where they stood.
        if !same_rows && !relaid {
            from.retain(|key, _| matches!(key, MotionKey::Detail(_)));
        }
        if let Some(was) = before.detail.filter(|_| switched) {
            match is {
                // The slot stays in its row and shows the new album.
                Some(is)
                    if rows.row_for_position(was.position())
                        == rows.row_for_position(is.position()) =>
                {
                    if let Some(posed) = from.remove(&MotionKey::Detail(was.album_id().to_owned()))
                    {
                        from.insert(MotionKey::Detail(is.album_id().to_owned()), posed);
                    }
                }
                _ => closing.push(was),
            }
        }
        if let Some(is) = is {
            closing.retain(|closing| closing.album_id() != is.album_id());
        }
        let track = f64::from(HeaderCollapse::TRACK);
        let position = (self.heading.min(track) - self.offset.min(track)) as f32;
        let heading = SpringState { position, velocity };
        let springs = GridMotion::new(spring, before.rows, before.offset, from, heading);
        self.motion = Some(Moving { springs, closing });
    }

    /// Tell the heading over the grid where this draw has it: at the grid's
    /// offset, or on the way to the collapse of a motion's offset.
    fn pose_heading(&mut self, cx: &mut Context<Self>) {
        let left = self.motion.as_mut().map(|moving| moving.springs.pose_heading().position);
        let heading = match left {
            None | Some(0.) => self.offset,
            Some(left) => {
                let track = f64::from(HeaderCollapse::TRACK);
                (self.offset.min(track) + f64::from(left)).max(0.)
            }
        };
        if heading != self.heading {
            self.heading = heading;
            let grid = cx.weak_entity();
            // The heading above the grid draws again after this draw.
            cx.defer(move |cx| {
                drop(grid.update(cx, |_, cx| cx.emit(AlbumGridScrolled(px(heading as f32)))));
            });
        }
    }

    /// The detail the rows have. A chosen detail has no row while the list
    /// ends before its card's position.
    fn drawn_detail(&self) -> Option<&ShownDetail> {
        self.shown
            .as_ref()
            .filter(|_| self.frame.as_ref().is_some_and(|frame| frame.rows.detail().is_some()))
    }

    /// A control of `detail`, which the rows no longer have, gives the focus it
    /// has back to the album's card.
    fn give_focus_back(&self, detail: &ShownDetail, window: &mut Window, cx: &mut Context<Self>) {
        if !detail.scope().contains_focused(window, cx) {
            return;
        }
        match self.slots.get(&SlotKey::Card(detail.card().clone())) {
            Some(slot) => window.focus(&slot.focus, cx),
            None => window.blur(cx),
        }
    }

    /// Each closing detail where it is on its way shut, under the row that had
    /// its card. Drops the ones that have closed.
    fn place_closing(
        &mut self,
        rows: &AlbumGridRows,
        height: f64,
        draw: &Draw<H>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<Placed> {
        let Some(moving) = &mut self.motion else { return Vec::new() };
        let details = mem::take(&mut moving.closing);
        let metrics = rows.metrics();
        let mut closing = Vec::new();
        let mut placed = Vec::new();
        for detail in details {
            let key = MotionKey::Detail(detail.album_id().to_owned());
            // The card of an album that has left the list is gone, and another
            // stands at its position, or the rows end before it. The rows say
            // where they end: the list's count answers a write apart from the
            // artists' groups.
            let (place, to) = match rows.position_within(detail.position()) {
                Some(position) => {
                    let place = SlotPlace::Detail(position);
                    let to = place.destination(rows, self.offset);
                    (place, to.expect("rows have each position up to their last"))
                }
                None => {
                    let moving = self.motion.as_ref().expect("a detail closes on a motion");
                    (SlotPlace::Detail(0), moving.springs.closed_in_place(&key))
                }
            };
            let at = self.pose(key.clone(), place, to, window);
            if self.posed.get(&key).is_some_and(|posed| posed.at == to) {
                continue;
            }
            if in_view(at, height) {
                let measured: MeasuredDetail =
                    measure_shown(&detail, metrics.row_width, true, window, cx);
                placed.extend(measured.placed(
                    bounds_of(at),
                    px(metrics.row_width as f32),
                    at[OPACITY],
                    true,
                    draw.theme,
                ));
            }
            closing.push(detail);
        }
        if let Some(moving) = &mut self.motion {
            moving.closing = closing;
        }
        placed
    }

    /// The draw's views are built and placed, so a motion that waits for them
    /// begins.
    pub(super) fn built(&mut self, cx: &mut Context<Self>) {
        if let Some(moving) = &mut self.motion {
            moving.springs.built(cx.background_executor().now());
        }
        self.reveal_row(cx);
    }

    /// Where the slot `key` is drawn in this draw, its edges on whole device
    /// pixels, when its destination is `to`.
    fn pose(&mut self, key: MotionKey, place: SlotPlace, to: Axes, window: &Window) -> Axes {
        let posed = match &mut self.motion {
            Some(moving) => moving.springs.pose(&key, place, to),
            None => Posed { place, at: to, velocity: [0.; 5] },
        };
        self.posed.insert(key, posed);
        let [left, top, width, height, opacity] = posed.at;
        let edge = |value| f32::from(window.pixel_snap(px(value)));
        // The spring passes its destination a little, past nothing and whole.
        [edge(left), edge(top), edge(width), edge(height).max(0.), opacity.clamp(0., 1.)]
    }

    /// Keep the list's rows at the positions of the card `rows`.
    fn load_cards(
        &mut self,
        rows: impl Iterator<Item = crate::PlacedAlbumGridRow>,
        cx: &Context<Self>,
    ) {
        let list = self.stores.list.read(cx);
        let Some(frame) = &mut self.frame else { return };
        frame.cards = rows
            .filter_map(|row| match row.kind {
                AlbumGridRow::Cards { positions, .. } => Some(positions),
                AlbumGridRow::Heading { .. } | AlbumGridRow::Detail { .. } => None,
            })
            .flatten()
            .filter_map(|position| Some((position, list.row(position)?.clone())))
            .collect();
        if let Some(anchor) = &mut self.anchor {
            anchor.take_loaded(&|position| frame.card_at(position));
        }
    }

    fn section(&self, index: usize) -> Option<BridgeLibraryBrowseSection> {
        let (_, sections) = self.frame.as_ref()?.listed.sections.as_ref()?;
        sections.get(index).cloned()
    }

    /// The artist strip kept at the top while the albums under a scrolled-past
    /// heading show. The next heading pushes it off.
    fn pinned(
        &mut self,
        rows: &AlbumGridRows,
        draw: &mut Draw<H>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<Placed> {
        let metrics = rows.metrics();
        // A heading half a point past the top is still where its row says.
        let above = rows.headings_above(self.offset - 0.5);
        let section = self.section(above.checked_sub(1)?)?;
        let height = GpuiArtistGroupHeading::pinned_height();
        let pushed = rows
            .heading(above)
            .map_or(Pixels::ZERO, |next| px((next.top - self.offset) as f32) - height)
            .min(Pixels::ZERO);
        let key = SlotKey::Pinned(section.id.clone());
        let element = self.heading(key, &section, true, draw, window, cx);
        let bounds = Bounds::new(
            point(px(metrics.content_left() as f32), pushed),
            size(px(metrics.content_width() as f32), height),
        );
        Some(Placed::new(bounds, element, false))
    }

    fn heading(
        &mut self,
        key: SlotKey,
        section: &BridgeLibraryBrowseSection,
        pinned: bool,
        draw: &mut Draw<H>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let slot = draw.before.remove(&key).unwrap_or_else(|| Slot::new(cx));
        let focus = slot.focus.clone();
        self.slots.insert(key.clone(), slot);
        let art = GpuiArtistGroupHeading::artwork(pinned, draw.theme);
        let source = section.image.clone().map(cover_source);
        let images = self.look.images.clone();
        let id = key.element_id("artist-picture");
        let picture = self.look.strings.update(cx, |strings, cx| {
            art.load(id, source, ImageTurn::Visible, &images, strings, window, cx)
        });
        let ui = self.stores.ui.clone();
        let artist = section.id.clone();
        GpuiArtistGroupHeading {
            control: Control::new(key.element_id("artist-group"), section.title.clone(), &focus),
            name: section.title.clone().into(),
            picture,
            pinned,
            theme: draw.theme,
        }
        .element(move |_, cx| ui.update(cx, |ui, cx| ui.open_person(artist.clone(), cx)), cx)
    }

    /// The card's words and their shaped lines, shaped again only when the
    /// words, the width or the scale change.
    fn words(
        &mut self,
        slot: &mut Slot<H>,
        appearance: &BridgeAlbumAppearance,
        width: Pixels,
        draw: &mut Draw<H>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> (SharedString, Option<SharedString>, Option<SharedString>, Rc<TileLines>) {
        let album = &appearance.album;
        let words_key = WordsKey {
            title: album.title.clone(),
            credits: appearance.display_artist_line.clone(),
            year: album.year,
            unplayable: appearance.primary_release_unplayable,
            width,
            scale: draw.scale,
        };
        let kept = slot.words.as_ref().filter(|words| words.key == words_key);
        if let Some(words) = kept {
            return (
                words.title.clone(),
                words.artist.clone(),
                words.year.clone(),
                words.lines.clone(),
            );
        }
        let strings = self.look.strings.read(cx);
        let title: SharedString = album.title.clone().into();
        let artist: Option<SharedString> =
            words_key.credits.as_ref().map(|line| line.text(strings).into());
        let year: Option<SharedString> = album.year.map(|year| year.to_string().into());
        let translation = strings.locales().translation();
        let tile = GpuiAlbumTile {
            title: title.clone(),
            artist: artist.clone(),
            year: year.clone(),
            cover: None,
            open: false,
            selected: false,
            unplayable: words_key.unplayable,
        };
        ViewWorkCounter::element(window, cx, "album grid", ElementWork::Shaping);
        let lines = Rc::new(tile.shape(
            GpuiAlbumTile::cover_side(width),
            draw.theme,
            translation,
            window,
            cx,
        ));
        slot.words = Some(Words {
            key: words_key,
            title: title.clone(),
            artist: artist.clone(),
            year: year.clone(),
            lines: lines.clone(),
        });
        (title, artist, year, lines)
    }

    fn cover_answered(&mut self, key: &SlotKey, answer: ImageResult, cx: &mut Context<Self>) {
        if let Some(load) = self.slots.get_mut(key).and_then(|slot| slot.cover.as_mut()) {
            load.answer(answer);
            cx.notify();
        }
    }

    fn retry_cover(&mut self, key: &SlotKey, cx: &mut Context<Self>) {
        let Some(slot) = self.slots.get_mut(key) else { return };
        if let Some(load) = slot.cover.take_if(|load| load.failed()) {
            let answered = key.clone();
            slot.cover = Some(load.retried(cx, move |grid: &mut Self, answer, cx| {
                grid.cover_answered(&answered, answer, cx)
            }));
            cx.notify();
        }
    }

    /// The albums a drag of `album_id`'s card carries: the picked ones when it
    /// is among them.
    fn drag(&self, album_id: &str, draw: &mut Draw<H>, cx: &gpui::App) -> Option<AlbumDrag> {
        let order = &self.frame.as_ref()?.listed.order;
        let selection = self.stores.selection.read(cx);
        let make = |albums| {
            AlbumDragPayload::new(
                &self.stores.drag,
                albums,
                order.sort.clone(),
                order.grouping.by_artist,
            )
            .map(Rc::new)
        };
        if !selection.ids().contains(album_id) {
            return make(vec![album_id.to_owned()]);
        }
        if draw.picked.is_none() {
            draw.picked = make(selection.targets(album_id));
        }
        draw.picked.clone()
    }

    #[expect(clippy::too_many_arguments, reason = "one card of one draw")]
    fn card(
        &mut self,
        position: usize,
        row_top: f64,
        appearance: &BridgeAlbumAppearance,
        to: Axes,
        draw: &mut Draw<H>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Placed {
        let frame = self.frame.as_ref().expect("a card belongs to a frame");
        let card = frame.listed.card(position, appearance);
        let order = frame.listed.order.clone();
        // A flat grid's cards are in no artist's group, and neither is its
        // open section.
        let open =
            self.album.as_ref() == Some(&card.album_id) && card.section_id == frame.open_section;
        let moved = MotionKey::Card(card.clone());
        let at = self.pose(moved, SlotPlace::Card(position), to, window);
        let (origin, width) = (point(px(at[0]), px(at[1])), px(at[2]));
        let key = SlotKey::Card(card.clone());
        let mut slot = draw.before.remove(&key).unwrap_or_else(|| Slot::new(cx));
        // A moving card's words are cut to the width it moves to, and its
        // lines cut what doesn't fit meanwhile.
        let (title, artist, year, lines) =
            self.words(&mut slot, appearance, draw.card_width, draw, window, cx);
        let side = GpuiAlbumTile::cover_side(width);
        let cover = appearance.album.cover.as_ref();
        // A moving card asks for the picture of the size it moves to.
        let asked = GpuiAlbumTile::cover_side(draw.card_width);
        slot.follow_cover(&key, &self.look.images, cover, asked, draw.scale, cx);
        let selected = self.stores.selection.read(cx).ids().contains(&card.album_id);
        let drag = self.drag(&card.album_id, draw, cx);
        let strings = self.look.strings.read(cx);
        let translation: SharedString = strings.locales().translation().into();
        let elsewhere: SharedString = text!(strings, Localizable, "Not on this device").into();
        let retry: SharedString = text!(strings, Localizable, "Try loading the image again").into();
        let retry_help: SharedString =
            text!(strings, Localizable, "Could not load the image. Click to try again.").into();
        let tile = GpuiAlbumTile {
            title: title.clone(),
            artist: artist.clone(),
            year: year.clone(),
            cover: slot.cover.as_ref().and_then(|load| load.image().cloned()),
            open,
            selected,
            unplayable: appearance.primary_release_unplayable,
        };
        let options: SharedString = text!(strings, Localizable, "Album options").into();
        let failed = slot.cover.as_ref().is_some_and(|load| load.failed());
        let focus = slot.focus.clone();
        let retry_focus = slot.retry_focus.clone();
        let options_focus = slot.options_focus.clone();
        let anchor = slot.anchor.clone();
        self.slots.insert(key.clone(), slot);
        let theme = draw.theme;
        let height = GpuiAlbumTile::height(width, artist.is_some());
        let layout = GpuiAlbumTile::frames(width, artist.is_some());
        let word = |id: &'static str, words: SharedString, frame: Bounds<Pixels>| {
            div()
                .id(id)
                .role(gpui::Role::Label)
                .aria_label(words)
                .absolute()
                .left(frame.origin.x)
                .top(frame.origin.y)
                .w(frame.size.width)
                .h(frame.size.height)
        };
        let control = Control::new(key.element_id("album-card"), title.clone(), &focus);
        let grid = cx.weak_entity();
        let hovered = card.clone();
        let mut view = control
            .element(
                div().w(width).h(height).relative().rounded(ThemeRadius::CARD),
                gpui::Role::Group,
                theme,
            )
            .aria_selected(selected)
            .aria_expanded(open)
            .on_hover(cx.listener(move |grid, over: &bool, _, cx| {
                if *over {
                    grid.hovered = Some(hovered.clone());
                    cx.notify();
                } else if grid.hovered.as_ref() == Some(&hovered) {
                    grid.hovered = None;
                    cx.notify();
                }
            }))
            .child(Rc::new(tile.clone()).drawing(width, theme, lines))
            .child(
                word("title", title, layout.title)
                    .when(appearance.primary_release_unplayable, |title| {
                        title.tooltip(help_tip(elsewhere, theme))
                    }),
            )
            .children(
                artist.zip(layout.artist).map(|(artist, frame)| word("artist", artist, frame)),
            )
            .children(year.map(|year| word("year", year, layout.year)));
        if failed {
            let grid = grid.clone();
            let key = key.clone();
            let art = Artwork {
                selected: open,
                shadow: Some(ArtworkShadow::Tile),
                ..Artwork::square(side, theme)
            };
            let control = Control::new(key.element_id("album-card-retry"), retry, &retry_focus);
            view = view.child(
                div().absolute().top(ThemeSpace::COMPACT).left(ThemeSpace::COMPACT).child(
                    art.retry_tile(control, retry_help, cx, move |_, cx| {
                        drop(grid.update(cx, |grid, cx| grid.retry_cover(&key, cx)));
                    }),
                ),
            );
        }
        let button = Control::new(key.element_id("album-card-options"), options, &options_focus);
        view = view.child(anchor.record()).child(GpuiAlbumTile::options_button(
            button,
            self.hovered.as_ref() == Some(&card),
            self.stores.stack.clone(),
            self.card_entries(&card.album_id, &order, true),
            theme,
        ));
        let view_menu = ContextMenu {
            stack: self.stores.stack.clone(),
            focus: focus.clone(),
            anchor,
            entries: self.card_entries(&card.album_id, &order, false),
        };
        let mut view = view_menu.attach(view);
        if let Some(drag) = drag {
            let translation = translation.clone();
            view = view.on_drag(drag, move |_, _, _, cx| {
                cx.new(|_| DragPreview {
                    tile: tile.clone(),
                    width,
                    theme,
                    translation: translation.clone(),
                })
            });
        }
        let mut semantics = Semantics::new(ShotRole::Button, "Button");
        semantics.label = Some(control.label.to_string());
        let drawn = DrawnAt { position, row_top, order, picked: selected, open };
        let element = control
            .action(view, false, move |window, cx| {
                let modifiers = window.modifiers();
                let (card, drawn) = (card.clone(), drawn.clone());
                drop(grid.update(cx, |grid, cx| grid.press(card, drawn, modifiers, cx)));
            })
            .observed(semantics, cx);
        Placed::new(Bounds::new(origin, size(width, height)), element, true)
    }

    /// The lines of a card's menu, on the albums it stands for when it opens.
    fn card_entries(&self, album_id: &str, order: &AlbumOrder, set_apart_play: bool) -> MenuLines {
        let selection = self.stores.selection.clone();
        let strings = self.look.strings.clone();
        let command = self.command.clone();
        let (album_id, order) = (album_id.to_owned(), order.clone());
        Rc::new(move |cx| {
            let album_ids = selection.read(cx).targets(&album_id);
            let targets = AlbumTargets { album_ids, order: order.clone() };
            card_menu(targets, set_apart_play, &command, strings.read(cx))
        })
    }

    /// The scroll bar's thumb, shown while the pointer is over the grid.
    fn thumb(
        &mut self,
        view: gpui::Size<Pixels>,
        theme: GpuiTheme,
        cx: &mut Context<Self>,
    ) -> Option<Placed> {
        if !self.pointer_over {
            return None;
        }
        let (top, height) = self.frame.as_ref()?.thumb(self.offset)?;
        let grid = cx.weak_entity();
        let element = div()
            .id("album-grid-thumb")
            .w(THUMB_WIDTH)
            .h(px(height as f32))
            .rounded(THUMB_WIDTH / 2.)
            .bg(theme.color(GpuiThemeColor::HAIRLINE_STRONG))
            .on_drag(ThumbDrag, move |_, held, _, cx| {
                drop(grid.update(cx, |grid, _| grid.thumb_grab = held.y));
                cx.new(|_| gpui::Empty)
            })
            .into_any_element();
        let bounds = Bounds::new(
            point(view.width - THUMB_WIDTH - ThemeSpace::LINE, px(top as f32)),
            size(THUMB_WIDTH, px(height as f32)),
        );
        Some(Placed { layer: Layer::Thumb, ..Placed::new(bounds, element, false) })
    }
}

/// Whether a view of `height` shows any of a detail at `at` or of its shadow.
fn in_view([_, top, _, detail, _]: Axes, height: f64) -> bool {
    f64::from(top) < height && f64::from(top + detail) + DETAIL_SHADOW_REACH > 0.
}

/// The still square that stands where the cover goes, at a list position
/// whose row the list hasn't read.
fn placeholder<H>(position: usize, at: Axes, draw: &Draw<H>) -> Placed {
    let side = GpuiAlbumTile::cover_side(px(at[2]));
    let square = GpuiPlaceholderLine { size: size(side, side), radius: ThemeRadius::COVER };
    let element = div()
        .id(("album-card-placeholder", position))
        .debug_selector(move || format!("album-card-placeholder-{position}"))
        .p(ThemeSpace::COMPACT)
        .child(square.element(draw.theme))
        .into_any_element();
    Placed::new(bounds_of(at), element, true)
}

/// The bounds of a slot at `at`.
fn bounds_of([left, top, width, height, _]: Axes) -> Bounds<Pixels> {
    Bounds::new(point(px(left), px(top)), size(px(width), px(height)))
}

fn cover_source(image: BridgeImageRef) -> ImageContent {
    ImageContent::Picture(BridgeCoverImageSource::Library { image })
}
