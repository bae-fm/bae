import Foundation
import Testing

@testable import bae

/// The window's pictures of the grid through a change, read from the colours
/// of the fixture's flat covers, in a window of the running app with events
/// sent to it (`GridMotionChecks`). Next to the rules on the grid's passes,
/// these hold what the person sees:
/// - no picture shows a card blank;
/// - as a detail opens and closes, no picture draws its panel below its
///   slot, over the cards below;
/// - as the side pane opens and closes, each card's cover is as large in the
///   picture as its card's frame.
///
/// Spec, §2.1, *How the album grid moves*: "Every frame draws each card in
/// view at the size and place that frame's layout gives it, never blank."
/// and "Every frame draws the open detail only inside its row."
@MainActor
@Suite("The pictures of the grid through a change")
struct LibraryPixelMotionTests {
    /// Spec: "Every frame draws each card in view at the size and place that
    /// frame's layout gives it, never blank." and "Every frame draws the open
    /// detail only inside its row."
    @Test(
        "A detail opens and closes with no blank card and no panel below its slot",
        arguments: GridWindowSize.allCases
    )
    func detail(size: GridWindowSize) async throws {
        try await GridWindow.open(size) { run in
            let recording = run.recording
            try await run.scroll(to: .middle)
            let covers = try await Self.learnCovers(run)
            let title = try #require(recording.cardRows().first?.first).title
            let opened = try await run.click(
                card: title,
                expecting: UiTestEvent.detailOpened,
                pictures: true
            )
            let rest = try #require(opened.passes.last)
            let slot = try #require(rest.detail)
            let x = Int(slot.maxX) - 70
            var found =
                (GridMotionChecks.coverProblems(
                    opened,
                    covers: covers,
                    titles: run.recorder.titles,
                    sizes: false
                )
                + GridMotionChecks.panelEnds(opened, x: x))
                .map { "open \($0)" }
            let closed = try await run.click(
                card: title,
                expecting: UiTestEvent.detailClosed,
                pictures: true
            )
            found +=
                (GridMotionChecks.coverProblems(
                    closed,
                    covers: covers,
                    titles: run.recorder.titles,
                    sizes: false
                )
                + GridMotionChecks.panelEnds(closed, x: x))
                .map { "close \($0)" }
            #expect(
                found.isEmpty,
                "\(found.count) problems: \(found.prefix(8).joined(separator: " / "))"
            )
        }
    }

    /// Spec: "Every frame draws each card in view at the size and place that
    /// frame's layout gives it, never blank."
    @Test(
        "The side pane opens and closes with each cover as large as its card",
        arguments: GridWindowSize.allCases,
        [
            GridWindow.Place.top, .middle, .end,
        ]
    )
    func sidePane(size: GridWindowSize, place: GridWindow.Place) async throws {
        try await GridWindow.open(size) { run in
            try await run.scroll(to: place)
            let covers = try await Self.learnCovers(run)
            var found: [String] = []
            for opening in [true, false] {
                let change = try await run.toggleSidePane(
                    opening: opening,
                    pictures: true
                )
                found +=
                    GridMotionChecks.coverProblems(
                        change,
                        covers: covers,
                        titles: run.recorder.titles,
                        sizes: true
                    )
                    .map { "\(opening ? "open" : "close") \($0)" }
            }
            #expect(
                found.isEmpty,
                "\(place): \(found.count) problems: \(found.prefix(8).joined(separator: " / "))"
            )
        }
    }

    /// The covers the cards in view show, once the window's last picture
    /// shows each card's cover in its colour.
    private static func learnCovers(_ run: GridWindow) async throws
        -> GridMotionChecks.Covers
    {
        var covers: GridMotionChecks.Covers?
        // A picture older than the last pass can show the cards a few
        // points from where that pass puts them, as the end of the grid's
        // scroll does, and the covers measured in it would be off by that.
        try await run.recording.picturesCatchUp()
        try await Wait.until("every card in view to show its cover") {
            guard let pass = run.recording.passes().last,
                let pixels = run.recording.frames().last?.pixels()
            else { return false }
            covers = GridMotionChecks.covers(
                of: pass,
                titles: run.recorder.titles,
                in: pixels
            )
            return covers != nil
        }
        return try #require(covers)
    }
}
