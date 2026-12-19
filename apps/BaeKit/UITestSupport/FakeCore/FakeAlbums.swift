#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// The fake's album and release details and the live changes they receive.
    public class FakeAlbumPages: BridgeAlbums, @unchecked Sendable {
        let line: OwedAnswers
        private let pages: [FakeAlbumPage]
        private let missingAlbums: Set<String>
        private let gallery:
            (@Sendable (BridgeReleaseGalleryRequest) -> BridgeReleaseGallery)?
        private let ratings = Recorded<[String: BridgeAlbumRating]>([:])
        private let changedAlbums = Recorded<[String: BridgeAlbum]>([:])
        private let storage = Recorded<[String: BridgeReleaseStorageBand]>([:])
        private let headReads = CallLog<FakeAlbumHeadRead>()
        private let storageReads = CallLog<FakeReleaseStorageBandRead>()
        #if os(macOS)
            private let releaseMedia = Recorded<ReleaseMedia?>(nil)

            private struct ReleaseMedia: Sendable {
                let releaseId: String
                let documents: [String: String]
                let cover: @Sendable (BridgeCoverSelection) throws -> Void
            }
        #endif

        init(
            line: OwedAnswers,
            pages: [FakeAlbumPage],
            missingAlbums: Set<String>,
            gallery: (
                @Sendable (BridgeReleaseGalleryRequest) -> BridgeReleaseGallery
            )?
        ) {
            self.line = line
            self.pages = pages
            self.missingAlbums = missingAlbums
            self.gallery = gallery
            super.init(noHandle: BridgeAlbums.NoHandle())
        }

        public required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure(
                "FakeAlbumPages requires an answer line and album fixtures."
            )
        }

        /// The page its test gave for `albumId`, including an explicit
        /// answer that the album is absent.
        private static func page(
            of pages: [FakeAlbumPage],
            missingAlbums: Set<String>,
            albumId: String,
            releaseId: String? = nil,
            read: String
        ) -> FakeAlbumPage? {
            if missingAlbums.contains(albumId) { return nil }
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

        public override func subscribeAlbumHead() -> AlbumHeadSubscription {
            let read = FakeAlbumHeadRead(line: line) {
                [pages, missingAlbums, ratings, changedAlbums] id in
                guard
                    let head = Self.page(
                        of: pages,
                        missingAlbums: missingAlbums,
                        albumId: id,
                        read: "albumHead"
                    )?
                    .page.head
                else { return nil }
                return BridgeAlbumHead(
                    album: changedAlbums.value[id] ?? head.album,
                    rating: ratings.value[id] ?? head.rating
                )
            }
            headReads.record(read)
            return read
        }

        public override func subscribeAlbumReleaseChoices()
            -> AlbumReleaseChoicesSubscription
        {
            FakeAlbumReleaseChoicesRead(line: line) {
                [pages, missingAlbums] request in
                Self.page(
                    of: pages,
                    missingAlbums: missingAlbums,
                    albumId: request.albumId,
                    releaseId: request.chosenReleaseId,
                    read: "albumReleaseChoices"
                )?
                .page.choices
            }
        }

        public override func subscribeAlbumRelease() -> AlbumReleaseSubscription
        {
            FakeAlbumReleaseRead(line: line) { [pages, missingAlbums] request in
                Self.page(
                    of: pages,
                    missingAlbums: missingAlbums,
                    albumId: request.albumId,
                    releaseId: request.chosenReleaseId,
                    read: "albumRelease"
                )?
                .page.release
            }
        }

        public override func subscribeAlbumTrackList()
            -> AlbumTrackListSubscription
        {
            FakeAlbumTrackListRead(line: line) {
                [pages, missingAlbums] request in
                Self.page(
                    of: pages,
                    missingAlbums: missingAlbums,
                    albumId: request.albumId,
                    releaseId: request.chosenReleaseId,
                    read: "albumTrackList"
                )?
                .page.trackList
            }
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

        func changedRating(
            target: BridgeRatingTarget,
            rating: BridgeAlbumRating
        ) {
            guard case .album(let id) = target else {
                preconditionFailure(
                    "the test gave no rating answer for \(target)"
                )
            }
            ratings.change { $0[id] = rating }
            for read in headReads.all { read.changed(id: id) }
        }

        /// The tracks from `anchorId` to `targetId`, both included, in the
        /// order the album page that lists `targetId` shows them: only the
        /// target when the page lacks the anchor, and none when no page lists
        /// the target, as core answers a shift-click's range.
        func trackIds(from anchorId: String, to targetId: String) -> [String] {
            let lists = pages.map {
                $0.page.trackList.trackGroups.flatMap(\.tracks).map(\.id)
            }
            guard let ids = lists.first(where: { $0.contains(targetId) }),
                let target = ids.firstIndex(of: targetId)
            else { return [] }
            guard let anchor = ids.firstIndex(of: anchorId) else {
                return [targetId]
            }
            return Array(ids[min(anchor, target)...max(anchor, target)])
        }

        public func publishAlbum(_ album: BridgeAlbum) {
            changedAlbums.change { $0[album.id] = album }
            for read in headReads.all { read.changed(id: album.id) }
        }

        #if os(macOS)
            public override func subscribeReleaseFiles()
                -> ReleaseFilesSubscription
            {
                FakeReleaseFilesRead(line: line) { [pages] id in
                    pages.first { $0.release.id == id }?.files
                }
            }

            public func seedReleaseMedia(
                releaseId: String,
                documents: [String: String],
                cover: @escaping @Sendable (BridgeCoverSelection) throws -> Void
            ) {
                releaseMedia.change {
                    $0 = ReleaseMedia(
                        releaseId: releaseId,
                        documents: documents,
                        cover: cover
                    )
                }
            }

            public override func changeCover(
                releaseId: String,
                selection: BridgeCoverSelection
            ) async throws {
                try await line.call("changeCover", "\(releaseId), \(selection)")
                {
                    guard let media = releaseMedia.value,
                        media.releaseId == releaseId
                    else {
                        throw line.fail(
                            "The test supplied no cover answer for \(releaseId)."
                        )
                    }
                    try media.cover(selection)
                }
            }

            public override func readReleaseDocument(
                releaseId: String,
                fileId: String
            ) async throws -> String {
                try await line.call(
                    "readReleaseDocument",
                    "\(releaseId), \(fileId)"
                ) {
                    guard let media = releaseMedia.value,
                        media.releaseId == releaseId,
                        let document = media.documents[fileId]
                    else {
                        throw line.fail(
                            "The test supplied no document \(fileId) for \(releaseId)."
                        )
                    }
                    return document
                }
            }
        #endif

        func changedStorage(releaseId: String, band: BridgeReleaseStorageBand) {
            storage.change { $0[releaseId] = band }
            for read in storageReads.all { read.changed(id: releaseId) }
        }
    }

    /// The albums area, which owes the library list's window the album rows its
    /// test gives, as core sends them, and then nothing. The test hands the rows
    /// on like any other answer.
    public final class FakeAlbums: FakeAlbumPages, @unchecked Sendable {
        let rows: [BridgeAlbumAppearance]
        let people: FakePeopleState?
        let browseRows: (@Sendable (BridgeAlbumsList) -> BridgeAlbumsListRows)?
        let sections: [BridgeLibraryBrowseSection]?
        private let browseFailure:
            (@Sendable (BridgeAlbumsList) -> BridgeError?)?
        private let change: Change?
        private let albumRange: [String]?
        private let orderedReleaseIds: [String]?
        private enum Change {
            case rating(BridgeAlbumRating)
            case delete(Deletion)
            case refuseDelete(BridgeError)
        }

        private final class Deletion: Sendable {
            let deleted = Recorded<Set<String>>([])
            let listReads = CallLog<
                (list: BridgeAlbumsList, read: FakeAlbumsListView)
            >()
            let countReads = CallLog<
                (list: BridgeAlbumsList, read: FakeAlbumsListCount)
            >()
            let placeReads = CallLog<
                (request: PlaceRequest, read: FakeAlbumPlaceRead)
            >()
        }

        private var deletion: Deletion? {
            guard case .delete(let deletion) = change else { return nil }
            return deletion
        }

        var deletedAlbums: Set<String> { deletion?.deleted.value ?? [] }

        struct PlaceRequest {
            let sort: [BridgeSortCriterion]
            let albumId: String
            let groupByArtist: Bool
            let sectionId: String?
        }

        public init(
            line: OwedAnswers,
            rows: [BridgeAlbumAppearance],
            pages: [FakeAlbumPage] = [],
            missingAlbums: Set<String> = [],
            people: FakePeopleState?,
            browseRows: (
                @Sendable (BridgeAlbumsList) -> BridgeAlbumsListRows
            )? = nil,
            sections: [BridgeLibraryBrowseSection]? = nil,
            browseFailure: (@Sendable (BridgeAlbumsList) -> BridgeError?)? =
                nil,
            change: FakeAlbumChange? = nil,
            albumRange: [String]? = nil,
            orderedReleaseIds: [String]? = nil,
            gallery: (
                @Sendable (BridgeReleaseGalleryRequest) -> BridgeReleaseGallery
            )? = nil
        ) {
            self.rows = rows
            self.people = people
            self.browseRows = browseRows
            self.sections = sections
            self.browseFailure = browseFailure
            switch change {
            case .rating(let rating): self.change = .rating(rating)
            case .delete: self.change = .delete(Deletion())
            case .refuseDelete(let error): self.change = .refuseDelete(error)
            case .storage, nil: self.change = nil
            }
            self.albumRange = albumRange
            self.orderedReleaseIds = orderedReleaseIds
            super
                .init(
                    line: line,
                    pages: pages,
                    missingAlbums: missingAlbums,
                    gallery: gallery
                )
        }

        public required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake area is made by init(line:rows:)")
        }

        public override func subscribeListView(
            list: BridgeAlbumsList,
            first: UInt64,
            last: UInt64
        ) -> AlbumsListViewSubscription {
            line.record("subscribeListView", "\(list), \(first), \(last)")
            let read = FakeAlbumsListView(line: line, arguments: .of("\(list)"))
            if let failure = browseFailure?(list) {
                read.fail(failure)
            }
            else {
                read.owe(Result { try rows(for: list) })
            }
            deletion?.listReads.record((list, read))
            return read
        }

        public override func subscribeListCount(list: BridgeAlbumsList)
            -> AlbumsListCountSubscription
        {
            line.record("subscribeListCount", "\(list)")
            let read = FakeAlbumsListCount(
                line: line,
                arguments: .of("\(list)"),
                result: Result { try count(for: list) }
            )
            deletion?.countReads.record((list, read))
            return read
        }

        public override func subscribeAlbumSections(
            sortCriteria: [BridgeSortCriterion]
        )
            -> AlbumSectionsSubscription
        {
            line.record("subscribeAlbumSections", "\(sortCriteria)")
            return FakeAlbumSectionsRead(
                line: line,
                arguments: .of("\(sortCriteria)"),
                result: Result { try groupedSections }
            )
        }

        /// Where the album's card is in the list as the test changes it.
        public override func subscribeAlbumPlace(
            sortCriteria: [BridgeSortCriterion],
            albumId: String,
            groupByArtist: Bool,
            sectionId: String?
        ) -> AlbumPlaceSubscription {
            line.record(
                "subscribeAlbumPlace",
                "\(sortCriteria), \(albumId), \(groupByArtist), \(String(describing: sectionId))"
            )
            let request = PlaceRequest(
                sort: sortCriteria,
                albumId: albumId,
                groupByArtist: groupByArtist,
                sectionId: sectionId
            )
            let read = FakeAlbumPlaceRead(
                line: line,
                arguments: .of(
                    "\(sortCriteria), \(albumId), \(groupByArtist), \(String(describing: sectionId))"
                ),
                result: Result { try place(for: request) }
            )
            deletion?.placeReads.record((request, read))
            return read
        }

        public override func subscribeAlbumSelection()
            -> AlbumSelectionSubscription
        {
            line.record("subscribeAlbumSelection")
            return FakeAlbumSelectionRead(line: line)
        }

        public override func albumIdsBetween(
            sortCriteria: [BridgeSortCriterion],
            groupByArtist: Bool,
            fromAlbumId: String,
            fromSectionId: String?,
            toAlbumId: String,
            toSectionId: String?
        ) async throws -> [String] {
            try await line.call(
                "albumIdsBetween",
                "\(sortCriteria), \(groupByArtist), \(fromAlbumId), \(String(describing: fromSectionId)), \(toAlbumId), \(String(describing: toSectionId))"
            ) {
                guard let albumRange else {
                    preconditionFailure("The test supplied no album range.")
                }
                return albumRange
            }
        }

        public override func releaseIdsInBrowseOrder(
            sortCriteria: [BridgeSortCriterion],
            albumIds: [String],
            groupByArtist: Bool
        ) async throws -> [String] {
            try await line.call(
                "releaseIdsInBrowseOrder",
                "\(sortCriteria), \(albumIds), \(groupByArtist)"
            ) {
                guard let orderedReleaseIds else {
                    preconditionFailure(
                        "The test supplied no release IDs for \(albumIds)."
                    )
                }
                return orderedReleaseIds
            }
        }

        func changedRating(target: BridgeRatingTarget) {
            guard case .rating(let rating) = change else {
                preconditionFailure(
                    "the test gave no rating answer for \(target)"
                )
            }
            changedRating(target: target, rating: rating)
        }

        /// Supplies a later list answer after a change outside the current window.
        @MainActor
        public func removeFromList(_ albumId: String) {
            guard let deletion else {
                preconditionFailure("The test supplied no deletion fixture.")
            }
            deletion.deleted.change { $0.insert(albumId) }
            for (list, read) in deletion.listReads.all {
                read.owe(Result { try rows(for: list) })
            }
            for (list, read) in deletion.countReads.all {
                read.owe(Result { try count(for: list) })
            }
            for (request, read) in deletion.placeReads.all {
                read.changed(to: Result { try place(for: request) })
            }
        }

        public override func deleteAlbum(albumId: String) async throws {
            try await line.callOnMainActor("deleteAlbum", albumId) {
                if case .refuseDelete(let error) = change { throw error }
                removeFromList(albumId)
            }
        }
    }

    private final class FakeAlbumSelectionRead: AlbumSelectionSubscription,
        @unchecked Sendable
    {
        private let line: OwedAnswers
        private let values: PullQueue<BridgeAlbumSelectionSnapshot>

        init(line: OwedAnswers) {
            self.line = line
            values = PullQueue(
                line: line,
                name: "AlbumSelectionSubscription",
                arguments: .nothing,
                owesFirstAnswer: true
            )
            super.init(noHandle: AlbumSelectionSubscription.NoHandle())
            values.owe(.init(requested: [], gone: []))
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake selection read is made by init(line:)")
        }

        override func setAlbums(albumIds: [String]) throws {
            line.record("albumSelection.setAlbums", "\(albumIds)")
            values.owe(.init(requested: albumIds, gone: []))
        }

        override func next() async throws -> BridgeAlbumSelectionSnapshot {
            try await values.next()
        }

        override func cancel() async throws { values.cancel() }
    }

    final class FakeAlbumsListView: AlbumsListViewSubscription,
        @unchecked Sendable
    {
        private let line: OwedAnswers
        private let deliveries: PullQueue<BridgeAlbumsListView>

        init(line: OwedAnswers, arguments: ReadArguments) {
            self.line = line
            deliveries = PullQueue(
                line: line,
                name: "AlbumsListViewSubscription",
                arguments: arguments,
                owesFirstAnswer: true
            )
            super.init(noHandle: AlbumsListViewSubscription.NoHandle())
        }

        func fail(_ error: BridgeError) {
            deliveries.owe(failure: error)
        }

        func owe(_ rows: Result<BridgeAlbumsListRows, any Error>) {
            deliveries.owe(
                rows.map { BridgeAlbumsListView(start: 0, rows: $0) }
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

        init(
            line: OwedAnswers,
            arguments: ReadArguments,
            result: Result<[BridgeLibraryBrowseSection], any Error>
        ) {
            values = PullQueue(
                line: line,
                name: "AlbumSectionsSubscription",
                arguments: arguments,
                owesFirstAnswer: true
            )
            values.owe(result)
            super.init(noHandle: AlbumSectionsSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure(
                "a fake sections read is made by init(line:result:)"
            )
        }

        override func next() async throws -> [BridgeLibraryBrowseSection] {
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
            values = PullQueue(
                line: line,
                name: "TrackCreditsSubscription",
                arguments: .nothing,
                owesFirstAnswer: true
            )
            super.init(noHandle: TrackCreditsSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure(
                "a fake credits read is made by init(line:answer:)"
            )
        }

        override func setId(id: String) throws {
            line.record("trackCredits.setId", id)
            values.reads(id)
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
            values = PullQueue(
                line: line,
                name: "ReleaseGallerySubscription",
                arguments: .nothing,
                owesFirstAnswer: true
            )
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
            values.reads("\(request)")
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
