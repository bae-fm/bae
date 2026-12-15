extension BridgeReleaseArea {
    /// The area's name in the current locale.
    public var text: String {
        switch self {
        case .country(let code):
            PressingText.countryName(code)
        case .region(let region):
            localizedCoreString(bridgeRegionKey(region: region))
        }
    }
}
