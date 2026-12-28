use std::{future::Future, sync::Arc};

use bae_gpui_bae_kit::unless_released::UpdateUnlessReleased;
use bae_gpui_bae_kit::{BridgeError, BridgeRestoreCodeShare, CancellableTaskSlot};
use bae_gpui_bae_kit_store::UnansweredCount;
use gpui::Context;

pub trait RestoreCodeCalls: Send + Sync + 'static {
    fn generate_restore_code(
        self: Arc<Self>,
    ) -> impl Future<Output = Result<BridgeRestoreCodeShare, BridgeError>> + Send;
}

pub enum RestoreCodeState {
    Closed,
    Loading,
    Masked(BridgeRestoreCodeShare),
    Shown(BridgeRestoreCodeShare),
    Failed(BridgeError),
}

pub struct RestoreCodeReveal {
    state: RestoreCodeState,
    generation: CancellableTaskSlot,
}

impl Default for RestoreCodeReveal {
    fn default() -> Self {
        Self { state: RestoreCodeState::Closed, generation: CancellableTaskSlot::default() }
    }
}

impl RestoreCodeReveal {
    pub fn state(&self) -> &RestoreCodeState {
        &self.state
    }

    pub fn open(
        &mut self,
        calls: Arc<impl RestoreCodeCalls>,
        unanswered: &UnansweredCount,
        cx: &mut Context<Self>,
    ) {
        self.state = RestoreCodeState::Loading;
        self.generation.replace(|| {
            let mut command = unanswered.command();
            cx.spawn(async move |owner, cx| {
                let state = match command.run(calls.generate_restore_code()).await {
                    Ok(share) => RestoreCodeState::Masked(share),
                    Err(BridgeError::Cancelled | BridgeError::ShuttingDown) => {
                        RestoreCodeState::Closed
                    }
                    Err(error) => RestoreCodeState::Failed(error),
                };
                owner.update_unless_released(cx, |model, cx| {
                    model.state = state;
                    cx.notify();
                });
                drop(command);
            })
        });
        cx.notify();
    }

    /// [`Self::open`], unless the code is made or being made.
    pub fn ensure_open(
        &mut self,
        calls: Arc<impl RestoreCodeCalls>,
        unanswered: &UnansweredCount,
        cx: &mut Context<Self>,
    ) {
        if matches!(self.state, RestoreCodeState::Closed | RestoreCodeState::Failed(_)) {
            self.open(calls, unanswered, cx);
        }
    }

    pub fn show(&mut self, cx: &mut Context<Self>) {
        if let RestoreCodeState::Masked(share) = &self.state {
            self.state = RestoreCodeState::Shown(share.clone());
            cx.notify();
        }
    }

    pub fn hide(&mut self, cx: &mut Context<Self>) {
        if let RestoreCodeState::Shown(share) = &self.state {
            self.state = RestoreCodeState::Masked(share.clone());
            cx.notify();
        }
    }

    pub fn close(&mut self, cx: &mut Context<Self>) {
        self.generation.cancel();
        self.state = RestoreCodeState::Closed;
        cx.notify();
    }
}
