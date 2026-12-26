import BaeKit
import FakeCore
import Foundation
import Testing

@testable import BaeKitViews
@testable import MacComponents
@testable import PlaybackPanes
@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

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
/// - with no detail open, each picture draws each card's cover as large as
///   its card's frame;
/// - the pane closing brings every card back to where it stood.
///
/// Spec, §2.1, *How the album grid moves*: "Every card moves and resizes to
/// its final place on the pane's own animation, and the album the person last
/// scrolled to the top keeps its place on screen, so that after the pane opens
/// and closes, the grid shows the same albums in the same places as before.",
/// "While the pane moves, the library's heading above the grid keeps its
/// left edge in line with the cards of the first column on every frame." and
/// "Every frame draws each card in view at the size and place that frame's
/// layout gives it, never blank."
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

    /// Spec, §2.1, *How the album grid moves*: "The grid's work for a frame,
    /// a change or a scroll reads only the rows near the view, at any number
    /// of albums." The wheel turns most of the way down the list while the
    /// pane moves, so no request may cover the rows from where the cards
    /// stood to where the view now is.
    @Test("A far scroll during the motion asks for rows near the view")
    func aFarScrollDuringTheMotionAsksForRowsNearTheView() async throws {
        let albums = (0..<400)
            .map {
                FakeAlbumPage.album(number: $0, tracks: 1, hasCover: false)
            }
        try await GridWindow.openFake(
            .landscape,
            handle: FakeAppHandle(
                albumRows: albums.map(\.appearance),
                albumPages: albums,
                pagesAlbumGrid: true
            )
        ) { run in
            let farDown = Set(
                albums.dropFirst(200).map(\.appearance.album.title)
            )
            let queue = try run.control("Queue")
            run.window.layoutIfNeeded()
            var mark = 0
            try await run.holdingMotion { clock in
                try run.click(centerOf: queue)
                try await clock.startMotions()
                try await Wait.until("the pane's slide to begin") {
                    run.recording.passes().last?.motion == true
                }
                // The pane mounts its content a frame after its slide
                // starts, which the grid's pass does not wait for. That
                // mount is the opening's work, so the count starts after it.
                try await Wait.until("the pane's content to mount") {
                    run.recorder.paneSteps.last == .contentMounted
                }
                let pass = try #require(run.recording.passes().last)
                mark = run.calls("listView.setVisible").count
                run.viewWork.startInteraction()
                try await run.scrollWheel(
                    by: (pass.content - pass.visible.height) * 0.7
                )
                #expect(run.recording.passes().last?.motion == true)
                try await Wait.until("core to hear of rows far down") {
                    try Self.askedRows(run, after: mark)
                        .contains { $0.upperBound >= 200 }
                }
            }
            // A placeholder is no card, so the rows far down have arrived.
            try await run.settled("the grid to show the albums far down") {
                let shown = run.recording.cardRows().joined()
                return !shown.isEmpty
                    && shown.allSatisfy { farDown.contains($0.title) }
            }
            WorkBudgets.expectWithin(
                .scrollAlbumGridFarAsSidePaneOpens,
                counter: run.viewWork
            )
            let wide = try Self.askedRows(run, after: mark)
                .filter { $0.count > 100 }
            #expect(wide.isEmpty, "the grid asked for rows \(wide)")
        }
    }

    /// The rows the grid asked core for after its first `mark` requests.
    private static func askedRows(_ run: GridWindow, after mark: Int) throws
        -> [ClosedRange<Int>]
    {
        try run.calls("listView.setVisible").dropFirst(mark)
            .map { arguments in
                let rows = try #require(
                    BridgeRowsOnScreen(recorded: arguments),
                    "\(arguments)"
                )
                return Int(rows.first)...Int(rows.last)
            }
    }

    /// Cards built after the detail, which the document first stacks over
    /// it, cross its row as the pane closes. Spec: "Cards and artist headings
    /// draw over each other as they slide, and under the open detail's panel
    /// and its shadow."
    @Test("Cards built after the detail cross under its panel")
    func cardsBuiltAfterTheDetail() async throws {
        // In the narrow window no cover crosses the panel's row here.
        try await GridWindow.openFake(.landscape, pictures: true) { run in
            let recording = run.recording
            try await run.scroll(to: .middle)
            let title = try #require(recording.cardRows().first?.first).title
            _ = try await run.click(
                card: title,
                then: .open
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
            var found = over + GridMotionChecks.stacking(change.samples)
            // The change crosses covers under the panel, and each picture
            // that shows such a crossing shows the panel over them.
            if GridMotionChecks.coversCrossingPanel(change) == 0 {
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
                        in: pass,
                        titles: run.recorder.titles
                    ),
                    "the grid drew no known title for \(key)"
                )
                return (middle, colour)
            }
        try await run.settled("each card in view to show its cover") {
            guard let frame = run.recording.frames().last else {
                return false
            }
            let pixels = try frame.pixels()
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
        try await GridWindow.openFake(size, pictures: true) { run in
            let recording = run.recording
            let measuresCovers = open == .none
            if measuresCovers {
                try run.hideOverlayScrollerForCoverMeasurements()
            }
            try await run.scroll(to: place)
            if open != .none {
                let cards = recording.cardRows()
                let title = try #require(
                    (open == .last ? cards.last?.last : cards.first?.first)
                )
                .title
                _ = try await run.click(
                    card: title,
                    then: .open
                )
            }
            // With no detail open, the pictures also measure each cover's
            // size, from a picture that shows every cover in view.
            if measuresCovers { try await run.waitForCovers() }
            let start = try #require(recording.passes().last)
            var found: [String] = []
            // The pane opens and closes once: a picture that shows a card
            // blank is rare.
            for opening in [true, false] {
                found += try await Self.toggle(
                    run,
                    opening: opening,
                    start: start,
                    measuresCovers: measuresCovers
                )
            }
            #expect(
                found.isEmpty,
                "\(place): \(found.count) problems: \(found.prefix(8).joined(separator: " / "))"
            )
        }
    }

    /// Opens or closes the side pane, and returns what the checks find in the
    /// change. `start` is the grid before the pane opened, which the close
    /// brings back.
    private static func toggle(
        _ run: GridWindow,
        opening: Bool,
        start: MotionRecording.Pass,
        measuresCovers: Bool
    ) async throws -> [String] {
        let step = opening ? "open" : "close"
        let (change, slide) = try await run.recordedPaneSlide(
            opening: opening,
            pictures: true
        )
        let before = slide.before
        let after = slide.after
        let found =
            bridgeAlbumGridScrollInsideContent(frames: change.samples.frames)
            + GridMotionChecks.stacking(change.samples)
            + bridgeAlbumGridCardsFollowPath(
                frames: change.samples.frames,
                before: before.frame,
                after: after.frame,
                shares: change.samples.map(slide.share(in:))
            )
            + GridMotionChecks.showsSlide(step, change.samples, slide: slide)
            + GridMotionChecks.headingFollowsCards(
                change.samples,
                before: before,
                after: after,
                direction: .leftToRight
            )
            + GridMotionChecks.blankCards(change)
            + (measuresCovers
                ? GridMotionChecks.coverProblems(
                    change,
                    titles: run.recorder.titles,
                    sizes: true
                ) : [])
            + (opening ? [] : GridMotionChecks.cardsBack(after, to: start))
        return found.map { "\(step) \($0)" }
    }
}
