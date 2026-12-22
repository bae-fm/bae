use bae_gpui_bae_kit::{
    bridge_words::{BridgeText, StorageActionWords, StorageWords},
    strings::{LocalePreferences, MessageBugs, Strings},
    BridgeActivityLine, BridgeCountLabel, BridgeReleaseStorageAction,
};

fn strings(locale: &str) -> Strings {
    let preferences = LocalePreferences { languages: vec![locale.into()], ..Default::default() };
    Strings::new(preferences.resolve(), MessageBugs::new(|detail| panic!("{detail}")))
}

#[test]
fn desktop_move_words() {
    let en = strings("en-US");
    let action = BridgeReleaseStorageAction::MoveToThisDevice;
    assert_eq!(StorageWords::destination(&en), "This computer");
    assert_eq!(action.label(&en), "Move to This computer…");
    assert_eq!(action.transfer_label(&en), "Moving to This computer…");
    assert_eq!(BridgeActivityLine::MovingToThisDevice.text(&en), "Moving to This computer");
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
        StorageWords::count(&queued, &strings("pl")),
        "w kolejce do przeniesienia na ten komputer: 3"
    );
}
