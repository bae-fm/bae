#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// The preferences and saving reads of a library with seeded settings.
    public struct FakeSettingsSeed {
        let config: BridgeConfig
        let saving: BridgeSaving

        public init(config: BridgeConfig, saving: BridgeSaving) {
            self.config = config
            self.saving = saving
        }
    }

    /// An `AppHandle` with no core object behind it, which answers the reads
    /// and calls the apps' `AppService` makes from the state its test gives and
    /// the line of answers it owes (`line`). A call no area fakes stops with the
    /// handle-less precondition that names it.
    public final class FakeAppHandle: AppHandle, @unchecked Sendable {
        /// The answers this core owes, which the test hands on one at a time.
        public let line: OwedAnswers
        public let fakeSettings: FakeSettings
        public let fakeSync: FakeSync
        public let fakeTransfers: FakeTransfers
        public let fakePlayback: FakePlayback
        public let albumArea: FakeAlbums?
        #if os(macOS)
            public let fakeImport: FakeImport
        #endif
        private let searchResults: [String: BridgeSearchResults]
        /// What the live search of a query fails with, when a test sets it.
        public let searchFailure = Recorded<BridgeError?>(nil)
        public let fakePeople: FakePeople
        private let pictures: FakeImages
        private let albumTrackIds: [String]?
        private let historyReads: FakeHistoryReads
        #if os(macOS)
            private let releaseEditing = Recorded<FakeReleaseEditing?>(nil)
            private let albumSearch = Recorded<
                [String: Result<[BridgeAlbumSearchResult], BridgeError>]
            >([:])
            private let albumSearchReads = CallLog<FakeAlbumSearchRead>()
        #endif
        private let libraryId: String
        private let removed: @Sendable () -> Void
        /// What a memory release throws, when a test sets it.
        public let releaseMemoryError = Recorded<BridgeError?>(nil)
        private let playlistState: FakePlaylistState?

        /// A core whose library list answers `albumRows`, as core sends them,
        /// when the test gives them, whose album pages answer `albumPages`,
        /// and whose artists, composers and person pages answer `people`. A
        /// cover read answers from `coversById` or `coverBytes`. Portrait and
        /// person picture reads answer from `pictureBytes`. History lists the
        /// plays of `history`, and the people read
        /// of Settings answers `members`. The library is `libraryId`, and
        /// `removed` runs when the app removes it. Each track list marks the
        /// track that the playback values the test gives name. With
        /// `pagesAlbumGrid`, the album grid's view delivers a window of its
        /// rows around the rows on screen, as core does.
        public init(
            line: OwedAnswers = OwedAnswers(),
            albumRows: [BridgeAlbumAppearance]? = nil,
            albumPages: [FakeAlbumPage] = [],
            missingAlbums: Set<String> = [],
            searchResults: [String: BridgeSearchResults] = [:],
            browseRows: (
                @Sendable (BridgeAlbumsList) -> BridgeAlbumsListRows
            )? = nil,
            albumSections: [BridgeLibraryBrowseSection]? = nil,
            pagesAlbumGrid: Bool = false,
            browseFailure: (@Sendable (BridgeAlbumsList) -> BridgeError?)? =
                nil,
            people: FakePeopleState? = nil,
            mergeCandidates: [String: [BridgeMergeCandidate]] = [:],
            personEditor: FakePersonEditor? = nil,
            playAnswer: BridgePlaybackValues? = nil,
            coverBytes: Data? = nil,
            coversById: [String: Data] = [:],
            albumTrackIds: [String]? = nil,
            albumRange: [String]? = nil,
            orderedReleaseIds: [String]? = nil,
            albumChange: FakeAlbumChange? = nil,
            gallery: (
                @Sendable (BridgeReleaseGalleryRequest) -> BridgeReleaseGallery
            )? = nil,
            pictureBytes: Data? = nil,
            tileLevels: BridgePictureTiles? = nil,
            history: FakeHistory? = nil,
            members: BridgeMembersView? = nil,
            transfers: FakeTransfers.Fixture = .init(),
            restoreCode: BridgeRestoreCodeShare? = nil,
            libraryId: String = "library-1",
            removed: @escaping @Sendable () -> Void = {},
            playlists: FakePlaylistState? = nil,
            settings: FakeSettingsSeed? = nil
        ) {
            self.line = line
            self.libraryId = libraryId
            self.removed = removed
            self.searchResults = searchResults
            fakePeople = FakePeople(
                line: line,
                state: people,
                mergeAnswers: mergeCandidates,
                editor: personEditor
            )
            self.albumTrackIds = albumTrackIds
            pictures = FakeImages(
                line: line,
                picture: pictureBytes,
                tiles: tileLevels,
                cover: coverBytes,
                coversById: coversById
            )
            albumArea = albumRows.map {
                FakeAlbums(
                    line: line,
                    rows: $0,
                    pages: albumPages,
                    missingAlbums: missingAlbums,
                    people: people,
                    browseRows: browseRows,
                    sections: albumSections,
                    browseFailure: browseFailure,
                    change: albumChange,
                    albumRange: albumRange,
                    orderedReleaseIds: orderedReleaseIds,
                    gallery: gallery,
                    pagesGrid: pagesAlbumGrid
                )
            }
            historyReads = FakeHistoryReads(line: line, history: history)
            fakeSettings = FakeSettings(
                line: line,
                people: members,
                libraryId: libraryId,
                restoreCode: restoreCode,
                seed: settings,
                ratingChanged: Self.ratingChange(albumArea, playlists)
            )
            playlistState = playlists
            fakeSync = FakeSync(line: line)
            fakeTransfers = Self.transfers(
                line,
                transfers,
                albumChange,
                albums: albumArea
            )
            fakePlayback = Self.makePlayback(line, playAnswer, fakeSettings)
            #if os(macOS)
                fakeImport = FakeImport(line: line, pictureBytes: pictureBytes)
            #endif
            super.init(noHandle: AppHandle.NoHandle())
            markTrackLists()
        }

        public required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake core is made by init(line:)")
        }

        public override func settings() -> BridgeSettings { fakeSettings }

        public override func releaseMemory() async throws {
            try await memoryReleaseAnswer()
        }

        public override func sync() -> BridgeSync { fakeSync }

        public override func search() -> BridgeSearch {
            line.record("search")
            return FakeSearch(
                line: line,
                results: searchResults,
                failure: searchFailure
            )
        }

        public override func playback() -> BridgePlayback { fakePlayback }

        /// History's plays of the person `list` names, or everyone's.
        public override func subscribeListView(
            list: BridgeList,
            first: UInt64,
            last: UInt64
        ) throws -> ListViewSubscription {
            historyReads.view(of: list)
        }

        public override func subscribeListCount(list: BridgeList) throws
            -> ListCountSubscription
        {
            historyReads.count(of: list)
        }

        /// Changes History's plays to `plays`, newest first, which its open
        /// reads then owe.
        public func publishHistory(_ plays: [BridgeHistoryPlay]) {
            historyReads.publish(plays)
        }

        /// Fails History's reads of the plays with `plays` and of their count
        /// with `count`, or has them answer again where one is nil. An open
        /// read answers so only from the next `publishHistory`.
        public func failHistory(plays: BridgeError?, count: BridgeError?) {
            historyReads.fail(plays: plays, count: count)
        }

        public override func albums() -> BridgeAlbums { requiredAlbumArea }

        #if os(macOS)
            public override func editing() -> BridgeEditing {
                requiredReleaseEditing()
            }

            public override func subscribeListPage(
                list: BridgePagedList,
                offset: UInt64,
                limit: UInt64
            ) -> ListPageSubscription {
                return albumSearchRead(list, offset: offset, limit: limit)
            }

            public override func `import`() -> BridgeImport {
                fakeImport
            }

            /// A fake core has no extraction to hand an analyzer to.
            public override func registerArtworkAnalyzer(
                analyzer: ArtworkAnalyzerCallback
            ) {}
        #endif

        /// What `closeLibrary` fails with, none for a close that succeeds.
        public let closeError = Recorded<BridgeError?>(nil)

        /// Holds `closeLibrary` until the test signals it, so the test can
        /// act while the library closes.
        public let closeGate = Recorded<DispatchSemaphore?>(nil)

        /// A fake core has no store or runtime to close.
        public override func closeLibrary(
            closing: BridgeLibraryClosing?
        ) throws {
            line.record("closeLibrary")
            closeGate.value?.wait()
            if let error = closeError.value { throw error }
        }

        /// The closing the last `removeLibrary` call received.
        public let removalClosing = Recorded<BridgeLibraryClosing?>(nil)

        /// The removal of this library, which leaves it out of the host's
        /// listing.
        public override func removeLibrary(
            closing: BridgeLibraryClosing?
        ) async throws -> BridgeLibraryRemoval {
            removalClosing.change { $0 = closing }
            return try await line.call("removeLibrary", libraryId) {
                removed()
                return .removed
            }
        }

        public override func trackIdsOfChoices(
            choices: [BridgeTrackChoice],
            sortCriteria: [BridgeSortCriterion],
            groupByArtist: Bool
        ) async throws -> [String] {
            try await trackIds(of: choices, sortCriteria, groupByArtist)
        }

        public override func trackIdsBetween(
            list: BridgeTrackList,
            anchorId: String,
            targetId: String
        ) async throws -> [String] {
            try await trackIds(in: list, from: anchorId, to: targetId)
        }

        public override func people() -> BridgePeople {
            fakePeople.accessed()
        }

        public override func playlists() -> BridgePlaylists {
            FakePlaylists(line: line, state: playlistState)
        }

        public override func transfers() -> BridgeTransfers {
            fakeTransfers
        }

        public override func fetchLibraryImageBytes(
            image: BridgeImageRef,
            slot: BridgePictureSlot?
        ) async throws -> Data? {
            try await pictures.libraryImage(image: image, slot: slot)
        }

        public override func fetchReleaseImageBytes(
            releaseId: String,
            source: BridgeGallerySource,
            slot: BridgePictureSlot
        ) async throws -> Data {
            try await pictures.releaseImage(
                releaseId: releaseId,
                source: source,
                slot: slot
            )
        }

        public override func pictureTiles(source: BridgeCoverImageSource)
            async throws -> BridgePictureTiles
        {
            try await pictures.levels(source: source)
        }

        public override func pictureTile(
            source: BridgeCoverImageSource,
            level: UInt32,
            x: UInt32,
            y: UInt32
        ) async throws -> Data {
            try await pictures.tile(source: source, level: level, x: x, y: y)
        }

        public override func feedActivityBars() -> FastValueStream {
            FakeFastValueStream(line: line)
        }

    }

    extension FakeAppHandle {
        /// The album area, which a test that reads albums gives its rows.
        private var requiredAlbumArea: FakeAlbums {
            guard let albumArea else {
                preconditionFailure(
                    "a fake core reached the albums area, which its test gave no album rows"
                )
            }
            return albumArea
        }

        /// A release waits for its turn until a test hands it on, or the app
        /// cancels it.
        fileprivate func memoryReleaseAnswer() async throws {
            try await line.cancellableCall("releaseMemory") {
                [releaseMemoryError] in
                if let error = releaseMemoryError.value { throw error }
            }
        }

        /// The tracks of `choices`, which the test supplies.
        fileprivate func trackIds(
            of choices: [BridgeTrackChoice],
            _ sortCriteria: [BridgeSortCriterion],
            _ groupByArtist: Bool
        ) async throws -> [String] {
            try await line.call(
                "trackIdsOfChoices",
                "\(choices), \(sortCriteria), \(groupByArtist)"
            ) {
                guard let albumTrackIds else {
                    preconditionFailure(
                        "The test supplied no track IDs for \(choices)."
                    )
                }
                return albumTrackIds
            }
        }

        /// The tracks of a release's page or of a search's results from
        /// `anchorId` to `targetId`, as a shift-click picks them.
        fileprivate func trackIds(
            in list: BridgeTrackList,
            from anchorId: String,
            to targetId: String
        ) async throws -> [String] {
            try await line.call(
                "trackIdsBetween",
                "\(list), \(anchorId), \(targetId)"
            ) {
                if case .release = list, let albumArea {
                    return albumArea.trackIds(from: anchorId, to: targetId)
                }
                if case .search(let query) = list,
                    let results = searchResults[query]
                {
                    return FakeAlbums.trackIds(
                        in: results.tracks.map(\.track.trackId),
                        from: anchorId,
                        to: targetId
                    )
                }
                preconditionFailure(
                    "The test supplied no \(list) to pick tracks in."
                )
            }
        }
    }

    extension FakeAppHandle {
        #if os(macOS)
            public func seedReleaseEditing(_ area: FakeReleaseEditing) {
                precondition(
                    area.line === line,
                    "The fake editor needs the library's answer queue."
                )
                releaseEditing.change { $0 = area }
            }

            /// A cover read of `image` answers `bytes`.
            public func seedCover(_ bytes: Data, of image: BridgeImageRef) {
                pictures.seededCovers.change { $0[image] = bytes }
            }

            /// Each read of a release's picture from now on throws `error`,
            /// or answers again for nil.
            public func seedReleaseImageFailure(_ error: BridgeError?) {
                pictures.releaseImageFailure.change { $0 = error }
            }

            /// Each read of a picture's tile from now on throws `error`, or
            /// answers again for nil.
            public func seedPictureTileFailure(_ error: BridgeError?) {
                pictures.tileFailure.change { $0 = error }
            }

            public func seedReleaseCoverRefresh(releaseId: String) {
                fakeImport.seedReleaseCoverRefresh(releaseId: releaseId)
            }

            /// Each lookup of a release's catalog pictures from now on throws
            /// `error`.
            public func seedReleaseCoverRefreshFailure(_ error: BridgeError) {
                fakeImport.releaseCoverRefreshFailure.change { $0 = error }
            }

            public func seedAlbumSearch(
                _ answers: [String: Result<
                    [BridgeAlbumSearchResult], BridgeError
                >]
            ) {
                albumSearch.change { $0 = answers }
            }

            /// Makes the album search for `query` answer `answer`, which its
            /// open reads then owe.
            public func publishAlbumSearch(
                _ answer: Result<[BridgeAlbumSearchResult], BridgeError>,
                for query: String
            ) {
                albumSearch.change { $0[query] = answer }
                for read in albumSearchReads.all where read.query == query {
                    read.owe(Self.albumSearchRows(answer))
                }
            }

            private static func albumSearchRows(
                _ answer: Result<[BridgeAlbumSearchResult], BridgeError>
            ) -> Result<BridgeListRows, any Error> {
                answer.map { BridgeListRows.searchAlbums(rows: $0) }
                    .mapError { $0 }
            }

            private func albumSearchRead(
                _ list: BridgePagedList,
                offset: UInt64,
                limit: UInt64
            ) -> FakeAlbumSearchRead {
                line.record("subscribeListPage", "\(list), \(offset), \(limit)")
                let query: String
                switch list {
                case .searchAlbums(let searched): query = searched
                }
                let result: Result<BridgeListRows, any Error>
                if offset == 0, limit == .max,
                    let answer = albumSearch.value[query]
                {
                    result = Self.albumSearchRows(answer)
                }
                else {
                    result = .failure(
                        line.fail(
                            "The fake has no album page for \(query) at \(offset) with limit \(limit)."
                        )
                    )
                }
                let read = FakeAlbumSearchRead(
                    line: line,
                    query: query,
                    arguments: .of("\(list), \(offset), \(limit)"),
                    result: result
                )
                albumSearchReads.record(read)
                return read
            }

            private func requiredReleaseEditing() -> FakeReleaseEditing {
                guard let area = releaseEditing.value else {
                    preconditionFailure("The test gave no fake editing area.")
                }
                return area
            }
        #endif

        private static func ratingChange(
            _ albums: FakeAlbums?,
            _ playlists: FakePlaylistState?
        ) -> @Sendable (BridgeRatingTarget) -> Void {
            { target in
                guard let albums else {
                    preconditionFailure(
                        "the test gave no albums for a rating write"
                    )
                }
                albums.changedRating(target: target, playlists: playlists)
            }
        }

        private static func transfers(
            _ line: OwedAnswers,
            _ fixture: FakeTransfers.Fixture,
            _ change: FakeAlbumChange?,
            albums: FakeAlbums?
        ) -> FakeTransfers {
            guard case .storage(let band) = change else {
                return FakeTransfers(line: line, fixture: fixture) { _ in }
            }
            guard let albums else {
                line.fail("A fake storage change requires album rows.")
                return FakeTransfers(line: line, fixture: fixture) { _ in }
            }
            return FakeTransfers(line: line, fixture: fixture) { releaseId in
                albums.changedStorage(releaseId: releaseId, band: band)
            }
        }
    }

    private struct FakeImages {
        let line: OwedAnswers
        let picture: Data?
        let tiles: BridgePictureTiles?
        let cover: Data?
        let coversById: [String: Data]
        /// The covers a test seeds for one version of a picture.
        let seededCovers = Recorded<[BridgeImageRef: Data]>([:])
        /// What a test has a read of a release's picture, or of a tile,
        /// throw; nil while the read answers.
        let releaseImageFailure = Recorded<BridgeError?>(nil)
        let tileFailure = Recorded<BridgeError?>(nil)

        /// A cover or portrait the app draws: the fake answers with the one
        /// picture its test gave, or with none.
        func libraryImage(
            image: BridgeImageRef,
            slot: BridgePictureSlot?
        ) async throws -> Data? {
            try await line.read(
                OwedAnswers.ImageFetch.fetchLibraryImageBytes.rawValue,
                "\(image.id), \(image.version), \(image.imageType), \(String(describing: slot))"
            ) {
                switch image.imageType {
                case .cover:
                    seededCovers.value[image] ?? coversById[image.id] ?? cover
                case .artist, .personPicture: picture
                }
            }
        }

        func releaseImage(
            releaseId: String,
            source: BridgeGallerySource,
            slot: BridgePictureSlot
        )
            async throws -> Data
        {
            try await line.read(
                OwedAnswers.ImageFetch.fetchReleaseImageBytes.rawValue,
                "\(releaseId), \(source), \(slot)"
            ) {
                if let error = releaseImageFailure.value { throw error }
                guard let picture else {
                    preconditionFailure(
                        "the test gave no image bytes for \(source)"
                    )
                }
                return picture
            }
        }

        func levels(source: BridgeCoverImageSource)
            async throws -> BridgePictureTiles
        {
            try await line.read("pictureTiles", "\(source)") {
                guard let tiles else {
                    throw line.fail(
                        "The test supplied no tile levels for \(source)."
                    )
                }
                return tiles
            }
        }

        func tile(
            source: BridgeCoverImageSource,
            level: UInt32,
            x: UInt32,
            y: UInt32
        )
            async throws -> Data
        {
            try await line.read(
                "pictureTile",
                "\(source), \(level), \(x), \(y)"
            ) {
                if let error = tileFailure.value { throw error }
                guard let picture else {
                    preconditionFailure(
                        "the test gave no tile bytes for \(source)"
                    )
                }
                return picture
            }
        }
    }

    extension FakeAppHandle {
        /// Has each track list mark the track that the playback values name,
        /// as core's track-list reads join the playing track.
        fileprivate func markTrackLists() {
            fakePlayback.playbackValues.watch {
                [albumArea, playlistState, fakePeople] values in
                albumArea?.playbackChanged(values)
                playlistState?.playbackChanged(values)
                fakePeople.playbackChanged(values)
            }
        }

        fileprivate static func makePlayback(
            _ line: OwedAnswers,
            _ playAnswer: BridgePlaybackValues?,
            _ settings: FakeSettings
        ) -> FakePlayback {
            FakePlayback(
                line: line,
                playAnswer: playAnswer,
                onCastEnabled: { enabled in
                    settings.changeConfig { $0.castEnabled = enabled }
                },
                onCastTranscodeFormat: { format in
                    settings.changeConfig { $0.castTranscodeFormat = format }
                }
            )
        }
    }
#endif
