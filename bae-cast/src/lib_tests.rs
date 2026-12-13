use super::*;
use crate::airplay::UnreadableSetting;
use crate::airplay_cast::airplay_pairing_failure;
use crate::test_library::{CastLibrary, ImportedRelease};
use bae_playback::renderer::{CodeAnswer, CodeRequest};
use bae_util::test_channels::HANG_GUARD;

/// Whether a browse is live right now — the gate the `cast_enabled` setting
/// exists to hold shut.
fn browsing(controller: &CastController) -> bool {
    controller.with_discovery(|discovery| match discovery {
        RendererDiscovery::Reported(reported) => reported.is_browsing(),
        RendererDiscovery::Builtin(_) => {
            panic!("the controller tests run over the reported device source")
        }
    })
}

/// Ask `controller` to browse for the picker, and wait until the ask is
/// decided: browsing starts once the setting is read.
pub(crate) fn start_discovery(runtime: &tokio::runtime::Runtime, controller: &Arc<CastController>) {
    start_discovery_for(runtime, controller, BrowsingFor::Picker);
}

/// Ask `controller` to browse for `asker`, and wait until the ask is decided.
fn start_discovery_for(
    runtime: &tokio::runtime::Runtime,
    controller: &Arc<CastController>,
    asker: BrowsingFor,
) {
    let mut decided = controller.browsing_decided.subscribe();
    decided.mark_unchanged();
    controller.clone().start_discovery(asker);
    runtime.block_on(decided.changed()).expect("the controller is alive");
}

/// Write the casting setting, and wait until the controller has applied it.
pub(crate) fn set_casting(
    runtime: &tokio::runtime::Runtime,
    controller: &CastController,
    library: &CastLibrary,
    enabled: bool,
) {
    let mut applied = controller.setting_applied.subscribe();
    runtime.block_on(library.preferences().set_cast_enabled(enabled)).unwrap();
    runtime
        .block_on(applied.wait_for(|applied| *applied == Some(enabled)))
        .expect("the setting watcher runs while the controller is alive");
}

/// A controller over a fresh library, on the runtime it returns, serving
/// casts on loopback. The `TestFolder` owns that library's files, so it must
/// outlive the controller.
///
/// Making it takes most of a cast test's 0.5 to 0.8 s: a runtime and the
/// app's library over a library that coven creates, and the controller's
/// loopback server. A cast test cannot start from less than a library, since
/// the controller reads the cast setting and the receivers from its tables.
pub(crate) fn test_controller(
    discovery: RendererDiscovery,
) -> (tokio::runtime::Runtime, Arc<CastController>, CastLibrary, bae_util::test_files::TestFolder) {
    test_controller_timing_replies_with(discovery, Arc::new(SocketTimer))
}

/// [`test_controller`], bounding the wait for an AirPlay receiver's first
/// reply with `reply_timer`.
pub(crate) fn test_controller_timing_replies_with(
    discovery: RendererDiscovery,
    reply_timer: Arc<dyn ReplyTimer>,
) -> (tokio::runtime::Runtime, Arc<CastController>, CastLibrary, bae_util::test_files::TestFolder) {
    let (runtime, library, tmp) = crate::test_library::runtime_with_cast_library();
    let controller = library.controller(
        runtime.handle().clone(),
        discovery,
        ServingNetwork::Loopback,
        ids(),
        device_secrets(&tmp),
        reply_timer,
    );
    (runtime, controller, library, tmp)
}

/// This device's keychain for a test: in memory, under `tmp`.
fn device_secrets(tmp: &bae_util::test_files::TestFolder) -> coven::Coven {
    coven::Coven::in_memory(tmp.path().join("device"))
}

/// The prompt of a cast that asks for no code: asking fails the test.
struct NoCodeAsked;

#[async_trait::async_trait]
impl CodePrompt for NoCodeAsked {
    async fn code(&self, request: CodeRequest) -> Result<CodeAnswer, bae_util::task_failure::Bug> {
        panic!("the cast asked for a code: {request:?}")
    }

    async fn owner_deciding(&self, deciding: bool) -> Result<(), bae_util::task_failure::Bug> {
        panic!("the cast told of an owner deciding: {deciding}")
    }
}

pub(crate) fn no_code() -> Arc<dyn CodePrompt> {
    Arc::new(NoCodeAsked)
}

/// A loopback port nothing listens on: bound to take a free port from the
/// OS, then released, so a connect to it is refused at once.
fn refusing_loopback_port() -> u16 {
    std::net::TcpListener::bind(("127.0.0.1", 0))
        .expect("bind a loopback port")
        .local_addr()
        .expect("read the bound port")
        .port()
}

/// A Cast service a host browser reports at `127.0.0.1:port`, so a connect
/// to it stays on this machine.
fn reported_cast_service(instance: &str, id: &str, port: u16) -> ReportedRenderer {
    ReportedRenderer {
        service_type: RendererServiceType::GoogleCast,
        instance_name: instance.to_string(),
        addr: "127.0.0.1".to_string(),
        port,
        txt: [("id", id), ("fn", instance), ("md", "Chromecast")]
            .into_iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect(),
    }
}

/// The gate the setting exists for: with casting off, asking to browse
/// starts no browse and asking to cast is refused outright — the UI hiding
/// its Cast control is a consequence, not the mechanism. Turning the setting
/// on makes the same two calls do their work. The gate is the controller's,
/// the same over either device source, so this runs over the reported one,
/// which holds no socket.
#[test]
fn discovery_and_casting_follow_the_cast_setting() {
    let (runtime, controller, library, _tmp) =
        test_controller(RendererDiscovery::reported(Vec::new()));

    assert!(
        !runtime.block_on(bae_preferences::preferences(library.store())).unwrap().cast_enabled,
        "casting is opt-in"
    );
    start_discovery(&runtime, &controller);
    assert!(!browsing(&controller), "casting is off: nothing may browse");
    assert!(
        matches!(
            runtime.block_on(controller.cast_to("some-device", no_code())),
            Err(CastError::Disabled)
        ),
        "casting is off: a session must be refused"
    );

    runtime.block_on(library.preferences().set_cast_enabled(true)).unwrap();
    start_discovery(&runtime, &controller);
    assert!(browsing(&controller), "casting is on: browsing may run");
    // No device was reported, so the request reaches the device lookup and
    // fails there rather than at the gate.
    assert!(matches!(
        runtime.block_on(controller.cast_to("some-device", no_code())),
        Err(CastError::DeviceNotFound)
    ));

    controller.stop_discovery(BrowsingFor::Picker);
}

/// The picker closing while the setting is still being read leaves nothing
/// browsing: the stop is not undone by the read that finishes after it.
#[test]
fn a_stop_before_the_setting_is_read_wins() {
    let (runtime, controller, library, _tmp) =
        test_controller(RendererDiscovery::reported(Vec::new()));
    runtime.block_on(library.preferences().set_cast_enabled(true)).unwrap();

    let mut decided = controller.browsing_decided.subscribe();
    decided.mark_unchanged();
    controller.clone().start_discovery(BrowsingFor::Picker);
    controller.stop_discovery(BrowsingFor::Picker);
    runtime.block_on(decided.changed()).expect("the controller is alive");
    assert!(!browsing(&controller), "the picker closed: nothing browses");
}

/// Turning the setting off while browsing stops it, rather than leaving the
/// browse running until the picker happens to close. The controller's own
/// watcher does this, so writing the setting is all a caller has to do.
#[test]
fn turning_casting_off_stops_browsing() {
    let (runtime, controller, library, _tmp) =
        test_controller(RendererDiscovery::reported(Vec::new()));

    runtime.block_on(library.preferences().set_cast_enabled(true)).unwrap();
    start_discovery(&runtime, &controller);
    assert!(browsing(&controller));

    let mut applied = controller.setting_applied.subscribe();
    runtime
        .block_on(applied.wait_for(|applied| *applied == Some(true)))
        .expect("the setting watcher runs while the controller is alive");
    runtime.block_on(library.preferences().set_cast_enabled(false)).unwrap();
    runtime
        .block_on(applied.wait_for(|applied| *applied == Some(false)))
        .expect("the setting watcher runs while the controller is alive");
    assert!(!browsing(&controller), "casting turned off: the watcher stopped browsing");
}

/// The Casting settings page browses while it is open, the same as the
/// picker, and either closing leaves the other's browse running: it ends with
/// the last of them.
#[test]
fn browsing_runs_while_the_settings_page_or_the_picker_is_open() {
    let (runtime, controller, library, _tmp) =
        test_controller(RendererDiscovery::reported(Vec::new()));
    set_casting(&runtime, &controller, &library, true);

    start_discovery_for(&runtime, &controller, BrowsingFor::SettingsPage);
    assert!(browsing(&controller), "the page is open: bae browses");

    start_discovery_for(&runtime, &controller, BrowsingFor::Picker);
    controller.stop_discovery(BrowsingFor::Picker);
    assert!(browsing(&controller), "the picker closed, the page is still open");

    start_discovery_for(&runtime, &controller, BrowsingFor::Picker);
    controller.stop_discovery(BrowsingFor::SettingsPage);
    assert!(browsing(&controller), "the page closed, the picker is still open");

    controller.stop_discovery(BrowsingFor::Picker);
    assert!(!browsing(&controller), "both closed: nothing browses");
}

/// A second place opening joins the browse running: it doesn't start a new
/// one, so what the first has found stays listed.
#[test]
fn a_second_place_opening_keeps_what_the_browse_found() {
    let (runtime, controller, library, _tmp) =
        test_controller(RendererDiscovery::reported(Vec::new()));
    set_casting(&runtime, &controller, &library, true);
    start_discovery_for(&runtime, &controller, BrowsingFor::SettingsPage);
    controller.renderer_found(reported_cast_service("Kitchen", "cast-1", 8009));

    start_discovery_for(&runtime, &controller, BrowsingFor::Picker);

    assert_eq!(controller.devices().len(), 1);
}

/// Casting turned off with the page still open stops the browse, and turning
/// it back on browses again, whichever order the page and the setting answer
/// in.
#[test]
fn casting_turned_off_and_on_follows_the_open_page() {
    let (runtime, controller, library, _tmp) =
        test_controller(RendererDiscovery::reported(Vec::new()));
    set_casting(&runtime, &controller, &library, true);
    start_discovery_for(&runtime, &controller, BrowsingFor::SettingsPage);

    set_casting(&runtime, &controller, &library, false);
    assert!(!browsing(&controller), "casting is off: nothing may browse");

    set_casting(&runtime, &controller, &library, true);
    assert!(browsing(&controller), "casting is on and the page is open");

    controller.stop_discovery(BrowsingFor::SettingsPage);
}

/// The reported path: a host that browses for bae pushes what its browser
/// resolved, and the picker's list follows — appearing on a report, gone on a
/// loss. Reports are refused while casting is off, exactly as browsing is, so
/// the setting is one gate rather than one per device source.
#[test]
fn reported_devices_follow_the_host_browser_and_the_cast_setting() {
    let (runtime, controller, library, _tmp) =
        test_controller(RendererDiscovery::reported(Vec::new()));

    let port = refusing_loopback_port();
    start_discovery(&runtime, &controller);
    controller.renderer_found(reported_cast_service("Kitchen", "cast-1", port));
    assert!(
        controller.devices().is_empty(),
        "casting is off: nothing browses and no report is taken"
    );

    runtime.block_on(library.preferences().set_cast_enabled(true)).unwrap();
    start_discovery(&runtime, &controller);
    controller.renderer_found(reported_cast_service("Kitchen", "cast-1", port));
    controller.renderer_found(reported_cast_service("Study", "cast-2", port));
    assert_eq!(
        controller.devices().iter().map(|device| device.name.as_str()).collect::<Vec<_>>(),
        vec!["Kitchen", "Study"],
        "a reported service is a device the picker can cast to"
    );

    controller.renderer_lost(RendererServiceType::GoogleCast, "Kitchen");
    assert_eq!(
        controller.devices().iter().map(|device| device.name.as_str()).collect::<Vec<_>>(),
        vec!["Study"],
        "a service the host's browser lost leaves the picker"
    );

    // Casting to a reported device reaches the real connect, which the
    // loopback port refuses, rather than stopping at the gate.
    let cast = runtime.block_on(controller.cast_to("cast-2", no_code()));
    assert!(matches!(cast, Err(CastError::Connect(_))), "{cast:?}");
}

/// A Chromecast on loopback that takes the connection and never answers it,
/// so a cast to it stays connecting until the test lets go of it.
struct SilentReceiver {
    port: u16,
    taken: std::sync::mpsc::Receiver<std::net::TcpStream>,
}

impl SilentReceiver {
    fn listen() -> Self {
        let listener = std::net::TcpListener::bind(("127.0.0.1", 0)).expect("bind a loopback port");
        let port = listener.local_addr().expect("read the bound port").port();
        let (took, taken) = std::sync::mpsc::channel();
        bae_util::test_spawn::thread(move || {
            let (connection, _) =
                listener.accept().expect("the receiver takes the cast's connection");
            took.send(connection).expect("the test waits for the cast to connect");
        });
        Self { port, taken }
    }

    /// Wait until a cast is connecting to it, and hold that connection.
    fn connecting(&self) -> std::net::TcpStream {
        self.taken.recv_timeout(HANG_GUARD).expect("the cast connects to the receiver")
    }
}

/// Casting on, the picker open, and a silent Chromecast `cast-1` listed.
fn controller_with_silent_receiver() -> (
    tokio::runtime::Runtime,
    Arc<CastController>,
    CastLibrary,
    bae_util::test_files::TestFolder,
    SilentReceiver,
) {
    let (runtime, controller, library, tmp) =
        test_controller(RendererDiscovery::reported(Vec::new()));
    set_casting(&runtime, &controller, &library, true);
    start_discovery(&runtime, &controller);
    let receiver = SilentReceiver::listen();
    controller.renderer_found(reported_cast_service("Kitchen", "cast-1", receiver.port));
    (runtime, controller, library, tmp, receiver)
}

/// Cast to `device_id` on the runtime, for the test to call off meanwhile.
fn cast_in_background(
    runtime: &tokio::runtime::Runtime,
    controller: &Arc<CastController>,
    device_id: &'static str,
) -> tokio::task::JoinHandle<Result<(), CastError>> {
    let controller = controller.clone();
    bae_util::test_spawn::task_on(runtime.handle(), async move {
        controller.cast_to(device_id, no_code()).await
    })
}

/// What the cast `call` ended with, once the receiver it was connecting to
/// lets go: a connect still waiting on the receiver fails then.
fn ended_after_letting_go(
    runtime: &tokio::runtime::Runtime,
    call: tokio::task::JoinHandle<Result<(), CastError>>,
    connection: std::net::TcpStream,
) -> Result<(), CastError> {
    drop(connection);
    runtime
        .block_on(async { tokio::time::timeout(HANG_GUARD, call).await })
        .expect("the cast ends")
        .expect("the cast's task runs to its end")
}

/// Stopping casting while a cast connects calls that cast off: it can no
/// longer move playback, and its caller hears it was called off, not a
/// failure.
#[test]
fn stopping_casting_calls_off_a_cast_still_connecting() {
    let (runtime, controller, _library, _tmp, receiver) = controller_with_silent_receiver();
    let call = cast_in_background(&runtime, &controller, "cast-1");
    let connection = receiver.connecting();

    controller.stop_casting();

    let cast = ended_after_letting_go(&runtime, call, connection);
    assert!(matches!(cast, Err(CastError::CalledOff)), "{cast:?}");
}

/// Turning casting off while a cast connects calls that cast off, the way it
/// ends a session already playing.
#[test]
fn turning_casting_off_calls_off_a_cast_still_connecting() {
    let (runtime, controller, library, _tmp, receiver) = controller_with_silent_receiver();
    let call = cast_in_background(&runtime, &controller, "cast-1");
    let connection = receiver.connecting();

    set_casting(&runtime, &controller, &library, false);

    let cast = ended_after_letting_go(&runtime, call, connection);
    assert!(matches!(cast, Err(CastError::CalledOff)), "{cast:?}");
}

/// A second cast started while the first connects calls the first off: only
/// the receiver picked last can take playback.
#[test]
fn a_newer_cast_calls_off_the_one_still_connecting() {
    let (runtime, controller, _library, _tmp, receiver) = controller_with_silent_receiver();
    let refusing = refusing_loopback_port();
    controller.renderer_found(reported_cast_service("Study", "cast-2", refusing));
    let first = cast_in_background(&runtime, &controller, "cast-1");
    let connection = receiver.connecting();

    let second = runtime.block_on(controller.cast_to("cast-2", no_code()));
    assert!(matches!(second, Err(CastError::Connect(_))), "{second:?}");

    let first = ended_after_letting_go(&runtime, first, connection);
    assert!(matches!(first, Err(CastError::CalledOff)), "{first:?}");
}

/// Discovery writes the receivers it finds and removes the ones it loses.
#[cfg(feature = "discovery-test")]
#[test]
fn discovery_writes_the_receivers_the_library_found() {
    let (runtime, controller, library, _tmp) =
        test_controller(RendererDiscovery::reported(Vec::new()));
    let store = library.store();
    let listed = LiveValues::new(
        store.subscribe(DiscoveredReceiverValuesParams {}).process(|rows| {
            Ok(rows
                .into_iter()
                .map(|row| bae_playback::renderer::CastReceiver::from(row.receiver))
                .collect::<Vec<_>>())
        }),
        CancellationToken::new(),
        Diagnostics::noop().bug_sink(),
        store.undelivered_changes(),
    );
    let until_listed = |names: &[&str]| {
        runtime.block_on(async {
            tokio::time::timeout(HANG_GUARD, async {
                loop {
                    let list = listed.next().await.expect("the picker's list reads");
                    let shown: Vec<_> =
                        list.iter().map(|receiver| receiver.name.as_str()).collect();
                    if shown == names {
                        return list;
                    }
                }
            })
            .await
            .unwrap_or_else(|_| panic!("the picker lists {names:?}"))
        })
    };
    until_listed(&[]);

    runtime.block_on(library.preferences().set_cast_enabled(true)).unwrap();
    start_discovery(&runtime, &controller);
    let port = refusing_loopback_port();
    controller.renderer_found(reported_cast_service("Study", "cast-2", port));
    controller.renderer_found(reported_cast_service("Kitchen", "cast-1", port));
    let list = until_listed(&["Kitchen", "Study"]);
    assert_eq!(
        list[0],
        bae_playback::renderer::CastReceiver {
            id: "cast-1".to_string(),
            name: "Kitchen".to_string(),
            kind: bae_playback::renderer::RendererKind::Cast,
            model: Some("Chromecast".to_string()),
            address: "127.0.0.1".to_string(),
            takes_volume: true,
        }
    );

    controller.renderer_lost(RendererServiceType::GoogleCast, "Kitchen");
    until_listed(&["Study"]);
}

#[test]
fn session_server_start_does_not_reenter_the_owned_runtime() {
    let (runtime, controller, _library, _tmp) =
        test_controller(RendererDiscovery::reported(Vec::new()));

    runtime.block_on(async {
        controller
            .ensure_server(RendererFlavor::Cast)
            .await
            .expect("server starts from the controller runtime");
    });
    assert!(
        controller.server.lock().unwrap().is_some(),
        "the controller holds the server it started"
    );
}

/// The id source a sink builds its sessions' ids from.
fn ids() -> coven::IdSourceRef {
    Arc::new(coven::SequentialIds::new())
}

/// A receiver advertising a setting bae can't read is refused before any
/// connection is attempted, with the setting named in the error.
#[test]
fn an_unreadable_airplay_advertisement_is_refused() {
    let (runtime, controller, library, _tmp) =
        test_controller(RendererDiscovery::reported(Vec::new()));
    set_casting(&runtime, &controller, &library, true);
    start_discovery(&runtime, &controller);
    // A port that refuses connections: a cast that connected would fail
    // otherwise.
    controller.renderer_found(reported_airplay2_service(
        "AA01",
        refusing_loopback_port(),
        "garbage",
    ));
    let error = runtime
        .block_on(controller.cast_to("AA01", no_code()))
        .expect_err("an unreadable advertisement builds no sink");
    let unreadable =
        UnreadableSetting { key: "features".to_string(), raw: Some("garbage".to_string()) };
    assert!(
        matches!(&error, CastError::AirPlayUnreadableSettings(setting) if *setting == unreadable),
        "{error:?}"
    );
    assert!(error.to_string().contains("\"garbage\""));
}

/// An AirPlay 2 receiver that advertises no status flags pairs with the
/// password-less transient pairing whatever its other feature bits.
#[test]
fn an_airplay2_receiver_without_bit_48_and_without_flags_pairs_transiently() {
    // Unified media control (bit 38) without CoreUtils pairing (bit 48).
    let (cast, _, _runtime) =
        cast_to_scripted_airplay2(airplay::fake_receiver::PairSetupScript::Complete, "0x0,0x40");
    cast.expect("the receiver paired transiently");
}

/// A receiver whose AirPlay advertisement says it plays only from people in its
/// home, its home's admins, or its owner is refused by its own reason before
/// bae connects anywhere.
#[test]
fn a_restricted_receiver_is_refused_without_connecting() {
    let (runtime, controller, library, _tmp) =
        test_controller(RendererDiscovery::reported(Vec::new()));
    set_casting(&runtime, &controller, &library, true);
    start_discovery(&runtime, &controller);
    // A port that refuses connections: a cast that connected would fail with
    // `Connect`, not with its access refusal.
    let port = refusing_loopback_port();
    for (id, restriction, expected) in [
        ("AA01", ("acl", "1"), "AA01 plays only from people in its home"),
        ("AA02", ("acl", "2"), "AA02 plays only from its home's admins"),
        ("AA03", ("act", "2"), "AA03 plays only from the account it is set up with"),
    ] {
        controller.renderer_found(ReportedRenderer {
            service_type: RendererServiceType::AirPlay,
            instance_name: id.to_string(),
            addr: "127.0.0.1".to_string(),
            port,
            txt: [("deviceid", id), ("features", "0x0,0x10000"), restriction]
                .into_iter()
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect(),
        });
        let error = runtime
            .block_on(controller.cast_to(id, no_code()))
            .expect_err("a restricted receiver is refused");
        assert_eq!(error.to_string(), expected);
    }
}

/// An AirPlay 2 service a host browser reports at `127.0.0.1:port` with
/// `features`, asking for nothing before pairing.
fn reported_airplay2_service(id: &str, port: u16, features: &str) -> ReportedRenderer {
    ReportedRenderer {
        service_type: RendererServiceType::AirPlay,
        instance_name: id.to_string(),
        addr: "127.0.0.1".to_string(),
        port,
        txt: [("deviceid", id), ("features", features)]
            .into_iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect(),
    }
}

/// Cast to a scripted AirPlay 2 receiver `AA01` on loopback, with casting on.
/// Returns what the cast ended with, and the progress feed it was subscribed
/// to before it started.
fn cast_to_scripted_airplay2(
    script: airplay::fake_receiver::PairSetupScript,
    features: &str,
) -> (Result<(), CastError>, bae_playback::PlaybackProgressFeed, tokio::runtime::Runtime) {
    let (runtime, controller, library, _tmp) =
        test_controller(RendererDiscovery::reported(Vec::new()));
    set_casting(&runtime, &controller, &library, true);
    start_discovery(&runtime, &controller);
    let port = airplay::fake_receiver::listen_for_pair_setup(script);
    controller.renderer_found(reported_airplay2_service("AA01", port, features));
    let progress = library.playback().subscribe_progress();
    let cast = runtime.block_on(controller.cast_to("AA01", no_code()));
    (cast, progress, runtime)
}

/// A receiver pairing with another device says so.
#[test]
fn a_receiver_busy_pairing_with_another_device_says_it_is_busy() {
    let (cast, _, _runtime) = cast_to_scripted_airplay2(
        airplay::fake_receiver::PairSetupScript::ErrorInM2(0x07),
        "0x0,0x10000",
    );
    assert!(
        matches!(&cast, Err(CastError::AirPlayBusy { receiver }) if receiver == "AA01"),
        "{cast:?}"
    );
}

/// A receiver that takes the connection and closes it mid-pairing is one bae
/// couldn't reach, not one that refused.
#[test]
fn a_receiver_that_closes_the_connection_mid_pairing_is_unreachable() {
    let (cast, _, _runtime) = cast_to_scripted_airplay2(
        airplay::fake_receiver::PairSetupScript::DropAfterM2,
        "0x0,0x10000",
    );
    assert!(matches!(cast, Err(CastError::AirPlayUnreachable { .. })), "{cast:?}");
}

/// A receiver that answers every pairing step is handed to playback.
#[test]
fn a_receiver_that_pairs_is_handed_to_playback() {
    let (cast, mut progress, runtime) =
        cast_to_scripted_airplay2(airplay::fake_receiver::PairSetupScript::Complete, "0x0,0x10000");
    cast.expect("the receiver paired");
    runtime.block_on(async {
        tokio::time::timeout(HANG_GUARD, async {
            while let Some(event) = progress.recv().await {
                if matches!(
                    event,
                    PlaybackProgress::RemoteStatusChanged { remote: RemotePlayback::On(_) }
                ) {
                    return;
                }
            }
            panic!("the progress feed ended before playback moved to the receiver");
        })
        .await
        .expect("playback moves to the receiver");
    });
}

/// Each way a receiver can refuse pair-setup reaches the person as its own
/// error, so no HomeKit code is lost between the receiver and the cast.
#[test]
fn every_pairing_refusal_has_its_own_cast_error() {
    use crate::airplay::ap2_session::Ap2Error;
    use crate::airplay::pairing::{HomeKitError, PairingError};
    let refused = |error: HomeKitError| {
        airplay_pairing_failure(Ap2Error::Pairing(PairingError::Receiver(error)), "Kitchen")
    };
    assert!(matches!(refused(HomeKitError::MaxTries), CastError::AirPlayLockedOut { .. }));
    assert!(matches!(refused(HomeKitError::Busy), CastError::AirPlayBusy { .. }));
    assert!(matches!(
        refused(HomeKitError::BackOff { seconds: 30 }),
        CastError::AirPlayBackOff { seconds: 30, .. }
    ));
    assert!(matches!(refused(HomeKitError::Unavailable), CastError::AirPlayNotPairing { .. }));
    assert!(matches!(
        refused(HomeKitError::MaxPeers),
        CastError::AirPlayFull { receiver } if receiver == "Kitchen"
    ));
    for error in [HomeKitError::Unknown, HomeKitError::Authentication, HomeKitError::Other(9)] {
        assert!(matches!(refused(error), CastError::AirPlayPairingFailed { .. }), "{error:?}");
    }

    // A reply that doesn't check out is a failed pairing.
    let malformed = airplay_pairing_failure(
        Ap2Error::Pairing(PairingError::InvalidField("salt length")),
        "Kitchen",
    );
    assert!(matches!(malformed, CastError::AirPlayPairingFailed { .. }), "{malformed:?}");

    // A step refused with a status and no HomeKit error names the POST.
    let rejected = airplay_pairing_failure(
        Ap2Error::Rejected { step: "/pair-setup M3", status: 500 },
        "Kitchen",
    );
    assert!(
        matches!(&rejected, CastError::AirPlayPairingFailed { detail, .. } if detail.contains("/pair-setup M3") && detail.contains("500")),
        "{rejected:?}"
    );

    // A connection that fails or times out is unreachable, whatever it was doing.
    for kind in [
        std::io::ErrorKind::ConnectionRefused,
        std::io::ErrorKind::TimedOut,
        std::io::ErrorKind::UnexpectedEof,
    ] {
        let unreachable =
            airplay_pairing_failure(Ap2Error::Io(std::io::Error::from(kind)), "Kitchen");
        assert!(matches!(unreachable, CastError::AirPlayUnreachable { .. }), "{kind:?}");
    }
}

/// A controller no one holds is gone, and its tasks with it: none of them
/// holds it, so dropping the last handle ends it and drops the set that
/// aborts them.
/// Closing calls off a cast still connecting and stops the session server,
/// and a cast asked for afterwards is called off before it connects.
#[test]
fn a_closed_controller_serves_nothing_and_takes_no_cast() {
    let (runtime, controller, _library, _tmp, receiver) = controller_with_silent_receiver();
    runtime.block_on(controller.ensure_server(RendererFlavor::Cast)).expect("the server starts");
    let call = cast_in_background(&runtime, &controller, "cast-1");
    let connection = receiver.connecting();

    runtime.block_on(controller.close());

    let cast = ended_after_letting_go(&runtime, call, connection);
    assert!(matches!(cast, Err(CastError::CalledOff)), "{cast:?}");
    assert!(controller.server.lock().unwrap().is_none());
    let output: &dyn CastOutput = controller.as_ref();
    let later = runtime.block_on(output.cast_to("cast-1", no_code()));
    assert!(matches!(later, Err(CastStartError::CalledOff)), "{later:?}");
}

#[test]
fn dropping_the_controller_ends_it_and_its_tasks() {
    let (runtime, controller, _library, _tmp) =
        test_controller(RendererDiscovery::reported(Vec::new()));
    let weak = Arc::downgrade(&controller);
    // The controller's own watch closes when the controller drops: a task
    // writing a list may hold it until that write ends.
    let mut decided = controller.browsing_decided.subscribe();
    drop(controller);
    runtime.block_on(async {
        tokio::time::timeout(HANG_GUARD, decided.wait_for(|_| false))
            .await
            .expect("no task keeps the dropped controller alive")
            .expect_err("nothing but the controller's drop ends the wait");
    });
    assert!(weak.upgrade().is_none());
}

/// The first LOAD the receiver is sent after `fake` last returned from this.
/// The type of every message it read on the way is added to `seen`.
async fn next_load(
    fake: &mut cast::fake_receiver::FakeReceiver,
    seen: &mut Vec<String>,
) -> serde_json::Value {
    loop {
        let received = fake.next_received().await;
        seen.push(received.kind().to_string());
        if received.kind() == "LOAD" {
            return received.payload;
        }
    }
}

/// A two-track release cast to a fake Chromecast, playing its first track: the
/// runtime, the library, the receiver and the messages it was sent up to the
/// first track's LOAD.
struct CastToFake {
    runtime: tokio::runtime::Runtime,
    open: CastLibrary,
    fake: cast::fake_receiver::FakeReceiver,
    seen: Vec<String>,
    track_ids: Vec<String>,
    first_load: serde_json::Value,
    _controller: Arc<CastController>,
    _device: bae_util::test_files::TestFolder,
    _album_dir: bae_util::test_files::TestFolder,
    _library_files: bae_util::test_files::TestFolder,
}

fn cast_a_release_to_a_fake_chromecast() -> CastToFake {
    let (runtime, open, library_files) = crate::test_library::runtime_with_cast_library();
    let device = bae_util::test_files::TestFolder::new();
    let ImportedRelease { release_id, track_ids, album_dir } =
        runtime.block_on(open.import_release(
            bae_catalogs::test_releases::discogs_test_release(
                "cast-queue",
                "Album Title",
                &[("Track One", "0:10"), ("Track Two", "0:10")],
            ),
            |dir| {
                dir.write(
                    "01 Track One.flac",
                    bae_import::test_fixtures::tagged_flac_bytes("Track One"),
                );
                dir.write(
                    "02 Track Two.flac",
                    bae_import::test_fixtures::tagged_flac_bytes("Track Two"),
                );
            },
        ));
    let controller = open.controller(
        runtime.handle().clone(),
        RendererDiscovery::reported(Vec::new()),
        ServingNetwork::Loopback,
        ids(),
        device_secrets(&device),
        Arc::new(SocketTimer),
    );
    set_casting(&runtime, &controller, &open, true);
    start_discovery(&runtime, &controller);
    let (mut fake, port) = runtime.block_on(cast::fake_receiver::FakeReceiver::serve_tls(true));
    controller.renderer_found(reported_cast_service("Kitchen", "cast-1", port));

    runtime
        .block_on(controller.cast_to("cast-1", no_code()))
        .expect("the receiver launches its app");
    runtime
        .block_on(open.playback().play_release(release_id, None, false))
        .expect("the release plays");
    let mut seen = Vec::new();
    let first_load = runtime.block_on(next_load(&mut fake, &mut seen));
    CastToFake {
        runtime,
        open,
        fake,
        seen,
        track_ids,
        first_load,
        _controller: controller,
        _device: device,
        _album_dir: album_dir,
        _library_files: library_files,
    }
}

/// A cast to a Chromecast plays the queue through bae's Cast client: the
/// first track is loaded with its stream URL, and when the receiver says the
/// track finished, the next track is loaded. The receiver is never asked for
/// its status: it says it.
#[test]
fn a_cast_loads_the_queue_into_the_receiver_and_follows_it_to_the_next_track() {
    let mut cast = cast_a_release_to_a_fake_chromecast();
    let first_url = cast.first_load["media"]["contentId"].as_str().expect("a stream URL");
    assert!(first_url.contains(&format!("/track/{}?", cast.track_ids[0])), "{first_url}");

    cast.fake.finish_track();
    let second = cast.runtime.block_on(next_load(&mut cast.fake, &mut cast.seen));
    let second_url = second["media"]["contentId"].as_str().expect("a stream URL");
    assert!(second_url.contains(&format!("/track/{}?", cast.track_ids[1])), "{second_url}");
    assert!(
        !cast.seen.iter().any(|kind| kind == "GET_STATUS"),
        "the receiver was asked for its status: {:?}",
        cast.seen
    );
}

/// A pause from the Chromecast's own buttons, or another sender's, reaches
/// playback without bae asking: the queue shows Paused.
#[test]
fn a_pause_from_the_chromecast_shows_as_paused() {
    let mut cast = cast_a_release_to_a_fake_chromecast();
    let mut progress = cast.open.playback().subscribe_progress();

    cast.fake.another_sender_pauses();
    let paused = cast.runtime.block_on(bae_util::test_channels::next_matching(
        &mut progress,
        HANG_GUARD,
        |event| match event {
            PlaybackProgress::StateChanged {
                state: bae_playback::PlaybackState::Paused { .. },
            } => Some(()),
            _ => None,
        },
    ));

    assert!(paused.is_some(), "playback never showed the pause the device made");
    while let Some(received) = cast.fake.try_received() {
        cast.seen.push(received.kind().to_string());
    }
    assert!(!cast.seen.iter().any(|kind| kind == "GET_STATUS"), "{:?}", cast.seen);
}
