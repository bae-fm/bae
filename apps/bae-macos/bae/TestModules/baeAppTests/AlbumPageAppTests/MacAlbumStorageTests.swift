import AppKit
import BaeKit
import BaeKitServices
import BaeKitStore
import FakeCore
import SwiftUI
import Testing

@testable import AlbumPage
@testable import Fixtures
@testable import MacServices
@testable import ShotsHarness
@testable import StorageCells
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// The person reads a release's Storage sheet on the album's page: its storage
/// band and its table of files, which they sort and scroll, and close. Each
/// test checks what the sheet then shows and each view's work against its
/// budget.
///
/// Spec, §4.2: the sheet says where the release's files are and lists them,
/// sorted by *Name* at first; a second press on a heading reverses the sort;
/// a release that the library no longer has says so, and a failed read of the
/// files shows why, with *Retry*.
@MainActor
@Suite("The album page's Storage sheet", .serialized)
struct MacAlbumStorageTests {
    /// The storage reads are the test's own, since the core cannot be made to
    /// read a release as uploading on demand and the fixture library is never
    /// written to: the other stores are the app's.
    ///
    /// The sheet's band follows its live read, so a storage action's result
    /// shows while the sheet stays open: here the release it opened on at
    /// rest on this Mac is read again uploading, and
    /// the band draws the upload's pill with its native fill. The band's
    /// words for each state are the `release-storage-sheet` shot's.
    @Test("The Storage sheet shows its band as its read gives it now")
    func theSheetFollowsItsBandsRead() async throws {
        let album = try #require(PreviewData.albumDetails["a-01"])
        let releaseId = album.album.primaryReleaseId
        var resting = BridgeReleaseStorageBand.resting
        resting.storageActions = [.upload]
        var uploading = resting
        uploading.storageActions = []
        uploading.transitioning = true
        uploading.change = .uploading(step: .sending)
        let (reads, deliver) = AsyncStream.makeStream(
            of: BridgeReleaseStorageBand.self
        )
        let delivered = Delivered(releaseId: releaseId, reads)
        let storageReads = StorageReads(
            releaseStorageBand: {
                DetailQuery(
                    setId: { _ in },
                    values: PulledValues(read: { try await delivered.next() })
                )
            },
            releaseFiles: { .fixed([], answers: UnansweredCount()) }
        )
        let size = NSSize(width: 640, height: 600)
        try await HostedInApp.hosting(
            MacAlbumStorage(
                releaseId: releaseId,
                albumTitle: "Low Tide Hours",
                asksBeforeUnpinning: true,
                onAction: { _ in },
                onUnpinConfirmed: { _ in },
                onCancelPin: {},
                onExport: {},
                onSaveAs: {},
                onDone: {}
            )
            .environment(storageReads)
            .frame(width: size.width, height: size.height),
            size: size
        ) { _, host in
            deliver.yield(resting)
            try await SnapshotTestSupport.settle(host)
            #expect(uploadFills(in: host) == 0)
            deliver.yield(uploading)
            try await Wait.untilLaidOut(host) { uploadFills(in: host) == 1 }
        }
    }

    @Test("A new list of files runs no body of the band or its chip")
    func aFilesAnswerRendersNoPartOfTheBand() async throws {
        try await Self.open(storage: Self.uploading) { run, sheet in
            let albums = try #require(run.app.handle.albumArea)
            var added = PreviewData.previewReleaseFiles[0]
            added.id = "f-added"
            added.originalFilename = "03 - Track Title.flac"
            albums.filesAnswers.change {
                $0[Self.request(.name)] =
                    PreviewData.previewReleaseFiles + [added]
            }
            let over = try await run.overBudget(
                .storageAction(.readNewFiles)
            ) {
                albums.filesChanged(releaseId: PageAlbum.releaseId)
            }
            for view in [
                "ReleaseStorageSheetBand", "MacStorageBand",
                "MacStorageChip", "StorageUploadingChipContainer",
                "StorageProgressChip",
            ] {
                #expect(
                    (run.viewWork.work(of: view)?.bodies ?? 0) == 0,
                    "\(view) ran its body"
                )
            }
            let words = try run.layerWords(in: sheet)
            #expect(words.contains("03 - Track Title.flac"), "\(words)")
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("A release that left the library says so in its Storage sheet")
    func aReleaseThatLeftTheLibrarySaysSo() async throws {
        try await Self.open { run, sheet in
            let albums = try #require(run.app.handle.albumArea)
            #expect(try run.layerWords(in: sheet).contains("Local"))
            let over = try await run.overBudget(
                .storageAction(.loseRelease)
            ) {
                albums.releaseLeft(PageAlbum.releaseId)
            }
            let words = try run.layerWords(in: sheet)
            #expect(
                words.contains("This release is no longer in the library."),
                "\(words)"
            )
            #expect(!words.contains("Local"), "\(words)")
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("VoiceOver reads the Storage sheet's parts in the order they show")
    func aScreenReaderReadsTheStorageSheetInOrder() async throws {
        var storage = BridgeReleaseStorageBand.fakeOnOneDevice
        storage.storageActions = [.upload]
        try await Self.open(storage: storage) { run, sheet in
            let order = [
                "Storage", "Done", "Local", "Move to cloud", "Export…",
                "Save as…", "Files", "Name", "Audio", "Size", "Kind",
                PageAlbum.fileName,
            ]
            let words = try run.layerWords(in: sheet)
            let read = try order.map { name in
                try #require(
                    words.firstIndex(of: name),
                    "VoiceOver reads no \(name): \(words)"
                )
            }
            #expect(read == read.sorted(), "\(words)")
        }
    }

    @Test("Done closes the Storage sheet and ends its two reads")
    func doneClosesTheStorageSheetAndItsReads() async throws {
        try await PageAlbum.open(storage: .fakeOnOneDevice) { run in
            try await run.withKeyFocus {
                // A sheet's window that the test keeps keeps the sheet's
                // views, whose `onDisappear` ends the reads: the test keeps
                // neither the window nor, past the press, Done, which names
                // it.
                _ = try await run.openStorageSheet()
                #expect(Self.sheetReads(run).count == 2)
                let over = try await run.overBudget(
                    .storageAction(.closeSheet),
                    settling: "the sheet and its reads to close",
                    until: {
                        run.window.attachedSheet == nil
                            && Self.sheetReads(run).isEmpty
                    }
                ) {
                    try run.press(
                        try await run.layerControl(named: "Done", "Done")
                    )
                }
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("Escape closes the Storage sheet")
    func escapeClosesTheStorageSheet() async throws {
        try await Self.open { run, sheet in
            let over = try await run.overBudget(
                .storageAction(.closeSheet),
                settling: "the sheet to close",
                until: { run.window.attachedSheet == nil }
            ) {
                try HostedInput.dispatch(.escape, in: sheet)
            }
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("An upload's progress fills the chip and runs no view's body")
    func theChipsProgressMovesItsFillAndRunsNoBody() async throws {
        try await Self.open(storage: Self.uploading) { run, sheet in
            let releases = try #require(
                run.app.handle.fakeTransfers.outbox.value
            )
            .releases
            let content = try #require(sheet.contentView)
            let fill = try #require(
                SnapshotTestSupport.descendants(of: content)
                    .compactMap { $0 as? ChipFillNSView }
                    .first
            )
            let bar = try #require(fill.layer?.sublayers?.first)
            let over = try await run.overBudget(
                .storageAction(.advanceUpload),
                settling: "the chip to fill halfway",
                until: { bar.bounds.width == fill.bounds.width / 2 }
            ) {
                releases.owe([
                    BridgeTransfersFastValueChange(
                        key: Data(PageAlbum.releaseId.utf8),
                        value: .releaseUpload(
                            transfer: BridgeReleaseUploadTransfer(
                                bar: BridgeUploadBar(
                                    bytesDone: 50,
                                    bytesTotal: 100,
                                    fraction: 0.5
                                ),
                                throughputBps: 0
                            )
                        )
                    )
                ])
            }
            #expect(run.viewWork.allWork.values.allSatisfy { $0.bodies == 0 })
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }
}

// MARK: - The table of files

extension MacAlbumStorageTests {
    @Test("A press on Size sends one request and keeps the rows until it")
    func aNewSortSendsOneRequestAndKeepsTheRows() async throws {
        try await Self.open { run, sheet in
            let albums = try #require(run.app.handle.albumArea)
            let names = PreviewData.previewReleaseFiles.map(\.originalFilename)
            let sorted = Array(PreviewData.previewReleaseFiles.reversed())
            albums.filesAnswers.change { $0[Self.request(.size)] = sorted }
            run.app.line.hold(read: "ReleaseFilesSubscription")
            let table = try Self.table(of: sheet)
            var over = try await run.overBudget(
                .storageAction(.sortFiles),
                settling: "the sort to be asked for",
                until: { run.calls("releaseFiles.setRequest").count == 2 }
            ) {
                try Self.clickHeading("Size", of: table)
            }
            #expect(try Self.shownFiles(run, sheet) == names)

            over += try await run.overBudget(.storageAction(.showSortedFiles)) {
                #expect(
                    run.app.line.handOn(read: "ReleaseFilesSubscription")
                )
            }
            #expect(try Self.shownFiles(run, sheet) == names.reversed())
            #expect(
                run.calls("releaseFiles.setRequest")
                    == [
                        "\(Self.request(.name))", "\(Self.request(.size))",
                    ]
            )
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("A second press on the sorted heading reverses the sort")
    func aSecondPressOnAHeadingReversesTheSort() async throws {
        try await Self.open { run, sheet in
            let albums = try #require(run.app.handle.albumArea)
            let names = PreviewData.previewReleaseFiles.map(\.originalFilename)
            let reversed = Self.request(.name, descending: true)
            albums.filesAnswers.change {
                $0[reversed] = PreviewData.previewReleaseFiles.reversed()
            }
            // The table opens sorted by name, so one press reverses it.
            let table = try Self.table(of: sheet)
            let over = try await run.overBudget(
                .storageAction(.reverseFileSort)
            ) {
                try Self.clickHeading("Name", of: table)
            }
            #expect(try Self.shownFiles(run, sheet) == names.reversed())
            #expect(
                run.calls("releaseFiles.setRequest")
                    == ["\(Self.request(.name))", "\(reversed)"]
            )
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Retry after a failed read of the files reads and shows them")
    func retryReadsTheFilesAgain() async throws {
        try await PageAlbum.open { run in
            let albums = try #require(run.app.handle.albumArea)
            albums.filesFailure.change {
                $0 = .Diagnostic(
                    category: .databaseBusy,
                    detail: "database is locked"
                )
            }
            try await run.withKeyFocus {
                let sheet = try await run.openStorageSheet()
                #expect(try Self.shownFiles(run, sheet) == [])
                albums.filesFailure.change { $0 = nil }
                let retry = try await run.layerControl(named: "Retry", "Retry")
                let over = try await run.overBudget(
                    .storageAction(.retryFiles)
                ) {
                    try run.press(retry)
                }
                #expect(
                    try Self.shownFiles(run, sheet)
                        == PreviewData.previewReleaseFiles
                        .map(\.originalFilename)
                )
                #expect(
                    run.calls("releaseFiles.setRequest")
                        == Array(
                            repeating: "\(Self.request(.name))",
                            count: 2
                        )
                )
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("A scroll of 200 files makes no call to core")
    func scrollingTheStorageSheetsFilesReadsNoFile() async throws {
        try await PageAlbum.open { run in
            let albums = try #require(run.app.handle.albumArea)
            let files = (0..<200)
                .map { number in
                    var file = PreviewData.previewReleaseFiles[0]
                    file.id = "f-\(number)"
                    file.originalFilename = "\(number).log"
                    return file
                }
            albums.filesAnswers.change { $0[Self.request(.name)] = files }
            try await run.withKeyFocus {
                let sheet = try await run.openStorageSheet()
                let table = try Self.table(of: sheet)
                let scroll = try #require(table.enclosingScrollView)
                let middle = scroll.convert(
                    CGPoint(x: scroll.bounds.midX, y: scroll.bounds.midY),
                    to: nil
                )
                let calls = run.app.line.calls.all.count
                let over = try await run.overBudget(
                    .storageAction(.scrollFiles),
                    settling: "the table to scroll",
                    until: { table.rows(in: table.visibleRect).location > 0 }
                ) {
                    try HostedInput.sendScroll(
                        CGSize(width: 0, height: 200),
                        at: middle,
                        in: sheet
                    )
                }
                #expect(run.app.line.calls.all.count == calls)
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }
}

extension MacAlbumStorageTests {
    /// A release whose files are on this device while they upload.
    fileprivate static var uploading: BridgeReleaseStorageBand {
        var band = BridgeReleaseStorageBand.fakeOnOneDevice
        band.transitioning = true
        band.change = .uploading(step: .sending)
        return band
    }

    /// Opens the album's page over a fake core and its Storage sheet on a
    /// release whose storage reads as `storage`, and runs `body`.
    fileprivate static func open(
        storage: BridgeReleaseStorageBand = .fakeOnOneDevice,
        _ body: (HarnessWindow, NSWindow) async throws -> Void
    ) async throws {
        try await PageAlbum.open(storage: storage) { run in
            try await run.withKeyFocus {
                let sheet = try await run.openStorageSheet()
                try await body(run, sheet)
            }
        }
    }

    fileprivate static func request(
        _ column: BridgeReleaseFileColumn,
        descending: Bool = false
    ) -> BridgeReleaseFilesRequest {
        BridgeReleaseFilesRequest(
            releaseId: PageAlbum.releaseId,
            order: BridgeReleaseFileOrder(
                column: column,
                descending: descending
            )
        )
    }

    fileprivate static func table(of sheet: NSWindow) throws -> NSTableView {
        let content = try #require(sheet.contentView)
        return try #require(
            SnapshotTestSupport.descendants(of: content)
                .compactMap { $0 as? NSTableView }
                .first,
            "the sheet has no table of files"
        )
    }

    fileprivate static func clickHeading(
        _ title: String,
        of table: NSTableView
    ) throws {
        let index = try #require(
            table.tableColumns.firstIndex { $0.title == title },
            "the table has no column titled \(title)"
        )
        try HostedInput.click(headingOf: index, in: table)
    }

    /// The names of the files the sheet's table shows, in its order.
    fileprivate static func shownFiles(
        _ run: HarnessWindow,
        _ sheet: NSWindow
    ) throws -> [String] {
        let names = Set(
            PreviewData.previewReleaseFiles.map(\.originalFilename)
        )
        return try run.layerWords(in: sheet).filter(names.contains)
    }

    /// The open reads of the Storage sheet.
    fileprivate static func sheetReads(_ run: HarnessWindow) -> [String] {
        run.app.line.openReads.map(\.subscription.name)
            .filter {
                [
                    "ReleaseStorageBandSubscription",
                    "ReleaseFilesSubscription",
                ]
                .contains($0)
            }
    }

    /// The native fills the band's pill draws for a transfer.
    fileprivate func uploadFills(in host: NSView) -> Int {
        SnapshotTestSupport.descendants(of: host)
            .filter { $0 is ChipFillNSView }
            .count
    }

    /// The bands a test hands its read of `releaseId`, one per delivery.
    fileprivate final class Delivered: @unchecked Sendable {
        private let releaseId: String
        private var iterator:
            AsyncStream<BridgeReleaseStorageBand>.AsyncIterator

        init(
            releaseId: String,
            _ stream: AsyncStream<BridgeReleaseStorageBand>
        ) {
            self.releaseId = releaseId
            iterator = stream.makeAsyncIterator()
        }

        func next() async throws -> DetailDelivery<BridgeReleaseStorageBand> {
            guard let band = await iterator.next() else {
                throw CancellationError()
            }
            return DetailDelivery(id: releaseId, value: band)
        }
    }
}
