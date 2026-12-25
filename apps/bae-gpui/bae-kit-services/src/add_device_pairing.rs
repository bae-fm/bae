use std::{future::Future, sync::Arc};

use bae_gpui_bae_kit::{
    BridgeAddDevice, BridgeAddDeviceEnd, BridgeAddDeviceRequest, BridgeAddDeviceStatus, BridgeError,
};
use bae_gpui_bae_kit_store::UnansweredCount;
use gpui::{App, AppContext, Context, Entity, Task};

use crate::{playback_store::write, MembershipReads, MembershipStore};

pub trait AddDeviceCalls: Send + Sync + 'static {
    fn add_device(
        self: Arc<Self>,
    ) -> impl Future<Output = Result<BridgeAddDevice, BridgeError>> + Send;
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

/// Adding another of the person's devices, from Add device to its close: the pairing it starts,
/// that pairing's status, which `store` reads, and the decision on a new device's request. Each
/// sheet of Add device has one of its own. Closing it, however it closes, ends the pairing.
pub struct AddDevicePairing<C: AddDeviceCalls, R: MembershipReads + 'static> {
    calls: Arc<C>,
    store: Entity<MembershipStore<R>>,
    unanswered: UnansweredCount,
    phase: AddDevicePhase,
    attempt: u64,
    /// Where the pairing is, none until it reports.
    status: Option<BridgeAddDeviceStatus>,
    /// What Add device shows of `status`. It changes only when what a view shows does.
    face: Entity<AddDeviceFace>,
    /// Why the last answer of the read of `status` was a failure, until that read answers again.
    read_error: Entity<Option<BridgeError>>,
    decision: Option<Task<()>>,
    decision_error: Option<BridgeError>,
}

impl<C: AddDeviceCalls, R: MembershipReads + 'static> AddDevicePairing<C, R> {
    pub fn new(
        calls: Arc<C>,
        store: Entity<MembershipStore<R>>,
        unanswered: UnansweredCount,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.on_release(Self::finish).detach();
        Self {
            calls,
            store,
            unanswered,
            phase: AddDevicePhase::Closed,
            attempt: 0,
            status: None,
            face: cx.new(|_| AddDeviceFace::Code),
            read_error: cx.new(|_| None),
            decision: None,
            decision_error: None,
        }
    }

    pub fn phase(&self) -> &AddDevicePhase {
        &self.phase
    }

    /// What Add device shows of the pairing: its code until the pairing has started and reports.
    pub fn face<'a>(&self, cx: &'a App) -> &'a AddDeviceFace {
        match self.phase {
            AddDevicePhase::Started(_) => self.face.read(cx),
            _ => &AddDeviceFace::Code,
        }
    }

    /// Why the status of this pairing couldn't be read, until its read answers again.
    pub fn read_error<'a>(&self, cx: &'a App) -> Option<&'a BridgeError> {
        match self.phase {
            AddDevicePhase::Started(_) => self.read_error.read(cx).as_ref(),
            _ => None,
        }
    }

    /// What a view observes to draw again when `face` changes.
    pub fn face_shown(&self) -> &Entity<AddDeviceFace> {
        &self.face
    }

    /// What a view observes to draw again when `read_error` changes.
    pub fn read_error_shown(&self) -> &Entity<Option<BridgeError>> {
        &self.read_error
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
        let store = self.store.clone();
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
                        store.update(cx, |store, cx| {
                            store.end_add_device(&id, calls.end_add_device(id.clone()), cx)
                        });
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
        let id = adding.id.clone();
        self.phase = AddDevicePhase::Started(adding);
        self.status = None;
        write(&self.face, AddDeviceFace::Code, cx);
        write(&self.read_error, None, cx);
        let pairing = cx.weak_entity();
        let heard = move |answer: Result<BridgeAddDeviceStatus, BridgeError>, cx: &mut App| {
            // A released pairing has ended its read.
            drop(pairing.update(cx, |pairing, cx| pairing.hear(answer, cx)));
        };
        if let Err(error) =
            self.store.update(cx, |store, cx| store.follow_add_device(id, heard, cx))
        {
            self.hear(Err(error), cx);
        }
        cx.notify();
    }

    fn hear(&mut self, answer: Result<BridgeAddDeviceStatus, BridgeError>, cx: &mut Context<Self>) {
        match answer {
            Ok(status) => {
                write(&self.read_error, None, cx);
                write(&self.face, AddDeviceFace::from(&status), cx);
                self.status = Some(status);
            }
            // A cancelled read shows nothing.
            Err(BridgeError::Cancelled | BridgeError::ShuttingDown) => {}
            Err(error) => write(&self.read_error, Some(error), cx),
        }
    }

    pub fn decide(&mut self, approve: bool, cx: &mut Context<Self>) {
        if self.is_deciding() {
            return;
        }
        // A closed pairing keeps what it showed last.
        if !matches!(self.phase, AddDevicePhase::Started(_)) {
            return;
        }
        let Some(BridgeAddDeviceStatus::Waiting { request: Some(request) }) = &self.status else {
            return;
        };
        let decide = self.calls.clone().decide_add_device(request.clone(), approve);
        self.decision_error = None;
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
        self.decision = None;
        self.decision_error = None;
        if let AddDevicePhase::Started(adding) =
            std::mem::replace(&mut self.phase, AddDevicePhase::Closed)
        {
            let end = self.calls.clone().end_add_device(adding.id.clone());
            self.store.update(cx, |store, cx| store.end_add_device(&adding.id, end, cx));
        }
    }
}
