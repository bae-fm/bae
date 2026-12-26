use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

use bae_gpui_bae_kit::{BridgeError, BridgeErrorCategory};
use bae_gpui_bae_kit_services::ImportAnswer;
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_import_confirmation::{CoverPickerState, CoverSaved};
use gpui::{App, AppContext, TestAppContext};

fn answer(result: Result<(), BridgeError>) -> impl FnOnce(&mut App) -> ImportAnswer<()> {
    move |_| Box::pin(async move { result })
}

#[gpui::test]
fn failed_save(cx: &mut TestAppContext) {
    let count = UnansweredCount::default();
    let strings = cx.update(|cx| crate::test_strings::english().into_entity(cx));
    let state = cx.new(|_| CoverPickerState::new(count.clone(), strings));
    let dismissed = Rc::new(Cell::new(false));
    let _subscription = cx.update(|cx| {
        let dismissed = dismissed.clone();
        cx.subscribe(&state, move |_, _: &CoverSaved, _| dismissed.set(true))
    });
    let save = |cx: &mut TestAppContext, result| {
        state.update(cx, |state, cx| {
            state.save(answer(result), |_, _| panic!("The picker is open"), cx)
        });
        cx.run_until_parked();
    };

    save(cx, Err(BridgeError::diagnostic(BridgeErrorCategory::Network, "offline")));

    state.read_with(cx, |state, _| {
        assert!(!state.is_saving());
        assert!(state.error().is_some());
    });
    assert!(!dismissed.get());

    save(cx, Ok(()));

    state.read_with(cx, |state, _| {
        assert!(!state.is_saving());
        assert!(state.error().is_none());
    });
    assert!(dismissed.get());
}

#[gpui::test]
fn a_failure_after_the_picker_closed_reaches_the_app(cx: &mut TestAppContext) {
    let strings = cx.update(|cx| crate::test_strings::english().into_entity(cx));
    let state = cx.new(|_| CoverPickerState::new(UnansweredCount::default(), strings));
    let (answer, answered) = async_channel::bounded(1);
    let failure = Rc::new(RefCell::new(None));
    let shown = failure.clone();
    state.update(cx, |state, cx| {
        state.save(
            move |_| Box::pin(async move { answered.recv().await.expect("the test answers") }),
            move |error, _| *shown.borrow_mut() = Some(error.line),
            cx,
        )
    });
    drop(state);
    cx.run_until_parked();

    let offline = BridgeError::diagnostic(BridgeErrorCategory::Network, "offline");
    answer.try_send(Err(offline)).expect("the save runs on");
    cx.run_until_parked();

    let line = failure.borrow().clone().expect("the app hears of the failure");
    assert!(line.starts_with("Could not change the cover: "), "{line}");
}
