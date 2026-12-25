extension BridgeReleaseArea {
    /// The area's name in the current locale.
    public func text(reportingTo bugReporter: any BridgeBugReporter) -> String {
        switch self {
        case .country(let code):
            PressingText.countryName(code, reportingTo: bugReporter)
        case .region(let region):
            localizedCoreString(bridgeRegionKey(region: region))
        }
    }
}
