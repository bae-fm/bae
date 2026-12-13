extension BaeLogger {
    /// Logs a bug, reports it when the reporter is available, and gives the
    /// caller the diagnostic to present.
    @discardableResult
    public func reportBug(
        operation: String,
        detail: String,
        to reporter: (any BridgeBugReporter)?
    ) -> BridgeError {
        error("\(operation) failed: \(detail)")
        reporter?.report(operation: operation, detail: detail)
        return .Diagnostic(
            category: .internal,
            detail: "\(operation): \(detail)"
        )
    }
}
