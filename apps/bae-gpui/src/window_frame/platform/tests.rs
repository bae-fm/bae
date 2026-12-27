use std::{
    fmt::Write,
    sync::{Arc, Mutex},
};

use gpui::DisplayId;
use tracing::{
    field::{Field, Visit},
    span, Event, Metadata, Subscriber,
};

use super::*;

/// Keeps each event's fields, written one after another.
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
        let mut line = Line(String::new());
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

/// What `run` returns, and what it logs.
fn logged<T>(run: impl FnOnce() -> T) -> (T, Vec<String>) {
    let events = Arc::new(Mutex::new(Vec::new()));
    let returned = tracing::subscriber::with_default(Events(events.clone()), run);
    let events = events.lock().unwrap().clone();
    (returned, events)
}

#[test]
fn a_display_with_no_uuid_logs_why() {
    let uuid: Result<String, &str> = Err("the display has no name");
    let (key, events) = logged(|| display_key(DisplayId::new(3), uuid));
    assert_eq!(key, None);
    assert!(
        matches!(&events[..], [event] if event.contains("the display has no name")),
        "{events:?}"
    );
}

#[cfg(target_os = "linux")]
#[test]
fn an_output_name_that_is_not_utf_8_logs_why() {
    let (key, events) = logged(|| x11::output_key(0, b"HDMI-\xff".to_vec()));
    assert_eq!(key, None);
    assert!(matches!(&events[..], [event] if event.contains("UTF-8")), "{events:?}");
}
