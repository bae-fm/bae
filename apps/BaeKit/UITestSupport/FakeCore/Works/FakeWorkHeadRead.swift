#if DEBUG
    import BaeKit
    import BaeKitStore

    /// One of the work page's reads, `workHead`: it shows nothing until `setId`,
    /// which owes the value the test gave for that work, and then the value
    /// again each time the test says the work changed.
    final class FakeWorkHeadRead: WorkHeadSubscription, @unchecked Sendable {
        private let read: SelectedRead<String, BridgeWorkHeadSnapshot>

        init(
            line: OwedAnswers,
            answer: @escaping @Sendable (String) throws -> BridgeWorkSummary?
        ) {
            read = SelectedRead(
                line: line,
                name: "WorkHeadSubscription",
                setIdCall: "workHead.setId",
                awaitsFirstAnswer: true
            ) { id in
                BridgeWorkHeadSnapshot(id: id, value: try answer(id))
            }
            super.init(noHandle: WorkHeadSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake read is made by init(line:answer:)")
        }

        override func setId(id: String) throws { read.setId(id) }

        func changed(id: String) { read.changed(id: id) }

        override func next() async throws -> BridgeWorkHeadSnapshot {
            try await read.next()
        }

        override func cancel() async throws { try await read.cancel() }
    }
#endif
