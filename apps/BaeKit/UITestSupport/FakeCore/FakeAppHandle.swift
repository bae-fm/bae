#if DEBUG
    import BaeKit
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
        public let fakePlayback: FakePlayback
        private let albumRows: [BridgeAlbumAppearance]?
        private let albumPages: [FakeAlbumPage]
        private let coverBytes: Data?

        /// A core whose library list answers `albumRows`, as core sends them,
        /// when the test gives them, and whose album pages answer
        /// `albumPages`. A cover or portrait read answers with the one picture
        /// `coverBytes`, or with none.
        public init(
            line: OwedAnswers = OwedAnswers(),
            albumRows: [BridgeAlbumAppearance]? = nil,
            albumPages: [FakeAlbumPage] = [],
            coverBytes: Data? = nil
        ) {
            self.line = line
            self.albumRows = albumRows
            self.albumPages = albumPages
            self.coverBytes = coverBytes
            fakeSettings = FakeSettings(line: line)
            fakeSync = FakeSync(line: line)
            fakePlayback = FakePlayback(line: line)
            super.init(noHandle: AppHandle.NoHandle())
        }

        public required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake core is made by init(line:)")
        }

        public override func settings() -> BridgeSettings { fakeSettings }

        public override func sync() -> BridgeSync { fakeSync }

        public override func playback() -> BridgePlayback { fakePlayback }

        public override func albums() -> BridgeAlbums {
            guard let albumRows else {
                preconditionFailure(
                    "a fake core reached the albums area, which its test gave no album rows"
                )
            }
            return FakeAlbums(line: line, rows: albumRows, pages: albumPages)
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
        ) throws {}

        public override func playlists() -> BridgePlaylists {
            FakePlaylists(line: line)
        }

        public override func transfers() -> BridgeTransfers {
            FakeTransfers(line: line)
        }

        /// A cover or portrait the app draws: the fake answers with the one
        /// picture its test gave, or with none.
        public override func fetchLibraryImageBytes(
            image: BridgeImageRef,
            pixels: UInt32?
        ) async throws -> Data? {
            try await line.call("fetchLibraryImageBytes", "\(image.id)") {
                coverBytes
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

        public func deliverTimeline(_ timeline: BridgePlaybackTimeline) {
            fakePlayback.timeline.deliver(timeline)
        }

        public func deliverMedia(_ value: BridgeMediaControlPlayback) {
            fakePlayback.mediaControl.deliver(value)
        }
    }
#endif
