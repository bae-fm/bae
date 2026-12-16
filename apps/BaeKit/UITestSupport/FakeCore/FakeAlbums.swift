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
        private let people: FakePeopleState?
        private let browseRows:
            (@Sendable (BridgeAlbumsList) -> BridgeAlbumsListRows)?
        private let sections: [BridgeLibraryBrowseSection]?

        public init(
            line: OwedAnswers,
            rows: [BridgeAlbumAppearance],
            pages: [FakeAlbumPage] = [],
            people: FakePeopleState? = nil,
            browseRows: (
                @Sendable (BridgeAlbumsList) -> BridgeAlbumsListRows
            )? = nil,
            sections: [BridgeLibraryBrowseSection]? = nil
        ) {
            self.line = line
            self.rows = rows
            self.pages = pages
            self.people = people
            self.browseRows = browseRows
            self.sections = sections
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
            line.record("subscribeListView", "\(list)")
            return FakeAlbumsListView(line: line, rows: rows(for: list))
        }

        private func requiredPeople(for list: BridgeAlbumsList) -> FakePeopleState {
            guard let people else {
                preconditionFailure("the test gave no people for \(list)")
            }
            return people
        }

        public override func subscribeListCount(list: BridgeAlbumsList)
            -> AlbumsListCountSubscription
        {
            let count: Int
            let extra: BridgeAlbumsListCountExtra
            switch rows(for: list) {
            case .albums(let rows):
                guard case .albumGrid(_, let grouped) = list else {
                    preconditionFailure(
                        "a fake count got album rows for \(list)"
                    )
                }
                count = rows.count
                extra = .albumGrid(
                    canShuffle: !rows.isEmpty,
                    grouped: grouped,
                    everyCardShowsArtistLine: !grouped
                )
            case .artists(let rows):
                count = rows.count
                extra = .none
            case .composers(let rows):
                count = rows.count
                extra = .none
            case .albumTracks:
                preconditionFailure(
                    "album tracks do not use the library's list view"
                )
            }
            return FakeAlbumsListCount(line: line, rows: count, extra: extra)
        }

        private func rows(for list: BridgeAlbumsList) -> BridgeAlbumsListRows {
            if let browseRows { return browseRows(list) }
            switch list {
            case .albumGrid:
                return .albums(rows: rows)
            case .artists:
                return .artists(rows: requiredPeople(for: list).artists)
            case .composers:
                return .composers(rows: requiredPeople(for: list).composers)
            case .albumTracks:
                preconditionFailure("album tracks do not use the library's list view")
            }
        }

        public override func subscribeAlbumSections(
            sortCriteria: [BridgeSortCriterion]
        )
            -> AlbumSectionsSubscription
        {
            guard let sections else {
                preconditionFailure("the test gave no grouped album sections")
            }
            line.record("subscribeAlbumSections", "\(sortCriteria)")
            return FakeAlbumSectionsRead(line: line, sections: sections)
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

        /// The details of a release: the fake gives none, so the block under the
        /// tracks stays empty.
        public override func subscribeReleaseDetails()
            -> ReleaseDetailsSubscription
        {
            FakeReleaseDetailsRead(line: line)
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

        public override func subscribeReleaseDetails()
            -> ReleaseDetailsSubscription
        {
            FakeReleaseDetailsRead(line: line)
        }
    }

    final class FakeAlbumsListView: AlbumsListViewSubscription,
        @unchecked Sendable
    {
        private let line: OwedAnswers
        private let deliveries: PullQueue<BridgeAlbumsListView>

        init(line: OwedAnswers, rows: BridgeAlbumsListRows) {
            self.line = line
            deliveries = PullQueue(
                line: line,
                name: "AlbumsListViewSubscription"
            )
            deliveries.owe(BridgeAlbumsListView(start: 0, rows: rows))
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

    private final class FakeAlbumSectionsRead: AlbumSectionsSubscription,
        @unchecked Sendable
    {
        private let values: PullQueue<[BridgeLibraryBrowseSection]>

        init(line: OwedAnswers, sections: [BridgeLibraryBrowseSection]) {
            values = PullQueue(line: line, name: "AlbumSectionsSubscription")
            values.owe(sections)
            super.init(noHandle: AlbumSectionsSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure(
                "a fake sections read is made by init(line:sections:)"
            )
        }

        override func next() async throws -> [BridgeLibraryBrowseSection] {
            try await values.next()
        }

        override func cancel() async throws { values.cancel() }
    }

    private final class FakeReleaseDetailsRead: ReleaseDetailsSubscription,
        @unchecked Sendable
    {
        private let line: OwedAnswers
        private let values: PullQueue<BridgeReleaseDetailsSnapshot>

        init(line: OwedAnswers) {
            self.line = line
            values = PullQueue(line: line, name: "ReleaseDetailsSubscription")
            super.init(noHandle: ReleaseDetailsSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake details read is made by init(line:)")
        }

        override func setId(id: String) throws {
            line.record("releaseDetails.setId", id)
            values.owe(BridgeReleaseDetailsSnapshot(id: id, value: nil))
        }

        override func next() async throws -> BridgeReleaseDetailsSnapshot {
            try await values.next()
        }

        override func cancel() async throws { values.cancel() }
    }
#endif
