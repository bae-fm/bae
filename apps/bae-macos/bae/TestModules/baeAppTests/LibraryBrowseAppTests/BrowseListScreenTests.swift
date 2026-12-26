import AppKit
import BaeKit
import BaeKitStore
import FakeCore
import Testing

@testable import LibraryKit
@testable import LibraryScreen
@testable import MacServices
@testable import ShotsHarness
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baePeopleTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// The artists and composers lists on screen: before their count answers,
/// when their first read fails, under a sort that reverses them, beside an
/// open page, and in a library whose albums have no credits.
@MainActor
@Suite("The artists and composers lists")
struct BrowseListScreenTests {
    /// The artists "Artist 000" to "Artist 199", more than the window shows.
    private nonisolated static let many: [BridgeArtistSummary] = (0..<200)
        .map {
            BridgeArtistSummary(
                personId: "person-artist-\($0)",
                name: "Artist " + "00\($0)".suffix(3),
                countLine: BridgeCountLabel(
                    key: "core.library.album_count",
                    count: 1
                ),
                image: nil
            )
        }

    @Test("Retry after a failed first read reads the list again in its place")
    func aFailedFirstReadIsRetriedInItsPlace() async throws {
        let failure = Recorded<BridgeError?>(
            BridgeError.Diagnostic(category: .databaseBusy, detail: "busy")
        )
        let handle = PeopleWindow.handle(browseFailure: { list in
            if case .artists = list {
                failure.value
            }
            else {
                nil
            }
        })
        try await PeopleWindow.open(.artists, handle: handle) { run in
            try await run.settled("the failed read to show") {
                try run.listsHeading("Could not read your library")
            }
            #expect(try run.element(named: "Artist", as: .button) == nil)
            failure.change { $0 = nil }
            let reads = {
                ["subscribeListCount", "subscribeListView"]
                    .map { name in
                        run.calls(name).count { $0.hasPrefix("artists(") }
                    }
            }
            let before = reads()

            let over = try await run.overBudget(
                .retryFailedArtists,
                settling: "the artists to show",
                until: { run.session.artists.list?.initialLoadError == nil }
            ) {
                try run.press("Retry")
            }

            #expect(reads() == before.map { $0 + 1 })
            #expect(try !run.listsHeading("Could not read your library"))
            #expect(try run.element(named: "Artist", as: .button) != nil)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test(
        "A library with albums and no credits says so",
        arguments: [false, true]
    )
    func aListWithNoCreditsSaysSo(composers: Bool) async throws {
        let mode: LibraryBrowserMode = composers ? .composers : .artists
        let words =
            composers
            ? "No composer credits in your library"
            : "No artist credits in your library"
        let handle = PeopleWindow.handle(change: {
            $0.artists = []
            $0.composers = []
        })
        try await PeopleWindow.open(mode, handle: handle) { run in
            try await run.settled("the list to say it has nobody") {
                try run.listsHeading(words)
            }

            #expect(
                try run.windowWords().filter { $0.hasPrefix("No ") } == [words]
            )
        }
    }

    @Test("The rows and the scroll stay until the reversed rows arrive")
    func aReversedSortKeepsTheRowsUntilTheNewOnesArrive() async throws {
        // The album grid's list and the composers' read here too, and the
        // test shows neither.
        let handle = PeopleWindow.handle(browseRows: { list in
            switch list {
            case .albumGrid: .albums(rows: [])
            case .composers: .composers(rows: [])
            case .artists(let sort):
                .artists(
                    rows: sort.first?.direction == .descending
                        ? Self.many.reversed() : Self.many
                )
            }
        })
        try await PeopleWindow.open(.artists, handle: handle) { run in
            try await run.settled("the artists to show") {
                try run.element(named: "Artist 000", as: .button) != nil
            }
            let scroll = try run.browseListScroll()
            try await scroll.wheel(to: 500)
            try await run.settled()
            let shown = Self.artistRows(run)
            let direction = try run.middle(of: "Ascending")
            run.app.line.hold(read: "AlbumsListViewSubscription")

            try run.click(at: direction)
            try await run.settled()

            #expect(Self.artistRows(run) == shown)
            #expect(scroll.contentView.bounds.origin.y == 500)

            run.app.line.release(call: "AlbumsListViewSubscription")
            try await run.settled("the reversed rows to show") {
                Self.artistRows(run) != shown
            }

            let reversed = Self.artistRows(run)
            #expect(scroll.contentView.bounds.origin.y == 500)
            #expect(reversed.count == shown.count)
            #expect(reversed == reversed.sorted(by: >), "\(reversed)")
        }
    }

    @Test("A scroll of the list runs no body of the page beside it")
    func aScrollBesideAPageLeavesThePageAlone() async throws {
        let handle = PeopleWindow.handle(change: {
            $0.artists =
                Self.many.prefix(2) + $0.artists + Self.many.dropFirst(2)
        })
        try await PeopleWindow.open(.artists, handle: handle) { run in
            try await run.pickPerson("Artist", showing: "Albums")
            let scroll = try run.browseListScroll()

            // The picked row, third in the list, stays in view.
            let over = try await run.overBudget(.scrollPeopleList) {
                try await scroll.wheel(to: 40)
            }
            // Read before the accessibility tree, whose reads run bodies.
            let ran = [
                "MacLibraryArtistsDetail", "MacPersonPage",
                "MacPersonSection", "MacArtistAlbumGrid",
                "MacArtistAlbumSlot", "MacArtistAlbumTile",
            ]
            .filter { (run.viewWork.work(of: $0)?.instances ?? 0) > 0 }

            #expect(ran == [], "\(ran) ran their body")
            #expect(try run.listsHeading("Albums"))
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    /// The Mac shows a list once its first rows arrive, and measures a row
    /// to know how many fill its height.
    @Test("A list without its count asks for the rows that fill its height")
    func beforeTheCountTheListReportsTheRowsThatCoverIt() async throws {
        let handle = PeopleWindow.handle(change: { $0.artists = Self.many })
        handle.line.hold(read: "AlbumsListCountSubscription")
        try await PeopleWindow.open(.artists, handle: handle) { run in
            try await run.settled("the first rows to show") {
                try run.element(named: "Artist 001", as: .button) != nil
            }
            let height = try run.browseListScroll().frame.height
            let row =
                try run.middle(of: "Artist 001").y
                - run.middle(of: "Artist 000").y

            let report = try #require(run.calls("listView.setVisible").last)
            let rows = try #require(
                BridgeRowsOnScreen(recorded: report),
                "\(report)"
            )
            #expect(rows.first == 0)
            let covered = CGFloat(rows.last + 1) * row
            #expect(covered >= height, "\(report) rows of \(row) in \(height)")
            #expect(covered - 2 * row < height, "\(report) rows of \(row)")
        }
    }

    /// The names of the artists' rows that the window lists, from the top.
    private static func artistRows(_ run: HarnessWindow) -> [String] {
        run.buttonNames().filter { $0.hasPrefix("Artist ") }
    }
}
