//! The words and buttons of the alerts about cutting a removed device off from the provider.

use std::rc::Rc;

use bae_gpui_bae_kit::{bridge_words::BridgeText, strings::Strings, text};
use bae_gpui_bae_kit_services::{DeviceCutOffRefusal, DeviceCutOffStep};
use bae_gpui_bae_kit_views::{AlertAnswer, AlertButtonRole, AlertRequest, WindowAction};
use bae_gpui_services::app_error_alert::AlertPress;
use gpui::SharedString;

/// The alert that asks about `step`. Each button runs `dismiss`, and the one for what the person
/// did then runs `confirm`.
pub(crate) fn cut_off_alert(
    step: &DeviceCutOffStep,
    confirm: AlertPress,
    strings: &Strings,
    dismiss: WindowAction,
) -> AlertRequest {
    let words = |text: std::borrow::Cow<'static, str>| SharedString::from(text.into_owned());
    let answer = |label, role| AlertAnswer { label, role, choose: dismiss.clone() };
    let confirming = |label| {
        let dismiss = dismiss.clone();
        let confirm = confirm.clone();
        AlertAnswer {
            label,
            role: AlertButtonRole::Action,
            choose: Rc::new(move |window, cx| {
                dismiss(window, cx);
                confirm(window, cx);
            }),
        }
    };
    let (title, message, (first_answer, other_answers)) = match step {
        DeviceCutOffStep::Provider { instruction, offers_cut_off, .. } => {
            let answers = if *offers_cut_off {
                (
                    confirming(words(text!(strings, Localizable, "I cut off this device"))),
                    vec![answer(
                        words(text!(strings, Localizable, "Not yet")),
                        AlertButtonRole::Cancel,
                    )],
                )
            } else {
                let close = words(text!(strings, Localizable, "Close"));
                (answer(close, AlertButtonRole::Action), Vec::new())
            };
            let title = words(text!(strings, Localizable, "bae will remove the device"));
            (title, instruction.text(strings).into(), answers)
        }
        DeviceCutOffStep::Retry { reason, .. } => {
            let (title, message, leave) = match reason {
                DeviceCutOffRefusal::ProviderRequestRunning => (
                    text!(strings, Core, "ui.gpui.devices.still_syncing"),
                    text!(strings, Localizable, "Wait for the sync to end."),
                    AlertAnswer::cancel(dismiss.clone(), strings),
                ),
                DeviceCutOffRefusal::DeviceNotGone => (
                    text!(strings, Core, "ui.gpui.devices.removal_not_synced"),
                    text!(strings, Localizable, "Try again after the next sync."),
                    answer(words(text!(strings, Localizable, "Not yet")), AlertButtonRole::Cancel),
                ),
            };
            let answers = (confirming(words(text!(strings, Localizable, "Retry"))), vec![leave]);
            (words(title), words(message), answers)
        }
    };
    AlertRequest {
        title,
        message: Some(message),
        details: None,
        suppression: None,
        first_answer,
        other_answers,
        // The step stays when a sheet under it closes: an answer that the person never gave would
        // lose what is left to do at the provider.
        states_failure: true,
    }
}
