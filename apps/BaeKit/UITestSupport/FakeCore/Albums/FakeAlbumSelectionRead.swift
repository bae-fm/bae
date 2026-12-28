#if DEBUG
    import BaeKit

    final class FakeAlbumSelectionRead: AlbumSelectionSubscription,
        @unchecked Sendable
    {
        private let line: OwedAnswers
        private let values: PullQueue<BridgeAlbumSelectionSnapshot>

        init(line: OwedAnswers) {
            self.line = line
            values = PullQueue(
                line: line,
                name: "AlbumSelectionSubscription",
                arguments: .nothing,
                owesFirstAnswer: true
            )
            super.init(noHandle: AlbumSelectionSubscription.NoHandle())
            values.owe(.init(requested: [], gone: []))
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake selection read is made by init(line:)")
        }

        override func setAlbums(albumIds: [String]) throws {
            line.record("albumSelection.setAlbums", "\(albumIds)")
            values.owe(.init(requested: albumIds, gone: []))
        }

        override func next() async throws -> BridgeAlbumSelectionSnapshot {
            try await values.next()
        }

        override func cancel() async throws { values.cancel() }
    }
#endif
