use std::{future::Future, pin::Pin, rc::Rc, sync::Arc};

use bae_gpui_bae_kit::BridgeError;
use bae_gpui_bae_kit_services::{Downloads, Sync};
use bae_gpui_services::outputs::OutputCalls;

/// What a command the inspector sends answers.
pub type CommandCall = Pin<Box<dyn Future<Output = Result<(), BridgeError>>>>;

/// A command about one release.
pub type ReleaseCommand = Rc<dyn Fn(String) -> CommandCall>;

/// The commands the inspector's transfer rows send core.
#[derive(Clone)]
pub struct StorageInspectorCommands {
    pub cancel_download: ReleaseCommand,
    pub retry_download: ReleaseCommand,
    pub cancel_output: ReleaseCommand,
    pub cancel_release_transition: ReleaseCommand,
    pub retry_outbox: Rc<dyn Fn() -> CommandCall>,
}

impl StorageInspectorCommands {
    pub fn new(
        sync: Arc<impl Sync>,
        downloads: Arc<impl Downloads>,
        outputs: Arc<impl OutputCalls>,
    ) -> Self {
        let (cancel_download, retry_download) = (downloads.clone(), downloads);
        let (cancel_transition, retry_outbox) = (sync.clone(), sync);
        Self {
            cancel_download: Rc::new(move |id| {
                Box::pin(cancel_download.clone().cancel_download(id))
            }),
            retry_download: Rc::new(move |id| Box::pin(retry_download.clone().retry_download(id))),
            cancel_output: Rc::new(move |id| Box::pin(outputs.clone().cancel_output(id))),
            cancel_release_transition: Rc::new(move |id| {
                Box::pin(cancel_transition.clone().cancel_release_transition(id))
            }),
            retry_outbox: Rc::new(move || Box::pin(retry_outbox.clone().retry_outbox())),
        }
    }
}
