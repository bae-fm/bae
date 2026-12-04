import BaeKit
import Foundation
import QuartzCore
import Testing

@testable import bae

/// The person turns Group by artist on and off and sorts the list up and
/// down, in a window of the running app, with events sent to the window, read
/// from the app's own recording of its grid (`MotionRecording`). At each
/// scroll place, with no album open and with one open in view:
/// - the scroll stays inside the content and no two cards overlap;
/// - the card on top before the change keeps its height on screen on every
///   pass, unless the scroll comes to rest at the content's start or end,
///   where the scroll cannot keep it there.
///
/// A test with an album open makes the first change only, and the tests with
/// none open make both.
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

    /// The list's sort as the app starts with it: newest added first.
    private static let newestFirst = [
        BridgeSortCriterion(field: .dateAdded, direction: .descending)
    ]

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
                expecting: .detailOpened(title)
            )
        }
    }

    private func regroup(
        at place: GridWindow.Place,
        open: Bool,
        in size: GridWindowSize
    ) async throws {
        try await GridWindow.open(size) { run in
            try await prepared(run, at: place, open: open)
            var found: [String] = []
            var trace = ""
            for grouped in [true, false].prefix(open ? 1 : 2) {
                let before = try #require(run.recording.passes().last)
                let change = try await run.change(
                    // Headings make the grouped content taller.
                    until: { [content = before.content] pass in
                        abs(pass.content - content) > 1
                    },
                    perform: { try run.press("Group by artist", as: .checkBox) }
                )
                trace += change.trace + " || "
                found += Self.problems(
                    grouped ? "group" : "ungroup",
                    change,
                    before: before
                )
            }
            #expect(
                found.isEmpty,
                "\(place): \(found.count) problems: \(found.prefix(8).joined(separator: " / ")); passes: \(trace)"
            )
        }
    }

    private func resort(
        at place: GridWindow.Place,
        open: Bool,
        in size: GridWindowSize
    ) async throws {
        try await GridWindow.open(size) { run in
            // The list keeps the sort the person picks, and the app saves it
            // in the user defaults of whoever runs the test: leave the sort
            // as it started, whatever the test did.
            run.afterwards {
                run.session.albums.setSortCriteria(Self.newestFirst)
            }
            try await prepared(run, at: place, open: open)
            var found: [String] = []
            var trace = ""
            for step in ["down", "up"].prefix(open ? 1 : 2) {
                let before = try #require(run.recording.passes().last)
                let top = GridMotionChecks.topRow(before)
                var pressed = ""
                let started = CACurrentMediaTime()
                let change: RecordedChange
                do {
                    change = try await run.change(
                        until: { pass in
                            GridMotionChecks.topRow(pass) != top
                        },
                        // The arrow's label names the direction the list
                        // sorts in.
                        perform: {
                            let label =
                                try run.has("Ascending")
                                ? "Ascending" : "Descending"
                            pressed = label
                            try run.press(label)
                        }
                    )
                }
                catch {
                    throw SortDidNotChange(
                        pressed: pressed,
                        top: top.joined(separator: ", "),
                        titles: run.recording.cardRows().first?.map(\.title)
                            ?? [],
                        cause:
                            "\(error); criteria \(run.session.albums.sortCriteria); controls \(((try? AccessibilityTree.read(of: run.window, subject: "the grid's window"))?.nodes ?? []).filter { [$0.title, $0.description].contains { $0?.contains("scend") == true } }.map { "\($0.role) \($0.title ?? "") \($0.description ?? "") at \($0.x),\($0.y) \($0.width)x\($0.height)" })"
                    )
                }
                trace += change.trace + " || "
                found += Self.problems("sort \(step)", change, before: before)
            }
            #expect(
                found.isEmpty,
                "\(place): \(found.count) problems: \(found.prefix(8).joined(separator: " / ")); passes: \(trace)"
            )
        }
    }

    struct SortDidNotChange: Error, CustomStringConvertible {
        let pressed: String
        let top: String
        let titles: [String]
        let cause: String

        var description: String {
            "after pressing \(pressed), the top card stayed \(top), the first row shows \(titles): \(cause)"
        }
    }

    private static func problems(
        _ step: String,
        _ change: RecordedChange,
        before: MotionRecording.Pass
    ) -> [String] {
        let end = change.passes.last
        var found =
            GridMotionChecks.scroll(change.passes)
            + GridMotionChecks.ownRows(change.passes)
        if let end, end.offset > 0.5,
            end.offset < end.content - end.visible.height - 0.5
        {
            // The grid keeps its anchor where it stands on screen: the
            // detail, or the card of an album.
            if before.anchor == "detail" {
                found += GridMotionChecks.keepsDetail(
                    change.passes,
                    before: before
                )
            }
            else if before.anchor.hasPrefix("album "),
                let held = GridMotionChecks.card(
                    ofAlbum: String(before.anchor.dropFirst(6)),
                    in: before
                )
            {
                found += GridMotionChecks.steady(
                    held.key,
                    change.passes,
                    before: before,
                    after: before
                )
            }
        }
        return found.map { "\(step) \($0)" }
    }
}
