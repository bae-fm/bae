//! One long list as its screen reads it: one live window of the list, which
//! core places and sizes from the rows the screen shows. The window's query
//! reads its rows and the position of its first row on one snapshot, so each
//! answer places its own rows.
//!
//! The screen reports the first and last row it shows, and whether it keeps
//! its top row where it is ([`BridgeRowsOnScreen`]), and core keeps the
//! window around them: the rows on screen plus about one screen above and
//! one below. When the rows on screen come near the window's edge, core
//! starts the window again a screen above them, from a row the window holds,
//! whose sort values are the new window's start; a row the window doesn't
//! hold, after a jump, core finds by offset once. A screen may also mark what
//! it looks for among the window's rows ([`ListViewHandle::set_marks`]),
//! which the view asks its window's query for with the window.
//!
//! While the screen keeps its top row, the view also has that row's key: its
//! sort values, and what names it, which is those values or an id that the
//! list gives beside them. When an answer places the row at another position,
//! because rows came, went or moved above it, the view moves the positions on
//! screen with it before it places the window. When an answer lacks the row,
//! the view asks for the window that starts at the row's sort values, whose
//! answer says where the row is, or that the row is gone. A report names
//! positions of the value the screen has, so the view adds to it how far it
//! has moved the positions since that value. The handle gives each value with how many rows
//! further down the list the kept row is than in the value the screen has,
//! which the screen adds to the position it has that row at.
//!
//! The view holds the latest answer of the window's live query, until it
//! reruns, the rows on screen and the marks last reported, whether the screen
//! keeps its top row, that row's key and position, how far the view has moved
//! the positions on screen, and nothing else.
//!
//! In debug builds, the store counts each value from the run of its query
//! until the screen asks for the value after it (`Counted`), so the view
//! passes each answer's part of the count on with the value it makes. The
//! view reads its window as one of core's own readers, and the values it
//! sends count in the screen's handle's share (spec §11.5). The view's first
//! value counts from [`ListView::open`], and each report of the rows on screen
//! counts until the view has placed its window for them.
//!
//! The view runs as a task of the owner that opens it ([`ListView::open`]), which
//! holds the list's reads. The screen holds a [`ListViewHandle`]: it sends
//! the rows on screen through it and receives the window's rows.

use super::values::{ListWindowValue, ViewedWindow};
use bae_app_base::CancellationToken;
use bae_store::list_windows::{OrderKey, RowsBefore};
use bae_store::live_query::LiveQueryError;
use bae_store::live_results::{Counted, Handed, ReadDelivery, Undelivered, UndeliveredChanges};
use bae_store::ListWindow;
use std::future::Future;
use std::pin::Pin;
use tokio::sync::mpsc;

/// The rows a screen shows: the positions of its first and last row on
/// screen, `first` at most `last`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Visible {
    first: u64,
    last: u64,
}

impl Visible {
    /// The rows from `first` to `last`, either way round.
    pub fn new(first: u64, last: u64) -> Self {
        Self { first: first.min(last), last: first.max(last) }
    }

    /// How many rows the screen shows.
    fn rows(self) -> u64 {
        self.last - self.first + 1
    }

    /// The first and last position, which the fake core of a development build
    /// keeps.
    #[cfg(debug_assertions)]
    pub fn ends(self) -> (u64, u64) {
        (self.first, self.last)
    }

    /// The same number of rows, `by` positions further down the list.
    pub fn moved_by(self, by: i64) -> Self {
        Self::new(self.first.saturating_add_signed(by), self.last.saturating_add_signed(by))
    }
}

/// What a screen reports of the rows it shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Record)]
pub struct BridgeRowsOnScreen {
    /// The position of the first row on screen, or of the row the screen keeps
    /// while it shows other rows.
    pub first: u64,
    /// The position of the last row on screen, or, while the screen keeps a
    /// row it shows no longer, of the last of a screen of rows from that one.
    pub last: u64,
    /// Whether the screen keeps its top row on screen where it is when rows
    /// come or go above it.
    pub keeps_top_row: bool,
}

/// The rows on screen as the view places its window for them.
struct OnScreen {
    visible: Visible,
    keeps_top_row: bool,
    /// The row the screen keeps, from the first answer that had it first on
    /// screen.
    top: Option<TopRow>,
    /// How far the view has moved the positions on screen with that row, in
    /// all.
    moved: i64,
}

/// The row a screen keeps on top: its key, which has its sort values and names
/// it, and its position in the answer that last had it.
struct TopRow {
    key: OrderKey,
    position: u64,
}

impl OnScreen {
    fn new(rows: BridgeRowsOnScreen) -> Self {
        Self {
            visible: Visible::new(rows.first, rows.last),
            keeps_top_row: rows.keeps_top_row,
            top: None,
            moved: 0,
        }
    }

    /// Take the screen's report `rows`, made from a value by which the view
    /// had moved the positions on screen `taken` rows. The positions of a
    /// screen that keeps its top row are where the rows it names are now.
    fn report(&mut self, rows: BridgeRowsOnScreen, taken: i64) {
        let visible = Visible::new(rows.first, rows.last);
        self.visible =
            if rows.keeps_top_row { visible.moved_by(self.moved - taken) } else { visible };
        self.keeps_top_row = rows.keeps_top_row;
    }
}

/// The window's rows as the screen draws them: the first at position
/// `before.row`, each next one at the position after.
#[derive(Debug, Clone)]
pub struct ListViewValue<R> {
    /// The rows before the window's first row, and before the group of the
    /// window's key.
    pub before: RowsBefore,
    pub rows: R,
    /// How many rows further down the list the row the screen keeps on top is
    /// than in the value the screen has; 0 when the view has not moved it
    /// since. The handle sets it as it gives the screen the value.
    pub top_row_moved_by: i64,
    /// How far the view had moved the positions on screen when it made the
    /// value, which the handle gives the screen's later reports.
    moved: i64,
}

/// A value on its way to the screen.
type Sent<R> = Counted<Result<ListViewValue<R>, LiveQueryError>>;

/// The rows on screen as the handle reports them to the view, how far the
/// view had moved the positions by the value the screen has, and the report's
/// part of the store's count.
type Reported = (BridgeRowsOnScreen, i64, Undelivered);

/// `value` takes the place of the value waiting to be sent, if one is,
/// keeping its part when `value` has none of its own. The part of `value`
/// moves to the screen's share, `screen`. The part that stays stands for the
/// results of both values, so a save that waited for either one waits until
/// the screen took `value`.
fn give_way<R>(
    unsent: &mut Option<Sent<R>>,
    value: Result<ListViewValue<R>, LiveQueryError>,
    count: Option<Undelivered>,
    screen: &ReadDelivery,
) {
    let count = count.map(|of_reads| {
        let mut part = screen.part();
        part.take_over(of_reads);
        part
    });
    let waiting = unsent.take().and_then(|waiting| waiting.into_parts().1);
    *unsent = Some(Counted::new(value, Undelivered::joined(count, waiting)));
}

/// The key of the row at a position, read once by offset: `None` for a list
/// with no rows. The read fails as the list's reads do, and is cancelled
/// once the list closes.
pub type KeyAt = Pin<Box<dyn Future<Output = Result<Option<OrderKey>, LiveQueryError>> + Send>>;

/// Opens a list's window, asked for the screen's marks.
pub type OpenWindow<R, M> = Box<dyn Fn(ListWindow, &M) -> ViewedWindow<R, M> + Send + Sync>;

/// The reads of one list that its view opens: its window, and the key at a
/// position. `M` is what the screen marks among the window's rows, nothing for
/// a list that marks none.
pub struct ListReads<R, M = ()> {
    pub window: OpenWindow<R, M>,
    pub key_at: Box<dyn Fn(u64) -> KeyAt + Send + Sync>,
}

/// Where the view moves its window, from the rows on screen and the window's
/// last answer.
#[derive(Debug, Clone, PartialEq)]
enum Move {
    /// The window holds the rows on screen and a margin on each side.
    Stay,
    /// A window whose start is the list's top, or a row the window holds.
    To(ListWindow),
    /// A window starting at a position no row the window holds is at.
    Jump { position: u64, limit: u64 },
}

/// The window's last answer as the screen places it: the request it
/// answers, the position of its first row, and its rows' keys.
struct Placed<'a> {
    window: &'a ListWindow,
    start: u64,
    keys: &'a [OrderKey],
}

impl<'a> Placed<'a> {
    /// The key of the row at `position`, when the window has it.
    fn key_at(&self, position: u64) -> Option<&'a OrderKey> {
        let at = usize::try_from(position.checked_sub(self.start)?).ok()?;
        self.keys.get(at)
    }

    /// The position of the row that `key` names, when the window has it.
    fn position_of(&self, key: &OrderKey) -> Option<u64> {
        let at = self.keys.iter().position(|held| held.names_row_of(key))?;
        Some(self.start + at as u64)
    }
}

/// A list's window by position: where it starts and how many rows it asks
/// for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WindowSpan {
    pub start: u64,
    pub limit: u64,
}

impl WindowSpan {
    /// The window for the rows `visible` on screen: those rows and one screen
    /// of rows on each side.
    pub fn around(visible: Visible) -> Self {
        let screen = visible.rows();
        Self { start: visible.first.saturating_sub(screen), limit: 3 * screen }
    }

    /// The positions this window has in a list of `rows` rows, which the fixed
    /// queries and the fake core of a development build answer with.
    #[cfg(debug_assertions)]
    pub fn positions_in(self, rows: usize) -> std::ops::Range<usize> {
        let start = (self.start as usize).min(rows);
        start..start.saturating_add(self.limit as usize).min(rows)
    }

    /// Where this window goes for the rows `visible` on screen, once it has
    /// answered with `held` rows, or `None` while it stays. The window moves
    /// once the rows on screen come within half a screen of an edge past which
    /// the list goes on, or once the screen shows more rows than it was sized
    /// for.
    pub fn moved(self, visible: Visible, held: u64) -> Option<Self> {
        let around = Self::around(visible);
        let near = visible.rows().div_ceil(2);
        let short = self.limit < around.limit;
        let near_top = self.start > 0 && visible.first < self.start + near;
        let near_end = held == self.limit && visible.last + near >= self.start + held;
        (short || near_top || near_end).then_some(around)
    }
}

/// Where the window goes for the rows `visible` on screen, given where it
/// stands.
fn wanted(visible: Visible, placed: Option<Placed<'_>>) -> Move {
    let span = match &placed {
        None => Some(WindowSpan::around(visible)),
        Some(placed) => WindowSpan { start: placed.start, limit: placed.window.limit }
            .moved(visible, placed.keys.len() as u64),
    };
    match span {
        Some(span) => start_at(span.start, span.limit, placed.as_ref()),
        None => Move::Stay,
    }
}

/// The window of `limit` rows from the row at `position`: the list's top, a
/// row `placed` holds, or else a jump.
fn start_at(position: u64, limit: u64, placed: Option<&Placed<'_>>) -> Move {
    if position == 0 {
        return Move::To(ListWindow::top(limit));
    }
    let held = placed.and_then(|placed| placed.key_at(position).cloned());
    match held {
        Some(from) => Move::To(ListWindow { from: Some(from), limit }),
        None => Move::Jump { position, limit },
    }
}

/// One list read for its screen: the window core keeps around the rows on
/// screen, with the position of its first row. The task [`ListView::open`]
/// returns runs it; the screen's [`ListViewHandle`] reports the rows on
/// screen and receives each value.
pub struct ListView<R, M = ()> {
    reads: ListReads<R, M>,
    state: State<R, M>,
    /// The share of the store's count of the screen's handle.
    #[expect(
        clippy::read_kept_state,
        reason = "counts changes on their way in debug builds and holds no row of a read"
    )]
    screen: ReadDelivery,
}

/// The view's window read and its latest answer, for the window last
/// requested.
struct State<R, M> {
    window: Option<ViewedWindow<R, M>>,
    /// The window last requested.
    request: Option<ListWindow>,
    /// What the screen last marked, which each window is asked for.
    marks: M,
    /// The window's answer to `request`.
    answer: Option<ListWindowValue<R>>,
    /// Whether `answer` changed since the view last sent it.
    fresh: bool,
    /// The part of the store's count of the latest answer that no value the
    /// view sends holds yet.
    #[expect(
        clippy::read_kept_state,
        reason = "counts changes on their way in debug builds and holds no row of a read"
    )]
    count: Option<Undelivered>,
}

impl<R, M: Default> Default for State<R, M> {
    fn default() -> Self {
        Self {
            window: None,
            request: None,
            marks: M::default(),
            answer: None,
            fresh: false,
            count: None,
        }
    }
}

impl<R, M> State<R, M>
where
    R: Clone + Send + 'static,
    M: Clone + PartialEq + Send + Sync + 'static,
{
    /// The window's answer to `request`, placed.
    fn placed(&self) -> Option<Placed<'_>> {
        let answer = self.answer.as_ref()?;
        Some(Placed { window: &answer.window, start: answer.before.row, keys: &answer.keys })
    }

    /// The window's rows with the position of its first row, once the window
    /// has answered since the view last sent them.
    #[expect(
        clippy::read_kept_state,
        reason = "marks the latest answer of the window's live query as sent; a flag over the answer a long list's view holds, not rows"
    )]
    fn take_fresh(&mut self, on_screen: &OnScreen) -> Option<ListViewValue<R>> {
        if !self.fresh {
            return None;
        }
        let answer = self.answer.as_ref()?;
        self.fresh = false;
        Some(ListViewValue {
            before: answer.before,
            rows: answer.rows.clone(),
            top_row_moved_by: 0,
            moved: on_screen.moved,
        })
    }

    /// Move the positions on screen with the row the screen keeps, as the
    /// window's answer places it, and keep the row that is then first on
    /// screen. A window that lacks the row is asked for again from that row's
    /// sort values.
    fn follow(
        &mut self,
        reads: &ListReads<R, M>,
        on_screen: &mut OnScreen,
        screen: &ReadDelivery,
    ) -> Result<(), LiveQueryError> {
        if !on_screen.keeps_top_row {
            on_screen.top = None;
            return Ok(());
        }
        let Some(placed) = self.placed() else {
            return Ok(());
        };
        if let Some(top) = &on_screen.top {
            match placed.position_of(&top.key) {
                Some(position) => {
                    let by = position as i64 - top.position as i64;
                    on_screen.visible = on_screen.visible.moved_by(by);
                    on_screen.moved += by;
                }
                None if placed.window.from.as_ref() != Some(&top.key) => {
                    let limit = WindowSpan::around(on_screen.visible).limit;
                    let window = ListWindow { from: Some(top.key.clone()), limit };
                    return self.request(reads, window, screen);
                }
                // The window starts at the row's sort values and lacks it:
                // the row is gone, and the screen stays at its position.
                None => {}
            }
        }
        let position = on_screen.visible.first;
        on_screen.top = placed.key_at(position).map(|key| TopRow { key: key.clone(), position });
        Ok(())
    }

    /// Ask for `window`: the window's read moves to it, and feeds the screen
    /// read `screen`. A read answers a request equal to the one before it no
    /// second time, so the view keeps its answer for the window it last asked
    /// for.
    fn request(
        &mut self,
        reads: &ListReads<R, M>,
        window: ListWindow,
        screen: &ReadDelivery,
    ) -> Result<(), LiveQueryError> {
        if self.request.as_ref() == Some(&window) {
            return Ok(());
        }
        match &self.window {
            Some(read) => read.set(window.clone(), &self.marks)?,
            None => {
                let read = (reads.window)(window.clone(), &self.marks);
                read.delivery().feeds(screen, "window");
                self.window = Some(read);
            }
        }
        #[expect(
            clippy::read_kept_state,
            reason = "replaces the window the view asks for and drops the answer its read will give anew; the view holds only the latest answer of its window's live query"
        )]
        {
            self.answer = None;
            self.fresh = false;
            self.request = Some(window);
        }
        Ok(())
    }

    /// Ask the window for `marks` from now on. The window stands, and so does
    /// its last answer until the query answers for `marks`.
    fn mark(&mut self, marks: M) -> Result<(), LiveQueryError> {
        #[expect(
            clippy::read_kept_state,
            reason = "keeps what the screen last asked the window to mark, a parameter of the window's live query that each window the view asks for takes; no row of a read"
        )]
        {
            self.marks = marks;
        }
        if let (Some(read), Some(window)) = (&self.window, &self.request) {
            read.set(window.clone(), &self.marks)?;
        }
        Ok(())
    }

    /// Keep `answer` when it answers the window last requested.
    fn take(
        &mut self,
        answer: Result<ListWindowValue<R>, LiveQueryError>,
    ) -> Result<(), LiveQueryError> {
        let answer = answer?;
        #[expect(
            clippy::read_kept_state,
            reason = "keeps the latest answer of the window's live query, when it answers the window last requested"
        )]
        if self.request.as_ref() == Some(&answer.window) {
            self.answer = Some(answer);
            self.fresh = true;
        }
        Ok(())
    }

    /// The next answer of the window's read.
    async fn answer(&self) -> Counted<Result<ListWindowValue<R>, LiveQueryError>> {
        match &self.window {
            Some(read) => read.next_counted().await,
            None => std::future::pending().await,
        }
    }

    /// End the view's read.
    async fn cancel(&self) {
        if let Some(read) = &self.window {
            read.cancel().await;
        }
    }
}

impl<R, M> ListView<R, M>
where
    R: Clone + PartialEq + Send + Sync + 'static,
    M: Clone + Default + PartialEq + Send + Sync + 'static,
{
    /// Open the view of the list `reads` reads, with the rows `visible` on
    /// screen: the handle the screen holds, and the view's task, which its
    /// owner runs until it returns or `stop` is cancelled. The handle's
    /// `cancel` cancels `stop`. The view counts in `changes`, the count of the
    /// store its reads read.
    pub fn open(
        reads: ListReads<R, M>,
        visible: BridgeRowsOnScreen,
        stop: CancellationToken,
        changes: UndeliveredChanges,
    ) -> (ListViewHandle<R, M>, impl Future<Output = ()> + Send + 'static) {
        let (reported, reports) = mpsc::unbounded_channel();
        let (marked, marks) = mpsc::unbounded_channel();
        let (sent, received) = mpsc::channel(1);
        let screen = changes.read(None);
        screen.hand_to_app();
        let state = State { count: Some(screen.part()), ..State::default() };
        let view = ListView { reads, state, screen: screen.clone() };
        let handle = ListViewHandle {
            visible: reported,
            marked,
            values: tokio::sync::Mutex::new(received),
            taken: std::sync::Mutex::new(Taken::default()),
            screen,
            changes,
            stop,
        };
        (handle, view.run(visible, reports, marks, sent))
    }

    /// Move the window where the rows on screen want it, once the window last
    /// asked for has answered and been placed, or at once when there is none
    /// yet. The positions on screen first move with the row the screen keeps.
    async fn place(&mut self, on_screen: &mut OnScreen) -> Result<(), LiveQueryError> {
        self.state.follow(&self.reads, on_screen, &self.screen)?;
        if self.state.request.is_some() && self.state.placed().is_none() {
            return Ok(());
        }
        let window = match wanted(on_screen.visible, self.state.placed()) {
            Move::Stay => return Ok(()),
            Move::To(window) => window,
            Move::Jump { position, limit } => {
                let from = (self.reads.key_at)(position).await?;
                ListWindow { from, limit }
            }
        };
        self.state.request(&self.reads, window, &self.screen)
    }

    /// Keep the window around the rows on screen, `shown` at first and then as
    /// `reports` gives them, and send `values` the window's rows each time
    /// the window's read answers. A failed read is sent as its error, and the
    /// view goes on. A value the screen has not taken yet gives way to a later
    /// one, and each value counts in the screen's share in place of the
    /// answers it was made from. The view ends its reads and returns once the
    /// screen's handle is gone, or once its reads are cancelled, as closing
    /// the library cancels them: a cancelled read answers at once every time
    /// it is asked, so it has nothing more to send.
    async fn run(
        mut self,
        shown: BridgeRowsOnScreen,
        mut reports: mpsc::UnboundedReceiver<Reported>,
        mut marks: mpsc::UnboundedReceiver<(M, Undelivered)>,
        values: mpsc::Sender<Sent<R>>,
    ) {
        let mut on_screen = OnScreen::new(shown);
        let mut unsent: Option<Sent<R>> = None;
        // The part of the count of the rows or marks last reported, until the
        // view has asked its window for them.
        let mut reported: Option<Undelivered> = None;
        loop {
            match self.place(&mut on_screen).await {
                Ok(()) => {}
                Err(LiveQueryError::Cancelled) => break,
                Err(error) => {
                    give_way(&mut unsent, Err(error), self.state.count.take(), &self.screen);
                }
            }
            if let Some(value) = self.state.take_fresh(&on_screen) {
                give_way(&mut unsent, Ok(value), self.state.count.take(), &self.screen);
            }
            // The view has acted on the rows: a window they ask for counts from
            // its request, and one still to answer counts with its read.
            drop(reported.take());
            tokio::select! {
                biased;
                report = reports.recv() => {
                    let Some(mut latest) = report else { break };
                    while let Ok(later) = reports.try_recv() {
                        latest = later;
                    }
                    let (rows, taken, part) = latest;
                    on_screen.report(rows, taken);
                    reported = Some(part);
                }
                report = marks.recv() => {
                    let Some((latest, part)) = report else { break };
                    reported = Some(part);
                    match self.state.mark(latest) {
                        Ok(()) => {}
                        Err(LiveQueryError::Cancelled) => break,
                        Err(error) => {
                            let count = self.state.count.take();
                            give_way(&mut unsent, Err(error), count, &self.screen);
                        }
                    }
                }
                permit = values.reserve(), if unsent.is_some() => {
                    let Ok(permit) = permit else { break };
                    if let Some(value) = unsent.take() {
                        permit.send(value);
                    }
                }
                answer = self.state.answer() => {
                    let (answer, count) = answer.into_parts();
                    self.state.count = Undelivered::joined(count, self.state.count.take());
                    match self.state.take(answer) {
                        Ok(()) => {}
                        Err(LiveQueryError::Cancelled) => break,
                        Err(error) => {
                            let count = self.state.count.take();
                            give_way(&mut unsent, Err(error), count, &self.screen);
                        }
                    }
                }
            }
        }
        self.state.cancel().await;
    }
}

/// The screen's handle on one list's view: it reports the rows on screen,
/// and receives the window's rows. Cancelling it, or dropping it, ends the
/// view.
pub struct ListViewHandle<R, M = ()> {
    visible: mpsc::UnboundedSender<Reported>,
    marked: mpsc::UnboundedSender<(M, Undelivered)>,
    values: tokio::sync::Mutex<mpsc::Receiver<Sent<R>>>,
    /// What the screen has of the values [`Self::next`] returned.
    taken: std::sync::Mutex<Taken>,
    /// The screen's share of the store's count, which its pulls pull.
    screen: ReadDelivery,
    /// The store's count, which each report of the rows on screen or of the
    /// marks counts in.
    changes: UndeliveredChanges,
    stop: CancellationToken,
}

/// What the screen has of the values its handle returned.
#[derive(Default)]
struct Taken {
    /// The part of the store's count of the value [`ListViewHandle::next`]
    /// last returned, until the screen asks again or cancels.
    count: Handed,
    /// How far the view had moved the positions on screen by the value
    /// [`ListViewHandle::next`] last returned.
    returned: i64,
    /// The same of the value the screen last took, which it has once it asks
    /// for the next one.
    taken: i64,
}

impl<R, M> ListViewHandle<R, M> {
    /// The screen shows the rows `rows` now.
    pub fn set_visible(&self, rows: BridgeRowsOnScreen) {
        let report = (rows, self.taken().taken, self.changes.start());
        // A send fails only once the view has ended, which reads no more rows;
        // the part drops with the refused report.
        if let Err(mpsc::error::SendError((refused, ..))) = self.visible.send(report) {
            tracing::debug!(
                "the list's view has ended and takes no report of the rows {refused:?}"
            );
        }
    }

    /// The screen looks for `marks` among the window's rows now.
    pub fn set_marks(&self, marks: M) {
        let report = (marks, self.changes.start());
        // A send fails only once the view has ended, which reads no more rows;
        // the part drops with the refused report.
        if self.marked.send(report).is_err() {
            tracing::debug!("the list's view has ended and takes no report of the marks");
        }
    }

    /// The screen's share of the store's count.
    pub fn delivery(&self) -> &ReadDelivery {
        &self.screen
    }

    /// The window's rows with the position of its first row: one each time
    /// the window's read answers. A failed read is answered as its error. Once the view has ended, or the handle
    /// is cancelled, the answer is that it was cancelled.
    pub async fn next(&self) -> Result<ListViewValue<R>, LiveQueryError> {
        {
            let mut taken = self.taken();
            taken.count.asks_again();
            taken.taken = taken.returned;
        }
        let mut values = self.values.lock().await;
        tokio::select! {
            biased;
            () = self.stop.cancelled() => {
                discard(&mut values);
                Err(LiveQueryError::Cancelled)
            }
            sent = values.recv() => match sent {
                Some(sent) => {
                    let mut taken = self.taken();
                    let mut value = taken.count.hold(sent)?;
                    value.top_row_moved_by = value.moved - taken.taken;
                    taken.returned = value.moved;
                    Ok(value)
                }
                None => Err(LiveQueryError::Cancelled),
            },
        }
    }

    /// Whether a value waits for [`Self::next`], for a test that runs the
    /// view's task itself.
    #[cfg(any(test, feature = "test-utils"))]
    pub fn value_waits(&self) -> bool {
        !self.values.try_lock().expect("no pull waits for a value").is_empty()
    }

    /// End the view, and settle a waiting `next`.
    pub fn cancel(&self) {
        self.stop.cancel();
        self.taken().count.end();
        // A waiting `next` holds the values, and discards them itself.
        if let Ok(mut values) = self.values.try_lock() {
            discard(&mut values);
        }
    }

    fn taken(&self) -> std::sync::MutexGuard<'_, Taken> {
        self.taken.lock().expect("list view count mutex poisoned")
    }
}

/// Take no more values, and drop the one waiting, which the screen never
/// will.
fn discard<R>(values: &mut mpsc::Receiver<Sent<R>>) {
    values.close();
    while values.try_recv().is_ok() {}
}

impl<R, M> Drop for ListViewHandle<R, M> {
    fn drop(&mut self) {
        self.stop.cancel();
    }
}

#[cfg(test)]
#[path = "view_tests.rs"]
mod tests;
