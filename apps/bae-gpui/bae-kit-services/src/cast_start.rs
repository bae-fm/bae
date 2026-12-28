use std::{
    cell::Cell,
    future::{poll_fn, Future},
    pin::Pin,
    rc::Rc,
    sync::Arc,
};

use async_channel::Sender;
use bae_bridge_playback::{
    AirPlayCodePromptCallback, BridgeAirPlayCodeAnswer, BridgeAirPlayCodeRequest,
    BridgeCastReceiver,
};
use bae_bridge_shared::bridge_error_category_airplay_refusal;
use bae_gpui_bae_kit::unless_released::UpdateUnlessReleased;
use bae_gpui_bae_kit::{BridgeError, BridgeErrorCategory};
use bae_gpui_bae_kit_store::{await_answer, PendingAnswer, UnansweredCount};
use gpui::{App, Context, Task};

use crate::Cast;

/// One call to [`CastStart::cast`]. [`CastStart::did_start`] is true of it once that start
/// connects.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Attempt(u64);

/// A cast while it connects: its receiver, and whether the receiver holds it while its owner
/// decides whether to accept bae, which core says once the receiver has held bae's request for five
/// seconds, and again once it answers.
pub struct Connecting {
    pub receiver: BridgeCastReceiver,
    pub owner_deciding: bool,
}

/// What the open sheet asks: the receiver, core's request, and whether the person's code is out, so
/// the sheet shows Pairing… until core asks again or the cast ends. One cast's sheet keeps its
/// identity across its requests, so it stays open between a wrong code and the next.
pub struct CodeSheet<'a> {
    pub id: Attempt,
    pub receiver: &'a BridgeCastReceiver,
    pub request: BridgeAirPlayCodeRequest,
    pub pairing: bool,
}

/// A receiver's refusal of a cast: the receiver's name, which the alert's title names, and core's
/// diagnostic, whose category words its line.
pub struct Refusal {
    pub receiver: String,
    pub category: BridgeErrorCategory,
    pub detail: String,
}

struct Code {
    request: BridgeAirPlayCodeRequest,
    id: Arc<()>,
    answer: Option<Sender<BridgeAirPlayCodeAnswer>>,
}

struct Casting {
    id: Attempt,
    connecting: Connecting,
    code: Option<Code>,
    /// Counts the person's last press in the sheet until `_command` next runs, or is dropped: the
    /// cast's command doesn't count while it waits for the person, so without this a test's settle
    /// could end before the press does anything.
    press: Rc<Cell<Option<PendingAnswer>>>,
    _command: Task<()>,
    _prompts: Task<()>,
}

type CastTo = dyn Fn(
    String,
    Box<dyn AirPlayCodePromptCallback>,
) -> Pin<Box<dyn Future<Output = Result<(), BridgeError>>>>;

type Report = dyn Fn(BridgeError, &mut App);

/// Where the cast the person started last is.
enum LastCast {
    /// There is none to show: the person started none, or the last one was called off, failed with
    /// an error that went to `report`, or had its refusal dismissed.
    Idle,
    Connecting(Casting),
    Started(Attempt),
    Refused(Refusal),
}

/// The cast the person started last, while it connects. There is one for the app, not one per place
/// that lists receivers: the picker and the Casting settings page show the same start, and closing
/// the one that began it leaves it connecting. A newer start calls off the one before it.
///
/// An AirPlay receiver that wants a PIN or a password asks the person through `code_sheet`. A
/// receiver that refuses the cast says why as `refusal`; any other failed start says why through
/// `report`.
pub struct CastStart {
    cast_to: Box<CastTo>,
    /// Where each start counts.
    unanswered: UnansweredCount,
    report: Box<Report>,
    attempts: u64,
    last: LastCast,
}

impl CastStart {
    /// Starts go through `cast`. Why one failed goes to `report`, the app's place for errors. A
    /// cast that core called off reports nothing.
    pub fn new(
        cast: Arc<impl Cast>,
        unanswered: UnansweredCount,
        report: impl Fn(BridgeError, &mut App) + 'static,
    ) -> Self {
        Self {
            cast_to: Box::new(move |device_id, prompt| {
                Box::pin(cast.clone().cast_to(device_id, prompt))
            }),
            unanswered,
            report: Box::new(report),
            attempts: 0,
            last: LastCast::Idle,
        }
    }

    /// The cast connecting, while one is.
    pub fn connecting(&self) -> Option<&Connecting> {
        Some(&self.casting()?.connecting)
    }

    /// Whether `attempt`, what a place was given when it asked, is the start that connected. A place
    /// that asked nothing, or asked an earlier start that a later one replaced, gets false.
    pub fn did_start(&self, attempt: Option<Attempt>) -> bool {
        matches!(self.last, LastCast::Started(started) if attempt == Some(started))
    }

    /// Why the receiver of the last start refused it, until the person dismisses it or casts again.
    pub fn refusal(&self) -> Option<&Refusal> {
        let LastCast::Refused(refusal) = &self.last else { return None };
        Some(refusal)
    }

    /// The sheet that asks for the code the receiver of the cast connecting wants, while it is open.
    pub fn code_sheet(&self) -> Option<CodeSheet<'_>> {
        let casting = self.casting()?;
        let code = casting.code.as_ref()?;
        Some(CodeSheet {
            id: casting.id,
            receiver: &casting.connecting.receiver,
            request: code.request,
            pairing: code.answer.is_none(),
        })
    }

    /// Switch playback to `receiver`, calling off the start an earlier call began.
    pub fn cast(&mut self, receiver: BridgeCastReceiver, cx: &mut Context<Self>) -> Attempt {
        self.last = LastCast::Idle;
        self.attempts += 1;
        let id = Attempt(self.attempts);
        let (send, events) = async_channel::unbounded();
        let mut request = (self.cast_to)(receiver.id.clone(), Box::new(Prompt { send }));
        let press = Rc::new(Cell::new(None));
        let pressed = press.clone();
        let request = poll_fn(move |cx| {
            drop(pressed.take());
            request.as_mut().poll(cx)
        });
        let mut cast = self.unanswered.command();
        let command = cx.spawn(async move |start, app| {
            let outcome = cast.run(request).await;
            start.update_unless_released(app, |start, cx| start.end(id, outcome, cx));
            drop(cast);
        });
        let prompts = cx.spawn(async move |start, app| {
            while let Ok(event) = events.recv().await {
                if start.update(app, |start, cx| start.take(event, cx)).is_err() {
                    break;
                }
            }
        });
        self.last = LastCast::Connecting(Casting {
            id,
            connecting: Connecting { receiver, owner_deciding: false },
            code: None,
            press,
            _command: command,
            _prompts: prompts,
        });
        cx.notify();
        id
    }

    /// Hand core the code the person entered in the open sheet. The sheet shows Pairing… until core
    /// asks again or the cast ends.
    pub fn pair(&mut self, code: String, cx: &mut Context<Self>) {
        let LastCast::Connecting(casting) = &mut self.last else { return };
        let Some(open) = casting.code.as_mut() else { return };
        let Some(answer) = open.answer.take() else { return };
        if answer.try_send(BridgeAirPlayCodeAnswer::Entered { code }).is_err() {
            casting.code = None;
        } else {
            casting.press.set(Some(self.unanswered.begin()));
        }
        cx.notify();
    }

    /// The person cancelled the open sheet: close it and call off the cast it asks for, which casts
    /// nothing.
    pub fn cancel_code(&mut self, cx: &mut Context<Self>) {
        let LastCast::Connecting(casting) = &self.last else { return };
        if casting.code.is_none() {
            return;
        }
        casting.press.set(Some(self.unanswered.begin()));
        self.last = LastCast::Idle;
        cx.notify();
    }

    /// The person dismissed the refusal.
    pub fn dismiss_refusal(&mut self, cx: &mut Context<Self>) {
        if matches!(self.last, LastCast::Refused(_)) {
            self.last = LastCast::Idle;
            cx.notify();
        }
    }

    /// Call off the cast connecting as the library closes.
    pub fn close(&mut self, cx: &mut Context<Self>) {
        self.last = LastCast::Idle;
        cx.notify();
    }

    /// The cast connecting, while one is.
    fn casting(&self) -> Option<&Casting> {
        let LastCast::Connecting(casting) = &self.last else { return None };
        Some(casting)
    }

    /// Show what the prompt of the cast connecting sent.
    fn take(&mut self, event: PromptEvent, cx: &mut Context<Self>) {
        let LastCast::Connecting(casting) = &mut self.last else {
            unreachable!("the task that reads a cast's prompts is dropped with the cast");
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
                if casting.connecting.owner_deciding == deciding {
                    return;
                }
                casting.connecting.owner_deciding = deciding;
            }
        }
        cx.notify();
    }

    /// Show how the cast `attempt` ended. A newer start or Cancel drops the task that calls this,
    /// so it is the cast connecting.
    fn end(&mut self, attempt: Attempt, outcome: Result<(), BridgeError>, cx: &mut Context<Self>) {
        self.last = match outcome {
            Ok(()) => LastCast::Started(attempt),
            Err(BridgeError::Cancelled | BridgeError::ShuttingDown) => LastCast::Idle,
            Err(error) => match receiver_refusal(&error) {
                Some(refusal) => LastCast::Refused(refusal),
                None => {
                    (self.report)(error, cx);
                    LastCast::Idle
                }
            },
        };
        cx.notify();
    }
}

/// `error` as a receiver's refusal of a cast, when core says it is one.
fn receiver_refusal(error: &BridgeError) -> Option<Refusal> {
    let BridgeError::Diagnostic { category, detail, .. } = error else { return None };
    let receiver = bridge_error_category_airplay_refusal(category.clone())?.receiver;
    Some(Refusal { receiver, category: category.clone(), detail: detail.clone() })
}

enum PromptEvent {
    Ask(Code),
    Withdrawn(Arc<()>),
    OwnerDeciding(bool),
}

/// The prompt one cast asks for its receiver's code through: the sending end of the channel its
/// start shows each request from.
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
