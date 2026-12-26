#if DEBUG
    import BaeKit

    /// One of the album page's reads, `releaseStorageBand`: it shows nothing until `setId`, which
    /// owes the value the test gave for that id, and then each value its
    /// test owes it.
    final class FakeReleaseStorageBandRead: ReleaseStorageBandSubscription,
        @unchecked Sendable
    {
        private let read: SelectedRead<String, BridgeReleaseStorageBandSnapshot>

        init(
            line: OwedAnswers,
            answer: @escaping @Sendable (String) -> BridgeReleaseStorageBand?
        ) {
            read = SelectedRead(
                line: line,
                name: "ReleaseStorageBandSubscription",
                setIdCall: "releaseStorageBand.setId",
                awaitsFirstAnswer: true
            ) { id in
                BridgeReleaseStorageBandSnapshot(id: id, value: answer(id))
            }
            super.init(noHandle: ReleaseStorageBandSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake read is made by init(line:answer:)")
        }

        override func setId(id: String) throws { read.setId(id) }

        func changed(id: String) { read.changed(id: id) }

        override func next() async throws -> BridgeReleaseStorageBandSnapshot {
            try await read.next()
        }

        override func cancel() async throws { try await read.cancel() }
    }
#endif
