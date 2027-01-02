import BaeKit
import BaeKitServices
import BaeKitViews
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
    let searchFocusRequests: SearchFocusRequests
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
                MainWindowChrome {
                    detailContent
                }
                .environment(\.launchProblems, appDelegate.launchProblems)
                .environment(\.libraryLoadError, appDelegate.loadError)
                .modifier(
                    LibrarySheets(appDelegate: appDelegate) { step in
                        welcomeView(
                            step: step,
                            loadError: nil,
                            launchProblems: .none
                        )
                    }
                )
                .layerEnvironment { appService.installEnvironment($0) }
            }
            else {
                WelcomeListingsScope {
                    MacWelcomeWindow(size: Self.setupSize(of: appDelegate)) {
                        // A stack lets loading center its spinner with
                        // Spacers.
                        VStack(spacing: 0) {
                            bootstrapContent
                        }
                    }
                }
                // The welcome screen's fields tell the person through it of
                // a bug that loses their edit.
                .environment(appDelegate.uiStore)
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
        step: WelcomeStep,
        loadError: LoadError?,
        launchProblems: LaunchProblems
    ) -> some View {
        WelcomeView(
            scannerCamera: appDelegate.scannerCamera,
            onLibraryReady: appDelegate.openOpenedLibrary,
            onOpenLibrary: appDelegate.openLocalLibrary(id:),
            onOfferReset: {
                appDelegate.presentDeviceReset(
                    libraryId: $0,
                    from: $1,
                    cause: .openFailed
                )
            },
            onRetry: appDelegate.retry,
            loadError: loadError,
            launchProblems: launchProblems,
            step: step,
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
            MacWelcomeOpeningContainer(
                title: work.title,
                leading: work.closingSteps?.steps,
                opening: appDelegate.openProgress?.steps,
                reset: work.resetSteps
            )
        case .home:
            MacMainWindowContainer()
        case .resetRequired(let libraryId, let from, let cause):
            deviceResetView(
                from: from,
                prompt: .offered(cause: cause, retry: appDelegate.retry),
                onReset: {
                    appDelegate.resetDevice(libraryId: libraryId, from: from)
                }
            )
        case .restoreRequired(let libraryId, let warning):
            deviceRestoreView(libraryId: libraryId, warning: warning)
        case .resetUnfinished(let libraryId, let from):
            deviceResetView(
                from: from,
                prompt: .unfinished(signIn: {
                    appDelegate.signInAndFinishReset(
                        libraryId: libraryId,
                        from: from
                    )
                }),
                onReset: {
                    appDelegate.openLocalLibrary(id: libraryId)
                }
            )
        case .restoreUnfinished(let finishing):
            finishRestoreView(finishing)
        case .keychainLocked:
            MacWelcomeOpeningLibraryLocked(
                onRetry: appDelegate.retryKeychainOpen
            )
        }
    }

    private func deviceResetView(
        from: BridgeStoredAt,
        prompt: MacWelcomeReset.Prompt,
        onReset: @escaping () -> Void
    ) -> some View {
        MacWelcomeReset(
            from: from,
            prompt: prompt,
            error: appDelegate.loadError,
            onReset: onReset,
            onCancel: appDelegate.leaveRecovery
        )
    }

    /// The person's current restore code, to restore a library over this
    /// device's copy; going back opens the library again as it was.
    private func deviceRestoreView(
        libraryId: String,
        warning: BridgeMessage
    ) -> some View {
        BootstrapCodeView(
            form: applicationServices.librarySetup.bootstrapForm(
                entry: .restoreOver(libraryId: libraryId, warning: warning),
                onLibraryReady: appDelegate.openOpenedLibrary
            ),
            scannerCamera: appDelegate.scannerCamera,
            onBack: { appDelegate.openLocalLibrary(id: libraryId) }
        )
        .id(libraryId)
    }

    /// Finishing a restore of this device's copy that stopped partway, which
    /// core runs from what it kept; once that stopped, the person's current
    /// restore code finishes it. The library can't open until it finishes, so
    /// going back leaves it as it is.
    private func finishRestoreView(_ finishing: RestoreFinishing) -> some View {
        BootstrapCodeView(
            form: applicationServices.librarySetup.bootstrapForm(
                entry: .finishRestore(finishing),
                onLibraryReady: appDelegate.openOpenedLibrary
            ),
            scannerCamera: appDelegate.scannerCamera,
            onBack: appDelegate.leaveRecovery
        )
        .id(ObjectIdentifier(finishing))
    }

    /// Main-window content while no library is open.
    @ViewBuilder
    private var bootstrapContent: some View {
        switch appDelegate.screen {
        case .loading(let work):
            Spacer()
            MacWelcomeOpeningContainer(
                title: work.title,
                leading: appDelegate.setupSteps?.steps,
                opening: appDelegate.openProgress?.steps,
                reset: work.resetSteps
            )
            Spacer()
        case .home:
            welcomeView(
                step: appDelegate.firstScreenStep,
                loadError: appDelegate.loadError,
                launchProblems: appDelegate.launchProblems
            )
        case .resetRequired(let libraryId, let from, let cause):
            deviceResetView(
                from: from,
                prompt: .offered(cause: cause, retry: appDelegate.retry),
                onReset: {
                    appDelegate.resetDevice(libraryId: libraryId, from: from)
                }
            )
        case .restoreRequired(let libraryId, let warning):
            deviceRestoreView(libraryId: libraryId, warning: warning)
        case .resetUnfinished(let libraryId, let from):
            deviceResetView(
                from: from,
                prompt: .unfinished(signIn: {
                    appDelegate.signInAndFinishReset(
                        libraryId: libraryId,
                        from: from
                    )
                }),
                onReset: {
                    appDelegate.openLocalLibrary(id: libraryId)
                }
            )
        case .restoreUnfinished(let finishing):
            finishRestoreView(finishing)
        case .keychainLocked:
            MacWelcomeOpeningLibraryLocked(
                onRetry: appDelegate.retryKeychainOpen
            )
        }
    }
}

/// The Add Library and Rename Library sheets, which the File menu presents
/// over the open library. A modifier of its own, so a change to a sheet's state
/// runs this body and not the window's content.
private struct LibrarySheets<Welcome: View>: ViewModifier {
    let appDelegate: AppDelegate
    /// The welcome flow of the Add Library sheet, at the sheet's step.
    @ViewBuilder
    let welcome: (WelcomeStep) -> Welcome

    private var rename: LibraryRename { appDelegate.libraryRename }

    func body(content: Content) -> some View {
        content
            .sheet(
                item: Binding(
                    get: { appDelegate.addLibrarySheet },
                    set: { appDelegate.addLibrarySheet = $0 }
                )
            ) { step in
                WelcomeListingsScope {
                    welcome(step)
                }
            }
            .sheet(
                item: Binding(
                    get: { rename.sheet },
                    set: { if $0 == nil { rename.dismissSheet() } }
                )
            ) { sheet in
                MacSettingsLibraryRename(
                    state: sheet.state,
                    isPresented: { rename.isOpen(sheet) },
                    onCancel: { rename.dismissSheet() },
                    onCommit: { presence in
                        rename.save(
                            sheet,
                            shownBy: presence,
                            orAlertIn: { appDelegate.uiStore }
                        )
                    }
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
        searchFocusRequests: SearchFocusRequests
    ) -> some View {
        self
            .environment(bugReports)
            .environment(\.openSettingsWindow, openSettingsWindow)
            .environment(\.openStorageManager, openStorageManager)
            .environment(searchFocusRequests)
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
            searchFocusRequests: SearchFocusRequests = SearchFocusRequests()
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
