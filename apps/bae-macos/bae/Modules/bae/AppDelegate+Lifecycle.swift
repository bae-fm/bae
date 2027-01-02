import BaeKit
import BaeKitServices
import BaeKitStore
import MacServices
import SwiftUI

@MainActor
protocol ApplicationActivationPolicy: AnyObject {
    func activationPolicy() -> NSApplication.ActivationPolicy
    func setActivationPolicy(
        _ activationPolicy: NSApplication.ActivationPolicy
    ) -> Bool
}

extension NSApplication: ApplicationActivationPolicy {}

/// The application that waits for the delegate's answer to a quit.
@MainActor
protocol ApplicationTermination: AnyObject {
    func reply(toApplicationShouldTerminate shouldTerminate: Bool)
}

extension NSApplication: ApplicationTermination {}

extension AppDelegate {
    func applicationWillFinishLaunching(_ notification: Notification) {
        guard runtime != .preview else { return }
        guard let application = notification.object as? NSApplication else {
            preconditionFailure(
                "The launch notification did not contain NSApplication"
            )
        }
        prepareApplicationForLaunch(application)
        application.mainMenu = MainMenu.make(openLibrary: openLibraryMenu.menu)
    }

    func prepareApplicationForLaunch(
        _ application: any ApplicationActivationPolicy
    ) {
        guard let policy = runtime.activationPolicy else { return }
        Self.adoptActivationPolicyIfNeeded(policy, application)
    }

    /// A test host launches as a background-only app, which macOS never
    /// activates, so that its launch takes none of the Mac's key focus from
    /// another run's test. Once launched, it becomes an accessory app, with no
    /// Dock icon or menu bar, so the copy of bae a test run starts is not
    /// mistaken for the person's own; it can still make a window key and
    /// activate in a test's foreground turn, as the window tests need.
    func adoptLaunchedActivationPolicy(
        _ application: any ApplicationActivationPolicy
    ) {
        guard let policy = runtime.launchedActivationPolicy else { return }
        Self.adoptActivationPolicyIfNeeded(policy, application)
    }

    static func adoptActivationPolicyIfNeeded(
        _ policy: NSApplication.ActivationPolicy,
        _ application: any ApplicationActivationPolicy
    ) {
        if application.activationPolicy() == policy {
            return
        }
        precondition(
            application.setActivationPolicy(policy),
            "The application could not adopt the \(policy) activation policy"
        )
    }

    func applicationDidFinishLaunching(_ notification: Notification) {
        guard let application = notification.object as? NSApplication else {
            preconditionFailure(
                "The launch notification did not contain NSApplication"
            )
        }
        adoptLaunchedActivationPolicy(application)
        guard runtime.startsApplicationServices else { return }
        var signInSettings: DisplayError?
        // Crash reporting and telemetry started as the delegate was built,
        // from compiled-in values only, so every step from here on has a sink
        // for any failure it reports.
        baeAppLogger.info("application launched")
        #if BAE_OAUTH_PROVIDERS
            // The build's provider applications, before anything can restore,
            // join or sign in; coven's desktop sign-in presents them. Without
            // a bundled config, provider sign-in stays unavailable.
            do {
                try OAuthLinking.load()?
                    .register(host: requiredApplicationServices.host)
            }
            catch {
                signInSettings = baeAppLogger.failure(
                    "OAuth registration failed",
                    error
                )
            }
        #endif
        launchProblems = LaunchProblems(signInSettings: signInSettings)
        startWatchingForKeychainUnlock()
        #if BAE_DEV_RESET
            if let profilePath = AppRuntime.devResetProfilePath(
                arguments: CommandLine.arguments
            ) {
                runDevReset(profilePath: profilePath)
            }
            else {
                loadInitialState()
            }
        #else
            loadInitialState()
        #endif
        #if DEBUG
            if !AppRuntime.opensNoWindowForUITesting(
                environment: baeAppProcessEnvironment
            ) {
                showMainWindow()
            }
        #else
            showMainWindow()
        #endif
        startSelfUpdates(
            of: requiredApplicationServices.updaterController,
            build: .current
        )
        if AppRuntime.preparesTextReading(
            environment: baeAppProcessEnvironment
        ) {
            // Not a task: the read blocks its thread while macOS compiles
            // the models. Not below user-initiated: an import's read that
            // starts meanwhile waits for this compile, and at utility
            // priority that took 69 to 147 seconds, against 39 to 57 for a
            // read with no preparation.
            DispatchQueue.global(qos: .userInitiated)
                .async { [bugReports] in
                    VisionArtworkAnalyzer()
                        .prepareTextReading(reportingTo: bugReports)
                }
        }
    }

    /// A Dock click with no window open presents the primary window, as
    /// launch does.
    func applicationShouldHandleReopen(
        _: NSApplication,
        hasVisibleWindows: Bool
    ) -> Bool {
        guard runtime.startsApplicationServices, !hasVisibleWindows else {
            return true
        }
        showMainWindow()
        return false
    }

    /// Quit waits for the open library's close, which saves the playback
    /// state and closes the store: the reply is `.terminateLater` until the
    /// close ends. A failed close still closed the library, but cancels
    /// termination so the welcome screen can show that something went wrong;
    /// with no library open, the next Quit quits.
    func applicationShouldTerminate(_ sender: NSApplication)
        -> NSApplication.TerminateReply
    {
        answerQuit(of: sender)
    }

    /// `applicationShouldTerminate`'s answer to `application`, which hears
    /// the end of a close that it waits for.
    func answerQuit(of application: any ApplicationTermination)
        -> NSApplication.TerminateReply
    {
        guard let appService else {
            // No open library: closing it already ended its handle (or none
            // was ever opened), so there's nothing left to save.
            return .terminateNow
        }
        prepareForLibraryShutdown(quitting: true)
        // Quitting shows no screen of the close's steps.
        let shutdown = beginLibraryShutdown(appService, showing: nil)
        UnansweredCommand.task(
            counting: requiredApplicationServices.wiring.unanswered
        ) {
            let failure = await shutdown.value
            application.reply(toApplicationShouldTerminate: failure == nil)
        }
        return .terminateLater
    }

    /// AppKit calls this once the quit is certain: after `.terminateNow`,
    /// and after the reply that the close succeeded. So the telemetry goes
    /// out here, with the close's events. The process ends when this returns,
    /// so the send blocks the main thread, no longer than core's limit.
    func applicationWillTerminate(_: Notification) {
        guard runtime.startsApplicationServices else { return }
        do {
            try requiredApplicationServices.diagnostics.flushTelemetry()
        }
        catch {
            baeAppLogger.error(
                "Sending the buffered telemetry failed: \(String(reflecting: error))"
            )
        }
    }

    func applicationDidBecomeActive(_: Notification) {
        guard runtime.startsApplicationServices else { return }
        // Before the `appService` gate too: a join, a restore or a pairing in
        // the welcome window looks for the computer that keeps the library.
        requiredApplicationServices.host.cameToFront()
        // Before the `appService` gate: having no service is the whole state.
        retryOpenIfKeychainWasLocked(trigger: "app activation")
        // Refresh the library list so the Open Library submenu reflects
        // libraries that another program made or removed. Only meaningful
        // once a library is open — the menu that consumes it exists only then.
        guard appService != nil else { return }
        reloadLibraries()
    }

    func application(_: NSApplication, open urls: [URL]) {
        guard runtime.startsApplicationServices else { return }
        openedFolders += urls
        takeInOpenedFolders()
    }

    /// Take the folders macOS opened with the app into the open library, or
    /// say that no library is open. They wait while the screen is loading.
    func takeInOpenedFolders() {
        if case .loading = screen { return }
        let folders = openedFolders
        if folders.isEmpty { return }
        openedFolders = []
        guard let entry = appService?.importFolderEntry else {
            baeAppLogger.warning(
                "Took in none of \(folders.count) opened folders: no library is open"
            )
            // The primary window shows the notice.
            if ErrorAlertWindow.frontmost() != .main {
                showMainWindow()
            }
            uiStore.showError(
                DisplayError(
                    line: localizedCoreString("ui.folder_open.no_library")
                ),
                title: localizedCoreString("ui.folder_open.no_library.title"),
                in: .main
            )
            return
        }
        for folder in folders {
            entry.take(folder)
        }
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
}
