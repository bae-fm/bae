//! What playback tells the person over the main window: the pause between two sides, a
//! failure, and a receiver's refusal of a cast.

use std::{rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{
    bridge_words::{DisplayError, LocalizedFailure},
    strings::Strings,
    text, BridgeAudioOutputProblem, BridgeCastReceiver, BridgePlaybackErrorReason,
};
use bae_gpui_bae_kit_services::{ImageCore, LibraryCalls, Playback};
use bae_gpui_bae_kit_views::{
    AlertAnswer, AlertButtonRole, AlertRequest, GpuiErrorDetailsText, GpuiSidePause,
    PresentationId, SidePauseAnswer, WindowAction,
};
use bae_gpui_services::{desktop_services::DesktopServices, ui_store};
use gpui::{AppContext, Context, Window};

use super::{GpuiMainWindow, MainWindowViews};

/// The messages that are open over the window.
#[derive(Default)]
pub(super) struct PlaybackMessages {
    /// The prompt of a side pause, by its id, and its card.
    side_pause: Option<(String, PresentationId)>,
    failure: Option<(BridgePlaybackErrorReason, PresentationId)>,
    /// The receiver's refusal, by the receiver's name and core's error.
    refusal: Option<(String, PresentationId)>,
}

impl PlaybackMessages {
    pub(super) fn new<H: DesktopServices + LibraryCalls + ImageCore>(
        views: &MainWindowViews<H>,
        window: &mut Window,
        cx: &mut Context<GpuiMainWindow<H>>,
    ) -> Self {
        let store = views.playback_store.clone();
        let now_playing = store.read(cx).now_playing().clone();
        let failure = store.read(cx).failure().clone();
        cx.observe_in(&store, window, |main, _, window, cx| main.follow_messages(window, cx))
            .detach();
        cx.observe_in(&now_playing, window, |main, _, window, cx| main.follow_messages(window, cx))
            .detach();
        cx.observe_in(&failure, window, |main, _, window, cx| main.follow_messages(window, cx))
            .detach();
        cx.observe_in(&views.cast_start, window, |main, _, window, cx| {
            main.follow_messages(window, cx)
        })
        .detach();
        Self::default()
    }
}

impl<H: DesktopServices + LibraryCalls + ImageCore> GpuiMainWindow<H> {
    /// Open, replace and withdraw the messages as their stores say.
    pub(super) fn follow_messages(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.follow_side_pause(window, cx);
        self.follow_failure(window, cx);
        self.follow_refusal(window, cx);
    }

    fn withdraw(&self, message: PresentationId, window: &mut Window, cx: &mut Context<Self>) {
        self.views.stack.update(cx, |stack, cx| stack.withdraw(message, window, cx));
    }

    fn follow_side_pause(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let store = self.views.playback_store.clone();
        let prompt = store.read(cx).presented_side_pause_prompt(cx).cloned();
        if prompt.as_ref().map(|prompt| &prompt.id)
            == self.messages.side_pause.as_ref().map(|(id, _)| id)
        {
            return;
        }
        if let Some((_, card)) = self.messages.side_pause.take() {
            self.withdraw(card, window, cx);
        }
        let Some(prompt) = prompt else { return };
        let id = prompt.id.clone();
        let answer = {
            let (id, ui) = (id.clone(), self.views.ui.clone());
            let (playback, strings) = (self.views.playback.clone(), self.views.strings.clone());
            let unanswered = self.views.unanswered.clone();
            move |answer: SidePauseAnswer, window: &mut Window, cx: &mut gpui::App| {
                let SidePauseAnswer { keep_pausing, play } = answer;
                store.update(cx, |store, cx| store.dismiss_side_pause_prompt(id.clone(), cx));
                let call = playback.clone().answer_side_pause_prompt(keep_pausing, play);
                let window = window.window_handle().window_id();
                ui_store::run_command(&unanswered, &ui, &strings, window, call, cx, |(), _| ())
                    .detach();
            }
        };
        let now = (self.views.now)();
        let report_bug = self.views.report_bug.clone();
        let (strings, theme) = (self.views.strings.clone(), self.views.theme.clone());
        let card = cx.new(|cx| {
            GpuiSidePause::new(
                prompt,
                strings,
                theme,
                now,
                answer,
                move |detail| report_bug(detail),
                cx,
            )
        });
        let request = GpuiSidePause::sheet(&card, cx);
        let sheet = self.views.stack.update(cx, |stack, cx| stack.open_sheet(request, window, cx));
        self.messages.side_pause = Some((id, sheet));
    }

    fn follow_failure(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let failure = self.views.playback_store.read(cx).failure().read(cx).clone();
        if failure.as_ref() == self.messages.failure.as_ref().map(|(failure, _)| failure) {
            return;
        }
        if let Some((_, alert)) = self.messages.failure.take() {
            self.withdraw(alert, window, cx);
        }
        let Some(failure) = failure else { return };
        let strings = self.views.strings.read(cx);
        let Some(error) = failure.display_error(strings) else {
            (self.views.report_bug)(&format!("Playback failed with no line: {failure:?}"));
            return;
        };
        let (playback, ui) = (self.views.playback.clone(), self.views.ui.clone());
        let (unanswered, shown) = (self.views.unanswered.clone(), self.views.strings.clone());
        // Each answer asks core to clear the failure.
        let dismiss: WindowAction = Rc::new(move |window, cx| {
            let call = Arc::clone(&playback).dismiss_failure();
            let window = window.window_handle().window_id();
            ui_store::run_command(&unanswered, &ui, &shown, window, call, cx, |(), _| ()).detach();
        });
        let request = match &failure {
            BridgePlaybackErrorReason::AudioOutput {
                problem: BridgeAudioOutputProblem::AirPlayPairingLost { receiver },
            } => AlertRequest {
                title: text!(strings, Localizable, "Could not play on the receiver")
                    .into_owned()
                    .into(),
                message: Some(error.line.clone().into()),
                details: None,
                suppression: None,
                answers: vec![
                    AlertAnswer {
                        label: text!(strings, Localizable, "Pair again…").into_owned().into(),
                        role: AlertButtonRole::Action,
                        choose: self.pair_again(receiver.clone(), dismiss.clone()),
                    },
                    AlertAnswer {
                        label: text!(strings, Localizable, "Cancel").into_owned().into(),
                        role: AlertButtonRole::Cancel,
                        choose: dismiss,
                    },
                ],
                states_failure: true,
                scrim: true,
            },
            _ => failure_alert(
                text!(strings, Localizable, "Error").into_owned(),
                &error,
                dismiss,
                strings,
            ),
        };
        let alert = self.views.stack.update(cx, |stack, cx| stack.open_alert(request, window, cx));
        self.messages.failure = alert.map(|alert| (failure, alert));
    }

    /// Cast to `receiver` again, which pairs with it, and then `dismiss`.
    fn pair_again(&self, receiver: BridgeCastReceiver, dismiss: WindowAction) -> WindowAction {
        let start = self.views.cast_start.clone();
        Rc::new(move |window, cx| {
            start.update(cx, |start, cx| {
                start.cast(receiver.clone(), cx);
            });
            dismiss(window, cx);
        })
    }

    fn follow_refusal(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let refusal = self.views.cast_start.read(cx).refusal().map(|refusal| {
            let strings = self.views.strings.read(cx);
            (refusal.receiver.clone(), refusal.error.display_error(strings))
        });
        if refusal.as_ref().map(|(receiver, _)| receiver)
            == self.messages.refusal.as_ref().map(|(receiver, _)| receiver)
        {
            return;
        }
        if let Some((_, alert)) = self.messages.refusal.take() {
            self.withdraw(alert, window, cx);
        }
        let Some((receiver, error)) = refusal else { return };
        let Some(error) = error else {
            (self.views.report_bug)(&format!("{receiver} refused a cast with no line"));
            return;
        };
        let strings = self.views.strings.read(cx);
        let name = receiver.as_str();
        let start = self.views.cast_start.clone();
        let dismiss: WindowAction = Rc::new(move |_, cx| {
            start.update(cx, |start, cx| start.dismiss_refusal(cx));
        });
        let title = text!(strings, Localizable, "Could not play on %@", name).into_owned();
        let request = failure_alert(title, &error, dismiss, strings);
        let alert = self.views.stack.update(cx, |stack, cx| stack.open_alert(request, window, cx));
        self.messages.refusal = alert.map(|alert| (receiver, alert));
    }
}

/// The alert titled `title` that says why `error` stopped playback, whose *OK* runs `dismiss`.
fn failure_alert(
    title: String,
    error: &DisplayError,
    dismiss: WindowAction,
    strings: &Strings,
) -> AlertRequest {
    AlertRequest {
        title: title.into(),
        message: Some(error.line.clone().into()),
        details: GpuiErrorDetailsText::from_failure(error, &error.line),
        suppression: None,
        answers: vec![AlertAnswer {
            label: text!(strings, Localizable, "OK").into_owned().into(),
            role: AlertButtonRole::Action,
            choose: dismiss,
        }],
        states_failure: true,
        scrim: true,
    }
}
