//! What the open library does when the app comes to the front, and what it says
//! of the local network, for a library that another computer keeps.

use bae_own_computer::LocalNetwork;

use super::*;

impl LibraryManager {
    /// Follow `network` until the library closes: each time the app comes to
    /// the front coven tries the computer that keeps the library again at
    /// once, the download queue tries the pins that wait for an original on
    /// that computer, and the sync status says whether the system refuses bae
    /// the local network. Call once after construction, with a tokio runtime available.
    pub(crate) fn follow_local_network(&self, network: &LocalNetwork) -> Result<(), LibraryError> {
        let mut front = network.front();
        let store = self.store.clone();
        let transfers = self.transfers.clone();
        let diagnostics = self.diagnostics.clone();
        self.spawn_supervised_task(
            "follow the app coming to the front",
            async move {
                loop {
                    front.next().await;
                    store.computer_needed();
                    if let Err(error) = transfers.try_waiting_pins().await {
                        diagnostics
                            .report_failure("try the pins that wait for an original", &error);
                    }
                }
            },
            |_| {},
        )?;
        let mut refusal = network.refusal();
        let sync_status = self.sync_status.clone();
        let diagnostics = self.diagnostics.clone();
        self.spawn_supervised_task(
            "follow whether the local network is refused",
            async move {
                // None once the process has dropped its local network.
                while let Some(refused) = refusal.next().await {
                    if let Err(error) = sync_status.record_local_network_refused(refused).await {
                        diagnostics
                            .report_failure("record whether the local network is refused", &error);
                    }
                }
            },
            |_| {},
        )
    }
}
