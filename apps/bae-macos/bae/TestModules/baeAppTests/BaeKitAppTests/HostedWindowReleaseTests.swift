import AppKit
import SwiftUI
import Testing

@testable import ShotsHarness
@testable import baeAppTestSupport
@testable import baeTestSupport

/// A hosted window is let go when its test ends, whatever the run loop handled
/// while the test waited: the window server's notices, the pointer's tracking
/// or a block that captured another window (`PooledRunLoop`).
@MainActor
@Suite("Hosted window release")
struct HostedWindowReleaseTests {
    @Test("The host closes the window when the test throws")
    func closesOnFailure() async throws {
        struct Failure: Error {}
        var opened: NSWindow?
        do {
            try await SnapshotTestSupport.withHostedWindow(
                Color.clear,
                size: NSSize(width: 200, height: 100)
            ) { window, _ in
                opened = window
                throw Failure()
            }
            Issue.record("The window host discarded the test failure.")
        }
        catch is Failure {}
        let window = try #require(opened)
        #expect(!window.isVisible)
        #expect(window.contentView == nil)
    }

    @Test("a window a press was sent into takes its views down after its test")
    func aPressedWindowTakesItsViewsDown() async throws {
        let shown = Shown()
        var pressed: NSWindow?
        try await SnapshotTestSupport.withHostedWindow(
            Color.clear
                .contentShape(Rectangle())
                .onTapGesture(count: 2) {}
                .simultaneousGesture(TapGesture())
                .onAppear { shown.now = true }
                .onDisappear { shown.now = false },
            size: NSSize(width: 200, height: 100)
        ) { window, _ in
            pressed = window
            try await Wait.untilIdle(
                by: .now.advanced(by: .seconds(5))
            ) { shown.now }
            try HostedInput.click(at: NSPoint(x: 100, y: 50), in: window)
        }
        let window = try #require(pressed)
        #expect(!window.isVisible)
        #expect(!shown.now)
    }

    @Test("a host something keeps past its test keeps nothing of the view")
    func aKeptHostKeepsNothingOfTheView() async throws {
        await PooledRunLoop.begin()
        defer { PooledRunLoop.end() }
        var kept: NSView?
        weak var released: Shown?
        do {
            let shown = Shown()
            released = shown
            try await SnapshotTestSupport.withHostedWindow(
                Color.clear.onAppear { shown.now = true },
                size: NSSize(width: 200, height: 100)
            ) { _, host in
                kept = host
            }
        }
        try await SnapshotTestSupport.untilReleased(
            "what the hosted view captured",
            within: .seconds(5)
        ) {
            released
        }
        withExtendedLifetime(kept) {}
    }

    @Test(
        "a window whose move notice the run loop handles is let go after its test"
    )
    func aWindowMovedDuringItsTestIsLetGo() async throws {
        try await SnapshotTestSupport.withHostedWindow(
            Color.clear,
            size: NSSize(width: 200, height: 100)
        ) { window, host in
            let hosted = try #require(window as? SnapshotTestWindow)
            let moves = hosted.moves
            hosted.setFrameOrigin(
                NSPoint(x: hosted.frame.minX + 10, y: hosted.frame.minY)
            )
            // Read at each idle, handling no notice itself, so the run loop
            // handles the window server's notice of the move.
            try await Wait.untilLaidOut(host) { hosted.moves > moves }
        }
    }

    @Test(
        "a window the pointer's tracking enters and leaves is let go after its test"
    )
    func aWindowThePointerCrossesIsLetGo() async throws {
        try await SnapshotTestSupport.withHostedWindow(
            Color.clear,
            size: NSSize(width: 200, height: 100)
        ) { window, host in
            let hosted = try #require(window as? SnapshotTestWindow)
            let crossings = hosted.crossings
            // The Mac's pointer can rest on the leased display, and its
            // tracking then reports entering and leaving a hosted window.
            for type in [NSEvent.EventType.mouseEntered, .mouseExited] {
                let event = try #require(
                    NSEvent.enterExitEvent(
                        with: type,
                        location: .zero,
                        modifierFlags: [],
                        timestamp: 0,
                        windowNumber: window.windowNumber,
                        context: nil,
                        eventNumber: 0,
                        trackingNumber: 0,
                        userData: nil
                    )
                )
                NSApp.postEvent(event, atStart: false)
            }
            // Read at each idle, taking no event itself, so the run loop
            // takes both off the queue.
            try await Wait.untilLaidOut(host) {
                hosted.crossings >= crossings + 2
            }
        }
    }

    @Test("a second announcer of an object records no release for the first")
    func twoAnnouncersOfOneObject() throws {
        var object: Held? = Held()
        weak var released = object
        let first = Wait.release(of: try #require(object))
        let second = Wait.release(of: try #require(object))
        #expect(!first.value && !second.value)

        object = nil

        #expect(released == nil)
        #expect(first.value && second.value)
    }

    @Test(
        "a window autoreleased as the run loop lets a block go is let go after its test"
    )
    func aWindowAutoreleasedAsABlockGoesIsLetGo() async throws {
        try await SnapshotTestSupport.withHostedWindow(
            Color.clear,
            size: NSSize(width: 200, height: 100)
        ) { window, host in
            let shown = Shown()
            shown.now = true
            // AppKit also runs the loop, in a pool of its own, to take an
            // event, and that run does not wait. A block added as the loop
            // starts to wait runs outside AppKit's pool.
            let observer = CFRunLoopObserverCreateWithHandler(
                nil,
                CFRunLoopActivity.beforeWaiting.rawValue,
                false,
                0
            ) { [weak window] _, _ in
                let closing = ClosingWindow(beside: window) {
                    MainActor.assumeIsolated { shown.now = false }
                }
                CFRunLoopPerformBlock(
                    CFRunLoopGetMain(),
                    CFRunLoopMode.commonModes.rawValue
                ) { withExtendedLifetime(closing) {} }
                CFRunLoopWakeUp(CFRunLoopGetMain())
            }
            CFRunLoopAddObserver(CFRunLoopGetMain(), observer, .commonModes)
            try await Wait.untilLaidOut(host) { !shown.now }
        }
    }
}

/// Stands in for the window of a sheet that SwiftUI closed. SwiftUI lets
/// that window go with a run loop block that captures it. As it goes, AppKit
/// takes it out of the app's tables of windows, and a table autoreleases each
/// other window it reads.
private final class ClosingWindow {
    private weak var other: NSWindow?
    private let gone: () -> Void

    init(beside other: NSWindow?, gone: @escaping () -> Void) {
        self.other = other
        self.gone = gone
    }

    deinit {
        if let other { _ = Unmanaged.passRetained(other).autorelease() }
        gone()
    }
}

/// An object a test lets go.
private final class Held: Sendable {}

/// Whether a hosted view is on screen, as its appearance and disappearance
/// report it.
@MainActor
private final class Shown {
    var now = false
}
