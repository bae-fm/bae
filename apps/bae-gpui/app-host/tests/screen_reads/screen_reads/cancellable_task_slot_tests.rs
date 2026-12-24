use bae_gpui_bae_kit::{BridgeError, CancellableTaskSlot};
use bae_gpui_bae_kit_services::{answer_command, CommandAnswer};
use bae_gpui_bae_kit_store::UnansweredCount;
use gpui::{AppContext, Entity, TestAppContext};

#[derive(Default)]
struct State {
    slot: CancellableTaskSlot,
    result: Option<Result<i32, BridgeError>>,
}

fn replace(
    cx: &mut TestAppContext,
    state: &Entity<State>,
    count: &UnansweredCount,
) -> async_channel::Sender<Result<i32, BridgeError>> {
    let (send, receive) = async_channel::bounded(1);
    state.update(cx, |state, cx| {
        state.slot.replace(|| {
            answer_command(
                count,
                async move { receive.recv().await.unwrap() },
                cx,
                |state, answer, _| {
                    state.result = Some(match answer {
                        CommandAnswer::Returned(value) => Ok(value),
                        CommandAnswer::Failed(error) => Err(error),
                    });
                },
            )
        });
    });
    send
}

#[gpui::test]
fn replace_supersedes_in_flight(cx: &mut TestAppContext) {
    let state = cx.new(|_| State::default());
    let count = UnansweredCount::default();
    let stale = replace(cx, &state, &count);
    cx.run_until_parked();
    let current = replace(cx, &state, &count);
    cx.run_until_parked();
    assert!(stale.is_closed());
    current.try_send(Ok(2)).unwrap();
    cx.run_until_parked();
    state.read_with(cx, |state, _| assert_eq!(state.result, Some(Ok(2))));
    assert_eq!(count.value(), 0);
}

#[gpui::test]
fn envelope_delivers_value(cx: &mut TestAppContext) {
    let state = cx.new(|_| State::default());
    let count = UnansweredCount::default();
    let complete = replace(cx, &state, &count);
    assert_eq!(count.value(), 1);
    complete.try_send(Ok(42)).unwrap();
    cx.run_until_parked();
    state.read_with(cx, |state, _| assert_eq!(state.result, Some(Ok(42))));
    assert_eq!(count.value(), 0);
}

#[gpui::test]
fn envelope_routes_error(cx: &mut TestAppContext) {
    let state = cx.new(|_| State::default());
    let count = UnansweredCount::default();
    let complete = replace(cx, &state, &count);
    let error = BridgeError::config("The fixture command failed");
    complete.try_send(Err(error.clone())).unwrap();
    cx.run_until_parked();
    state.read_with(cx, |state, _| assert_eq!(state.result, Some(Err(error))));
    assert_eq!(count.value(), 0);
}

#[gpui::test]
fn cancel_swallows_callbacks(cx: &mut TestAppContext) {
    let state = cx.new(|_| State::default());
    let count = UnansweredCount::default();
    let complete = replace(cx, &state, &count);
    cx.run_until_parked();
    state.update(cx, |state, _| state.slot.cancel());
    cx.run_until_parked();
    assert!(complete.is_closed());
    state.read_with(cx, |state, _| assert!(state.result.is_none()));
    assert_eq!(count.value(), 0);
}

#[gpui::test]
fn cancel_with_nothing_in_flight(cx: &mut TestAppContext) {
    let state = cx.new(|_| State::default());
    let count = UnansweredCount::default();
    state.update(cx, |state, _| state.slot.cancel());
    let complete = replace(cx, &state, &count);
    complete.try_send(Ok(7)).unwrap();
    cx.run_until_parked();
    state.read_with(cx, |state, _| assert_eq!(state.result, Some(Ok(7))));
}
