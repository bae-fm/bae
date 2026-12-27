import AppKit
import FakeCore
import PlaybackPanes
import Testing

@testable import BaeKitViews
@testable import ShotsHarness
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baeWorkBudgets

/// Spec, §7.6: VoiceOver reads the main window's parts in the order title bar,
/// section, side pane, playback bar.
@MainActor
@Suite("The main window for a screen reader", .serialized)
struct MainWindowAccessibilityTests {
    private enum Part: String {
        case titleBar, section, sidePane, playbackBar
    }

    @Test("A screen reader reads the window's parts in order")
    func aScreenReaderReadsThePartsInOrder() async throws {
        try await GridWindow.openFake(.landscape) { run in
            run.app.handle.deliverQueueStatus(.fake())
            try await run.settled()
            #expect(
                try Self.order(run) == [.titleBar, .section, .playbackBar]
            )

            try await run.withKeyFocus {
                let queue = try run.middle(of: "Queue")
                try await run.checkBudget(.queueAndPlaylists(.openQueuePane)) {
                    try run.click(at: queue)
                }
                #expect(
                    try Self.order(run)
                        == [.titleBar, .section, .sidePane, .playbackBar]
                )

                try await run.checkBudget(.queueAndPlaylists(.closeQueuePane)) {
                    try run.click(at: queue)
                }
                #expect(
                    try Self.order(run) == [.titleBar, .section, .playbackBar]
                )
            }
        }
    }

    /// The window's parts in the order a screen reader reaches their named
    /// elements, each part once for each run of its elements.
    private static func order(_ run: GridWindow) throws -> [Part] {
        let layout = try #require(
            run.window.contentView?
                .firstDescendant(ofType: MacMainWindowLayoutView.self)
        )
        // The section's frame, from the window's top left.
        let middle = layout.content.convert(layout.content.bounds, to: nil)
        let top = run.window.frame.height - middle.maxY
        let bottom = run.window.frame.height - middle.minY
        let paneStart = run.window.frame.width - MacSidePaneLayout.width
        var parts: [Part] = []
        for node in try run.nodes() where !run.names(node).isEmpty {
            let frame = run.frame(of: node)
            let part: Part =
                if frame.midY < top {
                    .titleBar
                }
                // The grid lists the cards scrolled below the window too.
                else if frame.midY >= bottom,
                    frame.midY < run.window.frame.height
                {
                    .playbackBar
                }
                else if run.target.uiStore.showSidePane,
                    frame.midX >= paneStart
                {
                    .sidePane
                }
                else {
                    .section
                }
            if parts.last != part { parts.append(part) }
        }
        return parts
    }
}
