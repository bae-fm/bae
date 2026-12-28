//! What one draw of the grid draws: the rows the list says it has, the anchor's
//! place in them and the cards near the view.

use std::{collections::BTreeMap, ops::Range, rc::Rc};

use bae_gpui_bae_kit::{
    BridgeAlbumAppearance, BridgeAlbumGridAnchor, BridgeAlbumGridArea, BridgeAlbumGridCarry,
    BridgeAlbumGridChange, BridgeAlbumGridDetailCard, BridgeAlbumGridDetailPlace,
    BridgeAlbumGridGroup, BridgeAlbumGridGroupPositions, BridgeAlbumGridKeptCard,
    BridgeAlbumGridMetrics, BridgeAlbumGridPlaced, BridgeAlbumGridRows, BridgeAlbumPlace,
    BridgeLibraryBrowseSection, ALBUM_GRID_ROW_GAP,
};
use bae_gpui_bae_kit_services::{AlbumCard, AlbumGridFacts, AlbumGrouping, ImageCore};
use gpui::{Context, Window};

use super::{
    cards,
    detail::{detail_in, MeasuredDetail, ShownDetail},
    kept::KeptSlot,
    AlbumGridList, GpuiAlbumGrid,
};
use crate::{AlbumOrder, AlbumPlaceReads, AlbumPlaceRequest};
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

    /// How these rows differ from the `drawn` ones.
    pub(super) fn change_from(&self, drawn: Option<&Self>) -> BridgeAlbumGridChange {
        match drawn {
            Some(drawn) if drawn.order != self.order => BridgeAlbumGridChange::Order,
            Some(drawn) if drawn.same_rows(self) => BridgeAlbumGridChange::Same,
            _ => BridgeAlbumGridChange::Albums,
        }
    }
}

/// The card at `position` of `list`, once its row has loaded, with its album.
/// Its artist comes from the window that has the row, which names each of an
/// album's cards under another artist. The artists' groups answer apart from
/// the window, so from them two of those cards could take one artist, and with
/// it one element id: the pointer over one of the two would then draw the grid
/// without end.
pub(super) fn loaded_card(
    list: &AlbumGridList,
    position: usize,
) -> Option<(AlbumCard, &BridgeAlbumAppearance)> {
    let appearance = list.row(position)?;
    let section_id = list.window_section_at(position).map(str::to_owned);
    Some((AlbumCard { album_id: appearance.album.id.clone(), section_id }, appearance))
}

pub(super) struct Frame {
    pub listed: Listed,
    pub rows: BridgeAlbumGridRows,
    /// The grid's area, the heading's part included.
    pub area: BridgeAlbumGridArea,
    /// How far the heading had collapsed when these rows were last drawn, from
    /// 0 to 1.
    pub collapse: f64,
    /// Whether the side pane was open beside these rows.
    pub side_pane_open: bool,
    pub cards: BTreeMap<usize, (AlbumCard, BridgeAlbumAppearance)>,
    /// The artist in whose group the open album's card shows as open, when the
    /// grid groups by artist.
    pub open_section: Option<String>,
}

impl Frame {
    /// The card at `position`, once its row has loaded.
    pub(super) fn card_at(&self, position: usize) -> Option<AlbumCard> {
        self.cards.get(&position).map(|(card, _)| card.clone())
    }

    pub(super) fn max_offset(&self) -> f64 {
        self.area.settle(f64::MAX, self.rows.content_height()).offset
    }

    /// The height the rows show in under the heading as the last draw placed
    /// it.
    pub(super) fn view_height(&self) -> f64 {
        self.area.visible_height(self.collapse)
    }

    /// The height the rows show in once the grid has settled at `offset`.
    pub(super) fn settled_view_height(&self, offset: f64) -> f64 {
        view_height_at(self.area, &self.rows, offset)
    }

    /// The scroll bar's thumb at `offset`, as its top and height, when the
    /// rows are taller than the view.
    pub(super) fn thumb(&self, offset: f64) -> Option<(f64, f64)> {
        let max = self.max_offset();
        if max <= 0. {
            return None;
        }
        let view = self.view_height();
        let height = (view * view / self.rows.content_height()).max(THUMB_MINIMUM).min(view);
        Some((offset / max * (view - height), height))
    }

    /// The offset at which the thumb's top stands at `top`.
    pub(super) fn offset_of_thumb(&self, top: f64) -> f64 {
        let view = self.view_height();
        match self.thumb(0.) {
            Some((_, height)) if view > height => top / (view - height) * self.max_offset(),
            _ => 0.,
        }
    }
}

/// The rows of `listed` at `metrics`, from `drawn`'s rows where they are the
/// same ones, which needs no pass over the list.
fn rows(
    listed: &Listed,
    metrics: BridgeAlbumGridMetrics,
    drawn: Option<&Frame>,
) -> BridgeAlbumGridRows {
    let kept = drawn
        .filter(|frame| frame.listed.same_rows(listed))
        .and_then(|frame| frame.rows.resized(metrics));
    if let Some(rows) = kept {
        return rows;
    }
    let heights = cards::row_heights();
    match &listed.sections {
        Some((_, sections)) => {
            BridgeAlbumGridRows::grouped(metrics, heights, sections.iter().map(group))
        }
        None => BridgeAlbumGridRows::flat(
            metrics,
            heights,
            listed.count,
            listed.every_card_shows_artist_line,
        ),
    }
}

/// The list positions of an artist's group.
fn group_positions(section: &BridgeLibraryBrowseSection) -> BridgeAlbumGridGroupPositions {
    BridgeAlbumGridGroupPositions {
        first_position: section.first_position,
        album_count: section.album_count,
    }
}

/// What the rows take of an artist's group.
fn group(section: &BridgeLibraryBrowseSection) -> BridgeAlbumGridGroup<'_> {
    BridgeAlbumGridGroup {
        section_id: &section.id,
        positions: group_positions(section),
        artist_lines: &section.artist_lines,
    }
}

/// The list positions a draw asks the list for.
pub(super) struct Wanted {
    /// Those the view shows.
    visible: Range<usize>,
    /// Those, and the ones of the cards the draw before showed.
    kept: Range<usize>,
}

impl Wanted {
    /// Want `positions` too, which the view shows as well.
    pub(super) fn cover(&mut self, positions: Range<usize>) {
        let covering =
            |range: &Range<usize>| range.start.min(positions.start)..range.end.max(positions.end);
        self.visible = covering(&self.visible);
        self.kept = covering(&self.kept);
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
        let AlbumGridFacts { grouped, every_card_shows_artist_line, .. } = list.count()?.extra;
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

    /// Whether core places the open album's card nowhere in the drawn order.
    pub(super) fn open_album_left(&self, cx: &gpui::App) -> bool {
        self.frame
            .as_ref()
            .and_then(|frame| self.open_request(&frame.listed.order))
            .is_some_and(|open| matches!(self.places.read(cx).answer(&open), Some(Ok(None))))
    }

    /// The group whose card of the open album shows as open: the one the album's drawn detail
    /// stands in, or until the grid draws that detail, the one core places the card in.
    fn open_section<'a>(&'a self, order: &AlbumOrder, cx: &'a gpui::App) -> Option<&'a str> {
        let drawn =
            self.shown.as_ref().filter(|shown| self.album.as_deref() == Some(shown.album_id()));
        match drawn {
            Some(drawn) => drawn.section_id(),
            None => self.open_place(order, cx)?.section_id.as_deref(),
        }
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

    /// Where `rows`, in `order`, which differ from the drawn ones by `change`,
    /// are to have the detail of `card`.
    fn detail_place(
        &self,
        order: &AlbumOrder,
        rows: &BridgeAlbumGridRows,
        change: BridgeAlbumGridChange,
        card: &AlbumCard,
        cx: &gpui::App,
    ) -> BridgeAlbumGridDetailPlace {
        let list = self.stores.list.read(cx);
        let known = BridgeAlbumGridDetailCard {
            place: placed(self.places.read(cx), order, card),
            window: list.window_mark(card),
            has_drawn_detail: self.shown.as_ref().is_some_and(|shown| shown.card() == card),
        };
        BridgeAlbumGridDetailPlace::of(
            known,
            change == BridgeAlbumGridChange::Order,
            rows.position_count() as u64,
            list.read_error().is_some(),
        )
    }

    /// Whether core's latest places change what the grid draws.
    pub(super) fn places_change_the_draw(&self, cx: &gpui::App) -> bool {
        if self.waiting {
            return true;
        }
        let Some(frame) = &self.frame else { return false };
        let order = &frame.listed.order;
        if frame.open_section.as_deref() != self.open_section(order, cx) {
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
            let place = self.detail_place(
                order,
                &frame.rows,
                BridgeAlbumGridChange::Same,
                shown.card(),
                cx,
            );
            place != BridgeAlbumGridDetailPlace::At(shown.position() as u64)
        }) {
            return true;
        }
        let Some(KeptSlot { at, card: Some(card) }) = &self.anchor else { return false };
        let request = Self::place_request(order, card.clone());
        matches!(
            self.places.read(cx).answer(&request),
            Some(Ok(Some(place))) if place.position as usize != at.slot.position()
        )
    }

    /// Follow core's places in the order about to be drawn, of the card on top,
    /// of the one a change of the width stopped short of, of the open album's
    /// card and of the card under the drawn detail, and in the order drawn now
    /// of the open album's card, and have the list's window mark the rows of
    /// the detail cards and of the card on top.
    fn follow_places(&mut self, order: &AlbumOrder, cx: &mut Context<Self>) {
        let request = |kept: &Option<KeptSlot>| {
            let card = kept.as_ref()?.card.clone()?;
            Some(Self::place_request(order, card))
        };
        let drawn = self.frame.as_ref().map(|frame| &frame.listed.order);
        let wanted: Vec<_> = [
            request(&self.anchor),
            request(&self.stopped_short_of),
            self.open_request(order),
            self.detail_request(order),
            drawn.and_then(|drawn| self.open_request(drawn)),
        ]
        .into_iter()
        .flatten()
        .collect();
        self.places.update(cx, |places, cx| places.follow(&wanted, cx));
        let details = self.detail_cards();
        let kept = self.anchor.as_ref().and_then(|kept| kept.card.clone());
        self.stores.list.update(cx, |list, _| list.set_marks(details, kept));
    }

    /// Where the anchor goes in the rows of `listed` under `area`'s heading,
    /// which have the detail cards at `details`, and whether the grid can draw
    /// them.
    fn carry_anchor(
        &self,
        listed: &Listed,
        rows: &BridgeAlbumGridRows,
        area: &BridgeAlbumGridArea,
        change: BridgeAlbumGridChange,
        details: &[(AlbumCard, BridgeAlbumGridDetailPlace)],
        cx: &Context<Self>,
    ) -> BridgeAlbumGridCarry {
        let Some(KeptSlot { at, card }) = &self.anchor else {
            return BridgeAlbumGridCarry::Keep;
        };
        // A slot whose row had not loaded has no card to carry: it stays on its list position,
        // except where the grid releases it at its top.
        let Some(card) = card else {
            return if BridgeAlbumGridAnchor::released_at_top(change, self.offset) {
                BridgeAlbumGridCarry::Release
            } else {
                BridgeAlbumGridCarry::Keep
            };
        };
        let list = self.stores.list.read(cx);
        let place =
            |card: &AlbumCard| place_in_rows(self.places.read(cx), &listed.order, details, card);
        let kept = BridgeAlbumGridKeptCard {
            anchor: *at,
            placed: place(card),
            window: list.window_mark(card),
            offset: self.offset,
        };
        // The drawn detail stands above the cards after it, so the rows the
        // anchor goes into have it too, under its card's place in them.
        let detail = self.frame.as_ref().and_then(|frame| frame.rows.detail()).and_then(|row| {
            match place(self.shown.as_ref()?.card()) {
                BridgeAlbumGridPlaced::At(position) => Some((position as usize, row.height)),
                BridgeAlbumGridPlaced::Unanswered
                | BridgeAlbumGridPlaced::Unread
                | BridgeAlbumGridPlaced::Gone => None,
            }
        });
        rows.with_detail(detail).carry(kept, change, area)
    }

    /// Put the anchor where `carried` takes it in the rows about to be drawn.
    fn move_anchor(&mut self, carried: BridgeAlbumGridCarry, cx: &Context<Self>) {
        match carried {
            BridgeAlbumGridCarry::Move(at) => {
                let list = self.stores.list.read(cx);
                let card_at = |position: usize| loaded_card(list, position).map(|(card, _)| card);
                let card = self.anchor.as_ref().and_then(|kept| kept.card.as_ref());
                self.anchor = KeptSlot::reading(at, &card_at, card, &self.reporter);
            }
            BridgeAlbumGridCarry::Release => self.anchor = None,
            BridgeAlbumGridCarry::Keep | BridgeAlbumGridCarry::Wait { .. } => {}
        }
    }

    /// The positions the view in `area` is to show of `rows`, in another order
    /// than the drawn ones, with the anchor where `carried` takes it, while
    /// the list's window lacks one of their rows. None once it has them all.
    /// A failed read of the list does not end the wait.
    fn unread_rows(
        &self,
        rows: &BridgeAlbumGridRows,
        carried: BridgeAlbumGridCarry,
        area: BridgeAlbumGridArea,
        cx: &gpui::App,
    ) -> Option<Range<usize>> {
        let list = self.stores.list.read(cx);
        let at = match carried {
            BridgeAlbumGridCarry::Move(at) => Some(at),
            BridgeAlbumGridCarry::Keep => self.anchor.as_ref().map(|kept| kept.at),
            BridgeAlbumGridCarry::Release | BridgeAlbumGridCarry::Wait { .. } => None,
        };
        // `rows` have no detail yet, and a detail on top stands at the same
        // offset as its card moved down past it.
        let stand = area.stand_keeping(at.and_then(|at| at.off_detail(rows)), rows, self.offset);
        let height = area.visible_height(stand.collapse);
        let detail_card = at.and_then(|at| at.slot.detail_card_position());
        let shown = shown_positions(rows, stand.offset, height, detail_card)?;
        shown.clone().any(|position| list.row(position).is_none()).then_some(shown)
    }

    /// Whether the rows of the list's window and the artists' groups `rows`
    /// are laid out from come from different states of the library, so that
    /// the window's rows would stand under other artists. The grid doesn't
    /// wait for them before it has drawn rows, nor while a read of the list
    /// has failed and hasn't answered since.
    fn awaits_groups(&self, rows: &BridgeAlbumGridRows, cx: &gpui::App) -> bool {
        let list = self.stores.list.read(cx);
        self.frame.is_some()
            && list.read_error().is_none()
            && list
                .window_groups()
                .is_some_and(|(groups, end)| !rows.agrees_with_window(groups, end))
    }

    /// Lay the rows out in an `area` `width` points wide: draw the list's new rows once the
    /// anchor has its place in them, and those of another order once the window has the ones
    /// the view is to show, and keep the offset on the anchor. Gives the open detail, and what
    /// [`Self::ask_for_rows`] asks the list for, none while there is nothing to ask.
    pub(super) fn lay(
        &mut self,
        width: f64,
        area: BridgeAlbumGridArea,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> (Option<MeasuredDetail>, Option<Wanted>) {
        let metrics = BridgeAlbumGridMetrics::new(width, self.full_width);
        let resized = self.frame.as_ref().is_some_and(|frame| frame.rows.metrics() != metrics);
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
        // A list in another order ends the way back to what a change of the
        // width stopped short of, and a change of the width drawn with it
        // begins none.
        let drawn = self.frame.as_ref().map(|frame| &frame.listed);
        let reordered = next
            .as_ref()
            .is_some_and(|(listed, _)| listed.change_from(drawn) == BridgeAlbumGridChange::Order);
        if reordered {
            self.forget_stop();
        }
        self.width_unsettled |= resized && !reordered;
        if let (true, Some(order), Some(frame)) = (resized, &order, &self.frame) {
            let rows = next.as_ref().map_or(&frame.rows, |(_, rows)| rows).clone();
            self.width_changes(order, &rows, cx);
        }
        if let Some(order) = &order {
            self.follow_places(order, cx);
        }
        // The rows drawn last have the detail, so this reads them before the
        // new rows replace them.
        let keeps_scroll = self.reveals_into_shown_detail();
        // The detail view reports its tracks' rows again as this draw
        // prepaints it.
        if let Some(detail) = &self.detail {
            detail.track_rows().clear();
        }
        self.waiting = next.is_none();
        let mut wanted_rows = None;
        // Where the rows about to be drawn have the detail cards.
        let mut details = Vec::new();
        let mut awaits_detail = false;
        if let Some((listed, rows)) = next {
            let change = listed.change_from(self.frame.as_ref().map(|frame| &frame.listed));
            // The rows are drawn once the open album's card and the drawn
            // detail's have their places in them, so that no frame lacks
            // either or has a detail under another album. The anchor stays in
            // the drawn rows' positions until then.
            details = self
                .detail_cards()
                .into_iter()
                .map(|card| {
                    let place = self.detail_place(&listed.order, &rows, change, &card, cx);
                    (card, place)
                })
                .collect();
            awaits_detail =
                details.iter().any(|(_, place)| *place == BridgeAlbumGridDetailPlace::Wait);
            let carried = if awaits_detail || self.awaits_groups(&rows, cx) {
                BridgeAlbumGridCarry::Wait { position: None }
            } else {
                self.carry_anchor(&listed, &rows, &area, change, &details, cx)
            };
            match carried {
                BridgeAlbumGridCarry::Keep
                | BridgeAlbumGridCarry::Move(_)
                | BridgeAlbumGridCarry::Release => {
                    // The list of a new order reads from its top, so the rows on screen at
                    // the anchor's place can end past its window.
                    let unread = match change {
                        BridgeAlbumGridChange::Order => self.unread_rows(&rows, carried, area, cx),
                        BridgeAlbumGridChange::Same | BridgeAlbumGridChange::Albums => None,
                    };
                    if unread.is_some() {
                        self.waiting = true;
                        wanted_rows = unread;
                    } else {
                        self.move_anchor(carried, cx);
                        let cards = BTreeMap::new();
                        let side_pane_open = self.stores.side_pane.is_open();
                        self.frame = Some(Frame {
                            listed,
                            rows,
                            area,
                            collapse: 0.,
                            side_pane_open,
                            cards,
                            open_section: None,
                        });
                    }
                }
                BridgeAlbumGridCarry::Wait { position } => {
                    self.waiting = true;
                    let height = view_height_at(area, &rows, self.offset);
                    wanted_rows =
                        position.and_then(|position| around(&rows, position as usize, height));
                }
            }
        }
        if self.frame.is_none() {
            // The list reads the rows that fit before it has answered at all.
            let card = metrics.card_width + cards::row_heights().card_text + ALBUM_GRID_ROW_GAP;
            let height = area.visible_height(0.);
            let fit = metrics.columns as usize * ((height / card).ceil() as usize + 1);
            self.report(0..fit, cx);
            return (None, None);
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
        // A reveal gives the anchor a position in the rows about to be drawn,
        // so it waits while those rows do.
        if !self.waiting {
            self.follow_reveal(&order, &details, keeps_scroll, cx);
        }
        let detail = self.lay_detail(&order, &rows, &details, window, cx);
        self.settle(area, detail.as_ref(), cx);
        let open_section = self.open_section(&order, cx).map(str::to_owned);
        let frame = self.frame.as_mut().expect("the grid has a frame");
        let height = frame.settled_view_height(self.offset);
        frame.open_section = open_section;
        frame.side_pane_open = self.stores.side_pane.is_open();
        let visible = wanted_rows.or_else(|| {
            let detail_card =
                self.anchor.as_ref().and_then(|kept| kept.at.slot.detail_card_position());
            shown_positions(&frame.rows, self.offset, height, detail_card)
        });
        // While a detail waits for its place, the list keeps the rows it reads.
        // No answer the wait is for depends on them, and asking for the drawn
        // rows' positions would take the list off the rows the anchor asked
        // for, which the next draw asks for again.
        let wanted = visible.filter(|_| !awaits_detail).map(|visible| {
            // A card that a long scroll left more than a view away is not on its way out
            // of this one, and keeping its row would ask for every row in between.
            let near = visible.start.saturating_sub(visible.len())..visible.end + visible.len();
            let kept = self
                .posed
                .values()
                .filter(|posed| posed.shows(height))
                .filter_map(|posed| posed.place.card_position())
                .filter(|position| near.contains(position))
                .fold(visible.clone(), |kept, position| {
                    kept.start.min(position)..kept.end.max(position + 1)
                });
            Wanted { visible, kept }
        });
        (detail, wanted)
    }

    /// Ask the list for the rows this draw wants. While the cards `move`, it
    /// keeps the rows of those the draw before showed too, which may be on
    /// their way out of view.
    pub(super) fn ask_for_rows(&mut self, wanted: Wanted, moves: bool, cx: &mut Context<Self>) {
        self.report(if moves { wanted.kept } else { wanted.visible }, cx);
    }

    fn report(&mut self, positions: Range<usize>, cx: &mut Context<Self>) {
        self.stores.list.update(cx, |list, _| list.set_visible(positions, None));
    }

    /// Size the frame to the grid's area, put the open detail under its card and put
    /// the anchor where it was on screen, as far as the content allows. Where
    /// it does not, another slot becomes the anchor (`anchor_at_stop`).
    fn settle(
        &mut self,
        area: BridgeAlbumGridArea,
        detail: Option<&MeasuredDetail>,
        cx: &gpui::App,
    ) {
        let frame = self.frame.as_mut().expect("the grid has a frame");
        frame.rows = frame.rows.with_detail(detail.map(MeasuredDetail::row));
        frame.area = area;
        // An anchor on a detail these rows don't have moves to its card.
        let stays = detail_in(&frame.rows, self.shown.as_ref()).map(ShownDetail::album_id);
        self.anchor = self.anchor.take().and_then(|kept| {
            if kept.card.as_ref().map(|card| card.album_id.as_str()) == stays {
                return Some(kept);
            }
            let at = kept.at.off_detail(&frame.rows)?;
            Some(KeptSlot { at, ..kept })
        });
        let anchor = self.anchor.as_ref().map(|kept| kept.at);
        self.offset = area.stand_keeping(anchor, &frame.rows, self.offset).offset;
        self.anchor_at_stop(cx);
    }
}

/// Where the rows about to be drawn, which are in `order`, have `card`: where
/// they have its detail, and otherwise where core last said it is.
pub(super) fn place_in_rows(
    places: &AlbumPlaceReads,
    order: &AlbumOrder,
    details: &[(AlbumCard, BridgeAlbumGridDetailPlace)],
    card: &AlbumCard,
) -> BridgeAlbumGridPlaced {
    match details.iter().find(|(detail, _)| detail == card) {
        Some((_, BridgeAlbumGridDetailPlace::At(position))) => BridgeAlbumGridPlaced::At(*position),
        Some((_, BridgeAlbumGridDetailPlace::Wait | BridgeAlbumGridDetailPlace::Unplaced))
        | None => placed(places, order, card),
    }
}

/// What core's latest answer says of where `card` is in `order`.
pub(super) fn placed(
    places: &AlbumPlaceReads,
    order: &AlbumOrder,
    card: &AlbumCard,
) -> BridgeAlbumGridPlaced {
    let request = AlbumPlaceRequest { order: order.clone(), card: card.clone() };
    match places.answer(&request) {
        None => BridgeAlbumGridPlaced::Unanswered,
        Some(Err(_)) => BridgeAlbumGridPlaced::Unread,
        Some(Ok(None)) => BridgeAlbumGridPlaced::Gone,
        Some(Ok(Some(BridgeAlbumPlace { position, .. }))) => BridgeAlbumGridPlaced::At(*position),
    }
}

/// The height `rows` show in once the grid has settled at `offset` in `area`.
fn view_height_at(area: BridgeAlbumGridArea, rows: &BridgeAlbumGridRows, offset: f64) -> f64 {
    area.visible_height(area.settle(offset, rows.content_height()).collapse)
}

/// The positions of the rows a view of `height` shows at `offset`, and of
/// `detail_card`, the card under a detail on top: the grid follows the detail
/// by that card, whose row stays loaded though it is above the view.
fn shown_positions(
    rows: &BridgeAlbumGridRows,
    offset: f64,
    height: f64,
    detail_card: Option<usize>,
) -> Option<Range<usize>> {
    let visible = rows.visible_positions(offset..offset + height);
    match detail_card {
        Some(card) => Some(visible.map_or(card..card + 1, |rows| card.min(rows.start)..rows.end)),
        None => visible,
    }
}

/// The positions of the rows a view of `height` shows around `position`.
fn around(rows: &BridgeAlbumGridRows, position: usize, height: f64) -> Option<Range<usize>> {
    let row = rows.row(rows.row_for_position(position)?)?;
    rows.visible_positions((row.top - height).max(0.)..row.top + height)
}
