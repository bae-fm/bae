/// A key press that moves the import list's selection to a release core names.
public enum ImportListKeyPress: Sendable {
    case arrow(ArrowPress)
    /// The letters typed so far to name a release, as AppKit keeps them.
    case typed(String)
}
