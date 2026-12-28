#if DEBUG
    import BaeKit
    import BaeKitStore

    /// The removal of a `FakeAppHandle`'s library: what a test has it fail
    /// with or leave on the device, and what the last call received.
    public final class FakeHandleRemoval: Sendable {
        /// The closing the last removal received.
        public let closing = Recorded<BridgeLibraryClosing?>(nil)
        /// What the removal fails with, when a test sets it.
        public let error = Recorded<BridgeError?>(nil)
        /// What the removal leaves on the device, when a test sets it.
        public let leaves = Recorded<BridgeUnfinishedRemoval?>(nil)

        private let line: OwedAnswers
        private let libraryId: String
        private let removed: @Sendable () -> Void

        init(
            _ line: OwedAnswers,
            _ libraryId: String,
            _ removed: @escaping @Sendable () -> Void
        ) {
            self.line = line
            self.libraryId = libraryId
            self.removed = removed
        }

        func answer(closing received: BridgeLibraryClosing?) async throws
            -> BridgeLibraryRemoval
        {
            closing.change { $0 = received }
            return try await line.cancellableCall("removeLibrary", libraryId) {
                [error, leaves, removed] in
                if let failure = error.value { throw failure }
                removed()
                return leaves.value.map { .unfinished(removal: $0) }
                    ?? .removed
            }
        }
    }
#endif
