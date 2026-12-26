#if DEBUG
    import BaeKit

    /// One of the album page's reads, `albumTrackList`: it shows nothing until
    /// `setId`, which owes the list the test gave for that id, marked as core's
    /// read marks the current track, and then the list again each time it
    /// changes.
    final class FakeAlbumTrackListRead: AlbumTrackListSubscription,
        @unchecked Sendable
    {
        private let read:
            SelectedRead<
                BridgeAlbumDetailRequest, BridgeAlbumTrackListSnapshot
            >

        init(
            line: OwedAnswers,
            answer:
                @escaping @Sendable (BridgeAlbumDetailRequest) ->
                BridgeAlbumTrackList?
        ) {
            read = SelectedRead(
                line: line,
                name: "AlbumTrackListSubscription",
                setIdCall: "albumTrackList.setId",
                awaitsFirstAnswer: true
            ) { id in
                BridgeAlbumTrackListSnapshot(id: id, value: answer(id))
            }
            super.init(noHandle: AlbumTrackListSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake read is made by init(line:answer:)")
        }

        override func setId(id: BridgeAlbumDetailRequest) throws {
            read.setId(id)
        }

        func changed(albumId: String) { read.changed { $0.albumId == albumId } }

        /// Owe the list again when a change of the current track marks one of
        /// its rows anew, as core's read reruns.
        func currentTrackChanged() { read.changed { _ in true } }

        override func next() async throws -> BridgeAlbumTrackListSnapshot {
            try await read.next()
        }

        override func cancel() async throws { try await read.cancel() }
    }
#endif
