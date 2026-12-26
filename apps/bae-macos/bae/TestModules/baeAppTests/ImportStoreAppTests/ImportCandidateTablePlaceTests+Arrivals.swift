import AppKit
import BaeKit
import BaeKitViews
import FakeCore
import Foundation
import Testing

@testable import ImportWindow
@testable import MacServices
@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeImportTestSupport
@testable import baeTestSupport

/// The row on top and a revealed row while core's answers are on their way,
/// each handed on by the test.
extension ImportCandidateTablePlaceTests {
    // MARK: Rows that arrive

    /// More releases arrive above the row on top than the list's window holds,
    /// so that row leaves the window until core says where it is.
    @MainActor
    @Test("a delivery past the window keeps the row on top")
    func aDeliveryPastTheWindowKeepsTheRowOnTop() async throws {
        try await Self.withPlacedList { list, table, window in
            Self.scroll(table, toRow: 3)
            try await list.settled(in: window)
            let offset = Self.offset(of: 3, in: table)

            try list.deliver(
                ImportListHosting.releases("New", 500) + list.rows.value
            )
            try await list.settled(in: window)

            #expect(Self.topRow(of: table) == 503)
            #expect(list.slot.list?.idAt(503) == "Release 003")
            #expect(Self.offset(of: 503, in: table) == offset)
        }
    }

    /// Core's count can arrive before the rows.
    @MainActor
    @Test("a count answered before its rows keeps the row on top")
    func aCountAnsweredBeforeItsRowsKeepsTheRowOnTop() async throws {
        try await Self.withPlacedList { list, table, window in
            Self.scroll(table, toRow: 30)
            try await list.settled(in: window)
            let offset = Self.offset(of: 30, in: table)
            list.app.line.hold(read: Self.rowsRead)

            try list.deliver(
                ImportListHosting.releases("New", 5) + list.rows.value
            )
            try await list.settled(in: window)
            #expect(table.numberOfRows == 85)
            try await Self.handOnHeld(list, window, read: Self.rowsRead)

            #expect(Self.topRow(of: table) == 35)
            #expect(list.slot.list?.idAt(35) == "Release 030")
            #expect(Self.offset(of: 35, in: table) == offset)
        }
    }

    /// The row above the view stays loaded beside the row on top, for the
    /// arrow keys, and is not the row core follows.
    @MainActor
    @Test("a row that arrives just above the top one moves nothing")
    func aRowThatArrivesJustAboveTheTopOneMovesNothing() async throws {
        try await Self.withPlacedList { list, table, window in
            Self.scroll(table, toRow: 30)
            try await list.settled(in: window)
            let offset = Self.offset(of: 30, in: table)
            var rows = list.rows.value
            rows.insert(ImportListHosting.releases("New", 1)[0], at: 30)

            try list.deliver(rows)
            try await list.settled(in: window)

            #expect(Self.topRow(of: table) == 31)
            #expect(list.slot.list?.idAt(31) == "Release 030")
            #expect(Self.offset(of: 31, in: table) == offset)
        }
    }

    @MainActor
    @Test("a header on top keeps its position")
    func aHeaderOnTopKeepsItsPosition() async throws {
        try await Self.withPlacedList { list, table, window in
            var rows = list.rows.value
            rows[30] = .groupHeader(
                header: PreviewData.groupHeader(
                    key: BridgeFolderReleaseDecisionKey(
                        watchedFolderPath: Data("/imports".utf8),
                        relativeFolder: Data("Group".utf8)
                    ),
                    name: "Group",
                    entryCount: 19
                )
            )
            try list.deliver(rows)
            try await list.settled(in: window)
            Self.scroll(table, toRow: 30)
            try await list.settled(in: window)
            let offset = Self.offset(of: 30, in: table)

            try list.deliver(ImportListHosting.releases("New", 1) + rows)
            try await list.settled(in: window)

            #expect(Self.topRow(of: table) == 30)
            #expect(Self.offset(of: 30, in: table) == offset)
            #expect(list.slot.place?.drawn.row == 30)
        }
    }

    /// Rows that land while a table comes back move the row on top as far as
    /// those that landed while it was away.
    @MainActor
    @Test("rows that land while the table comes back keep the row on top")
    func rowsThatLandWhileTheTableComesBackKeepTheRowOnTop() async throws {
        try await ImportListHosting.withApp { list in
            try await list.hosting(size: Self.size) { table in
                let window = try #require(table.window)
                try await list.settled(in: window)
                Self.scroll(table, toRow: 30)
                try await list.settled(in: window)
            }
            list.app.line.hold(read: Self.rowsRead)
            try list.deliver(
                ImportListHosting.releases("New", 5) + list.rows.value
            )

            try await list.hosting(size: Self.size) { table in
                let window = try #require(table.window)
                try list.deliver(
                    ImportListHosting.releases("Newer", 3) + list.rows.value
                )
                try await Self.handOnHeld(list, window, read: Self.rowsRead)

                #expect(Self.topRow(of: table) == 38)
                #expect(list.slot.list?.idAt(38) == "Release 030")
            }
        }
    }

    /// A rescan can find that the folder on top no longer passes validation,
    /// and its row stays the folder's. To core's order the broken folder's row
    /// is a new one, so the list keeps its position rather than following it.
    @MainActor
    @Test("a row on top that fails validation stays on top")
    func aRowOnTopThatFailsValidationStaysOnTop() async throws {
        try await Self.withPlacedList { list, table, window in
            Self.scroll(table, toRow: 30)
            try await list.settled(in: window)
            let offset = Self.offset(of: 30, in: table)
            var rows = list.rows.value
            rows[30] = .invalid(
                stableKey: "Release 030",
                invalidCandidate: .init(
                    candidateKey: Data("Release 030".utf8),
                    folderPath: Data("Release 030".utf8),
                    sourceFolderName: "Release 030",
                    watchedFolderPath: Data("/imports".utf8),
                    separable: false,
                    reason: .noValidAudio,
                    tags: nil,
                    cover: nil
                )
            )

            try list.deliver(rows)
            try await list.settled(in: window)

            #expect(Self.topRow(of: table) == 30)
            #expect(Self.offset(of: 30, in: table) == offset)
            #expect(list.slot.place?.drawn.row == 30)
        }
    }

    @MainActor
    @Test("coming back while the rows are on their way keeps the row on top")
    func aRemountAnsweredBeforeItsRowsKeepsTheRowOnTop() async throws {
        try await ImportListHosting.withApp { list in
            try await list.hosting(size: Self.size) { table in
                let window = try #require(table.window)
                try await list.settled(in: window)
                Self.scroll(table, toRow: 30)
                try await list.settled(in: window)
            }
            list.app.line.hold(read: Self.rowsRead)
            try list.deliver(
                ImportListHosting.releases("New", 5) + list.rows.value
            )

            try await list.hosting(size: Self.size) { table in
                let window = try #require(table.window)
                try await Self.handOnHeld(list, window, read: Self.rowsRead)

                #expect(Self.topRow(of: table) == 35)
                #expect(list.slot.list?.idAt(35) == "Release 030")
            }
        }
    }

    @MainActor
    @Test("the first rows of an empty list show from its top")
    func theFirstRowsOfAnEmptyListShowFromItsTop() async throws {
        try await ImportListHosting.withApp(releases: 0) { list in
            try await list.hosting(
                ImportListHosting.list(
                    store: list.stores.importStore,
                    slot: list.slot,
                    uiStore: list.stores.uiStore
                )
                .frame(width: Self.size.width, height: Self.size.height),
                size: Self.size
            ) { window, host in
                try await list.settled(in: window)

                try list.deliver(ImportListHosting.releases("Release", 80))
                try await list.settled(in: window)

                let table = try ImportListHosting.table(in: host)
                #expect(Self.topRow(of: table) == 0)
                #expect(Self.offset(of: 0, in: table) == 0)
                #expect(list.slot.place?.drawn.row == 0)
            }
        }
    }

    /// The row takes a row's room and draws nothing until its page arrives.
    @MainActor
    @Test("a row that has not arrived shows its place")
    func aRowThatHasNotArrivedShowsItsPlace() async throws {
        try await Self.withPlacedList(releases: 200) { list, table, window in
            list.app.line.hold(read: Self.rowsRead)

            Self.scroll(table, toRow: 150)
            try await list.settled(in: window)

            let placeholder = try #require(
                table.view(atColumn: 0, row: 150, makeIfNecessary: false)
            )
            #expect(placeholder.subviews.isEmpty)
            #expect(
                table.rect(ofRow: 150).height
                    == ImportCandidateTableLayout.rowHeight
            )
            #expect(Self.topRow(of: table) == 150)

            try await Self.handOnHeld(list, window, read: Self.rowsRead)

            let cell = try #require(
                table.view(atColumn: 0, row: 150, makeIfNecessary: false)
                    as? ImportListEntryCell
            )
            #expect(cell.shownItem == list.rows.value[150])
            #expect(Self.topRow(of: table) == 150)
        }
    }

    @MainActor
    @Test("a delivery to 100,000 folders draws the rows on screen alone")
    func aDeliveryTo100000FoldersRendersTheRowsOnScreenAlone() async throws {
        try await Self.withPlacedList(releases: 100_000) {
            list,
            table,
            window in
            Self.scroll(table, toRow: 30)
            try await list.settled(in: window)
            let coordinator = try Self.coordinator(of: table)
            let drawn = coordinator.cellsShown

            try list.deliver(
                ImportListHosting.releases("New", 1) + list.rows.value
            )
            try await list.settled(in: window)

            // The rows the table draws take their new entries as the rows
            // arrive, and again in their kept place.
            let onScreen = table.rows(in: table.preparedContentRect).length
            #expect(coordinator.cellsShown - drawn <= 2 * onScreen)
            #expect(Self.topRow(of: table) == 31)
            #expect(list.slot.place?.drawn.row == 31)
        }
    }

    @MainActor
    @Test("a page read that fails is reported")
    func aPageReadThatFailsIsReported() async throws {
        try await ImportListHosting.withApp(releases: 200) { list in
            try await list.hosting(
                MacImportWindow(),
                size: CGSize(width: 900, height: 600)
            ) { window, _ in
                try await list.settled(in: window)
                let request = try #require(list.slot.current?.request)

                list.app.handle.fakeImport.list.publish(
                    failure: BridgeError.Diagnostic(
                        category: .database,
                        detail: "locked"
                    ),
                    for: request
                )
                try await list.settled(in: window)

                let failure = try #require(list.slot.loadFailure)
                #expect(list.stores.uiStore.lastError?.line == failure.line)
                let words =
                    try AccessibilityTree.read(
                        of: window,
                        subject: "the import screen"
                    )
                    .nodes.compactMap(\.textWords)
                #expect(words.contains("The import list could not be read"))
            }
        }
    }

    // MARK: Another order

    @MainActor
    @Test("another order keeps the row on top")
    func anotherOrderKeepsTheRowOnTop() async throws {
        try await Self.withPlacedList { list, table, window in
            Self.answerOrders(list)
            Self.scroll(table, toRow: 30)
            try await list.settled(in: window)
            let offset = Self.offset(of: 30, in: table)

            list.slot.setSortOrder(.oldestFirst)
            try await list.settled(in: window)

            #expect(Self.topRow(of: table) == 49)
            #expect(list.slot.list?.idAt(49) == "Release 030")
            #expect(Self.offset(of: 49, in: table) == offset)
        }
    }

    @MainActor
    @Test("a scroll while another order is read stays")
    func aScrollWhileAnotherOrderIsReadStays() async throws {
        try await Self.withPlacedList { list, table, window in
            Self.answerOrders(list)
            Self.scroll(table, toRow: 30)
            try await list.settled(in: window)
            list.app.line.hold(read: Self.rowsRead)
            list.slot.setSortOrder(.oldestFirst)
            try await Self.handOnUnheld(list, window)
            #expect(list.slot.current?.request.view.order == .newestFirst)

            try await Self.wheel(table, by: table.rect(ofRow: 30).height)
            #expect(Self.topRow(of: table) == 31)
            let offset = Self.offset(of: 31, in: table)
            try await Self.handOnHeld(list, window, read: Self.rowsRead)

            #expect(Self.topRow(of: table) == 48)
            #expect(list.slot.list?.idAt(48) == "Release 031")
            #expect(Self.offset(of: 48, in: table) == offset)
        }
    }

    /// A second reveal of one release reads the list again and leaves the table
    /// where it is, and core still follows the row on top.
    @MainActor
    @Test("a list read again keeps the row on top")
    func aListReadAgainKeepsTheRowOnTop() async throws {
        try await Self.withPlacedList { list, table, window in
            for _ in 0..<2 {
                list.stores.uiStore.navigateToImportCandidate(
                    Data("Release 061".utf8)
                )
                try await list.settled(in: window)
            }
            let top = try #require(Self.topRow(of: table))
            let offset = Self.offset(of: top, in: table)
            let release = list.slot.list?.idAt(top)

            try list.deliver(
                ImportListHosting.releases("New", 5) + list.rows.value
            )
            try await list.settled(in: window)

            #expect(Self.topRow(of: table) == top + 5)
            #expect(list.slot.list?.idAt(top + 5) == release)
            #expect(Self.offset(of: top + 5, in: table) == offset)
        }
    }

    /// The new order's rows answer before its count, and the list is not on
    /// screen until both have.
    @MainActor
    @Test("a release that arrives as another order opens keeps the row on top")
    func aReleaseThatArrivesAsAnotherOrderOpensKeepsTheRowOnTop()
        async throws
    {
        try await Self.withPlacedList { list, table, window in
            Self.answerOrders(list)
            Self.scroll(table, toRow: 30)
            try await list.settled(in: window)
            let offset = Self.offset(of: 30, in: table)
            var next = try #require(list.slot.current?.request)
            next.view.order = .oldestFirst
            list.app.line.hold(read: Self.countRead)

            list.slot.setSortOrder(.oldestFirst)
            try await Self.handOnUnheld(list, window)
            list.rows.change { $0 += ImportListHosting.releases("New", 3) }
            list.app.handle.fakeImport.list.publish(
                ImportListHosting.answer(list.rows.value.reversed(), for: next),
                for: next
            )
            try await Self.handOnHeld(list, window, read: Self.countRead)

            #expect(Self.topRow(of: table) == 52)
            #expect(list.slot.list?.idAt(52) == "Release 030")
            #expect(Self.offset(of: 52, in: table) == offset)
        }
    }

    /// The person goes back to the order on screen before the other order's
    /// list is shown, and a release arrives as the list in the order they
    /// went back to opens.
    @MainActor
    @Test(
        "a release that arrives as the order on screen is read again keeps the row on top"
    )
    func aReleaseThatArrivesAsTheOrderOnScreenIsReadAgainKeepsTheRowOnTop()
        async throws
    {
        try await Self.withPlacedList { list, table, window in
            Self.answerOrders(list)
            Self.scroll(table, toRow: 30)
            try await list.settled(in: window)
            let offset = Self.offset(of: 30, in: table)
            let first = try #require(list.slot.current?.request)
            list.app.line.hold(read: Self.countRead)

            list.slot.setSortOrder(.oldestFirst)
            try await Self.handOnUnheld(list, window)
            list.slot.setSortOrder(first.view.order)
            // The other order's count: its list is shown, and then the order
            // the person went back to is read.
            #expect(list.app.line.handOn(read: Self.countRead))
            try await Self.handOnUnheld(list, window)
            #expect(list.slot.current?.request.view.order == .oldestFirst)
            list.rows.change {
                $0 = ImportListHosting.releases("New", 3) + $0
            }
            list.app.handle.fakeImport.list.publish(
                ImportListHosting.answer(list.rows.value, for: first),
                for: first
            )
            try await Self.handOnHeld(list, window, read: Self.countRead)

            #expect(Self.topRow(of: table) == 33)
            #expect(list.slot.list?.idAt(33) == "Release 030")
            #expect(Self.offset(of: 33, in: table) == offset)
        }
    }

    // MARK: A list read again after a failure

    /// The failed screen takes the import tab's place, and its Retry reads the
    /// list again. The first Retry fails too. A release arrives above while
    /// the second one's list opens. The selected release stays selected.
    @MainActor
    @Test("a release that arrives during a retry keeps the row on top")
    func aReleaseThatArrivesDuringARetryKeepsTheRowOnTop() async throws {
        try await ImportListHosting.withApp(releases: 80) { list in
            Self.answerOrders(list)
            try await list.hosting(
                MacImportWindow(),
                size: CGSize(width: 900, height: 600)
            ) { window, host in
                try await list.settled(in: window)
                let first = try ImportListHosting.table(in: host)
                Self.scroll(first, toRow: 30)
                try await list.settled(in: window)
                let offset = Self.offset(of: 30, in: first)
                let selected = Data("Release 031".utf8)
                list.slot.selectOnly(selected)
                try await list.settled(in: window)
                let request = try #require(list.slot.current?.request)
                let failure = BridgeError.Diagnostic(
                    category: .databaseBusy,
                    detail: "locked"
                )
                list.app.handle.fakeImport.list.publish(
                    failure: failure,
                    for: request
                )
                try await list.settled(in: window)

                list.app.line.hold(read: Self.countRead)
                try Self.pressRetry(in: window)
                try await Self.handOnUnheld(list, window)
                list.app.handle.fakeImport.list.publish(
                    failure: failure,
                    for: request
                )
                try await Self.handOnHeld(list, window, read: Self.countRead)
                #expect(list.slot.loadFailure != nil)

                try Self.pressRetry(in: window)
                try await Self.handOnUnheld(list, window)
                list.rows.change {
                    $0 = ImportListHosting.releases("New", 3) + $0
                }
                list.app.handle.fakeImport.list.publish(
                    ImportListHosting.answer(list.rows.value, for: request),
                    for: request
                )
                try await Self.handOnHeld(list, window, read: Self.countRead)

                let table = try ImportListHosting.table(in: host)
                #expect(list.slot.loadFailure == nil)
                #expect(Self.topRow(of: table) == 33)
                #expect(list.slot.list?.idAt(33) == "Release 030")
                #expect(Self.offset(of: 33, in: table) == offset)
                #expect(list.slot.selection.keys == [selected])
                #expect(list.slot.selection.summary.count == 1)
                #expect(table.selectedRowIndexes == [34])
            }
        }
    }

    // MARK: Reveals

    @MainActor
    @Test("a reveal puts its row in the middle")
    func aRevealPutsItsRowInTheMiddle() async throws {
        try await Self.withPlacedList { list, table, window in
            list.stores.uiStore.navigateToImportCandidate(
                Data("Release 061".utf8)
            )
            try await list.settled(in: window)

            let clipView = try #require(table.enclosingScrollView?.contentView)
            #expect(
                abs(table.rect(ofRow: 61).midY - clipView.bounds.midY) < 0.5
            )
        }
    }

    @MainActor
    @Test("a scroll by the person cancels a reveal that waits")
    func aScrollByThePersonCancelsARevealThatWaits() async throws {
        try await Self.withPlacedList { list, table, window in
            let line = list.app.line
            line.hold(call: "importList.revealCandidate")
            list.stores.uiStore.navigateToImportCandidate(
                Data("Release 061".utf8)
            )
            try await list.settled(in: window)

            try await Self.wheel(table, by: table.rect(ofRow: 0).height)
            try await list.settled(in: window)
            #expect(
                !line.waitingCalls.contains {
                    $0.name == "importList.revealCandidate"
                }
            )

            #expect(Self.topRow(of: table) == 1)
            #expect(list.slot.place?.drawn.row == 1)
        }
    }
}

// MARK: - Fixtures

extension ImportCandidateTablePlaceTests {
    /// The name of the fake's read of the list's rows.
    private static let rowsRead = "ImportListViewSubscription"

    /// The name of the fake's read of the list's count.
    private static let countRead = "ImportListCountSubscription"

    /// The app's import list of `count` releases, hosted and settled.
    @MainActor
    private static func withPlacedList(
        releases count: Int = 80,
        _ body: (AppImportList, ImportCandidateTableView, NSWindow) async throws
            -> Void
    ) async throws {
        try await ImportListHosting.withApp(releases: count) { list in
            try await list.hosting(size: size) { table in
                let window = try #require(table.window)
                try await list.settled(in: window)
                try await body(list, table, window)
            }
        }
    }

    /// Hand on each answer but those the test holds, one at a time. The app
    /// need not settle: a change of the list's view waits for the rows.
    @MainActor
    private static func handOnUnheld(
        _ list: AppImportList,
        _ window: NSWindow
    ) async throws {
        _ = try await FakeSettling.drawnAtEachAnswer(
            line: list.app.line,
            taken: {
                try await Wait.untilTaken(window: window, fake: list.app.line)
            },
            drawn: {}
        )
    }

    /// Hand on each answer, those of the read named `read`, which the test
    /// holds, among them.
    @MainActor
    private static func handOnHeld(
        _ list: AppImportList,
        _ window: NSWindow,
        read: String
    ) async throws {
        repeat {
            try await handOnUnheld(list, window)
        } while list.app.line.handOn(read: read)
        try await list.settled(in: window)
    }

    /// Press the failed screen's Retry.
    @MainActor
    private static func pressRetry(in window: NSWindow) throws {
        let retry = try #require(
            try AccessibilityTree.read(
                of: window,
                subject: "the import screen"
            )
            .nodes
            .first {
                $0.role == "AXButton" && $0.names.contains("Retry")
            }
        )
        try HostedInput.press(retry, in: window)
    }

    /// Have the list show its releases the other way round under the oldest
    /// first order, which keeps the row on top where it is.
    @MainActor
    private static func answerOrders(_ list: AppImportList) {
        let rows = list.rows
        list.app.handle.fakeImport.list.fixture.change {
            $0 = .init(
                summary: .init(hasWatchedFolders: true, hasGroups: false),
                entries: [],
                pages: true,
                list: { request in
                    let items = rows.value
                    return ImportListHosting.answer(
                        request.view.order == .oldestFirst
                            ? items.reversed() : items,
                        for: request
                    )
                },
                change: { _, _, _ in
                    .init(opening: .inPlace(position: nil), left: [])
                }
            )
        }
    }

    /// Where the row at `row` starts below the table's top edge.
    @MainActor
    private static func offset(of row: Int, in table: NSTableView) -> CGFloat? {
        table.enclosingScrollView.map {
            table.rect(ofRow: row).minY - $0.contentView.bounds.minY
        }
    }

    /// Turn the mouse wheel over the list to scroll `distance` further down
    /// it, and wait until the table has moved there.
    @MainActor
    private static func wheel(_ table: NSTableView, by distance: CGFloat)
        async throws
    {
        let scrollView = try #require(table.enclosingScrollView)
        try await scrollView.wheel(
            to: scrollView.contentView.bounds.minY + distance
        )
    }
}
