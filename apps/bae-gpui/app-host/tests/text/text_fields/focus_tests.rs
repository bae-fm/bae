//! What a field sends and shows as it takes and loses the focus, and after Return.

use super::*;

/// A field that shows `value`, whose writes each wait for one answer from the sender.
async fn open_held(value: &str) -> (Fixture, async_channel::Sender<Stored>) {
    let (answer, held) = async_channel::bounded(1);
    let fixture =
        Fixture::open_saving(value.into(), None, AccentChoice::Mint, InputKind::Text, Some(held))
            .await;
    (fixture, answer)
}

/// Types `text` over the whole of the focused name field's text.
fn type_over(fixture: &mut Fixture, text: &str) {
    fixture.input("Select the name", |window| window.shortcut("ctrl-a"));
    fixture.type_keys("Type a name", text);
}

/// Has the read deliver `text`, and then core answer that it stored it.
fn store(fixture: &mut Fixture, answer: &async_channel::Sender<Stored>, text: &str) {
    fixture.update_stored(text);
    answer.try_send(Ok(())).unwrap();
    fixture.app.settle().unwrap();
}

#[gpui::test]
async fn an_unfocused_field_shows_each_new_value(_cx: &mut TestAppContext) {
    let mut fixture = Fixture::open("first".into(), None, AccentChoice::Mint).await;
    fixture.update_stored("second");
    assert_eq!(fixture.text(), "second");
    fixture.update_stored("third");
    assert_eq!(fixture.text(), "third");
    fixture.finish();
}

#[gpui::test]
async fn later_values_show_after_the_read_of_typed_text(_cx: &mut TestAppContext) {
    let (mut fixture, answer) = open_held("old").await;
    fixture.input("Focus the name field", |window| window.click("name"));
    type_over(&mut fixture, "typed");
    fixture.input("Press Return", |window| window.shortcut("enter"));
    store(&mut fixture, &answer, "typed");
    fixture.blur();
    assert_eq!(fixture.text(), "typed");
    fixture.update_stored("old");
    assert_eq!(fixture.text(), "old");
    fixture.update_stored("later");
    assert_eq!(fixture.text(), "later");
    assert_eq!(&*fixture.commits.borrow(), &["typed"]);
    fixture.finish();
}

#[gpui::test]
async fn the_old_value_typed_after_a_stored_text_is_sent(_cx: &mut TestAppContext) {
    let (mut fixture, answer) = open_held("old").await;
    fixture.input("Focus the name field", |window| window.click("name"));
    type_over(&mut fixture, "typed");
    fixture.input("Press Return", |window| window.shortcut("enter"));
    store(&mut fixture, &answer, "typed");
    fixture.blur();
    assert_eq!(fixture.text(), "typed");

    fixture.input("Focus the name field again", |window| window.click("name"));
    type_over(&mut fixture, "old");
    fixture.blur();
    assert_eq!(&*fixture.commits.borrow(), &["typed", "old"]);
    store(&mut fixture, &answer, "old");
    assert_eq!(fixture.text(), "old");
    fixture.finish();
}

/// Types over a sent text, and has core answer its write as the field is left. The read of the
/// sent text arrives during the next edit if `read_came_first`, and with the answer otherwise.
async fn assert_text_typed_over_a_sent_one_is_sent(read_came_first: bool) {
    let (mut fixture, answer) = open_held("old").await;
    fixture.input("Focus the name field", |window| window.click("name"));
    type_over(&mut fixture, "typed");
    fixture.input("Press Return", |window| window.shortcut("enter"));
    type_over(&mut fixture, "typed again");
    if read_came_first {
        fixture.update_stored("typed");
    }

    let answered = answer.clone();
    fixture.update("Leave the name field as core answers", move |view, window, cx| {
        view.root.focus(window, cx);
        if !read_came_first {
            view.field.update(cx, |field, cx| field.update_stored("typed".into(), window, cx));
        }
        answered.try_send(Ok(())).unwrap();
    });
    assert_eq!(&*fixture.commits.borrow(), &["typed", "typed again"]);
    assert_eq!(fixture.text(), "typed again");
    store(&mut fixture, &answer, "typed again");
    assert_eq!(fixture.text(), "typed again");
    fixture.finish();
}

#[gpui::test]
async fn text_typed_over_a_sent_one_is_sent_when_the_answer_comes_as_the_field_is_left(
    _cx: &mut TestAppContext,
) {
    assert_text_typed_over_a_sent_one_is_sent(false).await;
}

#[gpui::test]
async fn text_typed_over_a_sent_one_is_sent_when_its_read_came_before_the_answer(
    _cx: &mut TestAppContext,
) {
    assert_text_typed_over_a_sent_one_is_sent(true).await;
}

/// Two values arrive while core has not answered, one without the focus and one with it.
#[gpui::test]
async fn the_newest_value_shows_when_the_answer_comes_after_the_field_is_left(
    _cx: &mut TestAppContext,
) {
    let (mut fixture, answer) = open_held("old").await;
    fixture.input("Focus the name field", |window| window.click("name"));
    type_over(&mut fixture, "typed");
    fixture.input("Press Return", |window| window.shortcut("enter"));
    fixture.blur();

    fixture.update_stored("first");
    fixture.input("Focus the name field again", |window| window.click("name"));
    fixture.update_stored("second");
    fixture.blur();

    answer.try_send(Ok(())).unwrap();
    fixture.app.settle().unwrap();
    assert_eq!(fixture.text(), "second");
    assert_eq!(&*fixture.commits.borrow(), &["typed"]);
    fixture.finish();
}

/// Core refuses the text that Return sends before the pause would end.
#[gpui::test]
async fn the_pause_sends_nothing_after_return(_cx: &mut TestAppContext) {
    let (mut fixture, answer) = open_held("").await;
    fixture.input("Focus the name field", |window| window.click("name"));
    fixture.type_keys("Type a name", "typed");
    fixture.input("Press Return", |window| window.shortcut("enter"));
    answer.try_send(Err(FieldNotStored)).unwrap();
    fixture.app.settle().unwrap();
    fixture.advance(400);
    assert_eq!(&*fixture.commits.borrow(), &["typed"]);
    fixture.finish();
}
