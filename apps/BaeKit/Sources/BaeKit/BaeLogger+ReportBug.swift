extension BaeLogger {
    /// Logs a bug, reports it to `reporter` when there is one, else logs that
    /// no reporter was told, and gives the caller the diagnostic to present.
    @discardableResult
    public func reportBug(
        operation: String,
        detail: String,
        to reporter: (any BridgeBugReporter)?
    ) -> BridgeError {
        if let reporter {
            error("\(operation) failed: \(detail)")
            reporter.report(operation: operation, detail: detail)
        }
        else {
            error(
                "\(operation) failed, with no bug reporter to tell: \(detail)"
            )
        }
        return .Diagnostic(
            category: .internal,
            detail: "\(operation): \(detail)"
        )
    }
}
