#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// One of the work page's reads, `workTracks`: it shows nothing until `setId`,
    /// which owes the value the test gave for that work, and then each value
    /// its test owes it.
    final class FakeWorkTracksRead: WorkTracksSubscription, @unchecked Sendable
    {
        private let line: OwedAnswers
        private let values: PullQueue<BridgeWorkTracksSnapshot>
        private let answer: @Sendable (String) throws -> [BridgeListedTrack]?

        init(
            line: OwedAnswers,
            answer: @escaping @Sendable (String) throws -> [BridgeListedTrack]?
        ) {
            self.line = line
            self.answer = answer
            values = PullQueue(
                line: line,
                name: "WorkTracksSubscription",
                arguments: .nothing,
                owesFirstAnswer: true
            )
            super.init(noHandle: WorkTracksSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake read is made by init(line:answer:)")
        }

        override func setId(id: String) throws {
            line.record("workTracks.setId", id)
            values.reads(id)
            values.owe(BridgeWorkTracksSnapshot(id: id, value: try answer(id)))
        }

        override func next() async throws -> BridgeWorkTracksSnapshot {
            try await values.next()
        }

        override func cancel() async throws { values.cancel() }
    }
#endif
