extension BaeLogger {
    /// Logs a bug in full, reports its `uploadDescription` to `reporter` when
    /// there is one, else logs that no reporter was told, and gives the caller
    /// the diagnostic to present on the device, with the bug's full text.
    @discardableResult
    public func reportBug(
        operation: StaticString,
        detail bug: AppBug,
        to reporter: BugReports?
    ) -> BridgeError {
        if let reporter {
            error("\(operation) failed: \(bug.localText)")
            reporter.report(operation: operation, bug)
        }
        else {
            error(
                "\(operation) failed, with no bug reporter to tell: \(bug.localText)"
            )
        }
        return .Diagnostic(
            category: .internal,
            detail: "\(operation): \(bug.localText)"
        )
    }

    /// Reports `error`, which `operation` threw, as the bug `detail`, as
    /// `reportBug` does, and gives what to show of it. An error with nothing
    /// to show, as `failure` decides, is no bug: nil, logged at debug level.
    @discardableResult
    public func reportFailureAsBug(
        _ error: any Error,
        operation: StaticString,
        detail: StaticString,
        to reporter: BugReports?
    ) -> DisplayError? {
        guard let shown = displayed(error, of: "\(operation) failed") else {
            return nil
        }
        reportBug(
            operation: operation,
            detail: AppBug(detail, error: error),
            to: reporter
        )
        return shown
    }

    /// Gives what to show of `error`, which `operation` threw, and reports it
    /// as `reportFailureAsBug` does when core files it as a bug of bae's own.
    @discardableResult
    public func reportIfBug(
        _ error: any Error,
        operation: StaticString,
        detail: StaticString,
        to reporter: BugReports?
    ) -> DisplayError? {
        guard (error as? BridgeError)?.isBug != false else {
            return displayed(error, of: "\(operation) failed")
        }
        return reportFailureAsBug(
            error,
            operation: operation,
            detail: detail,
            to: reporter
        )
    }
}
