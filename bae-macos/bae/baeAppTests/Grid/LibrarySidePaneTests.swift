import Foundation
import Testing

@testable import bae

/// The person opens the side pane and closes it, in a window of the running
/// app, with events sent to the window, read from the app's own recording of
/// its grid (`MotionRecording`). At each scroll place, with an album's detail
/// open and without:
/// - the scroll stays inside the content;
/// - every card moves and resizes from its place before the toggle to its
///   place after it in a straight line, as far along as the pane has come
///   on every frame, with no jump;
/// - the heading's left edge stands where the cards' does on every frame;
/// - no picture of the window shows a card blank;
/// - the pane closing brings every card back to where it stood.
///
/// Spec, §2.1, *How the album grid moves*: "Every card moves and resizes to
/// its final place on the pane's own animation, and the album the person last
/// scrolled to the top keeps its place on screen, so that after the pane opens
/// and closes, the grid shows the same albums in the same places as before."
/// and "While the pane moves, the library's heading above the grid keeps its
/// left edge in line with the cards of the first column on every frame."
@MainActor
@Suite("The side pane's opening and closing")
struct LibrarySidePaneTests {
    @Test("At the top", arguments: GridWindowSize.allCases)
    func atTheTop(size: GridWindowSize) async throws {
        try await run(at: .top, open: .none, in: size)
    }

    @Test("In the middle", arguments: GridWindowSize.allCases)
    func inTheMiddle(size: GridWindowSize) async throws {
        try await run(at: .middle, open: .none, in: size)
    }

    @Test("At the end", arguments: GridWindowSize.allCases)
    func atTheEnd(size: GridWindowSize) async throws {
        try await run(at: .end, open: .none, in: size)
    }

    @Test(
        "In the middle with a detail open",
        arguments: GridWindowSize.allCases
    )
    func inTheMiddleWithADetailOpen(size: GridWindowSize) async throws {
        try await run(at: .middle, open: .first, in: size)
    }

    @Test(
        "At the end with the last album open",
        arguments: GridWindowSize.allCases
    )
    func atTheEndWithTheLastAlbumOpen(size: GridWindowSize) async throws {
        try await run(at: .end, open: .last, in: size)
    }

    /// Cards built after the detail, which the document first stacks over
    /// it, cross its row as the pane closes. Spec: "Cards and artist headings
    /// draw over each other as they slide, and under the open detail's panel
    /// and its shadow."
    @Test("Cards built after the detail cross under its panel")
    func cardsBuiltAfterTheDetail() async throws {
        // In the narrow window no cover crosses the panel's row here.
        try await GridWindow.open(.landscape) { run in
            let recording = run.recording
            try await run.scroll(to: .middle)
            let title = try #require(recording.cardRows().first?.first).title
            _ = try await run.click(
                card: title,
                expecting: UiTestEvent.detailOpened
            )
            _ = try await run.toggleSidePane(opening: true)
            // The scroll away drops the detail and the cards around it, and
            // the scroll back builds them again, the cards below the detail
            // after it.
            let offset = try #require(recording.passes().last).offset
            try await run.scroll(by: -offset)
            try await run.scroll(by: offset)
            try await Self.waitForCoversBesideTheDetail(run)
            let change = try await run.toggleSidePane(
                opening: false,
                pictures: true
            )
            let over = GridMotionChecks.panelOverCards(
                change,
                titles: run.recorder.titles
            )
            var found =
                over.problems + GridMotionChecks.stacking(change.samples)
            // The change crosses covers under the panel, and each picture
            // that shows such a crossing shows the panel over them.
            let crossing = GridMotionChecks.coversCrossingPanel(change)
            print(
                "OVERLAPS: \(crossing) covers cross under the panel, \(over.pictured) overlaps in the samples the pictures show"
            )
            if crossing == 0 {
                found.append("no cover crosses under the panel")
            }
            #expect(
                found.isEmpty,
                "\(found.count) problems: \(found.prefix(8).joined(separator: " / "))"
            )
        }
    }

    /// Waits until the window's last picture shows the cover of each card
    /// whose cover's middle is in view. The open detail can leave no card
    /// wholly in view.
    private static func waitForCoversBesideTheDetail(_ run: GridWindow)
        async throws
    {
        try await run.recording.picturesCatchUp()
        let pass = try #require(run.recording.passes().last)
        let covers = try GridMotionChecks.cards(pass)
            .compactMap { key, card -> (CGPoint, [UInt8])? in
                let cover = GridMotionChecks.coverRect(in: card)
                let middle = CGPoint(x: cover.midX, y: cover.midY)
                guard pass.visible.contains(middle) else { return nil }
                let colour = try #require(
                    GridMotionChecks.coverColour(
                        of: key,
                        titles: run.recorder.titles
                    ),
                    "the grid drew no known title for \(key)"
                )
                return (middle, colour)
            }
        try await Wait.until("each card in view to show its cover") {
            guard let pixels = run.recording.frames().last?.pixels() else {
                return false
            }
            return covers.allSatisfy { middle, colour in
                MotionRecording.Pixels.similar(
                    pixels.colour(x: Int(middle.x), y: Int(middle.y)),
                    colour
                )
            }
        }
    }

    /// The album whose detail is open when the pane toggles.
    private enum Opened {
        case none
        /// The first card of the first row in view.
        case first
        /// The last card of the last row in view.
        case last
    }

    private func run(
        at place: GridWindow.Place,
        open: Opened,
        in size: GridWindowSize
    ) async throws {
        try await GridWindow.open(size) { run in
            let recording = run.recording
            try await run.scroll(to: place)
            if open != .none {
                let cards = recording.cardRows()
                let title = try #require(
                    (open == .last ? cards.last?.last : cards.first?.first)
                )
                .title
                _ = try await run.click(
                    card: title,
                    expecting: UiTestEvent.detailOpened
                )
            }
            let start = try #require(recording.passes().last)
            var found: [String] = []
            // The pane opens and closes once: a picture that shows a card
            // blank is rare.
            for opening in [true, false] {
                let step = opening ? "open" : "close"
                let before = try #require(recording.passes().last)
                let change = try await run.toggleSidePane(
                    opening: opening,
                    pictures: true
                )
                let after = try #require(change.passes.last)
                found +=
                    (GridMotionChecks.scroll(change.samples)
                    + GridMotionChecks.stacking(change.samples)
                    + GridMotionChecks.followsPane(
                        change.samples,
                        before: before,
                        after: after
                    )
                    + GridMotionChecks.headingFollowsCards(
                        change.samples,
                        before: before,
                        after: after
                    )
                    + GridMotionChecks.blankCards(change)
                    + (opening
                        ? [] : GridMotionChecks.cardsBack(after, to: start)))
                    .map { "\(step) \($0)" }
            }
            #expect(
                found.isEmpty,
                "\(place): \(found.count) problems: \(found.prefix(8).joined(separator: " / "))"
            )
        }
    }
}
