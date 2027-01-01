//! The alert that asks before releases move to the cloud, or to the computer that keeps the
//! library.

use std::rc::Rc;

use bae_gpui_bae_kit::{strings::Strings, LibraryHome};
use bae_gpui_bae_kit_views::{AlertAnswer, AlertButtonRole, AlertRequest, WindowAction};

/// The alert, in a library kept at `home`; `on_confirm` moves the releases.
pub fn move_to_cloud_confirmation(
    home: &LibraryHome,
    strings: &Strings,
    on_confirm: WindowAction,
) -> AlertRequest {
    let move_there = home.move_label(strings).into_owned();
    AlertRequest {
        title: move_there.clone().into(),
        message: None,
        details: None,
        suppression: None,
        first_answer: AlertAnswer {
            label: move_there.into(),
            role: AlertButtonRole::Action,
            choose: on_confirm,
        },
        other_answers: vec![AlertAnswer::cancel(Rc::new(|_, _| {}), strings)],
        states_failure: false,
    }
}
