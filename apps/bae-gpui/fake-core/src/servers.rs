use std::sync::Mutex;

use bae_gpui_bae_kit::{BridgeError, BridgeServerStatus, BridgeSubsonicStatus, BridgeSubsonicView};

use crate::session_read::SessionRead;

/// What the library's two servers say, which each session's reads answer.
pub struct FakeServers {
    pub(crate) mcp_status: Mutex<SessionRead<BridgeServerStatus>>,
    pub(crate) subsonic: Mutex<SessionRead<BridgeSubsonicView>>,
    pub(crate) password_answer: Mutex<Option<BridgeSubsonicView>>,
}

impl Default for FakeServers {
    /// Both servers off, with no password saved.
    fn default() -> Self {
        Self {
            mcp_status: Mutex::new(SessionRead::new(Ok(BridgeServerStatus::Disabled))),
            subsonic: Mutex::new(SessionRead::new(Ok(BridgeSubsonicView {
                status: BridgeSubsonicStatus::Off,
                networks: Vec::new(),
                password_saved: false,
            }))),
            password_answer: Mutex::default(),
        }
    }
}

impl FakeServers {
    pub fn publish_mcp_status(&self, status: BridgeServerStatus) {
        self.mcp_status.lock().unwrap().publish(status);
    }

    /// What the next read of the status answers, as when what failed works again.
    pub fn set_mcp_status(&self, status: BridgeServerStatus) {
        self.mcp_status.lock().unwrap().answer_next(Ok(status));
    }

    pub fn fail_mcp_status(&self, error: BridgeError) {
        self.mcp_status.lock().unwrap().deliver(Err(error));
    }

    pub fn publish_subsonic(&self, view: BridgeSubsonicView) {
        self.subsonic.lock().unwrap().publish(view);
    }

    /// What the server says once the next password is saved.
    pub fn answer_subsonic_password(&self, view: BridgeSubsonicView) {
        *self.password_answer.lock().unwrap() = Some(view);
    }
}
