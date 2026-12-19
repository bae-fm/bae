#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// One of the album page's reads, `albumRelease`: it shows nothing until `setId`, which
    /// owes the value the test gave for that id, and then each value its
    /// test owes it.
    final class FakeAlbumReleaseRead: AlbumReleaseSubscription,
        @unchecked Sendable
    {
        private let line: OwedAnswers
        private let values: PullQueue<BridgeAlbumReleaseSnapshot>
        private let answer:
            @Sendable (BridgeAlbumDetailRequest) -> BridgeRelease?

        init(
            line: OwedAnswers,
            answer:
                @escaping @Sendable (BridgeAlbumDetailRequest) -> BridgeRelease?
        ) {
            self.line = line
            self.answer = answer
            values = PullQueue(
                line: line,
                name: "AlbumReleaseSubscription",
                arguments: .nothing,
                owesFirstAnswer: true
            )
            super.init(noHandle: AlbumReleaseSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake read is made by init(line:answer:)")
        }

        override func setId(id: BridgeAlbumDetailRequest) throws {
            line.record("albumRelease.setId", "\(id)")
            values.reads("\(id)")
            values.owe(BridgeAlbumReleaseSnapshot(id: id, value: answer(id)))
        }

        override func next() async throws -> BridgeAlbumReleaseSnapshot {
            try await values.next()
        }

        override func cancel() async throws { values.cancel() }
    }
#endif
