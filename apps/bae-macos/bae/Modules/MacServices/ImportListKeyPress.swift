/// A key press that moves the import list's selection to a release core names.
public enum ImportListKeyPress: Sendable {
    case arrow(ArrowPress)
    /// The letters typed so far to name a release, as AppKit keeps them, and
    /// the number of the run of typing they belong to.
    case typed(String, run: Int)
}
