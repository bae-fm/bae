use std::{ops::Range, rc::Rc, time::Duration};

use bae_bridge_people::BridgeArtistSearchResult;
use bae_gpui_bae_kit::unless_released::UpdateUnlessReleased;
use bae_gpui_bae_kit::BridgeError;
use bae_gpui_bae_kit_store::{SubscriptionEnd, UnansweredCount};
use gpui::{App, AppContext, Context, Entity, Pixels, Task};

use crate::{BridgeListQueries, ListAnchor, PaginatedList};

pub type ArtistSearchResults = LiveSearchResults<BridgeArtistSearchResult>;

/// The picker keeps the previous window until the replacement rows and count answer.
pub struct LiveSearchResults<Row: 'static> {
    open: Box<dyn Fn(String) -> BridgeListQueries<Row>>,
    identify: Rc<dyn Fn(&Row) -> String>,
    count: UnansweredCount,
    on_cancel_error: Rc<dyn Fn(BridgeError)>,
    list: Option<Entity<PaginatedList<Row, String>>>,
    /// The positions the list reads each text around before its view reports the rows of that
    /// text it has on screen.
    opening: Option<Range<usize>>,
    debounce: Option<Task<()>>,
}

impl<Row: 'static> LiveSearchResults<Row> {
    pub fn new(
        open: impl Fn(String) -> BridgeListQueries<Row> + 'static,
        identify: impl Fn(&Row) -> String + 'static,
        count: UnansweredCount,
        on_cancel_error: impl Fn(BridgeError) + 'static,
    ) -> Self {
        Self {
            open: Box::new(open),
            identify: Rc::new(identify),
            count,
            on_cancel_error: Rc::new(on_cancel_error),
            list: None,
            opening: None,
            debounce: None,
        }
    }

    /// Read each text around `positions` first: the rows a view of the list's size covers.
    pub fn opening_at(mut self, positions: Range<usize>) -> Self {
        self.opening = Some(positions);
        self
    }

    pub fn show(&mut self, text: String, cx: &mut Context<Self>) {
        self.debounce.take();
        let queries = (self.open)(text);
        if let Some(list) = &self.list {
            let opening = self.opening.clone();
            list.update(cx, |list, cx| match opening {
                Some(positions) => list.replace_around(queries, positions, cx),
                None => list.replace(queries, cx),
            });
        } else {
            let identify = self.identify.clone();
            let on_cancel_error = self.on_cancel_error.clone();
            let opening = self.opening.clone();
            let list = cx.new(|cx| {
                let mut list = PaginatedList::new(
                    queries,
                    self.count.clone(),
                    move |row| identify(row),
                    move |error| on_cancel_error(error),
                );
                if let Some(positions) = opening {
                    list.set_visible(positions, None);
                }
                list.open(cx);
                list
            });
            cx.observe(&list, |_, _, cx| cx.notify()).detach();
            self.list = Some(list);
            cx.notify();
        }
    }

    pub fn search(&mut self, text: String, cx: &mut Context<Self>) {
        let pause = cx.background_executor().timer(Duration::from_millis(200));
        self.debounce = Some(cx.spawn(async move |owner, cx| {
            pause.await;
            owner.update_unless_released(cx, |search, cx| search.show(text, cx));
        }));
    }

    pub fn row<'a>(&self, position: usize, cx: &'a App) -> Option<&'a Row> {
        let list = self.list.as_ref()?.read(cx);
        visible(list).then(|| list.row(position)).flatten()
    }

    pub fn position_count(&self, cx: &App) -> Option<usize> {
        let list = self.list.as_ref()?.read(cx);
        visible(list).then(|| list.position_count())
    }

    /// How many of the people found a view lays out, `None` while it shows none of them; see
    /// [`PaginatedList::stack_position_count`].
    pub fn stack_position_count(&self, cx: &App) -> Option<usize> {
        let list = self.list.as_ref()?.read(cx);
        visible(list).then(|| list.stack_position_count())
    }

    pub fn error<'a>(&self, cx: &'a App) -> Option<&'a BridgeError> {
        let list = self.list.as_ref()?.read(cx);
        list.replacement_error().or_else(|| list.read_error())
    }

    /// Where the row last reported at the top stands now, and its offset from the top of the
    /// view, when rows that came or went above it moved it.
    pub fn anchor_position(&self, cx: &App) -> Option<(usize, Pixels)> {
        let list = self.list.as_ref()?.read(cx);
        visible(list).then(|| list.anchor_position()).flatten()
    }

    pub fn set_visible(
        &self,
        positions: Range<usize>,
        anchor: Option<ListAnchor<String>>,
        cx: &mut Context<Self>,
    ) {
        if let Some(list) = &self.list {
            // Until a new text's rows arrive, the view draws and reports the last text's.
            let of_the_last_text = self.opening.is_some() && !list.read(cx).has_requested_window();
            if !of_the_last_text {
                list.update(cx, |list, _| list.set_visible(positions, anchor));
            }
        }
    }

    pub fn close(&mut self, cx: &mut Context<Self>) -> Option<[SubscriptionEnd; 3]> {
        self.debounce.take();
        let list = self.list.take()?;
        cx.notify();
        Some(list.update(cx, |list, _| list.suspend()))
    }
}

fn visible<Row: 'static>(list: &PaginatedList<Row, String>) -> bool {
    list.has_window() && list.replacement_error().is_none()
}
