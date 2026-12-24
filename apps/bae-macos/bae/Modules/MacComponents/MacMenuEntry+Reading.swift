import BaeKitViews

extension MacMenuEntry {
    /// The line that stands for lines core has not sent, which chooses
    /// nothing.
    public static var reading: MacMenuEntry {
        .item(
            MacMenuItem(
                verbatim: String(localized: "Reading…"),
                disabled: true
            ) {}
        )
    }
}
