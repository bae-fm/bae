//! What the system's media controls show of the values that core sends the open library.

use std::{cell::RefCell, rc::Rc};

use gpui::TestAppContext;

use super::media_control_service_tests::{line, track, LiveCase};

#[gpui::test]
fn position_before_its_track_shows_with_the_track(cx: &mut TestAppContext) {
    let fixture = LiveCase::new(cx);
    let published = Rc::new(RefCell::new(Vec::new()));
    let (_events, receive) = async_channel::unbounded();
    let _session = fixture.connect(cx, published.clone(), receive);
    fixture.read.owe(Ok(track("track-1", false)));
    fixture.settle(cx);

    fixture.timeline.owe(Ok(line("track-2", 30_000, 0, true)));
    fixture.settle(cx);
    fixture.read.owe(Ok(track("track-2", false)));
    fixture.settle(cx);

    let published = published.borrow();
    let shown = published.last().unwrap().playback.as_ref().unwrap();
    assert_eq!(shown.metadata.title.as_deref(), Some("Title track-2"));
    assert_eq!(shown.position.unwrap().position_ms, 30_000);
}
