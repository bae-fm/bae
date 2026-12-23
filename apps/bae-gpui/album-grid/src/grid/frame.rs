//! What one draw of the grid draws: the rows the list says it has, the anchor's
//! place in them and the cards near the view.

use std::{collections::BTreeMap, ops::Range, rc::Rc};

use bae_gpui_bae_kit::{BridgeAlbumAppearance, BridgeAlbumPlace, BridgeLibraryBrowseSection};
use bae_gpui_bae_kit_services::{AlbumCard, AlbumGridFacts, AlbumGrouping, ImageCore};
use gpui::{px, Context, Pixels, Size, Window};

use super::{
    cards,
    detail::{MeasuredDetail, ShownDetail},
    AlbumGridScrolled, GpuiAlbumGrid,
};
use crate::{
    layout::ROW_GAP, AlbumGridAnchor, AlbumGridCarry, AlbumGridChange, AlbumGridDetailCard,
    AlbumGridDetailPlace, AlbumGridLoaded, AlbumGridMetrics, AlbumGridPlaced, AlbumGridRows,
    AlbumOrder, AlbumPlaceReads, AlbumPlaceRequest,
};

/// The space below the last row.
const BOTTOM_PADDING: f64 = 16.;
/// The shortest the scroll bar's thumb gets.
const THUMB_MINIMUM: f64 = 32.;

/// What the list's answers say its rows are.
#[derive(Clone)]
pub(super) struct Listed {
    pub order: AlbumOrder,
    pub count: usize,
    pub every_card_shows_artist_line: bool,
    /// The artists' groups of a grouped grid, with the list's revision of
    /// them.
    pub sections: Option<(u64, Rc<[BridgeLibraryBrowseSection]>)>,
}

impl Listed {
    /// Whether `other` has the same rows, at any width of the same columns.
    pub(super) fn same_rows(&self, other: &Self) -> bool {
        self.order == other.order
            && self.count == other.count
            && self.every_card_shows_artist_line == other.every_card_shows_artist_line
            && self.sections.as_ref().map(|sections| sections.0)
                == other.sections.as_ref().map(|sections| sections.0)
    }

    /// How these rows differ from the `drawn` frame's.
    fn change_from(&self, drawn: Option<&Frame>) -> AlbumGridChange {
        match drawn {
            Some(frame) if frame.listed.order != self.order => AlbumGridChange::Order,
            Some(frame) if frame.listed.same_rows(self) => AlbumGridChange::Same,
            _ => AlbumGridChange::Albums,
        }
    }

    /// The artist whose group holds `position`.
    fn section_at(&self, position: usize) -> Option<&str> {
        let (_, sections) = self.sections.as_ref()?;
        let index = sections.partition_point(|section| {
            section.first_position + section.album_count <= position as u64
        });
        let section = sections.get(index)?;
        (section.first_position <= position as u64).then_some(section.id.as_str())
    }

    pub(super) fn card(&self, position: usize, appearance: &BridgeAlbumAppearance) -> AlbumCard {
        AlbumCard {
            album_id: appearance.album.id.clone(),
            section_id: self.section_at(position).map(str::to_owned),
        }
    }
}

pub(super) struct Frame {
    pub listed: Listed,
    pub rows: AlbumGridRows,
    /// The view's height.
    pub height: f64,
    /// Whether the side pane was open beside these rows.
    pub side_pane_open: bool,
    pub cards: BTreeMap<usize, BridgeAlbumAppearance>,
    /// The artist whose group core places the open album's card in, when the
    /// grid groups by artist.
    pub open_section: Option<String>,
}

impl Frame {
    /// The card at `position`, once its row has loaded.
    pub(super) fn card_at(&self, position: usize) -> Option<AlbumCard> {
        Some(self.listed.card(position, self.cards.get(&position)?))
    }

    fn content_height(&self) -> f64 {
        self.rows.height() + BOTTOM_PADDING
    }

    pub(super) fn max_offset(&self) -> f64 {
        (self.content_height() - self.height).max(0.)
    }

    /// The scroll bar's thumb at `offset`, as its top and height, when the
    /// rows are taller than the view.
    pub(super) fn thumb(&self, offset: f64) -> Option<(f64, f64)> {
        let max = self.max_offset();
        if max <= 0. {
            return None;
        }
        let height =
            (self.height * self.height / self.content_height()).max(THUMB_MINIMUM).min(self.height);
        Some((offset / max * (self.height - height), height))
    }

    /// The offset at which the thumb's top stands at `top`.
    pub(super) fn offset_of_thumb(&self, top: f64) -> f64 {
        match self.thumb(0.) {
            Some((_, height)) if self.height > height => {
                top / (self.height - height) * self.max_offset()
            }
            _ => 0.,
        }
    }
}

/// The rows of `listed` at `metrics`, from `drawn`'s rows where they are the
/// same ones, which needs no pass over the list.
fn rows(listed: &Listed, metrics: AlbumGridMetrics, drawn: Option<&Frame>) -> AlbumGridRows {
    let kept = drawn
        .filter(|frame| frame.listed.same_rows(listed))
        .and_then(|frame| frame.rows.resized(metrics));
    if let Some(rows) = kept {
        return rows;
    }
    let heights = cards::row_heights();
    match &listed.sections {
        Some((_, sections)) => AlbumGridRows::grouped(metrics, heights, sections),
        None => {
            AlbumGridRows::flat(metrics, heights, listed.count, listed.every_card_shows_artist_line)
        }
    }
}

impl<H: ImageCore> GpuiAlbumGrid<H> {
    /// The rows the list's answers say it has, once they all answer the
    /// request asked last.
    fn listed(&self, cx: &Context<Self>) -> Option<Listed> {
        let list = self.stores.list.read(cx);
        if !list.answers_the_request() {
            return None;
        }
        let AlbumGridFacts { grouped, every_card_shows_artist_line } = list.count()?.extra;
        let sort = self.stores.slot.read(cx).shown_sort()?.bridge();
        let sections = if grouped {
            let revision = list.sections_revision();
            let kept = self
                .frame
                .as_ref()
                .and_then(|frame| frame.listed.sections.as_ref())
                .filter(|sections| sections.0 == revision);
            Some(match kept {
                Some(sections) => sections.clone(),
                None => (revision, Rc::from(list.sections()?.as_slice())),
            })
        } else {
            None
        };
        Some(Listed {
            order: AlbumOrder { sort, grouping: AlbumGrouping { by_artist: grouped } },
            count: list.position_count(),
            every_card_shows_artist_line,
            sections,
        })
    }

    pub(super) fn place_request(order: &AlbumOrder, card: AlbumCard) -> AlbumPlaceRequest {
        AlbumPlaceRequest { order: order.clone(), card }
    }

    /// The read of where the open album's card is in `order`.
    fn open_request(&self, order: &AlbumOrder) -> Option<AlbumPlaceRequest> {
        Some(Self::place_request(order, self.open_card()?))
    }

    /// Where core places the open album's card in `order`: none while core has
    /// not placed it, or when its read failed, which the grid has shown.
    pub(super) fn open_place<'a>(
        &self,
        order: &AlbumOrder,
        cx: &'a gpui::App,
    ) -> Option<&'a BridgeAlbumPlace> {
        self.places.read(cx).answer(&self.open_request(order)?)?.as_ref().ok()?.as_ref()
    }

    /// The read of where the card under the drawn detail is in `order`.
    fn detail_request(&self, order: &AlbumOrder) -> Option<AlbumPlaceRequest> {
        Some(Self::place_request(order, self.shown.as_ref()?.card().clone()))
    }

    /// The cards whose details the grid shows: the open album's, and the one
    /// under the drawn detail when that is another.
    fn detail_cards(&self) -> Vec<AlbumCard> {
        let open = self.open_card();
        let drawn = self
            .shown
            .as_ref()
            .map(ShownDetail::card)
            .filter(|drawn| Some(*drawn) != open.as_ref())
            .cloned();
        open.into_iter().chain(drawn).collect()
    }

    /// The card the list's window is to mark for the detail of `card` in
    /// `order`. A card of the flat grid has no section. Grouped by artist, the
    /// section is the one of core's place of the card, or before core answers,
    /// the card's own, and there is no card to mark while neither says.
    fn marked_card(
        &self,
        order: &AlbumOrder,
        card: &AlbumCard,
        cx: &gpui::App,
    ) -> Option<AlbumCard> {
        let section_id = if order.grouping.by_artist {
            let of_place = match placed(self.places.read(cx), order, card) {
                AlbumGridPlaced::At(place) => place.section_id,
                AlbumGridPlaced::Unanswered | AlbumGridPlaced::Unread | AlbumGridPlaced::Gone => {
                    None
                }
            };
            Some(of_place.or_else(|| card.section_id.clone())?)
        } else {
            None
        };
        Some(AlbumCard { album_id: card.album_id.clone(), section_id })
    }

    /// Where `rows`, in `order`, which differ from the drawn ones by `change`,
    /// are to have the detail of `card`.
    pub(super) fn detail_place(
        &self,
        order: &AlbumOrder,
        rows: &AlbumGridRows,
        change: AlbumGridChange,
        card: &AlbumCard,
        cx: &gpui::App,
    ) -> AlbumGridDetailPlace {
        let list = self.stores.list.read(cx);
        let known = AlbumGridDetailCard {
            place: placed(self.places.read(cx), order, card),
            window: self.marked_card(order, card, cx).and_then(|marked| list.window_mark(&marked)),
            has_drawn_detail: self.shown.as_ref().is_some_and(|shown| shown.card() == card),
        };
        AlbumGridDetailPlace::of(known, change, rows, list.read_error().is_some())
    }

    /// Whether core's latest places change what the grid draws.
    pub(super) fn places_change_the_draw(&self, cx: &gpui::App) -> bool {
        if self.waiting {
            return true;
        }
        let Some(frame) = &self.frame else { return false };
        let order = &frame.listed.order;
        let place = self.open_place(order, cx);
        if frame.open_section.as_ref() != place.and_then(|place| place.section_id.as_ref()) {
            return true;
        }
        // Another detail may show, or the drawn one moves.
        let open = self.open_request(order);
        if open.as_ref().is_some_and(|open| {
            Some(&open.card) != self.shown.as_ref().map(ShownDetail::card)
                && self.places.read(cx).answer(open).is_some()
        }) {
            return true;
        }
        if self.shown.as_ref().is_some_and(|shown| {
            let place =
                self.detail_place(order, &frame.rows, AlbumGridChange::Same, shown.card(), cx);
            place != AlbumGridDetailPlace::At(shown.position())
        }) {
            return true;
        }
        let Some(anchor) = &self.anchor else { return false };
        let Some(card) = anchor.card() else { return false };
        let request = Self::place_request(order, card.clone());
        matches!(
            self.places.read(cx).answer(&request),
            Some(Ok(Some(place))) if place.position as usize != anchor.position()
        )
    }

    /// Follow core's places in the order about to be drawn, of the card on top,
    /// of the open album's card and of the card under the drawn detail, and in
    /// the order drawn now of the open album's card, and mark the detail cards
    /// in the list's window.
    fn follow_places(&mut self, order: &AlbumOrder, cx: &mut Context<Self>) {
        let anchored = self
            .anchor
            .as_ref()
            .and_then(AlbumGridAnchor::card)
            .map(|card| Self::place_request(order, card.clone()));
        let drawn = self.frame.as_ref().map(|frame| &frame.listed.order);
        let wanted: Vec<_> = [
            anchored,
            self.open_request(order),
            self.detail_request(order),
            drawn.and_then(|drawn| self.open_request(drawn)),
        ]
        .into_iter()
        .flatten()
        .collect();
        self.places.update(cx, |places, cx| places.follow(&wanted, cx));
        self.mark_detail_cards(order, cx);
    }

    /// Have the list's window say which of its rows are the detail cards'.
    /// Grouped by artist, a card with no section of its own is marked once
    /// core has placed it, and until then the window keeps the cards it has, so
    /// that it reads again once.
    fn mark_detail_cards(&mut self, order: &AlbumOrder, cx: &mut Context<Self>) {
        let cards = self.detail_cards();
        let places = self.places.read(cx);
        let awaits_section = |card: &AlbumCard| {
            order.grouping.by_artist
                && card.section_id.is_none()
                && places.answer(&Self::place_request(order, card.clone())).is_none()
        };
        if cards.iter().any(awaits_section) {
            return;
        }
        let marks = cards.iter().filter_map(|card| self.marked_card(order, card, cx)).collect();
        self.stores.list.update(cx, |list, _| list.set_marks(marks));
    }

    /// Carry the anchor into the rows of `listed`, which have the detail cards
    /// at `details`.
    fn carry_anchor(
        &mut self,
        listed: &Listed,
        rows: &AlbumGridRows,
        change: AlbumGridChange,
        details: &[(AlbumCard, AlbumGridDetailPlace)],
        cx: &Context<Self>,
    ) -> AlbumGridCarry {
        let list = self.stores.list.read(cx);
        let places = self.places.read(cx);
        let card_at = |position: usize| Some(listed.card(position, list.row(position)?));
        // An anchor on a detail card moves with its detail.
        let place_of = |card: &AlbumCard| match details.iter().find(|(detail, _)| detail == card) {
            Some((_, AlbumGridDetailPlace::At(position))) => {
                AlbumGridPlaced::At(BridgeAlbumPlace {
                    position: *position as u64,
                    section_id: card.section_id.clone(),
                })
            }
            Some((_, AlbumGridDetailPlace::Wait | AlbumGridDetailPlace::Unplaced)) | None => {
                placed(places, &listed.order, card)
            }
        };
        AlbumGridAnchor::carry(
            &mut self.anchor,
            change,
            rows,
            &AlbumGridLoaded { card_at: &card_at, place_of: &place_of },
        )
    }

    /// Lay the rows out in a view of `size`: draw the list's new rows once the
    /// anchor has its place in them, keep the offset on the anchor and tell
    /// the list which rows show.
    pub(super) fn lay(
        &mut self,
        size: Size<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<MeasuredDetail> {
        let width = f64::from(f32::from(size.width));
        let height = f64::from(f32::from(size.height));
        let metrics = AlbumGridMetrics::new(width, self.full_width);
        let next = self.listed(cx).map(|listed| {
            let rows = rows(&listed, metrics, self.frame.as_ref());
            (listed, rows)
        });
        let order = next
            .as_ref()
            .map(|(listed, _)| &listed.order)
            .or_else(|| self.frame.as_ref().map(|frame| &frame.listed.order))
            .cloned();
        // A change keeps the slot on top, also before the person first scrolls.
        if self.anchor.is_none() {
            self.anchor = self.top_slot();
        }
        if let Some(order) = &order {
            self.follow_places(order, cx);
        }
        self.waiting = next.is_none();
        let mut wanted_rows = None;
        if let Some((listed, rows)) = next {
            let change = listed.change_from(self.frame.as_ref());
            // The rows are drawn once the open album's card and the drawn
            // detail's have their places in them, so that no frame lacks
            // either or has a detail under another album. The anchor stays in
            // the drawn rows' positions until then.
            let details: Vec<_> = self
                .detail_cards()
                .into_iter()
                .map(|card| {
                    let place = self.detail_place(&listed.order, &rows, change, &card, cx);
                    (card, place)
                })
                .collect();
            let carried = if details.iter().any(|(_, place)| *place == AlbumGridDetailPlace::Wait) {
                AlbumGridCarry::Wait { position: None }
            } else {
                self.carry_anchor(&listed, &rows, change, &details, cx)
            };
            match carried {
                AlbumGridCarry::Ready => {
                    let cards = BTreeMap::new();
                    let side_pane_open = self.side_pane_open;
                    self.frame = Some(Frame {
                        listed,
                        rows,
                        height,
                        side_pane_open,
                        cards,
                        open_section: None,
                    });
                }
                AlbumGridCarry::Wait { position } => {
                    self.waiting = true;
                    wanted_rows = position.and_then(|position| around(&rows, position, height));
                }
            }
        }
        if self.frame.is_none() {
            // The list reads the rows that fit before it has answered at all.
            let card = metrics.card_width + cards::row_heights().card_text + ROW_GAP;
            let fit = metrics.columns * ((height / card).ceil() as usize + 1);
            self.report(0..fit, cx);
            return None;
        }
        let frame = self.frame.as_mut().expect("the grid has a frame");
        // Rows kept from the list before stand at the view's width too, unless
        // it has other columns.
        if frame.rows.metrics() != metrics {
            if let Some(rows) = frame.rows.resized(metrics) {
                frame.rows = rows;
            }
        }
        let (order, rows) = (frame.listed.order.clone(), frame.rows.clone());
        let open_section = self.open_place(&order, cx).and_then(|place| place.section_id.clone());
        let detail = self.lay_detail(&order, &rows, window, cx);
        self.settle(height, detail.as_ref(), cx);
        let frame = self.frame.as_mut().expect("the grid has a frame");
        frame.open_section = open_section;
        frame.side_pane_open = self.side_pane_open;
        let visible = wanted_rows.or_else(|| {
            let visible = frame.rows.visible_positions(self.offset..self.offset + height);
            // The grid follows a detail on top by its card, whose row stays
            // loaded though it is above the view.
            match self.anchor.as_ref().and_then(AlbumGridAnchor::detail_card_position) {
                Some(card) => {
                    Some(visible.map_or(card..card + 1, |rows| card.min(rows.start)..rows.end))
                }
                None => visible,
            }
        });
        if let Some(visible) = visible {
            self.report(visible, cx);
        }
        detail
    }

    fn report(&mut self, positions: Range<usize>, cx: &mut Context<Self>) {
        self.stores.list.update(cx, |list, _| list.set_visible(positions, None));
    }

    /// Size the frame to the view's height, put the open detail under its card and put
    /// the anchor where it was on screen, as far as the content allows.
    fn settle(&mut self, height: f64, detail: Option<&MeasuredDetail>, cx: &mut Context<Self>) {
        let frame = self.frame.as_mut().expect("the grid has a frame");
        frame.rows = frame.rows.with_detail(detail.map(MeasuredDetail::row));
        frame.height = height;
        // An anchor on a detail these rows don't have moves to its card.
        let stays = self
            .shown
            .as_ref()
            .filter(|_| frame.rows.detail().is_some())
            .map(ShownDetail::album_id);
        AlbumGridAnchor::leave_detail(&mut self.anchor, &frame.rows, stays);
        let offset = self
            .anchor
            .as_ref()
            .and_then(|anchor| anchor.offset(&frame.rows))
            .unwrap_or(self.offset)
            .clamp(0., frame.max_offset());
        if offset != self.offset {
            self.offset = offset;
            let grid = cx.weak_entity();
            // The heading above the grid draws again after this draw.
            cx.defer(move |cx| {
                drop(grid.update(cx, |_, cx| cx.emit(AlbumGridScrolled(px(offset as f32)))));
            });
        }
    }
}

/// What core's latest answer says of where `card` is in `order`.
fn placed(places: &AlbumPlaceReads, order: &AlbumOrder, card: &AlbumCard) -> AlbumGridPlaced {
    let request = AlbumPlaceRequest { order: order.clone(), card: card.clone() };
    match places.answer(&request) {
        None => AlbumGridPlaced::Unanswered,
        Some(Err(_)) => AlbumGridPlaced::Unread,
        Some(Ok(None)) => AlbumGridPlaced::Gone,
        Some(Ok(Some(place))) => AlbumGridPlaced::At(place.clone()),
    }
}

/// The positions of the rows a view of `height` shows around `position`.
fn around(rows: &AlbumGridRows, position: usize, height: f64) -> Option<Range<usize>> {
    let row = rows.row(rows.row_for_position(position)?)?;
    rows.visible_positions((row.top - height).max(0.)..row.top + height)
}
