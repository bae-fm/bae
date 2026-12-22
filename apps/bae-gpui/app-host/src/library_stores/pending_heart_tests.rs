use std::{cell::RefCell, rc::Rc};

use bae_gpui_bae_kit::{BridgeError, BridgeRatingTarget};
use bae_gpui_bae_kit_services::PendingHeart;
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_fake_core::{FakeAlbumCommands, OwedAnswers};
use bae_gpui_test_support::Settling;
use gpui::{AppContext, TestAppContext};

#[gpui::test]
fn a_target_keeps_one_pending_heart_until_the_write_returns(cx: &mut TestAppContext) {
    let line = OwedAnswers::default();
    let failure = BridgeError::internal("The heart write failed");
    let writes = FakeAlbumCommands {
        line: line.clone(),
        write: Err(failure.clone()),
        name: Err(BridgeError::internal("The test did not request a filename")),
    };
    let settling = cx.update(|cx| Settling::install(cx, line.clone()));
    let count = UnansweredCount::default();
    let reported = Rc::new(RefCell::new(Vec::new()));
    let pending = cx.new(|_| PendingHeart::default());
    let target = BridgeRatingTarget::Album { id: "album-1".into() };
    pending.update(cx, |pending, cx| {
        let reported = reported.clone();
        pending.choose(
            target.clone(),
            true,
            &writes,
            &count,
            move |error, _| reported.borrow_mut().push(error),
            cx,
        );
        pending.choose(
            target.clone(),
            false,
            &writes,
            &count,
            |_, _| panic!("A second write started before the first returned"),
            cx,
        );
        assert_eq!(pending.choice(&target), Some(true));
        assert_eq!(count.value(), 1);
    });
    settling.wait(cx, |_| 0).unwrap();
    pending.read_with(cx, |pending, _| assert_eq!(pending.choice(&target), None));
    assert_eq!(*reported.borrow(), [failure]);
    assert_eq!(line.calls().iter().filter(|call| call.name == "set_hearted").count(), 1);
    assert_eq!(count.value(), 0);
}
