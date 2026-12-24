//! Pending app work that a debug interaction test waits for.

use std::{
    cell::RefCell,
    collections::BTreeMap,
    rc::Rc,
    time::{Duration, Instant},
};

use gpui::{App, Global, Window, WindowId};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Work {
    Command,
    Picture,
    Frame(WindowId),
    Timer(Instant),
    /// The next second of a countdown on screen, which a test waits for and a shot does not: a
    /// shot pictures the countdown as it reads when the screen has its values.
    Countdown(Instant),
}

#[derive(Clone, Default)]
pub struct TestWork(Rc<RefCell<BTreeMap<usize, (String, Work)>>>);

impl Global for TestWork {}

impl TestWork {
    pub fn install(cx: &mut App) -> Self {
        let work = Self::default();
        cx.set_global(work.clone());
        work
    }

    pub fn begin(cx: &App, key: impl Into<String>, work: Work) -> Option<PendingWork> {
        let pending = cx.try_global::<Self>()?.clone();
        let key = key.into();
        let mut entries = pending.0.borrow_mut();
        let id = entries.last_key_value().map_or(0, |(id, _)| id + 1);
        entries.insert(id, (key, work));
        drop(entries);
        Some(PendingWork { pending, id })
    }

    pub fn pending(&self) -> Vec<(String, Work)> {
        self.0.borrow().values().cloned().collect()
    }

    pub fn timer(
        cx: &App,
        key: &'static str,
        duration: Duration,
    ) -> (gpui::Task<()>, Option<PendingWork>) {
        let executor = cx.background_executor();
        let pending = Self::begin(cx, key, Work::Timer(executor.now() + duration));
        (executor.timer(duration), pending)
    }

    /// [`Self::timer`] for the next second of a countdown.
    pub fn countdown(
        cx: &App,
        key: &'static str,
        duration: Duration,
    ) -> (gpui::Task<()>, Option<PendingWork>) {
        let executor = cx.background_executor();
        let pending = Self::begin(cx, key, Work::Countdown(executor.now() + duration));
        (executor.timer(duration), pending)
    }

    pub fn next_frame(
        window: &Window,
        cx: &App,
        key: &'static str,
        callback: impl FnOnce(&mut Window, &mut App) + 'static,
    ) {
        let pending = Self::begin(cx, key, Work::Frame(window.window_handle().window_id()));
        window.on_next_frame(move |window, cx| {
            callback(window, cx);
            drop(pending);
        });
    }
}

pub struct PendingWork {
    pending: TestWork,
    id: usize,
}

impl Drop for PendingWork {
    fn drop(&mut self) {
        self.pending.0.borrow_mut().remove(&self.id);
    }
}
