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
            extra: BridgeAlbumsListCountExtra
        ) {
            values = PullQueue(line: line, name: "AlbumsListCountSubscription")
            super.init(noHandle: AlbumsListCountSubscription.NoHandle())
            owe(rows: rows, extra: extra)
        }

        func owe(rows: Int, extra: BridgeAlbumsListCountExtra) {
            values.owe(
                BridgeAlbumsListCount(
                    rows: UInt64(rows),
                    items: UInt64(rows),
                    extra: extra
                )
            )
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
