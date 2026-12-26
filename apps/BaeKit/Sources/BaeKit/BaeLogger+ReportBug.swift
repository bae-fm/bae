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
}
