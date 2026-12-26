import BaeKit
import OSLog

private let logger = Logger.bae("LightboxFailure")

/// Why the lightbox's picture did not load or zoom: what core said, if it
/// said anything to show, and whether trying again can get past it.
public struct LightboxFailure: Equatable, Sendable {
    public let error: DisplayError?
    public let offersRetry: Bool

    /// Why `operation` failed with `error`: a failure core reported, whose
    /// error says whether trying again can help, or else a bug in the app,
    /// which goes to `bugReporter` and offers no Retry.
    public init(
        of error: any Error,
        operation: StaticString,
        bugReporter: BugReports
    ) {
        guard error is BridgeError else {
            logger.reportBug(
                operation: operation,
                detail: AppBug(
                    "the picture failed with an error that core did not give",
                    error: error
                ),
                to: bugReporter
            )
            self = .bug
            return
        }
        let shown = DisplayError(error)
        self.error = shown
        offersRetry = shown?.offersRetry ?? false
    }

    private init(offersRetry: Bool) {
        error = nil
        self.offersRetry = offersRetry
    }

    /// The store found no bytes for the image, which another read may find.
    public static let noBytes = LightboxFailure(offersRetry: true)
    /// The bytes are not an image this device decodes: reading them again gets
    /// the same bytes.
    public static let undecodable = LightboxFailure(offersRetry: false)
    /// A bug in the viewer, which goes to the bug report.
    public static let bug = LightboxFailure(offersRetry: false)
}
