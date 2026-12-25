extension BridgeFactLine {
    /// The line's parts in the viewer's language, joined with the separator
    /// core named.
    public func text(reportingTo bugReporter: any BridgeBugReporter) -> String {
        terms.map { $0.text(reportingTo: bugReporter) }
            .joined(separator: separator.text)
    }
}
