import BaeKit
import BaeKitServices
import FakeCore
import Foundation
import ScratchDefaults
import Testing

@testable import BaeKitStore
@testable import BaeKitTests
@testable import MacServices
@testable import ShotsHarness
@testable import baeTestSupport

@MainActor
@Suite("Import candidate selection")
struct DesktopSubscriptionsTests {
    /// The observation over eight feeds, one for each read of the candidate:
    /// its head and each part of its draft.
    @MainActor
    private struct Reads {
        let head = KeyedDetailFeed<BridgeImportCandidateHead, Data>()
        let summary = KeyedDetailFeed<BridgeCandidateDraftSummary, Data>()
        let albumArtists = KeyedDetailFeed<BridgeArtistField, Data>()
        let tracks = KeyedDetailFeed<BridgeCandidateTracks, Data>()
        let files = KeyedDetailFeed<BridgeCandidateUnplayedFiles, Data>()
        let images = KeyedDetailFeed<BridgeCandidateImages, Data>()
        let filedAlbum = KeyedDetailFeed<BridgeDraftAlbum, Data>()
        let leftOut = KeyedDetailFeed<BridgeLeftOutAudio, Data>()
        let store = ImportStore()

        func observation() -> ImportSelectionObservation {
            ImportSelectionObservation(
                queries: ImportCandidateQueries(
                    head: { head.query() },
                    summary: { summary.query() },
                    albumArtists: { albumArtists.query() },
                    tracks: { tracks.query() },
                    files: { files.query() },
                    images: { images.query() },
                    filedAlbum: { filedAlbum.query() },
                    leftOut: { leftOut.query() }
                ),
                importStore: store,
                uiStore: UiStore()
            )
        }

        /// The number of reads opened and of keys each was asked for, which
        /// every read of the candidate shares.
        var opened: [Int] {
            [
                head.opened, summary.opened, albumArtists.opened,
                tracks.opened, files.opened, images.opened, filedAlbum.opened,
                leftOut.opened,
            ]
        }

        /// The keys each read was asked for.
        var requested: [[Data]] {
            [
                head.requested, summary.requested, albumArtists.requested,
                tracks.requested, files.requested, images.requested,
                filedAlbum.requested, leftOut.requested,
            ]
        }

        /// Whether the first read of every feed is cancelled.
        var allCancelled: Bool {
            head.isCancelled(read: 0) && summary.isCancelled(read: 0)
                && albumArtists.isCancelled(read: 0)
                && tracks.isCancelled(read: 0) && files.isCancelled(read: 0)
                && images.isCancelled(read: 0)
                && filedAlbum.isCancelled(read: 0)
                && leftOut.isCancelled(read: 0)
        }

        /// Whether any feed's first read is cancelled.
        var anyCancelled: Bool {
            head.isCancelled(read: 0) || summary.isCancelled(read: 0)
                || albumArtists.isCancelled(read: 0)
                || tracks.isCancelled(read: 0) || files.isCancelled(read: 0)
                || images.isCancelled(read: 0)
                || filedAlbum.isCancelled(read: 0)
                || leftOut.isCancelled(read: 0)
        }

        /// Emit every read's value for `key`, as core answers a new key; the
        /// parts a candidate has none of answer with no value.
        func emit(
            key: Data,
            _ reads: MappingFixtures.CandidateReads = MappingFixtures.reads(
                mapping: nil
            )
        ) {
            head.emit(id: key, value: reads.head)
            emitDraft(key: key, reads.draft)
        }

        /// Emit each part of `draft` for `key`.
        func emitDraft(key: Data, _ draft: CandidateDraft) {
            summary.emit(id: key, value: draft.summary)
            albumArtists.emit(id: key, value: draft.albumArtists)
            tracks.emit(id: key, value: draft.tracks)
            files.emit(id: key, value: draft.files)
            images.emit(id: key, value: draft.images)
            filedAlbum.emit(id: key, value: draft.filedAlbum)
            leftOut.emit(id: key, value: draft.leftOut)
        }
    }

    @Test("the reads follow the one selected candidate, and end without one")
    func theReadsFollowTheSingleSelection() async throws {
        let reads = Reads()
        let observation = reads.observation()

        observation.selectionChanged(single: Data("candidate-a".utf8))
        observation.selectionChanged(single: Data("candidate-b".utf8))
        let keys = [Data("candidate-a".utf8), Data("candidate-b".utf8)]
        #expect(reads.opened == Array(repeating: 1, count: 8))
        #expect(reads.requested == Array(repeating: keys, count: 8))

        observation.selectionChanged(single: nil)
        try await Wait.until { reads.allCancelled }
        #expect(reads.allCancelled, "no single selection, no read")
    }

    /// Each of the list's values carries the selection, so the one selected
    /// candidate arrives again with every value the pane's edits cause: the
    /// pane keeps the candidate it shows and the reads behind it.
    @Test("the same selected candidate again keeps the pane's candidate")
    func theSameSelectionAgainKeepsThePane() async throws {
        let key = MappingFixtures.candidateKey
        let reads = Reads()
        let observation = reads.observation()
        observation.selectionChanged(single: key)
        reads.emit(key: key)
        try await Wait.until { reads.store.candidate(forKey: key) != nil }

        observation.selectionChanged(single: key)

        #expect(reads.store.candidate(forKey: key) != nil)
        #expect(reads.opened == Array(repeating: 1, count: 8))
        #expect(reads.requested == Array(repeating: [key], count: 8))
        #expect(!reads.anyCancelled)
    }

    /// A pick is about a folder. When the read says there is no such folder
    /// any more, there is nothing left for the pick to claim.
    @Test("a folder that is gone cancels the pick made on it")
    func aGoneFolderCancelsThePick() async throws {
        let key = MappingFixtures.candidateKey
        let reads = Reads()
        let observation = reads.observation()

        observation.selectionChanged(single: key)
        reads.emit(key: key)
        try await Wait.until { reads.store.selectedCandidate != nil }
        _ = try #require(
            reads.store.beginMetadataApplication(
                key: key,
                pick: MappingFixtures.loadingPick
            )
        )

        reads.head.emit(id: key, value: nil)
        try await Wait.until {
            reads.store.metadataApplicationSession(forKey: key) == nil
        }

        #expect(reads.store.metadataApplicationSession(forKey: key) == nil)
    }

    /// The pane shows a newly selected candidate whole: it draws no part of
    /// it until every read has returned, and keeps drawing the candidate it
    /// showed until then.
    @Test("a new candidate shows once all of its reads have returned")
    func aNewCandidateShowsOnceAllReadsReturned() async throws {
        let first = Data("candidate-a".utf8)
        let second = Data("candidate-b".utf8)
        let reads = Reads()
        let observation = reads.observation()
        observation.selectionChanged(single: first)
        reads.emit(
            key: first,
            MappingFixtures.reads(mapping: nil, candidateKey: first)
        )
        try await Wait.until { reads.store.candidate(forKey: first) != nil }

        observation.selectionChanged(single: second)
        let arriving = MappingFixtures.reads(mapping: nil, candidateKey: second)
        reads.head.emit(id: second, value: arriving.head)
        // The reader asks for its next value once it has handled this one.
        try await Wait.until { reads.head.asks() >= 3 }
        #expect(
            reads.store.candidate(forKey: second) == nil,
            "the head alone shows nothing of the new candidate"
        )
        #expect(
            reads.store.shownCandidate?.key == first,
            "the pane keeps drawing the candidate it showed"
        )

        // Every part but the last.
        reads.summary.emit(id: second, value: arriving.draft.summary)
        reads.albumArtists.emit(id: second, value: arriving.draft.albumArtists)
        reads.tracks.emit(id: second, value: arriving.draft.tracks)
        reads.files.emit(id: second, value: arriving.draft.files)
        reads.images.emit(id: second, value: arriving.draft.images)
        reads.filedAlbum.emit(id: second, value: arriving.draft.filedAlbum)
        try await Wait.until { reads.filedAlbum.asks() >= 3 }
        #expect(
            reads.store.candidate(forKey: second) == nil,
            "a read still to return keeps the new candidate from showing"
        )
        #expect(
            reads.store.shownCandidate?.key == first,
            "the pane still draws the candidate it showed"
        )

        reads.leftOut.emit(id: second, value: arriving.draft.leftOut)
        try await Wait.until { reads.store.candidate(forKey: second) != nil }

        let shown = try #require(reads.store.candidate(forKey: second))
        #expect(shown.head != nil)
        #expect(shown.draft == arriving.draft)
        #expect(
            reads.store.candidate(forKey: first) == nil,
            "the new candidate replaces the old one whole"
        )
        #expect(reads.store.previousCandidate == nil)
    }

    /// After the first values, each read redraws its own part and leaves the
    /// others as they were.
    @Test("a later value of one read changes only its part")
    func aLaterValueOfOneReadChangesOnlyItsPart() async throws {
        let key = MappingFixtures.candidateKey
        let reads = Reads()
        let observation = reads.observation()
        observation.selectionChanged(single: key)
        let before = MappingFixtures.reads(mapping: nil)
        reads.emit(key: key, before)
        try await Wait.until { reads.store.candidate(forKey: key) != nil }

        var retitled = before.draft.summary
        retitled?.metadataDraft.albumTitle = "Retitled"
        reads.summary.emit(id: key, value: retitled)
        try await Wait.until {
            reads.store.candidate(forKey: key)?.draft.summary == retitled
        }
        #expect(reads.store.candidate(forKey: key)?.head == before.head)
        #expect(
            reads.store.candidate(forKey: key)?.draft.filedAlbum
                == before.draft.filedAlbum
        )

        var skipped = before
        skipped.head.candidate.skipped = true
        reads.head.emit(id: key, value: skipped.head)
        try await Wait.until {
            reads.store.candidate(forKey: key)?.head == skipped.head
        }
        #expect(
            reads.store.candidate(forKey: key)?.draft.summary == retitled,
            "a head leaves the draft's parts as they were"
        )
    }
}

/// The app's desktop subscriptions, started over a fake core whose import
/// list has no rows.
extension DesktopSubscriptionsTests {
    @MainActor
    private struct Subscribed {
        let handle = FakeAppHandle()
        let importStore = ImportStore()
        let outputStore = OutputStore()
        let outboxStore = OutboxStore(uploadsPaused: false)
        let downloadStore = DownloadStore()
        /// Nil once `stop` has dropped them, which ends them.
        private var subscriptions: DesktopSubscriptions?

        init() async throws {
            handle.fakeImport.list.fixture.change {
                $0 = .init(
                    summary: .init(hasWatchedFolders: false, hasGroups: false),
                    entries: [],
                    list: { _ in
                        .init(
                            rows: [],
                            count: .init(
                                rows: 0,
                                narrowed: nil,
                                tabs: .init(pending: 0, done: 0, skipped: 0)
                            )
                        )
                    },
                    change: { _, _, _ in .init(opening: .top, left: []) }
                )
            }
            subscriptions = DesktopSubscriptions(
                appHandle: handle,
                unanswered: handle.line.unanswered,
                importStore: importStore,
                outputStore: outputStore,
                outboxStore: outboxStore,
                downloadStore: downloadStore,
                subsonicStore: SubsonicStore(),
                keptLibraryStore: KeptLibraryStore(),
                importListDefaults: ScratchDefaults(),
                uiStore: UiStore(),
                bugReporter: .recording()
            )
            subscriptions?.start()
            let list = try #require(subscriptions?.importList)
            try await settle { list.tabCounts != nil }
        }

        /// Hands on the fake's answers until the app has taken each one and
        /// `condition` holds.
        func settle(until condition: @MainActor () -> Bool = { true })
            async throws
        {
            try await Wait.until {
                handle.line.handOnEverythingOwed()
                return handle.line.isSettled && condition()
            }
        }

        mutating func stop() async throws {
            subscriptions = nil
            let line = handle.line
            try await settle { line.openReads.isEmpty }
            try line.checkForFailure()
        }
    }

    @Test("starting opens each read once, and dropping them ends each one")
    func startRunsEachReadOnceAndStopEndsEachOne() async throws {
        var test = try await Subscribed()

        let opened = test.handle.line.openReads.map(\.subscription.name)
        #expect(
            opened.sorted() == [
                "FolderScansSubscription",
                "ImportCountsSubscription",
                // The import percents, and the folder scans' counts as the
                // rings' shares and the popover's words.
                "ImportFastValueStream",
                "ImportFastValueStream",
                "ImportFastValueStream",
                "ImportFilterEntriesSubscription",
                "ImportListCountSubscription",
                "ImportListViewSubscription",
                "ImportSelectionSubscription",
                "ImportSummarySubscription",
                "KeptLibrarySubscription",
                "ScanningFoldersSubscription",
                // The shares of the running saves, which fill the rings of
                // the tracks that Save as is writing.
                "ShareStream",
                "SubsonicSubscription",
                "TransfersFastValueStream",
                "TransfersFastValueStream",
                "TransfersFastValueStream",
                "TransfersFastValueStream",
                "TransfersFastValueStream",
            ]
        )
        #expect(test.importStore.summary?.hasWatchedFolders == false)

        try await test.stop()
    }

    @Test("a value on each feed reaches the store that shows it")
    func eachFeedFillsItsStore() async throws {
        var test = try await Subscribed()
        let transfers = test.handle.fakeTransfers
        let progress = BridgeMoveToThisDeviceProgress(
            file: nil,
            bytesDone: 1,
            bytesTotal: 4,
            fraction: 0.25
        )
        func change(_ key: String, _ value: BridgeTransfersFastValue)
            -> [BridgeTransfersFastValueChange]
        {
            [.init(key: Data(key.utf8), value: value)]
        }

        try #require(transfers.exportPercents.value)
            .owe(change("release", .exportPercent(percent: 40)))
        try #require(transfers.uploadFileShares.value)
            .owe(change("file", .fileShare(fraction: 0.5)))
        try #require(transfers.pinFileShares.value)
            .owe(change("file", .fileShare(fraction: 0.75)))
        let moving = try #require(transfers.movingToThisDevice.value)
        moving.releases
            .owe(change("release", .moveToThisDevice(progress: progress)))
        moving.files.owe(change("file", .fileShare(fraction: 0.125)))
        try await test.settle()

        #expect(
            test.outputStore.exportProgress(forRelease: "release").latest
                == 40
        )
        #expect(test.outboxStore.fileShare(forFile: "file").latest == 0.5)
        #expect(test.downloadStore.fileShare(forFile: "file").latest == 0.75)
        #expect(
            test.downloadStore.moveToThisDeviceProgress(forRelease: "release")
                .latest == progress
        )
        #expect(
            test.downloadStore.moveFileShares.source(for: "file").latest
                == 0.125
        )

        try await test.stop()
    }

    @Test("the import counts and a folder's percent follow core")
    func theCountsAndPercentsFollowCore() async throws {
        var test = try await Subscribed()
        let folder = Data("folder".utf8)
        #expect(
            test.importStore.importPercents.source(for: folder).latest == nil
        )
        let counts = BridgeImportCounts(
            identified: 1,
            admitted: 3,
            identifiedFraction: 1.0 / 3.0,
            importsInFlight: 2
        )

        test.handle.fakeImport.publishCounts(counts)
        try #require(test.handle.fakeImport.importPercents.value)
            .owe([.init(key: folder, value: .importPercent(percent: 40))])
        try await test.settle()

        #expect(
            test.importStore.identificationProgress
                == IdentificationProgress(bridge: counts)
        )
        #expect(test.importStore.importsInFlight == 2)
        #expect(
            test.importStore.importPercents.source(for: folder).latest == 40
        )
        #expect(test.importStore.scanningFolders.isEmpty)
        #expect(test.importStore.folderScans?.hasProblem == false)

        // One count reaches the rings' shares and the popover's counts.
        let count = BridgeFolderScanCount(read: 3, listed: 12, share: 0.25)
        test.handle.fakeImport.publishFolderScanCount(count, for: folder)
        try await test.settle()
        #expect(
            test.importStore.folderScanShares.source(for: folder).latest == 0.25
        )
        #expect(
            test.importStore.folderScanCounts.source(for: folder).latest
                == count
        )

        try await test.stop()
    }
}
