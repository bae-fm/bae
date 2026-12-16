#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// The header of the person page: it shows nothing until `setId`, which owes
    /// the head the test gave for that person.
    final class FakePersonHeadRead: PersonHeadSubscription, @unchecked Sendable
    {
        private let line: OwedAnswers
        private let values: PullQueue<BridgePersonHeadSnapshot>
        private let answer: @Sendable (String) -> BridgePersonHead?

        init(
            line: OwedAnswers,
            answer: @escaping @Sendable (String) -> BridgePersonHead?
        ) {
            self.line = line
            self.answer = answer
            values = PullQueue(line: line, name: "PersonHeadSubscription")
            super.init(noHandle: PersonHeadSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake read is made by init(line:answer:)")
        }

        override func setId(id: String) throws {
            line.record("personHead.setId", id)
            values.owe(BridgePersonHeadSnapshot(id: id, value: answer(id)))
        }

        override func next() async throws -> BridgePersonHeadSnapshot {
            try await values.next()
        }

        override func cancel() async throws { values.cancel() }
    }
#endif
