use std::{future::Future, rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{
    BridgeAddDevice, BridgeAddDeviceEnd, BridgeAddDeviceRequest, BridgeAddDeviceStatus, BridgeError,
};
use bae_gpui_bae_kit_store::{PulledValues, ScreenSubscription, SubscriptionEnd, UnansweredCount};
use gpui::{App, Context, Task};

pub trait AddDeviceCalls: Send + Sync + 'static {
    fn add_device(
        self: Arc<Self>,
    ) -> impl Future<Output = Result<BridgeAddDevice, BridgeError>> + Send;
    fn follow_add_device(
        &self,
        id: String,
    ) -> Result<Arc<PulledValues<BridgeAddDeviceStatus>>, BridgeError>;
    fn end_add_device(
        self: Arc<Self>,
        id: String,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send;
    fn decide_add_device(
        self: Arc<Self>,
        request: Arc<BridgeAddDeviceRequest>,
        approve: bool,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send;
}

pub enum AddDevicePhase {
    Closed,
    Starting,
    Started(BridgeAddDevice),
    Failed(BridgeError),
}

#[derive(Debug, PartialEq)]
pub enum AddDeviceFace {
    Code,
    Request { device_name: String, confirmation: String },
    Adding(String),
    Ended(BridgeAddDeviceEnd),
    Forgotten,
}

impl From<&BridgeAddDeviceStatus> for AddDeviceFace {
    fn from(status: &BridgeAddDeviceStatus) -> Self {
        match status {
            BridgeAddDeviceStatus::Waiting { request: None } => Self::Code,
            BridgeAddDeviceStatus::Waiting { request: Some(request) } => {
                let info = request.info();
                Self::Request { device_name: info.device_name, confirmation: info.confirmation }
            }
            BridgeAddDeviceStatus::Approved { device_name } => Self::Adding(device_name.clone()),
            BridgeAddDeviceStatus::Ended { end } => Self::Ended(end.clone()),
            BridgeAddDeviceStatus::Forgotten => Self::Forgotten,
        }
    }
}

pub struct AddDevicePairing<C: AddDeviceCalls> {
    calls: Arc<C>,
    unanswered: UnansweredCount,
    on_end_error: Rc<dyn Fn(BridgeError)>,
    phase: AddDevicePhase,
    attempt: u64,
    status: Option<Result<BridgeAddDeviceStatus, BridgeError>>,
    read: ScreenSubscription,
    decision: Option<Task<()>>,
    decision_error: Option<BridgeError>,
}

impl<C: AddDeviceCalls> AddDevicePairing<C> {
    pub fn new(
        calls: Arc<C>,
        unanswered: UnansweredCount,
        on_end_error: impl Fn(BridgeError) + 'static,
        cx: &Context<Self>,
    ) -> Self {
        cx.on_release(Self::finish).detach();
        Self {
            calls,
            unanswered,
            on_end_error: Rc::new(on_end_error),
            phase: AddDevicePhase::Closed,
            attempt: 0,
            status: None,
            read: ScreenSubscription::default(),
            decision: None,
            decision_error: None,
        }
    }

    pub fn phase(&self) -> &AddDevicePhase {
        &self.phase
    }

    pub fn face(&self) -> Result<AddDeviceFace, &BridgeError> {
        match self.status.as_ref() {
            Some(Ok(status)) => Ok(status.into()),
            Some(Err(error)) => Err(error),
            None => Ok(AddDeviceFace::Code),
        }
    }

    pub fn is_deciding(&self) -> bool {
        self.decision.is_some()
    }

    pub fn decision_error(&self) -> Option<&BridgeError> {
        self.decision_error.as_ref()
    }

    pub fn open(&mut self, cx: &mut Context<Self>) {
        if !matches!(self.phase, AddDevicePhase::Closed) {
            return;
        }
        self.attempt += 1;
        let attempt = self.attempt;
        self.phase = AddDevicePhase::Starting;
        let calls = self.calls.clone();
        let on_end_error = self.on_end_error.clone();
        let mut command = self.unanswered.command();
        cx.spawn(async move |owner, cx| {
            match command.run(calls.clone().add_device()).await {
                Ok(adding) => {
                    let id = adding.id.clone();
                    let accepted = owner.update(cx, |model, cx| {
                        if model.attempt != attempt
                            || !matches!(model.phase, AddDevicePhase::Starting)
                        {
                            return false;
                        }
                        model.follow(adding, cx);
                        true
                    });
                    // The start may commit after the sheet closes. This task still owns that pairing.
                    if !matches!(accepted, Ok(true)) {
                        if let Err(error) = command.run(calls.end_add_device(id)).await {
                            on_end_error(error);
                        }
                    }
                }
                Err(error) => {
                    drop(owner.update(cx, |model, cx| {
                        if model.attempt == attempt
                            && matches!(model.phase, AddDevicePhase::Starting)
                        {
                            model.phase = match error {
                                BridgeError::Cancelled | BridgeError::ShuttingDown => {
                                    AddDevicePhase::Closed
                                }
                                error => AddDevicePhase::Failed(error),
                            };
                            cx.notify();
                        }
                    }));
                }
            }
            drop(command);
        })
        .detach();
        cx.notify();
    }

    fn follow(&mut self, adding: BridgeAddDevice, cx: &mut Context<Self>) {
        let source = self.calls.follow_add_device(adding.id.clone());
        self.phase = AddDevicePhase::Started(adding);
        match source {
            Ok(source) => {
                let on_end_error = self.on_end_error.clone();
                self.read.start(
                    source,
                    &self.unanswered,
                    cx,
                    |model, answer| model.status = Some(answer),
                    move |error| on_end_error(error),
                );
            }
            Err(error) => self.status = Some(Err(error)),
        }
        cx.notify();
    }

    pub fn decide(&mut self, approve: bool, cx: &mut Context<Self>) {
        if self.is_deciding() {
            return;
        }
        let Some(Ok(BridgeAddDeviceStatus::Waiting { request: Some(request) })) = &self.status
        else {
            return;
        };
        self.decision_error = None;
        let decide = self.calls.clone().decide_add_device(request.clone(), approve);
        let mut command = self.unanswered.command();
        self.decision = Some(cx.spawn(async move |owner, cx| {
            let error = match command.run(decide).await {
                Ok(()) | Err(BridgeError::Cancelled | BridgeError::ShuttingDown) => None,
                Err(error) => Some(error),
            };
            drop(owner.update(cx, |model, cx| {
                model.decision = None;
                model.decision_error = error;
                cx.notify();
            }));
            drop(command);
        }));
        cx.notify();
    }

    pub fn close(&mut self, cx: &mut Context<Self>) {
        if !matches!(self.phase, AddDevicePhase::Closed) {
            self.finish(cx);
            cx.notify();
        }
    }

    fn finish(&mut self, cx: &mut App) {
        let read = self.read.stop();
        self.status = None;
        self.decision = None;
        self.decision_error = None;
        if let AddDevicePhase::Started(adding) =
            std::mem::replace(&mut self.phase, AddDevicePhase::Closed)
        {
            self.end(adding.id, read, cx);
        }
    }

    fn end(&self, id: String, read: SubscriptionEnd, cx: &App) {
        let calls = self.calls.clone();
        let on_end_error = self.on_end_error.clone();
        let mut command = self.unanswered.command();
        cx.foreground_executor()
            .spawn(async move {
                let ended = command.run(async {
                    read.wait().await;
                    calls.end_add_device(id).await
                });
                if let Err(error) = ended.await {
                    on_end_error(error);
                }
            })
            .detach();
    }
}
