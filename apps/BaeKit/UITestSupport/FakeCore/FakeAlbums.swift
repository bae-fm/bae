#if DEBUG
    import BaeKit
    import BaeKitServices
    import BaeKitStore
    import Foundation

    /// The fake's album and release details and the live changes they receive.
    public class FakeAlbumPages: BridgeAlbums, @unchecked Sendable {
        let line: OwedAnswers
        fileprivate let pages: Recorded<[FakeAlbumPage]>
        fileprivate let missingAlbums: Recorded<Set<String>>
        private let gallery:
            (@Sendable (BridgeReleaseGalleryRequest) -> BridgeReleaseGallery)?
        private let ratings = Recorded<[String: BridgeAlbumRating]>([:])
        private let changedAlbums = Recorded<[String: BridgeAlbum]>([:])
        private let trackRatings = Recorded<[String: BridgeTrackRating]>([:])
        private let choicesReads = CallLog<FakeAlbumReleaseChoicesRead>()
        private let releaseReads = CallLog<FakeAlbumReleaseRead>()
        let trackReads = CallLog<FakeAlbumTrackListRead>()
        let currentTrack = Recorded<FakeCurrentTrack?>(nil)
        private let storage = Recorded<[String: BridgeReleaseStorageBand]>([:])
        private let headReads = CallLog<FakeAlbumHeadRead>()
        private let galleryReads = CallLog<FakeReleaseGalleryRead>()
        private let creditsReads = CallLog<FakeTrackCreditsRead>()
        /// What a read of a track's Credits fails with, when a test sets it.
        public let trackCreditsFailure = Recorded<BridgeError?>(nil)
        /// What the album page's read of a release fails with, when a test
        /// sets it.
        public let releaseFailure = Recorded<BridgeError?>(nil)
        private let storageReads = CallLog<FakeReleaseStorageBandRead>()
        private let detailsReads = CallLog<FakeReleaseDetailsRead>()
        /// What a read of a release's Details fails with, when a test sets
        /// it.
        public let detailsFailure = Recorded<BridgeError?>(nil)
        /// The pages of the albums the library lacks, by the id their lists give them.
        public let lackedAlbums = Recorded<[String: BridgeLackedAlbum]>([:])
        /// The releases `releaseLeft` says left the library.
        private let removedReleases = Recorded<Set<String>>([])
        #if os(macOS)
            private let filesReads = CallLog<FakeReleaseFilesRead>()
            /// What a read of a release's files fails with, when a test sets
            /// it.
            public let filesFailure = Recorded<BridgeError?>(nil)
            /// The files a test says a request for a release's files answers,
            /// in place of its page's: core sorts them, and the fake does not.
            public let filesAnswers =
                Recorded<[BridgeReleaseFilesRequest: [BridgeFile]]>([:])
            private let releaseMedia = Recorded<ReleaseMedia?>(nil)
            /// What a change of cover fails with, when a test sets it.
            public let changeCoverError = Recorded<BridgeError?>(nil)
            /// What a read of a release's document fails with, when a test
            /// sets it.
            public let readReleaseDocumentError = Recorded<BridgeError?>(nil)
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
            self.pages = Recorded(pages)
            self.missingAlbums = Recorded(missingAlbums)
            self.gallery = gallery
            super.init(noHandle: BridgeAlbums.NoHandle())
        }

        public required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure(
                "FakeAlbumPages requires an answer line and album fixtures."
            )
        }

        public override func subscribeAlbumHead() -> AlbumHeadSubscription {
            let read = FakeAlbumHeadRead(line: line) {
                [pages, missingAlbums, ratings, changedAlbums] id in
                guard
                    let head = Self.page(
                        of: pages.value,
                        missingAlbums: missingAlbums.value,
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
            let read = FakeAlbumReleaseChoicesRead(line: line) {
                [pages, missingAlbums] request in
                Self.page(
                    for: request,
                    in: pages.value,
                    missingAlbums: missingAlbums.value,
                    read: "albumReleaseChoices"
                )?
                .page.choices
            }
            choicesReads.record(read)
            return read
        }

        public override func subscribeAlbumRelease() -> AlbumReleaseSubscription
        {
            let read = FakeAlbumReleaseRead(line: line) {
                [pages, missingAlbums, releaseFailure] request in
                if let failure = releaseFailure.value { throw failure }
                return Self.page(
                    for: request,
                    in: pages.value,
                    missingAlbums: missingAlbums.value,
                    read: "albumRelease"
                )?
                .page.release
            }
            releaseReads.record(read)
            return read
        }

        public override func subscribeAlbumTrackList()
            -> AlbumTrackListSubscription
        {
            let read = FakeAlbumTrackListRead(line: line) {
                [pages, missingAlbums, trackRatings, currentTrack] request in
                guard
                    let page = Self.page(
                        for: request,
                        in: pages.value,
                        missingAlbums: missingAlbums.value,
                        read: "albumTrackList"
                    )
                else { return nil }
                var list = Self.rated(page.page.trackList, trackRatings.value)
                if let id = request.trackId {
                    list = Self.revealing(id, in: list)
                }
                return list.marked(currentTrack.value)
            }
            trackReads.record(read)
            return read
        }

        public override func subscribeReleaseStorageBand()
            -> ReleaseStorageBandSubscription
        {
            let read = FakeReleaseStorageBandRead(line: line) {
                [pages, storage, removedReleases] releaseId in
                if removedReleases.value.contains(releaseId) { return nil }
                guard
                    let page = pages.value.first(where: {
                        $0.release.id == releaseId
                    })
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

        public override func subscribeLackedAlbum() -> LackedAlbumSubscription {
            FakeLackedAlbumRead(line: line, pages: lackedAlbums)
        }

        public override func subscribeLackedAlbumTitle()
            -> LackedAlbumTitleSubscription
        { FakeLackedAlbumTitleRead(line: line, pages: lackedAlbums) }

        public override func subscribeReleaseDetails()
            -> ReleaseDetailsSubscription
        {
            let read = FakeReleaseDetailsRead(line: line) {
                [pages, detailsFailure, removedReleases] id in
                if let failure = detailsFailure.value { throw failure }
                if removedReleases.value.contains(id) { return nil }
                return pages.value.first { $0.release.id == id }?.details
            }
            detailsReads.record(read)
            return read
        }

        public override func subscribeTrackCredits() -> TrackCreditsSubscription
        {
            let read = FakeTrackCreditsRead(line: line) {
                [pages, trackCreditsFailure] id in
                if let failure = trackCreditsFailure.value { throw failure }
                return pages.value.lazy.compactMap { $0.credits[id] }.first
            }
            creditsReads.record(read)
            return read
        }

        public override func subscribeReleaseGallery()
            -> ReleaseGallerySubscription
        {
            guard let gallery else {
                preconditionFailure("the test gave no release gallery")
            }
            let read = FakeReleaseGalleryRead(line: line, answer: gallery)
            galleryReads.record(read)
            return read
        }

        #if os(macOS)
            public override func subscribeReleaseFiles()
                -> ReleaseFilesSubscription
            {
                let read = FakeReleaseFilesRead(line: line) {
                    [pages, filesFailure, filesAnswers, removedReleases]
                    request in
                    if let failure = filesFailure.value { throw failure }
                    if removedReleases.value.contains(request.releaseId) {
                        return nil
                    }
                    return filesAnswers.value[request]
                        ?? pages.value
                        .first { $0.release.id == request.releaseId }?
                        .files
                }
                filesReads.record(read)
                return read
            }

            public override func changeCover(
                releaseId: String,
                selection: BridgeCoverSelection
            ) async throws {
                try await line.cancellableWrite(
                    "changeCover",
                    "\(releaseId), \(selection)"
                ) {
                    if let error = changeCoverError.value { throw error }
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
                try await line.cancellableCall(
                    "readReleaseDocument",
                    "\(releaseId), \(fileId)"
                ) {
                    if let error = readReleaseDocumentError.value {
                        throw error
                    }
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

    }

    extension FakeAlbumPages {
        /// `list` with the rating of each track that `ratings` has one of.
        private static func rated(
            _ list: BridgeAlbumTrackList,
            _ ratings: [String: BridgeTrackRating]
        ) -> BridgeAlbumTrackList {
            var list = list
            for group in list.trackGroups.indices {
                for row in list.trackGroups[group].tracks.indices {
                    let id = list.trackGroups[group].tracks[row].id
                    if let rating = ratings[id] {
                        list.trackGroups[group].tracks[row].rating = rating
                    }
                }
            }
            return list
        }

        /// The release `releaseId` left the library: the reads of its Details,
        /// storage and files answer without it. The page's own reads change
        /// with `replacePages`.
        public func releaseLeft(_ releaseId: String) {
            removedReleases.change { $0.insert(releaseId) }
            for read in detailsReads.all { read.changed(id: releaseId) }
            for read in storageReads.all { read.changed(id: releaseId) }
            #if os(macOS)
                filesChanged(releaseId: releaseId)
            #endif
        }

        #if os(macOS)
            /// The release's files changed: each read of them answers its
            /// request again.
            public func filesChanged(releaseId: String) {
                for read in filesReads.all {
                    read.changed(releaseId: releaseId)
                }
            }

            private struct ReleaseMedia: Sendable {
                let releaseId: String
                let documents: [String: String]
                let cover: @Sendable (BridgeCoverSelection) throws -> Void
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
        #endif
    }

    extension FakeAlbumPages {
        /// The tracks from `anchorId` to `targetId`, both included, in the
        /// order the album page that lists `targetId` shows them: only the
        /// target when the page lacks the anchor, and none when no page lists
        /// the target, as core answers a shift-click's range.
        func trackIds(from anchorId: String, to targetId: String) -> [String] {
            let lists = pages.value.map {
                $0.page.trackList.trackGroups.flatMap(\.tracks).map(\.id)
            }
            guard let ids = lists.first(where: { $0.contains(targetId) })
            else { return [] }
            return Self.trackIds(in: ids, from: anchorId, to: targetId)
        }

        /// The ids of a list's tracks `ids` from `anchorId` to `targetId`,
        /// or `targetId` alone for an anchor the list lacks, and none for a
        /// target it lacks.
        static func trackIds(
            in ids: [String],
            from anchorId: String,
            to targetId: String
        ) -> [String] {
            guard let target = ids.firstIndex(of: targetId) else { return [] }
            guard let anchor = ids.firstIndex(of: anchorId) else {
                return [targetId]
            }
            return Array(ids[min(anchor, target)...max(anchor, target)])
        }

        public func publishAlbum(_ album: BridgeAlbum) {
            changedAlbums.change { $0[album.id] = album }
            for read in headReads.all { read.changed(id: album.id) }
        }

        /// The reads of a release of `albumId` run again, and fail with
        /// `releaseFailure` while the test has it set.
        public func releaseChanged(albumId: String) {
            for read in releaseReads.all { read.changed(albumId: albumId) }
        }

        /// The page its test gave for `albumId`: the chosen release's, or the
        /// primary release's when the choice is gone. Nil is an explicit
        /// answer that the album is absent.
        private static func page(
            of pages: [FakeAlbumPage],
            missingAlbums: Set<String>,
            albumId: String,
            releaseId: String? = nil,
            read: String
        ) -> FakeAlbumPage? {
            if missingAlbums.contains(albumId) { return nil }
            let releases = pages.filter { $0.album.id == albumId }
            guard
                let primary = releases.first(where: {
                    $0.release.id == $0.album.primaryReleaseId
                })
            else {
                preconditionFailure(
                    "a fake core's \(read) read asked album \(albumId), which its test gave no album page"
                )
            }
            return releases.first { $0.release.id == releaseId } ?? primary
        }

        /// The page a detail read asks for. A request that names a track
        /// asks for the release that has the track.
        private static func page(
            for request: BridgeAlbumDetailRequest,
            in pages: [FakeAlbumPage],
            missingAlbums: Set<String>,
            read: String
        ) -> FakeAlbumPage? {
            let trackRelease = request.trackId.flatMap { id in
                pages.first {
                    $0.album.id == request.albumId
                        && $0.page.tracks.contains { $0.id == id }
                }?
                .release.id
            }
            return page(
                of: pages,
                missingAlbums: missingAlbums,
                albumId: request.albumId,
                releaseId: trackRelease ?? request.chosenReleaseId,
                read: read
            )
        }

        /// `list` with the place of the track `id` that its request named.
        private static func revealing(
            _ id: String,
            in list: BridgeAlbumTrackList
        ) -> BridgeAlbumTrackList {
            var list = list
            list.revealedPlace = revealedPlace(of: id, in: list.trackGroups)
            return list
        }

        /// Where core places the track `id`: its item in the single list
        /// that counts each group's heading and side time, and its group,
        /// column and row in the two-column list, where a group's second
        /// column starts at its `secondColumnStart`.
        private static func revealedPlace(
            of id: String,
            in groups: [BridgeTrackGroup]
        ) -> BridgeRevealedTrackPlace? {
            var offset = 0
            for (number, group) in groups.enumerated() {
                if group.heading != nil { offset += 1 }
                guard
                    let index = group.tracks.firstIndex(where: { $0.id == id })
                else {
                    offset += group.tracks.count
                    if group.totalDuration != nil { offset += 1 }
                    continue
                }
                let start = group.secondColumnStart.map(Int.init)
                let second = start.map { index >= $0 } ?? false
                return BridgeRevealedTrackPlace(
                    itemIndex: UInt32(offset + index),
                    group: UInt32(number),
                    column: second ? 1 : 0,
                    row: UInt32(second ? index - (start ?? 0) : index)
                )
            }
            return nil
        }

        func changedStorage(releaseId: String, band: BridgeReleaseStorageBand) {
            storage.change { $0[releaseId] = band }
            for read in storageReads.all { read.changed(id: releaseId) }
        }

        func changedTrackRating(id: String, rating: BridgeTrackRating) {
            guard
                let page = pages.value.first(where: {
                    $0.page.tracks.contains { $0.id == id }
                })
            else {
                preconditionFailure("the fake core has no track \(id)")
            }
            trackRatings.change { $0[id] = rating }
            for read in trackReads.all { read.changed(albumId: page.album.id) }
        }

        fileprivate func refreshPage(_ albumId: String) {
            for read in headReads.all { read.changed(id: albumId) }
            for read in choicesReads.all { read.changed(albumId: albumId) }
            for read in releaseReads.all { read.changed(albumId: albumId) }
            for read in trackReads.all { read.changed(albumId: albumId) }
            for read in creditsReads.all { read.changed() }
        }
    }

    extension FakeAlbumPages {
        /// The release's pictures changed: each read of them answers its
        /// request again.
        public func galleryChanged() {
            for read in galleryReads.all { read.changed() }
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

        /// The releases of `releaseIds` that belong to the albums `albumIds`,
        /// in the order of `releaseIds`.
        fileprivate func releaseIds(
            _ releaseIds: [String],
            ofAlbums albumIds: [String]
        ) -> [String] {
            releaseIds.filter { releaseId in
                pages.value.contains {
                    $0.release.id == releaseId
                        && albumIds.contains($0.album.id)
                }
            }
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
        /// Primary releases in the grid's order, of which a read answers those
        /// of the albums it asks for.
        private let orderedReleaseIds: [String]?
        /// Whether the album grid's view delivers a window of its rows around
        /// the rows on screen, as core does, rather than the whole list.
        private let pagesGrid: Bool
        /// What a read of an album's place fails with, when a test sets it:
        /// reads that open from then on fail.
        public let placeFailure = Recorded<BridgeError?>(nil)
        /// What a read of a list's count fails with, when a test sets it:
        /// reads that open from then on fail.
        public let countFailure = Recorded<BridgeError?>(nil)
        private enum Change {
            case rating(BridgeAlbumRating)
            case trackRating(BridgeTrackRating)
            case primaryRelease([FakeAlbumPage])
            case deleteRelease([FakeAlbumPage])
            case delete(FakeAlbumListChange)
            case list(FakeAlbumListChange)
            case refuseDelete(BridgeError)
        }

        var listChange: FakeAlbumListChange? {
            switch change {
            case .delete(let listChange), .list(let listChange): listChange
            default: nil
            }
        }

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
            )? = nil,
            pagesGrid: Bool = false
        ) {
            self.pagesGrid = pagesGrid
            self.rows = rows
            self.people = people
            self.browseRows = browseRows
            self.sections = sections
            self.browseFailure = browseFailure
            switch change {
            case .rating(let rating): self.change = .rating(rating)
            case .trackRating(let rating): self.change = .trackRating(rating)
            case .primaryRelease(let pages):
                self.change = .primaryRelease(pages)
            case .deleteRelease(let pages): self.change = .deleteRelease(pages)
            case .delete: self.change = .delete(FakeAlbumListChange())
            case .list: self.change = .list(FakeAlbumListChange())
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
            rows shown: BridgeRowsOnScreen
        ) -> AlbumsListViewSubscription {
            line.record("subscribeListView", "\(list), \(shown.recorded)")
            let read = FakeAlbumsListView(
                line: line,
                arguments: .of("\(list)"),
                shown: shown,
                pages: pagesGrid,
                sections: { [weak self] in
                    guard case .albumGrid(_, true) = list, let self else {
                        return []
                    }
                    return try groupedSections
                }
            )
            if let failure = browseFailure?(list) {
                read.fail(failure)
            }
            else {
                read.owe(Result { try rows(for: list) })
            }
            listChange?.listReads.record((list, read))
            return read
        }

        public override func subscribeListCount(list: BridgeAlbumsList)
            -> AlbumsListCountSubscription
        {
            line.record("subscribeListCount", "\(list)")
            let read = FakeAlbumsListCount(
                line: line,
                arguments: .of("\(list)"),
                result: Result {
                    if let failure = countFailure.value { throw failure }
                    return try count(for: list)
                }
            )
            listChange?.countReads.record((list, read))
            return read
        }

        public override func subscribeAlbumSections(
            sortCriteria: [BridgeSortCriterion]
        )
            -> AlbumSectionsSubscription
        {
            line.record("subscribeAlbumSections", "\(sortCriteria)")
            let read = FakeAlbumSectionsRead(
                line: line,
                arguments: .of("\(sortCriteria)"),
                result: Result { try groupedSections }
            )
            listChange?.sectionReads.record(read)
            return read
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
                result: Result {
                    if let failure = placeFailure.value { throw failure }
                    return try place(for: request)
                }
            )
            listChange?.placeReads.record((request, read))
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
            try await line.cancellableCall(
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
            try await line.cancellableCall(
                "releaseIdsInBrowseOrder",
                "\(sortCriteria), \(albumIds), \(groupByArtist)"
            ) {
                guard let orderedReleaseIds else {
                    preconditionFailure(
                        "The test supplied no release IDs for \(albumIds)."
                    )
                }
                return releaseIds(orderedReleaseIds, ofAlbums: albumIds)
            }
        }

        public override func setPrimaryRelease(
            albumId: String,
            releaseId: String
        ) async throws {
            try await line.cancellableWrite(
                "setPrimaryRelease",
                "\(albumId), \(releaseId)"
            ) {
                guard case .primaryRelease(let updated) = change else {
                    preconditionFailure(
                        "the test gave no primary release answer"
                    )
                }
                replacePages(of: albumId, with: updated)
            }
        }

        #if os(macOS)
            public override func deleteRelease(releaseId: String) async throws
                -> Bool
            {
                try await line.cancellableWriteOnMainActor(
                    "deleteRelease",
                    releaseId
                ) {
                    try takeAway(release: releaseId)
                }
            }
        #endif

        /// Supplies a later list answer after a change outside the current window.
        @MainActor

        public override func deleteAlbum(albumId: String) async throws {
            try await line.cancellableWriteOnMainActor("deleteAlbum", albumId) {
                if case .refuseDelete(let error) = change { throw error }
                removeFromLibrary(albumId)
            }
        }
    }

    extension FakeAlbums {
        /// Takes the album `albumId` from the library, as a delete or a merge
        /// does on any device: the list's reads and the page's reads answer
        /// without it.
        @MainActor
        public func removeFromLibrary(_ albumId: String) {
            removeFromList(albumId)
            missingAlbums.change { $0.insert(albumId) }
            pages.change { $0.removeAll { $0.album.id == albumId } }
            refreshPage(albumId)
        }

        func changedRating(
            target: BridgeRatingTarget,
            playlists: FakePlaylistState?
        ) {
            switch (target, change) {
            case (.album, .rating(let rating)):
                changedRating(target: target, rating: rating)
            case (.track(let id), .trackRating(let rating)):
                changedTrackRating(id: id, rating: rating)
                playlists?.rated(trackId: id, rating)
            default:
                preconditionFailure(
                    "the test gave no rating answer for \(target)"
                )
            }
        }

        #if os(macOS)
            /// Makes the test's change for a delete of the release
            /// `releaseId`, and returns whether its album went with it.
            @MainActor
            private func takeAway(release releaseId: String) throws -> Bool {
                if case .refuseDelete(let error) = change { throw error }
                guard
                    let albumId = pages.value.first(where: {
                        $0.release.id == releaseId
                    })?
                    .album.id
                else {
                    preconditionFailure("no page has release \(releaseId)")
                }
                switch change {
                case .deleteRelease(let updated) where !updated.isEmpty:
                    replacePages(of: albumId, with: updated)
                    return false
                case .delete
                where pages.value.count(where: { $0.album.id == albumId }) == 1:
                    removeFromLibrary(albumId)
                    return true
                default:
                    preconditionFailure(
                        "the test gave no delete answer for \(releaseId)"
                    )
                }
            }
        #endif

        /// The reads of `albumId` answer from `updated` from now on, as
        /// after a write that changed the album's releases or their tracks.
        public func replacePages(
            of albumId: String,
            with updated: [FakeAlbumPage]
        ) {
            pages.change {
                $0.removeAll { $0.album.id == albumId }
                $0 += updated
            }
            refreshPage(albumId)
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

    final class FakeAlbumSectionsRead: AlbumSectionsSubscription,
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

        func owe(_ sections: Result<[BridgeLibraryBrowseSection], any Error>) {
            values.owe(sections)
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
        private let answer: @Sendable (String) throws -> BridgeTrackCredits?
        private let requested = Recorded<String?>(nil)

        init(
            line: OwedAnswers,
            answer:
                @escaping @Sendable (String) throws -> BridgeTrackCredits?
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
            requested.change { $0 = id }
            values.reads(id)
            owe(id)
        }

        func changed() {
            if let id = requested.value { owe(id) }
        }

        private func owe(_ id: String) {
            values.owe(
                Result {
                    BridgeTrackCreditsSnapshot(id: id, value: try answer(id))
                }
            )
        }

        override func next() async throws -> BridgeTrackCreditsSnapshot {
            try await values.next()
        }

        override func cancel() async throws { values.cancel() }
    }
#endif
