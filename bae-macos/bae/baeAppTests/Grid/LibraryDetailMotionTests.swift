import Foundation
import Testing

@testable import bae

/// The person opens an album's detail, opens the album beside it in its
/// place, and closes the detail again, in a window of the running app, with
/// events sent to the window, read from the app's own recording of its grid
/// (`MotionRecording`). At each scroll place, for an album in the last row in
/// view and one in the first:
/// - the scroll stays inside the content and no two cards overlap;
/// - as the detail opens, each card below the open card that stays in view
///   shows on more than one pass on its way, and the detail's slot grows on
///   more than one pass;
/// - as another album opens in its place, every pass shows the detail where
///   it stood;
/// - the open album's card stays between where it stood before the change
///   and where it stands after, on every pass.
///
/// Spec, §2.1, *How the album grid moves*: "When the person opens or closes
/// an album's detail, the grid keeps that album's card where it stands on
/// screen, and the rows below the card move with the detail.", "The detail
/// opens once it has read what it shows, and shows as much of itself as its
/// row has opened on the detail's spring." and "When the new album's card is
/// in the old detail's row, the detail's slot stays and shows the new album,
/// and its height moves on the spring."
@MainActor
@Suite("A detail opens, switches and closes")
struct LibraryDetailMotionTests {
    @Test(
        "From the top of the list in the last row",
        arguments: GridWindowSize.allCases
    )
    func fromTheTopOfTheListInTheLastRow(size: GridWindowSize) async throws {
        try await run(at: .top, row: .last, in: size)
    }

    @Test(
        "From the top of the list in the first row",
        arguments: GridWindowSize.allCases
    )
    func fromTheTopOfTheListInTheFirstRow(size: GridWindowSize) async throws {
        try await run(at: .top, row: .first, in: size)
    }

    @Test("From the middle in the last row", arguments: GridWindowSize.allCases)
    func fromTheMiddleInTheLastRow(size: GridWindowSize) async throws {
        try await run(at: .middle, row: .last, in: size)
    }

    @Test(
        "From the middle in the first row",
        arguments: GridWindowSize.allCases
    )
    func fromTheMiddleInTheFirstRow(size: GridWindowSize) async throws {
        try await run(at: .middle, row: .first, in: size)
    }

    @Test("From the end in the last row", arguments: GridWindowSize.allCases)
    func fromTheEndInTheLastRow(size: GridWindowSize) async throws {
        try await run(at: .end, row: .last, in: size)
    }

    @Test("From the end in the first row", arguments: GridWindowSize.allCases)
    func fromTheEndInTheFirstRow(size: GridWindowSize) async throws {
        try await run(at: .end, row: .first, in: size)
    }

    @Test(
        "Cards that come into view as a detail closes move from the old rows",
        arguments: GridWindowSize.allCases
    )
    func cardsComingIntoViewMoveFromTheOldRows(size: GridWindowSize)
        async throws
    {
        try await GridWindow.open(size) { run in
            let recording = run.recording
            try await run.scroll(to: .top)
            let cards = try #require(
                recording.cardRows().filter { $0.count >= 2 }.first
            )
            let opened = cards[0].title
            _ = try await run.click(
                card: opened,
                expecting: UiTestEvent.detailOpened
            )
            let before = try #require(recording.passes().last)
            let change = try await run.click(
                card: opened,
                expecting: UiTestEvent.detailClosed
            )
            let after = try #require(change.passes.last)
            let found = GridMotionChecks.arrivalsMove(
                change.passes,
                before: before,
                after: after,
                lifted: true
            )
            #expect(
                found.isEmpty,
                "\(found.count) problems: \(found.prefix(8).joined(separator: " / "))"
            )
        }
    }

    private enum Row { case first, last }

    private func run(
        at place: GridWindow.Place,
        row: Row,
        in size: GridWindowSize
    ) async throws {
        try await GridWindow.open(size) { run in
            let recording = run.recording
            try await run.scroll(to: place)
            // A row with a card beside the opened one: the last row of the
            // list can hold one card.
            let rows = recording.cardRows().filter { $0.count >= 2 }
            let cards = try #require(row == .first ? rows.first : rows.last)
            let opened = cards[0].title
            let beside = cards[1].title
            var found: [String] = []

            // Open.
            var before = try #require(recording.passes().last)
            let key = try #require(recording.key(of: opened, in: before))
            var change = try await run.click(
                card: opened,
                expecting: UiTestEvent.detailOpened
            )
            var after = try #require(change.passes.last)
            found += Self.common("open", change, before: before, after: after)
            found += GridMotionChecks.steady(
                key,
                change.passes,
                before: before,
                after: after
            )
            found += GridMotionChecks.onTheirWay(
                change.passes,
                before: before,
                after: after,
                opened: key
            )
            found += GridMotionChecks.grows(change.passes, end: after)

            // Open the album beside it in its place.
            before = try #require(recording.passes().last)
            let besideKey = try #require(recording.key(of: beside, in: before))
            change = try await run.click(
                card: beside,
                expecting: UiTestEvent.detailSwitched
            )
            after = try #require(change.passes.last)
            found += Self.common("switch", change, before: before, after: after)
            found += GridMotionChecks.keepsDetail(change.passes, before: before)

            // Close it.
            before = try #require(recording.passes().last)
            change = try await run.click(
                card: beside,
                expecting: UiTestEvent.detailClosed
            )
            after = try #require(change.passes.last)
            found += Self.common("close", change, before: before, after: after)
            found += GridMotionChecks.steady(
                besideKey,
                change.passes,
                before: before,
                after: after
            )
            #expect(
                found.isEmpty,
                "\(place) \(row): \(found.count) problems: \(found.prefix(8).joined(separator: " / "))"
            )
        }
    }

    private static func common(
        _ step: String,
        _ change: RecordedChange,
        before: MotionRecording.Pass,
        after: MotionRecording.Pass
    ) -> [String] {
        (GridMotionChecks.scroll(change.passes)
            + GridMotionChecks.ownRows(change.passes)
            + GridMotionChecks.stacking(change.passes))
            .map { "\(step) \($0)" }
    }
}
