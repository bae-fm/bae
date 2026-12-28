//! The album grid: the rows of the album list drawn in one element that builds
//! only what is near the view.

mod cards;
mod detail;
mod element;
mod frame;
mod heading;
mod kept;
mod menu;
mod moving;
mod reveal;

pub use cards::AlbumDrag;
pub use menu::{AlbumCardCommand, AlbumTargets};

use std::{collections::HashMap, future::Future, pin::Pin, rc::Rc};

use bae_gpui_bae_kit::unless_released::UpdateUnlessReleased;
use bae_gpui_bae_kit::{
    diagnostics::BugReports, strings::Strings, theme::GpuiWindowTheme, BridgeAlbumAppearance,
    BridgeAlbumGridAnchor, BridgeError, BridgeLibraryBrowseSection, BridgeSortCriterion,
    BridgeSortField,
};
use bae_gpui_bae_kit_services::{
    AlbumCard, AlbumGridFacts, AlbumGrouping, ImageCore, ImageStore, Library, LibraryCalls,
    LibrarySessionHandle, ListFollowedMarkAnswered, PaginatedList,
};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_bae_kit_views::{track_row_bounds::TrackRowBounds, Presentations};
use bae_gpui_components::SidePaneMotion;
use bae_gpui_services::{
    album_grid_selection::AlbumGridSelection,
    browse_list_slot::BrowseListSlot,
    drag_payload::DragSession,
    held_requests::RequestListener,
    ui_store::{self, AlbumReveal, UiStore},
};
use gpui::{
    div, px, AnyElement, AnyView, App, AppContext, Context, Entity, InteractiveElement,
    IntoElement, Pixels, Render, ScrollEvent, StatefulInteractiveElement, Styled, Window, WindowId,
};

use crate::{
    motion::{MotionKey, Posed},
    place_reads::AlbumPlaceAnswered,
    AlbumOrder, AlbumPlaceReads,
};
pub use detail::{detail_back, detail_border};
use detail::{DetailBuilder, DetailView, ShownDetail};
use frame::Frame;
pub use heading::AlbumGridHeading;
use kept::KeptSlot;
use menu::CommandHandler;
use reveal::Reveal;

/// The album list the grid draws.
pub type AlbumGridList = PaginatedList<
    BridgeAlbumAppearance,
    AlbumGridFacts,
    Vec<BridgeLibraryBrowseSection>,
    AlbumCard,
>;

/// The slot that keeps the album list and its sort.
pub type AlbumGridListSlot = BrowseListSlot<
    BridgeSortField,
    BridgeAlbumAppearance,
    AlbumGridFacts,
    Vec<BridgeLibraryBrowseSection>,
>;

/// The open library's album list, with what a press, a drag or a menu of a
/// card changes.
pub struct AlbumGridStores {
    list: Entity<AlbumGridList>,
    slot: Entity<AlbumGridListSlot>,
    selection: Entity<AlbumGridSelection>,
    ui: Entity<UiStore>,
    drag: Rc<DragSession>,
    stack: Entity<Presentations>,
    side_pane: Rc<SidePaneMotion>,
}

impl AlbumGridStores {
    pub fn new(
        list: Entity<AlbumGridList>,
        slot: Entity<AlbumGridListSlot>,
        selection: Entity<AlbumGridSelection>,
        ui: Entity<UiStore>,
        drag: Rc<DragSession>,
        stack: Entity<Presentations>,
        side_pane: Rc<SidePaneMotion>,
    ) -> Self {
        Self { list, slot, selection, ui, drag, stack, side_pane }
    }
}

/// What the grid asks of the view that hosts it.
pub struct AlbumGridHost {
    command: CommandHandler,
    detail: DetailBuilder,
    on_cancel_error: Box<dyn Fn(BridgeError)>,
}

impl AlbumGridHost {
    /// `command` runs what a person picks from a card's menu, `detail` builds
    /// the view of an album's detail and `on_cancel_error` takes the failure
    /// to end a read. A detail view reads its album itself, takes the width it
    /// is given and has no height until it has read what it shows. On every
    /// draw it reports where it prepaints each track's row, so that a reveal
    /// finds it. The grid draws the panel around it.
    pub fn new<V: Render>(
        command: impl Fn(AlbumCardCommand, &mut Window, &mut App) + 'static,
        detail: impl Fn(&str, TrackRowBounds, &mut Window, &mut App) -> Entity<V> + 'static,
        on_cancel_error: impl Fn(BridgeError) + 'static,
    ) -> Self {
        Self {
            command: Rc::new(command),
            detail: Rc::new(move |album, rows, grid, window, cx| {
                let view = detail(album, rows, window, cx);
                // A detail with no height is measured and never prepainted, so the window
                // doesn't know that the grid draws it. The grid follows the detail itself.
                let changes = cx.observe(&view, move |_, cx| cx.notify(grid));
                (AnyView::from(view), changes)
            }),
            on_cancel_error: Box::new(on_cancel_error),
        }
    }
}

/// What the grid draws its cards with.
pub struct AlbumGridLook<H> {
    images: ImageStore<H>,
    strings: Entity<Strings>,
    theme: Entity<GpuiWindowTheme>,
}

impl<H> AlbumGridLook<H> {
    pub fn new(
        images: ImageStore<H>,
        strings: Entity<Strings>,
        theme: Entity<GpuiWindowTheme>,
    ) -> Self {
        Self { images, strings, theme }
    }
}

type Between = Pin<Box<dyn Future<Output = Result<Vec<String>, BridgeError>>>>;
type RangeRead =
    Rc<dyn Fn(Vec<BridgeSortCriterion>, AlbumGrouping, AlbumCard, AlbumCard) -> Between>;

/// A drag of the scroll bar's thumb.
struct ThumbDrag;

/// How a card was drawn: its list position, the top of its row, the order it
/// was drawn in and whether it showed as picked and as open.
#[derive(Clone)]
struct DrawnAt {
    position: usize,
    row_top: f64,
    order: AlbumOrder,
    picked: bool,
    open: bool,
}

pub struct GpuiAlbumGrid<H: ImageCore> {
    stores: AlbumGridStores,
    look: AlbumGridLook<H>,
    unanswered: UnansweredCount,
    /// Whether the grid takes the view's whole width.
    full_width: bool,
    range: RangeRead,
    places: Entity<AlbumPlaceReads>,
    window: WindowId,
    offset: f64,
    /// The heading over the rows, for a grid that has one.
    heading: Option<AlbumGridHeading>,
    anchor: Option<KeptSlot>,
    /// The anchor that the content's end kept a change of the columns' width
    /// from reaching. The next change of the width starts from it. What the
    /// person chooses ends it.
    stopped_short_of: Option<KeptSlot>,
    /// Whether the columns' width changed since a draw last settled the anchor:
    /// a draw that waits takes the new width and settles none.
    width_unsettled: bool,
    /// What the last draw drew, which stays until the next list can be drawn
    /// with the anchor where it was.
    frame: Option<Frame>,
    slots: HashMap<cards::SlotKey, cards::Slot<H>>,
    /// Where the last draw put each slot.
    posed: HashMap<MotionKey, Posed>,
    motion: Option<moving::Moving>,
    hovered: Option<AlbumCard>,
    pointer_over: bool,
    /// How far below the thumb's top the pointer holds it.
    thumb_grab: Pixels,
    /// Whether the last draw kept the rows of the list before it.
    waiting: bool,
    command: CommandHandler,
    /// While the open album is the one the person opened from a card: that
    /// card.
    opened: Option<AlbumCard>,
    album: Option<String>,
    build_detail: DetailBuilder,
    /// The view of the open album's detail.
    detail: Option<DetailView>,
    reveal: Option<Reveal>,
    _reveals: RequestListener<AlbumReveal>,
    /// The detail the rows have, and the card it is under: the open album's,
    /// or while that one has nothing to show yet, the one before.
    shown: Option<ShownDetail>,
    reporter: BugReports,
}

impl<H: ImageCore> GpuiAlbumGrid<H> {
    pub fn new<S: LibrarySessionHandle + LibraryCalls>(
        stores: AlbumGridStores,
        look: AlbumGridLook<H>,
        library: Rc<Library<S>>,
        unanswered: UnansweredCount,
        host: AlbumGridHost,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let places = {
            let library = library.clone();
            let unanswered = unanswered.clone();
            let on_cancel_error = host.on_cancel_error;
            cx.new(|_| {
                AlbumPlaceReads::new(
                    move |request| {
                        library.album_place_reads(
                            request.order.sort.clone(),
                            request.order.grouping,
                            request.card.clone(),
                        )
                    },
                    unanswered,
                    on_cancel_error,
                )
            })
        };
        let reporter = library.reporter().clone();
        let range: RangeRead = Rc::new(move |sort, grouping, from, to| {
            Box::pin(library.album_ids_between(sort, grouping, from, to))
        });
        cx.observe(&stores.list, |_, _, cx| cx.notify()).detach();
        // A grid that keeps the rows of the list before may wait for where
        // the list's window has the card on top.
        cx.subscribe(&stores.list, |grid: &mut Self, _, _: &ListFollowedMarkAnswered, cx| {
            if grid.waiting {
                cx.notify();
            }
        })
        .detach();
        cx.observe(&stores.slot, |_, _, cx| cx.notify()).detach();
        cx.observe(&stores.selection, |_, _, cx| cx.notify()).detach();
        cx.observe(&look.theme, |grid: &mut Self, _, cx| grid.redraw_words(cx)).detach();
        cx.observe(&look.strings, |grid: &mut Self, _, cx| grid.redraw_words(cx)).detach();
        cx.observe(&stores.ui, |grid: &mut Self, ui, cx| {
            let album = ui.read(cx).album_request().map(|request| request.album_id);
            grid.album_changed(album, cx);
        })
        .detach();
        // A place that leaves the anchor where the frame has it changes
        // nothing the grid draws.
        cx.subscribe(&places, |grid: &mut Self, places, answered: &AlbumPlaceAnswered, cx| {
            // The open album has left the list, so its detail closes.
            let AlbumPlaceAnswered(request) = answered;
            if grid.open_card().as_ref() == Some(&request.card)
                && matches!(places.read(cx).answer(request), Some(Ok(None)))
            {
                grid.stores.ui.update(cx, |ui, cx| ui.select_album(None, cx));
            }
            if grid.places_change_the_draw(cx) {
                cx.notify();
            }
        })
        .detach();
        cx.subscribe(&places, |grid: &mut Self, _, error: &BridgeError, cx| {
            ui_store::show_error(&grid.stores.ui, &grid.look.strings, grid.window, error, None, cx);
        })
        .detach();
        let album = stores.ui.read(cx).album_request().map(|request| request.album_id);
        let grid = cx.weak_entity();
        let reveals = stores.ui.update(cx, |ui, cx| {
            ui.album_reveals().listen(
                move |reveal, cx| {
                    grid.update_unless_released(cx, |grid, cx| grid.reveal(reveal, cx));
                },
                cx,
            )
        });
        Self {
            stores,
            look,
            unanswered,
            full_width: false,
            range,
            places,
            window: window.window_handle().window_id(),
            offset: 0.,
            heading: None,
            anchor: None,
            stopped_short_of: None,
            width_unsettled: false,
            frame: None,
            slots: HashMap::new(),
            posed: HashMap::new(),
            motion: None,
            hovered: None,
            pointer_over: false,
            thumb_grab: px(0.),
            waiting: false,
            command: host.command,
            opened: None,
            album,
            build_detail: host.detail,
            detail: None,
            reveal: None,
            _reveals: reveals,
            shown: None,
            reporter,
        }
    }

    /// Follow the library's full-width setting.
    pub fn set_full_width(&mut self, full_width: bool, cx: &mut Context<Self>) {
        if self.full_width != full_width {
            self.full_width = full_width;
            cx.notify();
        }
    }

    /// Where the grid is scrolled to, and the height its last draw scrolls
    /// over.
    #[cfg(feature = "test-utils")]
    pub fn scroll_place(&self) -> Option<(f64, f64)> {
        Some((self.offset, self.frame.as_ref()?.rows.content_height()))
    }

    fn redraw_words(&mut self, cx: &mut Context<Self>) {
        for slot in self.slots.values_mut() {
            slot.forget_words();
        }
        cx.notify();
    }

    /// An album that opens from anywhere but its card ends the picks. Opening
    /// or closing an album also ends the way back to what a change of the width
    /// stopped short of, which an album that closes as it leaves the list or the
    /// library does not.
    fn album_changed(&mut self, album: Option<String>, cx: &mut Context<Self>) {
        if self.album == album {
            return;
        }
        // The page finds its album gone, or core places the card nowhere,
        // whichever read answers first.
        let left = album.is_none()
            && (self.stores.ui.read(cx).open_album_gone() || self.open_album_left(cx));
        if !left {
            self.forget_stop();
        }
        self.album = album;
        self.reveal.take_if(|reveal| self.album.as_deref() != Some(reveal.album_id()));
        self.opened.take_if(|card| self.album.as_ref() != Some(&card.album_id));
        if self.album.is_some() && self.opened.is_none() {
            self.stores.selection.update(cx, |selection, cx| selection.clear(cx));
        }
        cx.notify();
    }

    /// A press of a drawn card. Ctrl picks or unpicks its album, Shift picks
    /// from the last pick to it, and a plain press opens or closes it.
    fn press(
        &mut self,
        card: AlbumCard,
        drawn: DrawnAt,
        modifiers: gpui::Modifiers,
        cx: &mut Context<Self>,
    ) {
        if modifiers.control {
            let picked = !drawn.picked;
            self.stores.selection.update(cx, |selection, cx| selection.set(card, picked, cx));
        } else if modifiers.shift {
            let order = drawn.order;
            let range = self.range.clone();
            let unanswered = self.unanswered.clone();
            let ui = self.stores.ui.clone();
            let strings = self.look.strings.clone();
            let window = self.window;
            self.stores.selection.update(cx, |selection, cx| {
                selection.extend(
                    card,
                    move |from, to| range(order.sort, order.grouping, from, to),
                    &unanswered,
                    move |error, cx| ui_store::show_error(&ui, &strings, window, &error, None, cx),
                    cx,
                );
            });
        } else {
            let open = !drawn.open;
            self.set_card_open(card, drawn, open, cx);
        }
    }

    /// Opens or closes the card's album and ends the picks.
    fn set_card_open(
        &mut self,
        card: AlbumCard,
        drawn: DrawnAt,
        open: bool,
        cx: &mut Context<Self>,
    ) {
        self.reveal = None;
        self.stores.selection.update(cx, |selection, cx| selection.clear(cx));
        // The card stays where it is on screen.
        let at = BridgeAlbumGridAnchor::on_card(drawn.position, self.offset, drawn.row_top);
        self.keep(Some(KeptSlot { at, card: Some(card.clone()) }));
        self.opened = open.then(|| card.clone());
        let album = open.then_some(card.album_id);
        self.stores.ui.update(cx, |ui, cx| ui.select_album(album, cx));
        cx.notify();
    }

    /// The open album's card to ask core about: the one the person opened, or
    /// when they opened the album elsewhere, one in no artist's group, which
    /// core places as the album's first card.
    fn open_card(&self) -> Option<AlbumCard> {
        let album_id = self.album.clone()?;
        Some(self.opened.clone().unwrap_or(AlbumCard { album_id, section_id: None }))
    }

    /// The slot on top of the drawn rows at the grid's offset.
    fn top_slot(&self) -> Option<KeptSlot> {
        let frame = self.frame.as_ref()?;
        self.slot_on_top(&|position| frame.card_at(position))
    }

    /// The slot on top of the rows at the grid's offset, with the album that
    /// `card_at` names at its position.
    fn slot_on_top(&self, card_at: &dyn Fn(usize) -> Option<AlbumCard>) -> Option<KeptSlot> {
        let frame = self.frame.as_ref()?;
        let at = BridgeAlbumGridAnchor::on_top(&frame.rows, self.offset)?;
        let detail = self.shown.as_ref().map(detail::ShownDetail::card);
        KeptSlot::reading(at, card_at, detail, &self.reporter)
    }

    /// The person scrolls to `offset`: the slot then on top is the one the
    /// grid keeps.
    fn scroll_to(&mut self, offset: f64, cx: &mut Context<Self>) {
        let Some(frame) = &self.frame else { return };
        let offset = offset.clamp(0., frame.max_offset());
        if offset == self.offset {
            return;
        }
        self.reveal = None;
        if let Some(motion) = &mut self.motion {
            motion.scroll(offset - self.offset);
        }
        self.offset = offset;
        let top = self.top_slot();
        self.keep(top);
        cx.notify();
    }

    fn wheel(&mut self, event: &ScrollEvent, window: &mut Window, cx: &mut Context<Self>) {
        let delta = event.delta.pixel_delta(window.line_height()).y;
        self.scroll_to(self.offset - f64::from(f32::from(delta)), cx);
    }

    /// What covers the rows' view and listens to the pointer over it: the
    /// wheel, the hover and a drag of the scroll bar's thumb.
    fn listening(&mut self, cx: &mut Context<Self>) -> AnyElement {
        div()
            .id("album-grid")
            .debug_selector(|| "grid-view".into())
            .size_full()
            .on_scroll(cx.listener(Self::wheel))
            .on_hover(cx.listener(|grid, over: &bool, _, cx| {
                grid.pointer_over = *over;
                cx.notify();
            }))
            .on_drag_move::<ThumbDrag>(cx.listener(
                |grid, event: &gpui::DragMoveEvent<ThumbDrag>, _, cx| {
                    let top = event.event.position.y - event.bounds.origin.y - grid.thumb_grab;
                    let Some(frame) = &grid.frame else { return };
                    let offset = frame.offset_of_thumb(f64::from(f32::from(top)));
                    grid.scroll_to(offset, cx);
                },
            ))
            .into_any_element()
    }
}

impl<H: ImageCore> Render for GpuiAlbumGrid<H> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter::render(window, cx);
        element::GridElement::new(cx.entity())
    }
}
