#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// One of the album page's reads, `releaseStorageBand`: it shows nothing until `setId`, which
    /// owes the value the test gave for that id, and then each value its
    /// test owes it.
    final class FakeReleaseStorageBandRead: ReleaseStorageBandSubscription,
        @unchecked Sendable
    {
        private let line: OwedAnswers
        private let values: PullQueue<BridgeReleaseStorageBandSnapshot>
        private let answer: @Sendable (String) -> BridgeReleaseStorageBand?
        private let selected = Recorded<String?>(nil)

        init(
            line: OwedAnswers,
            answer: @escaping @Sendable (String) -> BridgeReleaseStorageBand?
        ) {
            self.line = line
            self.answer = answer
            values = PullQueue(
                line: line,
                name: "ReleaseStorageBandSubscription"
            )
            super.init(noHandle: ReleaseStorageBandSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake read is made by init(line:answer:)")
        }

        override func setId(id: String) throws {
            line.record("releaseStorageBand.setId", "\(id)")
            selected.change { $0 = id }
            values.owe(
                BridgeReleaseStorageBandSnapshot(id: id, value: answer(id))
            )
        }

        func changed(id: String) {
            if selected.value == id {
                values.owe(
                    BridgeReleaseStorageBandSnapshot(id: id, value: answer(id))
                )
            }
        }

        override func next() async throws -> BridgeReleaseStorageBandSnapshot {
            try await values.next()
        }

        override func cancel() async throws { values.cancel() }
    }
#endif
