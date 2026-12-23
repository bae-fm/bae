use std::{future::Future, sync::Arc};

use bae_gpui_bae_kit::{BridgeError, BridgeHost, BridgeLibrarySetup, BugReporter, OpenedLibrary};
use bae_gpui_bae_kit_store::UnansweredCount;
use gpui::{Context, Task};

use crate::{LibraryRemovalHost, LibrarySetupSteps, PreparedLibrary};

pub trait LibrarySetup: LibraryRemovalHost {
    type Prepared: PreparedLibrary<Handle = Self::Handle>;

    fn create_library(
        self: Arc<Self>,
        creator: String,
        device_name: String,
        setup: Arc<Self::Setup>,
    ) -> impl Future<Output = Result<Arc<Self::Prepared>, BridgeError>> + Send;
}

impl LibrarySetup for BridgeHost {
    type Prepared = OpenedLibrary;

    async fn create_library(
        self: Arc<Self>,
        creator: String,
        device_name: String,
        setup: Arc<BridgeLibrarySetup>,
    ) -> Result<Arc<Self::Prepared>, BridgeError> {
        BridgeHost::create_library(self, None, creator, device_name, setup).await
    }
}

enum CreateState<P> {
    Editing,
    Creating { progress: LibrarySetupSteps, _task: Task<()> },
    Failed(BridgeError),
    Created(Option<Arc<P>>),
}

pub struct CreateLibraryForm<P: PreparedLibrary> {
    name: String,
    state: CreateState<P>,
}

impl<P: PreparedLibrary> Default for CreateLibraryForm<P> {
    fn default() -> Self {
        Self { name: String::new(), state: CreateState::Editing }
    }
}

impl<P: PreparedLibrary> CreateLibraryForm<P> {
    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn set_name(&mut self, name: String, cx: &mut Context<Self>) {
        if matches!(self.state, CreateState::Editing | CreateState::Failed(_)) && self.name != name
        {
            self.name = name;
            self.state = CreateState::Editing;
            cx.notify();
        }
    }

    pub fn can_create(&self) -> bool {
        matches!(self.state, CreateState::Editing | CreateState::Failed(_))
            && !self.name.trim().is_empty()
    }

    pub fn progress(&self) -> Option<&LibrarySetupSteps> {
        match &self.state {
            CreateState::Creating { progress, .. } => Some(progress),
            _ => None,
        }
    }

    pub fn error(&self) -> Option<&BridgeError> {
        match &self.state {
            CreateState::Failed(error) => Some(error),
            _ => None,
        }
    }

    pub fn create(
        &mut self,
        host: Arc<impl LibrarySetup<Prepared = P>>,
        device_name: String,
        reporter: Arc<dyn BugReporter>,
        unanswered: &UnansweredCount,
        on_feed_error: impl Fn(BridgeError) + 'static,
        cx: &mut Context<Self>,
    ) {
        if !self.can_create() {
            return;
        }
        let creator = self.name.trim().to_owned();
        let setup = host.clone().setup();
        let progress = LibrarySetupSteps::new(
            setup.as_ref(),
            reporter,
            move |error, _| on_feed_error(error),
            cx,
        );
        let mut command = unanswered.command();
        let task = cx.spawn(async move |form, cx| {
            let answer = command.run(host.create_library(creator, device_name, setup)).await;
            drop(form.update(cx, |form, cx| {
                form.state = match answer {
                    Ok(prepared) => CreateState::Created(Some(prepared)),
                    Err(BridgeError::Cancelled | BridgeError::ShuttingDown) => CreateState::Editing,
                    Err(error) => CreateState::Failed(error),
                };
                cx.notify();
            }));
            drop(command);
        });
        self.state = CreateState::Creating { progress, _task: task };
        cx.notify();
    }

    pub fn take_prepared(&mut self) -> Option<Arc<P>> {
        match &mut self.state {
            CreateState::Created(prepared) => prepared.take(),
            _ => None,
        }
    }

    pub fn cancel(&mut self, cx: &mut Context<Self>) {
        self.state = CreateState::Editing;
        cx.notify();
    }
}
