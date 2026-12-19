#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// One of the album page's reads, `albumTrackList`: it shows nothing until `setId`, which
    /// owes the value the test gave for that id, and then each value its
    /// test owes it.
    final class FakeAlbumTrackListRead: AlbumTrackListSubscription,
        @unchecked Sendable
    {
        private let line: OwedAnswers
        private let values: PullQueue<BridgeAlbumTrackListSnapshot>
        private let answer:
            @Sendable (BridgeAlbumDetailRequest) -> BridgeAlbumTrackList?

        init(
            line: OwedAnswers,
            answer:
                @escaping @Sendable (BridgeAlbumDetailRequest) ->
                BridgeAlbumTrackList?
        ) {
            self.line = line
            self.answer = answer
            values = PullQueue(
                line: line,
                name: "AlbumTrackListSubscription",
                arguments: .nothing,
                owesFirstAnswer: true
            )
            super.init(noHandle: AlbumTrackListSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake read is made by init(line:answer:)")
        }

        override func setId(id: BridgeAlbumDetailRequest) throws {
            line.record("albumTrackList.setId", "\(id)")
            values.reads("\(id)")
            values.owe(BridgeAlbumTrackListSnapshot(id: id, value: answer(id)))
        }

        override func next() async throws -> BridgeAlbumTrackListSnapshot {
            try await values.next()
        }

        override func cancel() async throws { values.cancel() }
    }
#endif
