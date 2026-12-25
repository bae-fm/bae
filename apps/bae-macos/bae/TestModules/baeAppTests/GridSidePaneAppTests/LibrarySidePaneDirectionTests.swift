import BaeKit
import Testing

@testable import MacComponents
@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport

/// The person opens the side pane and closes it in a window that reads from
/// right to left, where the pane is at the left and the grid's columns run
/// from the right.
@MainActor
@Suite("The side pane's opening and closing from right to left")
struct LibrarySidePaneDirectionTests {
    /// Opens and closes the pane with the grid scrolled to `place`, and, with
    /// `detailOpen`, the first album of the top row open. Expects
    /// `problems` to find none in either slide. It takes the grid as it stood
    /// before the pane opened, and whether the slide opens the pane.
    private static func expectSlides(
        at place: GridWindow.Place,
        detailOpen: Bool = false,
        _ problems: (
            _ change: RecordedChange,
            _ slide: GridMotionChecks.PaneSlide,
            _ start: MotionRecording.Pass,
            _ opening: Bool
        ) -> [String]
    ) async throws {
        try await GridWindow.openFake(
            .landscape,
            layoutDirection: .rightToLeft
        ) { run in
            try await run.scroll(to: place)
            if detailOpen {
                let title = try #require(run.recording.cardRows().first?.last)
                    .title
                _ = try await run.click(card: title, then: .open)
            }
            let start = try #require(run.recording.passes().last)
            var found: [String] = []
            for opening in [true, false] {
                let (change, slide) = try await run.recordedPaneSlide(
                    opening: opening
                )
                let step = opening ? "open" : "close"
                found +=
                    (GridMotionChecks.showsSlide(
                        step,
                        change.samples,
                        slide: slide
                    ) + problems(change, slide, start, opening))
                    .map { "\(step) \($0)" }
            }
            #expect(
                found.isEmpty,
                "\(found.count) problems: \(found.prefix(8).joined(separator: " / "))"
            )
        }
    }

    /// The record of `facts` with each card's place counted from the window's
    /// left edge. The grid's checks count from the visible area's left edge,
    /// which moves with this pane, so a grid that jumps as a whole would pass.
    private static func inWindow(_ facts: some GridFacts)
        -> BridgeAlbumGridFrame
    {
        var frame = facts.frame
        frame.cards = frame.cards.mapValues { card in
            var card = card
            card.rect.left += facts.visible.minX
            return card
        }
        return frame
    }

    /// Each card moves in a straight line with the pane, and the close brings
    /// each card back to where it stood.
    private static func jumps(
        _ change: RecordedChange,
        _ slide: GridMotionChecks.PaneSlide,
        _ start: MotionRecording.Pass,
        _ opening: Bool
    ) -> [String] {
        bridgeAlbumGridCardsFollowPath(
            frames: change.samples.map(inWindow),
            before: inWindow(slide.before),
            after: inWindow(slide.after),
            shares: change.samples.map(slide.share(in:))
        )
            + (opening
                ? [] : GridMotionChecks.cardsBack(slide.after, to: start))
    }

    @Test("The heading stays in line with the first column")
    func theHeadingStaysInLineWithTheFirstColumn() async throws {
        // At the top, the newest album is in the first column before and after.
        try await Self.expectSlides(at: .top) { change, slide, _, _ in
            GridMotionChecks.headingFollowsCards(
                change.samples,
                before: slide.before,
                after: slide.after,
                direction: .rightToLeft
            )
        }
    }

    @Test("No card jumps as the pane opens and closes")
    func noCardJumpsAsThePaneOpens() async throws {
        try await Self.expectSlides(at: .middle, Self.jumps)
    }

    @Test("No card jumps as the pane opens and closes with a detail open")
    func noCardJumpsWithADetailOpen() async throws {
        try await Self.expectSlides(at: .middle, detailOpen: true) {
            change,
            slide,
            start,
            opening in
            Self.jumps(change, slide, start, opening)
                + GridMotionChecks.stacking(change.samples)
        }
    }
}
