use std::{cell::RefCell, future::ready};

use bae_gpui_bae_kit::BridgeError;
use bae_gpui_bae_kit_services::{UnpinAnswer, UnpinAsk, UnpinStep};

#[test]
fn setting_off_unpins_at_once() {
    assert_eq!(UnpinAsk::WITHOUT_ASKING, [UnpinStep::Unpin]);
}

#[test]
fn unpin_sends_the_unpin() {
    assert_eq!(
        UnpinAsk::steps(UnpinAnswer::Confirm { dont_show_again: false }),
        [UnpinStep::Unpin]
    );
}

#[test]
fn ticked_box_stops_asking() {
    assert_eq!(
        UnpinAsk::steps(UnpinAnswer::Confirm { dont_show_again: true }),
        [UnpinStep::StopAsking, UnpinStep::Unpin]
    );
}

#[test]
fn cancel_sends_nothing() {
    assert!(UnpinAsk::steps(UnpinAnswer::Cancel).is_empty());
}

#[test]
fn steps_run_in_order() {
    let sent = RefCell::new(Vec::new());
    let send = |call| {
        sent.borrow_mut().push(call);
        ready(Ok(()))
    };
    gpui::block_on(UnpinAsk::run(
        &[UnpinStep::StopAsking, UnpinStep::Unpin],
        || send("stop asking"),
        || send("unpin"),
    ))
    .unwrap();
    assert_eq!(*sent.borrow(), ["stop asking", "unpin"]);
}

#[test]
fn failed_setting_stops_the_unpin() {
    let refused = BridgeError::config("The setting was not saved");
    let mut unpins = 0;
    let result = gpui::block_on(UnpinAsk::run(
        &[UnpinStep::StopAsking, UnpinStep::Unpin],
        || ready(Err(refused.clone())),
        || {
            unpins += 1;
            ready(Ok(()))
        },
    ));
    assert_eq!(result, Err(refused.clone()));
    assert_eq!(unpins, 0);
}
