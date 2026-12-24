use std::collections::BTreeSet;

use bae_gpui_services::import_list_selection_request::{
    ImportListSelectionRequest, SelectionAnswer, SelectionEdit, SelectionGesture, SelectionRun,
};
use gpui::Modifiers;

fn row(index: usize) -> Vec<u8> {
    format!("row-{index}").into_bytes()
}

fn key(index: usize) -> Option<Vec<u8>> {
    (index < 10 && index != 3 && !(5..=7).contains(&index)).then(|| row(index))
}

fn keys(indices: &[usize]) -> BTreeSet<Vec<u8>> {
    indices.iter().copied().map(row).collect()
}

fn answer(
    proposed: impl IntoIterator<Item = usize>,
    current: impl IntoIterator<Item = usize>,
    gesture: SelectionGesture,
    target: Option<usize>,
    anchor: Option<usize>,
) -> SelectionAnswer {
    let proposed = proposed.into_iter().collect();
    let current = current.into_iter().collect();
    let anchor = anchor.map(row);
    ImportListSelectionRequest {
        proposed: &proposed,
        current: &current,
        gesture,
        target,
        anchor: anchor.as_deref(),
    }
    .answer(key)
}

fn adjust(
    add: &[usize],
    remove: &[usize],
    range: Option<(usize, usize)>,
    anchor: usize,
) -> SelectionAnswer {
    SelectionAnswer::Change {
        edit: SelectionEdit::Adjust {
            add: keys(add),
            remove: keys(remove),
            range: range.map(|(from, to)| SelectionRun { from: row(from), to: row(to) }),
        },
        anchor: Some(row(anchor)),
    }
}

#[test]
fn click_replaces() {
    assert_eq!(
        answer([2], [0, 1], SelectionGesture::Replace, Some(2), None),
        SelectionAnswer::Change { edit: SelectionEdit::Only(keys(&[2])), anchor: Some(row(2)) }
    );
}

#[test]
fn click_on_nothing_clears() {
    assert_eq!(
        answer([], [1], SelectionGesture::Replace, None, None),
        SelectionAnswer::Change { edit: SelectionEdit::Only(BTreeSet::new()), anchor: None }
    );
}

#[test]
fn control_click_toggles() {
    assert_eq!(
        answer([0, 1, 4], [0, 1], SelectionGesture::Toggle, Some(4), None),
        adjust(&[4], &[], None, 4)
    );
    assert_eq!(
        answer([0], [0, 1], SelectionGesture::Toggle, Some(1), None),
        adjust(&[], &[1], None, 1)
    );
}

#[test]
fn headers_and_placeholders_are_rejected() {
    assert_eq!(answer([3], [2], SelectionGesture::Replace, None, None), SelectionAnswer::Rejected);
    assert_eq!(answer([6], [2], SelectionGesture::Replace, None, None), SelectionAnswer::Rejected);
}

#[test]
fn shift_click_sends_the_runs_ends() {
    assert_eq!(
        answer(2..=9, [2], SelectionGesture::Extend, Some(9), Some(2)),
        adjust(&[2, 4, 8, 9], &[], Some((2, 9)), 2)
    );
}

#[test]
fn shift_click_from_an_unloaded_row_uses_the_anchor() {
    assert_eq!(
        answer(5..=9, [], SelectionGesture::Extend, Some(9), Some(2)),
        adjust(&[8, 9], &[], Some((2, 9)), 2)
    );
}

#[test]
fn shift_arrow() {
    assert_eq!(
        answer([1, 2], [1], SelectionGesture::Extend, None, None),
        adjust(&[1, 2], &[], Some((1, 2)), 1)
    );
    assert_eq!(
        answer([1], [1, 2], SelectionGesture::Extend, None, Some(1)),
        adjust(&[], &[2], None, 1)
    );
}

#[test]
fn modifiers_name_the_gesture() {
    assert_eq!(SelectionGesture::from(Modifiers::default()), SelectionGesture::Replace);
    assert_eq!(
        SelectionGesture::from(Modifiers { control: true, ..Modifiers::default() }),
        SelectionGesture::Toggle
    );
    assert_eq!(
        SelectionGesture::from(Modifiers { shift: true, ..Modifiers::default() }),
        SelectionGesture::Extend
    );
    assert_eq!(
        SelectionGesture::from(Modifiers { control: true, shift: true, ..Modifiers::default() }),
        SelectionGesture::Toggle
    );
}
