//! The key with which this phone vouches at bae's relay for the computers that
//! keep its libraries.
//!
//! The app makes the key in the phone's hardware and uses it. This phone's one
//! value for it is among its device secrets, which no library contains: the relay
//! counts the computers of a phone by its key, so the phone's libraries share
//! one, and removing or resetting a library leaves it.

use std::future::Future;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, SystemTime};

use bae_diagnostics::{Diagnostics, LocalDetail};
use coven::{Attestation, PhoneId, PhonePlatform, VouchingKeyError, VouchingKeyState};
use serde::{Deserialize, Serialize};
use tokio::sync::{mpsc, oneshot, Mutex, OwnedMutexGuard};

/// The name of the device secret.
const SECRET: &str = "relay-phone-key";

/// How long after a lasting refusal of the relay the phone asks again. The
/// person may have locked the phone's system again, or the relay may take a
/// platform that it didn't.
const ASKS_AGAIN_AFTER: Duration = Duration::from_secs(7 * 24 * 60 * 60);

/// How long the app has for one call. The relay closes a phone's connection then,
/// so a later answer has no use, and the phone's other libraries wait for the key.
const CALL_LIMIT: Duration = Duration::from_secs(2 * 60);

type BoxError = Box<dyn std::error::Error + Send + Sync>;

/// The key in the phone's hardware, which the phone's app makes and uses.
#[async_trait::async_trait]
pub trait PhoneAttester: Send + Sync {
    /// Who made the phone's system.
    fn platform(&self) -> PhonePlatform;

    /// Attest over `bytes` the key called `made`, which the app made and didn't
    /// get attested, or a new one where there is none.
    async fn attest(
        &self,
        made: Option<PhoneId>,
        bytes: Vec<u8>,
    ) -> Result<AttestedKey, AttestError>;

    /// Sign `bytes` with `key`.
    async fn sign(&self, key: PhoneId, bytes: Vec<u8>) -> Result<Vec<u8>, SignError>;
}

/// A key and the proof that the phone's hardware made it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AttestedKey {
    pub key: PhoneId,
    pub attestation: Vec<u8>,
}

/// Why the app attested no key.
#[derive(Debug, thiserror::Error)]
pub enum AttestError {
    /// The phone or its maker's service doesn't answer now. `made` is the key that
    /// waits for its attestation, if the app made one.
    #[error("no answer to attesting a key")]
    NoAnswer { made: Option<PhoneId>, source: BoxError },
    #[error("the phone has lost the key that it was to attest")]
    KeyGone,
    #[error("this phone can't attest a key")]
    CannotAttest,
}

/// Why the app signed nothing.
#[derive(Debug, thiserror::Error)]
pub enum SignError {
    #[error("no answer to signing")]
    NoAnswer(#[source] BoxError),
    #[error("the phone has lost its key")]
    KeyGone,
}

/// How far the phone's key came at the relay, as the phone keeps it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
enum Kept {
    /// The relay has no key of the phone. `made` is one that the app made and that
    /// has no attestation yet. Apple attests a key once, so an attested one is
    /// never here.
    NotEnrolled {
        made: Option<PhoneId>,
    },
    /// The attestation went out, and no answer came back yet.
    Sent(PhoneId),
    Enrolled(PhoneId),
    /// The relay refused the phone for good, as it told `app_version` of bae at
    /// that time.
    Refused {
        refusal: Refusal,
        app_version: String,
        at: SystemTime,
    },
}

impl Kept {
    const NO_KEY: Self = Self::NotEnrolled { made: None };
}

/// [`coven::VouchingRefusal`] as the phone keeps it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
enum Refusal {
    CannotAttest,
    Revoked,
}

impl From<coven::VouchingRefusal> for Refusal {
    fn from(refusal: coven::VouchingRefusal) -> Self {
        match refusal {
            coven::VouchingRefusal::CannotAttest => Self::CannotAttest,
            coven::VouchingRefusal::Revoked => Self::Revoked,
        }
    }
}

impl From<Refusal> for coven::VouchingRefusal {
    fn from(refusal: Refusal) -> Self {
        match refusal {
            Refusal::CannotAttest => Self::CannotAttest,
            Refusal::Revoked => Self::Revoked,
        }
    }
}

/// The phone's key for bae's relay. A phone's host has one, and each library it
/// opens vouches with that one.
pub struct PhoneKey {
    shared: Arc<Shared>,
    /// Locked by each [`Use`] of the key.
    in_use: Arc<Mutex<()>>,
    /// Where a use of the key runs while a library has it.
    runtime: tokio::runtime::Handle,
}

struct Shared {
    secrets: coven::Coven,
    attester: Arc<dyn PhoneAttester>,
    app_version: String,
    clock: coven::ClockRef,
    diagnostics: Diagnostics,
    /// The app said in this process that the phone can't attest a key. The phone
    /// keeps no such answer: each launch asks the app again.
    app_cannot_attest: AtomicBool,
}

/// Why a call to the app was dropped before its answer.
#[derive(Debug, thiserror::Error)]
enum CallDropped {
    /// [`CALL_LIMIT`] was over.
    #[error("the phone's key gave no answer in 2 minutes")]
    TooLate,
    #[error("the library stopped waiting for the phone's key")]
    Unwanted,
}

/// The phone's value was not read or written.
#[derive(Debug, thiserror::Error)]
enum SecretError {
    #[error(transparent)]
    Keychain(#[from] coven::KeyError),
    #[error(transparent)]
    Unfinished(#[from] coven::task::TaskFailed),
}

impl PhoneKey {
    /// The key that `attester` uses, in `app_version` of bae. `secrets` is the
    /// installation whose device secrets have the phone's value.
    pub fn new(
        secrets: coven::Coven,
        attester: Arc<dyn PhoneAttester>,
        app_version: String,
        clock: coven::ClockRef,
        runtime: tokio::runtime::Handle,
        diagnostics: Diagnostics,
    ) -> Self {
        let app_cannot_attest = AtomicBool::new(false);
        let shared =
            Shared { secrets, attester, app_version, clock, diagnostics, app_cannot_attest };
        Self { shared: Arc::new(shared), in_use: Arc::new(Mutex::new(())), runtime }
    }

    /// A use of the key, once the one before it ended.
    async fn in_turn(&self) -> Use {
        let in_use = self.in_use.clone().lock_owned().await;
        let shared = self.shared.clone();
        let kept = shared
            .secret("read this phone's key for the relay", Shared::read)
            .await
            .map_err(Arc::new);
        Use { shared, _in_use: in_use, kept }
    }

    /// The key for one library, whose requests a task answers until the library
    /// gives it back.
    async fn lent(&self) -> Lent {
        let key = self.in_turn().await;
        let state = key.state();
        let (asks, asked) = mpsc::channel(1);
        self.shared.diagnostics.spawn_reported(
            &self.runtime,
            "use this phone's key for the relay",
            key.answer(asked),
            // The panic hook reported it, and the library's call has no answer.
            |_bug| {},
        );
        Lent { asks, state }
    }
}

#[async_trait::async_trait]
impl coven::VouchingKey for PhoneKey {
    async fn lend(&self) -> Box<dyn coven::LentKey> {
        Box::new(self.lent().await)
    }

    async fn may_try_again(&self) {
        loop {
            // Its own statement ends the use before the wait.
            let refused = self.in_turn().await.refused();
            let Some(refused) = refused else { return };
            let Some(until) = refused.until else { return std::future::pending().await };
            if let Err(error) = self.shared.clock.sleep_until(until).await {
                let operation = "wait to ask the relay about this phone again";
                self.shared.diagnostics.report_bug(operation, &LocalDetail(&error));
                return std::future::pending().await;
            }
        }
    }
}

impl Shared {
    /// Run `work` on the phone's value, as `operation`.
    async fn secret<T: Send + 'static>(
        self: &Arc<Self>,
        operation: &'static str,
        work: impl FnOnce(&Self) -> Result<T, coven::KeyError> + Send + 'static,
    ) -> Result<T, SecretError> {
        let shared = self.clone();
        Ok(self.diagnostics.blocking(operation, move || work(&shared)).await??)
    }

    fn read(&self) -> Result<Kept, coven::KeyError> {
        let Some(text) = self.secrets.device_secret(SECRET)? else { return Ok(Kept::NO_KEY) };
        Ok(serde_json::from_str(&text).unwrap_or_else(|error| {
            // bae alone writes it, and no later read makes more of it.
            let operation = "make out this phone's key for the relay";
            self.diagnostics.report_bug(operation, &LocalDetail(error));
            Kept::NO_KEY
        }))
    }
}

/// What a library asks of the key that it has.
enum Ask {
    Keep(VouchingKeyState, Reply<()>),
    Attest(Vec<u8>, Reply<Attestation>),
    Sign(Vec<u8>, Reply<Vec<u8>>),
}

/// Where the answer goes, with how far the key came by then. The library drops its
/// end when it stops waiting.
type Reply<T> = oneshot::Sender<(Result<T, VouchingKeyError>, VouchingKeyState)>;

/// The phone's key while one library has it: the library asks, and a task of
/// [`PhoneKey`]'s answers. Dropping this gives the key back.
struct Lent {
    asks: mpsc::Sender<Ask>,
    state: VouchingKeyState,
}

impl Lent {
    async fn ask<T>(&mut self, ask: impl FnOnce(Reply<T>) -> Ask) -> Result<T, VouchingKeyError> {
        let (reply, answer) = oneshot::channel();
        // The task of a phone's key that ended drops the reply too, which `answer`
        // says.
        let _sent = self.asks.send(ask(reply)).await;
        let (done, state) =
            answer.await.map_err(|ended| VouchingKeyError::NoAnswer(Box::new(ended)))?;
        self.state = state;
        done
    }
}

#[async_trait::async_trait]
impl coven::LentKey for Lent {
    fn state(&self) -> VouchingKeyState {
        self.state
    }

    async fn keep(&mut self, state: VouchingKeyState) -> Result<(), VouchingKeyError> {
        self.ask(|reply| Ask::Keep(state, reply)).await
    }

    async fn attest(&mut self, bytes: &[u8]) -> Result<Attestation, VouchingKeyError> {
        self.ask(|reply| Ask::Attest(bytes.to_vec(), reply)).await
    }

    async fn sign(&mut self, bytes: &[u8]) -> Result<Vec<u8>, VouchingKeyError> {
        self.ask(|reply| Ask::Sign(bytes.to_vec(), reply)).await
    }
}

/// One use of the phone's key. The next one begins once this is dropped.
struct Use {
    shared: Arc<Shared>,
    _in_use: OwnedMutexGuard<()>,
    /// The phone's value. One that could not be read is no absent value: this
    /// use makes no key and writes nothing, and the next one reads it again.
    kept: Result<Kept, Arc<SecretError>>,
}

/// A refusal for good, and until when the phone takes it as that: none for the
/// app's own answer, which lasts while the process does.
struct Refused {
    refusal: coven::VouchingRefusal,
    until: Option<SystemTime>,
}

impl Use {
    /// Answer what the library asks until it gives the key back. A write that it
    /// asked for ends first, also when it stopped waiting.
    async fn answer(mut self, mut asked: mpsc::Receiver<Ask>) {
        while let Some(ask) = asked.recv().await {
            match ask {
                Ask::Keep(state, reply) => {
                    let done = self.keep(state).await;
                    self.reply(reply, done);
                }
                Ask::Attest(bytes, mut reply) => {
                    let done = self.attest(&bytes, &mut reply).await;
                    self.reply(reply, done);
                }
                Ask::Sign(bytes, mut reply) => {
                    let done = self.sign(bytes, &mut reply).await;
                    self.reply(reply, done);
                }
            }
        }
    }

    fn reply<T>(&self, reply: Reply<T>, done: Result<T, VouchingKeyError>) {
        // A library that stopped waiting needs no answer.
        let _heard = reply.send((done, self.state()));
    }

    /// The refusal that stands now.
    fn refused(&self) -> Option<Refused> {
        if self.shared.app_cannot_attest.load(Ordering::SeqCst) {
            return Some(Refused { refusal: coven::VouchingRefusal::CannotAttest, until: None });
        }
        let Ok(Kept::Refused { refusal, app_version, at }) = &self.kept else { return None };
        let until = *at + ASKS_AGAIN_AFTER;
        let stands = *app_version == self.shared.app_version && self.shared.clock.now() < until;
        stands.then(|| Refused { refusal: (*refusal).into(), until: Some(until) })
    }

    /// The phone's value, which this use could read.
    fn kept(&self) -> Result<&Kept, VouchingKeyError> {
        self.kept.as_ref().map_err(|error| VouchingKeyError::NoAnswer(Box::new(error.clone())))
    }

    /// The answer of `call` to the app, which is dropped once its time is over or
    /// once the library no longer waits for `reply`.
    async fn in_time<T, R>(
        &self,
        call: impl Future<Output = T>,
        reply: &mut Reply<R>,
    ) -> Result<T, CallDropped> {
        let over = self.shared.clock.deadline(CALL_LIMIT);
        tokio::select! {
            biased;
            answer = call => Ok(answer),
            () = reply.closed() => Err(CallDropped::Unwanted),
            () = over => Err(CallDropped::TooLate),
        }
    }

    async fn write(&mut self, kept: Kept) -> Result<(), VouchingKeyError> {
        self.kept()?;
        let text = serde_json::to_string(&kept).expect("the value is ids, text and a time");
        self.shared
            .secret("keep this phone's key for the relay", move |shared| {
                shared.secrets.set_device_secret(SECRET, &text)
            })
            .await
            .map_err(|error| VouchingKeyError::NoAnswer(Box::new(error)))?;
        self.kept = Ok(kept);
        Ok(())
    }

    /// Have the app attest the key `made`, or a new one. A key that the app made
    /// and that has no attestation yet is kept for the next try.
    async fn attested(
        &mut self,
        made: Option<PhoneId>,
        bytes: &[u8],
        reply: &mut Reply<Attestation>,
    ) -> Result<AttestedKey, VouchingKeyError> {
        let call = self.shared.attester.attest(made, bytes.to_vec());
        let answer = self.in_time(call, reply).await;
        let answer = answer.unwrap_or_else(|dropped| {
            Err(AttestError::NoAnswer { made, source: Box::new(dropped) })
        });
        match answer {
            Ok(attested) => Ok(attested),
            Err(AttestError::NoAnswer { made: now, source }) => {
                if now.is_some() && now != made {
                    self.write(Kept::NotEnrolled { made: now }).await?;
                }
                Err(VouchingKeyError::NoAnswer(source))
            }
            Err(AttestError::KeyGone) => Err(VouchingKeyError::KeyGone),
            Err(AttestError::CannotAttest) => {
                self.shared.app_cannot_attest.store(true, Ordering::SeqCst);
                Err(VouchingKeyError::CannotAttest)
            }
        }
    }

    fn state(&self) -> VouchingKeyState {
        if let Some(refused) = self.refused() {
            return VouchingKeyState::Refused(refused.refusal);
        }
        match &self.kept {
            Ok(Kept::Sent(key)) => VouchingKeyState::Sent(*key),
            Ok(Kept::Enrolled(key)) => VouchingKeyState::Enrolled(*key),
            // With a value that could not be read, attesting says so.
            Ok(Kept::NotEnrolled { .. } | Kept::Refused { .. }) | Err(_) => {
                VouchingKeyState::NotEnrolled
            }
        }
    }

    async fn keep(&mut self, state: VouchingKeyState) -> Result<(), VouchingKeyError> {
        self.write(match state {
            // An attested key is of no more use where the relay doesn't have it.
            VouchingKeyState::NotEnrolled => Kept::NO_KEY,
            VouchingKeyState::Sent(key) => Kept::Sent(key),
            VouchingKeyState::Enrolled(key) => Kept::Enrolled(key),
            // coven has the app's own answer kept as it has the relay's.
            VouchingKeyState::Refused(_)
                if self.shared.app_cannot_attest.load(Ordering::SeqCst) =>
            {
                return Ok(())
            }
            VouchingKeyState::Refused(refusal) => Kept::Refused {
                refusal: refusal.into(),
                app_version: self.shared.app_version.clone(),
                at: self.shared.clock.now(),
            },
        })
        .await
    }

    async fn attest(
        &mut self,
        bytes: &[u8],
        reply: &mut Reply<Attestation>,
    ) -> Result<Attestation, VouchingKeyError> {
        let made = match self.kept()? {
            Kept::NotEnrolled { made } => *made,
            Kept::Sent(_) | Kept::Enrolled(_) | Kept::Refused { .. } => None,
        };
        let mut attested = self.attested(made, bytes, reply).await;
        if made.is_some() && matches!(attested, Err(VouchingKeyError::KeyGone)) {
            self.write(Kept::NO_KEY).await?;
            attested = self.attested(None, bytes, reply).await;
        }
        let AttestedKey { key, attestation } = attested?;
        let platform = self.shared.attester.platform();
        Ok(Attestation { phone: key, platform, bytes: attestation })
    }

    async fn sign(
        &self,
        bytes: Vec<u8>,
        reply: &mut Reply<Vec<u8>>,
    ) -> Result<Vec<u8>, VouchingKeyError> {
        let key = match self.kept()? {
            Kept::Sent(key) | Kept::Enrolled(key) => *key,
            // coven enrolls another key after this one.
            Kept::NotEnrolled { .. } | Kept::Refused { .. } => {
                return Err(VouchingKeyError::KeyGone)
            }
        };
        let answer = self
            .in_time(self.shared.attester.sign(key, bytes), reply)
            .await
            .unwrap_or_else(|dropped| Err(SignError::NoAnswer(Box::new(dropped))));
        answer.map_err(|error| match error {
            SignError::NoAnswer(source) => VouchingKeyError::NoAnswer(source),
            SignError::KeyGone => VouchingKeyError::KeyGone,
        })
    }
}

#[cfg(test)]
#[path = "phone_key_tests.rs"]
mod tests;
