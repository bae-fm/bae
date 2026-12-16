#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// The albums area, which owes the library list's window the album rows its
    /// test gives, as core sends them, and then nothing. The test hands the rows
    /// on like any other answer.
    public final class FakeAlbums: BridgeAlbums, @unchecked Sendable {
        private let line: OwedAnswers
        private let rows: [BridgeAlbumAppearance]
        private let pages: [FakeAlbumPage]

        public init(
            line: OwedAnswers,
            rows: [BridgeAlbumAppearance],
            pages: [FakeAlbumPage] = []
        ) {
            self.line = line
            self.rows = rows
            self.pages = pages
            super.init(noHandle: BridgeAlbums.NoHandle())
        }

        public required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake area is made by init(line:rows:)")
        }

        /// The page its test gave for `albumId`. A missing page is a mistake
        /// of the test's setup, so it stops the test and names the read.
        private static func page(
            of pages: [FakeAlbumPage],
            albumId: String,
            read: String
        ) -> FakeAlbumPage {
            guard let page = pages.first(where: { $0.album.id == albumId })
            else {
                preconditionFailure(
                    "a fake core's \(read) read asked album \(albumId), which its test gave no album page"
                )
            }
            return page
        }

        public override func subscribeListView(
            list: BridgeAlbumsList,
            first: UInt64,
            last: UInt64
        ) -> AlbumsListViewSubscription {
            FakeAlbumsListView(line: line, rows: rows)
        }

        public override func subscribeListCount(list: BridgeAlbumsList)
            -> AlbumsListCountSubscription
        {
            FakeAlbumsListCount(line: line, rows: rows.count)
        }

        /// Where the album's card is in the list, answered once.
        public override func subscribeAlbumPlace(
            sortCriteria: [BridgeSortCriterion],
            albumId: String,
            groupByArtist: Bool,
            sectionId: String?
        ) -> AlbumPlaceSubscription {
            let position = rows.firstIndex { $0.album.id == albumId }
            return FakeAlbumPlaceRead(
                line: line,
                place: position.map {
                    BridgeAlbumPlace(position: UInt64($0), sectionId: nil)
                }
            )
        }

        public override func subscribeAlbumHead() -> AlbumHeadSubscription {
            let pages = pages
            return FakeAlbumHeadRead(line: line) { id in
                Self.page(of: pages, albumId: id, read: "albumHead").page.head
            }
        }

        public override func subscribeAlbumReleaseChoices()
            -> AlbumReleaseChoicesSubscription
        {
            let pages = pages
            return FakeAlbumReleaseChoicesRead(line: line) { request in
                Self.page(
                    of: pages,
                    albumId: request.albumId,
                    read: "albumReleaseChoices"
                )
                .page.choices
            }
        }

        public override func subscribeAlbumRelease() -> AlbumReleaseSubscription
        {
            let pages = pages
            return FakeAlbumReleaseRead(line: line) { request in
                Self.page(
                    of: pages,
                    albumId: request.albumId,
                    read: "albumRelease"
                )
                .page.release
            }
        }

        public override func subscribeAlbumTrackList()
            -> AlbumTrackListSubscription
        {
            let pages = pages
            return FakeAlbumTrackListRead(line: line) { request in
                Self.page(
                    of: pages,
                    albumId: request.albumId,
                    read: "albumTrackList"
                )
                .page.trackList
            }
        }

        public override func subscribeReleaseStorageBand()
            -> ReleaseStorageBandSubscription
        {
            let pages = pages
            return FakeReleaseStorageBandRead(line: line) { releaseId in
                guard
                    let page = pages.first(where: { $0.release.id == releaseId }
                    )
                else {
                    preconditionFailure(
                        "a fake core's releaseStorageBand read asked release \(releaseId), which its test gave no album page"
                    )
                }
                return page.storage
            }
        }
    }

    final class FakeAlbumsListView: AlbumsListViewSubscription,
        @unchecked Sendable
    {
        private let line: OwedAnswers
        private let deliveries: PullQueue<BridgeAlbumsListView>

        init(line: OwedAnswers, rows: [BridgeAlbumAppearance]) {
            self.line = line
            deliveries = PullQueue(
                line: line,
                name: "AlbumsListViewSubscription"
            )
            deliveries.owe(
                BridgeAlbumsListView(start: 0, rows: .albums(rows: rows))
            )
            super.init(noHandle: AlbumsListViewSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake read is made by init(line:rows:)")
        }

        override func next() async throws -> BridgeAlbumsListView {
            try await deliveries.next()
        }

        /// The window follows the rows on screen; the fake owes the whole
        /// list in its first value, so a move owes nothing.
        override func setVisible(first: UInt64, last: UInt64) {
            line.record("listView.setVisible", "\(first), \(last)")
        }

        override func cancel() async throws { deliveries.cancel() }
    }
#endif
