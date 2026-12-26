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
        guard case .open(let service) = librarySession else { return nil }
        return service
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
    /// Whether the welcome that shows is at a step that adds a library.
    var showsAddLibraryStep: Bool {
        switch (hasShell ? addLibrarySheet : firstScreenStep)?.mode {
        case nil, .choose?: false
        default: true
        }
    }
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
        // Captured so the `@Sendable` closure reads no main-actor state.
        let openHandle = requiredApplicationServices.openLocalHandle
        // Foundation documents `UserDefaults` as safe to read from any thread.
        nonisolated(unsafe) let preferences = restorePreferences
        return LibrarySessionOpener<AppHandle, AppService>(
            makeHandle: { libraryId, opening in
                try openHandle(
                    libraryId,
                    preferences.restoresPlaybackOnLaunch,
                    opening
                )
            },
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
        bugReports: BugReports = BugReports(CoreBugReporter()),
        restorePreferences: UserDefaults = .standard,
        pasteboard: NSPasteboard = .general,
        makeApplicationServices: (BugReports) -> ApplicationServices = {
            ApplicationServices(bugReports: $0)
        },
        makeMainWindow: @escaping MakeMainWindow = AppDelegate.primaryWindow
    ) {
        self.runtime = runtime
        self.scannerCamera = scannerCamera
        self.restorePreferences = restorePreferences
        self.pasteboard = pasteboard
        self.bugReports = bugReports
        self.makeMainWindow = makeMainWindow
        modalWindows = ModalWindows(bugReporter: bugReports)
        applicationServices =
            runtime.startsApplicationServices
            ? makeApplicationServices(bugReports)
            : nil
        super.init()
    }
}

extension AppDelegate {
    // MARK: - Library lifecycle

    /// Shows the welcome at `mode`, in the primary window, which opens if the
    /// person closed it.
    func presentWelcome(mode: WelcomeView.Mode) {
        if !hasShell {
            firstScreenStep.mode = mode
            screen = .home
        }
        else if let addLibrarySheet {
            addLibrarySheet.mode = mode
        }
        else {
            addLibrarySheet = WelcomeStep(mode: mode)
        }
        showMainWindow()
    }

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
                baeAppLogger.error(
                    "Failed to read the name of \(libraryId): \(String(reflecting: $0))"
                )
                if let shown = DisplayError($0) { appService.showError(shown) }
            }
        )
    }

    func syncNow() {
        guard let appService else {
            preconditionFailure("Sync Now is disabled without a library")
        }
        appService.triggerSync()
    }

    /// Opens the library's folder in Finder through the main window's
    /// `panels`, and says why when Finder does not show it.
    func revealLibraryInFinder(through panels: any FilePanelPresenter) {
        guard let appService else {
            preconditionFailure("Reveal Library is disabled without a library")
        }
        let path = appService.libraryPath
        if let failure = panels.openInFinder(folderAt: path) {
            uiStore.showError(failure.line)
        }
    }

    func copyLibraryId() {
        guard let appService else {
            preconditionFailure("Copy Library ID is disabled without a library")
        }
        if !Pasteboard.copy(appService.libraryId, to: pasteboard) {
            uiStore.showError(.copyRefused)
        }
    }

    /// The device a UI test's launch that asks for a library stands for;
    /// nil for any other launch.
    private static var uiTestDevice: String? {
        #if DEBUG
            AppRuntime.createsLibraryForUITesting(
                environment: baeAppProcessEnvironment
            ) ? "UI Test Mac" : nil
        #else
            nil
        #endif
    }

    /// Discover this Mac's libraries and land on a screen, auto-opening one
    /// only when no earlier removal was left unfinished: the welcome screen
    /// shows that removal, with Retry when files remain to delete.
    func loadInitialState() {
        let host = requiredApplicationServices.host
        let removals = requiredApplicationServices.libraryRemovals
        let uiTestDevice = Self.uiTestDevice
        Task {
            await removals.loadUnfinished()
            do {
                show(
                    try await host.initialLibraries(
                        uiTestDevice: uiTestDevice
                    )
                )
            }
            catch {
                // The welcome screen shows `loadError`.
                baeAppLogger.error(
                    "Failed to list libraries: \(String(reflecting: error))"
                )
                loadError = LoadError(.libraryList, error)
                screen = .home
                return
            }
            // Core lists the active library first; one whose settings can't
            // be read shows on the welcome, saying why.
            guard removals.unfinishedError == nil,
                let library = libraryListing.libraries.first,
                library.isOpenable
            else {
                screen = .home
                return
            }
            openLibrary(library)
        }
    }

    func openLibrary(_ library: BridgeLibrary) {
        openLocalLibrary(id: library.id)
    }

    /// Open the library `libraryId` by its id. The one already open shows
    /// again in place of whatever took its window, and opens nothing.
    func openLocalLibrary(id libraryId: String) {
        loadError = nil
        if case .open(let open) = librarySession, open.libraryId == libraryId {
            // An open of another library still under way gives way to it.
            opener.cancel()
            showAddLibrarySheet = false
            screen = .home
            return
        }
        screen = .loading(.opening)
        let progress = requiredApplicationServices.wiring.openProgress()
        openProgress = progress
        opener.open(libraryId: libraryId, progress: progress) {
            [weak self] outcome in
            guard let self else { return }
            // A newer open owns the loading screen, and its own steps.
            if openProgress === progress {
                openProgress = nil
            }
            applyOpenOutcome(outcome, libraryId: libraryId, warning: nil)
        }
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
        let restoresPlayback = restorePreferences.restoresPlaybackOnLaunch
        opener.open(
            makeHandle: {
                try library.open(restorePlayback: restoresPlayback)
            },
            onOutcome: { [weak self] outcome in
                self?
                    .applyOpenOutcome(
                        outcome,
                        libraryId: libraryId,
                        warning: warning,
                        notice: notice
                    )
            }
        )
    }

    private func applyOpenOutcome(
        _ outcome: LibrarySessionOpener<AppHandle, AppService>.Outcome,
        libraryId: String,
        warning: BridgeError?,
        notice: String? = nil
    ) {
        switch outcome {
        case .opened(let service):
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
        case .failed(let error, let cleanup):
            let next = AppScreen.afterFailedOpen(
                libraryId: libraryId,
                from: error
            )
            switch next {
            case .home:
                screen = next
                showFailedOpen(
                    of: libraryId,
                    failedWith: error,
                    cleanup: cleanup
                )
            case .resetUnfinished(let unfinished):
                // Finishing needs nothing from the person, and only it opens
                // the library.
                finishReset(libraryId: unfinished)
            default:
                // A screen that finishes a restore begins it, and says so
                // itself.
                screen = next
            }
        }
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
    /// copy `cause` makes unusable.
    func presentDeviceReset(libraryId: String, cause: MacWelcomeReset.Cause) {
        loadError = nil
        screen = .resetRequired(libraryId: libraryId, cause: cause)
    }

    /// Close the library and ask for the person's current restore code, to
    /// restore it over this device's copy after another of their devices
    /// replaced their keys. Going back opens the library again as it was.
    func presentDeviceRestore(libraryId: String) {
        loadError = nil
        guard
            let open = appService.flatMap({
                $0.libraryId == libraryId ? $0 : nil
            })
        else {
            screen = .restoreRequired(libraryId: libraryId)
            return
        }
        prepareForLibraryShutdown()
        let closing = showClosing()
        resetSlot.replace(
            counting: requiredApplicationServices.wiring.unanswered
        ) {
            let failure = await self.close(open, showing: closing)
            self.screen = .restoreRequired(libraryId: libraryId)
            if let failure { self.uiStore.showError(failure) }
        }
    }

    /// Finish a reset or restore of a library's copy on this Mac that
    /// stopped partway, from the welcome's list: a reset at once, and a
    /// restore on the screen that finishes it, which begins at once.
    func presentFinishing(libraryId: String, by: BridgeReplacedBy) {
        loadError = nil
        addLibrarySheet = nil
        switch by {
        case .reset:
            finishReset(libraryId: libraryId)
        case .restore:
            screen = .restoreUnfinished(libraryId: libraryId)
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
        case .deviceReset(let libraryId, let notice, offersSignIn: false):
            resetDevice(libraryId: libraryId, notice: notice)
        case .deviceReset(let libraryId, let notice, offersSignIn: true):
            signInAndResetDevice(libraryId: libraryId, notice: notice)
        #if BAE_DEV_RESET
            case .devReset:
                preconditionFailure("a dev reset offers no Retry")
        #endif
        }
    }

    /// Leave a reset or a finishing screen without running it.
    func leaveRecovery() {
        loadError = nil
        screen = .home
    }

    /// Reset from cloud for a library: close it if it is open, then load it
    /// from storage again under a fresh device id. The person saw the warning
    /// before choosing, so nothing is shown after. A failed reset returns to
    /// the screen it was started from, with why, and a cancelled sign-in
    /// returns there as it was.
    func resetDevice(libraryId: String, notice: String? = nil) {
        resetDevice(libraryId: libraryId, notice: notice) {
            try await $0.resetDevice(
                libraryId: libraryId,
                deviceName: $1,
                setup: $2.setup
            )
        }
    }

    /// Reset as `resetDevice` does after the provider refused the sign-in core
    /// kept: sign in again to the library's provider, then reset.
    private func signInAndResetDevice(libraryId: String, notice: String?) {
        resetDevice(libraryId: libraryId, notice: notice) {
            try await $0.resetDeviceSignedIn(
                libraryId: libraryId,
                deviceName: $1,
                steps: $2
            )
        }
    }

    private func resetDevice(
        libraryId: String,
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
                let steps = self.showResetting()
                if let failure { self.uiStore.showError(failure) }
                return steps
            }
        }
        else {
            let steps = showResetting()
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
                baeAppLogger.error(
                    "Device reset failed: \(String(reflecting: error))"
                )
                // A cancel of the sign-in has nothing to show, so the screen
                // the reset started from shows what it did before.
                self.loadError =
                    LoadError(
                        resetOf: libraryId,
                        notice: notice,
                        failedWith: error
                    ) ?? shownBefore
                self.screen = startedFrom
            }
        }
    }

    /// Show the resetting screen over the steps of a new reset, which the
    /// caller hands to that reset and stops once it ends.
    private func showResetting() -> DeviceResetSteps {
        let steps = requiredApplicationServices.wiring.resetSteps()
        screen = .loading(.resetting(steps))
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
        resetDevice(libraryId: libraryId, notice: reset.notice?.text)
    }

    /// Finish a reset of this Mac's copy of a library that stopped partway,
    /// from what core kept, with no warning: the person accepted it when the
    /// reset began. The library can't be open. Once the reset finishes the
    /// library opens; a failed finish lands on the screen that finishes it,
    /// saying why.
    func finishReset(libraryId: String) {
        finishReset(libraryId: libraryId) { host, steps in
            try await host.finishReset(
                libraryId: libraryId,
                setup: steps.setup
            )
        }
    }

    /// Finish a reset that stopped partway after the provider refused the
    /// sign-in core kept for it: sign in again to the library's provider,
    /// then finish the reset, as `finishReset` does.
    func signInAndFinishReset(libraryId: String) {
        finishReset(libraryId: libraryId) { host, steps in
            try await host.finishResetSignedIn(
                libraryId: libraryId,
                steps: steps
            )
        }
    }

    private func finishReset(
        libraryId: String,
        by finish:
            @escaping @MainActor (BridgeHost, DeviceResetSteps)
            async throws -> (library: OpenedLibrary, warning: BridgeError?)
    ) {
        let host = requiredApplicationServices.host
        let shownBefore = loadError
        loadError = nil
        addLibrarySheet = nil
        let steps = showResetting()
        resetSlot.replace(
            counting: requiredApplicationServices.wiring.unanswered
        ) {
            defer { steps.stop() }
            do {
                let reset = try await finish(host, steps)
                UnansweredCommand.apart {
                    self.openOpenedLibrary(
                        reset.library,
                        warning: reset.warning
                    )
                }
            }
            catch {
                baeAppLogger.error(
                    "Finishing the device reset failed: \(String(reflecting: error))"
                )
                self.loadError =
                    LoadError(
                        resetOf: libraryId,
                        notice: nil,
                        failedWith: error
                    ) ?? shownBefore
                self.screen = .resetUnfinished(libraryId: libraryId)
            }
        }
    }

    private func landOpenedService(_ service: AppService) {
        if let replaced = appService, replaced !== service {
            // Rename Library names the library it opened over.
            closeRenameLibrary()
            closeReplaced(replaced)
        }
        librarySession = .open(service)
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
    /// and must reset, which core decides at most once, and run the reset. A
    /// library that closes first ends the wait with nothing to show; any
    /// other failure of the wait is a bug.
    private func waitForCopyReset(_ service: AppService) {
        let libraryId = service.libraryId
        copyResetSlot.replace(
            "copy reset of \(libraryId)",
            work: { try await service.copyReset() },
            onSuccess: {
                self.resetCopyBehind(libraryId: libraryId, reset: $0)
            },
            onError: { error in
                switch error {
                case BridgeError.Cancelled:
                    baeAppLogger.debug(
                        "The wait for a copy reset of \(libraryId) ended because its library closed"
                    )
                case BridgeError.ShuttingDown:
                    baeAppLogger.debug(
                        "The wait for a copy reset of \(libraryId) ended because bae is shutting down"
                    )
                default:
                    let detail = String(reflecting: error)
                    baeAppLogger.error(
                        "The wait for a copy reset of \(libraryId) failed: \(detail)"
                    )
                    self.bugReports
                        .report(
                            operation: "BridgeSync.copyReset",
                            detail: detail
                        )
                }
            }
        )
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
    /// to `closing` when a screen shows them.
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
                self?.finishLibraryShutdown(service, failure: failure)
            }
        }
        return attempt.task
    }

    private func finishLibraryShutdown(
        _ service: AppService,
        failure: DisplayError?
    ) {
        guard shutdownCoordinator.hasPendingShutdown(for: service) else {
            return
        }
        shutdownCoordinator.finish(for: service)
        if releaseLibrarySession(service) {
            screen = .home
        }
        if let failure { uiStore.showError(failure) }
    }

    func prepareForLibraryShutdown() {
        // An open still in flight must not replace this session.
        opener.cancel()
        if let appService { librarySession = .closing(appService) }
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
            baeAppLogger.error(
                "Closing the library \(service.libraryId) failed: \(String(reflecting: error))"
            )
            return DisplayError(error)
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
                baeAppLogger.error(
                    "Failed to list libraries: \(String(reflecting: $0))"
                )
            }
        )
    }

    /// Show `listing` as this Mac's libraries.
    func show(_ listing: BridgeLibraryListing) {
        libraryListing = listing
    }

    /// Open the library after the active one that opens when `offset` is
    /// positive, and the one before it otherwise; core names both in the
    /// listing and wraps at the ends.
    func switchLibrary(byOffset offset: Int) {
        guard let neighbors = libraryListing.activeNeighbors else {
            baeAppLogger.debug(
                "No other library opens, so there is no library to switch to"
            )
            return
        }
        openLocalLibrary(
            id: offset > 0
                ? neighbors.nextId : neighbors.previousId
        )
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
                baeAppLogger.error(
                    "Failed to rename \(libraryId): \(String(reflecting: error))"
                )
                sheet.isSaving = false
                guard let failure = DisplayError(error) else { return }
                presence.show(
                    failure,
                    orAlertIn: uiStore,
                    title: String(localized: "Save failed")
                ) { sheet.error = $0 }
            }
        }
    }
}
