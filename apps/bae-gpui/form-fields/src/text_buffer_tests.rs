use super::*;

#[test]
fn marked_replacement_preserves_the_accepted_selection_until_it_commits() {
    let mut buffer = TextBuffer::new(InputKind::Text, "x😀e\u{301}z".into());
    buffer.select(Selection::new(8, 1));
    buffer.mark(None, "かな", Some(0..1));
    assert_eq!(buffer.accepted().text, "x😀e\u{301}z");
    assert_eq!(buffer.visible().text, "xかなz");
    assert_eq!(buffer.visible().selection.range(), 1..4);
    assert_eq!(buffer.marked(), Some(1..7));

    buffer.mark(None, "", None);
    assert!(buffer.marked().is_none());
    assert_eq!(buffer.visible().text, "x😀e\u{301}z");
    assert_eq!(buffer.visible().selection.head.offset, 1);

    buffer.mark(None, "かな", None);
    assert!(buffer.replace(None, "仮名"));
    assert_eq!(buffer.accepted().text, "x仮名z");
    assert!(buffer.undo());
    assert_eq!(buffer.accepted().text, "x😀e\u{301}z");
}

#[test]
fn a_composed_line_break_is_spaces_and_keeps_the_caret_in_place() {
    let mut buffer = TextBuffer::new(InputKind::Text, "left".into());
    buffer.mark(None, "\r\nright", Some(2..2));
    assert_eq!(buffer.visible().text, "left  right");
    let caret = buffer.visible().selection.head.offset;
    assert_eq!(&buffer.visible().text[caret..], "right");
}

#[test]
fn grouped_paste_keeps_the_caret_with_the_inserted_characters() {
    let mut buffer = TextBuffer::new(InputKind::GroupedCode, "ABCD 1234".into());
    assert!(buffer.replace(Some(2..5), " xyz\n"));
    assert_eq!(buffer.accepted().text, "ABxy z123 4");
    assert_eq!(buffer.accepted().selection.head.offset, 6);
    assert!(buffer.undo());
    assert_eq!(buffer.accepted().text, "ABCD 1234");
}

#[test]
fn digit_replacement_preserves_the_suffix_and_leading_zero() {
    let mut buffer = TextBuffer::new(InputKind::Digits(4), "0123".into());
    assert!(buffer.replace(Some(1..3), "４9z87"));
    assert_eq!(buffer.accepted().text, "0983");
    assert!(!buffer.replace(Some(1..3), "４x"));
    assert_eq!(buffer.accepted().text, "0983");
}

#[test]
fn a_step_of_undo_is_a_run_of_typing_or_deletions_or_one_whole_edit() {
    let mut buffer = TextBuffer::new(InputKind::Text, String::new());
    for typed in ["a", "b", "c"] {
        buffer.replace(None, typed);
    }
    buffer.replace(Some(2..3), "");
    buffer.replace(Some(1..2), "");
    buffer.replace(None, "d");
    buffer.select(Selection::caret(0));
    buffer.replace(None, "e");
    // A paste, which the editor makes a step of its own.
    buffer.end_run();
    buffer.replace(None, "XY");
    buffer.end_run();
    buffer.replace(None, "f");

    assert_eq!(buffer.accepted().text, "eXYfad");
    for undone in ["eXYad", "ead", "ad", "a", "abc", ""] {
        assert!(buffer.undo());
        assert_eq!(buffer.accepted().text, undone);
    }
    assert!(!buffer.undo());
}

#[test]
fn utf16_offsets_stay_on_scalar_boundaries() {
    assert_eq!(from_utf16("a😀b", 2..2), 1..1);
    assert_eq!(from_utf16("a😀b", 2..3), 1..5);
    assert_eq!(to_utf16("a😀b", 1..5), 1..3);
}
