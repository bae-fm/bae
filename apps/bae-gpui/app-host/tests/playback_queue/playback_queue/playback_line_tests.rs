use bae_gpui_bae_kit::playback_line::{PlaybackLine, PlaybackSubject, SeekDrop};

const START: i64 = 1_000_000_000;

fn line(position_ms: i64) -> PlaybackLine {
    PlaybackLine {
        subject: PlaybackSubject::Track("track".into()),
        position_ms,
        duration_ms: Some(180_000),
        moving: true,
        at_ms: START,
        seeks: 0,
    }
}

#[test]
fn moves() {
    let mut playing = line(179_000);
    assert_eq!(playing.position_at(START), 179_000);
    assert_eq!(playing.position_at(START - 500), 179_000);
    assert_eq!(playing.position_at(START + 500), 179_500);
    assert_eq!(playing.position_at(START + 5_000), 180_000);
    playing.moving = false;
    assert_eq!(playing.position_at(START + 5_000), 179_000);
}

#[test]
fn fills() {
    let mut playing = line(45_000);
    assert_eq!(playing.fill_at(START + 1_000), 46. / 180.);
    assert_eq!(playing.fill_at(START + 68_000), 113. / 180.);
    assert_eq!(playing.fill_at(START + 135_000), 1.);
    playing.moving = false;
    assert_eq!(playing.fill_at(START + 1_000), 0.25);
    assert_eq!(line(-2_000).fill_at(START), 0.);
    let mut no_length = line(45_000);
    no_length.duration_ms = None;
    assert_eq!(no_length.fill_at(START + 1_000), 0.);
    playing.duration_ms = None;
    assert_eq!(playing.fill_at(START), 0.);
}

#[test]
fn drop() {
    let mut playing = line(45_000);
    playing.seeks = 3;
    let first = SeekDrop::new(0.5, &playing, None).expect("first drop");
    assert_eq!(first.position_ms, 90_000);
    playing.position_ms = 46_000;
    assert!(first.holds_over(&playing));

    let second = SeekDrop::new(0.25, &playing, Some(&first)).expect("second drop");
    playing.position_ms = 90_000;
    playing.seeks = 4;
    assert!(!first.holds_over(&playing));
    assert!(second.holds_over(&playing));
    playing.position_ms = 45_000;
    playing.seeks = 5;
    assert!(!second.holds_over(&playing));
}

#[test]
fn no_drop_without_a_length() {
    let mut playing = line(45_000);
    playing.duration_ms = None;
    assert!(SeekDrop::new(0.5, &playing, None).is_none());
}

mod ticking {
    use std::time::Duration;

    use bae_gpui_bae_kit::line_clock::{BridgeClockFaces, LineTicker};
    use gpui::{AppContext, TestAppContext};

    use super::{line, START};

    #[gpui::test]
    fn clock_wakes_once_at_its_next_second(cx: &mut TestAppContext) {
        let label = cx.new(|_| (LineTicker::default(), 0));
        let playing = line(45_250);
        label.update(cx, |label, cx| {
            label.0.schedule(Some(&playing), BridgeClockFaces::Elapsed, START, cx, |label, _| {
                label.1 += 1;
            });
        });
        cx.run_until_parked();
        cx.executor().advance_clock(Duration::from_millis(749));
        cx.run_until_parked();
        label.read_with(cx, |label, _| assert_eq!(label.1, 0));
        cx.executor().advance_clock(Duration::from_millis(1));
        cx.run_until_parked();
        label.read_with(cx, |label, _| assert_eq!(label.1, 1));
        cx.executor().advance_clock(Duration::from_secs(2));
        cx.run_until_parked();
        label.read_with(cx, |label, _| assert_eq!(label.1, 1));
    }
}
