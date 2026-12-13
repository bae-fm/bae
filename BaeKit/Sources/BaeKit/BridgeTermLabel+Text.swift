extension BridgeTermLabel {
    /// The value's word in the current locale, or its term as printed.
    public var text: String {
        switch self {
        case .localized(let key):
            localizedCoreString(key)
        case .verbatim(let text):
            text
        }
    }
}
