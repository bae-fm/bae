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
/// it finishes a removal an earlier run left with files to delete, else
/// lists this iPhone's libraries and opens the first, or shows the welcome
/// when it holds none. Each call it runs for a screen, such as opening,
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
        #if DEBUG
        let fixture = UITestFixture(
            path: AppRuntime.libraryFixtureForUITesting(environment: environment)
        )
        #endif
        return LibrarySessionOpener<AppHandle, IosServices.AppService>(
            makeHandle: { libraryId, opening in
                let restorePlayback = RestorePlayback.isOn
                #if DEBUG
                if let fixturePath = fixture.take() {
                    return try initAppOnFixture(
                        libraryId: libraryId,
                        restorePlayback: restorePlayback,
                        fixturePath: fixturePath,
                        host: host,
                        opening: opening
                    )
                }
                #endif
                return try wiring.openHandle(libraryId, restorePlayback, opening)
            },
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

    /// Find this iPhone's libraries and open the first, as the launch does.
    func start() async {
        guard case .loading(.findingLibraries) = screen, ready != nil else {
            return
        }
        watchForUnlock()
        await openDiscoveredOrOnboard()
    }

    /// Finish a removal an earlier run left with files to delete, else open
    /// the first library listed, or show the welcome when there is none. A
    /// removal that stopped before its store was deleted says so on the
    /// library that opens. A failed listing shows as a failure, not as an
    /// iPhone with no library, so the person isn't asked to restore a
    /// library that is already here; a cancelled one shows the welcome.
    func openDiscoveredOrOnboard() async {
        screen = .loading(.findingLibraries)
        var notice: DisplayError?
        let libraries: [BridgeLibrary]
        do {
            if let unfinished = try await host.unfinishedRemoval() {
                let failure = logger.failure("A library removal didn't finish", unfinished.error)
                if unfinished.filesRemain {
                    showRemovalIncomplete(unfinished)
                    return
                }
                notice = failure
            }
            libraries =
                try await host.initialLibraries(
                    uiTestDevice: uiTestDevice
                )
                .libraries
        }
        catch {
            guard let shown = logger.failure("Failed to list libraries", error) else {
                screen = .onboarding
                return
            }
            screen = .failed(ScreenFailure(step: .libraryList, error: shown))
            return
        }
        // Core lists the active library first.
        guard let first = libraries.first else {
            screen = .onboarding
            return
        }
        openListed(first, notice: notice)
    }

    /// Go on with a library a list shows: open it, or finish the reset,
    /// restore or removal of this iPhone's copy that stopped partway, which
    /// only then opens it. `notice` shows over the library once it opens.
    func openListed(_ library: BridgeLibrary, notice: DisplayError? = nil) {
        if let stopped = UnfinishedReplacement(library.state) {
            finish(libraryId: library.id, stopped: stopped)
        }
        else if case .deletionUnfinished = library.state {
            screen = .recovery(.deletionUnfinished(libraryId: library.id, nil))
        }
        else {
            openLibrary(library.id, notice: notice)
        }
    }

    /// Open `libraryId`, showing its steps, in place of the open library,
    /// which closes once the new one is up. A failed open shows the screen
    /// core's failure offers, or, after a switch, the library still open,
    /// which says why.
    func openLibrary(_ libraryId: String, notice: DisplayError? = nil) {
        if let current, current.libraryId == libraryId {
            screen = .libraryOpen(current)
            return
        }
        let progress = wiring.openProgress()
        screen = .opening(progress)
        opener.open(libraryId: libraryId, progress: progress) {
            [weak self] outcome in
            self?.apply(outcome, libraryId: libraryId, notice: notice)
        }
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
        let notices = [warning.flatMap { DisplayError($0) }, notice].compactMap { $0 }
        screen = .loading(.opening)
        opener.open(
            makeHandle: {
                try library.open(restorePlayback: RestorePlayback.isOn)
            }
        ) { [weak self] outcome in
            guard let self else { return }
            switch outcome {
            case .opened(let service):
                install(service, notices: notices)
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
            runCommand { await self.openDiscoveredOrOnboard() }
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

    private func apply(
        _ outcome: LibrarySessionOpener<AppHandle, IosServices.AppService>.Outcome,
        libraryId: String,
        notice: DisplayError?
    ) {
        switch outcome {
        case .opened(let service):
            lockedOpen = nil
            install(service, notices: notice.map { [$0] } ?? [])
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
            if let stopped = UnfinishedReplacement(openFailure: error) {
                finish(libraryId: libraryId, stopped: stopped)
                return
            }
            switch error {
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
    /// first, showing its steps, then show it, with `notices` over it in
    /// turn, after why closing the other failed.
    private func install(_ service: IosServices.AppService, notices: [DisplayError]) {
        let previous = current
        current = nil
        // The system's Now Playing controls drive one library at a time.
        previous?.deactivateMediaControls()
        runCommand { [self] in
            var shown = notices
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

    /// The device a UI test's launch that asks for a library stands for;
    /// nil for any other launch.
    private var uiTestDevice: String? {
        #if DEBUG
        AppRuntime.createsLibraryForUITesting(environment: environment)
            ? "UI Test iPhone" : nil
        #else
        nil
        #endif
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

    /// Finish a reset of `libraryId` that stopped partway, from what core
    /// kept, with no warning: the person accepted it when the reset began.
    /// A failed finish shows the screen that finishes it, with why.
    func finishReset(_ libraryId: String, from: BridgeStoredAt) async {
        await resetShowing(
            libraryId,
            from: from,
            failed: { .resetUnfinished(libraryId: libraryId, from: from, $0) },
            notice: nil
        ) { steps in
            // A reset under way goes on whatever is cancelled, so nothing
            // cancels this.
            try await host.resumeReplacement(
                libraryId: libraryId,
                by: .reset,
                setup: steps.setup,
                cancellation: BridgeCancellation()
            )
        }
    }

    /// Finish a reset that stopped partway once the provider refused the
    /// sign-in core kept for it: sign in again, then finish the reset through
    /// that sign-in. `failure` is what the screen showed, which it shows again
    /// when this call fails with nothing to show.
    func finishResetSignedIn(
        _ libraryId: String,
        from: BridgeStoredAt,
        after failure: ScreenFailure
    ) async {
        await resetShowing(
            libraryId,
            from: from,
            failed: { .resetUnfinished(libraryId: libraryId, from: from, $0 ?? failure) },
            notice: nil
        ) { steps in
            // Nothing cancels here: the person gives up a sign-in by closing
            // the provider's page.
            try await host.finishResetSignedIn(
                libraryId: libraryId,
                setup: steps.setup,
                cancellation: steps.cancellation
            )
        }
    }

    /// Finish the reset or restore of `libraryId` that stopped partway,
    /// which `stopped` names: a reset runs at once, and a restore on the screen
    /// that finishes it, which begins at once and takes the person's current
    /// restore code too.
    func finish(libraryId: String, stopped: UnfinishedReplacement) {
        switch stopped {
        case .reset(let from):
            runCommand { await self.finishReset(libraryId, from: from) }
        case .restore:
            screen = .recovery(.restoreUnfinished(libraryId: libraryId))
        }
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

    /// Leave a recovery screen without running its call: back to the open
    /// library, or to the welcome, since that library opens only once its
    /// call runs.
    func leaveRecovery() {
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
            await openDiscoveredOrOnboard()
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
            await openDiscoveredOrOnboard()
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
