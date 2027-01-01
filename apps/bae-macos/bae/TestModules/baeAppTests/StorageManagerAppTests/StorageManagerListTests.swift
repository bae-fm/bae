import AppKit
import BaeKit
import FakeCore
import Foundation
import Testing

@testable import Fixtures
@testable import MacServices
@testable import ShotsHarness
@testable import StorageCells
@testable import StorageManager
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeStorageTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// The person narrows and orders the Storage manager's list. Spec §4.2: the
/// list shows every release, the local ones or the uploaded ones, the filter
/// field narrows it to the releases library search finds as each character
/// is typed, and the table sorts by each of its columns.
@MainActor
@Suite("Narrowing and sorting the Storage manager's list", .serialized)
struct StorageManagerListTests {
    @Test(
        "Typing in the filter narrows the list to the releases the text finds"
    )
    func filtersByText() async throws {
        try await StorageManagerFixture.open { run, table in
            try await run.withKeyFocus {
                let field = try run.editableTextField()
                try #require(HostedInput.focus(field, in: run.window))
                try await run.settled("the filter field to take the keys") {
                    run.isEditingText
                }
                let over = try await run.overBudget(
                    .storageManager(.filterByText),
                    settling: "the list to keep one release",
                    until: { table.numberOfRows == 1 }
                ) {
                    try run.type("04")
                }
                #expect(
                    try StorageManagerFixture.shownTitles(in: run) == [
                        "Album 04"
                    ]
                )
                #expect(field.stringValue == "04")
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("Cloud shows the releases in the cloud")
    func showsCloudReleases() async throws {
        try await StorageManagerFixture.open { run, table in
            let over = try await run.overBudget(
                .storageManager(.showCloudReleases),
                settling: "the list to keep the cloud's releases",
                until: { table.numberOfRows == 2 }
            ) {
                try run.press("Cloud", as: .tab)
            }
            #expect(
                try StorageManagerFixture.shownTitles(in: run) == [
                    "Album 02", "Album 03",
                ]
            )
            #expect(
                AccessibilityTree.selectedRadioNames(in: try run.nodes())
                    == ["Cloud"]
            )
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("A library on another computer names it as the last filter")
    func namesTheComputerThatKeepsTheLibrary() async throws {
        try await StorageManagerFixture.open { run, table in
            try await Self.keep(on: "Studio Mac", in: run)
            #expect(try run.element(named: "Cloud", as: .tab) == nil)

            let over = try await run.overBudget(
                .storageManager(.showCloudReleases),
                settling: "the list to keep Studio Mac's releases",
                until: { table.numberOfRows == 2 }
            ) {
                try run.press("Studio Mac", as: .tab)
            }
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            #expect(
                try StorageManagerFixture.shownTitles(in: run) == [
                    "Album 02", "Album 03",
                ]
            )
        }
    }

    @Test("The Mac that keeps the library lists each release, with no filter")
    func theKeepingMacHasNoFilter() async throws {
        try await StorageManagerFixture.open { run, table in
            try run.press("Cloud", as: .tab)
            try await run.settled("the list to keep the cloud's releases") {
                table.numberOfRows == 2
            }

            try await Self.keep(on: nil, in: run)

            try await run.settled("the list to show each release") {
                table.numberOfRows == 4
            }
            #expect(try run.element(named: "All", as: .tab) == nil)
            #expect(try run.element(named: "Local", as: .tab) == nil)
        }
    }

    /// Core records that `computer` keeps the library, this Mac when nil.
    private static func keep(
        on computer: String?,
        in run: HarnessWindow
    ) async throws {
        try #require(run.fake).handle.fakeSettings
            .deliverRecordedStorage(
                .test(storage: .ownComputer(computer: computer))
            )
        try await run.settled()
    }

    @Test("Cloud over a library with nothing in the cloud says No releases")
    func saysNoReleasesInTheCloud() async throws {
        try await StorageManagerFixture.open(
            rows: [StorageManagerFixture.local]
        ) { run, table in
            let over = try await run.overBudget(
                .storageManager(.showCloudReleases),
                settling: "the list to keep no release",
                until: { table.numberOfRows == 0 }
            ) {
                try run.press("Cloud", as: .tab)
            }
            #expect(try run.lists("No releases"))
            #expect(try !run.lists("No matches"))
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Clicking the Size heading sorts the releases by size")
    func sortsBySize() async throws {
        try await StorageManagerFixture.open { run, table in
            let over = try await run.overBudget(.storageManager(.sortBySize)) {
                try HostedInput.click(headingTitled: "Size", in: table)
            }
            #expect(
                try StorageManagerFixture.shownTitles(in: run) == [
                    "Album 03", "Album 01", "Album 02", "Album 04",
                ]
            )
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }
}

/// Reads that fail, and changes that reach a list on screen.
extension StorageManagerListTests {
    @Test("A later read that fails is reported and keeps the rows")
    func aLaterReadThatFailsIsReportedAndKeepsTheRows() async throws {
        try await StorageManagerFixture.open { run, table in
            try await run.withKeyFocus {
                try await Self.expectReported(
                    run,
                    by: .storageManager(.showCloudReleasesThatCannotBeRead)
                ) {
                    try run.press("Cloud", as: .tab)
                }
                #expect(table.numberOfRows == 4)
                #expect(
                    try StorageManagerFixture.shownTitles(in: run) == [
                        "Album 01", "Album 02", "Album 03", "Album 04",
                    ]
                )
            }
        }
    }

    @Test("A click on a row that a failed switch keeps opens its release")
    func aRowKeptByAFailedSwitchStillOpensItsRelease() async throws {
        try await StorageManagerFixture.open { run, table in
            try await run.withKeyFocus {
                try await Self.expectReported(
                    run,
                    by: .storageManager(.showCloudReleasesThatCannotBeRead)
                ) {
                    try run.press("Cloud", as: .tab)
                }
                try #require(HostedInput.focus(table, in: run.window))
                // Album 01 is on this Mac only, so Cloud does not list it.
                let file = StorageManagerFixture.audioName(of: "rel-row-1")
                let over = try await run.overBudget(
                    .storageManager(.selectRelease),
                    settling: "the inspector to show the release's files",
                    until: { table.selectedRowIndexes == [0] }
                ) {
                    try HostedInput.click(row: 0, in: table)
                }
                #expect(
                    try run.nodes().contains { run.isRow($0, titled: file) }
                )
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("A live read that fails again is reported again")
    func aLiveReadThatFailsAgainIsReportedAgain() async throws {
        try await StorageManagerFixture.open { run, table in
            try await run.withKeyFocus {
                try await Self.expectReported(
                    run,
                    by: .storageManager(.reportFailedListRead),
                    run.app.handle.fakeTransfers.storage.list.changeList
                )
                run.app.handle.fakeTransfers.storage.list.failListCount(nil)
                run.app.handle.fakeTransfers.storage.list.changeList()
                try await run.settled()
                #expect(run.window.attachedSheet == nil)

                try await Self.expectReported(
                    run,
                    by: .storageManager(.reportFailedListRead),
                    run.app.handle.fakeTransfers.storage.list.changeList
                )
                #expect(table.numberOfRows == 4)
            }
        }
    }

    @Test("Releases that arrive above leave the top row in place")
    func releasesThatArriveAboveLeaveTheTopRowInPlace() async throws {
        let rows = StorageManagerFixture.longList
        try await StorageManagerFixture.open(rows: rows) { run, table in
            let scroll = try #require(table.enclosingScrollView)
            // Halfway down the release at position 40, under the header.
            try await scroll.wheel(
                to: table.rect(ofRow: 40).midY
                    - scroll.contentView.contentInsets.top
            )
            try await run.settled()
            // The test reads the row from its own cell. A read of the
            // window's accessibility tree makes the table build a view for
            // each of its rows, and the arrival then takes seconds of the main
            // thread.
            let top = try Self.shownRow(40, of: table, in: run)
            #expect(top.words == ["Album 041"])
            // Titles that sort above the first release.
            let added = (1...5)
                .map { index in
                    PreviewData.storageRow(
                        index: 200 + index,
                        title: "Album 000 \(index)",
                        artist: "Artist",
                        status: .onOneDevice,
                        actions: [.upload]
                    )
                }

            // Core moves the release on top, which the last report starts
            // at, past the five that arrive above it.
            let reported = try #require(
                run.calls("transfers.setVisible").last
            )
            #expect(reported.hasPrefix("40, "), "\(reported)")
            run.app.handle.fakeTransfers.storage.list.deliverRows(added + rows)
            try await run.settled("the releases to arrive") {
                table.numberOfRows == 205
            }

            let moved = try Self.shownRow(45, of: table, in: run)
            #expect(moved.words == top.words)
            #expect(moved.frame == top.frame)
            // The list follows the release on top, which its report starts at.
            let report = try #require(run.calls("transfers.setVisible").last)
            #expect(report.hasPrefix("45, "), "\(report)")
            #expect(report.hasSuffix(", keeps"), "\(report)")
        }
    }

    @Test("A release that arrives above after a sort moves no row")
    func aReleaseThatArrivesAboveAfterASortMovesNoRow() async throws {
        let rows = StorageManagerFixture.longList
        try await StorageManagerFixture.open(rows: rows) { run, table in
            // The releases are of one size, so they stay in their titles'
            // order.
            try HostedInput.click(headingTitled: "Size", in: table)
            try await run.settled()
            let top = try Self.shownRow(0, of: table, in: run)
            #expect(top.words == ["Album 001"])

            run.app.handle.fakeTransfers.storage.list.deliverRows(
                [Self.releaseAboveTheList] + rows
            )
            try await run.settled("the release to arrive") {
                table.numberOfRows == 201
            }

            let moved = try Self.shownRow(1, of: table, in: run)
            #expect(moved.words == top.words)
            #expect(moved.frame == top.frame)
        }
    }

    @Test("At the list's end, rows that answer before their count move no row")
    func storageRowsAheadOfTheirCountMoveNoRowAtTheEnd() async throws {
        let rows = StorageManagerFixture.longList
        try await StorageManagerFixture.open(rows: rows) { run, table in
            let scroll = try #require(table.enclosingScrollView)
            try await scroll.wheel(
                to: table.frame.height - scroll.contentView.bounds.height
            )
            try await run.settled()
            let before = try Self.rowsInView(of: table, in: run)
            #expect(before.words.last == ["Album 200"])

            let count = "TransfersListCountSubscription"
            run.app.line.hold(read: count)
            run.app.handle.fakeTransfers.storage.list.deliverRows(
                [Self.releaseAboveTheList] + rows
            )
            try await run.settled("the rows to arrive")
            #expect(try Self.rowsInView(of: table, in: run) == before)

            run.app.line.release(call: count)
            try await run.settled("the count to arrive") {
                table.numberOfRows == 201
            }
            #expect(try Self.rowsInView(of: table, in: run) == before)
        }
    }

    /// A release whose title sorts above those of the long list.
    private static var releaseAboveTheList: BridgeStorageRow {
        PreviewData.storageRow(
            index: 201,
            title: "Album 000",
            artist: "Artist",
            status: .onOneDevice,
            actions: [.upload]
        )
    }

    /// The words and the frames of the rows that the table shows, top to
    /// bottom.
    private struct RowsInView: Equatable {
        var words: [[String]]
        var frames: [NSRect]
    }

    private static func rowsInView(
        of table: StorageTable,
        in run: HarnessWindow
    ) throws -> RowsInView {
        let range = table.rows(in: table.uncoveredRect)
        let shown = try (range.location..<NSMaxRange(range))
            .map { try shownRow($0, of: table, in: run) }
        return RowsInView(
            words: shown.map(\.words),
            frames: shown.map(\.frame)
        )
    }

    /// The words that the release cell of `row` shows, which the table has a
    /// view for, and the row's frame in the window.
    private static func shownRow(
        _ row: Int,
        of table: StorageTable,
        in run: HarnessWindow
    ) throws -> (words: [String], frame: NSRect) {
        let column = table.column(
            withIdentifier: NSUserInterfaceItemIdentifier(
                StorageTableColumn.release.rawValue
            )
        )
        let cell = try #require(
            table.view(atColumn: column, row: row, makeIfNecessary: false),
            "the table shows no row \(row)"
        )
        return (
            run.processElements(of: .staticText, under: cell)
                .compactMap(\.value),
            table.convert(table.rect(ofRow: row), to: nil)
        )
    }

    /// Performs `interaction` with `perform` while the list's count reads
    /// fail: one alert opens, the person closes it, and no other follows.
    private static func expectReported(
        _ run: HarnessWindow,
        by interaction: baeWorkBudgets.Interaction,
        _ perform: @MainActor () async throws -> Void
    ) async throws {
        run.app.handle.fakeTransfers.storage.list.failListCount(
            StorageManagerFixture.busy
        )
        let over = try await run.overBudget(
            interaction,
            settling: "the error alert to open",
            until: { run.window.attachedSheet != nil },
            perform
        )
        #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        try await run.closeAlert(saying: StorageManagerFixture.busyWords)
        #expect(run.window.attachedSheet == nil)
    }

    @Test("Retry after a failed first read shows the list")
    func retriesAListWhoseFirstReadFailed() async throws {
        try await StorageManagerFixture.openWindow(
            listCountFailure: StorageManagerFixture.busy
        ) { run in
            try await run.settled("the list to say its read failed") {
                try run.lists(StorageManagerFixture.busyWords)
            }
            run.app.handle.fakeTransfers.storage.list.failListCount(nil)
            let over = try await run.overBudget(
                .storageManager(.retryFailedList),
                settling: "the list to show the releases",
                until: {
                    try StorageManagerFixture.table(in: run).numberOfRows == 4
                }
            ) {
                try run.press("Retry")
            }
            #expect(
                try StorageManagerFixture.shownTitles(in: run) == [
                    "Album 01", "Album 02", "Album 03", "Album 04",
                ]
            )
            #expect(try !run.lists(StorageManagerFixture.busyWords))
            #expect(run.calls("transfers.subscribeListCount").count == 2)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Down steps from where a sort put the picked release")
    func anArrowStepsFromWhereASortPutThePickedRow() async throws {
        try await StorageManagerFixture.open { run, table in
            try await run.withKeyFocus {
                try #require(HostedInput.focus(table, in: run.window))
                try HostedInput.click(row: 1, in: table)
                try await run.settled("Album 02 to be selected") {
                    table.selectedRowIndexes == [1]
                }
                // By size the releases are 03, 01, 02 and 04.
                try HostedInput.click(headingTitled: "Size", in: table)
                try await run.settled("the picked release to move down") {
                    table.selectedRowIndexes == [2]
                }
                let over = try await run.overBudget(
                    .storageManager(.selectNextRelease),
                    settling: "the release below to be selected",
                    until: { table.selectedRowIndexes == [3] }
                ) {
                    try run.key(.downArrow)
                }
                #expect(
                    run.lastSelection()
                        == "[\"rel-row-4\"]"
                )
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("A download that starts shows in the footer and reads no list")
    func footerQueueRowReadsNoList() async throws {
        try await StorageManagerFixture.open { run, _ in
            let lists = Self.listReads(run)
            let over = try await run.overBudget(
                .storageManager(.startDownload),
                settling: "the footer to take the download queue",
                until: { true }
            ) {
                run.app.handle.fakeTransfers.storage.deliverDownloadQueue(
                    BridgeReleaseQueueRun(
                        wait: nil,
                        paused: false,
                        active: nil
                    )
                )
            }
            #expect(
                try run.element(named: "Pause downloads", as: .button) != nil
            )
            #expect(Self.listReads(run) == lists)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    /// SwiftUI runs a view's `onChange` a few times in one display frame and
    /// drops the later changes.
    @Test("Letters typed at once reach the list, which reads the whole text")
    func eachLetterTypedAtOnceReachesTheList() async throws {
        let text = HostedInput.lettersTypedAtOnce
        try await StorageManagerFixture.open { run, _ in
            try await run.withKeyFocus {
                let field = try run.editableTextField()
                try #require(HostedInput.focus(field, in: run.window))
                try await run.settled("the filter field to take the keys") {
                    run.isEditingText
                }
                let editor = try #require(
                    run.window.firstResponder as? NSTextView
                )
                try await HostedInput.insertEachLetter(text, into: editor) {
                    typed in
                    try await Wait.until("the list of \(typed)") {
                        run.calls("transfers.subscribeListView")
                            .contains { $0.contains("search: \"\(typed)\"") }
                    }
                }
            }
        }
    }

    @Test("One step of the scroll wheel sends one range of rows in view")
    func oneScrollStepSendsOneRange() async throws {
        try await StorageManagerFixture.open(
            rows: StorageManagerFixture.longList
        ) { run, table in
            let sent = run.calls("transfers.setVisible").count
            let point = table.convert(
                NSPoint(
                    x: table.visibleRect.midX,
                    y: table.visibleRect.midY
                ),
                to: nil
            )
            let top = table.visibleRect.minY
            let over = try await run.overBudget(
                .storageManager(.scrollList),
                settling: "the list to scroll",
                until: { table.visibleRect.minY > top }
            ) {
                try HostedInput.sendScroll(
                    CGSize(width: 0, height: table.rect(ofRow: 2).minY),
                    at: point,
                    in: run.window
                )
            }
            #expect(run.calls("transfers.setVisible").count == sent + 1)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("A step of an upload redraws its chip and reads no list")
    func pushedProgressDrawsOnceAndReadsNoList() async throws {
        try await StorageManagerFixture.open(
            rows: [
                StorageManagerFixture.sending, StorageManagerFixture.cloud,
            ]
        ) { run, table in
            try await run.settled()
            let releases = try #require(
                run.app.handle.fakeTransfers.outbox.value
            )
            .releases
            let fill = try #require(
                SnapshotTestSupport.descendants(of: table)
                    .compactMap { $0 as? ChipFillNSView }
                    .first
            )
            let bar = try #require(fill.layer?.sublayers?.first)
            let lists = Self.listReads(run)
            let over = try await run.overBudget(
                .storageManager(.advanceUpload),
                settling: "the chip to fill halfway",
                until: { bar.bounds.width == fill.bounds.width / 2 }
            ) {
                releases.owe([
                    BridgeTransfersFastValueChange(
                        key: Data("rel-row-1".utf8),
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
            #expect(Self.listReads(run) == lists)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    /// The reads of the list the screen has asked for: the views and counts
    /// it opened and the ranges it sent.
    private static func listReads(_ run: HarnessWindow) -> [Int] {
        [
            "transfers.subscribeListView", "transfers.subscribeListCount",
            "transfers.setVisible",
        ]
        .map { run.calls($0).count }
    }
}
