import QuartzCore
import Testing

@testable import MacComponents
@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport

/// What the wait for a sample of a held close says when it runs out, in a
/// window of the running app.
@MainActor
@Suite("A held close with no sample")
struct GridSampleWaitTests {
    @Test("A wait for a held close's sample that runs out says why none came")
    func overdueWaitSaysWhy() async throws {
        try await GridWindow.openFake(.landscape, hosting: .library) { run in
            let card = try #require(run.recording.cardRows().first?.first)
            _ = try await run.click(card: card.title, then: .open)
            try await run.holdingMotion { _ in
                try await run.click(card: card.title)
                try await Wait.until("the detail to start closing") {
                    run.recording.passes().last?.motion == true
                }
                let spring = try #require(run.recording.passes().last?.spring)
                CATransaction.flush()
                // The clock is never let on, so Core Animation does not start
                // the spring and the grid can read no sample.
                let advanced = CACurrentMediaTime()
                try await Wait.until("the display link to call") {
                    run.recorder.lastSampleCall.map { $0.time > advanced }
                        == true
                }

                let overdue = try await #require(throws: Wait.Overdue.self) {
                    try await run.sampleOfClose(
                        "a sample of the close",
                        on: spring,
                        after: advanced,
                        within: 0
                    )
                }

                let text = String(describing: overdue)
                for fact in [
                    "the closing spring's begin time is unknown",
                    "ms after the advance and read no sample, because a spring's begin time was unknown",
                    "ms before the advance",
                    "the recorder has no failure",
                ] {
                    #expect(text.contains(fact), "\(text)")
                }
            }
        }
    }
}
