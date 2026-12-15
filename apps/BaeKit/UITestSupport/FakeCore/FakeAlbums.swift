#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// The albums area, which owes the library list's window the album rows its
    /// test gives, as core sends them, and then nothing. The test hands the rows
    /// on like any other answer.
    public final class FakeAlbums: BridgeAlbums, @unchecked Sendable {
        private let line: OwedAnswers
        private let rows: [BridgeAlbumAppearance]

        public init(line: OwedAnswers, rows: [BridgeAlbumAppearance]) {
            self.line = line
            self.rows = rows
            super.init(noHandle: BridgeAlbums.NoHandle())
        }

        public required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake area is made by init(line:rows:)")
        }

        public override func subscribeListView(
            list: BridgeAlbumsList,
            first: UInt64,
            last: UInt64
        ) -> AlbumsListViewSubscription {
            FakeAlbumsListView(line: line, rows: rows)
        }
    }

    final class FakeAlbumsListView: AlbumsListViewSubscription, @unchecked Sendable
    {
        private let deliveries: PullQueue<BridgeAlbumsListView>

        init(line: OwedAnswers, rows: [BridgeAlbumAppearance]) {
            deliveries = PullQueue(line: line, name: "AlbumsListViewSubscription")
            deliveries.owe(BridgeAlbumsListView(start: 0, rows: .albums(rows: rows)))
            super.init(noHandle: AlbumsListViewSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake read is made by init(line:rows:)")
        }

        override func next() async throws -> BridgeAlbumsListView {
            try await deliveries.next()
        }

        override func cancel() async throws { deliveries.cancel() }
    }
#endif
