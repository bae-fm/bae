extension BridgeReleaseChoice {
    /// The release picker’s label in the current locale.
    public func displayName(reportingTo bugReporter: BugReports)
        -> String
    {
        name.text(reportingTo: bugReporter)
    }
}
