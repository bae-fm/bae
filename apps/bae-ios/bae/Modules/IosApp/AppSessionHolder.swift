import BaeKit
import BaeKitConcurrency
import BaeKitServices
import BaeKitStore
import Foundation
import IosServices
import UIKit
import os.log

private let logger = Logger.bae("AppSessionHolder")

/// The app's one open library and what the app shows around it. At launch
/// core opens the first library on this iPhone, and the app shows the screen
/// of what core answers. Each call it runs for a screen, such as opening,
/// closing, removing or resetting a library, shows its steps and ends in a
/// screen.
@MainActor
@Observable
public final class AppSessionHolder {
    private(set) var screen: AppScreen

    /// The library on screen, once the app has finished opening it.
    var displayedLibrary: IosServices.AppService? {
        guard case .libraryOpen(let service) = screen else { return nil }
        return service
    }

    /// The open library; a session stops being current before it starts
    /// closing.
    @ObservationIgnored
    private(set) var current: IosServices.AppService?
    /// What a launch that brought the host up gives the screens; nil after
    /// a launch that stopped, which shows only its failure.
    @ObservationIgnored
    let ready: ReadyLaunch?
    @ObservationIgnored
    let launchProblems: LaunchProblems
    @ObservationIgnored
    let bugReports: BugReports
    @ObservationIgnored
    private let diagnostics: BridgeDiagnostics
    /// Where UIKit posts what happens to the app, such as that it went to
    /// the background.
    @ObservationIgnored
    private let notifications: NotificationCenter
    /// What keeps iOS from suspending bae while work runs in the background.
    @ObservationIgnored
    private let backgroundTasks: BackgroundTasks
    @ObservationIgnored
    private let backgroundTelemetry: BackgroundTelemetry
    /// Tells core when the app becomes active; nil after a launch that
    /// stopped, which has no core to tell.
    @ObservationIgnored
    private let cameToFront: CameToFront?
    @ObservationIgnored
    private let mediaControlService = MediaControlService()
    /// The library whose open the keychain refused while this iPhone was
    /// locked, which opens again once it unlocks; nil while none waits.
    @ObservationIgnored
    private var lockedOpen: String?
    @ObservationIgnored
    private var unlockObserver: (any NSObjectProtocol)?
    /// The wait for core to decide the open library's copy is behind.
    @ObservationIgnored
    private let copyResetWait = CancellableTaskSlot()
    /// Gives back the open library's cached memory; nil while no library is
    /// open.
    @ObservationIgnored
    private var memoryRelease: MemoryRelease?
    /// The library the welcome asks to remove once it lists it, after the
    /// open library closed for that; the welcome takes it as it shows.
    @ObservationIgnored
    private var removalRequest: String?
    /// Why closing a library failed, shown over the screen that follows the
    /// close until the person dismisses it. The open library shows it in
    /// its own messages instead.
    var closeFailure: DisplayError?
    @ObservationIgnored
    private lazy var opener: LibrarySessionOpener<AppHandle, IosServices.AppService> = {
        let launch = runningLaunch
        let host = launch.host
        let wiring = launch.wiring
        return LibrarySessionOpener<AppHandle, IosServices.AppService>(
            makeService: { [diagnostics, bugReports, mediaControlService] handle, config, seed in
                IosServices.AppService(
                    appHandle: handle,
                    mediaControlService: mediaControlService,
                    diagnostics: diagnostics,
                    bugReports: bugReports,
                    config: config,
                    seed: seed,
                    host: host,
                    unanswered: wiring.unanswered
                )
            }
        )
    }()
    /// The process's environment, which names a UI test's launch.
    @ObservationIgnored
    private let environment: [String: String]

    /// `setup` is the welcome's library setup, which a test over a fake host
    /// gives with `wiring`.
    public init(
        launch: AppLaunch,
        environment: [String: String],
        diagnostics: BridgeDiagnostics,
        bugReports: BugReports,
        notifications: NotificationCenter,
        backgroundTasks: BackgroundTasks,
        wiring: HostWiring? = nil,
        setup: LibrarySetup? = nil
    ) {
        self.environment = environment
        self.diagnostics = diagnostics
        self.notifications = notifications
        self.backgroundTasks = backgroundTasks
        backgroundTelemetry = BackgroundTelemetry(
            diagnostics: diagnostics,
            notifications: notifications,
            backgroundTasks: backgroundTasks
        )
        self.bugReports = bugReports
        switch launch {
        case .ready(let host, let problems):
            let wiring =
                wiring ?? .live(host: host, bugReporter: bugReports)
            ready = ReadyLaunch(
                host: host,
                wiring: wiring,
                setup: setup
                    ?? LibrarySetup.live(
                        host: host,
                        deviceName: Self.deviceName,
                        bugReporter: bugReports,
                        wiring: wiring
                    ),
                removals: LibraryRemovals.live(host: host, wiring: wiring)
            )
            cameToFront = CameToFront(host: host, notifications: notifications)
            launchProblems = problems
            screen = .loading(.findingLibraries)
        case .failed(let failure):
            ready = nil
            cameToFront = nil
            launchProblems = .none
            screen = .failed(failure)
        }
    }

    /// The launch that brought up the host for library calls.
    private var runningLaunch: ReadyLaunch {
        guard let ready else {
            preconditionFailure("only a ready launch runs library calls")
        }
        return ready
    }

    private var host: BridgeHost { runningLaunch.host }
    private var wiring: HostWiring { runningLaunch.wiring }

    /// The name this iPhone joins a library under.
    static var deviceName: String { UIDevice.current.name }

    /// Start the app, once.
    func start() {
        guard case .loading(.findingLibraries) = screen, ready != nil else {
            return
        }
        watchForUnlock()
        openFirstLibrary()
    }

    /// Start as core says: open the first library on this iPhone, or show the
    /// screen of what keeps one from opening.
    func openFirstLibrary() {
        let loading = wiring.loading()
        opener.start(
            on: host,
            restorePlayback: RestorePlayback.isOn,
            loading: loading,
            onWork: { [weak self] in self?.show($0, of: loading) },
            onStarted: { [weak self] in self?.apply($0) }
        )
    }

    /// Go on with a library a list shows: open it, or finish the removal of
    /// this iPhone's copy that stopped partway.
    func openListed(_ library: BridgeLibrary) {
        if case .deletionUnfinished = library.state {
            screen = .recovery(.deletionUnfinished(libraryId: library.id, nil))
        }
        else {
            openLibrary(library.id)
        }
    }

    /// Show the screen of `work`, which core runs for `loading`'s call.
    private func show(_ work: BridgeStartWork, of loading: LibraryLoading) {
        switch work {
        case .findingLibraries:
            if case .loading(.findingLibraries) = screen { return }
            screen = .loading(.findingLibraries)
        case .opening:
            if case .opening(let shown) = screen, shown === loading.openProgress { return }
            screen = .opening(loading.openProgress)
        case .finishingReset(let from):
            screen = .resetting(loading.resetSteps, from: from)
        case .finishingRestore(let libraryId):
            screen = .recovery(
                .restoreUnfinished(
                    RestoreFinishing(
                        libraryId: libraryId,
                        loading: loading,
                        openAgain: openAgain(libraryId)
                    )
                )
            )
        }
    }

    /// Opens `libraryId` again from the screen that finishes its restore.
    private func openAgain(_ libraryId: String) -> @MainActor () -> Void {
        { [weak self] in self?.openLibrary(libraryId) }
    }

    /// Open `libraryId`, its unfinished reset or restore finished first,
    /// showing its steps, in place of the open library, which closes once the
    /// new one is up. A failed open shows the screen core's failure offers,
    /// or, after a switch, the library still open, which says why.
    func openLibrary(_ libraryId: String) {
        if let current, current.libraryId == libraryId {
            screen = .libraryOpen(current)
            return
        }
        let loading = wiring.loading()
        opener.open(
            libraryId: libraryId,
            on: host,
            restorePlayback: RestorePlayback.isOn,
            loading: loading,
            onWork: { [weak self] in self?.show($0, of: loading) },
            onOutcome: { [weak self] in self?.apply($0, libraryId: libraryId) }
        )
    }

    /// Open what a restore, a join or a device reset produced, on the store
    /// it carries, which is never opened again by id. `warning` is what a
    /// restore or join that finished partly reported, and `notice` what to
    /// tell the person once the library opens; the warning shows first.
    func openBootstrapped(
        _ library: OpenedLibrary,
        warning: BridgeError?,
        notice: DisplayError?
    ) {
        let libraryId = library.libraryId()
        screen = .loading(.opening)
        opener.open(
            library,
            warning: warning,
            restorePlayback: RestorePlayback.isOn
        ) { [weak self] outcome in
            guard let self else { return }
            switch outcome {
            case .opened(let service, let warning):
                install(service, warning: warning, notice: notice)
            case .superseded:
                logger.debug("The restored library's open was superseded")
            case .keychainLocked:
                showFailedBootstrappedOpen(
                    libraryId,
                    DisplayError(
                        line: localizedCoreString("core.error.keyring.locked")
                    )
                )
            case .failed(let error, let cleanup):
                logger.failure("Failed to open the restored library", error)
                showFailedBootstrappedOpen(
                    libraryId,
                    reportFailedOpen(error, cleanup: cleanup)
                )
            }
        }
    }

    /// Open `library` in place of the open one, as the Libraries screen
    /// does.
    func switchLibrary(_ library: BridgeLibrary) {
        guard current?.libraryId != library.id else { return }
        openListed(library)
    }

    /// Run the failed step again: open the library again, or list the
    /// libraries again.
    func retry(_ failure: ScreenFailure) {
        switch failure.step {
        case .libraryOpen(let libraryId):
            openLibrary(libraryId)
        case .libraryList:
            openFirstLibrary()
        case .startup, .secureStorage, .deviceReset, .removal:
            preconditionFailure("only an open or a listing offers Retry here")
        }
    }

    /// The open library, or the welcome when none is open.
    var openOrOnboarding: AppScreen {
        current.map { .libraryOpen($0) } ?? .onboarding
    }
}

// MARK: - Removing from the welcome

/// What closes the open library to remove it, and what the welcome reads and
/// reports of a removal.
extension AppSessionHolder {
    /// Close the open library and show the welcome, which asks to remove
    /// it as it shows: removing the open library closes it first.
    func leaveLibrary() {
        guard let open = current else {
            preconditionFailure("only an open library is left")
        }
        current = nil
        runCommand { [self] in
            closeFailure = await closeShowing(open)
            removalRequest = open.libraryId
            screen = .onboarding
        }
    }

    /// A removal from where the welcome lists libraries left the store but
    /// not this iPhone's files for it: the screen that finishes deleting
    /// them.
    func showRemovalIncomplete(_ removal: BridgeUnfinishedRemoval) {
        screen = .removalIncomplete(
            DisplayError(removal.error),
            canRetry: removal.canRetry
        )
    }

    /// The library the welcome asks to remove as it shows, once: after the
    /// open library closed for that, and nil after the welcome took it.
    func takeRemovalRequest() -> String? {
        defer { removalRequest = nil }
        return removalRequest
    }
}

// MARK: - Opening and closing

/// What an open's outcome shows, and the steps that make a session the open
/// library and close it.
extension AppSessionHolder {
    /// What the screens of `service`, the open library, ask of the app
    /// around it.
    private func sessionActions(for service: IosServices.AppService) -> SessionActions {
        let libraryId = service.libraryId
        return SessionActions(
            listLibraries: { [host] in
                try await host.listLibraries()
            },
            switchLibrary: { [weak self] in self?.switchLibrary($0) },
            prepareDeviceReset: { [weak self] in
                guard let self else {
                    preconditionFailure("the app outlives its libraries")
                }
                return try prepareDeviceReset(libraryId)
            },
            resetDevice: { [weak self] reset, from in
                self?
                    .runCommand {
                        await self?
                            .resetDevice(
                                libraryId,
                                from: from,
                                reset: reset,
                                notice: nil
                            )
                    }
            },
            restoreFromCode: { [weak self] in self?.restoreOver(libraryId, warning: $0) },
            leaveLibrary: { [weak self] in self?.leaveLibrary() },
            signInAgain: service.signInAgain
        )
    }

    private typealias OpenOutcome =
        LibrarySessionOpener<AppHandle, IosServices.AppService>.Outcome

    /// Show what starting the app came to. A removal that stopped before its
    /// store was deleted says so on the library that opens. A failed listing
    /// shows as a failure, not as an iPhone with no library, so the person
    /// isn't asked to restore a library that is already here; a cancelled one
    /// shows the welcome.
    private func apply(_ started: LibraryStartup<OpenOutcome>) {
        let notice = started.notRemoved
            .flatMap {
                logger.failure("A library removal didn't finish", $0.error)
            }
        switch started.answer {
        case .removalUnfinished(let removal):
            logger.failure("A library removal didn't finish", removal.error)
            showRemovalIncomplete(removal)
        case .librariesNotFound(let error):
            screen =
                logger.failure("Failed to find the libraries", error)
                .map { .failed(ScreenFailure(step: .libraryList, error: $0)) } ?? .onboarding
        case .noLibrary:
            screen = .onboarding
        case .unreadable(let libraryId, let error):
            showFailedOpen(
                libraryId,
                logger.failure("\(libraryId) can't be read", error),
                offer: .nothing
            )
        case .library(let libraryId, let outcome):
            apply(outcome, libraryId: libraryId, notice: notice)
        case .superseded:
            logger.debug("A newer open took the start's place")
        }
    }

    /// Show what opening `libraryId` came to. `notice` shows once it opens,
    /// and `shownBefore` is the failure that shows again when a finishing of a
    /// reset stopped with nothing to show: the person closed the sign-in page.
    private func apply(
        _ outcome: OpenOutcome,
        libraryId: String,
        notice: DisplayError? = nil,
        shownBefore: ScreenFailure? = nil
    ) {
        switch outcome {
        case .opened(let service, let warning):
            lockedOpen = nil
            install(service, warning: warning, notice: notice)
        case .keychainLocked:
            lockedOpen = libraryId
            showFailedOpen(
                libraryId,
                DisplayError(
                    line: localizedCoreString("core.error.keyring.locked")
                ),
                offer: .nothing
            )
        case .superseded:
            logger.debug("Library open superseded before it could land")
        case .failed(let error, let cleanup):
            logger.failure("Failed to open \(libraryId)", error)
            switch error {
            case BridgeOpenError.ResetUnfinished(let from, let error):
                let failure = ScreenFailure(resetFrom: from, failedWith: error, notice: nil)
                screen = .recovery(
                    .resetUnfinished(
                        libraryId: libraryId,
                        from: from,
                        failure ?? shownBefore
                    )
                )
            case BridgeOpenError.RestoreUnfinished(let error):
                showStoppedRestore(of: libraryId, by: error)
            case BridgeOpenError.ResetOffered(let from, let error):
                showFailedOpen(libraryId, DisplayError(error), offer: .reset(from: from))
            case BridgeOpenError.DeletionUnfinished(let error):
                showFailedOpen(libraryId, DisplayError(error), offer: .finishRemoval)
            default:
                showFailedOpen(
                    libraryId,
                    reportFailedOpen(error, cleanup: cleanup),
                    offer: .nothing
                )
            }
        }
    }

    /// Show the code screen with why finishing the restore of `libraryId`
    /// stopped: the one that showed the finishing, when it did.
    private func showStoppedRestore(of libraryId: String, by error: BridgeError) {
        if case .recovery(.restoreUnfinished(let finishing)) = screen,
            finishing.libraryId == libraryId
        {
            finishing.stop(with: error)
            return
        }
        screen = .recovery(
            .restoreUnfinished(
                RestoreFinishing(
                    libraryId: libraryId,
                    stoppedWith: error,
                    openAgain: openAgain(libraryId)
                )
            )
        )
    }

    /// Give what a failed open's screen shows: why the open failed, or why
    /// closing what it had acquired failed when the open's failure has nothing
    /// to show. With no library open, this also raises the alert of the
    /// close's failure when the screen shows the open's.
    private func reportFailedOpen(
        _ error: Error,
        cleanup: Error?
    ) -> DisplayError? {
        let failure = DisplayError(error)
        let closeFailed = cleanup.flatMap { DisplayError($0) }
        guard let failure else { return closeFailed }
        if current == nil, let closeFailed {
            closeFailure = closeFailed
        }
        return failure
    }

    /// What the app offers after a failed open, as core's failure says.
    private enum OpenFailureOffer {
        /// A reset, which loads the library again from where it is stored.
        case reset(from: BridgeStoredAt)
        case finishRemoval
        case nothing
    }

    /// Show `shown`, why opening `libraryId` failed, on the screen `offer`
    /// names: the reset's offer, the removal's finish, or else the library
    /// still open, which says why, or the failure with Retry. A failure core
    /// says has nothing to show leaves the open library or the welcome.
    private func showFailedOpen(
        _ libraryId: String,
        _ shown: DisplayError?,
        offer: OpenFailureOffer
    ) {
        guard let shown else {
            screen = openOrOnboarding
            return
        }
        let failure = ScreenFailure(
            step: .libraryOpen(libraryId: libraryId),
            error: shown
        )
        switch offer {
        case .reset(let from):
            screen = .recovery(
                .resetOffered(libraryId: libraryId, from: from, failure)
            )
        case .finishRemoval:
            screen = .recovery(.deletionUnfinished(libraryId: libraryId, nil))
        case .nothing:
            if let current {
                screen = .libraryOpen(current)
                current.showError(shown)
            }
            else {
                screen = .failed(failure)
            }
        }
    }

    private func showFailedBootstrappedOpen(
        _ libraryId: String,
        _ shown: DisplayError?
    ) {
        guard let shown else {
            screen = openOrOnboarding
            return
        }
        screen = .failed(
            ScreenFailure(step: .libraryOpen(libraryId: libraryId), error: shown)
        )
    }

    /// Make `service` the open library in place of any other, which closes
    /// first, showing its steps, then show it, with why closing the other
    /// failed, `warning` and `notice` over it in turn.
    private func install(
        _ service: IosServices.AppService,
        warning: BridgeError?,
        notice: DisplayError?
    ) {
        let previous = current
        current = nil
        // The system's Now Playing controls drive one library at a time.
        previous?.deactivateMediaControls()
        runCommand { [self] in
            var shown = [warning.flatMap { DisplayError($0) }, notice].compactMap { $0 }
            if let previous, let failure = await closeShowing(previous) {
                shown.insert(failure, at: 0)
            }
            current = service
            // What the open library starts to read and wait for goes on after
            // this command.
            UnansweredCommand.apart {
                service.wireUp(actions: sessionActions(for: service))
                waitForCopyReset(service)
                memoryRelease = MemoryRelease(
                    release: service.releaseMemory,
                    bugReports: bugReports,
                    notifications: notifications,
                    backgroundTasks: backgroundTasks,
                    counting: wiring.unanswered
                )
            }
            screen = .libraryOpen(service)
            for notice in shown {
                service.showError(notice)
            }
        }
    }

    /// Close `open`, showing its steps until it has closed, and return why
    /// closing failed, for the caller to show over the screen that follows.
    /// The library is closed whether or not closing it fails.
    func closeShowing(_ open: IosServices.AppService) async -> DisplayError? {
        copyResetWait.cancel()
        memoryRelease?.stop()
        memoryRelease = nil
        let steps = wiring.closingSteps()
        screen = .closing(steps, .closing)
        do {
            try await open.close(showing: steps)
            return nil
        }
        catch {
            return logger.failure("Failed to close \(open.libraryId)", error)
        }
    }

    /// Wait for core to decide that `service`'s copy is behind and must
    /// reset (`AppService.waitForCopyReset`), and run the reset.
    private func waitForCopyReset(_ service: IosServices.AppService) {
        let libraryId = service.libraryId
        service.waitForCopyReset(in: copyResetWait) { [weak self] reset in
            // The reset runs as a command of its own: closing the library
            // ends this wait.
            self?.runCommand { await self?.resetCopyBehind(libraryId, reset: reset) }
        }
    }

    /// Whether the full player slides in and out (`AppRuntime`).
    var animatesFullPlayer: Bool {
        AppRuntime.animatesFullPlayer(environment: environment)
    }

    /// Open the library the keychain refused once this iPhone unlocks.
    private func watchForUnlock() {
        guard unlockObserver == nil else { return }
        unlockObserver = notifications.addObserver(
            forName: UIApplication.protectedDataDidBecomeAvailableNotification,
            object: nil,
            queue: .main
        ) { [weak self] _ in
            MainActor.assumeIsolated {
                guard let self, let libraryId = self.lockedOpen else { return }
                self.lockedOpen = nil
                self.openLibrary(libraryId)
            }
        }
    }
}

// MARK: - Recovery

/// The calls that recover a library that didn't open or can't sync:
/// resetting this iPhone's copy, restoring it with the person's current
/// restore code, finishing either when it stopped partway, and finishing a
/// removal.
extension AppSessionHolder {
    /// The reset for `libraryId`, whose warning the caller shows before
    /// confirming it.
    func prepareDeviceReset(_ libraryId: String) throws -> BridgeDeviceReset {
        try host.prepareDeviceReset(
            libraryId: libraryId,
            deviceName: Self.deviceName
        )
    }

    /// Reset this iPhone's copy after the person accepted `reset`'s warning, or
    /// without one when core decided it: the open session of that library
    /// closes first, then coven loads the library again `from` where it is
    /// stored, under a new device id, and `notice`, when there is one, shows over it. A
    /// failed reset shows the screen that offers it, with why, and keeps
    /// `notice` for the next try.
    func resetDevice(
        _ libraryId: String,
        from: BridgeStoredAt,
        reset: BridgeDeviceReset,
        notice: DisplayError?
    ) async {
        if let open = current, open.libraryId == libraryId {
            current = nil
            closeFailure = await closeShowing(open)
        }
        await resetShowing(
            libraryId,
            from: from,
            failed: { .resetOffered(libraryId: libraryId, from: from, $0) },
            notice: notice
        ) { steps in
            try await reset.confirm(setup: steps.setup)
        }
    }

    /// Reset as `resetDevice` does once the provider refused the sign-in core
    /// kept: sign in again to the provider of the library's location, then
    /// reset through that sign-in. `failure` is what the screen showed, with
    /// the notice the reset is to show, and the screen shows it again when
    /// this call fails with nothing to show, as when the person closed the
    /// sign-in page.
    func resetDeviceSignedIn(
        _ libraryId: String,
        from: BridgeStoredAt,
        reset: BridgeDeviceReset,
        after failure: ScreenFailure
    ) async {
        await resetShowing(
            libraryId,
            from: from,
            failed: { .resetOffered(libraryId: libraryId, from: from, $0 ?? failure) },
            notice: failure.resetNotice
        ) { steps in
            // Nothing cancels here: the person gives up a sign-in by closing
            // the provider's page.
            try await reset.confirmSignedIn(
                setup: steps.setup,
                cancellation: steps.cancellation
            )
        }
    }

    /// Core decided `reset`: another installation uses this iPhone's id and
    /// this copy is the one behind. Reset `libraryId` at once, without the
    /// warning; once the library opens again, the reset's notice names the
    /// edits and files this copy had not sent and did not keep.
    func resetCopyBehind(_ libraryId: String, reset: BridgeCopyReset) async {
        logger.info(
            "Another installation uses this device's id; resetting \(libraryId) at once"
        )
        let notice = reset.notice.map { DisplayError(line: $0.text) }
        let prepared: BridgeDeviceReset
        do {
            prepared = try prepareDeviceReset(libraryId)
        }
        catch {
            logger.failure("Preparing the reset of \(libraryId) failed", error)
            if let open = current, open.libraryId == libraryId {
                current = nil
                closeFailure = await closeShowing(open)
            }
            screen = .recovery(
                .resetOffered(
                    libraryId: libraryId,
                    from: reset.from,
                    ScreenFailure(
                        resetFrom: reset.from,
                        failedWith: error,
                        notice: notice
                    )
                )
            )
            return
        }
        await resetDevice(
            libraryId,
            from: reset.from,
            reset: prepared,
            notice: notice
        )
    }

    /// Finish a reset that stopped partway once the provider refused the
    /// sign-in core kept for it: sign in again, finish the reset through that
    /// sign-in, which loads the library `from` where it is stored, and open
    /// it. `failure` is what the screen showed, which it shows again when this
    /// call fails with nothing to show. Nothing cancels here: the person gives
    /// up a sign-in by closing the provider's page.
    func finishResetSignedIn(
        _ libraryId: String,
        from: BridgeStoredAt,
        after failure: ScreenFailure
    ) {
        let loading = wiring.loading()
        opener.finishResetSignedIn(
            libraryId: libraryId,
            from: from,
            on: host,
            restorePlayback: RestorePlayback.isOn,
            loading: loading,
            onWork: { [weak self] in self?.show($0, of: loading) },
            onOutcome: { [weak self] in
                self?.apply($0, libraryId: libraryId, shownBefore: failure)
            }
        )
    }

    /// Close the open library `libraryId` and offer restoring it over this
    /// iPhone's copy with the person's current restore code, after another
    /// of their devices made it. The screen says `warning`, what the restore
    /// does to the copy.
    func restoreOver(_ libraryId: String, warning: BridgeMessage) {
        guard let open = current, open.libraryId == libraryId else {
            preconditionFailure("the Sync page asks for a restore only while its library is open")
        }
        current = nil
        runCommand { [self] in
            closeFailure = await closeShowing(open)
            screen = .recovery(.restoreOffered(libraryId: libraryId, warning: warning))
        }
    }

    /// Run `command`, a command a press sends core, in the count that the
    /// library's host gives the screens.
    func runCommand(_ command: @escaping @MainActor () async -> Void) {
        UnansweredCommand.task(counting: wiring.unanswered, command)
    }

    /// Leave a recovery screen without running its call, or give up the
    /// restore that it finishes: back to the open library, or to the welcome,
    /// since that library opens only once its call runs.
    func leaveRecovery() {
        opener.cancel()
        screen = openOrOnboarding
    }

    /// Finish removing `libraryId`, whose removal stopped partway: core tells
    /// the library's other devices this one left, if it hadn't, then deletes
    /// its copy. Then the next library opens, or the welcome shows. A
    /// failure stays on the screen that finishes it, with why.
    func finishDeletion(_ libraryId: String) async {
        let steps = wiring.closingSteps()
        screen = .closing(steps, .removing)
        let removal: BridgeLibraryRemoval
        do {
            removal = try await host.finishDeletion(
                libraryId: libraryId,
                closing: steps.closing
            )
        }
        catch {
            let failure = logger.failure("Finishing the removal of \(libraryId) failed", error)
            screen = .recovery(
                .deletionUnfinished(
                    libraryId: libraryId,
                    ScreenFailure(step: .removal, error: failure)
                )
            )
            return
        }
        switch removal {
        case .removed:
            openFirstLibrary()
        case .unfinished(let leftover):
            logger.failure("\(libraryId) left its store but its files remain", leftover.error)
            showRemovalIncomplete(leftover)
        }
    }

    /// Finish deleting the files of libraries that already left their
    /// stores, then go on as the launch does.
    func retryRemoval() async {
        let steps = wiring.setupSteps()
        screen = .finishingRemovals(steps)
        let finished: BridgeLibraryRemoval
        do {
            finished = try await host.finishRemovals(setup: steps.setup)
        }
        catch {
            // Only the wait for core's answer throws, so the files are
            // still to finish.
            let failure = logger.failure("Finishing the library removal failed", error)
            screen = .removalIncomplete(failure, canRetry: true)
            return
        }
        switch finished {
        case .removed:
            openFirstLibrary()
        case .unfinished(let leftover):
            logger.failure("Finishing the library removal failed", leftover.error)
            showRemovalIncomplete(leftover)
        }
    }

    /// Run `reset` on `libraryId`, which loads it again `from` where it is
    /// stored, showing where the reset stands, and open what it
    /// produced, with `notice` over it. A failed reset shows `failed` with
    /// why.
    private func resetShowing(
        _ libraryId: String,
        from: BridgeStoredAt,
        failed: (ScreenFailure?) -> Recovery,
        notice: DisplayError?,
        reset: (DeviceResetSteps) async throws -> BridgeBootstrapResult
    ) async {
        let steps = wiring.resetSteps()
        screen = .resetting(steps, from: from)
        let result: BridgeBootstrapResult
        do {
            result = try await reset(steps)
        }
        catch {
            steps.stop()
            logger.failure("Resetting \(libraryId) failed", error)
            screen = .recovery(
                failed(
                    ScreenFailure(
                        resetFrom: from,
                        failedWith: error,
                        notice: notice
                    )
                )
            )
            return
        }
        steps.stop()
        switch result {
        case .opened(let library):
            openBootstrapped(library, warning: nil, notice: notice)
        case .published(let library, let warning):
            openBootstrapped(library, warning: warning, notice: notice)
        case .declined, .joinRequestSent, .callUnderWay, .savedCodeRemoved:
            preconditionFailure(
                "a device reset reads no code and runs on a library this iPhone lists"
            )
        }
    }
}
