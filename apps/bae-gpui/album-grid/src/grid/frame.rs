//! What one draw of the grid draws: the rows the list says it has, the anchor's
//! place in them and the cards near the view.

use std::{collections::BTreeMap, ops::Range, rc::Rc};

use bae_gpui_bae_kit::{
    BridgeAlbumAppearance, BridgeAlbumsListCountExtra, BridgeLibraryBrowseSection,
    BridgeSortCriterion,
};
use bae_gpui_bae_kit_services::{AlbumCard, AlbumGrouping, ImageCore};
use gpui::{px, Context, Pixels, Size};

use super::{cards, AlbumGridScrolled, GpuiAlbumGrid};
use crate::{
    AlbumGridAnchor, AlbumGridCarry, AlbumGridLoaded, AlbumGridMetrics, AlbumGridRows,
    AlbumPlaceRequest,
};

/// The space below the last row.
const BOTTOM_PADDING: f64 = 16.;
/// The shortest the scroll bar's thumb gets.
const THUMB_MINIMUM: f64 = 32.;

#[derive(Clone, PartialEq)]
pub(super) struct AlbumOrder {
    pub sort: Vec<BridgeSortCriterion>,
    pub grouping: AlbumGrouping,
}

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
    fn same_rows(&self, other: &Self) -> bool {
        self.order == other.order
            && self.count == other.count
            && self.every_card_shows_artist_line == other.every_card_shows_artist_line
            && self.sections.as_ref().map(|sections| sections.0)
                == other.sections.as_ref().map(|sections| sections.0)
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
    pub cards: BTreeMap<usize, BridgeAlbumAppearance>,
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
    let drawn = drawn.filter(|frame| {
        frame.listed.same_rows(listed) && frame.rows.metrics().columns == metrics.columns
    });
    if let Some(frame) = drawn {
        return frame.rows.resized(metrics);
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
        let BridgeAlbumsListCountExtra::AlbumGrid { grouped, every_card_shows_artist_line, .. } =
            list.count()?.extra
        else {
            return None;
        };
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

    fn place_request(&self, order: &AlbumOrder, card: AlbumCard) -> AlbumPlaceRequest {
        AlbumPlaceRequest { sort: order.sort.clone(), grouping: order.grouping, card }
    }

    /// Whether core's latest places change what the grid draws.
    pub(super) fn places_move_the_anchor(&self, cx: &gpui::App) -> bool {
        if self.waiting {
            return true;
        }
        let Some((frame, anchor)) = self.frame.as_ref().zip(self.anchor.as_ref()) else {
            return false;
        };
        let Some(card) = anchor.card() else { return false };
        let request = self.place_request(&frame.listed.order, card.clone());
        matches!(
            self.places.read(cx).answer(&request),
            Some(Ok(Some(place))) if place.position as usize != anchor.position()
        )
    }

    /// Follow core's place of the card on top in the order about to be drawn.
    fn follow_places(&mut self, order: &AlbumOrder, cx: &mut Context<Self>) {
        let wanted: Vec<_> = self
            .anchor
            .as_ref()
            .and_then(AlbumGridAnchor::card)
            .map(|card| self.place_request(order, card.clone()))
            .into_iter()
            .collect();
        self.places.update(cx, |places, cx| places.follow(&wanted, cx));
    }

    /// Carry the anchor into the rows of `listed`.
    fn carry_anchor(
        &mut self,
        listed: &Listed,
        rows: &AlbumGridRows,
        cx: &Context<Self>,
    ) -> AlbumGridCarry {
        let reordered = self.frame.as_ref().is_some_and(|frame| frame.listed.order != listed.order);
        let list = self.stores.list.read(cx);
        let places = self.places.read(cx);
        let card_at = |position: usize| Some(listed.card(position, list.row(position)?));
        // A write moves a card a few rows at most before core's place for it
        // answers; a farther move waits for that answer.
        let span = rows.metrics().columns * 4;
        let near = self.anchor.as_ref().map_or(0, AlbumGridAnchor::position);
        let position_of = |card: &AlbumCard| {
            (near.saturating_sub(span)..near + span)
                .find(|position| card_at(*position).as_ref() == Some(card))
        };
        let place_of = |card: &AlbumCard| {
            let request = AlbumPlaceRequest {
                sort: listed.order.sort.clone(),
                grouping: listed.order.grouping,
                card: card.clone(),
            };
            match places.answer(&request)? {
                Ok(place) => Some(place.clone()),
                Err(_) => Some(None),
            }
        };
        AlbumGridAnchor::carry(
            &mut self.anchor,
            reordered,
            rows,
            &AlbumGridLoaded { card_at: &card_at, position_of: &position_of, place_of: &place_of },
        )
    }

    /// Lay the rows out in a view of `size`: draw the list's new rows once the
    /// anchor has its place in them, keep the offset on the anchor and tell
    /// the list which rows show.
    pub(super) fn lay(&mut self, size: Size<Pixels>, cx: &mut Context<Self>) {
        let width = f64::from(f32::from(size.width));
        let height = f64::from(f32::from(size.height));
        let metrics = AlbumGridMetrics::new(width, self.full_width);
        if self.frame.as_ref().is_some_and(|frame| frame.rows.metrics().columns != metrics.columns)
        {
            if let Some(anchor) = &mut self.anchor {
                anchor.delta = 0.;
            }
        }
        let next = self.listed(cx).map(|listed| {
            let rows = rows(&listed, metrics, self.frame.as_ref());
            (listed, rows)
        });
        let order = next
            .as_ref()
            .map(|(listed, _)| &listed.order)
            .or_else(|| self.frame.as_ref().map(|frame| &frame.listed.order))
            .cloned();
        if let Some(order) = &order {
            self.follow_places(order, cx);
        }
        self.waiting = next.is_none();
        let mut wanted_rows = None;
        if let Some((listed, rows)) = next {
            match self.carry_anchor(&listed, &rows, cx) {
                AlbumGridCarry::Ready => {
                    self.frame = Some(Frame { listed, rows, height, cards: BTreeMap::new() });
                }
                AlbumGridCarry::Wait { position } => {
                    self.waiting = true;
                    wanted_rows = position.and_then(|position| around(&rows, position, height));
                }
            }
        }
        if self.frame.is_none() {
            // The list reads the rows that fit before it has answered at all.
            let card = metrics.card_width + cards::row_heights().card_text + 32.;
            let fit = metrics.columns * ((height / card).ceil() as usize + 1);
            self.report(0..fit, cx);
            return;
        }
        self.settle(metrics, height, cx);
        let frame = self.frame.as_ref().expect("the grid has a frame");
        let visible =
            wanted_rows.or_else(|| frame.rows.visible_positions(self.offset..self.offset + height));
        if let Some(visible) = visible {
            self.report(visible, cx);
        }
    }

    fn report(&mut self, positions: Range<usize>, cx: &mut Context<Self>) {
        self.stores.list.update(cx, |list, _| list.set_visible(positions, None));
    }

    /// Size the frame to the view and put the anchor where it was on screen,
    /// as far as the content allows.
    fn settle(&mut self, metrics: AlbumGridMetrics, height: f64, cx: &mut Context<Self>) {
        let frame = self.frame.as_mut().expect("the grid has a frame");
        // Rows kept from the list before stand at the view's width too.
        if frame.rows.metrics() != metrics && frame.rows.metrics().columns == metrics.columns {
            frame.rows = frame.rows.resized(metrics);
        }
        frame.height = height;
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

/// The positions of the rows a view of `height` shows around `position`.
fn around(rows: &AlbumGridRows, position: usize, height: f64) -> Option<Range<usize>> {
    let row = rows.row(rows.row_for_position(position)?)?;
    rows.visible_positions((row.top - height).max(0.)..row.top + height)
}
