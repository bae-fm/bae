#if DEBUG
    /// The app lost activation while an interaction test counted: another app
    /// that takes focus makes the window lay out once more, work that no user
    /// action caused, so such a count is no measurement.
    public struct ActivationLost: Error, CustomStringConvertible {
        public let interaction: String

        public init(interaction: String) {
            self.interaction = interaction
        }

        public var description: String {
            "the app lost activation during the count of \(interaction)"
        }
    }
#endif
