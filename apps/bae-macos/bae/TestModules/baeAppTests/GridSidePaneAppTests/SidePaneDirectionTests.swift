import AppKit
import QuartzCore
import Testing

@testable import PlaybackPanes
@testable import ShotsHarness
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baeWorkBudgets

/// The person toggles the side pane in a window that reads from right to
/// left: the pane is at the window's left and slides in from there, and the
/// section keeps the window's right edge.
@MainActor
@Suite("The side pane from right to left")
struct SidePaneDirectionTests {
    private static func layout(of run: GridWindow) throws
        -> MacMainWindowLayoutView
    {
        try #require(
            run.window.contentView?
                .firstDescendant(ofType: MacMainWindowLayoutView.self)
        )
    }

    @Test("The pane opens and closes at the window's left")
    func thePaneIsAtTheLeft() async throws {
        try await GridWindow.openFake(
            .landscape,
            layoutDirection: .rightToLeft
        ) { run in
            let layout = try Self.layout(of: run)
            let paneWidth = MacSidePaneLayout.width
            let width = layout.bounds.width
            @MainActor
            func pane() -> CGRect {
                layout.convert(layout.sidePane.frame, to: nil)
            }
            @MainActor
            func section() -> CGRect {
                layout.convert(layout.content.frame, to: nil)
            }
            #expect(pane().maxX == 0, "the closed pane is at \(pane())")

            _ = try await run.toggleSidePane(opening: true)
            #expect(pane().minX == 0, "the open pane is at \(pane())")
            #expect(pane().width == paneWidth)
            #expect(section().minX == paneWidth)
            #expect(section().maxX == width)

            _ = try await run.toggleSidePane(opening: false)
            #expect(pane().maxX == 0, "the closed pane is at \(pane())")
            #expect(section().minX == 0)
            #expect(section().maxX == width)
        }
    }

    /// Import's section follows the slide frame by frame: each tick of the
    /// window's display link lays it out beside where the pane's presentation
    /// layer then stands. The test keeps the window's clock stopped and moves
    /// it along the slide, so that it reads the pane's layer at the moment the
    /// tick did, however long the Mac takes between the two. Core Animation
    /// reports no motion started on a stopped clock, and the test needs no
    /// report: the presentation layer follows the committed spring.
    @Test("Import keeps the window's right edge while the pane slides")
    func importKeepsTheRightEdgeWhileThePaneSlides() async throws {
        try await GridWindow.openFake(
            .landscape,
            layoutDirection: .rightToLeft
        ) { run in
            try await run.showImport()
            let layout = try Self.layout(of: run)
            let width = layout.bounds.width
            let paneLayer = try #require(layout.sidePane.layer)
            for opening in [true, false] {
                let queue = try run.control("Queue")
                run.window.layoutIfNeeded()
                var partway = 0
                try await run.window.holdingMotion { clock in
                    try run.click(centerOf: queue)
                    // The display link ticks from the layout that starts the
                    // slide, so these ticks follow the commit of the pane's
                    // spring.
                    try await Self.waitForTicks(of: run)
                    for _ in 1...8 {
                        clock.advance(by: 0.05)
                        try await Self.waitForTicks(of: run)
                        let section = layout.content.frame
                        let pane = try #require(paneLayer.presentation()).frame
                        #expect(section.maxX == width)
                        #expect(
                            abs(section.minX - max(0, pane.maxX)) < 1,
                            "the section is at \(section), the pane at \(pane)"
                        )
                        if pane.maxX > 1,
                            pane.maxX < MacSidePaneLayout.width - 1
                        {
                            partway += 1
                        }
                    }
                }
                #expect(
                    partway > 0,
                    "no frame read the \(opening ? "opening" : "closing") pane partway"
                )
                try await run.settled("the side pane to come to rest")
            }
        }
    }

    /// The pane takes the left of the window, where the row's last card is.
    @Test("A card the pane has yet to cover takes a click in Hebrew")
    func aCardThePaneHasYetToCoverTakesAClickInHebrew() async throws {
        try await GridWindow.openFake(
            .landscape,
            layoutDirection: .rightToLeft
        ) { run in
            let card = try #require(
                run.recording.cardRows().first?
                    .min { $0.frame.minX < $1.frame.minX }
            )
            let place = CGPoint(x: card.frame.midX, y: card.frame.midY)
            #expect(place.x < MacSidePaneLayout.width)
            let id = try run.albumId(of: card.title)
            let queue = try run.control("Queue")
            run.window.layoutIfNeeded()
            try await run.window.holdingMotion { clock in
                try run.click(centerOf: queue)
                try await clock.startMotions()
                try await Wait.until("the pane's slide to begin") {
                    run.recording.passes().last?.motion == true
                }
                run.viewWork.startInteraction()
                try run.click(at: place)
            }
            try await run.settled("the card's detail to open") {
                run.showsDetail(of: id)
            }
            WorkBudgets.expectWithin(
                .albumDetail(.openAlbumDetail),
                counter: run.viewWork
            )
            #expect(run.calls("albumHead.setId").last == id)
        }
    }

    /// Waits for two more ticks of the window's display link, so that one
    /// whole tick has laid the section out since the call.
    private static func waitForTicks(of run: GridWindow) async throws {
        let target = run.recording.ticks().count + 2
        try await Wait.untilIdle(
            before: .now.advanced(by: .seconds(5)),
            file: #filePath,
            line: #line
        ) {
            run.recording.ticks().count >= target
        }
    }
}
