#if DEBUG && os(macOS)
    import BaeKit
    import BaeKitStore

    /// The object core hands for one save of the release editor's form. Its
    /// stop releases the held save, which then fails as cancelled.
    final class FakeReleaseSave: BridgeReleaseSave, @unchecked Sendable {
        private let line: OwedAnswers
        private let stopped = Recorded(false)

        init(line: OwedAnswers) {
            self.line = line
            super.init(noHandle: BridgeReleaseSave.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake core save is made by init(line:)")
        }

        /// Whether the app stopped the save.
        var isStopped: Bool {
            stopped.change { $0 }
        }

        override func stop() {
            line.record("releaseSave.stop")
            stopped.change { $0 = true }
            line.release(call: "saveReleaseEdit")
        }
    }

    /// Whether a save waits on a busy MusicBrainz: not until a test owes that
    /// it does, since the fake's saves look nothing up.
    final class FakeReleaseSaveWaitRead: ReleaseSaveWaitSubscription,
        @unchecked Sendable
    {
        private let values: PullQueue<Bool>

        init(line: OwedAnswers) {
            values = PullQueue(
                line: line,
                name: "ReleaseSaveWaitSubscription",
                arguments: .nothing,
                owesFirstAnswer: true
            )
            super.init(noHandle: ReleaseSaveWaitSubscription.NoHandle())
            values.owe(false)
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake core read is made by init(line:)")
        }

        /// Owes the reader `waits` as the save's next one.
        func owe(_ waits: Bool) {
            values.owe(waits)
        }

        override func next() async throws -> Bool {
            try await values.next()
        }

        override func cancel() async throws { values.cancel() }
    }
#endif
