extension BridgeReleaseChoice {
    /// The release picker’s label in the current locale.
    public func displayName(reportingTo bugReporter: any BridgeBugReporter)
        -> String
    {
        name.text(reportingTo: bugReporter)
    }
}
