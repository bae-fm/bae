extension BridgeWorkReleaseSummary {
    /// The release's media before its given name. A described name already
    /// includes the media, and a numbered name has no media.
    public func metadataText(reportingTo bugReporter: any BridgeBugReporter)
        -> String
    {
        switch name {
        case .described, .numbered:
            name.text(reportingTo: bugReporter)
        case .named:
            FactList.joined([
                PressingText.line(media, reportingTo: bugReporter),
                name.text(reportingTo: bugReporter),
            ])
        }
    }
}
