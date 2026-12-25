import BaeKit
import BaeKitServices
import BaeKitViews
import Combine
import MacServices
import SwiftUI
import WelcomeScreen

/// The primary window's content. It changes content, and the window's size
/// limits, as the library opens and closes; the window itself is never
/// replaced.
struct MainWindowRoot: View {
    @CountsBody(MainWindowRoot.self)
    private var countsBody

    let appDelegate: AppDelegate
    /// View ▸ Search, for the title bar's search field.
    let searchFocusRequests: PassthroughSubject<Void, Never>
    /// Gives the window the size limits of what it shows, when that changes.
    let showLimits: @MainActor (MainWindowLimits) -> Void

    /// The window's size limits while `appDelegate` shows what it shows: the
    /// library's once it opens, else the setup screen's fixed size.
    static func windowLimits(of appDelegate: AppDelegate) -> MainWindowLimits {
        appDelegate.appService != nil
            ? .library : .fixed(setupSize(of: appDelegate))
    }

    /// The size of the setup screen `appDelegate` shows: loading takes the
    /// library window's size, fitted to the screen, and everything else the
    /// welcome size.
    private static func setupSize(of appDelegate: AppDelegate) -> CGSize {
        if case .loading = appDelegate.screen {
            return MainWindow.sizeOnMainScreen
        }
        return WelcomeWindow.size
    }

    private var applicationServices: ApplicationServices {
        appDelegate.requiredApplicationServices
    }

    var body: some View {
        // Keep the window's alert attached when the content switches screens.
        ZStack {
            if let appService = appDelegate.appService {
                libraryModals(
                    MainWindowChrome {
                        detailContent
                    }
                    .environment(
                        \.launchProblems,
                        appDelegate.launchProblems
                    )
                    .environment(
                        \.libraryLoadError,
                        appDelegate.loadError
                    )
                )
                .layerEnvironment { appService.installEnvironment($0) }
            }
            else {
                MacWelcomeWindow(size: Self.setupSize(of: appDelegate)) {
                    // A stack lets loading center its spinner with Spacers.
                    VStack(spacing: 0) {
                        bootstrapContent
                    }
                }
            }
        }
        .onChange(of: Self.windowLimits(of: appDelegate)) { _, limits in
            showLimits(limits)
        }
        .mainWindowErrorsAndAppearance(appDelegate.uiStore)
        .layerEnvironment { [appDelegate, searchFocusRequests] content in
            content.mainWindowEnvironment(
                bugReports: appDelegate.bugReports,
                openSettingsWindow: OpenSettingsWindowAction {
                    appDelegate.showSettingsWindow(nil)
                },
                openStorageManager: OpenStorageManagerAction {
                    appDelegate.showStorageManager(nil)
                },
                searchFocusRequests: searchFocusRequests
            )
        }
        .countsLayout(countsBody)
    }

    /// The welcome flow in the mode a menu item asked for, showing
    /// `loadError` and `launchProblems` (none in the Add Library sheet, whose
    /// failures the shell shows).
    private func welcomeView(
        loadError: LoadError?,
        launchProblems: LaunchProblems
    ) -> some View {
        WelcomeView(
            scannerCamera: appDelegate.scannerCamera,
            onLibraryReady: appDelegate.openOpenedLibrary,
            onOpenLibrary: appDelegate.openLocalLibrary(id:),
            onFinishReplacement: appDelegate.presentFinishing,
            onResetFromCloud: {
                appDelegate.presentDeviceReset(
                    libraryId: $0,
                    cause: .openFailed
                )
            },
            onRetry: appDelegate.retry,
            loadError: loadError,
            launchProblems: launchProblems,
            initialMode: appDelegate.welcomeInitialMode ?? .choose,
            canDeleteActiveLibrary: !appDelegate.hasShell
        )
        .environment(applicationServices.librarySetup)
        .environment(applicationServices.libraryRemovals)
    }

    /// Main-window content while a library is open.
    @ViewBuilder
    private var detailContent: some View {
        switch appDelegate.screen {
        case .loading(let work):
            MacWelcomeOpening(
                title: work.title,
                leading: appDelegate.closingSteps?.steps,
                opening: appDelegate.openProgress?.steps,
                reset: appDelegate.resetSteps.flatMap { reset in
                    reset.status.map {
                        MacWelcomeOpeningReset(
                            steps: reset.steps,
                            status: $0,
                            cancellable: reset.cancellable,
                            onCancel: reset.cancel
                        )
                    }
                }
            )
        case .home:
            MacMainWindowContainer()
        case .resetRequired(let libraryId, let cause):
            deviceResetView(
                prompt: .offered(cause: cause, retry: appDelegate.retry),
                onReset: { appDelegate.resetDevice(libraryId: libraryId) }
            )
        case .restoreRequired(let libraryId):
            deviceRestoreView(libraryId: libraryId)
        case .resetUnfinished(let libraryId):
            deviceResetView(
                prompt: .unfinished(signIn: {
                    appDelegate.signInAndFinishReset(libraryId: libraryId)
                }),
                onReset: { appDelegate.finishReset(libraryId: libraryId) }
            )
        case .restoreUnfinished(let libraryId):
            finishRestoreView(libraryId: libraryId)
        case .keychainLocked:
            MacWelcomeOpeningLibraryLocked(
                onRetry: appDelegate.retryKeychainOpen
            )
        }
    }

    private func deviceResetView(
        prompt: MacWelcomeReset.Prompt,
        onReset: @escaping () -> Void
    ) -> some View {
        MacWelcomeReset(
            prompt: prompt,
            error: appDelegate.loadError,
            onReset: onReset,
            onCancel: appDelegate.leaveRecovery
        )
    }

    /// The person's current restore code, to restore a library over this
    /// device's copy; going back opens the library again as it was.
    private func deviceRestoreView(libraryId: String) -> some View {
        BootstrapCodeView(
            form: applicationServices.librarySetup.bootstrapForm(
                entry: .restoreOver(libraryId: libraryId),
                onLibraryReady: appDelegate.openOpenedLibrary
            ),
            scannerCamera: appDelegate.scannerCamera,
            onBack: { appDelegate.openLocalLibrary(id: libraryId) }
        )
        .id(libraryId)
    }

    /// Finishing a restore of this device's copy that stopped partway: it
    /// begins at once from what core kept, and the person's current restore
    /// code finishes it too. The library can't open until it finishes, so
    /// going back leaves it as it is.
    private func finishRestoreView(libraryId: String) -> some View {
        BootstrapCodeView(
            form: applicationServices.librarySetup.bootstrapForm(
                entry: .finishRestore(libraryId: libraryId),
                onLibraryReady: appDelegate.openOpenedLibrary
            ),
            scannerCamera: appDelegate.scannerCamera,
            onBack: appDelegate.leaveRecovery
        )
        .id(libraryId)
    }

    /// The welcome and rename modals the File menu presents.
    private func libraryModals<Content: View>(
        _ content: Content
    ) -> some View {
        content
            .sheet(
                isPresented: Binding(
                    get: { appDelegate.showAddLibrarySheet },
                    set: { appDelegate.showAddLibrarySheet = $0 }
                )
            ) {
                welcomeView(loadError: nil, launchProblems: .none)
            }
            .sheet(
                item: Binding(
                    get: { appDelegate.renameLibrarySheet },
                    set: { appDelegate.renameLibrarySheet = $0 }
                )
            ) { sheet in
                MacSettingsLibraryRename(
                    state: sheet,
                    isPresented: { appDelegate.renameLibrarySheet === sheet },
                    onCancel: { appDelegate.renameLibrarySheet = nil },
                    onCommit: { presence in
                        appDelegate.renameLibrary(in: sheet, shownBy: presence)
                    }
                )
            }
    }

    /// Main-window content while no library is open.
    @ViewBuilder
    private var bootstrapContent: some View {
        switch appDelegate.screen {
        case .loading(let work):
            Spacer()
            MacWelcomeOpening(
                title: work.title,
                leading: appDelegate.setupSteps?.steps,
                opening: appDelegate.openProgress?.steps,
                reset: appDelegate.resetSteps.flatMap { reset in
                    reset.status.map {
                        MacWelcomeOpeningReset(
                            steps: reset.steps,
                            status: $0,
                            cancellable: reset.cancellable,
                            onCancel: reset.cancel
                        )
                    }
                }
            )
            Spacer()
        case .home:
            welcomeView(
                loadError: appDelegate.loadError,
                launchProblems: appDelegate.launchProblems
            )
        case .resetRequired(let libraryId, let cause):
            deviceResetView(
                prompt: .offered(cause: cause, retry: appDelegate.retry),
                onReset: { appDelegate.resetDevice(libraryId: libraryId) }
            )
        case .restoreRequired(let libraryId):
            deviceRestoreView(libraryId: libraryId)
        case .resetUnfinished(let libraryId):
            deviceResetView(
                prompt: .unfinished(signIn: {
                    appDelegate.signInAndFinishReset(libraryId: libraryId)
                }),
                onReset: { appDelegate.finishReset(libraryId: libraryId) }
            )
        case .restoreUnfinished(let libraryId):
            finishRestoreView(libraryId: libraryId)
        case .keychainLocked:
            MacWelcomeOpeningLibraryLocked(
                onRetry: appDelegate.retryKeychainOpen
            )
        }
    }
}

extension View {
    /// What the primary window gives its content beyond the library's
    /// services: the app's bug reporter, which its views report to with or
    /// without a library, the shell's Settings window and View ▸ Search.
    fileprivate func mainWindowEnvironment(
        bugReports: BugReports,
        openSettingsWindow: OpenSettingsWindowAction,
        openStorageManager: OpenStorageManagerAction,
        searchFocusRequests: PassthroughSubject<Void, Never>
    ) -> some View {
        self
            .environment(bugReports)
            .environment(\.openSettingsWindow, openSettingsWindow)
            .environment(\.openStorageManager, openStorageManager)
            .environment(\.searchFocusRequests, searchFocusRequests)
    }
}

#if DEBUG
    import os.log

    private let mainWindowPreviewLogger = Logger.bae("MainWindowPreview")

    extension View {
        // periphery:ignore - called by baeTests and baeShots
        /// The primary window's environment for previews and hosted tests.
        /// A hosted window can supply its View ▸ Search requests.
        public func mainWindowPreviewEnvironment(
            searchFocusRequests: PassthroughSubject<Void, Never> =
                PassthroughSubject()
        ) -> some View {
            self.mainWindowEnvironment(
                bugReports: BugReports(CoreBugReporter()),
                openSettingsWindow: OpenSettingsWindowAction {
                    mainWindowPreviewLogger.info(
                        "Settings asked for in a preview"
                    )
                },
                openStorageManager: OpenStorageManagerAction {
                    mainWindowPreviewLogger.info(
                        "The Storage Manager asked for in a preview"
                    )
                },
                searchFocusRequests: searchFocusRequests
            )
        }
    }
#endif
