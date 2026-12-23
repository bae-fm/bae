//! The album grid: the rows of the album list drawn in one element that builds
//! only what is near the view.

mod cards;
mod element;
mod frame;
mod menu;

pub use cards::AlbumDrag;
pub use menu::{AlbumCardCommand, AlbumTargets};

use std::{collections::HashMap, future::Future, pin::Pin, rc::Rc};

use bae_gpui_bae_kit::{
    bridge_words::LocalizedFailure, strings::Strings, theme::GpuiWindowTheme,
    BridgeAlbumAppearance, BridgeAlbumsListCountExtra, BridgeError, BridgeLibraryBrowseSection,
    BridgeSortCriterion, BridgeSortField,
};
use bae_gpui_bae_kit_services::{
    AlbumCard, AlbumGridSelection, AlbumGrouping, BrowseListSlot, ImageCore, ImageStore, Library,
    LibraryCalls, LibrarySessionHandle, PaginatedList,
};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_bae_kit_views::Presentations;
use bae_gpui_services::{drag_payload::DragSession, ui_store::UiStore};
use gpui::{
    div, px, App, AppContext, Context, Entity, EventEmitter, InteractiveElement, IntoElement,
    ParentElement, Pixels, Render, ScrollEvent, StatefulInteractiveElement, Styled, Window,
    WindowId,
};

use crate::{place_reads::AlbumPlaceAnswered, AlbumGridAnchor, AlbumOrder, AlbumPlaceReads};
use frame::Frame;
use menu::CommandHandler;

/// The album list the grid draws.
pub type AlbumGridList = PaginatedList<
    BridgeAlbumAppearance,
    String,
    BridgeAlbumsListCountExtra,
    Vec<BridgeLibraryBrowseSection>,
>;

/// The slot that keeps the album list and its sort.
pub type AlbumGridListSlot = BrowseListSlot<
    BridgeSortField,
    BridgeAlbumAppearance,
    BridgeAlbumsListCountExtra,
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
}

impl AlbumGridStores {
    pub fn new(
        list: Entity<AlbumGridList>,
        slot: Entity<AlbumGridListSlot>,
        selection: Entity<AlbumGridSelection>,
        ui: Entity<UiStore>,
        drag: Rc<DragSession>,
        stack: Entity<Presentations>,
    ) -> Self {
        Self { list, slot, selection, ui, drag, stack }
    }
}

/// What the grid asks of the view that hosts it.
pub struct AlbumGridHost {
    command: CommandHandler,
    report_bug: Rc<dyn Fn(&str)>,
    on_cancel_error: Box<dyn Fn(BridgeError)>,
}

impl AlbumGridHost {
    /// `command` runs what a person picks from a card's menu, `report_bug`
    /// reports a bug of the app, and `on_cancel_error` takes the failure to
    /// end a read.
    pub fn new(
        command: impl Fn(AlbumCardCommand, &mut Window, &mut App) + 'static,
        report_bug: impl Fn(&str) + 'static,
        on_cancel_error: impl Fn(BridgeError) + 'static,
    ) -> Self {
        Self {
            command: Rc::new(command),
            report_bug: Rc::new(report_bug),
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

/// The offset the grid's scroll stands at, emitted each time it changes.
pub struct AlbumGridScrolled(pub Pixels);

type Between = Pin<Box<dyn Future<Output = Result<Vec<String>, BridgeError>>>>;
type RangeRead =
    Rc<dyn Fn(Vec<BridgeSortCriterion>, AlbumGrouping, AlbumCard, AlbumCard) -> Between>;

/// A drag of the scroll bar's thumb.
struct ThumbDrag;

/// How a card was drawn: its list position, the top of its row, the order it
/// was drawn in and whether it showed as picked.
#[derive(Clone)]
struct DrawnAt {
    position: usize,
    row_top: f64,
    order: AlbumOrder,
    picked: bool,
}

/// Show a failure of the grid's reads in its window.
fn show_error(
    ui: &Entity<UiStore>,
    strings: &Entity<Strings>,
    window: WindowId,
    error: &BridgeError,
    cx: &mut App,
) {
    let Some(display) = error.display_error(strings.read(cx)) else { return };
    ui.update(cx, |ui, cx| ui.show_error(window, display, None, cx));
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
    anchor: Option<AlbumGridAnchor>,
    /// What the last draw drew, which stays until the next list can be drawn
    /// with the anchor where it was.
    frame: Option<Frame>,
    slots: HashMap<cards::SlotKey, cards::Slot<H>>,
    hovered: Option<AlbumCard>,
    pointer_over: bool,
    /// How far below the thumb's top the pointer holds it.
    thumb_grab: Pixels,
    /// Whether the last draw kept the rows of the list before it.
    waiting: bool,
    command: CommandHandler,
    report_bug: Rc<dyn Fn(&str)>,
    /// While the open album is the one the person opened from a card: that
    /// card, and the grouping its artist's group belongs to.
    opened: Option<(AlbumCard, AlbumGrouping)>,
    album: Option<String>,
}

impl<H: ImageCore> EventEmitter<AlbumGridScrolled> for GpuiAlbumGrid<H> {}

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
        let range: RangeRead = Rc::new(move |sort, grouping, from, to| {
            Box::pin(library.album_ids_between(sort, grouping, from, to))
        });
        cx.observe(&stores.list, |_, _, cx| cx.notify()).detach();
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
        cx.subscribe(&places, |grid: &mut Self, _, _: &AlbumPlaceAnswered, cx| {
            if grid.places_move_the_anchor(cx) {
                cx.notify();
            }
        })
        .detach();
        cx.subscribe(&places, |grid: &mut Self, _, error: &BridgeError, cx| {
            show_error(&grid.stores.ui, &grid.look.strings, grid.window, error, cx);
        })
        .detach();
        let album = stores.ui.read(cx).album_request().map(|request| request.album_id);
        Self {
            stores,
            look,
            unanswered,
            full_width: false,
            range,
            places,
            window: window.window_handle().window_id(),
            offset: 0.,
            anchor: None,
            frame: None,
            slots: HashMap::new(),
            hovered: None,
            pointer_over: false,
            thumb_grab: px(0.),
            waiting: false,
            command: host.command,
            report_bug: host.report_bug,
            opened: None,
            album,
        }
    }

    /// Follow the library's full-width setting.
    pub fn set_full_width(&mut self, full_width: bool, cx: &mut Context<Self>) {
        if self.full_width != full_width {
            self.full_width = full_width;
            cx.notify();
        }
    }

    fn redraw_words(&mut self, cx: &mut Context<Self>) {
        for slot in self.slots.values_mut() {
            slot.forget_words();
        }
        cx.notify();
    }

    /// An album that opens from anywhere but its card ends the picks.
    fn album_changed(&mut self, album: Option<String>, cx: &mut Context<Self>) {
        if self.album == album {
            return;
        }
        self.album = album;
        self.opened.take_if(|(card, _)| self.album.as_ref() != Some(&card.album_id));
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
                    move |error, cx| show_error(&ui, &strings, window, &error, cx),
                    cx,
                );
            });
        } else {
            self.stores.selection.update(cx, |selection, cx| selection.clear(cx));
            // The card stays where it is on screen.
            self.anchor = Some(AlbumGridAnchor::on_card(
                card.clone(),
                drawn.position,
                self.offset,
                drawn.row_top,
            ));
            let grouping = drawn.order.grouping;
            let open = !self.is_open(&card, grouping);
            self.opened = open.then(|| (card.clone(), grouping));
            let album = open.then_some(card.album_id);
            self.stores.ui.update(cx, |ui, cx| ui.select_album(album, cx));
            cx.notify();
        }
    }

    /// Whether `card`, in a grid grouped as `grouping`, is the one the open
    /// album's detail stands under: the card the person opened, or each of
    /// the album's cards when they opened it elsewhere or the grouping has
    /// changed since.
    fn is_open(&self, card: &AlbumCard, grouping: AlbumGrouping) -> bool {
        self.album.as_ref() == Some(&card.album_id)
            && self.opened.as_ref().is_none_or(|(opened, at)| *at != grouping || opened == card)
    }

    /// The person scrolls to `offset`: the slot then on top is the one the
    /// grid keeps.
    fn scroll_to(&mut self, offset: f64, cx: &mut Context<Self>) {
        let Some(frame) = &self.frame else { return };
        let offset = offset.clamp(0., frame.max_offset());
        if offset == self.offset {
            return;
        }
        self.offset = offset;
        self.anchor =
            AlbumGridAnchor::on_top(&frame.rows, offset, &|position| frame.card_at(position));
        cx.emit(AlbumGridScrolled(px(offset as f32)));
        cx.notify();
    }

    fn wheel(&mut self, event: &ScrollEvent, window: &mut Window, cx: &mut Context<Self>) {
        let delta = event.delta.pixel_delta(window.line_height()).y;
        self.scroll_to(self.offset - f64::from(f32::from(delta)), cx);
    }
}

impl<H: ImageCore> Render for GpuiAlbumGrid<H> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        #[cfg(debug_assertions)]
        bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter::render(window, cx);
        let _ = window;
        div()
            .id("album-grid")
            .size_full()
            .relative()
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
            .child(element::GridElement::new(cx.entity()))
    }
}
