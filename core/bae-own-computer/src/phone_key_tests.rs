//! What the phone keeps of its key for the relay, whatever the relay and the app
//! answer.

use std::collections::VecDeque;
use std::sync::Mutex as StdMutex;

use bae_diagnostics::RecordingBugReporter;
use bae_util::test_channels::HANG_GUARD;
use bae_util::test_files::TestFolder;
use coven::{Clock, FixedClock, VouchingKey, VouchingRefusal};

use super::*;

const BYTES: &[u8] = b"what the relay asks the phone to sign";
const DAY: Duration = Duration::from_secs(24 * 60 * 60);

/// What the app is asked to do.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Asked {
    Attest { made: Option<PhoneId> },
    Sign(PhoneId),
}

/// An app that gives the answers of a test in turn.
#[derive(Default)]
struct App {
    attests: StdMutex<VecDeque<Result<AttestedKey, AttestError>>>,
    signs: StdMutex<VecDeque<Result<Vec<u8>, SignError>>>,
    asked: StdMutex<Vec<Asked>>,
    /// Whether its calls never return.
    hangs: AtomicBool,
}

impl App {
    fn attests(&self, answer: Result<PhoneId, AttestError>) {
        let answer = answer.map(|key| AttestedKey { key, attestation: vec![1] });
        self.attests.lock().unwrap().push_back(answer);
    }

    fn signs(&self, answer: Result<Vec<u8>, SignError>) {
        self.signs.lock().unwrap().push_back(answer);
    }

    async fn hang(&self) {
        if self.hangs.load(Ordering::SeqCst) {
            std::future::pending::<()>().await;
        }
    }

    fn take_asked(&self) -> Vec<Asked> {
        std::mem::take(&mut self.asked.lock().unwrap())
    }
}

#[async_trait::async_trait]
impl PhoneAttester for App {
    fn platform(&self) -> PhonePlatform {
        PhonePlatform::Android
    }

    async fn attest(
        &self,
        made: Option<PhoneId>,
        bytes: Vec<u8>,
    ) -> Result<AttestedKey, AttestError> {
        assert_eq!(bytes, BYTES);
        self.asked.lock().unwrap().push(Asked::Attest { made });
        self.hang().await;
        self.attests.lock().unwrap().pop_front().expect("the test has an answer")
    }

    async fn sign(&self, key: PhoneId, bytes: Vec<u8>) -> Result<Vec<u8>, SignError> {
        assert_eq!(bytes, BYTES);
        self.asked.lock().unwrap().push(Asked::Sign(key));
        self.hang().await;
        self.signs.lock().unwrap().pop_front().expect("the test has an answer")
    }
}

/// A phone with bae on it, whose keychain is in memory.
struct Phone {
    app: Arc<App>,
    secrets: coven::Coven,
    clock: Arc<FixedClock>,
    bugs: Arc<RecordingBugReporter>,
    _dir: TestFolder,
}

impl Phone {
    fn new() -> Self {
        let dir = TestFolder::new();
        Self {
            app: Arc::new(App::default()),
            secrets: coven::Coven::in_memory(dir.path().to_path_buf()),
            clock: Arc::new(FixedClock::new(coven::SystemClock.now())),
            bugs: Arc::default(),
            _dir: dir,
        }
    }

    /// The key as a launch of `version` of bae has it.
    #[expect(
        clippy::disallowed_methods,
        reason = "test code: it takes the runtime the test runs on"
    )]
    fn launched(&self, version: &str) -> PhoneKey {
        PhoneKey::new(
            self.secrets.clone(),
            self.app.clone(),
            version.to_owned(),
            self.clock.clone(),
            tokio::runtime::Handle::current(),
            Diagnostics::noop().reporting_bugs_to(self.bugs.clone()),
        )
    }

    /// The state that the next library to use the key finds after a new launch.
    async fn kept(&self) -> VouchingKeyState {
        self.launched("1.0").lend().await.state()
    }
}

const fn key(byte: u8) -> PhoneId {
    PhoneId([byte; 32])
}

fn no_answer(made: Option<PhoneId>) -> AttestError {
    AttestError::NoAnswer { made, source: "the maker's service is away".into() }
}

/// An attested key goes to the relay with the platform, and each state that coven
/// has the phone keep is there after a new launch.
#[tokio::test]
async fn a_phone_keeps_how_far_its_key_came() {
    let phone = Phone::new();
    let launched = phone.launched("1.0");
    let mut lent = launched.lend().await;
    assert_eq!(lent.state(), VouchingKeyState::NotEnrolled);
    phone.app.attests(Ok(key(1)));
    let attested = lent.attest(BYTES).await.unwrap();
    let expected = Attestation { phone: key(1), platform: PhonePlatform::Android, bytes: vec![1] };
    assert_eq!(attested, expected);

    for state in [VouchingKeyState::Sent(key(1)), VouchingKeyState::Enrolled(key(1))] {
        lent.keep(state).await.unwrap();
        assert_eq!(lent.state(), state);
        assert_eq!(phone.kept().await, state);
    }
    phone.app.signs(Ok(vec![2]));
    assert_eq!(lent.sign(BYTES).await.unwrap(), [2]);
    assert_eq!(phone.app.take_asked(), [Asked::Attest { made: None }, Asked::Sign(key(1))]);
}

/// Apple's service is away after the app made a key. The next launch attests the
/// same key, and once coven sent it no try names it again.
#[tokio::test]
async fn a_key_that_was_made_is_attested_at_the_next_try() {
    let phone = Phone::new();
    phone.app.attests(Err(no_answer(Some(key(1)))));
    let unanswered = phone.launched("1.0").lend().await.attest(BYTES).await;
    assert!(matches!(unanswered, Err(VouchingKeyError::NoAnswer(_))), "{unanswered:?}");
    assert_eq!(phone.kept().await, VouchingKeyState::NotEnrolled);

    let launched = phone.launched("1.0");
    let mut lent = launched.lend().await;
    phone.app.attests(Ok(key(1)));
    lent.attest(BYTES).await.unwrap();
    lent.keep(VouchingKeyState::Sent(key(1))).await.unwrap();
    // The relay refused the attestation, so coven attests again.
    lent.keep(VouchingKeyState::NotEnrolled).await.unwrap();
    phone.app.attests(Ok(key(2)));
    lent.attest(BYTES).await.unwrap();
    assert_eq!(
        phone.app.take_asked(),
        [
            Asked::Attest { made: None },
            Asked::Attest { made: Some(key(1)) },
            Asked::Attest { made: None },
        ]
    );
}

/// The app lost the key that waited for its attestation, as after the phone was
/// set up from a backup. It attests another one in the same call.
#[tokio::test]
async fn a_key_that_is_gone_makes_way_for_another_one() {
    let phone = Phone::new();
    let launched = phone.launched("1.0");
    let mut lent = launched.lend().await;
    phone.app.attests(Err(no_answer(Some(key(1)))));
    lent.attest(BYTES).await.unwrap_err();
    phone.app.attests(Err(AttestError::KeyGone));
    phone.app.attests(Ok(key(2)));
    assert_eq!(lent.attest(BYTES).await.unwrap().phone, key(2));
    let asked = phone.app.take_asked();
    assert_eq!(asked[1..], [Asked::Attest { made: Some(key(1)) }, Asked::Attest { made: None }]);
}

/// coven hears that the enrolled key is gone, and what it keeps next is no key.
#[tokio::test]
async fn a_signature_with_a_lost_key_says_so() {
    let phone = Phone::new();
    let launched = phone.launched("1.0");
    let mut lent = launched.lend().await;
    lent.keep(VouchingKeyState::Enrolled(key(1))).await.unwrap();
    phone.app.signs(Err(SignError::KeyGone));
    assert!(matches!(lent.sign(BYTES).await, Err(VouchingKeyError::KeyGone)));
}

/// A call to the phone's hardware that never returns is no answer, so that the key
/// goes to the phone's next library. The app attests the key that it made again.
#[tokio::test]
async fn a_call_that_hangs_gives_the_key_back() {
    async fn late<T: std::fmt::Debug>(
        phone: &Phone,
        call: impl Future<Output = Result<T, VouchingKeyError>>,
    ) {
        let sleeps = phone.clock.sleeps_begun();
        let passing = async {
            phone.clock.sleep_begun_after(sleeps).await;
            phone.clock.advance(Duration::from_secs(2 * 60));
        };
        let (answer, ()) = tokio::join!(call, passing);
        assert!(matches!(answer, Err(VouchingKeyError::NoAnswer(_))), "{answer:?}");
    }

    let phone = Phone::new();
    let launched = phone.launched("1.0");
    let mut lent = launched.lend().await;
    phone.app.attests(Err(no_answer(Some(key(1)))));
    lent.attest(BYTES).await.unwrap_err();
    phone.app.hangs.store(true, Ordering::SeqCst);
    late(&phone, lent.attest(BYTES)).await;
    drop(lent);

    let mut lent = launched.lend().await;
    phone.app.hangs.store(false, Ordering::SeqCst);
    phone.app.attests(Ok(key(1)));
    lent.attest(BYTES).await.unwrap();
    lent.keep(VouchingKeyState::Enrolled(key(1))).await.unwrap();
    phone.app.hangs.store(true, Ordering::SeqCst);
    late(&phone, lent.sign(BYTES)).await;
    assert_eq!(lent.state(), VouchingKeyState::Enrolled(key(1)));
    let attest = |made| Asked::Attest { made };
    assert_eq!(
        phone.app.take_asked(),
        [attest(None), attest(Some(key(1))), attest(Some(key(1))), Asked::Sign(key(1))]
    );
}

/// coven drops its call as a library closes. The app's call ends with it, and the
/// key goes to the phone's next library.
#[tokio::test]
async fn a_call_that_nobody_waits_for_gives_the_key_back() {
    let phone = Phone::new();
    let launched = phone.launched("1.0");
    let mut lent = launched.lend().await;
    phone.app.hangs.store(true, Ordering::SeqCst);
    let sleeps = phone.clock.sleeps_begun();
    tokio::select! {
        biased;
        answer = lent.attest(BYTES) => panic!("the app answers nothing: {answer:?}"),
        _ = phone.clock.sleep_begun_after(sleeps) => {}
    }
    drop(lent);
    let next = tokio::time::timeout(HANG_GUARD, launched.lend()).await;
    assert_eq!(next.expect("the key comes back").state(), VouchingKeyState::NotEnrolled);
}

/// The app's own answer holds for each library of this launch, and the next launch
/// asks the app again.
#[tokio::test]
async fn the_apps_own_refusal_lasts_until_the_next_launch() {
    let phone = Phone::new();
    let launched = phone.launched("1.0");
    let refused = VouchingKeyState::Refused(VouchingRefusal::CannotAttest);
    {
        let mut lent = launched.lend().await;
        phone.app.attests(Err(AttestError::CannotAttest));
        assert!(matches!(lent.attest(BYTES).await, Err(VouchingKeyError::CannotAttest)));
        lent.keep(refused).await.unwrap();
    }
    assert_eq!(launched.lend().await.state(), refused);
    phone.clock.advance(8 * DAY);
    assert!(futures_util::FutureExt::now_or_never(launched.may_try_again()).is_none());
    assert_eq!(launched.lend().await.state(), refused);

    assert_eq!(phone.kept().await, VouchingKeyState::NotEnrolled);
}

/// The relay's refusal lasts over launches of the same version.
#[tokio::test]
async fn the_relays_refusal_lasts_until_another_version_of_bae() {
    let phone = Phone::new();
    let refused = VouchingKeyState::Refused(VouchingRefusal::Revoked);
    phone.launched("1.0").lend().await.keep(refused).await.unwrap();
    assert_eq!(phone.kept().await, refused);

    let updated = phone.launched("1.1");
    updated.may_try_again().await;
    assert_eq!(updated.lend().await.state(), VouchingKeyState::NotEnrolled);
}

/// A phone that stays refused asks the relay again once 7 days after each refusal.
/// Another library gets the key while one waits for that.
#[tokio::test]
async fn the_relays_refusal_is_asked_about_again_after_seven_days() {
    let phone = Phone::new();
    let launched = phone.launched("1.0");
    let refused = VouchingKeyState::Refused(VouchingRefusal::CannotAttest);
    for _ in 0..2 {
        launched.lend().await.keep(refused).await.unwrap();
        phone.clock.advance(7 * DAY - Duration::from_secs(1));
        let mut over = std::pin::pin!(launched.may_try_again());
        // The wait asks for the key first.
        let lent = tokio::select! {
            biased;
            () = &mut over => panic!("the refusal stands"),
            lent = tokio::time::timeout(HANG_GUARD, launched.lend()) => lent,
        };
        assert_eq!(lent.expect("the wait has no key").state(), refused);
        phone.clock.advance(Duration::from_secs(1));
        over.await;
        assert_eq!(launched.lend().await.state(), VouchingKeyState::NotEnrolled);
    }
}

/// Two libraries that want a key at once make one between them: the second finds
/// what the first kept.
#[tokio::test]
async fn one_library_at_a_time_has_the_key() {
    let phone = Phone::new();
    let launched = phone.launched("1.0");
    let mut first = launched.lend().await;
    let mut second = launched.lend();
    assert!(futures_util::FutureExt::now_or_never(&mut second).is_none());
    first.keep(VouchingKeyState::Enrolled(key(1))).await.unwrap();
    drop(first);
    assert_eq!(second.await.state(), VouchingKeyState::Enrolled(key(1)));
}

/// What bae can't make out is gone for good, so bae reports it and the phone starts
/// with no key.
#[tokio::test]
async fn a_damaged_value_is_no_key() {
    let phone = Phone::new();
    phone.secrets.set_device_secret(SECRET, "{").unwrap();
    let launched = phone.launched("1.0");
    let mut lent = launched.lend().await;
    assert_eq!(lent.state(), VouchingKeyState::NotEnrolled);
    let reported: Vec<_> =
        phone.bugs.reports().into_iter().map(|(operation, _)| operation).collect();
    assert_eq!(reported, ["make out this phone's key for the relay"]);
    phone.app.attests(Ok(key(2)));
    lent.attest(BYTES).await.unwrap();
    lent.keep(VouchingKeyState::Enrolled(key(2))).await.unwrap();
    assert_eq!(phone.kept().await, VouchingKeyState::Enrolled(key(2)));
}

/// While the phone's keychain can't be read, the phone makes no key and keeps what
/// it had. The next library to use the key reads it again.
#[tokio::test]
async fn a_keychain_that_gives_no_answer_costs_no_key() {
    let phone = Phone::new();
    let enrolled = VouchingKeyState::Enrolled(key(1));
    let launched = phone.launched("1.0");
    launched.lend().await.keep(enrolled).await.unwrap();

    phone.secrets.fail_next_keychain_operation();
    let mut lent = launched.lend().await;
    let attested = lent.attest(BYTES).await;
    assert!(matches!(attested, Err(VouchingKeyError::NoAnswer(_))), "{attested:?}");
    let kept = lent.keep(VouchingKeyState::NotEnrolled).await;
    assert!(matches!(kept, Err(VouchingKeyError::NoAnswer(_))), "{kept:?}");
    drop(lent);

    assert_eq!(phone.app.take_asked(), []);
    assert_eq!(launched.lend().await.state(), enrolled);
}
