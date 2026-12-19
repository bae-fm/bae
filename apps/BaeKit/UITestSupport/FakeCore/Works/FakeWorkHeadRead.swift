#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// One of the work page's reads, `workHead`: it shows nothing until `setId`,
    /// which owes the value the test gave for that work, and then each value
    /// its test owes it.
    final class FakeWorkHeadRead: WorkHeadSubscription, @unchecked Sendable {
        private let line: OwedAnswers
        private let values: PullQueue<BridgeWorkHeadSnapshot>
        private let answer: @Sendable (String) throws -> BridgeWorkSummary?

        init(
            line: OwedAnswers,
            answer: @escaping @Sendable (String) throws -> BridgeWorkSummary?
        ) {
            self.line = line
            self.answer = answer
            values = PullQueue(
                line: line,
                name: "WorkHeadSubscription",
                arguments: .nothing,
                owesFirstAnswer: true
            )
            super.init(noHandle: WorkHeadSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake read is made by init(line:answer:)")
        }

        override func setId(id: String) throws {
            line.record("workHead.setId", id)
            values.reads(id)
            values.owe(BridgeWorkHeadSnapshot(id: id, value: try answer(id)))
        }

        override func next() async throws -> BridgeWorkHeadSnapshot {
            try await values.next()
        }

        override func cancel() async throws { values.cancel() }
    }
#endif
