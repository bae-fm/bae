import AppKit
import QuartzCore
import Testing

@testable import PlaybackPanes
@testable import ShotsHarness
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport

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

    /// Import's section follows the slide frame by frame, so the test holds
    /// the window's clock and reads the section and the pane's presentation
    /// layer at places along the slide.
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
                try await run.holdingMotion { clock in
                    try run.click(centerOf: queue)
                    try await clock.startMotions()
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
