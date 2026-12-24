import BaeKit
import BaeKitStore

/// What the apps make over the process's host that a bridge call can't
/// stand in for: the steps of an open, a close, a setup and a device reset,
/// which are made from the host, and a library's handle, which a free function
/// opens. A test gives its own over a fake host.
public struct HostWiring: Sendable {
    public let openProgress: @Sendable () -> LibraryOpenProgress
    public let closingSteps: @Sendable () -> LibraryClosingSteps
    public let setupSteps: @Sendable () -> LibrarySetupSteps
    public let resetSteps: @MainActor @Sendable () -> DeviceResetSteps
    /// The counter a fake host shares with the libraries it opens.
    public let unanswered: UnansweredCount?
    /// Opens the library `libraryId`, writing the open's steps into the
    /// opening's stream.
    public let openHandle:
        @Sendable (
            _ libraryId: String, _ restorePlayback: Bool, BridgeLibraryOpening
        )
            throws -> AppHandle

    public init(
        openProgress: @escaping @Sendable () -> LibraryOpenProgress,
        closingSteps: @escaping @Sendable () -> LibraryClosingSteps,
        setupSteps: @escaping @Sendable () -> LibrarySetupSteps,
        resetSteps: @escaping @MainActor @Sendable () -> DeviceResetSteps,
        unanswered: UnansweredCount? = nil,
        openHandle:
            @escaping @Sendable (String, Bool, BridgeLibraryOpening) throws
            -> AppHandle
    ) {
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
        bugReporter: any BridgeBugReporter
    ) -> HostWiring {
        HostWiring(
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
            openHandle: { libraryId, restorePlayback, opening in
                try initApp(
                    libraryId: libraryId,
                    restorePlayback: restorePlayback,
                    host: host,
                    opening: opening
                )
            }
        )
    }
}
