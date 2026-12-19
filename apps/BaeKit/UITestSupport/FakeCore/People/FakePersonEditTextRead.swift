#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// The editor's text read: it shows nothing until `setId`, which owes the
    /// text the test gave for that person.
    final class FakePersonEditTextRead: PersonEditTextSubscription,
        @unchecked Sendable
    {
        private let line: OwedAnswers
        private let values: PullQueue<BridgePersonEditTextSnapshot>
        private let answer:
            @Sendable (BridgePersonEditTextRequest) throws ->
                BridgePersonEditText

        init(
            line: OwedAnswers,
            answer:
                @escaping @Sendable (BridgePersonEditTextRequest) throws ->
                BridgePersonEditText
        ) {
            self.line = line
            self.answer = answer
            values = PullQueue(
                line: line,
                name: "PersonEditTextSubscription",
                arguments: .nothing,
                owesFirstAnswer: true
            )
            super.init(noHandle: PersonEditTextSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake read is made by init(line:answer:)")
        }

        override func setId(id: BridgePersonEditTextRequest) throws {
            line.record(
                "personEditText.setId",
                "\(id.personId), \(id.language ?? "nil")"
            )
            values.reads("\(id.personId), \(id.language ?? "nil")")
            values.owe(
                BridgePersonEditTextSnapshot(id: id, value: try answer(id))
            )
        }

        override func next() async throws -> BridgePersonEditTextSnapshot {
            try await values.next()
        }

        override func cancel() async throws { values.cancel() }
    }
#endif
