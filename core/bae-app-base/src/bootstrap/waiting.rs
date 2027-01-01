//! A join that waits for its answer while the computer that keeps the library
//! does not answer: coven's call ends, and the join goes on with another.

use std::future::Future;
use std::sync::Mutex;
use std::time::Duration;

use bae_own_computer::LocalNetwork;
use bae_util::retry::RetryPolicy;

use super::*;

/// How one of coven's join calls ended: with the library, with none when the
/// invite ended first, or with why it failed.
pub(super) type Joined = Result<Option<coven::CovenHandle>, Box<coven::BootstrapError>>;

/// How long a join leaves a computer that does not answer alone before it
/// tries it again. On the computer's own network coven listens for it during
/// each try; on another one nothing says when it is back.
const TRIES: RetryPolicy =
    RetryPolicy::exponential(u32::MAX, Duration::from_secs(1), Duration::from_secs(60));

/// What a join last told its screen, across the calls that it goes on with.
pub(super) struct Told<S> {
    on_status: S,
    last: Mutex<Last>,
}

struct Last {
    /// The step a join that got no answer goes on showing.
    step: coven::BootstrapStatus,
    unanswered: bool,
}

impl<S: Fn(BootstrapStatus)> Told<S> {
    pub(super) fn to(on_status: S) -> Self {
        let last = Last { step: coven::BootstrapStatus::Connecting, unanswered: false };
        Self { on_status, last: Mutex::new(last) }
    }

    fn last(&self) -> std::sync::MutexGuard<'_, Last> {
        self.last.lock().expect("no status is told while this lock is held")
    }

    /// Tell the screen that the provider's page asks the person to sign in.
    pub(super) fn sign_in(&self, status: BootstrapStatus) {
        (self.on_status)(status);
    }

    /// Tell the screen what coven's call says, except the steps by which a
    /// join goes on with a computer that has not answered yet.
    pub(super) fn step(&self, status: coven::BootstrapStatus) {
        {
            let mut last = self.last();
            let reconnects = matches!(
                status,
                coven::BootstrapStatus::Opening(_) | coven::BootstrapStatus::Connecting
            );
            if last.unanswered && reconnects {
                return;
            }
            last.unanswered = false;
            if !matches!(status, coven::BootstrapStatus::Opening(_)) {
                last.step = status.clone();
            }
        }
        (self.on_status)(status.into());
    }

    /// Whether the join has sent its request and waits for the answer.
    fn waits_for_approval(&self) -> bool {
        matches!(self.last().step, coven::BootstrapStatus::WaitingForApproval { .. })
    }

    /// Tell the screen that the computer does not answer.
    fn unanswered(&self) {
        let step = {
            let mut last = self.last();
            if std::mem::replace(&mut last.unanswered, true) {
                return;
            }
            last.step.clone()
        };
        (self.on_status)(BootstrapStatus::Unanswered(step));
    }

    fn is_unanswered(&self) -> bool {
        self.last().unanswered
    }
}

/// Go on with a join whose request was sent, from `joined`, the end of its
/// last call, until the computer that keeps the library answers it or the
/// person cancels. `resume` makes each further call, and `storage` is where the
/// library is. The app coming to the front starts the next one at once, since
/// the person is there to see it.
pub(super) async fn until_answered<S: Fn(BootstrapStatus), F: Future<Output = Joined>>(
    mut joined: Joined,
    told: &Told<S>,
    resume: impl Fn() -> F,
    storage: coven::CloudProvider,
    clock: &coven::ClockRef,
    network: &LocalNetwork,
    control: &JoinControl,
) -> Joined {
    let mut front = network.front();
    let mut cancel = control.sign_in.subscribe();
    let mut tries = 0;
    while matches!(&joined, Err(error) if storage == coven::CloudProvider::OwnComputer && unanswered(error))
    {
        if !told.is_unanswered() {
            tries = 0;
        }
        told.unanswered();
        tries += 1;
        tokio::select! {
            () = clock.wait_out(TRIES.drawn_wait(tries)) => {}
            () = front.next() => {}
            // The call that follows hears the cancel and ends the join.
            _ = cancel.wait_for(|cancelled| *cancelled) => {}
        }
        joined = resume().await;
    }
    joined
}

/// Go on with a join's first call, which ended with `joined`: one that sent no
/// request yet ends there, and the person tries again.
pub(super) async fn first_until_answered<S: Fn(BootstrapStatus), F: Future<Output = Joined>>(
    joined: Joined,
    told: &Told<S>,
    resume: impl Fn() -> F,
    storage: coven::CloudProvider,
    clock: &coven::ClockRef,
    network: &LocalNetwork,
    control: &JoinControl,
) -> Joined {
    if !told.waits_for_approval() {
        return joined;
    }
    until_answered(joined, told, resume, storage, clock, network, control).await
}

/// Whether a call with the computer that keeps the library ended with no answer
/// from it, and the join still waits for one. Once coven has published the
/// library the join is over, however the load that followed went.
fn unanswered(error: &coven::BootstrapError) -> bool {
    if matches!(error, coven::BootstrapError::Published { .. }) {
        return false;
    }
    matches!(
        bae_diagnostics::bootstrap_category(error),
        bae_diagnostics::UiErrorCategory::Storage(failure)
            if bae_store::network::computer_gave_no_answer(failure)
    )
}

#[cfg(test)]
#[path = "waiting_tests.rs"]
mod tests;
