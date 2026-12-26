use std::{cell::RefCell, collections::HashMap, rc::Rc};

use bae_gpui_album_tracks::GpuiTrackLead;
use bae_gpui_bae_kit::{
    bridge_words::BridgeText, diagnostics::AppBug, BridgeAlbumTrackList, BridgeDurationUnits,
    BridgeRevealedTrackPlace, BridgeSideHeading,
};
use bae_gpui_bae_kit_services::{LibraryCalls, LibrarySessionHandle};
use bae_gpui_bae_kit_store::{Track, TrackGroup};
use bae_gpui_bae_kit_views::{
    track_row_bounds::TrackRowBounds, view_work_counter::ViewWorkCounter,
};
use bae_gpui_library_kit::{clear_picks_while_shown, ListedTrackActions};
use bae_gpui_services::{outputs::OutputCalls, track_save::TrackSave};
use gpui::{
    div, px, AnyView, AppContext, Context, Entity, InteractiveElement, IntoElement, ParentElement,
    Pixels, Render, Role, SharedString, StatefulInteractiveElement, Styled, Window,
};

use crate::{
    track_column::TrackColumn, track_row_view::TrackRowView, GpuiTrackColumns, TrackColumnsGroup,
};

/// A row's height, and a compilation's, whose rows name the artist.
const ROW_HEIGHT: Pixels = px(40.);
const COMPILATION_ROW_HEIGHT: Pixels = px(52.);

type Rows<H, C, E> = Rc<RefCell<HashMap<String, Entity<TrackRowView<H, C, E>>>>>;

/// The release the list shows.
struct Shown {
    release_id: String,
    row_height: Pixels,
    /// The position labels the number column was measured over, and its width.
    positions: Vec<String>,
    position_width: Pixels,
    sides: Vec<Side>,
    /// The place of the request's track, which names a row of `sides`.
    revealed: Option<BridgeRevealedTrackPlace>,
}

/// A side or disc, in the columns core splits it into.
struct Side {
    heading: Option<BridgeSideHeading>,
    total: Option<BridgeDurationUnits>,
    columns: Vec<Rc<[Track]>>,
}

impl Side {
    fn new(group: &TrackGroup) -> Self {
        let columns = match group.second_column_start {
            Some(start) => {
                let (first, second) = group.tracks.split_at(start as usize);
                vec![first.into(), second.into()]
            }
            None => vec![group.tracks.as_slice().into()],
        };
        Self { heading: group.heading.clone(), total: group.total_duration, columns }
    }
}

/// The album page's track list over what the page shows: the columns of each side
/// or disc, whose rows it builds as the page's scroll comes near them and keeps
/// until the page shows another release.
pub struct GpuiTrackColumnsContainer<H: LibrarySessionHandle, C: OutputCalls, E: TrackSave> {
    actions: ListedTrackActions<H, C, E>,
    shown: Option<Shown>,
    rows: Rows<H, C, E>,
    /// Where the rows are drawn, which a reveal scrolls to.
    bounds: TrackRowBounds,
}

impl<H, C, E> GpuiTrackColumnsContainer<H, C, E>
where
    H: LibrarySessionHandle + LibraryCalls,
    C: OutputCalls,
    E: TrackSave,
{
    pub fn new(
        actions: ListedTrackActions<H, C, E>,
        bounds: TrackRowBounds,
        cx: &mut Context<Self>,
    ) -> Self {
        clear_picks_while_shown(actions.ui(), cx);
        cx.observe(actions.theme(), |_, _, cx| cx.notify()).detach();
        cx.observe(actions.strings(), |_, _, cx| cx.notify()).detach();
        Self { actions, shown: None, rows: Rc::default(), bounds }
    }

    /// Show the track list of the release `release_id`.
    pub fn show(
        &mut self,
        release_id: &str,
        is_compilation: bool,
        track_list: &BridgeAlbumTrackList,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let previous = self.shown.take().filter(|shown| shown.release_id == release_id);
        if previous.is_none() {
            self.rows.borrow_mut().clear();
            self.actions.ui().update(cx, |ui, cx| ui.clear_track_picks(cx));
        }
        let tracks = || track_list.track_groups.iter().flat_map(|group| &group.tracks);
        let positions: Vec<String> = tracks().map(|track| track.position_text.clone()).collect();
        let position_width = match &previous {
            Some(previous) if previous.positions == positions => previous.position_width,
            _ => GpuiTrackLead::widest_number(positions.iter().map(String::as_str), window),
        };
        self.follow_rows(tracks(), position_width, cx);

        let sides: Vec<Side> = track_list.track_groups.iter().map(Side::new).collect();
        let mut revealed = track_list.revealed_place;
        if let Some(place) = revealed.filter(|place| !holds(&sides, place)) {
            let bug = AppBug::with_local_detail(
                "Core places the revealed track outside the list",
                format!("{place:?}"),
            );
            self.actions.show_bug("reveal a track", bug, window, cx);
            revealed = None;
        }
        self.shown = Some(Shown {
            release_id: release_id.to_owned(),
            row_height: if is_compilation { COMPILATION_ROW_HEIGHT } else { ROW_HEIGHT },
            positions,
            position_width,
            sides,
            revealed,
        });
        cx.notify();
    }

    /// Give each built row its track's new answer, and drop the rows of tracks the
    /// list no longer has.
    fn follow_rows<'a>(
        &self,
        tracks: impl Iterator<Item = &'a Track>,
        position_width: Pixels,
        cx: &mut Context<Self>,
    ) {
        let mut built = std::mem::take(&mut *self.rows.borrow_mut());
        let kept = tracks
            .filter_map(|track| {
                let row = built.remove(&track.id)?;
                row.update(cx, |row, cx| row.show(track, position_width, cx));
                Some((track.id.clone(), row))
            })
            .collect();
        *self.rows.borrow_mut() = kept;
    }

    fn column(&self, shown: &Shown, side: usize, column: usize) -> TrackColumn {
        let tracks = shown.sides[side].columns[column].clone();
        let reveal = shown
            .revealed
            .filter(|place| place.group as usize == side && place.column as usize == column)
            .map(|place| place.row as usize);
        let (actions, rows) = (self.actions.clone(), self.rows.clone());
        let (release, width) = (shown.release_id.clone(), shown.position_width);
        let row_tracks = tracks.clone();
        let bounds = self.bounds.clone();
        TrackColumn {
            row_height: shown.row_height,
            count: tracks.len(),
            reveal,
            row: Box::new(move |index, cx| {
                let track = &row_tracks[index];
                let row = rows.borrow().get(&track.id).cloned();
                let row = row.unwrap_or_else(|| {
                    let (actions, release) = (actions.clone(), release.clone());
                    let row =
                        cx.new(|cx| TrackRowView::new(actions, release, track.clone(), width, cx));
                    rows.borrow_mut().insert(track.id.clone(), row.clone());
                    row
                });
                AnyView::from(row)
            }),
            drawn: Box::new(move |index, at| bounds.report(&tracks[index].id, at)),
        }
    }
}

/// Whether `place` names a row of `sides`.
fn holds(sides: &[Side], place: &BridgeRevealedTrackPlace) -> bool {
    sides
        .get(place.group as usize)
        .and_then(|side| side.columns.get(place.column as usize))
        .is_some_and(|column| (place.row as usize) < column.len())
}

impl<H, C, E> Render for GpuiTrackColumnsContainer<H, C, E>
where
    H: LibrarySessionHandle + LibraryCalls,
    C: OutputCalls,
    E: TrackSave,
{
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = self.actions.theme().read(cx).theme();
        let strings = self.actions.strings().read(cx);
        let groups = self
            .shown
            .iter()
            .flat_map(|shown| {
                shown.sides.iter().enumerate().map(|(side, group)| TrackColumnsGroup {
                    heading: group
                        .heading
                        .as_ref()
                        .map(|heading| SharedString::from(heading.text(strings))),
                    columns: (0..group.columns.len())
                        .map(|column| {
                            // A screen reader reads each column from its first
                            // track to its last before the next one.
                            div()
                                .id(SharedString::from(format!("track-column-{side}-{column}")))
                                .role(Role::List)
                                .w_full()
                                .child(self.column(shown, side, column))
                                .into_any_element()
                        })
                        .collect(),
                    total: group
                        .total
                        .as_ref()
                        .map(|total| SharedString::from(total.text(strings))),
                })
            })
            .collect();
        GpuiTrackColumns { groups }.element(theme, cx)
    }
}
