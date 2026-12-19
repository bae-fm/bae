#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// One of the album page's reads, `albumReleaseChoices`: it shows nothing until `setId`, which
    /// owes the value the test gave for that id, and then each value its
    /// test owes it.
    final class FakeAlbumReleaseChoicesRead: AlbumReleaseChoicesSubscription,
        @unchecked Sendable
    {
        private let line: OwedAnswers
        private let values: PullQueue<BridgeAlbumReleaseChoicesSnapshot>
        private let answer:
            @Sendable (BridgeAlbumDetailRequest) -> BridgeAlbumReleaseChoices?

        init(
            line: OwedAnswers,
            answer:
                @escaping @Sendable (BridgeAlbumDetailRequest) ->
                BridgeAlbumReleaseChoices?
        ) {
            self.line = line
            self.answer = answer
            values = PullQueue(
                line: line,
                name: "AlbumReleaseChoicesSubscription",
                arguments: .nothing,
                owesFirstAnswer: true
            )
            super.init(noHandle: AlbumReleaseChoicesSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake read is made by init(line:answer:)")
        }

        override func setId(id: BridgeAlbumDetailRequest) throws {
            line.record("albumReleaseChoices.setId", "\(id)")
            values.reads("\(id)")
            values.owe(
                BridgeAlbumReleaseChoicesSnapshot(id: id, value: answer(id))
            )
        }

        override func next() async throws -> BridgeAlbumReleaseChoicesSnapshot {
            try await values.next()
        }

        override func cancel() async throws { values.cancel() }
    }
#endif
