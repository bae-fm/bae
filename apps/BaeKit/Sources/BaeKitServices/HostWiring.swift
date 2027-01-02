import BaeKit
import BaeKitStore

/// What the apps make over the process's host that a bridge call can't
/// stand in for: what a start of the app or an open of a library is followed
/// through, the steps of an open, a close, a setup and a device reset, which
/// are made from the host, and the handle of a library to remove, which a
/// free function opens. A test gives its own over a fake host.
public struct HostWiring: Sendable {
    public let loading: @MainActor @Sendable () -> LibraryLoading
    public let openProgress: @Sendable () -> LibraryOpenProgress
    public let closingSteps: @Sendable () -> LibraryClosingSteps
    public let setupSteps: @Sendable () -> LibrarySetupSteps
    public let resetSteps: @MainActor @Sendable () -> DeviceResetSteps
    /// The counter a fake host shares with the libraries it opens.
    public let unanswered: UnansweredCount?
    /// Opens the library `libraryId` to remove it, writing the open's steps into the
    /// opening's stream.
    public let openHandle:
        @Sendable (
            _ libraryId: String, BridgeLibraryOpening
        )
            throws -> AppHandle

    public init(
        loading: @escaping @MainActor @Sendable () -> LibraryLoading,
        openProgress: @escaping @Sendable () -> LibraryOpenProgress,
        closingSteps: @escaping @Sendable () -> LibraryClosingSteps,
        setupSteps: @escaping @Sendable () -> LibrarySetupSteps,
        resetSteps: @escaping @MainActor @Sendable () -> DeviceResetSteps,
        unanswered: UnansweredCount? = nil,
        openHandle:
            @escaping @Sendable (String, BridgeLibraryOpening) throws
            -> AppHandle
    ) {
        self.loading = loading
        self.openProgress = openProgress
        self.closingSteps = closingSteps
        self.setupSteps = setupSteps
        self.resetSteps = resetSteps
        self.unanswered = unanswered
        self.openHandle = openHandle
    }

    /// The production wiring over the process's host.
    public static func live(
        host: BridgeHost,
        bugReporter: BugReports
    ) -> HostWiring {
        HostWiring(
            loading: {
                LibraryLoading(
                    loading: BridgeLibraryLoading(host: host),
                    cancellation: BridgeCancellation(),
                    bugReporter: bugReporter
                )
            },
            openProgress: {
                LibraryOpenProgress(host: host, bugReporter: bugReporter)
            },
            closingSteps: {
                LibraryClosingSteps(host: host, bugReporter: bugReporter)
            },
            setupSteps: {
                LibrarySetupSteps(host: host, bugReporter: bugReporter)
            },
            resetSteps: {
                DeviceResetSteps(host: host, bugReporter: bugReporter)
            },
            openHandle: { libraryId, opening in
                try initApp(
                    libraryId: libraryId,
                    host: host,
                    opening: opening
                )
            }
        )
    }
}
