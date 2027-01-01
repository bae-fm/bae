//! The alert that asks before releases' files leave this computer.

use std::rc::Rc;

use bae_gpui_bae_kit::{strings::Strings, text, LibraryHome};
use bae_gpui_bae_kit_services::UnpinAnswer;
use bae_gpui_bae_kit_views::{
    AlertAnswer, AlertButtonRole, AlertRequest, AlertSuppression, WindowAction,
};
use gpui::{App, AppContext, Entity, Window};

/// What an Unpin alert asks about.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PendingUnpin {
    /// One release, by its album's title.
    Release { title: String },
    /// Several releases, as many as core counted.
    Releases { count: i64 },
}

/// What hears how an Unpin alert closed.
pub type UnpinAnswered = Rc<dyn Fn(UnpinAnswer, &mut Window, &mut App)>;

/// The alert for `pending` in a library kept at `home`, with a box that stops it asking. `on_answer` hears how it closed.
pub fn unpin_confirmation(
    pending: &PendingUnpin,
    home: &Entity<LibraryHome>,
    strings: &Entity<Strings>,
    on_answer: UnpinAnswered,
    cx: &mut App,
) -> AlertRequest {
    let dont_show_again = cx.new(|_| false);
    let strings = strings.read(cx);
    let (title, message) = match pending {
        PendingUnpin::Release { title } => (
            text!(strings, Localizable, "Unpin %@?", title),
            match home.read(cx) {
                LibraryHome::Computer(computer) => {
                    text!(strings, Core, "ui.gpui.storage.unpin_release_kept_on", computer)
                }
                LibraryHome::Cloud | LibraryHome::ThisComputer => {
                    text!(strings, Core, "ui.gpui.storage.unpin_release")
                }
            },
        ),
        &PendingUnpin::Releases { count } => (
            text!(strings, Localizable, "Unpin %lld releases?", count),
            match home.read(cx) {
                LibraryHome::Computer(computer) => {
                    text!(strings, Core, "ui.gpui.storage.unpin_releases_kept_on", computer)
                }
                LibraryHome::Cloud | LibraryHome::ThisComputer => {
                    text!(strings, Core, "ui.gpui.storage.unpin_releases")
                }
            },
        ),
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
        first_answer: AlertAnswer {
            label: text!(strings, Localizable, "Unpin").into_owned().into(),
            role: AlertButtonRole::Action,
            choose: unpin,
        },
        other_answers: vec![AlertAnswer::cancel(
            Rc::new(move |window, cx| on_answer(UnpinAnswer::Cancel, window, cx)),
            strings,
        )],
        states_failure: false,
    }
}
