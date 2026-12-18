/// The app's activation changed while an interaction test counted: the app's
/// windows lay out once more as those of an active or an inactive app, work
/// that no user action caused, so such a count is no measurement.
struct ActivationChanged: Error, CustomStringConvertible {
    let interaction: String
    /// Whether the app was active as the count began.
    let wasActive: Bool
    /// The app that became active, when macOS named one.
    let cause: String?

    var description: String {
        let change =
            wasActive
            ? "the app lost activation during the count of \(interaction)"
            : "the app became active during the count of \(interaction), which ran outside a foreground turn"
        guard let cause else { return change }
        return "\(change): \(cause)"
    }
}
