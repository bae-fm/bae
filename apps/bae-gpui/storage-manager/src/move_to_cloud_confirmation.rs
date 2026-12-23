//! The alert that asks before releases move to the cloud.

use std::rc::Rc;

use bae_gpui_bae_kit::{strings::Strings, text};
use bae_gpui_bae_kit_views::{AlertAnswer, AlertButtonRole, AlertRequest, WindowAction};

/// The alert; `on_confirm` moves the releases.
pub fn move_to_cloud_confirmation(strings: &Strings, on_confirm: WindowAction) -> AlertRequest {
    let move_to_cloud = text!(strings, Localizable, "Move to cloud").into_owned();
    AlertRequest {
        title: move_to_cloud.clone().into(),
        message: None,
        details: None,
        suppression: None,
        answers: vec![
            AlertAnswer {
                label: move_to_cloud.into(),
                role: AlertButtonRole::Action,
                choose: on_confirm,
            },
            AlertAnswer {
                label: text!(strings, Localizable, "Cancel").into_owned().into(),
                role: AlertButtonRole::Cancel,
                choose: Rc::new(|_, _| {}),
            },
        ],
        states_failure: false,
        scrim: false,
    }
}
