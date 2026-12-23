use bae_gpui_bae_kit::{
    bridge_words::{BridgeText, UploadQueueWaitText},
    strings::{shipped_locales, DesktopTimeZone},
    BridgeCountLabel, BridgePausedBy, BridgeQueueWait, BridgeUploadQueueWait,
};

use crate::test_strings::{english, strings_in};

#[test]
fn queue_messages_resolve_from_bae_kit_catalog() {
    let uploading = BridgeCountLabel { key: "core.queue.uploading".into(), count: 3 };
    assert_eq!(english().count_label(&uploading), "3 uploading");
    // A message that a language lacks fails these strings as a bug.
    for language in shipped_locales() {
        let strings = strings_in(language);
        let waits = [
            BridgeUploadQueueWait::Paused { by: BridgePausedBy::Person },
            BridgeUploadQueueWait::Offline,
            BridgeUploadQueueWait::Metered,
            BridgeUploadQueueWait::Retrying { at_ms: 0 },
        ];
        let words = waits
            .iter()
            .map(|wait| wait.text(&strings, &DesktopTimeZone::UTC))
            .chain([
                BridgeQueueWait::Paused.text(&strings),
                BridgeQueueWait::Offline.text(&strings),
            ])
            .chain([strings.count_label(&uploading).into_owned()]);
        for word in words {
            assert!(!word.is_empty(), "{language}");
        }
    }
}
