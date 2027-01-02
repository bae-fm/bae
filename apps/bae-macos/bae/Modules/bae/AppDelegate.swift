import AppKit
import BaeKit
import BaeKitConcurrency
import BaeKitServices
import BaeKitStore
import BaeKitViews
import MacComponents
import MacServices
import SettingsWindow
import WelcomeScreen
import os.log

@MainActor
@Observable
final class AppDelegate: NSObject, NSApplicationDelegate {
    let runtime: AppRuntime
    let scannerCamera: ScannerCamera
    /// The app's one bug reporter, which everything that reports a bug takes
    /// from here.
    @ObservationIgnored
    let bugReports: BugReports
    /// The preferences that keep whether opening a library restores its
    /// playback.
    @ObservationIgnored
    let restorePreferences: UserDefaults
    /// Where Copy Library ID puts the ID.
    @ObservationIgnored
    let pasteboard: NSPasteboard
    private(set) var applicationServices: ApplicationServices?
    var librarySession: LibrarySession?
    /// The session's library, its close included.
    var appService: AppService? { librarySession?.service }
    /// The library whose pages the Settings and Storage Manager windows show:
    /// none once its close starts. A write that fails during the close then
    /// shows in the app's alert, and not on a page that goes with the library.
    var sideWindowsService: AppService? {
        guard let librarySession, !librarySession.isClosing else { return nil }
        return librarySession.service
    }
    var requiredApplicationServices: ApplicationServices {
        guard let applicationServices else {
            preconditionFailure(
                "Application services are unavailable in the inert app host"
            )
        }
        return applicationServices
    }
    var uiStore = UiStore()
    var screen: AppScreen = .loading(.findingLibraries) {
        didSet {
            // Another screen takes the first screen's place, which ends its
            // step.
            if case .home = screen {
            }
            else {
                firstScreenStep = WelcomeStep()
            }
            takeInOpenedFolders()
        }
    }
    /// The folders macOS opened with the app that it has yet to take in, which
    /// wait while the screen is loading.
    @ObservationIgnored
    var openedFolders: [URL] = []
    /// The library open in flight by id, whose steps the loading screen
    /// shows; nil while nothing opens one.
    var openProgress: LibraryOpenProgress?
    /// The setup call in flight before any library opens, such as a dev
    /// reset, whose steps the loading screen shows; nil while none runs.
    var setupSteps: LibrarySetupSteps?
    var loadError: LoadError?
    /// What launch found wrong. Set once, at launch, and kept for the run
    /// whatever opens or fails after.
    var launchProblems = LaunchProblems.none
    /// The step of the first screen's welcome. A new one takes its place when
    /// another screen shows or the primary window closes.
    var firstScreenStep = WelcomeStep()
    /// Whether a library is open, so the window shows its shell in place of
    /// the bootstrap screens.
    var hasShell: Bool { appService != nil }
    /// The step of the welcome in the Add library sheet, while the sheet shows
    /// over an open library.
    var addLibrarySheet: WelcomeStep?
    /// This device's libraries as last listed, for the File → Open Library
    /// submenu and the Previous Library and Next Library commands.
    private(set) var libraryListing = BridgeLibraryListing(
        libraries: [],
        hasLibraries: false,
        activeNeighbors: nil
    ) {
        didSet { openLibraryMenu.show(libraryListing.libraries) }
    }
    /// The Rename Library sheet's state while it is open.
    var renameLibrarySheet: RenameLibrarySheetState?
    /// The shared open sequence; each open ends in an `Outcome` this delegate
    /// applies.
    @ObservationIgnored
    private lazy var opener: LibrarySessionOpener<AppHandle, AppService> = {
        LibrarySessionOpener<AppHandle, AppService>(
            makeService: { [weak self] handle, config, seed in
                guard let self else {
                    preconditionFailure("AppDelegate outlives its opener")
                }
                return self.makeService(
                    handle: handle,
                    uiStore: self.uiStore,
                    config: config,
                    seed: seed
                )
            }
        )
    }()
    /// In-flight library-list reload, cancelled when a newer one supersedes it.
    private let reloadSlot = CancellableTaskSlot()
    /// The read of the name that Rename Library opens on, cancelled when a
    /// newer one starts and on library close.
    private let renameReadSlot = CancellableTaskSlot()
    /// In-flight device reset.
    private let resetSlot = CancellableTaskSlot()
    /// The open library's wait for core to decide that its copy is behind and
    /// must reset.
    private let copyResetSlot = CancellableTaskSlot()
    /// The one graceful shutdown that Close and Quit share.
    @ObservationIgnored
    private let shutdownCoordinator =
        LibraryShutdownCoordinator<AppService>()
    /// Each window while it is open; closing one lets it go, and opening it
    /// again builds it anew.
    @ObservationIgnored
    var mainWindow: MainWindowController?
    @ObservationIgnored
    var settingsWindow: HostingWindowController?
    @ObservationIgnored
    var storageManagerWindow: HostingWindowController?
    /// The stack of modal panels that every window of the app presents its
    /// alerts and layers on.
    @ObservationIgnored
    let modalWindows: ModalWindows
    /// The main menu's File ▸ Open Library.
    @ObservationIgnored
    let openLibraryMenu = OpenLibraryMenu()
    /// Makes the primary window.
    @ObservationIgnored
    let makeMainWindow: MakeMainWindow

    /// Makes the primary window over a delegate, which calls `onClose` as it
    /// closes.
    typealias MakeMainWindow =
        @MainActor (AppDelegate, _ onClose: @escaping () -> Void)
        -> MainWindowController

    override convenience init() {
        self.init(runtime: AppRuntime(environment: baeAppProcessEnvironment))
    }

    init(
        runtime: AppRuntime,
        scannerCamera: @escaping ScannerCamera = MacQRScanner.openCamera,
        coreReporter: any BridgeBugReporter = CoreBugReporter(),
        restorePreferences: UserDefaults = .standard,
        pasteboard: NSPasteboard = .general,
        startCrashReporting: () -> Void = {
            BaeCrashReporting.configure(edition: baeAppEdition)
        },
        makeApplicationServices: (any BridgeBugReporter, BugReports)
            -> ApplicationServices = {
                ApplicationServices(coreReporter: $0, bugReports: $1)
            },
        makeMainWindow: @escaping MakeMainWindow = AppDelegate.primaryWindow
    ) {
        self.runtime = runtime
        self.scannerCamera = scannerCamera
        self.restorePreferences = restorePreferences
        self.pasteboard = pasteboard
        let bugReports = BugReports(coreReporter)
        self.bugReports = bugReports
        self.makeMainWindow = makeMainWindow
        modalWindows = ModalWindows(bugReporter: bugReports)
        if runtime.startsApplicationServices {
            // First, because building the services can stop the process, and
            // the crash reporter records only a stop that follows its start.
            startCrashReporting()
            applicationServices = makeApplicationServices(
                coreReporter,
                bugReports
            )
        }
        else {
            applicationServices = nil
        }
        super.init()
    }
}

extension AppDelegate {
    // MARK: - Library lifecycle

    /// Open Rename Library on the library's name as it stands now.
    func presentRenameLibrary() {
        guard let appService else {
            preconditionFailure("Rename Library is disabled without a library")
        }
        let libraryId = appService.libraryId
        let names = appService.libraryNameStore
        let unanswered = requiredApplicationServices.wiring.unanswered
        // The read is a command of the press: it counts as unanswered from
        // this call until the sheet's state is set, except while its call
        // waits in a fake core for the answer that the test hands on. The
        // live wiring has no shared count, so the read then feeds the
        // process's total.
        renameReadSlot.replace(
            "name read of \(libraryId)",
            counting: unanswered,
            work: { try await names.current() },
            onSuccess: { name in
                self.renameLibrarySheet = RenameLibrarySheetState(
                    id: libraryId,
                    newName: name
                )
            },
            onError: {
                let what = "Failed to read the name of \(libraryId)"
                if let shown = baeAppLogger.failure(what, $0) {
                    appService.showError(shown)
                }
            }
        )
    }

    /// Start as core says: open the first of this Mac's libraries, or show
    /// the screen of what keeps one from opening.
    func loadInitialState() {
        let loading = requiredApplicationServices.wiring.loading()
        opener.start(
            on: requiredApplicationServices.host,
            restorePlayback: restorePreferences.restoresPlaybackOnLaunch,
            loading: loading,
            onWork: { [weak self] work in
                guard let self else { return }
                show(work, of: loading)
                // File ▸ Open Library lists the others while one opens.
                if case .opening = work { reloadLibraries() }
            },
            onStarted: { [weak self] started in
                guard let self else { return }
                endProgress(of: loading)
                apply(started)
            }
        )
    }

    private func apply(
        _ started: LibraryStartup<
            LibrarySessionOpener<AppHandle, AppService>.Outcome
        >
    ) {
        let removals = requiredApplicationServices.libraryRemovals
        switch started.answer {
        case .removalUnfinished(let removal):
            removals.show(removal)
            reloadLibraries()
            screen = .home
        case .librariesNotFound(let error):
            // The welcome screen shows `loadError`.
            baeAppLogger.failure("Failed to find the libraries", error)
            loadError = LoadError(.libraryList, error)
            screen = .home
        case .noLibrary:
            screen = .home
        case .unreadable(let libraryId, let error):
            // The welcome's list says why.
            baeAppLogger.failure("\(libraryId) can't be read", error)
            reloadLibraries()
            screen = .home
        case .library(let libraryId, let outcome):
            applyOpenOutcome(outcome, libraryId: libraryId)
        case .superseded:
            baeAppLogger.debug("A newer open took the start's place")
        }
        guard let removal = started.notRemoved else { return }
        // A library that replaced the start may take the welcome's place.
        var superseded = false
        if case .superseded = started.answer { superseded = true }
        if appService == nil && !superseded {
            removals.show(removal)
        }
        else if let shown = baeAppLogger.failure(
            "A library removal didn't finish",
            removal.error
        ) {
            uiStore.showError(shown)
        }
    }

    /// Show the screen of `work`, which core runs for `loading`'s call.
    private func show(_ work: BridgeStartWork, of loading: LibraryLoading) {
        switch work {
        case .findingLibraries:
            if case .loading(.findingLibraries) = screen { return }
            screen = .loading(.findingLibraries)
        case .opening:
            showOpening(loading.openProgress)
        case .finishingReset(let from):
            showFinishing(
                on: .loading(.resetting(loading.resetSteps, from: from))
            )
        case .finishingRestore(let libraryId):
            showFinishing(
                on: .restoreUnfinished(
                    RestoreFinishing(
                        libraryId: libraryId,
                        loading: loading,
                        openAgain: openAgain(libraryId)
                    )
                )
            )
        }
    }

    private func showOpening(_ progress: LibraryOpenProgress) {
        if openProgress !== progress { openProgress = progress }
        if case .loading(.opening) = screen { return }
        screen = .loading(.opening)
    }

    /// Show the finishing of a reset or a restore on `next`, which takes the
    /// Add library sheet's place.
    private func showFinishing(on next: AppScreen) {
        openProgress = nil
        addLibrarySheet = nil
        screen = next
    }

    /// Drop the open's steps once the call that `loading` followed ended. A
    /// newer open owns the loading screen, and its own steps.
    private func endProgress(of loading: LibraryLoading) {
        if openProgress === loading.openProgress { openProgress = nil }
    }

    /// Opens `libraryId` again from the screen that finishes its restore.
    private func openAgain(_ libraryId: String) -> @MainActor () -> Void {
        { [weak self] in self?.openLocalLibrary(id: libraryId) }
    }

    /// Open the library `libraryId` by its id, its unfinished reset or restore
    /// finished first. The one already open shows again in place of whatever
    /// took its window, and opens nothing.
    func openLocalLibrary(id libraryId: String) {
        loadError = nil
        if let open = sideWindowsService, open.libraryId == libraryId {
            // An open of another library still under way gives way to it.
            opener.cancel()
            addLibrarySheet = nil
            screen = .home
            return
        }
        let loading = requiredApplicationServices.wiring.loading()
        opener.open(
            libraryId: libraryId,
            on: requiredApplicationServices.host,
            restorePlayback: restorePreferences.restoresPlaybackOnLaunch,
            loading: loading,
            onWork: { [weak self] in self?.show($0, of: loading) },
            onOutcome: { [weak self] outcome in
                guard let self else { return }
                endProgress(of: loading)
                applyOpenOutcome(outcome, libraryId: libraryId)
            }
        )
    }

    /// Open the store a create, restore, join or device reset returned,
    /// showing the error a partly finished restore or join reported once the
    /// library is up.
    func openOpenedLibrary(_ library: OpenedLibrary, warning: BridgeError?) {
        openOpenedLibrary(library, warning: warning, notice: nil)
    }

    /// As above, and once the library is up, shows `notice`.
    func openOpenedLibrary(
        _ library: OpenedLibrary,
        warning: BridgeError?,
        notice: String?
    ) {
        loadError = nil
        screen = .loading(.opening)
        // The store is already open, so no open runs a step.
        openProgress = nil
        let libraryId = library.libraryId()
        opener.open(
            library,
            warning: warning,
            restorePlayback: restorePreferences.restoresPlaybackOnLaunch,
            onOutcome: { [weak self] outcome in
                self?
                    .applyOpenOutcome(
                        outcome,
                        libraryId: libraryId,
                        notice: notice
                    )
            }
        )
    }

    /// Show what opening `libraryId` came to. `notice` shows once it opens,
    /// and `shownBefore` is the failure that shows again when a finishing of a
    /// reset stopped with nothing to show: the person gave up its sign-in.
    private func applyOpenOutcome(
        _ outcome: LibrarySessionOpener<AppHandle, AppService>.Outcome,
        libraryId: String,
        notice: String? = nil,
        shownBefore: LoadError? = nil
    ) {
        switch outcome {
        case .opened(let service, let warning):
            landOpenedService(service)
            if let warning {
                uiStore.showError(warning)
            }
            if let notice {
                uiStore.showError(notice)
            }
        case .keychainLocked:
            deferOpenForLockedKeychain(libraryId: libraryId)
        case .superseded:
            // The newer open or close owns the screen.
            baeAppLogger.debug(
                "Library open superseded before it could land; skipping"
            )
        case .failed(
            BridgeOpenError.ResetUnfinished(let from, let error),
            cleanup: _
        ):
            baeAppLogger.failure("Finishing the device reset failed", error)
            loadError =
                LoadError(
                    resetOf: libraryId,
                    from: from,
                    notice: nil,
                    failedWith: error
                ) ?? shownBefore
            screen = .resetUnfinished(libraryId: libraryId, from: from)
        case .failed(BridgeOpenError.RestoreUnfinished(let error), cleanup: _):
            baeAppLogger.failure("Finishing the restore failed", error)
            showStoppedRestore(of: libraryId, by: error)
        case .failed(let error, let cleanup):
            screen = .home
            showFailedOpen(
                of: libraryId,
                failedWith: error,
                cleanup: cleanup
            )
        }
    }

    /// Show the code screen with why finishing the restore of `libraryId`
    /// stopped: the one that showed the finishing, when it did.
    private func showStoppedRestore(of libraryId: String, by error: BridgeError)
    {
        if case .restoreUnfinished(let finishing) = screen,
            finishing.libraryId == libraryId
        {
            finishing.stop(with: error)
            return
        }
        screen = .restoreUnfinished(
            RestoreFinishing(
                libraryId: libraryId,
                stoppedWith: error,
                openAgain: openAgain(libraryId)
            )
        )
    }

    /// Show why the open of `libraryId` failed: in Activity over the library
    /// still open, else on the welcome. `cleanup`, why closing what the open
    /// had acquired failed as well, shows in an alert on the welcome. Over an
    /// open library it shows only when the open's failure has nothing to show:
    /// cancellation or shutdown ended the open.
    private func showFailedOpen(
        of libraryId: String,
        failedWith error: Error,
        cleanup: Error?
    ) {
        let failure = LoadError(openOf: libraryId, failedWith: error)
        if appService != nil {
            loadError =
                failure
                ?? cleanup.flatMap {
                    LoadError(openOf: libraryId, failedWith: $0)
                }
            return
        }
        loadError = failure
        if let cleanup {
            uiStore.showError(
                cleanup,
                title: localizedCoreString("ui.library_close.title")
            )
        }
    }

    /// Show the screen that offers resetting this device for a library, whose
    /// copy `cause` makes unusable and which the reset loads again `from`
    /// where it is stored.
    func presentDeviceReset(
        libraryId: String,
        from: BridgeStoredAt,
        cause: MacWelcomeReset.Cause
    ) {
        loadError = nil
        screen = .resetRequired(libraryId: libraryId, from: from, cause: cause)
    }

    /// Close the library and ask for the person's current restore code, to
    /// restore it over this device's copy after another of their devices
    /// replaced their keys. The screen says `warning`, what the restore does
    /// to the copy. Going back opens the library again as it was.
    func presentDeviceRestore(libraryId: String, warning: BridgeMessage) {
        loadError = nil
        guard
            let open = appService.flatMap({
                $0.libraryId == libraryId ? $0 : nil
            })
        else {
            screen = .restoreRequired(libraryId: libraryId, warning: warning)
            return
        }
        prepareForLibraryShutdown()
        let closing = showClosing()
        resetSlot.replace(
            counting: requiredApplicationServices.wiring.unanswered
        ) {
            let failure = await self.close(open, showing: closing)
            self.screen = .restoreRequired(
                libraryId: libraryId,
                warning: warning
            )
            if let failure { self.uiStore.showError(failure) }
        }
    }

    /// Run again the step whose failure the welcome shows with Retry or Sign
    /// in again, or the reset screen after a failed reset: list this Mac's
    /// libraries, as launch does, or open or reset the library, signing in to
    /// its provider first where the failure offers that.
    func retry(_ failure: LoadError) {
        switch failure.step {
        case .libraryList:
            loadError = nil
            // As at launch, so that the welcome reads the libraries again as
            // it comes back.
            screen = .loading(.findingLibraries)
            loadInitialState()
        case .libraryOpen(let libraryId, _):
            openLocalLibrary(id: libraryId)
        case .deviceReset(
            let libraryId,
            let from,
            let notice,
            offersSignIn: false
        ):
            resetDevice(libraryId: libraryId, from: from, notice: notice)
        case .deviceReset(
            let libraryId,
            let from,
            let notice,
            offersSignIn: true
        ):
            signInAndResetDevice(
                libraryId: libraryId,
                from: from,
                notice: notice
            )
        #if BAE_DEV_RESET
            case .devReset:
                preconditionFailure("a dev reset offers no Retry")
        #endif
        }
    }

    /// Leave a reset or a finishing screen without running it, or give up the
    /// restore that it finishes.
    func leaveRecovery() {
        opener.cancel()
        loadError = nil
        screen = .home
    }

    /// Reset this Mac's copy of a library: close it if it is open, then load
    /// it again `from` where it is stored under a fresh device id. The person
    /// saw the warning before choosing, so nothing is shown after. A failed
    /// reset returns to the screen it was started from, with why, and a
    /// cancelled sign-in returns there as it was.
    func resetDevice(
        libraryId: String,
        from: BridgeStoredAt,
        notice: String? = nil
    ) {
        resetDevice(libraryId: libraryId, from: from, notice: notice) {
            try await $0.resetDevice(
                libraryId: libraryId,
                deviceName: $1,
                setup: $2.setup
            )
        }
    }

    /// Reset as `resetDevice` does after the provider refused the sign-in core
    /// kept: sign in again to the library's provider, then reset.
    private func signInAndResetDevice(
        libraryId: String,
        from: BridgeStoredAt,
        notice: String?
    ) {
        resetDevice(libraryId: libraryId, from: from, notice: notice) {
            try await $0.resetDeviceSignedIn(
                libraryId: libraryId,
                deviceName: $1,
                steps: $2
            )
        }
    }

    private func resetDevice(
        libraryId: String,
        from: BridgeStoredAt,
        notice: String?,
        by confirm:
            @escaping @MainActor (BridgeHost, String, DeviceResetSteps)
            async throws -> (library: OpenedLibrary, warning: BridgeError?)
    ) {
        let host = requiredApplicationServices.host
        let deviceName = requiredApplicationServices.deviceName
        let startedFrom = screen
        let shownBefore = loadError
        let open = appService.flatMap { $0.libraryId == libraryId ? $0 : nil }
        if open != nil {
            prepareForLibraryShutdown()
        }
        loadError = nil
        // The resetting screen shows at once, or once the open library has
        // closed.
        let resettingSteps: @MainActor () async -> DeviceResetSteps
        if let open {
            let closing = showClosing()
            resettingSteps = {
                let failure = await self.close(open, showing: closing)
                let steps = self.showResetting(from: from)
                if let failure { self.uiStore.showError(failure) }
                return steps
            }
        }
        else {
            let steps = showResetting(from: from)
            resettingSteps = { steps }
        }
        resetSlot.replace(
            counting: requiredApplicationServices.wiring.unanswered
        ) {
            do {
                let steps = await resettingSteps()
                defer { steps.stop() }
                let reset = try await confirm(host, deviceName, steps)
                // What opening the library starts goes on after the
                // reset's command.
                UnansweredCommand.apart {
                    self.openOpenedLibrary(
                        reset.library,
                        warning: reset.warning,
                        notice: notice
                    )
                }
            }
            catch {
                baeAppLogger.failure("Device reset failed", error)
                // A cancel of the sign-in has nothing to show, so the screen
                // the reset started from shows what it did before.
                self.loadError =
                    LoadError(
                        resetOf: libraryId,
                        from: from,
                        notice: notice,
                        failedWith: error
                    ) ?? shownBefore
                self.screen = startedFrom
            }
        }
    }

    /// Show the resetting screen over the steps of a new reset `from` where
    /// the library is stored, which the caller hands to that reset and stops
    /// once it ends.
    private func showResetting(from: BridgeStoredAt) -> DeviceResetSteps {
        let steps = requiredApplicationServices.wiring.resetSteps()
        screen = .loading(.resetting(steps, from: from))
        return steps
    }

    /// Core decided `reset`: another installation uses this Mac's device id
    /// and this copy is the one behind. Close the library and reset it at
    /// once, without asking. Playback stops. Once the library opens again,
    /// the notice names the edits and files this copy had not sent and did
    /// not keep.
    func resetCopyBehind(libraryId: String, reset: BridgeCopyReset) {
        baeAppLogger.info(
            "Another installation uses this device's id; resetting at once"
        )
        resetDevice(
            libraryId: libraryId,
            from: reset.from,
            notice: reset.notice?.text
        )
    }

    /// Finish a reset that stopped partway after the provider refused the
    /// sign-in core kept for it: sign in again to the library's provider,
    /// finish the reset, which loads the library `from` where it is stored,
    /// and open it. A cancelled sign-in returns to the screen that finishes
    /// the reset as it was.
    func signInAndFinishReset(libraryId: String, from: BridgeStoredAt) {
        let shownBefore = loadError
        loadError = nil
        let loading = requiredApplicationServices.wiring.loading()
        opener.finishResetSignedIn(
            libraryId: libraryId,
            from: from,
            on: requiredApplicationServices.host,
            restorePlayback: restorePreferences.restoresPlaybackOnLaunch,
            loading: loading,
            onWork: { [weak self] in self?.show($0, of: loading) },
            onOutcome: { [weak self] outcome in
                guard let self else { return }
                endProgress(of: loading)
                applyOpenOutcome(
                    outcome,
                    libraryId: libraryId,
                    shownBefore: shownBefore
                )
            }
        )
    }

    private func landOpenedService(_ service: AppService) {
        if let replaced = appService, replaced !== service {
            // Rename Library names the library it opened over.
            closeRenameLibrary()
            closeReplaced(replaced)
        }
        librarySession = LibrarySession(service: service)
        screen = .home
        waitForCopyReset(service)
        service.reportScreen(.library)
        followLibraryName(of: service)
        addLibrarySheet = nil
    }

    private func makeService(
        handle: AppHandle,
        uiStore: UiStore,
        config: BridgeConfig,
        seed: LibrarySessionSeed
    ) -> AppService {
        let service = AppService(
            appHandle: handle,
            mediaControlService:
                requiredApplicationServices.mediaControlService,
            diagnostics: requiredApplicationServices.diagnostics,
            bugReports: bugReports,
            uiStore: uiStore,
            config: config,
            seed: seed,
            unanswered: requiredApplicationServices.wiring.unanswered,
            defaults: requiredApplicationServices.defaults
        )
        service.wireUp()
        return service
    }

    /// Wait for core to decide that the copy of `service`'s library is behind
    /// and must reset (`AppService.waitForCopyReset`), and run the reset.
    private func waitForCopyReset(_ service: AppService) {
        let libraryId = service.libraryId
        service.waitForCopyReset(in: copyResetSlot) {
            self.resetCopyBehind(libraryId: libraryId, reset: $0)
        }
    }

    /// Close the open library and return to the welcome once it has shut
    /// down.
    func closeLibrary() {
        guard let service = appService else { return }
        prepareForLibraryShutdown()
        beginLibraryShutdown(service, showing: showClosing())
    }

    /// Show the closing screen over the steps of a new close, which the
    /// caller hands to that close.
    private func showClosing() -> LibraryClosingSteps {
        let steps = requiredApplicationServices.wiring.closingSteps()
        screen = .loading(.closing(steps))
        return steps
    }

    /// Close `service`'s library once, whoever asks first, writing its steps
    /// to `closing`, which the closing screen shows; a quit shows none.
    /// The task gives the failure that `finishLibraryShutdown` shows, none
    /// when the close succeeded.
    @discardableResult
    func beginLibraryShutdown(
        _ service: AppService,
        showing closing: LibraryClosingSteps?
    ) -> Task<DisplayError?, Never> {
        let attempt = shutdownCoordinator.begin(
            for: service,
            counting: requiredApplicationServices.wiring.unanswered
        ) {
            await Self.close(service, showing: closing)
        }
        if attempt.started {
            Task { [weak self, service, task = attempt.task] in
                let failure = await task.value
                self?
                    .finishLibraryShutdown(
                        service,
                        quitting: closing == nil,
                        failure: failure
                    )
            }
        }
        return attempt.task
    }

    private func finishLibraryShutdown(
        _ service: AppService,
        quitting: Bool,
        failure: DisplayError?
    ) {
        guard shutdownCoordinator.hasPendingShutdown(for: service) else {
            return
        }
        shutdownCoordinator.finish(for: service)
        if quitting {
            // The app ends with its window as it is: the screen that finishes
            // a restore gives it up as it goes away.
            if failure == nil { return }
            // bae stays open, so the open that the quit left is given up.
            opener.cancel()
        }
        if releaseLibrarySession(service) {
            screen = .home
        }
        if let failure { uiStore.showError(failure) }
    }

    /// An open still in flight must not replace this session, so the close
    /// cancels it, and a quit leaves it.
    func prepareForLibraryShutdown(quitting: Bool = false) {
        if quitting {
            opener.leave()
        }
        else {
            opener.cancel()
        }
        librarySession?.startClosing()
        // Rename Library closes with its library, so a rename that fails from
        // here on shows in the app's alert.
        closeRenameLibrary()
        copyResetSlot.cancel()
    }

    /// Close Rename Library, or end the read that would open it.
    private func closeRenameLibrary() {
        renameReadSlot.cancel()
        renameLibrarySheet = nil
    }

    /// Close the library another one replaced, off the main actor: releasing
    /// its handle here would close it on the main thread. Nothing waits on
    /// it, so a failure shows over the library that replaced it, titled as
    /// the close of the previous library.
    private func closeReplaced(_ replaced: AppService) {
        UnansweredCommand.task(
            counting: requiredApplicationServices.wiring.unanswered
        ) { [self] in
            if let failure = await Self.close(replaced, showing: nil) {
                uiStore.showError(
                    failure,
                    title: localizedCoreString(
                        "ui.load_error.replaced_close.title"
                    )
                )
            }
        }
    }

    /// Close `service`'s library, writing its steps to `closing`, which the
    /// loading screen shows, and end its session. Gives the failure for the
    /// caller to show once it has gone on, none when the close succeeded.
    private func close(
        _ service: AppService,
        showing closing: LibraryClosingSteps
    ) async -> DisplayError? {
        let failure = await Self.close(service, showing: closing)
        releaseLibrarySession(service)
        return failure
    }

    /// Close `service`'s library, writing its steps to `closing` when a
    /// screen shows them. The steps after a failed one still run, so the
    /// library is closed either way, and core reports the failure as the bug
    /// it is: bae goes on as after any close, and gives the failure, which
    /// tells the person something went wrong, for the caller to show there.
    private static func close(
        _ service: AppService,
        showing closing: LibraryClosingSteps?
    ) async -> DisplayError? {
        do {
            try await service.close(showing: closing)
            return nil
        }
        catch {
            let what = "Closing the library \(service.libraryId) failed"
            return baeAppLogger.failure(what, error)
        }
    }

    /// Let go of `service`'s closed library, and say whether it was the open
    /// one. The caller chooses the screen that follows.
    @discardableResult
    private func releaseLibrarySession(_ service: AppService) -> Bool {
        guard appService === service else { return false }
        service.deactivateMediaControls()
        librarySession = nil
        uiStore = UiStore(after: uiStore)
        renameLibrarySheet = nil
        loadError = nil
        return true
    }

    /// Reload the library list as `service`'s library answers its name and
    /// each time it takes a new one, so File ▸ Open Library lists it.
    func followLibraryName(of service: AppService) {
        service.followLibraryName { [weak self] in self?.reloadLibraries() }
    }

    /// Reload the library list, keeping the last good one on failure.
    func reloadLibraries() {
        let host = requiredApplicationServices.host
        reloadSlot.replace(
            "listLibraries",
            work: { try await host.listLibraries() },
            onSuccess: { self.show($0) },
            onError: {
                baeAppLogger.failure("Failed to list libraries", $0)
            }
        )
    }

    /// Show `listing` as this Mac's libraries.
    func show(_ listing: BridgeLibraryListing) {
        libraryListing = listing
    }

    /// Rename the library of `sheet` to the name it holds. The write runs on
    /// after the sheet closes, as it does when the library closes: the sheet
    /// shows a failure while `presence` has it on screen, and the app's alert
    /// shows one once it has closed.
    func renameLibrary(
        in sheet: RenameLibrarySheetState,
        shownBy presence: ScreenPresence
    ) {
        guard let appService else { return }
        let libraryId = sheet.id
        let trimmed = sheet.newName.trimmingCharacters(
            in: .whitespacesAndNewlines
        )
        sheet.isSaving = true
        sheet.error = nil
        UnansweredCommand.task(
            counting: requiredApplicationServices.wiring.unanswered
        ) { [self] in
            do {
                try await appService.renameLibrary(to: trimmed)
                if renameLibrarySheet === sheet { renameLibrarySheet = nil }
            }
            catch {
                let what = "Failed to rename \(libraryId)"
                let shown = baeAppLogger.failure(what, error)
                sheet.isSaving = false
                guard let failure = shown else { return }
                presence.show(
                    failure,
                    orAlertIn: uiStore,
                    title: String(localized: "Save failed")
                ) { sheet.error = $0 }
            }
        }
    }
}
