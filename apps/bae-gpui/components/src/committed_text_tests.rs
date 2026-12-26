//! What a committed field's text does with each order of its events.

use bae_gpui_services::commit_fields::FieldNotStored;

use super::{CommittedText, TextWrite};

/// The text of a field that shows `value`.
fn text_over(value: &str) -> CommittedText {
    let mut text = CommittedText::default();
    text.take(value.to_owned());
    text
}

/// Types a text that a write sends as it is.
fn type_as_is(text: &mut CommittedText, typed: &str) {
    text.r#type(typed.to_owned(), typed.to_owned());
}

/// What a write sends, if an event made one.
fn sent(write: Option<TextWrite>) -> Option<String> {
    write.map(|write| write.text)
}

#[test]
fn each_value_shows_with_no_edit_open() {
    let mut text = text_over("old");
    assert_eq!(text.shown(), "old");
    text.take("new".to_owned());
    assert_eq!(text.shown(), "new");
    text.take("old".to_owned());
    assert_eq!(text.shown(), "old");
}

#[test]
fn a_value_that_arrives_during_an_edit_shows_once_it_is_left() {
    let mut text = text_over("old");
    text.edit();
    text.take("new".to_owned());
    assert_eq!(text.shown(), "old");
    assert_eq!(sent(text.leave()), None);
    assert_eq!(text.shown(), "new");
}

/// Another write set the value back before the read of the typed text, so no new value reaches
/// the field.
#[test]
fn a_stored_text_set_back_before_its_read_shows_the_stored_value() {
    let mut text = text_over("old");
    type_as_is(&mut text, "typed");
    let write = text.leave().expect("the typed text is sent");
    text.answered(write.id, Ok(()));
    assert_eq!(text.shown(), "old");
}

/// The read of the typed text arrives before core's answer.
#[test]
fn the_earlier_text_is_sent_after_a_stored_one() {
    let mut text = text_over("old");
    type_as_is(&mut text, "typed");
    let write = text.leave().expect("the typed text is sent");
    text.take("typed".to_owned());
    text.answered(write.id, Ok(()));
    assert_eq!(text.shown(), "typed");
    type_as_is(&mut text, "old");
    assert_eq!(sent(text.leave()).as_deref(), Some("old"));
}

/// Types over a sent text, and answers its write, after its read reached the field if
/// `read_came`.
fn assert_text_typed_over_a_sent_one_is_sent_once_it_is_left(read_came: bool) {
    let mut text = text_over("old");
    type_as_is(&mut text, "typed");
    let first = text.send().expect("the typed text is sent");
    type_as_is(&mut text, "typed again");
    if read_came {
        text.take("typed".to_owned());
    }
    text.answered(first.id, Ok(()));
    assert_eq!(text.shown(), "typed again");
    assert_eq!(sent(text.leave()).as_deref(), Some("typed again"));
}

mod text_typed_over_a_sent_one_is_sent_once_it_is_left {
    use super::assert_text_typed_over_a_sent_one_is_sent_once_it_is_left;

    #[test]
    fn before_its_read() {
        assert_text_typed_over_a_sent_one_is_sent_once_it_is_left(false);
    }

    #[test]
    fn after_its_read() {
        assert_text_typed_over_a_sent_one_is_sent_once_it_is_left(true);
    }
}

#[test]
fn the_newest_value_shows_after_a_late_answer() {
    let mut text = text_over("old");
    type_as_is(&mut text, "typed");
    let write = text.leave().expect("the typed text is sent");
    text.take("first".to_owned());
    text.edit();
    text.take("second".to_owned());
    assert_eq!(sent(text.leave()), None);
    text.answered(write.id, Ok(()));
    assert_eq!(text.shown(), "second");
    text.edit();
    assert_eq!(sent(text.leave()), None);
}

#[test]
fn a_value_that_arrives_during_a_write_shows_once_the_text_is_stored() {
    let mut text = text_over("old");
    type_as_is(&mut text, "typed");
    let write = text.leave().expect("the typed text is sent");
    text.take("new".to_owned());
    assert_eq!(text.shown(), "typed");
    text.answered(write.id, Ok(()));
    assert_eq!(text.shown(), "new");
}

/// What sends a refused text again.
enum SendAgain {
    Request,
    EditAndLeave,
}

/// Has core refuse a text, and checks that it stays over a new value until `way` sends it again.
fn assert_a_refused_text_stays_over_a_new_value_until_it_is_sent_again(way: SendAgain) {
    let mut text = text_over("old");
    type_as_is(&mut text, "typed");
    let first = text.leave().expect("the typed text is sent");
    text.answered(first.id, Err(FieldNotStored));
    text.take("new".to_owned());
    assert_eq!(text.shown(), "typed");

    let again = match way {
        SendAgain::Request => text.finish(),
        SendAgain::EditAndLeave => {
            text.edit();
            text.leave()
        }
    };
    let again = again.expect("the refused text is sent again");
    assert_eq!(again.text, "typed");
    assert_ne!(again.id, first.id);
}

mod a_refused_text_stays_over_a_new_value_until_it_is_sent_again {
    use super::{assert_a_refused_text_stays_over_a_new_value_until_it_is_sent_again, SendAgain};

    #[test]
    fn by_a_request() {
        assert_a_refused_text_stays_over_a_new_value_until_it_is_sent_again(SendAgain::Request);
    }

    #[test]
    fn by_an_edit_and_leave() {
        assert_a_refused_text_stays_over_a_new_value_until_it_is_sent_again(
            SendAgain::EditAndLeave,
        );
    }
}

#[test]
fn a_removal_sends_only_text_that_no_write_has() {
    let mut text = text_over("old");
    type_as_is(&mut text, "typed");
    let write = text.send_unsent().expect("the typed text is sent");
    assert_eq!(sent(text.send_unsent()), None);
    text.answered(write.id, Err(FieldNotStored));
    assert_eq!(sent(text.send_unsent()), None);
    type_as_is(&mut text, "typed again");
    assert_eq!(sent(text.send_unsent()).as_deref(), Some("typed again"));
}

#[test]
fn an_answer_to_a_replaced_write_changes_no_text() {
    let mut text = text_over("old");
    type_as_is(&mut text, "typed");
    let first = text.send().expect("the typed text is sent");
    type_as_is(&mut text, "typed again");
    assert_eq!(sent(text.send()).as_deref(), Some("typed again"));
    text.answered(first.id, Ok(()));
    assert!(text.waits());
    assert_eq!(sent(text.leave()), None);
    assert_eq!(text.shown(), "typed again");
}

/// Core stores the replaced write's text and refuses the text that the edit began with, typed
/// back over it, so the store no longer has that text.
#[test]
fn a_refused_text_typed_back_over_a_replaced_write_is_sent_again() {
    let mut text = text_over("old");
    type_as_is(&mut text, "typed");
    let first = text.send().expect("the typed text is sent");
    type_as_is(&mut text, "old");
    let second = text.send().expect("the earlier text is sent");
    text.take("typed".to_owned());
    text.answered(first.id, Ok(()));
    text.answered(second.id, Err(FieldNotStored));
    assert_eq!(sent(text.finish()).as_deref(), Some("old"));
}

#[test]
fn a_request_and_the_blur_after_it_give_one_write() {
    let mut text = text_over("old");
    type_as_is(&mut text, "typed");
    assert_eq!(sent(text.finish()).as_deref(), Some("typed"));
    assert_eq!(sent(text.leave()), None);
}

#[test]
fn the_text_the_edit_began_with_gives_no_write_after_a_new_value() {
    let mut text = text_over("old");
    text.edit();
    text.take("new".to_owned());
    type_as_is(&mut text, "old");
    assert_eq!(sent(text.leave()), None);
    assert_eq!(text.shown(), "new");
}

#[test]
fn the_earlier_text_is_sent_after_the_arrived_value() {
    let mut text = text_over("old");
    text.edit();
    text.take("new".to_owned());
    type_as_is(&mut text, "new");
    assert_eq!(sent(text.send()), None);
    type_as_is(&mut text, "old");
    assert_eq!(sent(text.send()).as_deref(), Some("old"));
}

#[test]
fn zeros_in_front_of_the_stored_number_are_not_sent() {
    let mut text = text_over("8080");
    text.r#type("08080".to_owned(), "8080".to_owned());
    assert_eq!(text.shown(), "08080");
    assert_eq!(sent(text.leave()), None);
    assert_eq!(text.shown(), "8080");
}

#[test]
fn a_sent_number_keeps_its_zeros_during_the_edit() {
    let mut text = text_over("8080");
    text.r#type("080".to_owned(), "80".to_owned());
    assert_eq!(sent(text.send()).as_deref(), Some("80"));
    assert_eq!(text.shown(), "080");
}
