use bae_gpui_bae_kit::{BridgeSubsonicStatus, BridgeSubsonicView};
use gpui::Context;

/// What the Subsonic server is doing, as core last said: off, running at which addresses, or not
/// running and why. The value subscription alone writes it.
pub struct SubsonicStore {
    view: BridgeSubsonicView,
}

/// Before core's first word, the server is taken to be off.
impl Default for SubsonicStore {
    fn default() -> Self {
        Self {
            view: BridgeSubsonicView {
                status: BridgeSubsonicStatus::Off,
                networks: Vec::new(),
                password_saved: false,
            },
        }
    }
}

impl SubsonicStore {
    pub fn view(&self) -> &BridgeSubsonicView {
        &self.view
    }

    pub fn apply(&mut self, view: BridgeSubsonicView, cx: &mut Context<Self>) {
        if self.view != view {
            self.view = view;
            cx.notify();
        }
    }
}
