use std::{future::Future, ops::Range, rc::Rc};

use bae_gpui_bae_kit::{diagnostics, unless_released::UpdateUnlessReleased};
use bae_gpui_bae_kit::{
    BridgeError, BridgeFolderReleaseDecisionKey, BridgeImportListCount, BridgeImportListFolds,
    BridgeImportListItem, BridgeImportListOpening, BridgeImportListOrder, BridgeImportListRelease,
    BridgeImportListRequest, BridgeImportListView, BridgeNarrowedCount, BridgePendingFilter,
    BridgeTriageTab,
};
use bae_gpui_bae_kit_services::{
    answer_while_current, counted_find, ImportAnswer, ImportErrorReporter, ImportKeys,
    ImportListHandle, ListAnchor, ListReadFailed, PaginatedList,
};
use bae_gpui_bae_kit_store::{Delivery, ScreenSubscription, SubscriptionEnd, UnansweredCount};
use gpui::{App, AppContext, Context, Entity, EventEmitter, Pixels, Task};

use crate::{
    import_selection::ImportSelection,
    import_store::ImportStore,
    ui_store::{ImportFilters, UiStore},
    user_defaults_codable::BrowseSortPreferences,
};

pub type ImportRows = PaginatedList<BridgeImportListItem, BridgeImportListCount>;

/// The key of the release `item` shows; a group's header shows none.
pub fn candidate_key(item: &BridgeImportListItem) -> Option<&[u8]> {
    match item {
        BridgeImportListItem::Candidate { row, .. } => Some(&row.candidate_key),
        BridgeImportListItem::Invalid { invalid_candidate, .. } => {
            Some(&invalid_candidate.candidate_key)
        }
        BridgeImportListItem::GroupHeader { .. } => None,
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ImportListPlace {
    pub candidate_key: Option<Vec<u8>>,
    pub position: usize,
    pub offset: Pixels,
}

/// One release of the list, and where it sits there.
#[derive(Clone, Debug, PartialEq)]
pub struct ImportListRelease {
    pub candidate_key: Vec<u8>,
    pub position: usize,
}

/// What a Shift press of an arrow key selects, as one read answered it.
#[derive(Clone, Debug, PartialEq)]
pub struct ImportListExtension {
    /// The release the key picks.
    pub release: ImportListRelease,
    /// The releases from the selection's anchor to that release.
    pub range: ImportKeys,
}

/// What the read of an arrow key was made from.
#[derive(PartialEq)]
struct MovedFrom {
    /// The list the person asked for.
    asked: BridgeImportListRequest,
    /// The list the rows' reads asked for.
    reading: Option<BridgeImportListRequest>,
    anchor: Option<Vec<u8>>,
}

/// Where the list's table is to scroll, said once for each list that opens at a place, keeps the
/// person's place or reveals a release.
#[derive(Clone, Debug, PartialEq)]
pub enum ImportListScroll {
    /// Put the row the list opens at on top.
    Opening(ImportListPlace),
    /// Put the release that was on top of the list before on top, at this place.
    Kept(ImportListPlace),
    /// Show the revealed release's row, at this position, in the middle.
    Reveal(usize),
}

#[derive(Clone)]
enum Reveal {
    Candidate(Vec<u8>),
    FirstIdentifying,
}

/// Where a new list opens.
enum Opens {
    /// At this place, which the table scrolls to.
    At(ImportListPlace),
    /// Where the person is: at the position core answered for the release on top, or with none,
    /// at the person's position.
    InPlace(Option<usize>),
}

struct Opening {
    request: BridgeImportListRequest,
    /// The person's place when the change began.
    from: ImportListPlace,
    opens: Opens,
    leave: ImportKeys,
    reveal: Option<Vec<u8>>,
}

struct ViewChange {
    before: Option<BridgeImportListRequest>,
    after: BridgeImportListRequest,
    place: ImportListPlace,
    selected: ImportKeys,
    reveal: Option<Reveal>,
}

impl ViewChange {
    async fn opening(self, list: &ImportListHandle) -> Result<Option<Opening>, BridgeError> {
        let from = self.place.clone();
        let mut leave = Vec::new();
        let mut request = self.after;
        let mut reveal_key = None;

        let opens = if let Some(reveal) = self.reveal {
            let key = match reveal {
                Reveal::Candidate(key) => Some(key),
                Reveal::FirstIdentifying => {
                    (list.first_identifying_candidate)(request.view.order).await?
                }
            };
            let Some(key) = key else {
                diagnostics::debug_nothing_to_reveal();
                return Ok(None);
            };
            let Some(answer) = (list.reveal_candidate)(request, key.clone()).await? else {
                // The release left the list after it was asked for, so there is no row to
                // scroll to.
                diagnostics::warn_reveal_missing(&key);
                return Ok(None);
            };
            request = answer.request;
            reveal_key = Some(key.clone());
            Opens::At(ImportListPlace {
                candidate_key: Some(key),
                position: position(answer.position)?,
                offset: Pixels::ZERO,
            })
        } else if let Some(before) = self.before {
            // A second read of the same list asks core too: rows can have come or gone since
            // the list's reads stopped.
            let top = from.candidate_key.clone();
            let change = (list.view_change)(before, request.clone(), self.selected, top).await?;
            leave = change.left;
            match change.opening {
                BridgeImportListOpening::Top => Opens::At(at(0)),
                BridgeImportListOpening::At { position: answer } => {
                    Opens::At(at(position(answer)?))
                }
                BridgeImportListOpening::InPlace { position: answer } => {
                    Opens::InPlace(answer.map(position).transpose()?)
                }
            }
        } else {
            Opens::At(self.place)
        };
        Ok(Some(Opening { request, from, opens, leave, reveal: reveal_key }))
    }
}

fn position(position: u64) -> Result<usize, BridgeError> {
    usize::try_from(position).map_err(|error| BridgeError::internal(error.to_string()))
}

fn listed_release(release: BridgeImportListRelease) -> Result<ImportListRelease, BridgeError> {
    Ok(ImportListRelease {
        candidate_key: release.candidate_key,
        position: position(release.position)?,
    })
}

fn at(position: usize) -> ImportListPlace {
    ImportListPlace { candidate_key: None, position, offset: Pixels::ZERO }
}

pub struct ImportListSlot {
    handle: Rc<ImportListHandle>,
    import_store: Entity<ImportStore>,
    ui: Entity<UiStore>,
    selection: Entity<ImportSelection>,
    preferences: BrowseSortPreferences,
    order: BridgeImportListOrder,
    folds: BridgeImportListFolds,
    /// None until the list shows and after it suspends.
    open: Option<OpenList>,
    rows: Entity<ImportRows>,
    place: ImportListPlace,
    saving: Option<Task<()>>,
    count: UnansweredCount,
    report: ImportErrorReporter,
    on_cancel_error: Rc<dyn Fn(BridgeError)>,
    failure: Option<BridgeError>,
}

/// What the list has while it is open: what its rows show, what it is reading and the reads of
/// what surrounds the rows.
#[derive(Default)]
struct OpenList {
    /// The request whose answers the rows show.
    shown: Option<BridgeImportListRequest>,
    /// The request of reads that replaced the rows, until the table opens the rows they answer.
    /// It can equal `shown`.
    reading: Option<BridgeImportListRequest>,
    reveal: Option<Reveal>,
    transition: Option<Transition>,
    summary_read: ScreenSubscription,
    filters_read: ScreenSubscription,
}

/// Each step of a read of the list runs while it is open: suspending it ends its reads.
const OPEN: &str = "the list is read only while it is open";

/// The read of another list on its way.
struct Transition {
    /// Dropping it ends the read.
    _read: Task<()>,
    /// For a read that keeps the person's place: the release on top that core was asked about,
    /// none for a header or a broken folder. When the person puts another on top, core is asked
    /// again.
    keeping_top: Option<Option<Vec<u8>>>,
}

impl EventEmitter<ImportListScroll> for ImportListSlot {}

impl ImportListSlot {
    pub fn new(
        handle: Rc<ImportListHandle>,
        import_store: Entity<ImportStore>,
        ui: Entity<UiStore>,
        selection: Entity<ImportSelection>,
        preferences: BrowseSortPreferences,
        order: BridgeImportListOrder,
        count: UnansweredCount,
        report: ImportErrorReporter,
        on_cancel_error: impl Fn(BridgeError) + 'static,
        cx: &mut App,
    ) -> (Entity<Self>, Entity<ImportRows>) {
        let on_cancel_error: Rc<dyn Fn(BridgeError)> = Rc::new(on_cancel_error);
        let folds = BridgeImportListFolds::Only { groups: Vec::new() };
        let queries = (handle.queries)(request(ui.read(cx).import_filters(), order, &folds));
        let report_cancel = on_cancel_error.clone();
        let rows = cx
            .new(|_| PaginatedList::new(queries, count.clone(), move |error| report_cancel(error)));
        let slot = cx.new(|cx| {
            // A read that fails after the list's first answers.
            cx.subscribe(&rows, |slot: &mut Self, _, failure: &ListReadFailed, cx| {
                slot.failed(failure.0.clone(), cx);
                cx.notify();
            })
            .detach();
            Self {
                handle,
                import_store,
                ui,
                selection,
                preferences,
                order,
                count,
                report,
                on_cancel_error,
                folds,
                open: None,
                rows: rows.clone(),
                place: at(0),
                saving: None,
                failure: None,
            }
        });
        (slot, rows)
    }

    /// The request whose answers the rows show; none before the first answers.
    pub fn request(&self) -> Option<&BridgeImportListRequest> {
        self.open.as_ref()?.shown.as_ref()
    }

    pub fn order(&self) -> BridgeImportListOrder {
        self.order
    }

    pub fn failure(&self) -> Option<&BridgeError> {
        self.failure.as_ref()
    }

    pub fn narrowed_count(&self, filters: &ImportFilters, cx: &App) -> Option<BridgeNarrowedCount> {
        let view = &self.request()?.view;
        (filters.tab == view.tab
            && filters.text == view.filter_text
            && filters.pending == view.pending_filter)
            .then(|| self.rows.read(cx).count()?.extra.narrowed)
            .flatten()
    }

    /// Where the person left the list.
    pub fn place(&self) -> &ImportListPlace {
        &self.place
    }

    /// Read the release an arrow key picks in the list the rows show: the one beside the
    /// selection's picked release, going down the list, or up it when `upward`. When the list
    /// does not show the release to move from, the first release at or past the position `top`.
    /// `None` while the rows still answer an earlier request. The read answers `None` when there
    /// is no such release, when the list or the selection's anchor changed while it ran, or when
    /// it failed, which the slot reports.
    pub fn release_beside(
        &mut self,
        top: usize,
        upward: bool,
        cx: &mut Context<Self>,
    ) -> Option<Task<Option<ImportListRelease>>> {
        let request = self.answered_request(cx)?;
        let keys = self.selection.read(cx).keys_to_move_from();
        let top = u64::try_from(top).expect("a position of the list fits in 64 bits");
        let read = (self.handle.release_beside)(request, keys, top, upward);
        Some(self.arrow_read(read, listed_release, cx))
    }

    /// Read what a Shift press of an arrow key selects: the release [`Self::release_beside`]
    /// answers for the same `top` and `upward`, and the releases to it from the selection's
    /// anchor, or it alone with no anchor. One read answers both, so they agree. `None`, and a
    /// read that answers `None`, as for [`Self::release_beside`].
    pub fn extend_beside(
        &mut self,
        top: usize,
        upward: bool,
        cx: &mut Context<Self>,
    ) -> Option<Task<Option<ImportListExtension>>> {
        let request = self.answered_request(cx)?;
        let selection = self.selection.read(cx);
        let keys = selection.keys_to_move_from();
        let anchor = selection.anchor().map(<[u8]>::to_vec);
        let top = u64::try_from(top).expect("a position of the list fits in 64 bits");
        let read = (self.handle.extend_beside)(request, keys, anchor, top, upward);
        Some(self.arrow_read(
            read,
            |found| {
                let release = listed_release(found.release)?;
                Ok(ImportListExtension { release, range: found.range })
            },
            cx,
        ))
    }

    /// The release the person picked last.
    pub fn picked_release<'a>(&self, cx: &'a App) -> Option<&'a [u8]> {
        self.selection.read(cx).picked_release()
    }

    /// The request the rows' reads ask for.
    fn rows_request(&self) -> Option<&BridgeImportListRequest> {
        let open = self.open.as_ref()?;
        open.reading.as_ref().or(open.shown.as_ref())
    }

    /// The request being read, once the rows have its window.
    fn answered_request(&self, cx: &App) -> Option<BridgeImportListRequest> {
        self.rows_request().filter(|_| self.rows.read(cx).has_requested_window()).cloned()
    }

    /// Run `read`, counted until it answers, and answer what `convert` makes of what it found.
    /// The slot reports a read that failed.
    fn counted_read<Found: 'static, Shown: 'static>(
        &mut self,
        read: ImportAnswer<Option<Found>>,
        convert: fn(Found) -> Result<Shown, BridgeError>,
        cx: &mut Context<Self>,
    ) -> Task<Option<Shown>> {
        let shown = async move { read.await?.map(convert).transpose() };
        counted_find(&self.count, shown, cx, |slot, error, cx| (slot.report)(error, cx))
    }

    fn moved_from(&self, cx: &App) -> MovedFrom {
        MovedFrom {
            asked: self.asked(cx),
            reading: self.rows_request().cloned(),
            anchor: self.selection.read(cx).anchor().map(<[u8]>::to_vec),
        }
    }

    /// [`Self::counted_read`] for an arrow key. The read also answers `None` once the list the
    /// person asks for, the list the rows read or the selection's anchor differs from when it
    /// began, as after they fold a group: what core read can name releases the list has hidden.
    fn arrow_read<Found: 'static, Shown: 'static>(
        &mut self,
        read: ImportAnswer<Option<Found>>,
        convert: fn(Found) -> Result<Shown, BridgeError>,
        cx: &mut Context<Self>,
    ) -> Task<Option<Shown>> {
        let began = self.moved_from(cx);
        let found = self.counted_read(read, convert, cx);
        answer_while_current(found, cx, move |slot, cx| slot.moved_from(cx) == began)
    }

    /// The table shows the rows of `range`, the first of them at `place`. Core follows the
    /// release at `place` while no reveal waits.
    pub fn report_viewport(
        &mut self,
        range: Range<usize>,
        place: ImportListPlace,
        cx: &mut Context<Self>,
    ) {
        if range.is_empty() {
            return;
        }
        // The rows of a list read and not yet published are not those of the person's place.
        let reading = self.open.as_ref().is_some_and(|open| open.reading.is_some());
        if reading && self.rows.read(cx).has_requested_window() {
            return;
        }
        self.place = place;
        let Some(open) = &self.open else { return };
        if open.shown.is_some() && open.reading.is_none() {
            let anchor = (self.place.candidate_key.is_some() && open.reveal.is_none())
                .then(|| ListAnchor { position: self.place.position, offset: -self.place.offset });
            self.rows.update(cx, |list, _| list.set_visible(range, anchor));
        } else if open
            .transition
            .as_ref()
            .and_then(|transition| transition.keeping_top.as_ref())
            .is_some_and(|top| *top != self.place.candidate_key)
        {
            self.drive(cx);
        }
    }

    pub fn show(&mut self, cx: &mut Context<Self>) {
        if self.open.is_some() {
            return;
        }
        self.open = Some(OpenList::default());
        self.drive(cx);
        self.start_surroundings(cx);
    }

    /// Stop the list's reads. The ends are what closing the library waits for.
    pub fn suspend(&mut self, cx: &mut Context<Self>) -> Vec<SubscriptionEnd> {
        let open = self.open.take();
        let mut ends = Vec::from(self.rows.update(cx, |rows, _| rows.suspend()));
        if let Some(mut open) = open {
            ends.push(open.summary_read.stop());
            ends.push(open.filters_read.stop());
        }
        ends.push(self.selection.update(cx, |selection, cx| selection.suspend(cx)));
        cx.notify();
        ends
    }

    pub fn retry(&mut self, cx: &mut Context<Self>) {
        if self.open.is_some() {
            self.drive(cx);
            self.start_surroundings(cx);
        }
    }

    pub fn set_tab(&mut self, tab: BridgeTriageTab, cx: &mut Context<Self>) {
        self.change_filters(|filters| filters.tab = tab, cx);
    }

    pub fn set_filter_text(&mut self, text: String, cx: &mut Context<Self>) {
        self.change_filters(|filters| filters.text = text, cx);
    }

    pub fn set_pending_filter(&mut self, pending: BridgePendingFilter, cx: &mut Context<Self>) {
        self.change_filters(|filters| filters.pending = pending, cx);
    }

    fn change_filters(&mut self, change: impl FnOnce(&mut ImportFilters), cx: &mut Context<Self>) {
        let mut filters = self.ui.read(cx).import_filters().clone();
        change(&mut filters);
        if self.ui.read(cx).import_filters() != &filters {
            self.ui.update(cx, |ui, cx| ui.set_import_filters(filters, cx));
            self.change_view(cx);
        }
    }

    pub fn set_group_expanded(
        &mut self,
        group: BridgeFolderReleaseDecisionKey,
        expanded: bool,
        cx: &mut Context<Self>,
    ) {
        let folds = setting(&self.folds, group, !expanded);
        self.set_folds(folds, cx);
    }

    /// Fold every group open or shut, the groups the list gains later included.
    pub fn set_all_groups_expanded(&mut self, expanded: bool, cx: &mut Context<Self>) {
        let folds = if expanded {
            BridgeImportListFolds::Only { groups: Vec::new() }
        } else {
            BridgeImportListFolds::AllBut { groups: Vec::new() }
        };
        self.set_folds(folds, cx);
    }

    fn set_folds(&mut self, folds: BridgeImportListFolds, cx: &mut Context<Self>) {
        if self.folds != folds {
            self.folds = folds;
            self.change_view(cx);
        }
    }

    pub fn set_order(&mut self, order: BridgeImportListOrder, cx: &mut Context<Self>) {
        let preceding = self.saving.take();
        if preceding.is_none() && self.order == order {
            return;
        }
        let preferences = self.preferences.clone();
        self.saving = Some(cx.spawn(async move |slot, cx| {
            if let Some(preceding) = preceding {
                preceding.await;
            }
            let result =
                cx.background_spawn(async move { preferences.set_import_order(order) }).await;
            slot.update_unless_released(cx, |slot, cx| match result {
                Ok(()) if slot.order != order => {
                    slot.order = order;
                    slot.change_view(cx);
                    cx.notify();
                }
                Ok(()) => {}
                Err(error) => (slot.report)(BridgeError::config(error.to_string()), cx),
            });
        }));
    }

    pub fn reveal_candidate(
        &mut self,
        key: Vec<u8>,
        cx: &mut Context<Self>,
    ) -> Result<(), BridgeError> {
        self.request_reveal(Reveal::Candidate(key), cx)
    }

    pub fn reveal_first_identifying(&mut self, cx: &mut Context<Self>) -> Result<(), BridgeError> {
        self.request_reveal(Reveal::FirstIdentifying, cx)
    }

    pub fn cancel_reveal(&mut self, cx: &mut Context<Self>) {
        let Some(open) = &mut self.open else { return };
        if open.reveal.take().is_some() && open.shown.is_some() {
            self.show_asked(cx);
        }
    }

    fn request_reveal(
        &mut self,
        reveal: Reveal,
        cx: &mut Context<Self>,
    ) -> Result<(), BridgeError> {
        let open = self
            .open
            .as_mut()
            .filter(|open| open.shown.is_some() || open.transition.is_some())
            .ok_or_else(|| BridgeError::internal("The import list is not open"))?;
        open.reveal = Some(reveal);
        if open.shown.is_some() {
            self.drive(cx);
        }
        Ok(())
    }

    fn change_view(&mut self, cx: &mut Context<Self>) {
        if let Some(open) = &mut self.open {
            open.reveal = None;
            self.show_asked(cx);
        }
    }

    /// Show the list under the view and folds asked for now, unless it is the list on screen
    /// and no reads have replaced its rows.
    fn show_asked(&mut self, cx: &mut Context<Self>) {
        let asked = self.asked(cx);
        let failed = self.failure.is_some();
        let open = self.open.as_mut().expect(OPEN);
        if !failed && open.reading.is_none() && open.shown.as_ref() == Some(&asked) {
            open.transition = None;
        } else {
            self.drive(cx);
        }
    }

    fn asked(&self, cx: &App) -> BridgeImportListRequest {
        request(self.ui.read(cx).import_filters(), self.order, &self.folds)
    }

    fn drive(&mut self, cx: &mut Context<Self>) {
        let open = self.open.as_mut().expect(OPEN);
        open.transition = None;
        let before = open.shown.clone();
        let reveal = open.reveal.clone().filter(|_| before.is_some());
        self.failure = None;
        let revealing = reveal.is_some();
        let change = ViewChange {
            before,
            after: self.asked(cx),
            place: self.place.clone(),
            selected: self.selection.read(cx).keys().iter().cloned().collect(),
            reveal,
        };
        let handle = self.handle.clone();
        let mut command = self.count.command();
        let read = cx.spawn(async move |slot, cx| {
            let planned = command.run(change.opening(&handle)).await;
            let opening = match planned {
                Ok(Some(opening)) => opening,
                Ok(None) => {
                    slot.update_unless_released(cx, |slot, cx| {
                        slot.transition_ended(revealing, None, cx);
                        // The reveal may have ended another read before its list opened. A
                        // failure shows in place of the list, and Retry reads the list again.
                        if slot.failure.is_none() {
                            slot.show_asked(cx);
                        }
                    });
                    return;
                }
                Err(error) => {
                    slot.update_unless_released(cx, |slot, cx| {
                        slot.transition_ended(revealing, Some(error), cx)
                    });
                    return;
                }
            };
            let Ok(Some(answers)) = slot.update(cx, |slot, cx| {
                let moved_on = matches!(opening.opens, Opens::InPlace(_))
                    && slot.place.candidate_key != opening.from.candidate_key;
                if moved_on {
                    slot.drive(cx);
                    None
                } else {
                    Some(slot.read(&opening, cx))
                }
            }) else {
                return;
            };
            drop(command);
            answers.await;
            slot.update_unless_released(cx, |slot, cx| slot.answered(opening, cx));
        });
        let open = self.open.as_mut().expect(OPEN);
        open.transition = Some(Transition { _read: read, keeping_top: None });
    }

    fn read(
        &mut self,
        opening: &Opening,
        cx: &mut Context<Self>,
    ) -> impl Future<Output = ()> + use<> {
        let queries = (self.handle.queries)(opening.request.clone());
        let open = self.open.as_mut().expect(OPEN);
        open.reading = Some(opening.request.clone());
        let (position, keeps) = match &opening.opens {
            Opens::At(place) => (place.position, false),
            Opens::InPlace(position) => {
                let transition = open.transition.as_mut().expect("a transition reads each list");
                transition.keeping_top = Some(opening.from.candidate_key.clone());
                (position.unwrap_or(self.place.position), position.is_some())
            }
        };
        // Core follows the release from the new list's first rows, so it counts the rows that
        // arrive above before the list is on screen.
        let anchor = keeps.then(|| ListAnchor { position, offset: -self.place.offset });
        self.rows.update(cx, |list, cx| {
            match anchor {
                Some(anchor) => list.replace_keeping(queries, anchor, cx),
                None => list.replace_at(queries, position, cx),
            }
            list.wait_for_answers()
        })
    }

    fn answered(&mut self, opening: Opening, cx: &mut Context<Self>) {
        let revealing = opening.reveal.is_some();
        let rows = self.rows.read(cx);
        // A failure after the list's first answers was heard as it happened.
        let error = rows.initial_error().cloned();
        let ready =
            rows.read_error().is_none() && rows.has_requested_window() && rows.count().is_some();
        match error {
            Some(error) => self.transition_ended(revealing, Some(error), cx),
            None if ready => self.publish(opening, cx),
            None => self.transition_ended(revealing, None, cx),
        }
    }

    fn publish(&mut self, opening: Opening, cx: &mut Context<Self>) {
        let revealed = opening.reveal.is_some();
        self.selection.update(cx, |selection, cx| {
            selection.show_request(opening.request.clone());
            if let Some(key) = opening.reveal {
                selection.select_only([key].into(), cx);
            } else {
                selection.remove(&opening.leave, cx);
            }
        });
        if revealed {
            let view = &opening.request.view;
            let filters = ImportFilters {
                tab: view.tab,
                text: view.filter_text.clone(),
                pending: view.pending_filter,
            };
            self.ui.update(cx, |ui, cx| ui.set_import_filters(filters, cx));
            self.folds = opening.request.folds.clone();
        }
        let scroll: fn(ImportListPlace) -> ImportListScroll = match opening.opens {
            Opens::At(place) => {
                self.place = place;
                ImportListScroll::Opening
            }
            Opens::InPlace(position) => {
                let offset = -self.place.offset;
                // Where core has moved the release since it answered the position.
                let moved_to = self.rows.update(cx, |list, _| {
                    list.keep_offset(offset);
                    list.anchor_position().map(|(moved_to, _)| moved_to)
                });
                self.place.position = moved_to.or(position).unwrap_or(self.place.position);
                ImportListScroll::Kept
            }
        };
        if revealed {
            cx.emit(ImportListScroll::Reveal(self.place.position));
        } else {
            cx.emit(scroll(self.place.clone()));
        }
        let open = self.open.as_mut().expect(OPEN);
        open.shown = Some(opening.request);
        open.reading = None;
        let waiting = !revealed && open.reveal.is_some();
        self.transition_ended(revealed, None, cx);
        if waiting {
            self.drive(cx);
        }
    }

    fn transition_ended(
        &mut self,
        revealing: bool,
        error: Option<BridgeError>,
        cx: &mut Context<Self>,
    ) {
        let open = self.open.as_mut().expect(OPEN);
        open.transition = None;
        if revealing || open.shown.is_none() {
            open.reveal = None;
        }
        if let Some(error) = error
            .filter(|error| !matches!(error, BridgeError::Cancelled | BridgeError::ShuttingDown))
        {
            self.failed(error, cx);
        }
        cx.notify();
    }

    fn failed(&mut self, error: BridgeError, cx: &mut Context<Self>) {
        (self.report)(error.clone(), cx);
        self.failure = Some(error);
    }

    fn start_surroundings(&mut self, cx: &mut Context<Self>) {
        if let Err(error) = self.selection.update(cx, ImportSelection::open) {
            self.failed(error, cx);
        }
        let open = self.open.as_mut().expect(OPEN);
        let on_cancel_error = self.on_cancel_error.clone();
        open.summary_read.start_with_context(
            (self.handle.summary)(),
            &self.count,
            cx,
            |slot, answer, cx| match answer {
                // The store tells its observers.
                Ok(summary) => {
                    slot.import_store.update(cx, |store, cx| store.apply_summary(summary, cx));
                    Delivery::Unchanged
                }
                Err(error) => {
                    slot.failed(error, cx);
                    Delivery::Changed
                }
            },
            |_| {},
            move |error| on_cancel_error(error),
        );
        let on_cancel_error = self.on_cancel_error.clone();
        open.filters_read.start_with_context(
            (self.handle.filter_entries)(),
            &self.count,
            cx,
            |slot, answer, cx| match answer {
                Ok(entries) => {
                    slot.import_store
                        .update(cx, |store, cx| store.apply_pending_filter_entries(entries, cx));
                    Delivery::Unchanged
                }
                Err(error) => {
                    slot.failed(error, cx);
                    Delivery::Changed
                }
            },
            |_| {},
            move |error| on_cancel_error(error),
        );
    }
}

fn request(
    filters: &ImportFilters,
    order: BridgeImportListOrder,
    folds: &BridgeImportListFolds,
) -> BridgeImportListRequest {
    BridgeImportListRequest {
        view: BridgeImportListView {
            tab: filters.tab,
            filter_text: filters.text.clone(),
            pending_filter: filters.pending,
            order,
        },
        folds: folds.clone(),
    }
}

fn setting(
    folds: &BridgeImportListFolds,
    group: BridgeFolderReleaseDecisionKey,
    folded: bool,
) -> BridgeImportListFolds {
    match folds {
        BridgeImportListFolds::Only { groups } => {
            BridgeImportListFolds::Only { groups: holding(groups, group, folded) }
        }
        BridgeImportListFolds::AllBut { groups } => {
            BridgeImportListFolds::AllBut { groups: holding(groups, group, !folded) }
        }
    }
}

/// `groups` with `group` in it or without it, in the order of the keys' bytes, so one set of
/// folds makes one request.
fn holding(
    groups: &[BridgeFolderReleaseDecisionKey],
    group: BridgeFolderReleaseDecisionKey,
    held: bool,
) -> Vec<BridgeFolderReleaseDecisionKey> {
    let mut next: Vec<_> = groups.iter().filter(|other| **other != group).cloned().collect();
    if held {
        next.push(group);
        next.sort_by(|a, b| {
            (&a.watched_folder_path, &a.relative_folder)
                .cmp(&(&b.watched_folder_path, &b.relative_folder))
        });
    }
    next
}
