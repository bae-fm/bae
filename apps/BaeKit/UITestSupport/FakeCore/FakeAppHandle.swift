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

        /// A core whose library list answers `albumRows`, as core sends them,
        /// when the test gives them.
        public init(
            line: OwedAnswers = OwedAnswers(),
            albumRows: [BridgeAlbumAppearance]? = nil
        ) {
            self.line = line
            self.albumRows = albumRows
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
            return FakeAlbums(line: line, rows: albumRows)
        }

        #if os(macOS)
            public override func `import`() -> BridgeImport {
                UntouchedImport()
            }

            /// A fake core has no extraction to hand an analyzer to.
            public override func registerArtworkAnalyzer(
                analyzer: ArtworkAnalyzerCallback
            ) {}

            public override func editing() -> BridgeEditing {
                Self.unfaked("editing")
            }
        #endif

        /// A fake core has no store or runtime to close.
        public override func closeLibrary(
            closing: BridgeLibraryClosing?
        ) throws {}

        public override func removeLibrary(
            closing: BridgeLibraryClosing?
        ) async throws -> BridgeLibraryRemoval {
            Self.unfaked("removeLibrary")
        }

        public override func search() -> BridgeSearch {
            Self.unfaked("search")
        }

        public override func playlists() -> BridgePlaylists {
            Self.unfaked("playlists")
        }

        public override func people() -> BridgePeople {
            Self.unfaked("people")
        }

        public override func subscribeListView(
            list: BridgeList,
            first: UInt64,
            last: UInt64
        ) throws -> ListViewSubscription {
            Self.unfaked("subscribeListView")
        }

        public override func subscribeListPage(
            list: BridgePagedList,
            offset: UInt64,
            limit: UInt64
        ) -> ListPageSubscription {
            Self.unfaked("subscribeListPage")
        }

        public override func subscribeListPageCount(
            list: BridgePagedList
        ) -> ListCountSubscription {
            Self.unfaked("subscribeListPageCount")
        }

        public override func subscribeListCount(
            list: BridgeList
        ) throws -> ListCountSubscription {
            Self.unfaked("subscribeListCount")
        }

        /// Stops a test that reaches a call no area of the fake core answers,
        /// with a message that names the call, before the generated binding
        /// reaches for a Rust object the fake has none of.
        private static func unfaked(_ call: String) -> Never {
            preconditionFailure(
                "a fake core reached AppHandle.\(call), which no fake answers"
            )
        }

        public override func transfers() -> BridgeTransfers {
            FakeTransfers(line: line)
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
