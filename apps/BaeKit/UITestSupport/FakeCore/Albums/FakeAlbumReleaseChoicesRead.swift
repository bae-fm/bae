#if DEBUG
    import BaeKit

    final class FakeAlbumReleaseChoicesRead: AlbumReleaseChoicesSubscription,
        @unchecked Sendable
    {
        private let read:
            SelectedRead<
                BridgeAlbumDetailRequest, BridgeAlbumReleaseChoicesSnapshot
            >

        init(
            line: OwedAnswers,
            answer:
                @escaping @Sendable (BridgeAlbumDetailRequest) ->
                BridgeAlbumReleaseChoices?
        ) {
            read = SelectedRead(
                line: line,
                name: "AlbumReleaseChoicesSubscription",
                setIdCall: "albumReleaseChoices.setId",
                awaitsFirstAnswer: true
            ) { id in
                BridgeAlbumReleaseChoicesSnapshot(id: id, value: answer(id))
            }
            super.init(noHandle: AlbumReleaseChoicesSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake read is made by init(line:answer:)")
        }

        override func setId(id: BridgeAlbumDetailRequest) throws {
            read.setId(id)
        }

        func changed(albumId: String) { read.changed { $0.albumId == albumId } }

        override func next() async throws -> BridgeAlbumReleaseChoicesSnapshot {
            try await read.next()
        }

        override func cancel() async throws { try await read.cancel() }
    }
#endif
