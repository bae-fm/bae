#if DEBUG
    import BaeKit
    import BaeKitStore

    /// The joins and restores a fake host's device has under way, which a
    /// test sets and the host's listings answer.
    public final class FakeUnfinishedWork: Sendable {
        public let joins = Recorded<[BridgeUnfinishedJoin]>([])
        /// The restores onto this device that stopped partway.
        public let restores = Recorded<[BridgeUnfinishedRestore]>([])
        /// The library whose unfinished join can't be read, until the app
        /// discards it: listing the joins fails, naming it.
        public let unreadableInstallation = Recorded<String?>(nil)

        /// What listing the joins answers.
        func listedJoins() throws -> [BridgeUnfinishedJoin] {
            if let libraryId = unreadableInstallation.value {
                throw BridgeError.Diagnostic(
                    category: .unfinishedInstallationUnreadable(
                        libraryId: libraryId
                    ),
                    detail: "invalid store settings"
                )
            }
            return joins.value
        }
    }
#endif
