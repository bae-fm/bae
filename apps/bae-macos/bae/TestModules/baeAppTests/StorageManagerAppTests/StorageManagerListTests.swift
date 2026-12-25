import AppKit
import BaeKit
import FakeCore
import Foundation
import Testing

@testable import StorageCells
@testable import StorageManager
@testable import baeAppHost
@testable import baeAppTestSupport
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
                let field = try StorageManagerFixture.filterField(in: run)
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
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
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
            let over = try await run.overBudget(
                .storageManager(.sortBySize),
                settling: "the list to sort by size",
                until: {
                    (try? StorageManagerFixture.shownTitles(in: run))
                        == ["Album 03", "Album 01", "Album 02", "Album 04"]
                }
            ) {
                try StorageManagerFixture.clickHeading("Size", of: table)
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
                try await Self.chooseCloudThatCannotBeRead(run)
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
                try await Self.chooseCloudThatCannotBeRead(run)
                try #require(HostedInput.focus(table, in: run.window))
                // Album 01 is on this Mac only, so Cloud does not list it.
                let file = StorageManagerFixture.audioName(of: "rel-row-1")
                let over = try await run.overBudget(
                    .storageManager(.selectRelease),
                    settling: "the inspector to show the release's files",
                    until: {
                        (try? run.nodes()
                            .contains {
                                run.isRow($0, titled: file)
                            }) == true
                    }
                ) {
                    try HostedInput.click(row: 0, in: table)
                }
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    /// Chooses Cloud while the count read of its list fails, and closes the
    /// alert that the failure opens.
    private static func chooseCloudThatCannotBeRead(
        _ run: HarnessWindow
    ) async throws {
        run.app.handle.fakeTransfers.failStorageListCount(
            StorageManagerFixture.busy
        )
        let over = try await run.overBudget(
            .storageManager(.showCloudReleasesThatCannotBeRead),
            settling: "the error alert to open",
            until: { run.window.attachedSheet != nil },
            { try run.press("Cloud", as: .tab) }
        )
        #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        try await run.closeAlert(saying: StorageManagerFixture.busyWords)
        #expect(run.window.attachedSheet == nil)
    }

    @Test("A live read that fails again is reported again")
    func aLiveReadThatFailsAgainIsReportedAgain() async throws {
        try await StorageManagerFixture.open { run, table in
            try await run.withKeyFocus {
                try await Self.expectReported(run)
                run.app.handle.fakeTransfers.failStorageListCount(nil)
                run.app.handle.fakeTransfers.changeStorageList()
                try await run.settled()
                #expect(run.window.attachedSheet == nil)

                try await Self.expectReported(run)
                #expect(table.numberOfRows == 4)
            }
        }
    }

    /// A write to the library whose count read fails opens one alert, which
    /// the person closes.
    private static func expectReported(_ run: HarnessWindow) async throws {
        run.app.handle.fakeTransfers.failStorageListCount(
            StorageManagerFixture.busy
        )
        let over = try await run.overBudget(
            .storageManager(.reportFailedListRead),
            settling: "the error alert to open",
            until: { run.window.attachedSheet != nil },
            run.app.handle.fakeTransfers.changeStorageList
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
            run.app.handle.fakeTransfers.failStorageListCount(nil)
            let over = try await run.overBudget(
                .storageManager(.retryFailedList),
                settling: "the list to show the releases",
                until: {
                    (try? StorageManagerFixture.table(in: run))?.numberOfRows
                        == 4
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
                try StorageManagerFixture.clickHeading("Size", of: table)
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
                    StorageManagerSelectionTests.lastSelection(run)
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
                run.app.handle.fakeTransfers.deliverStorageDownloadQueue(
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

    @Test("One step of the scroll wheel sends one range of rows in view")
    func oneScrollStepSendsOneRange() async throws {
        try await StorageManagerFixture.open(
            rows: StorageManagerSelectionTests.longList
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
                run.app.handle.fakeTransfers.outboxReleases.value
            )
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
