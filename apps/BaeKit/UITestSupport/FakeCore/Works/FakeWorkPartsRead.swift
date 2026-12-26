#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// One of the work page's reads, `workParts`: it shows nothing until `setId`,
    /// which owes the value the test gave for that work, and then each value
    /// its test owes it.
    final class FakeWorkPartsRead: WorkPartsSubscription, @unchecked Sendable {
        private let line: OwedAnswers
        private let values: PullQueue<BridgeWorkPartsSnapshot>
        private let answer: @Sendable (String) throws -> [BridgeWorkSummary]?

        init(
            line: OwedAnswers,
            answer: @escaping @Sendable (String) throws -> [BridgeWorkSummary]?
        ) {
            self.line = line
            self.answer = answer
            values = PullQueue(
                line: line,
                name: "WorkPartsSubscription",
                arguments: .nothing,
                owesFirstAnswer: true
            )
            super.init(noHandle: WorkPartsSubscription.NoHandle())
        }

        /// The next pull fails with `error`, once the test hands it on.
        func fail(with error: any Error) {
            values.owe(failure: error)
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake read is made by init(line:answer:)")
        }

        override func setId(id: String) throws {
            line.record("workParts.setId", id)
            values.reads(id)
            values.owe(BridgeWorkPartsSnapshot(id: id, value: try answer(id)))
        }

        override func next() async throws -> BridgeWorkPartsSnapshot {
            try await values.next()
        }

        override func cancel() async throws { values.cancel() }
    }
#endif
