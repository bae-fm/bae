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
        private let change: FakeAlbumChange?
        private let gallery:
            (@Sendable (BridgeReleaseGalleryRequest) -> BridgeReleaseGallery)?
        private let ratings = Recorded<[String: BridgeAlbumRating]>([:])
        private let storage = Recorded<[String: BridgeReleaseStorageBand]>([:])
        private let deleted = Recorded<Set<String>>([])
        private let headReads = CallLog<FakeAlbumHeadRead>()
        private let storageReads = CallLog<FakeReleaseStorageBandRead>()
        private let listReads = CallLog<
            (list: BridgeAlbumsList, read: FakeAlbumsListView)
        >()
        private let countReads = CallLog<
            (list: BridgeAlbumsList, read: FakeAlbumsListCount)
        >()

        public init(
            line: OwedAnswers,
            rows: [BridgeAlbumAppearance],
            pages: [FakeAlbumPage] = [],
            people: FakePeopleState? = nil,
            browseRows: (
                @Sendable (BridgeAlbumsList) -> BridgeAlbumsListRows
            )? = nil,
            sections: [BridgeLibraryBrowseSection]? = nil,
            change: FakeAlbumChange? = nil,
            gallery: (
                @Sendable (BridgeReleaseGalleryRequest) -> BridgeReleaseGallery
            )? = nil
        ) {
            self.line = line
            self.rows = rows
            self.pages = pages
            self.people = people
            self.browseRows = browseRows
            self.sections = sections
            self.change = change
            self.gallery = gallery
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
            releaseId: String? = nil,
            read: String
        ) -> FakeAlbumPage {
            guard
                let page = pages.first(where: {
                    $0.album.id == albumId
                        && $0.release.id
                            == (releaseId ?? $0.album.primaryReleaseId)
                })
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
            line.record("subscribeListView", "\(list), \(first), \(last)")
            let read = FakeAlbumsListView(line: line, rows: rows(for: list))
            if case .delete = change { listReads.record((list, read)) }
            return read
        }

        private func requiredPeople(for list: BridgeAlbumsList)
            -> FakePeopleState
        {
            guard let people else {
                preconditionFailure("the test gave no people for \(list)")
            }
            return people
        }

        public override func subscribeListCount(list: BridgeAlbumsList)
            -> AlbumsListCountSubscription
        {
            line.record("subscribeListCount", "\(list)")
            let read = FakeAlbumsListCount(line: line, count: count(for: list))
            if case .delete = change { countReads.record((list, read)) }
            return read
        }

        private func count(for list: BridgeAlbumsList) -> BridgeAlbumsListCount
        {
            switch rows(for: list) {
            case .albums(let rows):
                guard case .albumGrid(_, let grouped) = list else {
                    preconditionFailure(
                        "a fake count got album rows for \(list)"
                    )
                }
                return BridgeAlbumsListCount(
                    rows: UInt64(rows.count),
                    items: UInt64(Set(rows.map { $0.album.id }).count),
                    extra: .albumGrid(
                        canShuffle: !rows.isEmpty,
                        grouped: grouped,
                        everyCardShowsArtistLine: !grouped
                    )
                )
            case .artists(let rows):
                return BridgeAlbumsListCount(
                    rows: UInt64(rows.count),
                    items: UInt64(rows.count),
                    extra: .none
                )
            case .composers(let rows):
                return BridgeAlbumsListCount(
                    rows: UInt64(rows.count),
                    items: UInt64(rows.count),
                    extra: .none
                )
            case .albumTracks:
                preconditionFailure(
                    "album tracks do not use the library's list view"
                )
            }
        }

        private func rows(for list: BridgeAlbumsList) -> BridgeAlbumsListRows {
            let answer: BridgeAlbumsListRows
            if let browseRows {
                answer = browseRows(list)
            }
            else {
                switch list {
                case .albumGrid:
                    answer = .albums(rows: rows)
                case .artists:
                    answer = .artists(rows: requiredPeople(for: list).artists)
                case .composers:
                    answer = .composers(
                        rows: requiredPeople(for: list).composers
                    )
                case .albumTracks:
                    preconditionFailure(
                        "album tracks do not use the library's list view"
                    )
                }
            }

            guard case .albums(let rows) = answer else { return answer }
            let deleted = deleted.value
            return .albums(rows: rows.filter { !deleted.contains($0.album.id) })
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
            let deleted = deleted.value
            let position = rows.filter { !deleted.contains($0.album.id) }
                .firstIndex { $0.album.id == albumId }
            return FakeAlbumPlaceRead(
                line: line,
                place: position.map {
                    BridgeAlbumPlace(position: UInt64($0), sectionId: nil)
                }
            )
        }

        public override func subscribeAlbumHead() -> AlbumHeadSubscription {
            let read = FakeAlbumHeadRead(line: line) { [pages, ratings] id in
                let head = Self.page(of: pages, albumId: id, read: "albumHead")
                    .page.head
                guard let rating = ratings.value[id] else { return head }
                return BridgeAlbumHead(album: head.album, rating: rating)
            }
            headReads.record(read)
            return read
        }

        public override func subscribeAlbumReleaseChoices()
            -> AlbumReleaseChoicesSubscription
        {
            let pages = pages
            return FakeAlbumReleaseChoicesRead(line: line) { request in
                Self.page(
                    of: pages,
                    albumId: request.albumId,
                    releaseId: request.chosenReleaseId,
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
                    releaseId: request.chosenReleaseId,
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
                    releaseId: request.chosenReleaseId,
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
            let read = FakeReleaseStorageBandRead(line: line) {
                [pages, storage] releaseId in
                guard
                    let page = pages.first(where: { $0.release.id == releaseId }
                    )
                else {
                    preconditionFailure(
                        "a fake core's releaseStorageBand read asked release \(releaseId), which its test gave no album page"
                    )
                }
                return storage.value[releaseId] ?? page.storage
            }
            storageReads.record(read)
            return read
        }

        public override func subscribeReleaseDetails()
            -> ReleaseDetailsSubscription
        {
            FakeReleaseDetailsRead(line: line) { [pages] id in
                pages.first { $0.release.id == id }?.details
            }
        }

        public override func subscribeTrackCredits() -> TrackCreditsSubscription
        {
            FakeTrackCreditsRead(line: line) { [pages] id in
                pages.lazy.compactMap { $0.credits[id] }.first
            }
        }

        public override func subscribeReleaseGallery()
            -> ReleaseGallerySubscription
        {
            guard let gallery else {
                preconditionFailure("the test gave no release gallery")
            }
            return FakeReleaseGalleryRead(line: line, answer: gallery)
        }

        func changedRating(target: BridgeRatingTarget) {
            guard case .album(let id) = target,
                case .rating(let rating) = change
            else {
                preconditionFailure(
                    "the test gave no rating answer for \(target)"
                )
            }
            ratings.change { $0[id] = rating }
            for read in headReads.all { read.changed(id: id) }
        }

        func changedStorage(releaseId: String) {
            guard case .storage(let band) = change else {
                preconditionFailure(
                    "the test gave no storage answer for \(releaseId)"
                )
            }
            storage.change { $0[releaseId] = band }
            for read in storageReads.all { read.changed(id: releaseId) }
        }

        public override func deleteAlbum(albumId: String) async throws {
            try await line.call("deleteAlbum", albumId) {
                if case .refuseDelete(let error) = change { throw error }
                guard case .delete = change else {
                    preconditionFailure(
                        "the test gave no delete answer for \(albumId)"
                    )
                }
                deleted.change { $0.insert(albumId) }
                for (list, read) in listReads.all { read.owe(rows(for: list)) }
                for (list, read) in countReads.all {
                    read.owe(count(for: list))
                }
            }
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
            super.init(noHandle: AlbumsListViewSubscription.NoHandle())
            owe(rows)
        }

        func owe(_ rows: BridgeAlbumsListRows) {
            deliveries.owe(
                BridgeAlbumsListView(start: 0, rows: rows)
            )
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
        private let answer: @Sendable (String) -> BridgeReleaseDetails?

        init(
            line: OwedAnswers,
            answer: @escaping @Sendable (String) -> BridgeReleaseDetails?
        ) {
            self.line = line
            self.answer = answer
            values = PullQueue(line: line, name: "ReleaseDetailsSubscription")
            super.init(noHandle: ReleaseDetailsSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake details read is made by init(line:)")
        }

        override func setId(id: String) throws {
            line.record("releaseDetails.setId", id)
            values.owe(BridgeReleaseDetailsSnapshot(id: id, value: answer(id)))
        }

        override func next() async throws -> BridgeReleaseDetailsSnapshot {
            try await values.next()
        }

        override func cancel() async throws { values.cancel() }
    }

    private final class FakeTrackCreditsRead: TrackCreditsSubscription,
        @unchecked Sendable
    {
        private let line: OwedAnswers
        private let values: PullQueue<BridgeTrackCreditsSnapshot>
        private let answer: @Sendable (String) -> BridgeTrackCredits?

        init(
            line: OwedAnswers,
            answer: @escaping @Sendable (String) -> BridgeTrackCredits?
        ) {
            self.line = line
            self.answer = answer
            values = PullQueue(line: line, name: "TrackCreditsSubscription")
            super.init(noHandle: TrackCreditsSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure(
                "a fake credits read is made by init(line:answer:)"
            )
        }

        override func setId(id: String) throws {
            line.record("trackCredits.setId", id)
            values.owe(BridgeTrackCreditsSnapshot(id: id, value: answer(id)))
        }

        override func next() async throws -> BridgeTrackCreditsSnapshot {
            try await values.next()
        }

        override func cancel() async throws { values.cancel() }
    }

    private final class FakeReleaseGalleryRead: ReleaseGallerySubscription,
        @unchecked Sendable
    {
        private let line: OwedAnswers
        private let values: PullQueue<BridgeReleaseGallerySnapshot>
        private let answer:
            @Sendable (BridgeReleaseGalleryRequest) -> BridgeReleaseGallery

        init(
            line: OwedAnswers,
            answer:
                @escaping @Sendable (BridgeReleaseGalleryRequest) ->
                BridgeReleaseGallery
        ) {
            self.line = line
            self.answer = answer
            values = PullQueue(line: line, name: "ReleaseGallerySubscription")
            super.init(noHandle: ReleaseGallerySubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure(
                "a fake gallery read is made by init(line:answer:)"
            )
        }

        override func setRelease(releaseId: String?, focus: BridgeCoverKey?)
            throws
        {
            guard let releaseId else {
                line.record(
                    "releaseGallery.setRelease",
                    "nil, \(String(describing: focus))"
                )
                return
            }
            let request = BridgeReleaseGalleryRequest(
                releaseId: releaseId,
                focus: focus
            )
            line.record("releaseGallery.setRelease", "\(request)")
            values.owe(
                BridgeReleaseGallerySnapshot(
                    request: request,
                    gallery: answer(request)
                )
            )
        }

        override func next() async throws -> BridgeReleaseGallerySnapshot {
            try await values.next()
        }

        override func cancel() async throws { values.cancel() }
    }
#endif
