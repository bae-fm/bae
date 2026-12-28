use bae_gpui_bae_kit::{bridge_words::StorageWords, BridgeCountLabel};
use bae_gpui_test_support::test_strings::strings_in;

#[test]
fn desktop_move_words() {
    let en = strings_in("en-US");
    assert_eq!(StorageWords::destination(&en), "This computer");
    assert_eq!(StorageWords::queued(&en), "Queued to move to This computer");
    assert_eq!(StorageWords::failed(&en), "Could not move to This computer");
    let count = |key: &str, count| BridgeCountLabel { key: key.into(), count };
    let moving = count("core.queue.moving_to_this_device", 1);
    let queued = count("core.queue.queued_to_move_to_this_device", 3);
    let behind_move = count("core.queue.queued_behind_move", 3);
    let pinning = count("core.queue.pinning", 3);
    assert_eq!(StorageWords::count(&moving, &en), "1 moving to This computer");
    assert_eq!(StorageWords::count(&queued, &en), "3 queued to move to This computer");
    assert_eq!(StorageWords::count(&behind_move, &en), "3 queued");
    assert_eq!(StorageWords::count(&pinning, &en), en.count_label(&pinning));
    assert_eq!(
        StorageWords::count(&queued, &strings_in("pl")),
        "w kolejce do przeniesienia na ten komputer: 3"
    );
}
