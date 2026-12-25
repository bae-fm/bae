//! Which document shows when the person opens one while another is read, and a read that ends
//! after its store closed.

use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_services::{app_error_alert::AppErrorAlert, ui_store::UiStore};
use gpui::{AppContext, TestAppContext, WindowId};

use crate::test_strings::english;

#[gpui::test]
fn the_document_opened_last_shows(cx: &mut TestAppContext) {
    let alert = cx.new(AppErrorAlert::new);
    let ui = cx.new(|cx| UiStore::new(alert, cx));
    let strings = cx.update(|cx| english().into_entity(cx));
    let unanswered = UnansweredCount::default();
    let (answer_first, first) = async_channel::bounded::<String>(1);
    ui.update(cx, |ui, cx| {
        let read = async move { Ok(first.recv().await.expect("the test answers")) };
        let (window, strings) = (WindowId::from(1), strings.clone());
        ui.open_document(window, "first.log".into(), read, &unanswered, strings, cx);
    });
    cx.run_until_parked();
    ui.update(cx, |ui, cx| {
        let read = async { Ok("Second log".to_owned()) };
        let window = WindowId::from(1);
        ui.open_document(window, "second.log".into(), read, &unanswered, strings, cx);
    });
    cx.run_until_parked();

    // The second open ended the first read, so its late answer has no reader.
    assert!(answer_first.try_send("First log".into()).is_err());
    cx.run_until_parked();
    assert_eq!(unanswered.value(), 0);
    ui.read_with(cx, |ui, _| {
        assert_eq!(ui.document().map(|document| document.name.as_str()), Some("second.log"));
    });
}

#[gpui::test]
fn a_document_read_ending_after_the_store_closed_shows_nothing(cx: &mut TestAppContext) {
    let alert = cx.new(AppErrorAlert::new);
    let ui = cx.new(|cx| UiStore::new(alert, cx));
    let strings = cx.update(|cx| english().into_entity(cx));
    let unanswered = UnansweredCount::default();
    let (answer, log) = async_channel::bounded::<String>(1);
    ui.update(cx, |ui, cx| {
        let read = async move { Ok(log.recv().await.expect("the test answers")) };
        let window = WindowId::from(1);
        ui.open_document(window, "rip.log".into(), read, &unanswered, strings.clone(), cx);
    });
    cx.run_until_parked();

    // The last handle drops outside an update, so GPUI releases the store and its read at its
    // next flush, and the read can end before that.
    drop(ui);
    answer.try_send("Log".into()).expect("the store still holds the read");
    cx.run_until_parked();
    assert_eq!(unanswered.value(), 0);
}
