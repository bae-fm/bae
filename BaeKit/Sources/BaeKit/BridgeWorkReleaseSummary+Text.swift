extension BridgeWorkReleaseSummary {
    /// The release's media before its given name. A described name already
    /// includes the media, and a numbered name has no media.
    public var metadataText: String {
        switch name {
        case .described, .numbered:
            name.text
        case .named:
            FactList.joined([PressingText.line(media), name.text])
        }
    }
}
