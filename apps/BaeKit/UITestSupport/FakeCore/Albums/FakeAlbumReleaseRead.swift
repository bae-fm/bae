#if DEBUG
    import BaeKit

    final class FakeAlbumReleaseRead: AlbumReleaseSubscription,
        @unchecked Sendable
    {
        private let read:
            SelectedRead<
                BridgeAlbumDetailRequest, BridgeAlbumReleaseSnapshot
            >

        init(
            line: OwedAnswers,
            answer:
                @escaping @Sendable (BridgeAlbumDetailRequest) throws
                -> BridgeRelease?
        ) {
            read = SelectedRead(
                line: line,
                name: "AlbumReleaseSubscription",
                setIdCall: "albumRelease.setId",
                awaitsFirstAnswer: true
            ) { id in
                BridgeAlbumReleaseSnapshot(id: id, value: try answer(id))
            }
            super.init(noHandle: AlbumReleaseSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake read is made by init(line:answer:)")
        }

        override func setId(id: BridgeAlbumDetailRequest) throws {
            read.setId(id)
        }

        func changed(albumId: String) { read.changed { $0.albumId == albumId } }

        override func next() async throws -> BridgeAlbumReleaseSnapshot {
            try await read.next()
        }

        override func cancel() async throws { try await read.cancel() }
    }
#endif
