import AppKit
import Testing

@testable import bae

/// The person drags the window's edge across a column count, in a window of
/// the running app. The window's AppKit layout sets the section's frame, and
/// the album grid reads its own width in its own layout pass, as it does while
/// the side pane moves: no step of the drag reaches SwiftUI. The main window
/// gives its hosting views no new roots, and the grid's SwiftUI view gives its
/// AppKit view no new input, through the drag and the column change it starts.
@MainActor
@Suite("A live resize of the window")
struct LibraryWindowResizeTests {
    @Test("Resizing across a column change reaches no SwiftUI view")
    func resizeReachesNoSwiftUI() async throws {
        try await GridWindow.open(.landscape) { run in
            let before = try #require(run.recording.passes().last)
            let columns = GridMotionChecks.topRow(before).count
            let recorder = run.recorder
            let roots = recorder.count(of: .windowRoots)
            let inputs = recorder.count(of: .gridInput)
            let start = run.window.frame
            let change = try await run.change(
                until: { GridMotionChecks.topRow($0).count != columns }
            ) {
                // A drag of the window's edge: thirty steps of ten points,
                // each laid out and drawn as the window server gives it.
                for step in 1...30 {
                    run.window.setFrame(
                        CGRect(
                            x: start.minX,
                            y: start.minY,
                            width: start.width - CGFloat(10 * step),
                            height: start.height
                        ),
                        display: true
                    )
                }
            }
            #expect(
                change.passes.count >= 30,
                "the grid laid out \(change.passes.count) passes for 30 steps"
            )
            #expect(
                recorder.count(of: .windowRoots) == roots,
                "the window gave its hosting views new roots \(recorder.count(of: .windowRoots) - roots) times"
            )
            #expect(
                recorder.count(of: .gridInput) == inputs,
                "the grid's SwiftUI view gave new input \(recorder.count(of: .gridInput) - inputs) times"
            )
        }
    }
}
