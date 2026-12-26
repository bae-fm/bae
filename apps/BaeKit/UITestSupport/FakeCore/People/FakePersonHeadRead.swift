#if DEBUG
    import BaeKit

    final class FakePersonHeadRead: PersonHeadSubscription,
        @unchecked Sendable
    {
        private let read: SelectedRead<String, BridgePersonHeadSnapshot>

        init(
            line: OwedAnswers,
            answer: @escaping @Sendable (String) throws -> BridgePersonHead?
        ) {
            read = SelectedRead(
                line: line,
                name: "PersonHeadSubscription",
                setIdCall: "personHead.setId",
                awaitsFirstAnswer: true
            ) { id in
                BridgePersonHeadSnapshot(id: id, value: try answer(id))
            }
            super.init(noHandle: PersonHeadSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake read is made by init(line:answer:)")
        }

        override func setId(id: String) throws { read.setId(id) }

        func changed(id: String) { read.changed(id: id) }

        override func next() async throws -> BridgePersonHeadSnapshot {
            try await read.next()
        }

        override func cancel() async throws { try await read.cancel() }
    }
#endif
