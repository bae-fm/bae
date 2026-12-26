import Foundation

/// An address core handed over, which the app opens.
public enum CoreAddress {
    /// Open the address or report the bug and show its diagnostic.
    @MainActor
    public static func open(
        _ address: String,
        operation: StaticString,
        reporting: (logger: BaeLogger, reporter: BugReports),
        showFailure: (BridgeError) -> Void,
        using open: (URL) -> Void
    ) {
        guard let url = URL(string: address) else {
            let error = reporting.logger.reportBug(
                operation: operation,
                detail: "core supplied an invalid URL",
                to: reporting.reporter
            )
            showFailure(error)
            return
        }
        open(url)
    }
}
