#if DEBUG
    import BaeKit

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
                setIdCall: "albumTrackList.setId"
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

        override func next() async throws -> BridgeAlbumTrackListSnapshot {
            try await read.next()
        }

        override func cancel() async throws { try await read.cancel() }
    }
#endif
