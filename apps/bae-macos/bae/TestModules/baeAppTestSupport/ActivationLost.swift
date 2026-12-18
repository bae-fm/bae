/// The app lost activation while an interaction test counted: another app
/// that takes focus makes the window lay out once more, work that no user
/// action caused, so such a count is no measurement.
struct ActivationLost: Error, CustomStringConvertible {
    let interaction: String
    /// The app that became active in place of this one, when macOS named one.
    let cause: String?

    var description: String {
        let lost =
            "the app lost activation during the count of \(interaction)"
        guard let cause else { return lost }
        return "\(lost): \(cause)"
    }
}
