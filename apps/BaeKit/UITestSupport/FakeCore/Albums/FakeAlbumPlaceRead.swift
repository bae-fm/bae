#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// Where an album's card is in the album list, handed on once the app
    /// reads it.
    final class FakeAlbumPlaceRead: AlbumPlaceSubscription, @unchecked Sendable
    {
        let values: PullQueue<BridgeAlbumPlace?>

        init(line: OwedAnswers, place: BridgeAlbumPlace?) {
            values = PullQueue(line: line, name: "AlbumPlaceSubscription")
            values.owe(place)
            super.init(noHandle: AlbumPlaceSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake read is made by init(line:place:)")
        }

        override func next() async throws -> BridgeAlbumPlace? {
            try await values.next()
        }

        override func cancel() async throws { values.cancel() }
    }
#endif
