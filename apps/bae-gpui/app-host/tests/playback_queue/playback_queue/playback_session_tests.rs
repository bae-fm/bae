use bae_gpui_bae_kit::strings::DesktopTimeZone;
use bae_gpui_fake_core::FakeBridgeHost;
use gpui::TestAppContext;

use crate::FakeApp;

#[gpui::test]
async fn each_playback_read_opens_once_and_ends_before_library_close(_cx: &mut TestAppContext) {
    // No work budget: the test opens the app and closes it, and makes no input.
    let computer =
        DesktopTimeZone::get("Pacific/Kiritimati").expect("the zone database has the zone");
    let host = FakeBridgeHost::device_with_a_library();
    let app = FakeApp::open_in_zone(host, computer.clone()).await;
    app.settle().unwrap();
    let line = app.host.line.clone();
    let subscriptions = [
        "feed_track_buffered",
        "subscribe_playback_values",
        "subscribe_queue_status",
        "subscribe_up_next",
        "subscribe_preview",
        "subscribe_media_control",
        "subscribe_playback_timeline",
        "subscribe_cast_receivers",
        "subscribe_cast_picker_lists_nothing",
    ];
    let calls = line.calls();
    let zone = calls.iter().position(|call| call.name == "set_local_time_zone").unwrap();
    let told = format!("{:?}", Some(computer));
    assert_eq!(calls[zone].arguments, told, "core gets the computer's zone");
    let reads = line.snapshot().open_reads;
    for name in subscriptions {
        assert_eq!(line.call_count(name), 1, "{name}");
        assert!(calls[zone + 1..].iter().any(|call| call.name == name), "{name}");
        assert!(reads.iter().any(|read| read.subscription.name == name), "{name}");
    }

    app.finish();
    let calls = line.calls();
    let close = calls.iter().position(|call| call.name == "close_library").unwrap();
    for name in subscriptions {
        assert!(calls[..close].iter().any(|call| call.name == format!("{name}.cancel")), "{name}");
    }
}
