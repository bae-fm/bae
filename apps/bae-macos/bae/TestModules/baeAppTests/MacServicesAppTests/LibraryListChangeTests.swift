import BaeKit
import BaeKitStore
import FakeCore
import Foundation
import MacServices
import Testing

@testable import ShotsHarness
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport

/// The person turns Group by artist on and off and sorts the list up and
/// down, in a window of the running app, with events sent to the window, read
/// from the app's own recording of its grid (`MotionRecording`). At each
/// scroll place, with no album open and with one open in view:
/// - the scroll stays inside the content and no two cards overlap;
/// - a grid at its top stays at its top on every pass;
/// - below the top, the card on top before the change keeps its height on
///   screen on every pass, unless the scroll comes to rest at the content's
///   start or end, where the scroll cannot keep it there.
///
/// A test with an album open makes the first change only, and the tests with
/// none open make both.
///
/// Spec, §2.1, *How the album grid moves*: "A desktop album grid at its top
/// stays at its top when the person picks another order or turns grouping by
/// artist on or off", "On a grid scrolled away from its top, when the person
/// picks another order, or turns grouping by artist on or off, the grid keeps
/// the album on top where it stands on screen." and "When the open album's
/// detail is on top, the grid keeps the detail where it stands."
@MainActor
@Suite("Grouping and sorting the list")
struct LibraryListChangeTests {
    @Test("Grouping at the top", arguments: GridWindowSize.allCases)
    func groupingAtTheTop(size: GridWindowSize) async throws {
        try await regroup(at: .top, open: false, in: size)
    }

    @Test("Grouping in the middle", arguments: GridWindowSize.allCases)
    func groupingInTheMiddle(size: GridWindowSize) async throws {
        try await regroup(at: .middle, open: false, in: size)
    }

    @Test(
        "Grouping in the middle with a detail open",
        arguments: GridWindowSize.allCases
    )
    func groupingInTheMiddleWithADetailOpen(size: GridWindowSize) async throws {
        try await regroup(at: .middle, open: true, in: size)
    }

    @Test("Sorting at the top", arguments: GridWindowSize.allCases)
    func sortingAtTheTop(size: GridWindowSize) async throws {
        try await resort(at: .top, open: false, in: size)
    }

    @Test("Sorting at the top with a detail open")
    func sortingAtTheTopWithADetailOpen() async throws {
        try await resort(at: .top, open: true, in: .landscape)
    }

    @Test("Sorting in the middle", arguments: GridWindowSize.allCases)
    func sortingInTheMiddle(size: GridWindowSize) async throws {
        try await resort(at: .middle, open: false, in: size)
    }

    @Test(
        "Sorting in the middle with a detail open",
        arguments: GridWindowSize.allCases
    )
    func sortingInTheMiddleWithADetailOpen(size: GridWindowSize) async throws {
        try await resort(at: .middle, open: true, in: size)
    }

    @Test("Sorting at the top after scrolling back stays at the top")
    func sortingAtTheTopAfterScrollingBack() async throws {
        try await GridWindow.openFake(.landscape, hosting: .library) { run in
            try await run.scroll(by: 400)
            try await run.scroll(by: -400)
            let before = try #require(run.recording.passes().last)
            try #require(before.offset == 0)
            let change = try await run.change(
                until: { _ in
                    run.recording.cardRows().first?.first?.title == "Album 00"
                },
                perform: { try run.press("Descending") }
            )
            #expect(change.passes.map(\.offset).allSatisfy { $0 == 0 })
        }
    }

    private func prepared(
        _ run: GridWindow,
        at place: GridWindow.Place,
        open: Bool
    ) async throws {
        try await run.scroll(to: place)
        if open {
            let title = try #require(run.recording.cardRows().first?.first)
                .title
            _ = try await run.click(
                card: title,
                then: .open
            )
        }
    }

    private func regroup(
        at place: GridWindow.Place,
        open: Bool,
        in size: GridWindowSize
    ) async throws {
        try await GridWindow.openFake(size, hosting: .library) { run in
            try await prepared(run, at: place, open: open)
            var found: [String] = []
            for grouped in [true, false].prefix(open ? 1 : 2) {
                let before = try #require(run.recording.passes().last)
                let change = try await run.change(
                    // Headings make the grouped content taller.
                    until: { [content = before.content] pass in
                        abs(pass.content - content) > 1
                    },
                    perform: { try run.press("Group by artist", as: .checkBox) }
                )
                let step = grouped ? "group" : "ungroup"
                found += Self.problems(step, change, before: before)
                found += bridgeAlbumGridRegroupShowsOneGrid(
                    frames: change.passes.frames,
                    before: before.frame,
                    after: try #require(change.passes.last).frame
                )
                .map { "\(step) \($0)" }
            }
            #expect(
                found.isEmpty,
                "\(place): \(found.count) problems: \(found.prefix(8).joined(separator: " / "))"
            )
        }
    }

    private func resort(
        at place: GridWindow.Place,
        open: Bool,
        in size: GridWindowSize
    ) async throws {
        try await GridWindow.openFake(size, hosting: .library) { run in
            try await prepared(run, at: place, open: open)
            var found: [String] = []
            for step in ["down", "up"].prefix(open ? 1 : 2) {
                let before = try #require(run.recording.passes().last)
                let top = GridMotionChecks.topRow(before)
                // The arrow's label names the direction the list sorts in now.
                let label =
                    run.session.albums.sortCriteria.first?.direction
                        == .ascending ? "Ascending" : "Descending"
                let change = try await run.change(
                    until: { pass in
                        GridMotionChecks.topRow(pass) != top
                    },
                    perform: { try run.press(label) }
                )
                found += Self.problems("sort \(step)", change, before: before)
            }
            #expect(
                found.isEmpty,
                "\(place): \(found.count) problems: \(found.prefix(8).joined(separator: " / "))"
            )
        }
    }

    private static func problems(
        _ step: String,
        _ change: RecordedChange,
        before: MotionRecording.Pass
    ) -> [String] {
        let frames = change.passes.frames
        var found =
            bridgeAlbumGridScrollInsideContent(frames: frames)
            + bridgeAlbumGridCardsInOwnRows(frames: frames)
        let offsets = change.passes.map(\.offset)
        if before.offset == 0, offsets.contains(where: { $0 != 0 }) {
            found.append("left the top for the offsets \(offsets)")
        }
        if let end = change.passes.last, end.offset > 0.5,
            end.offset < end.content - end.visible.height - 0.5
        {
            // The grid keeps its anchor where it stands on screen: the
            // detail, or the card of an album.
            if before.anchor == "detail" {
                found += bridgeAlbumGridDetailStays(
                    frames: frames,
                    before: before.frame,
                    after: end.frame
                )
            }
            else if before.anchor.hasPrefix("album ") {
                found += bridgeAlbumGridHeldCardStays(
                    frames: frames,
                    held: String(before.anchor.dropFirst(6)),
                    before: before.frame,
                    after: before.frame
                )
            }
        }
        return found.map { "\(step) \($0)" }
    }
}

/// What the grid does when a read of the list it changes to fails.
extension LibraryListChangeTests {
    @Test("Grouping when core can't place the card on top says why")
    func groupingWhenThePlaceReadFails() async throws {
        try await GridWindow.openFake(.landscape, hosting: .library) { run in
            // Few enough rows that the card on top has the same position in
            // the grouped list: the first artist's albums start both.
            try await run.scroll(by: 400)
            let anchor = try #require(run.recording.passes().last).anchor
            let top = try #require(
                run.recording.albumIds()
                    .first { "album \($0.value)" == anchor }
            )
            let albums = try #require(run.handle.albumArea)
            let failure = BridgeError.Diagnostic(
                category: .database,
                detail: "Core could not read the album's place."
            )
            albums.placeFailure.change { $0 = failure }
            // The app's alert shows in the window that is the main one.
            run.window.identifier = ErrorAlertWindow.main.identifier
            let made = run.handle.line.calls.all.count
            // The alert takes the Mac's key focus.
            try await run.withKeyFocus {
                try await Self.expectTheCardToStayThroughGrouping(
                    top.key,
                    in: run
                )
                try await run.settled("the alert to show") {
                    run.questionPanel != nil
                }
                // The grid asked core to place the card in the grouped list,
                // and shows the person why it couldn't.
                #expect(
                    run.handle.line.calls.all.dropFirst(made)
                        .contains {
                            $0.name == "subscribeAlbumPlace"
                                && $0.arguments.contains("\(top.value), true,")
                        }
                )
                let shown = try #require(run.target.uiStore.error(in: .main))
                #expect(shown.error == DisplayError(failure))
                let alert = try #require(run.questionPanel)
                HostedInput.press(try run.button("OK", of: alert))
                try await run.settled("the alert to close") {
                    run.questionPanel == nil
                }
            }
        }
    }

    @Test("Sorting keeps the old order while the new order's rows fail")
    func sortingWhileTheRowsReadFails() async throws {
        let failure = Recorded<BridgeError?>(nil)
        try await GridWindow.openFake(
            .landscape,
            hosting: .library,
            handle: try GridLibraryFixture.handle(
                albums: GridLibraryFixture.albums,
                change: .list,
                albumTrackIds: ["track"],
                browseFailure: { _ in failure.value }
            )
        ) { run in
            try await resortWhileAReadFails(run, failure: failure) {
                try run.press("Descending")
            }
        }
    }

    @Test("Sorting keeps the old order while the new order's count fails")
    func sortingWhileTheCountReadFails() async throws {
        try await GridWindow.openFake(
            .landscape,
            hosting: .library,
            handle: try GridLibraryFixture.handle(
                albums: GridLibraryFixture.albums,
                change: .list,
                albumTrackIds: ["track"]
            )
        ) { run in
            let albums = try #require(run.handle.albumArea)
            try await resortWhileAReadFails(
                run,
                failure: albums.countFailure
            ) {
                let line = run.handle.line
                let made = line.calls.all.count
                try run.press("Descending")
                try await Wait.until("the new order's reads to wait") {
                    line.calls.all.dropFirst(made)
                        .contains { $0.name == "subscribeListView" }
                        && line.owedBeforePull == 0
                }
                // The rows answer before the count, so the count fails for a
                // list that has rows.
                try await run.handOn(read: "AlbumsListViewSubscription")
            }
        }
    }

    /// With a detail open in the middle of the list, sets `failure` and picks
    /// the other direction with `pick`. The grid keeps drawing the old order,
    /// the window's alert shows why, and Add to queue on a card goes in the
    /// old order. Then the failed read answers, and the grid draws the new
    /// order with the detail where it stood.
    private func resortWhileAReadFails(
        _ run: GridWindow,
        failure: Recorded<BridgeError?>,
        pick: () async throws -> Void
    ) async throws {
        try await prepared(run, at: .middle, open: true)
        let albums = try #require(run.handle.albumArea)
        let opened = try #require(run.target.uiStore.selectedAlbumId)
        let before = try #require(run.recording.passes().last)
        let top = GridMotionChecks.topRow(before)
        let drawnSort = run.session.albums.sortCriteria
        let busy = BridgeError.Diagnostic(
            category: .databaseBusy,
            detail: "The library file is busy."
        )
        // The app's alert shows in the window that is the main one.
        run.window.identifier = ErrorAlertWindow.main.identifier
        failure.change { $0 = busy }
        // The alert takes the Mac's key focus.
        try await run.withKeyFocus {
            try await pick()
            try await run.settled("the alert to show") {
                run.questionPanel != nil
            }
            let shown = try #require(run.target.uiStore.error(in: .main))
            #expect(shown.error == DisplayError(busy))
            #expect(try !run.lists("Could not read your library"))
            #expect(run.showsDetail(of: opened))
            let kept = try #require(run.recording.passes().last)
            #expect(kept.offset == before.offset)
            #expect(GridMotionChecks.topRow(kept) == top)
            let alert = try #require(run.questionPanel)
            HostedInput.press(try run.button("OK", of: alert))
            try await run.settled("the alert to close") {
                run.questionPanel == nil
            }
        }
        try await Self.expectAddToQueue(in: drawnSort, run)
        failure.change { $0 = nil }
        let change = try await run.change(
            until: { GridMotionChecks.topRow($0) != top },
            perform: { albums.rerunListReads() }
        )
        let found = Self.problems("sort", change, before: before)
        #expect(found.isEmpty, "\(found.prefix(8).joined(separator: " / "))")
        #expect(run.showsDetail(of: opened))
    }

    /// Chooses Add to queue on a card of the flat grid and checks that core
    /// reads the album's tracks in the order of `sort`.
    private static func expectAddToQueue(
        in sort: [BridgeSortCriterion],
        _ run: GridWindow
    ) async throws {
        let title = try #require(run.recording.cardRows().first?.first).title
        let line = run.handle.line
        let made = line.calls.all.count
        try run.chooseFromCardMenu("Add to queue", of: title)
        let read = {
            line.calls.all.dropFirst(made)
                .first { $0.name == "trackIdsOfChoices" }
        }
        try await Wait.until("core to read the album's tracks") {
            read() != nil
        }
        let arguments = try #require(read()).arguments
        #expect(arguments.hasSuffix(", \(sort), false"), "\(arguments)")
    }

    /// Turns on Group by artist and checks that the card titled `title`
    /// keeps its height on screen on every pass.
    private static func expectTheCardToStayThroughGrouping(
        _ title: String,
        in run: GridWindow
    ) async throws {
        let before = try #require(run.recording.passes().last)
        let change = try await run.change(
            // Headings make the grouped content taller.
            until: { [content = before.content] pass in
                abs(pass.content - content) > 1
            },
            perform: { try run.press("Group by artist", as: .checkBox) }
        )
        let height = try run.slot(of: title, in: before).minY
        let moved = try change.passes
            .filter {
                abs(try run.slot(of: title, in: $0).minY - height) >= 0.5
            }
            .map(\.offset)
        #expect(moved.isEmpty, "moved at offsets \(moved)")
    }
}
