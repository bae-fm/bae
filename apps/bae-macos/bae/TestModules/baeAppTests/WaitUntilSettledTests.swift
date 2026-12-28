import AppKit
import BaeKit
import BaeKitStore
import FakeCore
import Testing

@testable import ShotsHarness
@testable import baeAppTestSupport
@testable import baeTestSupport

/// `Wait.untilSettled` over a window that draws no frames, and over the fake
/// core's answers.
@MainActor
@Suite("Wait.untilSettled")
struct WaitUntilSettledTests {
    @Test("a wait ends over a window that draws no frames")
    func aWindowThatDrawsNoFramesSettles() async throws {
        try await GridHost.alone {
            let window = Self.unshownWindow()
            try await Wait.untilSettled(window: window, core: nil)
        }
    }

    @Test("each answer of the fake has the whole limit")
    func interactionHarnessGivesEachAnswerTheWholeLimit() async throws {
        try await GridHost.alone {
            let line = OwedAnswers()
            defer { line.close() }
            let window = Self.unshownWindow()
            let start = ContinuousClock.now
            let passed = Recorded(Duration.zero)
            let command = UnansweredCommand.task(counting: line.unanswered) {
                for _ in 0..<3 {
                    do { try await line.call("slow") {} }
                    catch { return false }
                    passed.change { $0 += .seconds(40) }
                }
                return true
            }

            try await Wait.untilSettled(
                window: window,
                fake: line,
                within: .seconds(60),
                clock: { start.advanced(by: passed.value) }
            )

            #expect(await command.value)
            // Twice the 60 seconds that one answer has.
            #expect(passed.value == .seconds(120))
        }
    }

    @Test("a wait gives up on answers without end")
    func interactionHarnessGivesUpOnAnswersWithoutEnd() async throws {
        try await GridHost.alone {
            let line = OwedAnswers()
            let window = Self.unshownWindow()
            let command = UnansweredCommand.task(counting: line.unanswered) {
                while true {
                    do { try await line.call("again") {} }
                    catch { return }
                }
            }

            let failure = await #expect(throws: Wait.Unsettled.self) {
                try await Wait.untilSettled(
                    window: window,
                    fake: line,
                    mostAnswers: 3
                )
            }
            line.close()
            await command.value

            let busy = try #require(failure).busy
            #expect(busy.contains("more than 3 answers"))
            #expect(busy.hasSuffix("again, again"))
        }
    }

    /// A window that no display shows, which draws no frames: a wait reads
    /// it after each frame of the leased display.
    private static func unshownWindow() -> NSWindow {
        let window = NSWindow(
            contentRect: .zero,
            styleMask: .borderless,
            backing: .buffered,
            defer: false
        )
        window.isReleasedWhenClosed = false
        return window
    }
}
