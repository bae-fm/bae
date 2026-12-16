#if DEBUG
    import BaeKit
    import BaeKitServices
    import BaeKitStore
    import Foundation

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
        private let albumArea: FakeAlbums?
        private let searchResults: [String: BridgeSearchResults]
        private let pictureBytes: Data?
        private let tileLevels: BridgePictureTiles?
        private let peopleArea: FakePeople?
        private let coverBytes: Data?
        private let history: FakeHistory?
        private let libraryId: String
        private let removed: @Sendable () -> Void
        private let playlistState: FakePlaylistState?

        /// A core whose library list answers `albumRows`, as core sends them,
        /// when the test gives them, whose album pages answer `albumPages`,
        /// and whose artists, composers and person pages answer `people`. A
        /// cover or portrait read answers with the one picture `coverBytes`, or
        /// with none. History lists the plays of `history`, and the people read
        /// of Settings answers `members`. The library is `libraryId`, and
        /// `removed` runs when the app removes it.
        public init(
            line: OwedAnswers = OwedAnswers(),
            albumRows: [BridgeAlbumAppearance]? = nil,
            albumPages: [FakeAlbumPage] = [],
            searchResults: [String: BridgeSearchResults] = [:],
            browseRows: (
                @Sendable (BridgeAlbumsList) -> BridgeAlbumsListRows
            )? = nil,
            albumSections: [BridgeLibraryBrowseSection]? = nil,
            people: FakePeopleState? = nil,
            workPages: [WorkPageValue] = [],
            mergeCandidates: [String: [BridgeMergeCandidate]] = [:],
            personEditor: FakePersonEditor? = nil,
            playAnswer: BridgePlaybackValues? = nil,
            coverBytes: Data? = nil,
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
            playlists: FakePlaylistState? = nil
        ) {
            self.line = line
            self.libraryId = libraryId
            self.removed = removed
            self.searchResults = searchResults
            peopleArea = people.map {
                FakePeople(
                    line: line,
                    state: $0,
                    workPages: workPages,
                    mergeAnswers: mergeCandidates,
                    editor: personEditor
                )
            }
            self.coverBytes = coverBytes
            self.pictureBytes = pictureBytes
            self.tileLevels = tileLevels
            let area = albumRows.map {
                FakeAlbums(
                    line: line,
                    rows: $0,
                    pages: albumPages,
                    people: people,
                    browseRows: browseRows,
                    sections: albumSections,
                    change: albumChange,
                    gallery: gallery
                )
            }
            albumArea = area
            self.history = history
            fakeSettings = FakeSettings(
                line: line,
                people: members,
                libraryId: libraryId,
                restoreCode: restoreCode
            ) { target in
                guard let area else {
                    preconditionFailure(
                        "the test gave no albums for a rating write"
                    )
                }
                area.changedRating(target: target)
            }
            playlistState = playlists
            fakeSync = FakeSync(line: line)
            fakeTransfers = FakeTransfers(line: line, fixture: transfers) {
                releaseId in
                if case .storage = albumChange {
                    area?.changedStorage(releaseId: releaseId)
                }
            }
            fakePlayback = FakePlayback(line: line, playAnswer: playAnswer)
            super.init(noHandle: AppHandle.NoHandle())
            let settings = fakeSettings
            fakePlayback.onCastEnabled = { enabled in
                settings.changeConfig { $0.castEnabled = enabled }
            }
        }

        public required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake core is made by init(line:)")
        }

        public override func settings() -> BridgeSettings { fakeSettings }

        public override func sync() -> BridgeSync { fakeSync }

        public override func search() -> BridgeSearch {
            FakeSearch(line: line, results: searchResults)
        }

        public override func playback() -> BridgePlayback { fakePlayback }

        /// History's plays of the person `list` names, or everyone's.
        public override func subscribeListView(
            list: BridgeList,
            first: UInt64,
            last: UInt64
        ) throws -> ListViewSubscription {
            let (history, member) = historyRead(of: list, "listView")
            return FakeHistoryView(
                line: line,
                rows: history.plays(of: member)
            )
        }

        public override func subscribeListCount(list: BridgeList) throws
            -> ListCountSubscription
        {
            let (history, member) = historyRead(of: list, "listCount")
            return FakeHistoryCount(
                line: line,
                count: history.count(of: member)
            )
        }

        /// The history a read of `list` asks, and whose plays it asks. A
        /// test that gave none gave no list to read, so the read stops it.
        private func historyRead(of list: BridgeList, _ read: String)
            -> (FakeHistory, String?)
        {
            guard let history else {
                preconditionFailure(
                    "a fake core's \(read) read asked \(list), which its test gave no history"
                )
            }
            switch list {
            case .history(let member):
                line.record("\(read).history", member ?? "everyone")
                return (history, member)
            }
        }

        public override func albums() -> BridgeAlbums {
            guard let albumArea else {
                preconditionFailure(
                    "a fake core reached the albums area, which its test gave no album rows"
                )
            }
            return albumArea
        }

        #if os(macOS)
            public override func `import`() -> BridgeImport {
                FakeImport(line: line)
            }

            /// A fake core has no extraction to hand an analyzer to.
            public override func registerArtworkAnalyzer(
                analyzer: ArtworkAnalyzerCallback
            ) {}
        #endif

        /// A fake core has no store or runtime to close.
        public override func closeLibrary(
            closing: BridgeLibraryClosing?
        ) throws {
            line.record("closeLibrary")
        }

        /// The removal of this library, which leaves it out of the host's
        /// listing.
        public override func removeLibrary(
            closing: BridgeLibraryClosing?
        ) async throws -> BridgeLibraryRemoval {
            try await line.call("removeLibrary", libraryId) {
                removed()
                return .removed
            }
        }

        public override func people() -> BridgePeople {
            guard let peopleArea else {
                preconditionFailure(
                    "a fake core reached the people area, which its test gave no people"
                )
            }
            return peopleArea
        }

        public override func playlists() -> BridgePlaylists {
            FakePlaylists(line: line, state: playlistState)
        }

        public override func transfers() -> BridgeTransfers {
            fakeTransfers
        }

        /// A cover or portrait the app draws: the fake answers with the one
        /// picture its test gave, or with none.
        public override func fetchLibraryImageBytes(
            image: BridgeImageRef,
            pixels: UInt32?
        ) async throws -> Data? {
            try await line.call(
                OwedAnswers.imageFetch,
                "\(image.id), \(image.version), \(image.imageType), \(String(describing: pixels))"
            ) {
                pictureBytes ?? coverBytes
            }
        }

        public override func fetchReleaseImageBytes(
            releaseId: String,
            source: BridgeGallerySource,
            pixels: UInt32
        )
            async throws -> Data
        {
            try await line.call(
                "fetchReleaseImageBytes",
                "\(releaseId), \(source), \(pixels)"
            ) {
                guard let pictureBytes else {
                    preconditionFailure(
                        "the test gave no image bytes for \(source)"
                    )
                }
                return pictureBytes
            }
        }

        public override func pictureTiles(source: BridgeCoverImageSource)
            async throws -> BridgePictureTiles
        {
            try await line.call("pictureTiles", "\(source)") {
                guard let tileLevels else {
                    preconditionFailure(
                        "the test gave no tile levels for \(source)"
                    )
                }
                return tileLevels
            }
        }

        public override func pictureTile(
            source: BridgeCoverImageSource,
            level: UInt32,
            x: UInt32,
            y: UInt32
        )
            async throws -> Data
        {
            try await line.call(
                "pictureTile",
                "\(source), \(level), \(x), \(y)"
            ) {
                guard let pictureBytes else {
                    preconditionFailure(
                        "the test gave no tile bytes for \(source)"
                    )
                }
                return pictureBytes
            }
        }

        public override func feedActivityBars() -> FastValueStream {
            NoopFastValueStream(line: line)
        }

        public func deliverSyncIndicator(_ indicator: BridgeSyncIndicator) {
            fakeSync.syncIndicator.values.deliver(indicator)
        }

        public func deliverUploadingLine(_ line: BridgeUploadQueueActivity?) {
            fakeSync.uploadingLine.values.deliver(line)
        }

        public func deliverSyncStatus(_ status: BridgeSyncStatusSnapshot) {
            fakeSync.syncStatus.values.deliver(status)
        }

        public func failSyncStatusRead(_ error: BridgeError) {
            fakeSync.syncStatus.values.fail(error)
        }

        public func deliverPlayback(_ value: BridgePlaybackValues) {
            fakePlayback.playbackValues.deliver(value)
        }

        public func deliverQueueStatus(_ status: BridgeQueueStatus) {
            fakePlayback.queueStatus.deliver(status)
        }

        public func deliverUpcoming(_ entries: [BridgeQueueEntry]) {
            fakePlayback.deliverUpcoming(entries)
        }

        public func deliverUpNext(_ entries: [BridgeQueueEntry]) {
            fakePlayback.upNext.deliver(entries)
        }

        public func deliverTimeline(_ timeline: BridgePlaybackTimeline) {
            fakePlayback.timeline.deliver(timeline)
        }

        public func deliverMedia(_ value: BridgeMediaControlPlayback) {
            fakePlayback.mediaControl.deliver(value)
        }
    }
#endif
