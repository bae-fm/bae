extension BridgeFactLine {
    /// The line's parts in the viewer's language, joined with the separator
    /// core named.
    public var text: String {
        terms.map(\.text).joined(separator: separator.text)
    }
}
