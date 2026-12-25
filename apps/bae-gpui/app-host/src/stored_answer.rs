//! The answer of a wait for stored writes, which a test reads while the wait goes on.

use std::{cell::Cell, rc::Rc};

use bae_gpui_services::commit_fields::Stored;
use gpui::{Task, TestAppContext};

/// What `wait` answers, once it has ended and the app has run.
pub fn answer_of(wait: Task<Stored>, cx: &TestAppContext) -> Rc<Cell<Option<Stored>>> {
    let answer = Rc::new(Cell::new(None));
    let answered = answer.clone();
    cx.foreground_executor().spawn(async move { answered.set(Some(wait.await)) }).detach();
    answer
}
