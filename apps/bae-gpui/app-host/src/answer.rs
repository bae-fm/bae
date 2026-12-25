//! The answer of a call, which a test reads while the call goes on.

use std::{cell::Cell, future::Future, rc::Rc};

use gpui::TestAppContext;

/// What `call` answers, once it has ended and the app has run.
pub fn answer_of<T: 'static>(
    call: impl Future<Output = T> + 'static,
    cx: &TestAppContext,
) -> Rc<Cell<Option<T>>> {
    let answer = Rc::new(Cell::new(None));
    let answered = answer.clone();
    cx.foreground_executor().spawn(async move { answered.set(Some(call.await)) }).detach();
    answer
}
