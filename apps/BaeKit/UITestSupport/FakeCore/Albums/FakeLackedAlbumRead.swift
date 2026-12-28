#if DEBUG
    import BaeKit
    import BaeKitStore

    /// The read of the page of an album the library lacks, which answers when a view selects
    /// an album.
    final class FakeLackedAlbumRead: LackedAlbumSubscription,
        @unchecked Sendable
    {
        private let read: SelectedRead<String, BridgeLackedAlbumSnapshot>

        /// `pages` maps the id a view selects to its page.
        init(
            line: OwedAnswers,
            pages: Recorded<[String: BridgeLackedAlbum]>
        ) {
            read = SelectedRead(
                line: line,
                name: "LackedAlbumSubscription",
                setIdCall: "lackedAlbum.setId",
                awaitsFirstAnswer: true
            ) { id in
                BridgeLackedAlbumSnapshot(id: id, value: pages.value[id])
            }
            super.init(noHandle: LackedAlbumSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake read is made by init(line:pages:)")
        }

        override func setId(id: String) throws { read.setId(id) }

        override func next() async throws -> BridgeLackedAlbumSnapshot {
            try await read.next()
        }

        override func cancel() async throws { try await read.cancel() }
    }
#endif
