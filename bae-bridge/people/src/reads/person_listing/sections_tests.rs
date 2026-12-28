//! Which notice the states of a person's lists give.

use super::*;

#[test]
fn a_list_that_cannot_be_read_is_said_before_one_still_being_read() {
    use ListState::{NoRecord, NotAnswered, Unreachable, Whole};
    let notice = |states| lists_notice(states, Some(0.5));
    assert_eq!(notice([NotAnswered, Unreachable, Whole]), Some(BridgeListsNotice::Unreachable));
    assert_eq!(
        notice([Whole, NotAnswered, NoRecord]),
        Some(BridgeListsNotice::Fetching { share: Some(0.5) })
    );
    assert_eq!(notice([NoRecord, NoRecord, NoRecord]), Some(BridgeListsNotice::NoRecord));
    assert_eq!(notice([Whole, NoRecord, Whole]), None);
    assert_eq!(notice([Whole, Whole, Whole]), None);
}
