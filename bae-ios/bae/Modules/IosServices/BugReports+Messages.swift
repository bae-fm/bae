import BaeKit
import SwiftUI
import os.log

extension BugReports {
    /// A bug the app found in what it was handed: log it in `logger`, send it
    /// to the bug reporter and tell the person something went wrong.
    @MainActor
    public func reportAndTell(
        _ operation: String,
        detail: String,
        messages: SessionMessages,
        logger: BaeLogger
    ) {
        logger.error("\(operation) failed: \(detail)")
        report(operation: operation, detail: detail)
        messages.show(DisplayError(line: localizedCoreString("core.error.category.internal")))
    }
}
