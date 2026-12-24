//! One long list as its screen reads it: one live window of the list, which
//! core places and sizes from the rows the screen shows, and the window's
//! position, a live count of the rows before its first row.
//!
//! The screen reports the first and last row it shows, and core keeps the
//! window around them: the rows on screen plus about one screen above and
//! one below. When the rows on screen come near the window's edge, core
//! starts the window again a screen above them, from a row the window holds,
//! whose sort values are the new window's start; a row the window doesn't
//! hold, after a jump, core finds by offset once. A screen may also mark what
//! it looks for among the window's rows ([`ListViewHandle::set_marks`]),
//! which the view asks its window's query for with the window. The view holds
//! the latest answer of the window's live query and of its position's, until
//! each reruns, the rows on screen and the marks last reported, and nothing
//! else.
//!
//! In debug builds, the store counts each value from the run of its query
//! until the screen asks for the value after it (`Counted`), so the view
//! passes each answer's part of the count on with the value it makes. The
//! view reads its window and position as core's own readers, and the values it
//! sends count in the screen's handle's share (spec §11.5). The view's first
//! value counts from [`ListView::open`], and each report of the rows on screen
//! counts until the view has placed its window for them.
//!
//! The view runs as a task of the owner that opens it ([`ListView::open`]), which
//! holds the list's reads. The screen holds a [`ListViewHandle`]: it sends
//! the rows on screen through it and receives the window's rows.

use super::values::{ListPosition, ListWindowValue, LiveListPosition, RowsBefore, ViewedWindow};
use bae_app_base::CancellationToken;
use bae_store::list_windows::OrderKey;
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
}

/// The window's rows as the screen draws them: the first at position
/// `start`, each next one at the position after.
#[derive(Debug, Clone)]
pub struct ListViewValue<R> {
    pub start: u64,
    /// The position the group of the window's key starts at: 0 from the
    /// list's top and in a list with no groups.
    pub group_start: u64,
    pub rows: R,
}

/// A value on its way to the screen.
type Sent<R> = Counted<Result<ListViewValue<R>, LiveQueryError>>;

/// The rows on screen as the handle reports them to the view, with their part
/// of the store's count.
type Reported = (Visible, Undelivered);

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

/// The reads of one list that its view opens: its window, the position of a
/// key, and the key at a position. `M` is what the screen marks among the
/// window's rows, nothing for a list that marks none.
pub struct ListReads<R, M = ()> {
    pub window: OpenWindow<R, M>,
    pub position: Box<dyn Fn(OrderKey) -> LiveListPosition + Send + Sync>,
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

/// Where the window goes for the rows `visible` on screen, given where it
/// stands. The window holds the rows on screen and one screen of rows on
/// each side, and moves once the rows on screen come within half a screen
/// of an edge past which the list goes on.
fn wanted(visible: Visible, placed: Option<Placed<'_>>) -> Move {
    let screen = visible.rows();
    let start = visible.first.saturating_sub(screen);
    let limit = 3 * screen;
    let Some(placed) = placed else {
        return start_at(start, limit, None);
    };
    let held = placed.keys.len() as u64;
    let end = placed.start + held;
    let near = screen.div_ceil(2);
    let short = placed.window.limit < limit;
    let near_top = placed.start > 0 && visible.first < placed.start + near;
    let near_end = held == placed.window.limit && visible.last + near >= end;
    if !(short || near_top || near_end) {
        return Move::Stay;
    }
    start_at(start, limit, Some(&placed))
}

/// The window of `limit` rows from the row at `position`: the list's top, a
/// row `placed` holds, or else a jump.
fn start_at(position: u64, limit: u64, placed: Option<&Placed<'_>>) -> Move {
    if position == 0 {
        return Move::To(ListWindow::top(limit));
    }
    let held = placed.and_then(|placed| {
        let at = usize::try_from(position.checked_sub(placed.start)?).ok()?;
        placed.keys.get(at).cloned()
    });
    match held {
        Some(from) => Move::To(ListWindow { from: Some(from), limit }),
        None => Move::Jump { position, limit },
    }
}

/// What wakes the view: an answer of one of its reads.
enum Answer<R> {
    Window(Result<ListWindowValue<R>, LiveQueryError>),
    Position(Result<ListPosition, LiveQueryError>),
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

/// The view's reads and the latest answer of each, for the window last
/// requested.
struct State<R, M> {
    window: Option<ViewedWindow<R, M>>,
    position: Option<LiveListPosition>,
    /// The window last requested.
    request: Option<ListWindow>,
    /// What the screen last marked, which each window is asked for.
    marks: M,
    /// The window's answer to `request`.
    answer: Option<ListWindowValue<R>>,
    /// The rows before `request`'s first row and before its key's group:
    /// none from the list's top, else the position's answer for its key.
    start: Option<RowsBefore>,
    /// Whether `answer` and `start` changed since the view last sent them.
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
            position: None,
            request: None,
            marks: M::default(),
            answer: None,
            start: None,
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
    /// The window's answer, placed, once both reads answer `request`.
    fn placed(&self) -> Option<Placed<'_>> {
        let answer = self.answer.as_ref()?;
        Some(Placed { window: &answer.window, start: self.start?.row, keys: &answer.keys })
    }

    /// The window's rows with the position of its first row, once both
    /// reads have answered since the view last sent them.
    #[expect(
        clippy::read_kept_state,
        reason = "marks the latest answers of the window's and its position's live queries as sent; a flag over the answers a long list's view holds, not rows"
    )]
    fn take_fresh(&mut self) -> Option<ListViewValue<R>> {
        if !self.fresh {
            return None;
        }
        let (Some(answer), Some(start)) = (&self.answer, self.start) else {
            return None;
        };
        self.fresh = false;
        Some(ListViewValue {
            start: start.row,
            group_start: start.group,
            rows: answer.rows.clone(),
        })
    }

    /// Ask for `window`: the window's read moves to it, and the position's
    /// read to its key. Both reads feed the screen read `screen`. A read answers a request equal to the one before it
    /// no second time, so the view keeps the answer of each read it asks
    /// nothing new of: both for the window it last asked for, and the
    /// position for a window that starts at the same key.
    fn request(
        &mut self,
        reads: &ListReads<R, M>,
        window: ListWindow,
        screen: &ReadDelivery,
    ) -> Result<(), LiveQueryError> {
        if self.request.as_ref() == Some(&window) {
            return Ok(());
        }
        let asked = self.request.as_ref().and_then(|request| request.from.as_ref());
        match &window.from {
            #[expect(
                clippy::read_kept_state,
                reason = "a window from the list's top starts at its first row, with no position to read"
            )]
            None => {
                self.position = None;
                self.start = Some(RowsBefore { row: 0, group: 0 });
            }
            Some(key) if asked == Some(key) => {}
            #[expect(
                clippy::read_kept_state,
                reason = "drops the start of the window asked for before, which the position's live query reads anew for the new key"
            )]
            Some(key) => {
                match &self.position {
                    Some(position) => {
                        position.set(key.clone())?;
                    }
                    None => {
                        let position = (reads.position)(key.clone());
                        position.delivery().feeds(screen, "position");
                        self.position = Some(position);
                    }
                }
                self.start = None;
            }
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

    /// Ask the window for `marks` from now on. The window and its start
    /// stand, and so does its last answer until the query answers for
    /// `marks`.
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
    fn take(&mut self, answer: Answer<R>) -> Result<(), LiveQueryError> {
        #[expect(
            clippy::read_kept_state,
            reason = "keeps the latest answer of the window's live query and of its position's, when each answers the window last requested"
        )]
        match answer {
            Answer::Window(answer) => {
                let answer = answer?;
                if self.request.as_ref() == Some(&answer.window) {
                    self.answer = Some(answer);
                    self.fresh = true;
                }
            }
            Answer::Position(position) => {
                let position = position?;
                let asked = self.request.as_ref().and_then(|request| request.from.as_ref());
                if asked == Some(&position.key) {
                    self.start = Some(position.before);
                    self.fresh = true;
                }
            }
        }
        Ok(())
    }

    /// The next answer of the window's read or the position's.
    async fn answer(&self) -> Counted<Answer<R>> {
        let window = async {
            match &self.window {
                Some(read) => read.next_counted().await,
                None => std::future::pending().await,
            }
        };
        let position = async {
            match &self.position {
                Some(read) => read.next_counted().await,
                None => std::future::pending().await,
            }
        };
        tokio::select! {
            answer = window => answer.map(Answer::Window),
            position = position => position.map(Answer::Position),
        }
    }

    /// End the view's reads.
    async fn cancel(&self) {
        if let Some(read) = &self.window {
            read.cancel().await;
        }
        if let Some(read) = &self.position {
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
        visible: Visible,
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
            handed: std::sync::Mutex::new(Handed::default()),
            screen,
            changes,
            stop,
        };
        (handle, view.run(visible, reports, marks, sent))
    }

    /// Move the window where the rows `visible` on screen want it, once the
    /// window last asked for has answered and been placed, or at once when
    /// there is none yet.
    async fn place(&mut self, visible: Visible) -> Result<(), LiveQueryError> {
        if self.state.request.is_some() && self.state.placed().is_none() {
            return Ok(());
        }
        let window = match wanted(visible, self.state.placed()) {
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
    /// `visible` reports them, and send `values` the window's rows each time
    /// both reads have answered: the first once both answer, then one each
    /// time either answers again. A failed read is sent as its error, and the
    /// view goes on. A value the screen has not taken yet gives way to a later
    /// one, and each value counts in the screen's share in place of the
    /// answers it was made from. The view ends its reads and returns once the
    /// screen's handle is gone, or once its reads are cancelled, as closing
    /// the library cancels them: a cancelled read answers at once every time
    /// it is asked, so it has nothing more to send.
    async fn run(
        mut self,
        mut shown: Visible,
        mut visible: mpsc::UnboundedReceiver<Reported>,
        mut marks: mpsc::UnboundedReceiver<(M, Undelivered)>,
        values: mpsc::Sender<Sent<R>>,
    ) {
        let mut unsent: Option<Sent<R>> = None;
        // The part of the count of the rows or marks last reported, until the
        // view has asked its window for them.
        let mut reported: Option<Undelivered> = None;
        loop {
            match self.place(shown).await {
                Ok(()) => {}
                Err(LiveQueryError::Cancelled) => break,
                Err(error) => {
                    give_way(&mut unsent, Err(error), self.state.count.take(), &self.screen);
                }
            }
            if let Some(value) = self.state.take_fresh() {
                give_way(&mut unsent, Ok(value), self.state.count.take(), &self.screen);
            }
            // The view has acted on the rows: a window they ask for counts from
            // its request, and one still to answer counts with its read.
            drop(reported.take());
            tokio::select! {
                biased;
                report = visible.recv() => {
                    let Some(mut latest) = report else { break };
                    while let Ok(later) = visible.try_recv() {
                        latest = later;
                    }
                    let (rows, part) = latest;
                    shown = rows;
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
    /// The part of the store's count of the value [`Self::next`] last
    /// returned, until the screen asks again or cancels.
    handed: std::sync::Mutex<Handed>,
    /// The screen's share of the store's count, which its pulls pull.
    screen: ReadDelivery,
    /// The store's count, which each report of the rows on screen or of the
    /// marks counts in.
    changes: UndeliveredChanges,
    stop: CancellationToken,
}

impl<R, M> ListViewHandle<R, M> {
    /// The screen shows the rows `visible` now.
    pub fn set_visible(&self, visible: Visible) {
        let report = (visible, self.changes.start());
        // A send fails only once the view has ended, which reads no more rows;
        // the part drops with the refused report.
        if let Err(mpsc::error::SendError((refused, _part))) = self.visible.send(report) {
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

    /// The window's rows with the position of its first row: the first once
    /// both reads answer, then one each time either answers again. A failed
    /// read is answered as its error. Once the view has ended, or the handle
    /// is cancelled, the answer is that it was cancelled.
    pub async fn next(&self) -> Result<ListViewValue<R>, LiveQueryError> {
        self.handed().asks_again();
        let mut values = self.values.lock().await;
        tokio::select! {
            biased;
            () = self.stop.cancelled() => {
                discard(&mut values);
                Err(LiveQueryError::Cancelled)
            }
            sent = values.recv() => match sent {
                Some(sent) => self.handed().hold(sent),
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
        self.handed().end();
        // A waiting `next` holds the values, and discards them itself.
        if let Ok(mut values) = self.values.try_lock() {
            discard(&mut values);
        }
    }

    fn handed(&self) -> std::sync::MutexGuard<'_, Handed> {
        self.handed.lock().expect("list view count mutex poisoned")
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
