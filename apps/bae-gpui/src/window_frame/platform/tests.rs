use bae_gpui_test_support::logged;
use gpui::DisplayId;

use super::*;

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
