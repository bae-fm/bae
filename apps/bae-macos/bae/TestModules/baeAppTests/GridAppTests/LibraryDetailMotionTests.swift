import Foundation
import Testing

@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baeWorkBudgets

/// The person opens an album's detail, opens the album beside it in its
/// place, and closes the detail again, in a window of the running app, with
/// events sent to the window, read from the app's own recording of its grid
/// (`MotionRecording`). At each scroll place, for an album in the last row in
/// view and one in the first:
/// - the scroll stays inside the content and no two cards overlap;
/// - as the detail opens, each card below the open card that stays in view
///   shows at more than one place on its way, and the detail's slot shows
///   at more than one height on its way;
/// - as another album opens in its place, every frame shows the detail
///   where it stood;
/// - the open album's card stays between where it stood before the change
///   and where it stands after, on every frame.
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
        "Thirteen points short of the end in the last row",
        arguments: GridWindowSize.allCases
    )
    func thirteenPointsShortOfTheEndInTheLastRow(size: GridWindowSize)
        async throws
    {
        try await run(at: .shortOfEnd, row: .last, in: size)
    }

    /// The click on the open card closes its detail within the close's
    /// view work budget, and the detail's tracks leave.
    @Test(
        "Cards that come into view as a detail closes move from the old rows",
        arguments: GridWindowSize.allCases
    )
    func cardsComingIntoViewMoveFromTheOldRows(size: GridWindowSize)
        async throws
    {
        try await GridWindow.openFake(size, hosting: .library) { run in
            let recording = run.recording
            try await run.scroll(to: .top)
            let cards = try #require(
                recording.cardRows().filter { $0.count >= 2 }.first
            )
            let opened = cards[0].title
            _ = try await run.click(
                card: opened,
                then: .open
            )
            let before = try #require(recording.passes().last)
            let (change, over) = try await run.change(
                counting: .closeAlbumDetailByCard,
                settling: "the detail to close",
                until: { run.showsDetail(of: nil) }
            ) {
                try await run.click(card: opened)
            }
            let after = try #require(change.passes.last)
            let found = GridMotionChecks.arrivalsMove(
                change.samples,
                before: before,
                after: after,
                lifted: true
            )
            #expect(
                found.isEmpty,
                "\(found.count) problems: \(found.prefix(8).joined(separator: " / "))"
            )
            #expect(try !run.lists("\(opened) Track 1"))
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    private enum Row { case first, last }

    private func run(
        at place: GridWindow.Place,
        row: Row,
        in size: GridWindowSize
    ) async throws {
        try await GridWindow.openFake(size, hosting: .library) { run in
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
                then: .open
            )
            var after = try #require(change.passes.last)
            found += Self.common("open", change)
            found += GridMotionChecks.steady(
                key,
                change.samples,
                before: before,
                after: after
            )
            found += GridMotionChecks.onTheirWay(
                change.samples,
                before: before,
                after: after,
                opened: key
            )
            found += GridMotionChecks.grows(change.samples, end: after)

            // Open the album beside it in its place.
            before = try #require(recording.passes().last)
            let besideKey = try #require(recording.key(of: beside, in: before))
            change = try await run.click(
                card: beside,
                then: .open
            )
            after = try #require(change.passes.last)
            found += Self.common("switch", change)
            found += GridMotionChecks.keepsDetail(
                change.samples,
                before: before
            )

            // Close it.
            before = try #require(recording.passes().last)
            change = try await run.click(
                card: beside,
                then: .closed
            )
            after = try #require(change.passes.last)
            found += Self.common("close", change)
            found += GridMotionChecks.steady(
                besideKey,
                change.samples,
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
        _ change: RecordedChange
    ) -> [String] {
        (GridMotionChecks.scroll(change.samples)
            + GridMotionChecks.ownRows(change.samples)
            + GridMotionChecks.stacking(change.samples))
            .map { "\(step) \($0)" }
    }
}
