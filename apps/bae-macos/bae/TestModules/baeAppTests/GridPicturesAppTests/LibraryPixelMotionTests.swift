import Foundation
import QuartzCore
import Testing

@testable import MacComponents
@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport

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
        try await GridWindow.openFake(size, pictures: true) { run in
            let recording = run.recording
            try await run.scroll(to: .middle)
            try await Self.waitForCovers(run)
            let title = try #require(recording.cardRows().first?.first).title
            let opened = try await run.click(
                card: title,
                then: .open,
                pictures: true
            )
            let rest = try #require(opened.passes.last)
            let slot = try #require(rest.detail)
            let x = Int(slot.maxX) - 70
            var found =
                (GridMotionChecks.coverProblems(
                    opened,
                    titles: run.recorder.titles,
                    sizes: false
                )
                + GridMotionChecks.panelEnds(opened, x: x)
                + GridMotionChecks.panelCorners(opened, x: x)
                + GridMotionChecks.contentLaysOutOnce(opened))
                .map { "open \($0)" }
            let closed = try await run.click(
                card: title,
                then: .closed,
                pictures: true
            )
            found +=
                (GridMotionChecks.coverProblems(
                    closed,
                    titles: run.recorder.titles,
                    sizes: false
                )
                + GridMotionChecks.panelEnds(closed, x: x)
                + GridMotionChecks.panelCorners(closed, x: x)
                + GridMotionChecks.contentLaysOutOnce(closed))
                .map { "close \($0)" }
            #expect(
                found.isEmpty,
                "\(found.count) problems: \(found.prefix(8).joined(separator: " / "))"
            )
        }
    }

    /// Spec: "A detail's panel and its shadow appear in the same frame."
    @Test("Scrolling back to an open detail never shows its shadow alone")
    func shadowComesWithThePanel() async throws {
        try await GridWindow.openFake(.landscape, pictures: true) { run in
            let recording = run.recording
            try await run.scroll(to: .middle)
            let title = try #require(recording.cardRows().first?.first).title
            let opened = try await run.click(
                card: title,
                then: .open,
                pictures: true
            )
            let rest = try #require(opened.passes.last)
            let slot = try #require(rest.detail)
            // A point of the panel clear of its contents.
            let x = Int(slot.maxX) - 70
            let y = Int(slot.minY) + 150
            let panel = try #require(recording.frames().last?.pixels())
                .colour(x: x, y: y)

            try await run.scroll(by: -rest.offset)
            try await recording.picturesCatchUp()
            let away = try #require(recording.passes().last)
            #expect(away.detail == nil, "the scroll away kept the detail")

            let time = CACurrentMediaTime()
            try await run.scroll(by: rest.offset)
            try await Wait.until("the panel to show again") {
                // A picture taken since the scroll back began.
                guard let last = recording.frames().last, last.time >= time,
                    let pixels = last.pixels()
                else { return false }
                return MotionRecording.Pixels.similar(
                    pixels.colour(x: x, y: y),
                    panel
                )
            }
            let found = GridMotionChecks.loneShadow(
                recording.frames().filter { $0.time >= time },
                x: x,
                slot: slot,
                visible: rest.visible
            )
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
        try await GridWindow.openFake(size, pictures: true) { run in
            try await run.scroll(to: place)
            try await Self.waitForCovers(run)
            var found: [String] = []
            for opening in [true, false] {
                let change = try await run.toggleSidePane(
                    opening: opening,
                    pictures: true
                )
                found +=
                    GridMotionChecks.coverProblems(
                        change,
                        titles: run.recorder.titles,
                        sizes: true
                    )
                    .map { "\(opening ? "open" : "close") \($0)" }
            }
            #expect(
                found.isEmpty,
                "\(place): \(found.count) problems: \(found.prefix(12).joined(separator: " / "))"
            )
        }
    }

    /// Waits until the window's last picture shows each card's cover in its
    /// colour.
    private static func waitForCovers(_ run: GridWindow) async throws {
        // A picture older than the last pass can show the cards a few
        // points from where that pass puts them, as the end of the grid's
        // scroll does.
        try await run.recording.picturesCatchUp()
        try await run.settled()
        // A picture follows the app's last frame, so the wait reads each
        // new one as it comes.
        try await Wait.until("the cards in view to show their covers") {
            guard let pass = run.recording.passes().last,
                let pixels = run.recording.frames().last?.pixels()
            else { return false }
            return GridMotionChecks.showsCovers(
                of: pass,
                titles: run.recorder.titles,
                in: pixels
            )
        }
    }
}
