use std::{future::Future, ops::Range, rc::Rc};

use bae_gpui_bae_kit::{
    BridgeAlbumGridWindowGroup, BridgeAlbumGridWindowMark, BridgeError, BridgeRowsOnScreen,
};
use bae_gpui_bae_kit_store::{
    await_answer, Delivery, ScreenSubscription, SubscriptionEnd, UnansweredCount,
};
use gpui::{Context, EventEmitter, Pixels};

use crate::waiting::Waiting;
use crate::{
    BesideRows, BridgeListQueries, DrawnListPlace, LibraryListCount, ListViewDelivery,
    ListViewQuery, PersonSectionEnd,
};

/// The top row's position and its offset from the clip's top edge.
#[derive(Clone, Copy)]
pub struct ListAnchor {
    pub position: usize,
    pub offset: Pixels,
}

/// The top row that the list keeps where it is.
struct KeptTopRow {
    /// How far under the view's top the row was as the view last reported it;
    /// None for a row the view scrolled off.
    offset: Option<Pixels>,
    /// Where core moved the row since that report.
    moved_to: Option<usize>,
}

type SameRows<Row> = fn(&[Row], &[Row]) -> bool;

/// The list's live reads, which it tells apart to keep their failures.
#[derive(Clone, Copy, PartialEq)]
enum ListRead {
    Rows,
    Count,
    Sections,
}

enum ListWait {
    Rows,
    Count,
    Answers,
    Reveal(usize),
}

enum Replacement<Row, Extra, Mark> {
    Waiting,
    Rows(ListViewDelivery<Row, Mark>),
    Count(LibraryListCount<Extra>),
}

/// A read that failed after the list's rows arrived, said once for each failure.
pub struct ListReadFailed(pub BridgeError);

impl<Row: 'static, Extra: 'static, Sections: 'static, Mark: 'static> EventEmitter<ListReadFailed>
    for PaginatedList<Row, Extra, Sections, Mark>
{
}

/// An answer of the window's read that has the rows the window had, and
/// differs only in what it says of followed marks. The list says this instead
/// of notifying, since those rows draw as before.
pub struct ListFollowedMarkAnswered;

impl<Row: 'static, Extra: 'static, Sections: 'static, Mark: 'static>
    EventEmitter<ListFollowedMarkAnswered> for PaginatedList<Row, Extra, Sections, Mark>
{
}

/// One live window and independent count and section reads.
pub struct PaginatedList<Row, Extra = (), Sections = (), Mark = ()> {
    queries: BridgeListQueries<Row, Extra, Sections, Mark>,
    view: Option<ListViewQuery<Row, Mark>>,
    /// The rows the window's read is to mark.
    marks: Vec<Mark>,
    /// The marks whose rows the list's observers draw from. The other marks
    /// are followed ones.
    drawn_marks: Vec<Mark>,
    /// How two windows' rows compare, once the list has followed marks.
    same_rows: Option<SameRows<Row>>,
    rows_read: ScreenSubscription,
    count_read: ScreenSubscription,
    sections_read: ScreenSubscription,
    unanswered: UnansweredCount,
    on_cancel_error: Rc<dyn Fn(BridgeError)>,
    window: Option<ListViewDelivery<Row, Mark>>,
    fresh_window: bool,
    count: Option<LibraryListCount<Extra>>,
    replacement: Option<Replacement<Row, Extra, Mark>>,
    displayed_count: Option<usize>,
    sections: Option<Sections>,
    first_read_answered: bool,
    initial_error: Option<BridgeError>,
    /// The failure of each read that failed after the first read answered and
    /// has not answered since, the latest last.
    failed_reads: Vec<(ListRead, BridgeError)>,
    viewport: Range<usize>,
    reported: Option<BridgeRowsOnScreen>,
    reveal: Option<Range<usize>>,
    kept: Option<KeptTopRow>,
    /// How many rows further down the list core has moved the row it keeps, summed over the
    /// answers. A view that records a place with the sum finds the row again as far down as the
    /// sum grew since.
    top_row_moved_by: i64,
    /// Where the answers alone put the view while the kept row is past the rows counted:
    /// the position and offset of the first such report after the last answer.
    placed_by_answers: Option<(usize, Pixels)>,
    waiting: Waiting<ListWait>,
    sections_answered: bool,
    sections_revision: u64,
}

impl<Row, Extra, Sections, Mark> PaginatedList<Row, Extra, Sections, Mark>
where
    Row: 'static,
    Extra: 'static,
    Sections: 'static,
    Mark: Clone + PartialEq + 'static,
{
    pub fn new(
        queries: BridgeListQueries<Row, Extra, Sections, Mark>,
        unanswered: UnansweredCount,
        on_cancel_error: impl Fn(BridgeError) + 'static,
    ) -> Self {
        Self {
            queries,
            view: None,
            marks: Vec::new(),
            drawn_marks: Vec::new(),
            same_rows: None,
            rows_read: ScreenSubscription::default(),
            count_read: ScreenSubscription::default(),
            sections_read: ScreenSubscription::default(),
            unanswered,
            on_cancel_error: Rc::new(on_cancel_error),
            window: None,
            fresh_window: false,
            count: None,
            replacement: None,
            displayed_count: None,
            sections: None,
            first_read_answered: false,
            initial_error: None,
            failed_reads: Vec::new(),
            viewport: 0..1,
            reported: None,
            reveal: None,
            kept: None,
            top_row_moved_by: 0,
            placed_by_answers: None,
            waiting: Waiting::default(),
            sections_answered: false,
            sections_revision: 0,
        }
    }

    /// The positions the list last heard are on screen, which it reads around.
    pub fn viewport(&self) -> Range<usize> {
        self.viewport.clone()
    }

    pub fn open(&mut self, cx: &mut Context<Self>) {
        drop(self.suspend());
        self.count = None;
        self.open_reads(cx);
    }

    pub fn resume(&mut self, cx: &mut Context<Self>) {
        if !self.rows_read.is_running() {
            self.open(cx);
        }
    }

    /// Replace the request while retaining the window and viewport it replaces.
    pub fn replace(
        &mut self,
        queries: BridgeListQueries<Row, Extra, Sections, Mark>,
        cx: &mut Context<Self>,
    ) {
        self.replace_at(queries, 0, cx);
    }

    /// Replace the request and read it from `start`, while retaining the window it replaces.
    pub fn replace_at(
        &mut self,
        queries: BridgeListQueries<Row, Extra, Sections, Mark>,
        start: usize,
        cx: &mut Context<Self>,
    ) {
        let positions = start..start.saturating_add(self.viewport.len());
        self.replace_around(queries, positions, cx);
    }

    /// [`PaginatedList::replace_at`], reading around `positions` whatever the view reported of
    /// the rows it replaces.
    pub fn replace_around(
        &mut self,
        queries: BridgeListQueries<Row, Extra, Sections, Mark>,
        positions: Range<usize>,
        cx: &mut Context<Self>,
    ) {
        self.read_instead(queries, positions, None, cx);
    }

    /// [`PaginatedList::replace_at`] for a view whose top row `queries` has at `anchor`: the
    /// list keeps that row from the first answer of the new read.
    pub fn replace_keeping(
        &mut self,
        queries: BridgeListQueries<Row, Extra, Sections, Mark>,
        anchor: ListAnchor,
        cx: &mut Context<Self>,
    ) {
        let positions = anchor.position..anchor.position.saturating_add(self.viewport.len());
        let kept = KeptTopRow { offset: Some(anchor.offset), moved_to: None };
        self.read_instead(queries, positions, Some(kept), cx);
    }

    /// The kept row is `offset` from the view's top now.
    pub fn keep_offset(&mut self, offset: Pixels) {
        if let Some(kept) = &mut self.kept {
            kept.offset = Some(offset);
        }
    }

    fn read_instead(
        &mut self,
        queries: BridgeListQueries<Row, Extra, Sections, Mark>,
        positions: Range<usize>,
        kept: Option<KeptTopRow>,
        cx: &mut Context<Self>,
    ) {
        self.viewport = positions;
        self.kept = kept;
        self.queries = queries;
        self.retry(cx);
    }

    pub fn retry(&mut self, cx: &mut Context<Self>) {
        drop(self.suspend());
        if self.window.is_some() {
            self.replacement = Some(Replacement::Waiting);
        } else {
            // With no rows to retain, the count goes with the request it answered.
            self.count = None;
            self.displayed_count = None;
        }
        self.open_reads(cx);
    }

    pub fn suspend(&mut self) -> [SubscriptionEnd; 3] {
        self.view = None;
        self.replacement = None;
        self.fresh_window = false;
        self.reported = None;
        self.reveal = None;
        self.waiting.release_all();
        [self.rows_read.stop(), self.count_read.stop(), self.sections_read.stop()]
    }

    fn open_reads(&mut self, cx: &mut Context<Self>) {
        self.sections_answered = self.queries.sections.is_none();
        self.initial_error = None;
        self.failed_reads.clear();
        match (self.queries.count)() {
            Ok(source) => {
                let on_cancel_error = self.on_cancel_error.clone();
                self.count_read.start_with_context(
                    source,
                    &self.unanswered,
                    cx,
                    Self::take_count,
                    |list| list.waiting.release_all(),
                    move |error| on_cancel_error(error),
                );
            }
            Err(error) => self.failed(ListRead::Count, error, cx),
        }
        if let Some(sections) = &self.queries.sections {
            match sections() {
                Ok(source) => {
                    let on_cancel_error = self.on_cancel_error.clone();
                    self.sections_read.start_with_context(
                        source,
                        &self.unanswered,
                        cx,
                        |list, answer, cx| {
                            match answer {
                                Err(error) => list.failed(ListRead::Sections, error, cx),
                                Ok(sections) => {
                                    list.answered(ListRead::Sections, cx);
                                    list.sections_answered = true;
                                    list.set_sections(Some(sections));
                                    list.update_first_answer();
                                }
                            }
                            list.settle_waits();
                            Delivery::Changed
                        },
                        |list| list.settle_waits(),
                        move |error| on_cancel_error(error),
                    );
                }
                Err(error) => self.failed(ListRead::Sections, error, cx),
            }
        } else {
            self.set_sections(None);
        }

        let range = self.viewport.clone();
        let shown = self.on_screen(&range);
        match (self.queries.view)(shown) {
            Ok(view) => {
                let on_cancel_error = self.on_cancel_error.clone();
                self.rows_read.start_with_context(
                    view.values.clone(),
                    &self.unanswered,
                    cx,
                    Self::take_rows,
                    |list| {
                        list.reveal = None;
                        list.waiting.release_all();
                    },
                    move |error| on_cancel_error(error),
                );
                self.reported = Some(shown);
                if !self.marks.is_empty() {
                    (view.set_marks)(self.marks.clone());
                }
                self.view = Some(view);
            }
            Err(error) => self.failed(ListRead::Rows, error, cx),
        }
        cx.notify();
    }

    fn set_sections(&mut self, sections: Option<Sections>) {
        self.sections = sections;
        self.sections_revision += 1;
    }

    fn failed(&mut self, read: ListRead, error: BridgeError, cx: &mut Context<Self>) {
        if matches!(error, BridgeError::Cancelled | BridgeError::ShuttingDown) {
            return;
        }
        self.cancel_reveal();
        self.waiting.release_all();
        if self.first_read_answered {
            cx.emit(ListReadFailed(error.clone()));
            self.failed_reads.retain(|(failed, _)| *failed != read);
            self.failed_reads.push((read, error));
        } else {
            self.initial_error = Some(error);
        }
    }

    /// `read` answered, so a failure it had is over. The observers hear it
    /// whether or not the answer changes what they draw.
    fn answered(&mut self, read: ListRead, cx: &mut Context<Self>) {
        self.placed_by_answers = None;
        let failures = self.failed_reads.len();
        self.failed_reads.retain(|(failed, _)| *failed != read);
        if self.failed_reads.len() != failures {
            cx.notify();
        }
    }

    fn take_count(
        &mut self,
        answer: Result<LibraryListCount<Extra>, BridgeError>,
        cx: &mut Context<Self>,
    ) -> Delivery {
        match answer {
            Ok(count) => {
                self.answered(ListRead::Count, cx);
                match self.replacement.take() {
                    Some(Replacement::Rows(rows)) => {
                        self.count = Some(count);
                        self.report();
                        return self.publish_rows(rows);
                    }
                    Some(Replacement::Waiting | Replacement::Count(_)) => {
                        self.replacement = Some(Replacement::Count(count));
                        self.report();
                        self.settle_waits();
                        return Delivery::Unchanged;
                    }
                    None => {}
                }
                if self.fresh_window || self.window.is_none() {
                    self.displayed_count = Some(count.rows);
                }
                self.count = Some(count);
                self.update_first_answer();
                self.report();
                self.settle_waits();
                Delivery::Changed
            }
            Err(error) => {
                self.failed(ListRead::Count, error, cx);
                Delivery::Changed
            }
        }
    }

    fn take_rows(
        &mut self,
        answer: Result<ListViewDelivery<Row, Mark>, BridgeError>,
        cx: &mut Context<Self>,
    ) -> Delivery {
        match answer {
            Ok(next) => {
                self.answered(ListRead::Rows, cx);
                self.follow_kept_row(next.top_row_moved_by);
                match self.replacement.take() {
                    Some(Replacement::Count(count)) => self.count = Some(count),
                    Some(Replacement::Waiting | Replacement::Rows(_)) => {
                        self.replacement = Some(Replacement::Rows(next));
                        self.settle_waits();
                        return Delivery::Unchanged;
                    }
                    None => {}
                }
                let only_followed = self.answers_only_followed_marks(&next);
                let delivery = self.publish_rows(next);
                if only_followed {
                    cx.emit(ListFollowedMarkAnswered);
                    return Delivery::Unchanged;
                }
                delivery
            }
            Err(error) => {
                self.failed(ListRead::Rows, error, cx);
                Delivery::Changed
            }
        }
    }

    /// Whether `next` differs from the window only in what it says of
    /// followed marks.
    fn answers_only_followed_marks(&self, next: &ListViewDelivery<Row, Mark>) -> bool {
        let (true, Some(window), Some(same_rows)) =
            (self.fresh_window, &self.window, self.same_rows)
        else {
            return false;
        };
        let (
            BesideRows::AlbumGrid { marked: had_marked, groups: had_groups },
            BesideRows::AlbumGrid { marked, groups },
        ) = (&window.beside, &next.beside)
        else {
            return false;
        };
        window.start == next.start
            && had_groups == groups
            && had_marked != marked
            && same_rows(&window.rows, &next.rows)
            && self.drawn_marks.iter().all(|mark| window.answer(mark) == next.answer(mark))
    }

    /// Take how far core moved the kept row, which one answer says, so the list holds the
    /// row's position until the view reports its top row again. Each answer is taken as it
    /// arrives, also one that a later answer of the same read replaces before it is shown.
    fn follow_kept_row(&mut self, moved_by: i64) {
        self.top_row_moved_by += moved_by;
        if let Some(kept) = self.kept.as_mut().filter(|_| moved_by != 0) {
            // Core keeps the first row on screen, and moved its positions on screen with it. The
            // list moves its own too, so that a report it makes before the view lays out again
            // names them. The next report reaches core even when it names the positions of the
            // last one.
            let position = self.viewport.start.saturating_add_signed(moved_by as isize);
            kept.moved_to = Some(position);
            self.viewport = position..position + self.viewport.len();
            self.reported = None;
        }
    }

    fn publish_rows(&mut self, next: ListViewDelivery<Row, Mark>) -> Delivery {
        self.fresh_window = true;
        self.window = Some(next);
        if let Some(count) = &self.count {
            self.displayed_count = Some(count.rows);
        }
        self.update_first_answer();
        self.settle_waits();
        Delivery::Changed
    }

    fn update_first_answer(&mut self) {
        if self.fresh_window && self.count.is_some() && self.sections_answered {
            self.first_read_answered = true;
            self.initial_error = None;
        }
    }

    pub fn wait_for_rows(&self) -> impl Future<Output = ()> + use<Row, Extra, Sections, Mark> {
        self.wait_for(ListWait::Rows)
    }

    pub fn wait_for_count(&self) -> impl Future<Output = ()> + use<Row, Extra, Sections, Mark> {
        self.wait_for(ListWait::Count)
    }

    pub fn wait_for_answers(&self) -> impl Future<Output = ()> + use<Row, Extra, Sections, Mark> {
        self.wait_for(ListWait::Answers)
    }

    pub fn wait_for_reveal(
        &self,
        position: usize,
    ) -> impl Future<Output = ()> + use<Row, Extra, Sections, Mark> {
        self.wait_for(ListWait::Reveal(position))
    }

    fn wait_for(
        &self,
        key: ListWait,
    ) -> impl Future<Output = ()> + use<Row, Extra, Sections, Mark> {
        let ready = self.is_settled(&key);
        let answered = self.waiting.wait(key, ready);
        // The list's reads count themselves, so a command that waits for their
        // answers doesn't.
        await_answer(answered)
    }

    fn is_settled(&self, key: &ListWait) -> bool {
        if self.initial_error.is_some() || self.read_error().is_some() {
            return true;
        }
        match key {
            ListWait::Rows => {
                self.fresh_window
                    || matches!(self.replacement, Some(Replacement::Rows(_)))
                    || !self.rows_read.is_running()
            }
            ListWait::Count => self.requested_count().is_some() || !self.count_read.is_running(),
            ListWait::Answers => {
                (self.sections_answered || !self.sections_read.is_running())
                    && self.is_settled(&ListWait::Rows)
                    && self.is_settled(&ListWait::Count)
            }
            ListWait::Reveal(position) => {
                !self.rows_read.is_running()
                    || self.ready_reveal() == Some(*position)
                    || !self.reveal.as_ref().is_some_and(|range| range.start == *position)
            }
        }
    }

    fn settle_waits(&self) {
        self.waiting.release(|key| self.is_settled(key));
    }

    pub fn has_window(&self) -> bool {
        self.window.is_some()
    }

    pub fn has_requested_window(&self) -> bool {
        self.fresh_window && self.replacement.is_none()
    }

    /// Whether the window, the count and the sections all answer the request
    /// asked last.
    pub fn answers_the_request(&self) -> bool {
        self.has_requested_window() && self.sections_answered
    }

    /// Changes each time the sections do, so that a view need not compare
    /// them.
    pub fn sections_revision(&self) -> u64 {
        self.sections_revision
    }

    pub fn row(&self, position: usize) -> Option<&Row> {
        self.window.as_ref()?.row(position)
    }

    /// The rows the latest window delivered.
    pub fn delivered(&self) -> &[Row] {
        self.window.as_ref().map_or(&[], |window| &window.rows)
    }

    /// Have the window's read mark the rows of `drawn` and of `followed`, in
    /// this view of the list and in the ones that replace it. The list's
    /// observers draw from where the `drawn` rows are, and nothing from where
    /// the `followed` one is while the rows stay, so an answer that says only
    /// that emits [`ListFollowedMarkAnswered`] and notifies nobody. While the
    /// read marks each of them already, it keeps what it marks, so that
    /// dropping a mark reads nothing again.
    pub fn set_marks(&mut self, drawn: Vec<Mark>, followed: Option<Mark>)
    where
        Row: PartialEq,
    {
        self.same_rows = Some(|a, b| a == b);
        let mut marks = drawn.clone();
        marks.extend(followed.filter(|followed| !drawn.contains(followed)));
        self.drawn_marks = drawn;
        if marks.iter().all(|mark| self.marks.contains(mark)) {
            return;
        }
        if let Some(view) = &self.view {
            (view.set_marks)(marks.clone());
        }
        self.marks = marks;
    }

    /// What the latest window says of `mark`, none when its read didn't answer
    /// for it.
    pub fn window_mark(&self, mark: &Mark) -> Option<BridgeAlbumGridWindowMark> {
        let window = self.window.as_ref()?;
        let row = window.answer(mark)?;
        Some(BridgeAlbumGridWindowMark {
            start: window.start as u64,
            row_count: window.rows.len() as u64,
            row: row.map(|row| row as u64),
        })
    }

    /// The artist in whose group the latest window has the row at `position`,
    /// none in a list with no groups.
    pub fn window_section_at(&self, position: usize) -> Option<&str> {
        let group =
            BridgeAlbumGridWindowGroup::of(self.window.as_ref()?.groups(), position as u64)?;
        Some(&group.section_id)
    }

    /// The artists' groups the latest window's rows are in, with the position
    /// after its last row; none before a window arrives.
    pub fn window_groups(&self) -> Option<(Vec<BridgeAlbumGridWindowGroup>, u64)> {
        let window = self.window.as_ref()?;
        Some((window.groups().to_vec(), (window.start + window.rows.len()) as u64))
    }

    pub fn count(&self) -> Option<&LibraryListCount<Extra>> {
        self.count.as_ref()
    }

    pub fn position_count(&self) -> usize {
        self.displayed_count.unwrap_or(0)
    }

    /// The play the latest window names, as [`BesideRows::Upcoming`]; none until a window
    /// answers.
    pub fn play(&self) -> Option<i64> {
        match self.window.as_ref()?.beside {
            BesideRows::Upcoming { play } => play,
            _ => panic!("a delivery of the upcoming list names its play"),
        }
    }

    /// Where the latest window's answer ends the section of a person's page that the list is,
    /// as [`BesideRows::PersonSection`]; None until a window answers.
    pub fn section_end(&self) -> Option<&PersonSectionEnd> {
        self.window.as_ref().map(|window| match &window.beside {
            BesideRows::PersonSection(end) => end,
            _ => panic!("a delivery of a person's section says where the section ends"),
        })
    }

    /// How many positions a list that keeps its top row lays out: none while the
    /// count has none, then the count's, or through the last row delivered while
    /// that is past them. The count and the rows answer apart, so at its end such
    /// a list would otherwise be too short for the row it keeps.
    pub fn stack_position_count(&self) -> usize {
        let counted = self.position_count();
        if counted == 0 {
            return 0;
        }
        let delivered = self.window.as_ref().map_or(0, |window| window.start + window.rows.len());
        counted.max(delivered)
    }

    pub fn sections(&self) -> Option<&Sections> {
        self.sections.as_ref()
    }

    pub fn initial_error(&self) -> Option<&BridgeError> {
        self.initial_error.as_ref()
    }

    /// The failure of the requested window before it replaces the displayed one.
    pub fn replacement_error(&self) -> Option<&BridgeError> {
        self.initial_error.as_ref().or(self.replacement.as_ref().and(self.read_error()))
    }

    /// The failure of the read that failed last, of those that have not
    /// answered since.
    pub fn read_error(&self) -> Option<&BridgeError> {
        self.failed_reads.last().map(|(_, error)| error)
    }

    /// How far down core has moved the rows it kept, summed since the list was made.
    pub fn top_row_moved_by(&self) -> i64 {
        self.top_row_moved_by
    }

    /// Report final data positions and the top row after layout.
    pub fn set_visible(&mut self, range: Range<usize>, anchor: Option<ListAnchor>) {
        if range.is_empty() {
            return;
        }
        self.viewport = range;
        // The rows of a window that is being replaced can be in another order than the ones
        // asked for, so none of them anchors those.
        if self.replacement.is_none() && !self.keeps_anchor(anchor.as_ref()) {
            self.kept =
                anchor.map(|anchor| KeptTopRow { offset: Some(anchor.offset), moved_to: None });
        }
        if self.ready_reveal().is_some_and(|position| self.viewport.contains(&position)) {
            self.reveal = None;
        }
        self.report();
        self.settle_waits();
    }

    /// Where the row drawn at `place` is now.
    pub fn position_of(&self, place: DrawnListPlace) -> usize {
        place.row_moved_by(self.top_row_moved_by)
    }

    /// Keep `row` where it is though the view scrolled it off and shows other
    /// rows, none of which it draws from what core reads until it reports a row
    /// on screen again. The list reports `screen` rows from `row`, so core's
    /// window stays around it.
    pub fn keep_off_screen_row(&mut self, row: usize, screen: usize) {
        self.viewport = row..row + screen;
        if self.replacement.is_none() {
            self.kept = Some(KeptTopRow { offset: None, moved_to: None });
        }
        self.report();
        self.settle_waits();
    }

    /// Whether the kept row stays through the report of `top`, the view's top row. While the
    /// kept row is past the rows counted, the list may have too few rows below it to put it
    /// on top, so it stays until the person scrolls from where the answers put the view.
    fn keeps_anchor(&mut self, top: Option<&ListAnchor>) -> bool {
        let moved_to = self.kept.as_ref().and_then(|kept| kept.moved_to);
        let past_count = moved_to.is_some_and(|position| position >= self.position_count());
        let Some(top) = top.filter(|_| past_count) else { return false };
        let place = (top.position, top.offset);
        place == *self.placed_by_answers.get_or_insert(place)
    }

    pub fn reveal(&mut self, position: usize) {
        self.reveal = Some(position..position.saturating_add(self.viewport.len()));
        self.report();
        self.settle_waits();
    }

    pub fn ready_reveal(&self) -> Option<usize> {
        let position = self.reveal.as_ref()?.start;
        (self.fresh_window && self.row(position).is_some()).then_some(position)
    }

    pub fn cancel_reveal(&mut self) {
        self.reveal = None;
        self.report();
        self.settle_waits();
    }

    /// Where core moved the row last reported at the top, and the offset from the top of the
    /// view that the row had. None until core moves it, for a row the view scrolled off, and
    /// while [`Self::stack_position_count`] lays out no row there.
    pub fn anchor_position(&self) -> Option<(usize, Pixels)> {
        let kept = self.kept.as_ref()?;
        let position = kept.moved_to?;
        let offset = kept.offset?;
        (position < self.stack_position_count()).then_some((position, offset))
    }

    fn report(&mut self) {
        let Some(view) = &self.view else { return };
        let rows = self.requested_count().map(|count| count.rows);
        let mut visible = self.viewport.clone();
        if let Some(rows) = rows {
            if self.reveal.as_ref().is_some_and(|range| range.start >= rows) {
                self.reveal = None;
            }
            visible.end = visible.end.min(rows);
        }
        if let Some(range) = &self.reveal {
            visible = range.clone();
            if let Some(rows) = rows {
                visible.end = visible.end.min(rows);
            }
        }
        if visible.is_empty() {
            return;
        }
        let shown = self.on_screen(&visible);
        if self.reported != Some(shown) {
            (view.set_visible)(shown);
            self.reported = Some(shown);
        }
    }

    /// The rows at `positions` on screen as the list reports them. The list keeps its top row
    /// once the view has reported one, or a replacement was told of one, while no reveal waits
    /// to take the screen elsewhere.
    fn on_screen(&self, positions: &Range<usize>) -> BridgeRowsOnScreen {
        BridgeRowsOnScreen {
            first: positions.start as u64,
            last: (positions.end - 1) as u64,
            keeps_top_row: self.kept.is_some() && self.reveal.is_none(),
        }
    }

    fn requested_count(&self) -> Option<&LibraryListCount<Extra>> {
        match &self.replacement {
            Some(Replacement::Count(count)) => Some(count),
            Some(_) => None,
            None => self.count.as_ref(),
        }
    }
}
