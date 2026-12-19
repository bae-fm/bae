#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// One of the work page's reads, `workReleases`: it shows nothing until `setId`,
    /// which owes the value the test gave for that work, and then each value
    /// its test owes it.
    final class FakeWorkReleasesRead: WorkReleasesSubscription,
        @unchecked Sendable
    {
        private let line: OwedAnswers
        private let values: PullQueue<BridgeWorkReleasesSnapshot>
        private let answer:
            @Sendable (String) throws -> [BridgeWorkReleaseSummary]?

        init(
            line: OwedAnswers,
            answer:
                @escaping @Sendable (String) throws ->
                [BridgeWorkReleaseSummary]?
        ) {
            self.line = line
            self.answer = answer
            values = PullQueue(
                line: line,
                name: "WorkReleasesSubscription",
                arguments: .nothing,
                owesFirstAnswer: true
            )
            super.init(noHandle: WorkReleasesSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake read is made by init(line:answer:)")
        }

        override func setId(id: String) throws {
            line.record("workReleases.setId", id)
            values.reads(id)
            values.owe(
                BridgeWorkReleasesSnapshot(id: id, value: try answer(id))
            )
        }

        override func next() async throws -> BridgeWorkReleasesSnapshot {
            try await values.next()
        }

        override func cancel() async throws { values.cancel() }
    }
#endif
