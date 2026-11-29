import BaeKit
import Foundation
import Synchronization
import UIKit
import os.log

private let logger = Logger.bae("AppSessionHolder")

#if DEBUG
/// The fixture a UI test names, which the first library this process opens
/// is written from: a later open finds the library already holding it.
final class UITestFixture: Sendable {
    private let path: Mutex<String?>

    init(path: String?) {
        self.path = Mutex(path)
    }

    /// The fixture's path the first time it is asked for, then `nil`.
    func take() -> String? {
        path.withLock { path in
            defer { path = nil }
            return path
        }
    }
}
#endif

/// The libraries on this iPhone, and for a UI test's launch on a device with
/// none, the library it creates first.
private func discoverInitialLibraries(
    host: BridgeHost,
    environment: [String: String]
) async throws -> BridgeLibraryListing {
    var listing = try await host.listLibraries()
    #if DEBUG
    if listing.libraries.isEmpty,
        AppRuntime.createsLibraryForUITesting(environment: environment)
    {
        // Opened and closed so the fixture can be written into it when the
        // launch opens it by id.
        let created = try await host.createLibrary(
            name: nil,
            creatorName: "UI Test",
            deviceName: "UI Test iPhone",
            setup: BridgeLibrarySetup(host: host)
        )
        let app = try created.open(restorePlayback: false)
        try app.closeLibrary(closing: nil)
        listing = try await host.listLibraries()
    }
    #endif
    return listing
}

/// The app's one open library and what the app shows around it: at launch it
/// lists this iPhone's libraries and opens the first that opens, and a switch
/// opens another in its place.
@MainActor
@Observable
final class AppSessionHolder {
    private(set) var screen: AppScreen

    @ObservationIgnored
    private let diagnostics: BridgeDiagnostics
    @ObservationIgnored
    private let bugReports: BugReports
    @ObservationIgnored
    private let mediaControlService = MediaControlService()
    /// The library whose open the keychain refused while this iPhone was
    /// locked, which opens again once it unlocks; nil while none waits.
    @ObservationIgnored
    private var lockedOpen: String?
    @ObservationIgnored
    private var unlockObserver: (any NSObjectProtocol)?
    @ObservationIgnored
    private lazy var opener: LibrarySessionOpener<AppHandle, AppService>? = {
        guard case .ready(let host) = launch else { return nil }
        #if DEBUG
        let fixture = UITestFixture(
            path: AppRuntime.libraryFixtureForUITesting(environment: environment)
        )
        #endif
        return LibrarySessionOpener<AppHandle, AppService>(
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
                return try initApp(
                    libraryId: libraryId,
                    restorePlayback: restorePlayback,
                    host: host,
                    opening: opening
                )
            },
            makeService: { [diagnostics, bugReports, mediaControlService] handle, config, seed in
                AppService(
                    appHandle: handle,
                    mediaControlService: mediaControlService,
                    diagnostics: diagnostics,
                    bugReports: bugReports,
                    config: config,
                    seed: seed,
                    host: host
                )
            }
        )
    }()
    @ObservationIgnored
    private let launch: AppLaunch
    /// The process's environment, which names a UI test's launch.
    @ObservationIgnored
    private let environment: [String: String]

    init(
        launch: AppLaunch,
        environment: [String: String],
        diagnostics: BridgeDiagnostics,
        bugReports: BugReports
    ) {
        self.launch = launch
        self.environment = environment
        self.diagnostics = diagnostics
        self.bugReports = bugReports
        switch launch {
        case .ready: screen = .findingLibraries
        case .failed: screen = .launch(launch)
        }
    }

    /// List this iPhone's libraries and open the first, as the launch does;
    /// with none to open, show the launch screen.
    func start() async {
        guard case .findingLibraries = screen, case .ready(let host) = launch
        else { return }
        watchForUnlock()
        let listing: BridgeLibraryListing
        do {
            listing = try await discoverInitialLibraries(
                host: host,
                environment: environment
            )
        }
        catch {
            // The launch screen lists the libraries again and says why it
            // couldn't.
            logger.error(
                "Failed to list libraries: \(String(reflecting: error))"
            )
            screen = .launch(launch)
            return
        }
        // Core lists the active library first.
        guard let library = listing.libraries.first, library.isOpenable else {
            screen = .launch(launch)
            return
        }
        open(libraryId: library.id)
    }

    /// Open `library` in place of the open one, which closes once the new one
    /// is up; when the open fails, the open library stays and says why.
    func switchLibrary(_ library: BridgeLibrary) {
        guard case .libraryOpen(let open) = screen,
            open.libraryId != library.id
        else { return }
        self.open(libraryId: library.id)
    }

    /// This iPhone's libraries, the active one first.
    private func listLibraries() async throws -> [BridgeLibrary] {
        guard case .ready(let host) = launch else {
            preconditionFailure("an open library has a ready host")
        }
        return try await host.listLibraries().libraries
    }

    private func open(libraryId: String) {
        guard let opener, case .ready(let host) = launch else {
            preconditionFailure("a library opens only on a ready host")
        }
        let replaced: AppService?
        if case .libraryOpen(let open) = screen {
            replaced = open
        }
        else {
            replaced = nil
            screen = .opening
        }
        let progress = LibraryOpenProgress(host: host, bugReporter: bugReports)
        opener.open(libraryId: libraryId, progress: progress) {
            [weak self] outcome in
            self?.apply(outcome, libraryId: libraryId, replacing: replaced)
        }
    }

    private func apply(
        _ outcome: LibrarySessionOpener<AppHandle, AppService>.Outcome,
        libraryId: String,
        replacing replaced: AppService?
    ) {
        switch outcome {
        case .opened(let service):
            lockedOpen = nil
            service.wireUp(
                actions: SessionActions(
                    listLibraries: { [weak self] in
                        guard let self else {
                            preconditionFailure("the app outlives its libraries")
                        }
                        return try await listLibraries()
                    },
                    switchLibrary: { [weak self] in self?.switchLibrary($0) }
                )
            )
            screen = .libraryOpen(service)
            if let replaced {
                close(replaced, reportingTo: service)
            }
        case .keychainLocked:
            lockedOpen = libraryId
            show(
                DisplayError(
                    line: localizedCoreString("core.error.keyring.locked")
                ),
                replacing: replaced
            )
        case .superseded:
            logger.debug("Library open superseded before it could land")
        case .failed(let error):
            logger.error(
                "Failed to open \(libraryId): \(String(reflecting: error))"
            )
            guard let replaced else {
                screen = .launch(BaeApp.failed(.opening, error))
                return
            }
            replaced.showError(error)
        }
    }

    /// Say why an open didn't land: on the open library, or on the launch
    /// screen when none is open.
    private func show(_ error: DisplayError, replacing replaced: AppService?) {
        guard let replaced else {
            screen = .launch(.failed(.opening, error.line))
            return
        }
        replaced.showError(error)
    }

    /// Close the library the open one replaced, saying on the open one why it
    /// couldn't.
    private func close(_ replaced: AppService, reportingTo open: AppService) {
        Task {
            do {
                try await replaced.close(showing: nil)
            }
            catch {
                logger.error(
                    "Failed to close \(replaced.libraryId): \(String(reflecting: error))"
                )
                open.showError(error)
            }
        }
    }

    /// Open the library the keychain refused once this iPhone unlocks.
    private func watchForUnlock() {
        guard unlockObserver == nil else { return }
        unlockObserver = NotificationCenter.default.addObserver(
            forName: UIApplication.protectedDataDidBecomeAvailableNotification,
            object: nil,
            queue: .main
        ) { [weak self] _ in
            MainActor.assumeIsolated {
                guard let self, let libraryId = self.lockedOpen else { return }
                self.lockedOpen = nil
                self.open(libraryId: libraryId)
            }
        }
    }
}
