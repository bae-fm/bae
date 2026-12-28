#if DEBUG
    import BaeKit
    import BaeKitStore

    /// The read of the page of an album the library lacks, which answers when a view selects
    /// an album.
    final class FakeLackedAlbumRead: LackedAlbumSubscription,
        @unchecked Sendable
    {
        private let read: SelectedRead<String, BridgeLackedAlbumSnapshot>

        init(
            line: OwedAnswers,
            answer:
                @escaping @Sendable (String) throws -> BridgeLackedAlbum?
        ) {
            read = SelectedRead(
                line: line,
                name: "LackedAlbumSubscription",
                setIdCall: "lackedAlbum.setId",
                awaitsFirstAnswer: true
            ) { id in
                BridgeLackedAlbumSnapshot(id: id, value: try answer(id))
            }
            super.init(noHandle: LackedAlbumSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake read is made by init(line:answer:)")
        }

        override func setId(id: String) throws { read.setId(id) }

        override func next() async throws -> BridgeLackedAlbumSnapshot {
            try await read.next()
        }

        override func cancel() async throws { try await read.cancel() }
    }
#endif
