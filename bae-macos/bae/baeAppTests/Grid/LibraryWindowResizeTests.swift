import AppKit
import Testing

@testable import bae

/// The person drags the window's side edge across a column count, then its
/// bottom edge, in a window of the running app. The window's AppKit layout sets the section's frame, and
/// the album grid reads its own width in its own layout pass, as it does while
/// the side pane moves: no step of the drag reaches SwiftUI. The main window
/// gives its hosting views no new roots, and the grid's SwiftUI view gives its
/// AppKit view no new input, through the drags and the column change they
/// start, and no album card draws its body again: no card takes a width, and
/// no list takes a height.
@MainActor
@Suite("A live resize of the window")
struct LibraryWindowResizeTests {
    @Test(
        "Resizing across a column change and in height reaches no SwiftUI view"
    )
    func resizeReachesNoSwiftUI() async throws {
        try await GridWindow.open(.landscape) { run in
            let before = try #require(run.recording.passes().last)
            let columns = GridMotionChecks.topRow(before).count
            let recorder = run.recorder
            let roots = recorder.count(of: .windowRoots)
            let inputs = recorder.count(of: .gridInput)
            let cards = recorder.count(of: .cardBody)
            let start = run.window.frame
            let change = try await run.change(
                until: { GridMotionChecks.topRow($0).count != columns }
            ) {
                // A drag of the window's side edge, then of its bottom edge:
                // steps of ten points, each laid out and drawn as the window
                // server gives it.
                let width = start.width - 300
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
                for step in 1...10 {
                    let height = start.height - CGFloat(10 * step)
                    run.window.setFrame(
                        CGRect(
                            x: start.minX,
                            y: start.maxY - height,
                            width: width,
                            height: height
                        ),
                        display: true
                    )
                }
            }
            #expect(
                change.passes.count >= 40,
                "the grid laid out \(change.passes.count) passes for 40 steps"
            )
            #expect(
                recorder.count(of: .windowRoots) == roots,
                "the window gave its hosting views new roots \(recorder.count(of: .windowRoots) - roots) times"
            )
            #expect(
                recorder.count(of: .gridInput) == inputs,
                "the grid's SwiftUI view gave new input \(recorder.count(of: .gridInput) - inputs) times"
            )
            #expect(
                recorder.count(of: .cardBody) == cards,
                "album cards drew their bodies again \(recorder.count(of: .cardBody) - cards) times"
            )
        }
    }
}
