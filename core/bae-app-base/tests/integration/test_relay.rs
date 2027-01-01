//! A library that a computer keeps, whose other devices reach the computer through
//! bae's relay on the vouch of a phone (§6.5). The relay is coven's, in this
//! process, and each side's waits are on one clock that the test moves.

use std::sync::Arc;
use std::time::{Duration, SystemTime};

use bae_app_base::followed::query_matching;
use bae_app_base::test_libraries::kept_computer::{KeepingComputer, KeptDevice, NewDevice};
use bae_app_base::test_libraries::on_app_runtime;
use bae_catalogs::providers::Providers;
use bae_own_computer::test_fixtures::TestPhone;
use bae_store::test_devices::SYNC_OFTEN;
use bae_sync_status::test_fixtures::subscribe_relay;
use bae_sync_status::{ComputerAtRelay, DeviceAtRelay, PhoneVouch, Relay, VouchStanding};
use coven::{Clock, FixedClock, RelayAnswers, TestKeyAnswers, TestRelay};

use crate::test_kept_library::{paired, plays, Household};

/// The version of bae that the tests' phones run first.
const VERSION: &str = "1.0";
const DAY: Duration = Duration::from_secs(24 * 60 * 60);
/// The messages of a phone that the relay hears: it enrolls its key, asks for a
/// vouch, renews one, and asks what the relay has of it.
const ENROLLS: u8 = 48;
const VOUCHES: u8 = 49;
const RENEWS: u8 = 50;
const READS: u8 = 51;

/// A relay, and the one clock of each device that uses it.
struct AtRelay<C = FixedClock> {
    relay: Arc<TestRelay>,
    clock: Arc<C>,
}

impl AtRelay {
    fn new() -> Self {
        let clock = Arc::new(FixedClock::new(coven::SystemClock.now()));
        Self { relay: TestRelay::new(), clock }
    }

    /// When the relay's vouches end by the clock, `after` from now.
    fn vouches_last(&self, after: Duration) -> SystemTime {
        let ends = (self.clock.now() + after).duration_since(SystemTime::UNIX_EPOCH).unwrap();
        let ends = Duration::from_secs(ends.as_secs());
        self.relay.vouches_end(ends.as_secs());
        SystemTime::UNIX_EPOCH + ends
    }
}

impl AtRelay<coven::SystemClock> {
    /// A relay whose devices read the real clock. A pairing looks for its answer
    /// again and again, so time has to pass for it.
    fn in_real_time() -> Self {
        Self { relay: TestRelay::new(), clock: Arc::new(coven::SystemClock) }
    }
}

impl<C: Clock + 'static> AtRelay<C> {
    fn clock(&self) -> coven::ClockRef {
        self.clock.clone()
    }

    async fn before_setup(&self, providers: Providers) -> KeepingComputer {
        let relay = self.relay.named();
        KeepingComputer::before_setup_at_relay(providers, relay, &self.clock()).await
    }

    /// A computer that keeps a library, with the relay off.
    async fn computer_with_the_relay_off(&self) -> KeepingComputer {
        let catalogs = bae_catalogs::fake_catalogs::FakeCatalogs::offline();
        let computer = self.before_setup(catalogs.providers()).await;
        computer.keep().await;
        computer
    }

    /// A computer that keeps a library, with the relay on and no phone that vouches
    /// for it.
    async fn computer(&self) -> KeepingComputer {
        let computer = self.computer_with_the_relay_off().await;
        waits_for_vouch(&computer).await;
        computer
    }

    /// [`Self::computer`] with a library of its own.
    async fn computer_of_another_library(&self) -> KeepingComputer {
        let relay = self.relay.named();
        let computer = KeepingComputer::of_another_library(relay, &self.clock()).await;
        computer.keep().await;
        waits_for_vouch(&computer).await;
        computer
    }

    fn laptop(&self) -> NewDevice {
        NewDevice::at_relay(self.relay.named(), &self.clock())
    }

    /// `phone`, which has no library yet.
    fn phone(&self, phone: &Arc<TestPhone>) -> NewDevice {
        NewDevice::phone(self.relay.named(), &self.clock(), phone, VERSION)
    }

    /// `phone` with the library of `computer`, which it reaches directly.
    async fn phone_of(&self, computer: &KeepingComputer, phone: &Arc<TestPhone>) -> KeptDevice {
        self.phone(phone).restored(&computer.restore_code().await).await
    }
}

/// Wait until `device` shows of the relay what `wanted` accepts.
async fn shows(device: &KeptDevice, wanted: impl Fn(&Option<Relay>) -> bool) -> Option<Relay> {
    query_matching(&mut subscribe_relay(device.library.store()), wanted).await
}

/// Turn the relay on for the library of `computer`, which no phone vouches for.
async fn waits_for_vouch(computer: &KeepingComputer) {
    computer.keeping.set_relay(true).await.unwrap();
    computer_shows(computer, ComputerAtRelay::WaitingForVouch).await;
}

async fn computer_shows(computer: &KeepingComputer, wanted: ComputerAtRelay) {
    shows(&computer.device, |shown| *shown == Some(Relay::Computer(wanted))).await;
}

/// Wait until `phone` stands so as one that vouches, and return what it shows
/// beside that.
async fn stands(phone: &KeptDevice, wanted: VouchStanding) -> PhoneVouch {
    let vouch = |shown: &Option<Relay>| match shown {
        Some(Relay::Device(DeviceAtRelay { vouch, .. })) => *vouch,
        _ => None,
    };
    let shown = shows(phone, |shown| vouch(shown).is_some_and(|vouch| vouch.standing == wanted));
    vouch(&shown.await).expect("the phone stands so")
}

/// Wait until the relay carries the connection of `device`.
async fn carried(device: &KeptDevice) {
    let carries = |shown: &Option<Relay>| {
        matches!(shown, Some(Relay::Device(DeviceAtRelay { carries_connection: true, .. })))
    };
    shows(device, carries).await;
}

/// Rename the person on the computer, and wait until `device` has the name `name`.
async fn syncs(computer: &KeepingComputer, device: &KeptDevice, name: &str) {
    computer.device.library.profiles().rename_profile(name).await.unwrap();
    computer.device.library.store().until_sent_for_test().await;
    device.library.store().sync_now();
    let mut profile = device.library.profiles().subscribe_own_profile();
    let named = |now: &Option<bae_members::profiles::Profile>| {
        now.as_ref().is_some_and(|now| now.name == name)
    };
    query_matching(&mut profile, named).await;
}

/// Ana's phone vouches for her computer at home. Her laptop pairs away from home,
/// through the relay, and plays an album that only the computer has.
#[test]
fn a_laptop_pairs_and_plays_through_the_relay_on_a_phones_vouch() {
    on_app_runtime(async {
        let at = AtRelay::in_real_time();
        let household = Household::on(async |providers| at.before_setup(providers).await).await;
        let computer = &household.computer;
        waits_for_vouch(computer).await;
        let phone = at.phone_of(computer, &TestPhone::new()).await;
        stands(&phone, VouchStanding::Vouches).await;
        computer_shows(computer, ComputerAtRelay::Running).await;
        assert_eq!(at.relay.take_heard_of_phones(), [ENROLLS, VOUCHES]);

        computer.move_away().await;
        let _often = computer.device.library.store().sync_often(SYNC_OFTEN);
        let laptop = paired(&computer.device, at.laptop()).await;
        let device = DeviceAtRelay { carries_connection: true, vouch: None };
        shows(&laptop, |shown| *shown == Some(Relay::Device(device))).await;
        plays(&laptop, &household.first_track).await;

        laptop.close().await;
        phone.close().await;
        household.computer.close().await;
    });
}

/// A restore code works away from home while a phone vouches, and a phone that came
/// through the relay vouches over it too.
#[test]
fn a_second_phone_restores_and_vouches_through_the_relay() {
    on_app_runtime(async {
        let at = AtRelay::new();
        let computer = at.computer().await;
        let phone = at.phone_of(&computer, &TestPhone::new()).await;
        stands(&phone, VouchStanding::Vouches).await;

        computer.move_away().await;
        let second = at.phone_of(&computer, &TestPhone::new()).await;
        carried(&second).await;
        stands(&second, VouchStanding::Vouches).await;
        assert_eq!(at.relay.take_heard_of_phones(), [ENROLLS, VOUCHES, ENROLLS, VOUCHES]);

        second.close().await;
        phone.close().await;
        computer.close().await;
    });
}

/// The switch goes on after the phone came, and the phone vouches. After its next
/// launch the phone stands as before and asks the relay nothing.
#[test]
fn a_phone_that_has_the_library_vouches_once_the_relay_is_on() {
    on_app_runtime(async {
        let at = AtRelay::new();
        let computer = at.computer_with_the_relay_off().await;
        computer_shows(&computer, ComputerAtRelay::Off).await;
        let hardware = TestPhone::new();
        let phone = at.phone_of(&computer, &hardware).await;
        assert_eq!(shows(&phone, |_| true).await, None);

        computer.keeping.set_relay(true).await.unwrap();
        stands(&phone, VouchStanding::Vouches).await;
        computer_shows(&computer, ComputerAtRelay::Running).await;

        let phone = phone.relaunched(&hardware, VERSION).await;
        phone.sync().await;
        stands(&phone, VouchStanding::Vouches).await;
        assert_eq!(at.relay.take_heard_of_phones(), [ENROLLS, VOUCHES]);

        phone.close().await;
        computer.close().await;
    });
}

/// Turning the relay off closes the computer's connection to it, and the phone shows
/// nothing of it. Its vouch stands, and counts as soon as the relay is on again.
#[test]
fn a_vouch_stands_while_the_relay_is_off() {
    on_app_runtime(async {
        let at = AtRelay::new();
        let computer = at.computer().await;
        let phone = at.phone_of(&computer, &TestPhone::new()).await;
        stands(&phone, VouchStanding::Vouches).await;
        assert_eq!(at.relay.take_heard_of_phones(), [ENROLLS, VOUCHES]);

        computer.keeping.set_relay(false).await.unwrap();
        computer_shows(&computer, ComputerAtRelay::Off).await;
        let key = computer.key().await;
        at.relay.until(|relay| !relay.has(&key)).await;
        shows(&phone, |shown| shown.is_none()).await;
        let id = phone.phone_id().await;
        assert!(at.relay.vouch_of(&key, id).is_some());

        computer.keeping.set_relay(true).await.unwrap();
        computer_shows(&computer, ComputerAtRelay::Running).await;
        stands(&phone, VouchStanding::Vouches).await;
        assert!(at.relay.take_heard_of_phones().is_empty());

        phone.close().await;
        computer.close().await;
    });
}

/// The vouch ended while the relay was off. The computer waits for another one, and
/// the phone gives it once it is back.
#[test]
fn a_vouch_that_ended_while_the_relay_was_off_makes_way_for_another() {
    on_app_runtime(async {
        let at = AtRelay::new();
        let computer = at.computer().await;
        let ends = at.vouches_last(3 * DAY);
        let phone = at.phone_of(&computer, &TestPhone::new()).await;
        assert_eq!(stands(&phone, VouchStanding::Vouches).await.until, Some(ends));
        at.relay.take_heard_of_phones();

        computer.keeping.set_relay(false).await.unwrap();
        shows(&phone, |shown| shown.is_none()).await;
        at.relay.drop_vouch(&computer.key().await, phone.phone_id().await);
        let phone = phone.closed().await;
        at.clock.set(ends);
        computer.keeping.set_relay(true).await.unwrap();
        computer_shows(&computer, ComputerAtRelay::WaitingForVouch).await;

        at.vouches_last(180 * DAY);
        let phone = phone.opened().await;
        phone.sync().await;
        stands(&phone, VouchStanding::Vouches).await;
        computer_shows(&computer, ComputerAtRelay::Running).await;
        assert_eq!(at.relay.take_heard_of_phones(), [VOUCHES]);

        phone.close().await;
        computer.close().await;
    });
}

/// The relay stops and starts. The computer shows that it has no connection, and
/// comes back by itself. Devices at home sync meanwhile.
#[test]
fn a_computer_comes_back_to_a_relay_that_stopped() {
    on_app_runtime(async {
        let at = AtRelay::new();
        let computer = at.computer().await;
        let phone = at.phone_of(&computer, &TestPhone::new()).await;
        computer_shows(&computer, ComputerAtRelay::Running).await;

        at.relay.answer_computers(RelayAnswers::Unreachable);
        at.relay.restart();
        computer_shows(&computer, ComputerAtRelay::NotConnected).await;
        syncs(&computer, &phone, "While the relay is away").await;

        at.relay.answer_computers(RelayAnswers::Well);
        // The computer doubles its wait up to a minute.
        at.clock.advance(Duration::from_secs(60));
        computer_shows(&computer, ComputerAtRelay::Running).await;

        phone.close().await;
        computer.close().await;
    });
}

/// What the relay says to the computer is what the computer shows.
#[test]
fn a_computer_shows_the_days_limit_and_a_block() {
    on_app_runtime(async {
        let at = AtRelay::new();
        let computer = at.computer().await;
        let phone = at.phone_of(&computer, &TestPhone::new()).await;
        stands(&phone, VouchStanding::Vouches).await;
        computer.move_away().await;
        let laptop = at.laptop().restored(&computer.restore_code().await).await;
        carried(&laptop).await;

        // The laptop hears that the computer isn't there, and says nothing of a relay.
        at.relay.answer_devices(RelayAnswers::Closes(4010, 0));
        at.relay.close_devices(&computer.key().await, 4012, 4_000_000_000);
        let until = SystemTime::UNIX_EPOCH + Duration::from_secs(4_000_000_000);
        computer_shows(&computer, ComputerAtRelay::OverLimit { until }).await;
        laptop.library.store().sync_now();
        shows(&laptop, |shown| shown.is_none()).await;
        laptop.close().await;
        phone.close().await;

        computer.keeping.set_relay(false).await.unwrap();
        computer_shows(&computer, ComputerAtRelay::Off).await;
        at.relay.answer_computers(RelayAnswers::Closes(4004, 0));
        computer.keeping.set_relay(true).await.unwrap();
        computer_shows(&computer, ComputerAtRelay::Blocked).await;
        computer.close().await;
    });
}

/// Two libraries on one phone vouch for their two computers with one key, and renew
/// at the same time, one after the other: the relay refuses a count that does not
/// rise.
#[test]
fn two_libraries_on_a_phone_share_its_key() {
    on_app_runtime(async {
        let at = AtRelay::new();
        let ends = at.vouches_last(180 * DAY);
        let (home, work) = (at.computer().await, at.computer_of_another_library().await);
        let first = at.phone_of(&home, &TestPhone::new()).await;
        stands(&first, VouchStanding::Vouches).await;
        let second = first.another_library().restored(&work.restore_code().await).await;
        stands(&second, VouchStanding::Vouches).await;
        assert_eq!(at.relay.take_heard_of_phones(), [ENROLLS, VOUCHES, VOUCHES]);
        let id = first.phone_id().await;

        let renewed = at.vouches_last(300 * DAY);
        at.clock.set(ends - 60 * DAY);
        for (computer, phone) in [(&home, &first), (&work, &second)] {
            let vouched = |shown: &Option<Relay>| {
                matches!(shown, Some(Relay::Device(DeviceAtRelay { vouch: Some(vouch), .. }))
                    if vouch.until == Some(renewed))
            };
            shows(phone, vouched).await;
            assert!(at.relay.vouch_of(&computer.key().await, id).is_some());
        }
        assert_eq!(at.relay.take_heard_of_phones(), [RENEWS, RENEWS]);

        second.close().await;
        first.close().await;
        work.close().await;
        home.close().await;
    });
}

/// The relay takes no more computers of the phone, which vouches for another one.
/// The phone says when it asks again, and vouches once a place is free.
#[test]
fn a_phone_with_too_many_computers_vouches_once_a_place_is_free() {
    on_app_runtime(async {
        let at = AtRelay::new();
        let (home, work) = (at.computer().await, at.computer_of_another_library().await);
        let first = at.phone_of(&home, &TestPhone::new()).await;
        stands(&first, VouchStanding::Vouches).await;
        at.relay.answer_phones([Some((4033, 0))]);
        let second = first.another_library().restored(&work.restore_code().await).await;
        let vouch = stands(&second, VouchStanding::TooManyComputers).await;
        syncs(&work, &second, "With too many computers").await;

        at.clock.set(vouch.next.expect("a time says when the phone asks again"));
        assert_eq!(stands(&second, VouchStanding::Vouches).await.next, None);

        second.close().await;
        first.close().await;
        work.close().await;
        home.close().await;
    });
}

/// The relay refuses the renewal for now. The vouch stands, and the phone renews it
/// at the time that the relay names.
#[test]
fn a_refusal_for_now_ends() {
    on_app_runtime(async {
        let at = AtRelay::new();
        let computer = at.computer().await;
        let ends = at.vouches_last(180 * DAY);
        let phone = at.phone_of(&computer, &TestPhone::new()).await;
        stands(&phone, VouchStanding::Vouches).await;

        let renewed = at.vouches_last(300 * DAY);
        let renews = ends - 60 * DAY;
        let until = renews + Duration::from_secs(1800);
        let seconds = until.duration_since(SystemTime::UNIX_EPOCH).unwrap().as_secs();
        at.relay.answer_phones([Some((4032, seconds))]);
        at.clock.set(renews);
        let vouch = stands(&phone, VouchStanding::NoAnswer).await;
        assert_eq!((vouch.until, vouch.next), (Some(ends), Some(until)));
        // A clock moved by days cuts off a pass that was under way, and sync then
        // waits.
        phone.retry().await;
        syncs(&computer, &phone, "While the relay refuses").await;

        at.clock.set(until);
        assert_eq!(stands(&phone, VouchStanding::Vouches).await.until, Some(renewed));

        phone.close().await;
        computer.close().await;
    });
}

/// A phone that can't reach the relay at all syncs, and vouches once it can.
#[test]
fn a_phone_that_does_not_reach_the_relay_syncs() {
    on_app_runtime(async {
        let at = AtRelay::new();
        let computer = at.computer().await;
        at.relay.answer_phone_connections(RelayAnswers::Unreachable);
        let phone = at.phone_of(&computer, &TestPhone::new()).await;
        let vouch = stands(&phone, VouchStanding::NoAnswer).await;
        syncs(&computer, &phone, "Without the relay").await;

        at.relay.answer_phone_connections(RelayAnswers::Well);
        at.clock.set(vouch.next.expect("a time says when the phone asks again"));
        stands(&phone, VouchStanding::Vouches).await;

        phone.close().await;
        computer.close().await;
    });
}

/// The relay refuses one attestation that it takes the next time.
#[test]
fn a_phone_attests_another_key_after_one_refusal() {
    on_app_runtime(async {
        let at = AtRelay::new();
        let computer = at.computer().await;
        at.relay.answer_phones([Some((4023, 0))]);
        let phone = at.phone_of(&computer, &TestPhone::new()).await;
        stands(&phone, VouchStanding::Vouches).await;
        assert_eq!(at.relay.take_heard_of_phones(), [ENROLLS, ENROLLS, VOUCHES]);

        phone.close().await;
        computer.close().await;
    });
}

/// The relay enrolled the key and its answer was lost. The phone asks the relay
/// what it has, and makes no second key.
#[test]
fn a_lost_answer_to_an_enrollment_costs_no_key() {
    on_app_runtime(async {
        let at = AtRelay::new();
        let computer = at.computer().await;
        at.relay.answer_phones([None]);
        let phone = at.phone_of(&computer, &TestPhone::new()).await;
        let vouch = stands(&phone, VouchStanding::NoAnswer).await;
        at.clock.set(vouch.next.expect("a time says when the phone asks again"));
        stands(&phone, VouchStanding::Vouches).await;
        assert_eq!(at.relay.take_heard_of_phones(), [ENROLLS, READS, VOUCHES]);

        phone.close().await;
        computer.close().await;
    });
}

/// The relay refuses a development build for good. The refusal holds after a new
/// launch and for a second library, which ask the relay nothing. Another version of
/// bae asks again.
#[test]
fn a_lasting_refusal_is_asked_about_again_after_an_update() {
    on_app_runtime(async {
        let at = AtRelay::new();
        let (home, work) = (at.computer().await, at.computer_of_another_library().await);
        let hardware = TestPhone::new();
        at.relay.answer_phones([Some((4025, 0))]);
        let first = at.phone_of(&home, &hardware).await;
        let vouch = stands(&first, VouchStanding::CannotAttest).await;
        assert_eq!((vouch.until, vouch.next), (None, None));
        syncs(&home, &first, "On a development build").await;

        let first = first.relaunched(&hardware, VERSION).await;
        first.sync().await;
        stands(&first, VouchStanding::CannotAttest).await;
        let second = first.another_library().restored(&work.restore_code().await).await;
        stands(&second, VouchStanding::CannotAttest).await;
        second.close().await;
        assert_eq!(at.relay.take_heard_of_phones(), [ENROLLS]);

        let first = first.relaunched(&hardware, "1.1").await;
        first.sync().await;
        stands(&first, VouchStanding::Vouches).await;
        assert_eq!(at.relay.take_heard_of_phones(), [ENROLLS, VOUCHES]);

        first.close().await;
        work.close().await;
        home.close().await;
    });
}

/// The relay refuses a phone for good, and the phone asks again 7 days later, while
/// the library stays open.
#[test]
fn a_lasting_refusal_is_asked_about_again_after_a_week() {
    on_app_runtime(async {
        let at = AtRelay::new();
        let computer = at.computer().await;
        at.relay.answer_phones([Some((4026, 0))]);
        let phone = at.phone_of(&computer, &TestPhone::new()).await;
        stands(&phone, VouchStanding::CannotAttest).await;
        assert_eq!(at.relay.tries("/enroll"), 1);

        at.clock.advance(7 * DAY);
        at.relay.until(|relay| relay.tries("/enroll") == 2).await;

        phone.close().await;
        computer.close().await;
    });
}

/// The app says that the phone can't attest a key. The next launch asks the app
/// again.
#[test]
fn a_phone_that_cannot_attest_is_asked_at_each_launch() {
    on_app_runtime(async {
        let at = AtRelay::new();
        let computer = at.computer().await;
        let hardware = TestPhone::new();
        hardware.answer(TestKeyAnswers::CannotAttest);
        let phone = at.phone_of(&computer, &hardware).await;
        stands(&phone, VouchStanding::CannotAttest).await;
        syncs(&computer, &phone, "On a phone that can't attest").await;

        hardware.answer(TestKeyAnswers::Well);
        let phone = phone.relaunched(&hardware, VERSION).await;
        phone.sync().await;
        stands(&phone, VouchStanding::Vouches).await;

        phone.close().await;
        computer.close().await;
    });
}

/// The maker of the phone's system revoked its keys, which the relay says at the
/// renewal. The phone syncs on.
#[test]
fn a_revoked_phone_vouches_no_more_and_syncs() {
    on_app_runtime(async {
        let at = AtRelay::new();
        let computer = at.computer().await;
        let ends = at.vouches_last(180 * DAY);
        let phone = at.phone_of(&computer, &TestPhone::new()).await;
        stands(&phone, VouchStanding::Vouches).await;

        at.relay.answer_phones([Some((4027, 0))]);
        at.clock.set(ends - 60 * DAY);
        assert_eq!(stands(&phone, VouchStanding::CannotAttest).await.until, None);
        // A clock moved by days cuts off a pass that was under way, and sync then
        // waits.
        phone.retry().await;
        syncs(&computer, &phone, "On a revoked phone").await;

        phone.close().await;
        computer.close().await;
    });
}

/// Ana removes the library from her phone and adds it again. The phone vouches at
/// once, with the key that it had.
#[test]
fn a_phone_that_left_and_came_back_vouches_with_the_same_key() {
    on_app_runtime(async {
        let at = AtRelay::in_real_time();
        let computer = at.computer().await;
        let _often = computer.device.library.store().sync_often(SYNC_OFTEN);
        let phone = at.phone_of(&computer, &TestPhone::new()).await;
        stands(&phone, VouchStanding::Vouches).await;
        let id = phone.phone_id().await;
        let again = phone.another_library();
        phone.library.manager().remove_library(&again.installation, &|_| ()).await.unwrap();
        drop(phone);

        let phone = paired(&computer.device, again).await;
        stands(&phone, VouchStanding::Vouches).await;
        assert_eq!(phone.phone_id().await, id);
        assert_eq!(at.relay.take_heard_of_phones(), [ENROLLS, VOUCHES, VOUCHES]);

        phone.close().await;
        computer.close().await;
    });
}

/// The person sets the library up again on the computer that keeps it. The relay
/// stays on, and carries the phone that is away from home.
#[test]
fn a_reset_of_the_computer_keeps_the_relay_on() {
    on_app_runtime(async {
        let at = AtRelay::new();
        let computer = at.computer().await;
        let phone = at.phone_of(&computer, &TestPhone::new()).await;
        stands(&phone, VouchStanding::Vouches).await;

        let computer = computer.closed().await.reset().await.opened().await;
        computer_shows(&computer, ComputerAtRelay::Running).await;
        computer.move_away().await;
        let laptop = at.laptop().restored(&computer.restore_code().await).await;
        carried(&laptop).await;

        laptop.close().await;
        phone.close().await;
        computer.close().await;
    });
}

/// A build that has no relay keeps the switch that another one saved as on. The
/// computer serves its addresses, and nobody hears of a relay.
#[test]
fn a_build_without_a_relay_serves_without_one() {
    on_app_runtime(async {
        let computer = KeepingComputer::new().await;
        computer.keeping.set_relay(true).await.unwrap();
        let laptop = NewDevice::new().restored(&computer.restore_code().await).await;
        assert_eq!(shows(&laptop, |_| true).await, None);
        assert_eq!(shows(&computer.device, |_| true).await, None);
        syncs(&computer, &laptop, "Without a relay").await;

        laptop.close().await;
        computer.close().await;
    });
}
