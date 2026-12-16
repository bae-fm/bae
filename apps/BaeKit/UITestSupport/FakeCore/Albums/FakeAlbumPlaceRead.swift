#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// Where an album's card is in the album list, handed on once the app
    /// reads it.
    final class FakeAlbumPlaceRead: AlbumPlaceSubscription, @unchecked Sendable
    {
        private let values: PullQueue<BridgeAlbumPlace?>
        private let latest: Recorded<BridgeAlbumPlace?>

        init(line: OwedAnswers, place: BridgeAlbumPlace?) {
            latest = Recorded(place)
            values = PullQueue(line: line, name: "AlbumPlaceSubscription")
            values.owe(place)
            super.init(noHandle: AlbumPlaceSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake read is made by init(line:place:)")
        }

        func changed(to place: BridgeAlbumPlace?) {
            latest.change { previous in
                guard previous != place else { return }
                previous = place
                values.owe(place)
            }
        }

        override func next() async throws -> BridgeAlbumPlace? {
            try await values.next()
        }

        override func cancel() async throws { values.cancel() }
    }
#endif
