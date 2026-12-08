extension BaeLogger {
    /// Logs and reports a bug, and gives its caller the diagnostic to present.
    @discardableResult
    public func reportBug(
        operation: String,
        detail: String,
        to reporter: any BridgeBugReporter
    ) -> BridgeError {
        error("\(operation) failed: \(detail)")
        reporter.report(operation: operation, detail: detail)
        return .Diagnostic(
            category: .internal,
            detail: "\(operation): \(detail)"
        )
    }

    /// Logs a bug, and reports it to `reporter` when there is one: a view
    /// that is built before its bug reporter arrives still logs.
    public func reportBug(
        operation: String,
        detail: String,
        to reporter: (any BridgeBugReporter)?
    ) {
        guard let reporter else {
            error(
                "\(operation) failed, with no bug reporter to tell: \(detail)"
            )
            return
        }
        reportBug(operation: operation, detail: detail, to: reporter)
    }
}
