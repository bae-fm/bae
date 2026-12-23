use std::{future::Future, sync::Arc};

use async_channel::Sender;
use bae_bridge_playback::{
    AirPlayCodePromptCallback, BridgeAirPlayCodeAnswer, BridgeAirPlayCodeRequest,
    BridgeCastReceiver,
};
use bae_gpui_bae_kit::BridgeError;
use bae_gpui_bae_kit_store::{await_answer, UnansweredCount};
use gpui::{Context, Task};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CastAttempt(u64);

pub struct CastConnection {
    pub receiver: BridgeCastReceiver,
    pub owner_deciding: bool,
}

pub struct CastFailure {
    pub receiver: BridgeCastReceiver,
    pub error: BridgeError,
}

pub struct CastCodeSheet<'a> {
    pub attempt: CastAttempt,
    pub receiver: &'a BridgeCastReceiver,
    pub request: BridgeAirPlayCodeRequest,
    pub pairing: bool,
}

struct Code {
    request: BridgeAirPlayCodeRequest,
    id: Arc<()>,
    answer: Option<Sender<BridgeAirPlayCodeAnswer>>,
}

struct Casting {
    id: CastAttempt,
    connection: CastConnection,
    code: Option<Code>,
    _command: Task<()>,
    _prompts: Task<()>,
}

/// Connects on behalf of the library, including when the view that asked closes.
pub struct CastStore {
    /// Where each cast counts.
    unanswered: UnansweredCount,
    next: u64,
    casting: Option<Casting>,
    started: Option<CastAttempt>,
    failure: Option<CastFailure>,
}

impl CastStore {
    pub fn new(unanswered: UnansweredCount) -> Self {
        Self { unanswered, next: 0, casting: None, started: None, failure: None }
    }

    pub fn start<F: Future<Output = Result<(), BridgeError>> + 'static>(
        &mut self,
        receiver: BridgeCastReceiver,
        start: impl FnOnce(String, Box<dyn AirPlayCodePromptCallback>) -> F,
        cx: &mut Context<Self>,
    ) -> CastAttempt {
        self.casting = None;
        self.failure = None;
        self.started = None;
        self.next += 1;
        let id = CastAttempt(self.next);
        let (send, events) = async_channel::unbounded();
        let request = start(receiver.id.clone(), Box::new(Prompt { send }));
        let mut cast = self.unanswered.command();
        let command = cx.spawn(async move |store, app| {
            let outcome = cast.run(request).await;
            drop(store.update(app, |store, cx| store.finish(id, outcome, cx)));
            drop(cast);
        });
        let prompts = cx.spawn(async move |store, app| {
            while let Ok(event) = events.recv().await {
                if store.update(app, |store, cx| store.prompt(id, event, cx)).is_err() {
                    break;
                }
            }
        });
        self.casting = Some(Casting {
            id,
            connection: CastConnection { receiver, owner_deciding: false },
            code: None,
            _command: command,
            _prompts: prompts,
        });
        cx.notify();
        id
    }

    pub fn connection(&self) -> Option<&CastConnection> {
        Some(&self.casting.as_ref()?.connection)
    }

    pub fn did_start(&self, attempt: CastAttempt) -> bool {
        self.started == Some(attempt)
    }

    pub fn failure(&self) -> Option<&CastFailure> {
        self.failure.as_ref()
    }

    pub fn dismiss_failure(&mut self, cx: &mut Context<Self>) {
        if self.failure.take().is_some() {
            cx.notify();
        }
    }

    pub fn code_sheet(&self) -> Option<CastCodeSheet<'_>> {
        let casting = self.casting.as_ref()?;
        let code = casting.code.as_ref()?;
        Some(CastCodeSheet {
            attempt: casting.id,
            receiver: &casting.connection.receiver,
            request: code.request,
            pairing: code.answer.is_none(),
        })
    }

    pub fn pair(&mut self, attempt: CastAttempt, code: String, cx: &mut Context<Self>) {
        let Some(casting) = self.casting.as_mut().filter(|casting| casting.id == attempt) else {
            return;
        };
        if let Some(answer) = casting.code.as_mut().and_then(|request| request.answer.take()) {
            if answer.try_send(BridgeAirPlayCodeAnswer::Entered { code }).is_err() {
                casting.code = None;
            }
            cx.notify();
        }
    }

    pub fn cancel(&mut self, attempt: CastAttempt, cx: &mut Context<Self>) {
        if self.casting.as_ref().is_some_and(|casting| casting.id == attempt) {
            self.casting = None;
            cx.notify();
        }
    }

    pub fn close(&mut self, cx: &mut Context<Self>) {
        self.casting = None;
        self.started = None;
        self.failure = None;
        cx.notify();
    }

    fn prompt(&mut self, attempt: CastAttempt, event: PromptEvent, cx: &mut Context<Self>) {
        let Some(casting) = self.casting.as_mut().filter(|casting| casting.id == attempt) else {
            return;
        };
        match event {
            PromptEvent::Ask(code) => casting.code = Some(code),
            PromptEvent::Withdrawn(id) => {
                if !casting.code.as_ref().is_some_and(|code| Arc::ptr_eq(&code.id, &id)) {
                    return;
                }
                casting.code = None;
            }
            PromptEvent::OwnerDeciding(deciding) => {
                if casting.connection.owner_deciding == deciding {
                    return;
                }
                casting.connection.owner_deciding = deciding;
            }
        }
        cx.notify();
    }

    fn finish(
        &mut self,
        attempt: CastAttempt,
        outcome: Result<(), BridgeError>,
        cx: &mut Context<Self>,
    ) {
        if !self.casting.as_ref().is_some_and(|casting| casting.id == attempt) {
            return;
        }
        let casting = self.casting.take().expect("the current cast is finishing");
        match outcome {
            Ok(()) => self.started = Some(attempt),
            Err(BridgeError::Cancelled | BridgeError::ShuttingDown) => {}
            Err(error) => {
                self.failure = Some(CastFailure { receiver: casting.connection.receiver, error });
            }
        }
        cx.notify();
    }
}

enum PromptEvent {
    Ask(Code),
    Withdrawn(Arc<()>),
    OwnerDeciding(bool),
}

struct Prompt {
    send: Sender<PromptEvent>,
}

#[async_trait::async_trait]
impl AirPlayCodePromptCallback for Prompt {
    async fn code(&self, request: BridgeAirPlayCodeRequest) -> BridgeAirPlayCodeAnswer {
        let (send, receive) = async_channel::bounded(1);
        let id = Arc::new(());
        let ask = Code { request, id: id.clone(), answer: Some(send) };
        if self.send.try_send(PromptEvent::Ask(ask)).is_err() {
            return BridgeAirPlayCodeAnswer::Cancelled;
        }
        let mut waiting = WithdrawOnDrop { send: &self.send, id: Some(id) };
        // The person answers, which the cast's command waits for.
        let answer =
            await_answer(receive.recv()).await.unwrap_or(BridgeAirPlayCodeAnswer::Cancelled);
        waiting.id = None;
        answer
    }

    async fn owner_deciding(&self, deciding: bool) {
        drop(self.send.try_send(PromptEvent::OwnerDeciding(deciding)));
    }
}

struct WithdrawOnDrop<'a> {
    send: &'a Sender<PromptEvent>,
    id: Option<Arc<()>>,
}

impl Drop for WithdrawOnDrop<'_> {
    fn drop(&mut self) {
        if let Some(id) = self.id.take() {
            drop(self.send.try_send(PromptEvent::Withdrawn(id)));
        }
    }
}
