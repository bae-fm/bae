#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// The count of an album list: how many rows it has, owed once, then
    /// nothing.
    final class FakeAlbumsListCount: AlbumsListCountSubscription,
        @unchecked Sendable
    {
        private let values: PullQueue<BridgeAlbumsListCount>

        init(
            line: OwedAnswers,
            rows: Int,
            extra: BridgeAlbumsListCountExtra? = nil
        ) {
            values = PullQueue(line: line, name: "AlbumsListCountSubscription")
            values.owe(
                BridgeAlbumsListCount(
                    rows: UInt64(rows),
                    items: UInt64(rows),
                    extra: extra
                        ?? .albumGrid(
                            canShuffle: rows > 0,
                            grouped: false,
                            everyCardShowsArtistLine: true
                        )
                )
            )
            super.init(noHandle: AlbumsListCountSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake read is made by init(line:rows:)")
        }

        override func next() async throws -> BridgeAlbumsListCount {
            try await values.next()
        }

        override func cancel() async throws { values.cancel() }
    }
#endif
