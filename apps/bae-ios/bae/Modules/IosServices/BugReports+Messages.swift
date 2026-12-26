import BaeKit
import SwiftUI
import os.log

extension BugReports {
    /// A bug the app found in what it was handed: log it in `logger`, send it
    /// to the bug reporter and tell the person something went wrong.
    @MainActor
    public static func reportAndTell(
        _ operation: StaticString,
        detail: AppBug,
        reporter: BugReports,
        messages: SessionMessages,
        logger: BaeLogger
    ) {
        let error = logger.reportBug(operation: operation, detail: detail, to: reporter)
        messages.show(error)
    }
}
