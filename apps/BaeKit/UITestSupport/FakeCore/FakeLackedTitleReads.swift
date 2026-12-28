#if DEBUG
    import BaeKit
    import BaeKitStore

    /// The read of the title of the page of an album the library lacks, which answers when
    /// a view selects an album.
    final class FakeLackedAlbumTitleRead: LackedAlbumTitleSubscription,
        @unchecked Sendable
    {
        private let read: SelectedRead<String, BridgeLackedAlbumTitleSnapshot>

        /// `pages` maps the id a view selects to the page it names.
        init(
            line: OwedAnswers,
            pages: Recorded<[String: BridgeLackedAlbum]>
        ) {
            read = SelectedRead(
                line: line,
                name: "LackedAlbumTitleSubscription",
                setIdCall: "lackedAlbumTitle.setId",
                awaitsFirstAnswer: true
            ) { id in
                BridgeLackedAlbumTitleSnapshot(
                    id: id,
                    value: pages.value[id]?.title
                )
            }
            super.init(noHandle: LackedAlbumTitleSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake read is made by init(line:pages:)")
        }

        override func setId(id: String) throws { read.setId(id) }

        override func next() async throws -> BridgeLackedAlbumTitleSnapshot {
            try await read.next()
        }

        override func cancel() async throws { try await read.cancel() }
    }

    /// The read of the title of the page of a work the library lacks, which answers when a
    /// view selects a work.
    final class FakeLackedWorkTitleRead: LackedWorkTitleSubscription,
        @unchecked Sendable
    {
        private let read: SelectedRead<String, BridgeLackedWorkTitleSnapshot>

        /// `pages` maps the id a view selects to the page it names.
        init(
            line: OwedAnswers,
            pages: Recorded<[String: BridgeLackedWork]>
        ) {
            read = SelectedRead(
                line: line,
                name: "LackedWorkTitleSubscription",
                setIdCall: "lackedWorkTitle.setId",
                awaitsFirstAnswer: true
            ) { id in
                BridgeLackedWorkTitleSnapshot(
                    id: id,
                    value: pages.value[id]?.title
                )
            }
            super.init(noHandle: LackedWorkTitleSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake read is made by init(line:pages:)")
        }

        override func setId(id: String) throws { read.setId(id) }

        override func next() async throws -> BridgeLackedWorkTitleSnapshot {
            try await read.next()
        }

        override func cancel() async throws { try await read.cancel() }
    }
#endif
