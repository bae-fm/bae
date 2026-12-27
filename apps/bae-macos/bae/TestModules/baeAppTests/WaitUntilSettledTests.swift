import AppKit
import BaeKit
import BaeKitStore
import FakeCore
import SwiftUI
import Testing

@testable import ShotsHarness
@testable import baeAppTestSupport
@testable import baeTestSupport

/// `Wait.untilSettled` over a window that a test moves on the display, and
/// over the fake core's answers.
@MainActor
@Suite("Wait.untilSettled")
struct WaitUntilSettledTests {
    /// AppKit gives the moved window a screen at once, and takes the screen of
    /// an empty window away when it handles the window server's notice of the
    /// move. The wait begins with that notice in the app's queue, as it does
    /// on a busy Mac.
    @Test(
        "a window moved on the display settles, whatever its size",
        arguments: [
            NSSize(width: 0, height: 600), NSSize(width: 900, height: 600),
        ]
    )
    func movedWindowSettles(size: NSSize) async throws {
        try await GridHost.alone {
            let window = try Self.shownWindow(size: size)
            defer { window.close() }
            try await Wait.untilSettled(window: window, core: nil)

            try LeasedDisplay.put(window, at: .topLeft)
            try #require(window.screen != nil)
            try Self.bringMoveNoticeToFront(of: window)
            try await Wait.untilSettled(window: window, core: nil)
        }
    }

    /// Return once the window server's notice of `window`'s move is the
    /// first AppKit notice in the app's queue. AppKit queues other notices
    /// when it wants, and the app gets each one in front of the move's, as
    /// from its run loop.
    private static func bringMoveNoticeToFront(of window: NSWindow) throws {
        let deadline = Date.now + 5
        var sent: [Int16] = []
        while true {
            let notice = try #require(
                NSApp.nextEvent(
                    matching: .appKitDefined,
                    until: deadline,
                    inMode: .default,
                    dequeue: false
                ),
                "no notice of the move came, after subtypes \(sent)"
            )
            if notice.subtype == .windowMoved,
                notice.windowNumber == window.windowNumber
            {
                return
            }
            sent.append(notice.subtype.rawValue)
            NSApp.sendEvent(try HostedInput.queued(.appKitDefined))
        }
    }

    enum Leaving: CaseIterable {
        /// Ordered out while another window covers it, so that its occlusion
        /// state already says that nobody sees it.
        case orderedOutWhileCovered
        case orderedOut, emptied
    }

    @Test(
        "a window that leaves its display during the wait settles",
        arguments: Leaving.allCases
    )
    func windowLeavingItsDisplaySettles(leaving: Leaving) async throws {
        try await GridHost.alone {
            let size = NSSize(width: 900, height: 600)
            let window = try Self.shownWindow(size: size)
            defer { window.close() }
            var cover: NSWindow?
            defer { cover?.close() }
            if leaving == .orderedOutWhileCovered {
                // AppKit reports a new window as unseen until the window
                // server answers, so the window is seen first.
                try await Self.untilOcclusion(of: window, isSeen: true)
                cover = try Self.shownWindow(size: size, level: .statusBar)
                try await Self.untilOcclusion(of: window, isSeen: false)
            }
            try await Wait.untilSettled(window: window, core: nil)

            // Runs once the wait has suspended for its frame.
            Task {
                switch leaving {
                case .orderedOut, .orderedOutWhileCovered:
                    window.orderOut(nil)
                case .emptied: window.setContentSize(.zero)
                }
            }
            try await Wait.untilSettled(window: window, core: nil)
            #expect(!window.isVisible || window.frame.isEmpty)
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
                within: 60,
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
                try await Wait.untilSettled(window: window, fake: line)
            }
            line.close()
            await command.value

            let busy = try #require(failure).busy
            #expect(busy.contains("more than 1000 answers"))
            #expect(busy.hasSuffix("again, again"))
        }
    }

    /// A window that no display shows, which gets no frames, so that a wait
    /// reads its work at each idle of the main run loop.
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

    /// Return once AppKit says that somebody sees `window`, when `isSeen`,
    /// or else that nobody does.
    private static func untilOcclusion(
        of window: NSWindow,
        isSeen: Bool
    ) async throws {
        try await Wait.until(
            "the window to be \(isSeen ? "seen" : "covered")",
            notices: [
                Wait.Notice(
                    NSWindow.didChangeOcclusionStateNotification,
                    of: window
                )
            ]
        ) { window.occlusionState.contains(.visible) == isSeen }
    }

    /// A window on the leased display, by default at a level above the normal
    /// windows, which another app can have there.
    private static func shownWindow(
        size: NSSize,
        level: NSWindow.Level = .floating
    ) throws -> NSWindow {
        let host = NSHostingView(rootView: Color.clear)
        host.sizingOptions = []
        let window = NSWindow(
            contentRect: NSRect(origin: .zero, size: size),
            styleMask: .borderless,
            backing: .buffered,
            defer: false
        )
        window.isReleasedWhenClosed = false
        window.animationBehavior = .none
        window.contentView = host
        window.level = level
        try LeasedDisplay.put(window)
        window.orderFront(nil)
        return window
    }
}
