#if DEBUG
    /// The app lost activation while an interaction test counted: another app
    /// that takes focus makes the window lay out once more, work that no user
    /// action caused, so such a count is no measurement.
    public struct ActivationLost: Error, CustomStringConvertible {
        public let interaction: String
        /// What took activation from the app, where the platform tells: the
        /// Mac names the app that became active, and the iPhone tells nothing.
        public let cause: String?

        public init(interaction: String, cause: String? = nil) {
            self.interaction = interaction
            self.cause = cause
        }

        public var description: String {
            let lost =
                "the app lost activation during the count of \(interaction)"
            guard let cause else { return lost }
            return "\(lost): \(cause)"
        }
    }
#endif
