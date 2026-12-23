//! The alert that asks before releases' files leave this computer.

use std::rc::Rc;

use bae_gpui_bae_kit::{strings::Strings, text};
use bae_gpui_bae_kit_services::UnpinAnswer;
use bae_gpui_bae_kit_views::{
    AlertAnswer, AlertButtonRole, AlertRequest, AlertSuppression, WindowAction,
};
use gpui::{App, AppContext, Entity, Window};

/// The releases an Unpin alert asks about.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PendingUnpin {
    pub release_ids: Vec<String>,
    /// The album's title when the alert is about one release.
    pub title: Option<String>,
}

/// What hears how an Unpin alert closed.
pub type UnpinAnswered = Rc<dyn Fn(UnpinAnswer, &mut Window, &mut App)>;

/// The alert for `pending`, with a box that stops it asking. `on_answer` hears how it closed.
pub fn unpin_confirmation(
    pending: &PendingUnpin,
    strings: &Entity<Strings>,
    on_answer: UnpinAnswered,
    cx: &mut App,
) -> AlertRequest {
    let dont_show_again = cx.new(|_| false);
    let strings = strings.read(cx);
    let count = pending.release_ids.len();
    let title = match &pending.title {
        Some(title) if count == 1 => text!(strings, Localizable, "Unpin %@?", title),
        _ => {
            let count = i64::try_from(count).expect("a selection fits an i64");
            text!(strings, Localizable, "Unpin %lld releases?", count)
        }
    };
    let message = match count {
        1 => text!(strings, Core, "ui.gpui.storage.unpin_release"),
        _ => text!(strings, Core, "ui.gpui.storage.unpin_releases"),
    };
    let unpin = on_answer.clone();
    let ticked = dont_show_again.clone();
    let unpin: WindowAction = Rc::new(move |window, cx| {
        let dont_show_again = *ticked.read(cx);
        unpin(UnpinAnswer::Confirm { dont_show_again }, window, cx);
    });
    AlertRequest {
        title: title.into_owned().into(),
        message: Some(message.into_owned().into()),
        details: None,
        suppression: Some(AlertSuppression {
            label: text!(strings, Localizable, "Do not show this again").into_owned().into(),
            checked: dont_show_again,
        }),
        answers: vec![
            AlertAnswer {
                label: text!(strings, Localizable, "Unpin").into_owned().into(),
                role: AlertButtonRole::Action,
                choose: unpin,
            },
            AlertAnswer {
                label: text!(strings, Localizable, "Cancel").into_owned().into(),
                role: AlertButtonRole::Cancel,
                choose: Rc::new(move |window, cx| on_answer(UnpinAnswer::Cancel, window, cx)),
            },
        ],
        states_failure: false,
        scrim: false,
    }
}
