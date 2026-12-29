use std::{
    fmt::Write,
    sync::{Arc, LazyLock, Mutex},
};

use tracing::{
    field::{Field, Visit},
    span,
    subscriber::NoSubscriber,
    Dispatch, Event, Metadata, Subscriber,
};

/// Keeps each event's level, then its fields, written one after another.
struct Events(Arc<Mutex<Vec<String>>>);

impl Subscriber for Events {
    fn enabled(&self, _: &Metadata<'_>) -> bool {
        true
    }

    fn new_span(&self, _: &span::Attributes<'_>) -> span::Id {
        span::Id::from_u64(1)
    }

    fn record(&self, _: &span::Id, _: &span::Record<'_>) {}

    fn record_follows_from(&self, _: &span::Id, _: &span::Id) {}

    fn event(&self, event: &Event<'_>) {
        let mut line = Line(format!("{} ", event.metadata().level()));
        event.record(&mut line);
        self.0.lock().unwrap().push(line.0);
    }

    fn enter(&self, _: &span::Id) {}

    fn exit(&self, _: &span::Id) {}
}

struct Line(String);

impl Visit for Line {
    fn record_debug(&mut self, field: &Field, value: &dyn std::fmt::Debug) {
        write!(self.0, "{}={value:?};", field.name()).unwrap();
    }
}

/// Stays registered with tracing for as long as the process runs, so that `logged`'s own
/// subscriber is never the one registered alone. While one is alone, the first thread to reach a
/// line of code asks its own subscriber whether that line logs, tracing keeps the answer for the
/// whole process, and a thread with no subscriber answers never. With more, tracing asks each
/// registered one. This one is no thread's subscriber, so it gets no events.
///
/// A thread that is reaching a line's code for the first time while the first `logged` registers
/// its subscribers can still leave that line at never: tracing has no way to wait for that thread.
static SECOND_SUBSCRIBER: LazyLock<Dispatch> =
    LazyLock::new(|| Dispatch::new(NoSubscriber::default()));

/// What `run` returns, and what this thread logs while it runs, each line as
/// `LEVEL field=value;`.
pub fn logged<T>(run: impl FnOnce() -> T) -> (T, Vec<String>) {
    LazyLock::force(&SECOND_SUBSCRIBER);
    let events = Arc::new(Mutex::new(Vec::new()));
    let returned = tracing::subscriber::with_default(Events(events.clone()), run);
    let events = events.lock().unwrap().clone();
    (returned, events)
}

#[cfg(test)]
mod tests {
    use super::logged;

    #[test]
    fn keeps_a_line_whose_code_a_thread_with_no_subscriber_reached_first() {
        let log = |by: &str| tracing::info!("logged by {by}");

        let ((), events) = logged(|| {
            std::thread::scope(|threads| {
                threads.spawn(|| log("a thread with no subscriber"));
            });
            log("the test's thread");
        });

        assert_eq!(events, ["INFO message=logged by the test's thread;"]);
    }
}
