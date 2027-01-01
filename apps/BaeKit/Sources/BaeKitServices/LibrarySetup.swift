import BaeKit
import BaeKitStore
import Foundation

/// Operations that run before a library is open: listing this device's
/// libraries and the restore codes coven saved in iCloud Keychain, deleting
/// a saved code, creating a library, and starting a restore or join. One injectable seam, so shots
/// never read or write real application data.
public final class LibrarySetup: Sendable, Observable {
    public let listLibraries: @Sendable () async throws -> BridgeLibraryListing
    /// How a library stands with its storage: its sync state, when it last
    /// synced and whether it holds unsent changes. An open library answers
    /// from its live sync status; any other is read as it last stood, without
    /// opening it.
    public let libraryStanding:
        @Sendable (_ libraryId: String) async throws ->
            BridgeLibraryStanding
    /// Create a library named by core's default generator, and the profile of
    /// its creator, named by the first argument; returns its open store, its
    /// step written into the setup's stream.
    public let createLibrary:
        @Sendable (_ creatorName: String, BridgeLibrarySetup) async throws ->
            OpenedLibrary
    /// Restore codes coven saved in iCloud Keychain, including ones bae
    /// can't read. Throws when the keychain refuses the lookup — locked, or
    /// the display asleep — which a screen listing them must not read as "no
    /// restore codes".
    public let savedRestoreCodes:
        @Sendable () async throws -> BridgeSavedRestoreListing
    /// Delete the library's saved restore code, readable or not, from iCloud
    /// Keychain on all the person's Apple devices. The library and its
    /// storage stay.
    public let forgetSavedRestoreCode:
        @Sendable (_ libraryId: String) async throws -> Void
    /// The join or restore to go on with, of the library `libraryId` when
    /// one is named: a join first.
    public let unfinishedSetup:
        @Sendable (_ libraryId: String?) async throws -> BridgeUnfinishedSetup?
    /// The join this device has under way for a library, if any.
    public let unfinishedJoinFor:
        @Sendable (_ libraryId: String) async throws -> BridgeUnfinishedJoin?
    /// Delete a library's unfinished join or restore from this device, for
    /// one that can't resume because what it saved can't be read. Looking for
    /// an unfinished setup fails on it until it is gone.
    public let discardUnfinishedInstallation:
        @Sendable (_ libraryId: String) async throws -> Void
    /// One restore or join attempt.
    private let makeBootstrap: @MainActor @Sendable () -> LibraryBootstrap
    /// Reads what a typed or scanned code is.
    private let decodeCode: @Sendable (String) throws -> BridgeCodeInfo
    /// Whether the system lets bae use the local network, for one code screen.
    private let makeLocalNetwork: @MainActor @Sendable () -> LocalNetworkAccess
    /// A new setup call's steps, pulled on the process's host.
    private let makeSetupSteps: @Sendable () -> LibrarySetupSteps
    /// Where a restore or join screen reports a bug it finds itself.
    private let bugReporter: BugReports
    /// Where the welcome screen counts each command it sends core.
    public let unanswered: UnansweredCount?

    public init(
        listLibraries:
            @escaping @Sendable () async throws -> BridgeLibraryListing,
        libraryStanding:
            @escaping @Sendable (_ libraryId: String) async throws ->
            BridgeLibraryStanding,
        createLibrary:
            @escaping @Sendable (_ creatorName: String, BridgeLibrarySetup)
            async throws -> OpenedLibrary,
        savedRestoreCodes:
            @escaping @Sendable () async throws -> BridgeSavedRestoreListing,
        forgetSavedRestoreCode:
            @escaping @Sendable (_ libraryId: String) async throws -> Void,
        unfinishedSetup:
            @escaping @Sendable (_ libraryId: String?) async throws
            -> BridgeUnfinishedSetup?,
        unfinishedJoinFor:
            @escaping @Sendable (_ libraryId: String) async throws
            -> BridgeUnfinishedJoin?,
        discardUnfinishedInstallation:
            @escaping @Sendable (_ libraryId: String) async throws -> Void,
        makeBootstrap: @escaping @MainActor @Sendable () -> LibraryBootstrap,
        makeLocalNetwork:
            @escaping @MainActor @Sendable () -> LocalNetworkAccess,
        makeSetupSteps: @escaping @Sendable () -> LibrarySetupSteps,
        decodeCode: @escaping @Sendable (String) throws -> BridgeCodeInfo = {
            try decodeCodeInfo(code: $0)
        },
        bugReporter: BugReports,
        unanswered: UnansweredCount? = nil
    ) {
        self.bugReporter = bugReporter
        self.unanswered = unanswered
        self.listLibraries = listLibraries
        self.libraryStanding = libraryStanding
        self.createLibrary = createLibrary
        self.savedRestoreCodes = savedRestoreCodes
        self.forgetSavedRestoreCode = forgetSavedRestoreCode
        self.unfinishedSetup = unfinishedSetup
        self.unfinishedJoinFor = unfinishedJoinFor
        self.discardUnfinishedInstallation = discardUnfinishedInstallation
        self.makeBootstrap = makeBootstrap
        self.makeLocalNetwork = makeLocalNetwork
        self.makeSetupSteps = makeSetupSteps
        self.decodeCode = decodeCode
    }

    /// The steps of a setup call about to start, for its view to draw.
    public func setupSteps() -> LibrarySetupSteps { makeSetupSteps() }

    /// The production wiring over the process's host.
    public static func live(
        host: BridgeHost,
        deviceName: String,
        bugReporter: BugReports,
        wiring: HostWiring
    ) -> LibrarySetup {
        live(
            host: host,
            deviceName: deviceName,
            bugReporter: bugReporter,
            wiring: wiring,
            makeBootstrap: {
                LibraryBootstrap(
                    host: host,
                    deviceName: deviceName,
                    bugReporter: bugReporter
                )
            }
        )
    }

    /// The wiring over `host` with what reads a code and what runs a restore
    /// or join, which a test over a fake host gives, since no call of the
    /// host stands in for them.
    public static func live(
        host: BridgeHost,
        deviceName: String,
        bugReporter: BugReports,
        wiring: HostWiring,
        decodeCode: @escaping @Sendable (String) throws -> BridgeCodeInfo = {
            try decodeCodeInfo(code: $0)
        },
        makeBootstrap: @escaping @MainActor @Sendable () -> LibraryBootstrap
    ) -> LibrarySetup {
        LibrarySetup(
            listLibraries: { try await host.listLibraries() },
            libraryStanding: {
                try await host.libraryStanding(libraryId: $0)
            },
            createLibrary: {
                try await host.createLibrary(
                    name: nil,
                    creatorName: $0,
                    deviceName: deviceName,
                    setup: $1
                )
            },
            savedRestoreCodes: { try await host.savedRestoreCodes() },
            forgetSavedRestoreCode: {
                try await host.forgetSavedRestoreCode(libraryId: $0)
            },
            unfinishedSetup: {
                try await host.unfinishedSetup(libraryId: $0)
            },
            unfinishedJoinFor: {
                try await host.unfinishedJoinFor(libraryId: $0)
            },
            discardUnfinishedInstallation: {
                try await host.discardUnfinishedInstallation(libraryId: $0)
            },
            makeBootstrap: makeBootstrap,
            makeLocalNetwork: {
                LocalNetworkAccess(host: host, unanswered: wiring.unanswered)
            },
            makeSetupSteps: wiring.setupSteps,
            decodeCode: decodeCode,
            bugReporter: bugReporter,
            unanswered: wiring.unanswered
        )
    }

    /// The state of the step that asks the creator's name and creates the
    /// library, handing it to `onLibraryReady` once made.
    @MainActor
    public func createForm(
        onLibraryReady: @escaping @MainActor (OpenedLibrary) -> Void
    ) -> CreateLibraryForm {
        CreateLibraryForm(
            createLibrary: createLibrary,
            makeSteps: makeSetupSteps,
            unanswered: unanswered,
            onLibraryReady: onLibraryReady
        )
    }

    /// A restore or join screen's state, starting attempts through this seam.
    @MainActor
    public func bootstrapForm(
        entry: BootstrapCodeForm.Entry,
        onLibraryReady:
            @escaping @MainActor (OpenedLibrary, BridgeError?) -> Void
    ) -> BootstrapCodeForm {
        BootstrapCodeForm(
            entry: entry,
            decodeCode: decodeCode,
            makeBootstrap: makeBootstrap,
            unfinishedSetup: unfinishedSetup,
            unfinishedJoinFor: unfinishedJoinFor,
            localNetwork: makeLocalNetwork(),
            bugReporter: bugReporter,
            unanswered: unanswered,
            onLibraryReady: onLibraryReady
        )
    }

    #if DEBUG && os(macOS)
        /// Serves `libraries` and `savedCodes`; every other operation throws. A restore, join or delete started from a shot fails at
        /// once.
        public static func stub(
            libraries: [BridgeLibrary] = [],
            savedCodes: [BridgeSavedRestoreEntry] = []
        ) -> LibrarySetup {
            LibrarySetup(
                listLibraries: { .stub(libraries) },
                libraryStanding: { _ in throw StubError.notImplemented },
                createLibrary: { _, _ in throw StubError.notImplemented },
                savedRestoreCodes: { .preview(savedCodes) },
                forgetSavedRestoreCode: { _ in
                    throw StubError.notImplemented
                },
                unfinishedSetup: { _ in nil },
                unfinishedJoinFor: { _ in nil },
                discardUnfinishedInstallation: { _ in
                    throw StubError.notImplemented
                },
                makeBootstrap: {
                    LibraryBootstrap(
                        host: BaeHost.inTemporaryFolder(),
                        deviceName: "Preview Device",
                        bugReporter: BugReports(CoreBugReporter())
                    )
                },
                makeLocalNetwork: { LocalNetworkAccess(refused: false) },
                makeSetupSteps: {
                    LibrarySetupSteps(
                        host: BaeHost.inTemporaryFolder(),
                        bugReporter: BugReports(CoreBugReporter())
                    )
                },
                bugReporter: BugReports(CoreBugReporter())
            )
        }
    #endif
}
