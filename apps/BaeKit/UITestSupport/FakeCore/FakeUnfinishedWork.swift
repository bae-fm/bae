#if DEBUG
    import BaeKit
    import BaeKitStore

    /// The join or restore that a fake host's device has under way, which a
    /// test sets and the host's look for one answers.
    public final class FakeUnfinishedWork: Sendable {
        public let setup = Recorded<BridgeUnfinishedSetup?>(nil)
        /// The library whose unfinished join can't be read, until the app
        /// discards it: looking for a setup fails, naming it.
        public let unreadableInstallation = Recorded<String?>(nil)

        /// What the look for an unfinished setup answers.
        func foundSetup() throws -> BridgeUnfinishedSetup? {
            if let libraryId = unreadableInstallation.value {
                throw BridgeError.Diagnostic(
                    category: .unfinishedInstallationUnreadable(
                        libraryId: libraryId
                    ),
                    detail: "invalid store settings"
                )
            }
            return setup.value
        }
    }
#endif
