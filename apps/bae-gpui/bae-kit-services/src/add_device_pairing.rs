use std::{future::Future, sync::Arc};

use bae_gpui_bae_kit::unless_released::UpdateUnlessReleased;
use bae_gpui_bae_kit::{
    BridgeAddDevice, BridgeAddDeviceEnd, BridgeAddDeviceRequest, BridgeAddDeviceStatus, BridgeError,
};
use bae_gpui_bae_kit_store::UnansweredCount;
use gpui::{App, Context, Entity, EventEmitter, Task};

use crate::{MembershipReads, MembershipStore};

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
    Started(StartedPairing),
    Failed(BridgeError),
}

/// A pairing that core started, with its status and the person's answer to a new device's request.
pub struct StartedPairing {
    /// The pairing's id and its code, as core made them.
    pub adding: BridgeAddDevice,
    /// Where the pairing is, none until it reports.
    status: Option<BridgeAddDeviceStatus>,
    /// What Add device shows of `status`.
    face: AddDeviceFace,
    /// Why the last answer of the read of `status` was a failure, until that read answers again.
    read_error: Option<BridgeError>,
    decision: Decision,
}

/// Where the person's answer to a new device's request stands.
enum Decision {
    /// No answer runs, and the last one went through or none was given.
    Idle,
    /// Add or Decline runs; closing Add device drops its task.
    Running { _answer: Task<()> },
    /// The last answer failed, for this reason.
    Failed(BridgeError),
}

/// What Add device shows of a started pairing has changed: its face, or why its status couldn't be
/// read. A status that changes neither sends none.
pub struct AddDeviceFaceChanged;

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
}

impl<C: AddDeviceCalls, R: MembershipReads + 'static> EventEmitter<AddDeviceFaceChanged>
    for AddDevicePairing<C, R>
{
}

impl<C: AddDeviceCalls, R: MembershipReads + 'static> AddDevicePairing<C, R> {
    pub fn new(
        calls: Arc<C>,
        store: Entity<MembershipStore<R>>,
        unanswered: UnansweredCount,
        cx: &Context<Self>,
    ) -> Self {
        cx.on_release(Self::finish).detach();
        Self { calls, store, unanswered, phase: AddDevicePhase::Closed, attempt: 0 }
    }

    pub fn phase(&self) -> &AddDevicePhase {
        &self.phase
    }

    /// The pairing, while it is started.
    fn started(&self) -> Option<&StartedPairing> {
        match &self.phase {
            AddDevicePhase::Started(started) => Some(started),
            _ => None,
        }
    }

    /// What Add device shows of the pairing: its code until the pairing has started and reports.
    pub fn face(&self) -> &AddDeviceFace {
        self.started().map_or(&AddDeviceFace::Code, |started| &started.face)
    }

    /// Why the status of this pairing couldn't be read, until its read answers again.
    pub fn read_error(&self) -> Option<&BridgeError> {
        self.started()?.read_error.as_ref()
    }

    pub fn is_deciding(&self) -> bool {
        matches!(self.started(), Some(StartedPairing { decision: Decision::Running { .. }, .. }))
    }

    pub fn decision_error(&self) -> Option<&BridgeError> {
        match &self.started()?.decision {
            Decision::Failed(error) => Some(error),
            _ => None,
        }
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
                    owner.update_unless_released(cx, |model, cx| {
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
                    });
                }
            }
            drop(command);
        })
        .detach();
        cx.notify();
    }

    fn follow(&mut self, adding: BridgeAddDevice, cx: &mut Context<Self>) {
        let id = adding.id.clone();
        self.phase = AddDevicePhase::Started(StartedPairing {
            adding,
            status: None,
            face: AddDeviceFace::Code,
            read_error: None,
            decision: Decision::Idle,
        });
        let pairing = cx.weak_entity();
        let heard = move |answer: Result<BridgeAddDeviceStatus, BridgeError>, cx: &mut App| {
            // A released pairing has ended its read.
            pairing.update_unless_released(cx, |pairing, cx| pairing.hear(answer, cx));
        };
        if let Err(error) =
            self.store.update(cx, |store, cx| store.follow_add_device(id, heard, cx))
        {
            self.hear(Err(error), cx);
        }
        cx.notify();
    }

    fn hear(&mut self, answer: Result<BridgeAddDeviceStatus, BridgeError>, cx: &mut Context<Self>) {
        // A status that arrives after the close reaches no view.
        let AddDevicePhase::Started(started) = &mut self.phase else {
            return;
        };
        let changed = match answer {
            Ok(status) => {
                let face = AddDeviceFace::from(&status);
                let changed = face != started.face || started.read_error.is_some();
                started.face = face;
                started.read_error = None;
                started.status = Some(status);
                changed
            }
            // A cancelled read shows nothing.
            Err(BridgeError::Cancelled | BridgeError::ShuttingDown) => false,
            Err(error) => {
                let changed = started.read_error.as_ref() != Some(&error);
                started.read_error = Some(error);
                changed
            }
        };
        if changed {
            cx.emit(AddDeviceFaceChanged);
            cx.notify();
        }
    }

    pub fn decide(&mut self, approve: bool, cx: &mut Context<Self>) {
        // A pairing that has not started, or has closed, has no request.
        let AddDevicePhase::Started(started) = &mut self.phase else {
            return;
        };
        if matches!(started.decision, Decision::Running { .. }) {
            return;
        }
        let Some(BridgeAddDeviceStatus::Waiting { request: Some(request) }) = &started.status
        else {
            return;
        };
        let decide = self.calls.clone().decide_add_device(request.clone(), approve);
        let mut command = self.unanswered.command();
        let answer = cx.spawn(async move |owner, cx| {
            let decision = match command.run(decide).await {
                Ok(()) | Err(BridgeError::Cancelled | BridgeError::ShuttingDown) => Decision::Idle,
                Err(error) => Decision::Failed(error),
            };
            owner.update_unless_released(cx, |model, cx| {
                // Closing Add device drops this task, so the pairing that asked is still started.
                if let AddDevicePhase::Started(started) = &mut model.phase {
                    started.decision = decision;
                    cx.notify();
                }
            });
            drop(command);
        });
        started.decision = Decision::Running { _answer: answer };
        cx.notify();
    }

    pub fn close(&mut self, cx: &mut Context<Self>) {
        if !matches!(self.phase, AddDevicePhase::Closed) {
            self.finish(cx);
            cx.notify();
        }
    }

    fn finish(&mut self, cx: &mut App) {
        if let AddDevicePhase::Started(started) =
            std::mem::replace(&mut self.phase, AddDevicePhase::Closed)
        {
            let id = &started.adding.id;
            let end = self.calls.clone().end_add_device(id.clone());
            self.store.update(cx, |store, cx| store.end_add_device(id, end, cx));
        }
    }
}
