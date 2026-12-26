//! The notice of a failed read of the library's membership, which each pane that shows the
//! members draws.

use std::rc::Rc;

use bae_gpui_bae_kit::bridge_words::DisplayError;
use bae_gpui_bae_kit_services::{MembershipReads, MembershipStore};
use bae_gpui_bae_kit_views::FailedReadNotice;
use gpui::Entity;

/// The notice `id` of the failed read that `error` says, whose *Retry* has `membership` read
/// again.
pub(crate) fn membership_read_failure<R: MembershipReads + 'static>(
    membership: &Entity<MembershipStore<R>>,
    id: &'static str,
    error: DisplayError,
) -> FailedReadNotice {
    let membership = membership.clone();
    FailedReadNotice {
        id,
        error,
        retry: Rc::new(move |_, cx| membership.update(cx, |membership, cx| membership.retry(cx))),
    }
}
