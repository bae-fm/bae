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
        private let storageReads = CallLog<FakeReleaseStorageBandRead>()
        #if os(macOS)
            private let releaseMedia = Recorded<ReleaseMedia?>(nil)
            /// What a change of cover fails with, when a test sets it.
            public let changeCoverError = Recorded<BridgeError?>(nil)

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
                [pages, missingAlbums] request in
                Self.page(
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
                var list = page.page.trackList
                let ratings = trackRatings.value
                for group in list.trackGroups.indices {
                    for row in list.trackGroups[group].tracks.indices {
                        let id = list.trackGroups[group].tracks[row].id
                        if let rating = ratings[id] {
                            list.trackGroups[group].tracks[row].rating = rating
                        }
                    }
                }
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
                [pages, storage] releaseId in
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

        public override func subscribeReleaseDetails()
            -> ReleaseDetailsSubscription
        {
            FakeReleaseDetailsRead(line: line) { [pages] id in
                pages.value.first { $0.release.id == id }?.details
            }
        }

        public override func subscribeTrackCredits() -> TrackCreditsSubscription
        {
            FakeTrackCreditsRead(line: line) { [pages] id in
                pages.value.lazy.compactMap { $0.credits[id] }.first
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
            let lists = pages.value.map {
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

        #if os(macOS)
            public override func subscribeReleaseFiles()
                -> ReleaseFilesSubscription
            {
                FakeReleaseFilesRead(line: line) { [pages] id in
                    pages.value.first { $0.release.id == id }?.files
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
                try await line.cancellableCall(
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

    }

    extension FakeAlbumPages {
        public func publishAlbum(_ album: BridgeAlbum) {
            changedAlbums.change { $0[album.id] = album }
            for read in headReads.all { read.changed(id: album.id) }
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
        /// Whether the album grid's view delivers a window of its rows around
        /// the rows on screen, as core does, rather than the whole list.
        private let pagesGrid: Bool
        private enum Change {
            case rating(BridgeAlbumRating)
            case trackRating(BridgeTrackRating)
            case primaryRelease([FakeAlbumPage])
            case deleteRelease([FakeAlbumPage])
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
            let read = FakeAlbumsListView(
                line: line,
                arguments: .of("\(list)"),
                shown: first...last,
                pages: pagesGrid
            )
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

        public override func setPrimaryRelease(
            albumId: String,
            releaseId: String
        ) async throws {
            try await line.call("setPrimaryRelease", "\(albumId), \(releaseId)")
            {
                guard case .primaryRelease(let updated) = change else {
                    preconditionFailure(
                        "the test gave no primary release answer"
                    )
                }
                replacePages(of: albumId, with: updated)
            }
        }

        #if os(macOS)
            public override func deleteRelease(releaseId: String) async throws {
                try await line.call("deleteRelease", releaseId) {
                    if case .refuseDelete(let error) = change { throw error }
                    guard case .deleteRelease(let updated) = change,
                        let albumId = pages.value.first(where: {
                            $0.release.id == releaseId
                        })?
                        .album.id
                    else {
                        preconditionFailure(
                            "the test gave no delete answer for \(releaseId)"
                        )
                    }
                    replacePages(of: albumId, with: updated)
                }
            }
        #endif

        /// Supplies a later list answer after a change outside the current window.
        @MainActor

        public override func deleteAlbum(albumId: String) async throws {
            try await line.callOnMainActor("deleteAlbum", albumId) {
                if case .refuseDelete(let error) = change { throw error }
                removeFromList(albumId)
                missingAlbums.change { $0.insert(albumId) }
                pages.change { $0.removeAll { $0.album.id == albumId } }
                refreshPage(albumId)
            }
        }
    }

    extension FakeAlbums {
        func changedRating(target: BridgeRatingTarget) {
            switch (target, change) {
            case (.album, .rating(let rating)):
                changedRating(target: target, rating: rating)
            case (.track(let id), .trackRating(let rating)):
                changedTrackRating(id: id, rating: rating)
            default:
                preconditionFailure(
                    "the test gave no rating answer for \(target)"
                )
            }
        }

        private func replacePages(
            of albumId: String,
            with updated: [FakeAlbumPage]
        ) {
            pages.change {
                $0.removeAll { $0.album.id == albumId }
                $0 += updated
            }
            refreshPage(albumId)
        }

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
        private let state: Recorded<WindowState>
        private let pages: Bool

        private struct WindowState {
            var rows: BridgeAlbumsListRows?
            var shown: ClosedRange<UInt64>
            /// The positions of the rows the view last owed.
            var held: Range<UInt64> = 0..<0
        }

        init(
            line: OwedAnswers,
            arguments: ReadArguments,
            shown: ClosedRange<UInt64>,
            pages: Bool
        ) {
            self.line = line
            state = Recorded(WindowState(rows: nil, shown: shown))
            self.pages = pages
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
            switch rows {
            case .success(let rows):
                state.change {
                    $0.rows = rows
                    oweWindow(of: rows, in: &$0)
                }
            case .failure(let error): deliveries.owe(.failure(error))
            }
        }

        private func oweWindow(
            of rows: BridgeAlbumsListRows,
            in window: inout WindowState
        ) {
            guard pages, case .albums(let albums) = rows else {
                deliveries.owe(
                    .success(BridgeAlbumsListView(start: 0, rows: rows))
                )
                return
            }
            let delivery = BridgeListQueries<BridgeAlbumAppearance>
                .fixedDelivery(
                    first: Int(window.shown.lowerBound),
                    last: Int(window.shown.upperBound),
                    rows: albums
                )
            let start = UInt64(delivery.start)
            window.held = start..<start + UInt64(delivery.rows.count)
            deliveries.owe(
                .success(
                    BridgeAlbumsListView(
                        start: start,
                        rows: .albums(rows: delivery.rows)
                    )
                )
            )
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake read is made by init(line:rows:)")
        }

        override func next() async throws -> BridgeAlbumsListView {
            try await deliveries.next()
        }

        /// A paged view owes a new window once a row on screen is outside the
        /// last one. Another view's first value holds the whole list, so a
        /// move owes nothing.
        override func setVisible(first: UInt64, last: UInt64) {
            line.record("listView.setVisible", "\(first), \(last)")
            guard pages else { return }
            let shown = first...last
            state.change {
                $0.shown = shown
                guard let rows = $0.rows,
                    !($0.held.contains(first) && $0.held.contains(last))
                else { return }
                oweWindow(of: rows, in: &$0)
            }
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
