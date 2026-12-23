use std::{future::Future, pin::Pin, rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{
    text,
    theme::{GpuiThemeIcon, GpuiThemeTextStyle},
    BridgeError,
};
use bae_gpui_bae_kit_services::{Downloads, Sync};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_bae_kit_views::{control::Control, view_work_counter::ViewWorkCounter, ButtonAction};
use bae_gpui_components::{GpuiIconButton, IconButtonLook};
use bae_gpui_services::outputs::{OutputCalls, Outputs};
use gpui::{
    div, App, Context, Entity, FocusHandle, IntoElement, ParentElement, Render, Styled,
    Subscription, Window,
};

use crate::StorageBarLook;

/// A transfer queue the person can pause whole.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum StorageQueueKind {
    Uploads,
    /// Pinning and moving to this computer: one queue.
    Downloads,
    Outputs,
}

/// Where a pause button is shown.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum QueuePausePlacement {
    Activity,
    Footer,
}

type PauseCall = Pin<Box<dyn Future<Output = Result<(), BridgeError>>>>;

/// The calls that pause or resume each transfer queue, and where a refusal goes.
#[derive(Clone)]
pub struct QueuePauses {
    call: Rc<dyn Fn(StorageQueueKind, bool, &App) -> PauseCall>,
    unanswered: UnansweredCount,
    on_error: Rc<dyn Fn(BridgeError, &mut App)>,
}

impl QueuePauses {
    pub fn new<S: Sync, D: Downloads, O: OutputCalls>(
        sync: Arc<S>,
        downloads: Arc<D>,
        outputs: Entity<Outputs<O>>,
        unanswered: UnansweredCount,
        on_error: impl Fn(BridgeError, &mut App) + 'static,
    ) -> Self {
        let call = move |queue, paused, cx: &App| -> PauseCall {
            match queue {
                StorageQueueKind::Uploads => Box::pin(sync.clone().set_sync_paused(paused)),
                StorageQueueKind::Downloads => {
                    Box::pin(downloads.clone().set_downloads_paused(paused))
                }
                StorageQueueKind::Outputs => Box::pin(outputs.read(cx).set_outputs_paused(paused)),
            }
        };
        Self { call: Rc::new(call), unanswered, on_error: Rc::new(on_error) }
    }

    /// Pause or resume `queue`. The call runs to its end and its refusal reaches the handler,
    /// whether or not the button that sent it is still shown.
    fn set_paused(&self, queue: StorageQueueKind, paused: bool, cx: &mut App) {
        let call = (self.call)(queue, paused, cx);
        let mut command = self.unanswered.command();
        let on_error = self.on_error.clone();
        cx.spawn(async move |cx| {
            match command.run(call).await {
                Ok(()) | Err(BridgeError::Cancelled | BridgeError::ShuttingDown) => {}
                Err(error) => cx.update(|cx| on_error(error, cx)),
            }
            drop(command);
        })
        .detach();
    }
}

/// The button that pauses a transfer queue whole, or resumes it while the person has it paused.
pub struct QueuePauseButton {
    queue: StorageQueueKind,
    paused: bool,
    placement: QueuePausePlacement,
    pauses: QueuePauses,
    focus: FocusHandle,
    look: StorageBarLook,
    _observe: [Subscription; 2],
}

impl QueuePauseButton {
    pub fn new(
        queue: StorageQueueKind,
        paused: bool,
        placement: QueuePausePlacement,
        pauses: QueuePauses,
        look: StorageBarLook,
        cx: &mut Context<Self>,
    ) -> Self {
        let observe = [
            cx.observe(&look.strings, |_, _, cx| cx.notify()),
            cx.observe(&look.theme, |_, _, cx| cx.notify()),
        ];
        Self { queue, paused, placement, pauses, focus: cx.focus_handle(), look, _observe: observe }
    }

    /// Show whether the person has the queue paused.
    pub fn show(&mut self, paused: bool, cx: &mut Context<Self>) {
        if self.paused != paused {
            self.paused = paused;
            cx.notify();
        }
    }
}

impl Render for QueuePauseButton {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let strings = self.look.strings.read(cx);
        let (queue, paused, placement) = (self.queue, self.paused, self.placement);
        let label = match (placement, queue, paused) {
            (QueuePausePlacement::Activity, _, false) => text!(strings, Localizable, "Pause"),
            (QueuePausePlacement::Activity, _, true) => text!(strings, Localizable, "Resume"),
            (_, StorageQueueKind::Uploads, false) => {
                text!(strings, Localizable, "Pause uploads")
            }
            (_, StorageQueueKind::Uploads, true) => {
                text!(strings, Localizable, "Resume uploads")
            }
            (_, StorageQueueKind::Downloads, false) => {
                text!(strings, Localizable, "Pause downloads")
            }
            (_, StorageQueueKind::Downloads, true) => {
                text!(strings, Localizable, "Resume downloads")
            }
            (_, StorageQueueKind::Outputs, false) => {
                text!(strings, Localizable, "Pause exports")
            }
            (_, StorageQueueKind::Outputs, true) => {
                text!(strings, Localizable, "Resume exports")
            }
        };
        let id = match queue {
            StorageQueueKind::Uploads => "pause-uploads",
            StorageQueueKind::Downloads => "pause-downloads",
            StorageQueueKind::Outputs => "pause-exports",
        };
        let (icon_size, look) = match placement {
            QueuePausePlacement::Activity => {
                (GpuiThemeIcon::MEDIUM, IconButtonLook::Boxed { small: true })
            }
            QueuePausePlacement::Footer => (GpuiThemeIcon::CHIP, IconButtonLook::Borderless),
        };
        let glyph_width = icon_size.symbol_size();
        let pauses = self.pauses.clone();
        let button = GpuiIconButton {
            control: Control::new(id, label, &self.focus),
            icon: if paused { "play_arrow.svg" } else { "pause.svg" },
            icon_size,
            help: None,
            look,
            theme: self.look.theme.read(cx).theme(),
        }
        .element(
            ButtonAction::Press,
            move |_, cx| pauses.set_paused(queue, !paused, cx),
            cx,
        );
        match placement {
            QueuePausePlacement::Activity => button,
            // The footer's row is as tall as its text and the button as wide as its glyph, as the
            // board draws it. The button's larger target overhangs both.
            QueuePausePlacement::Footer => div()
                .w(glyph_width)
                .h(GpuiThemeTextStyle::BODY.line_height.expect("body line height"))
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .child(button)
                .into_any_element(),
        }
    }
}
