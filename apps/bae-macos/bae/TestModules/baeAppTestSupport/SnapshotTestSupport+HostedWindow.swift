import AppKit
import BaeKit
import BaeKitViews
import FakeCore
import OSLog
import SwiftUI
import Testing

@testable import ShotsHarness
@testable import baeTestSupport

private let hostedWindowLogger = Logger.bae("HostedWindow")

extension SnapshotTestSupport {
    /// Track reads from the hosted view and the panels it presents. Hand
    /// on the fake's answers up to the window's first settled state.
    @MainActor
    public static func withHostedWindow<Content: View, Value>(
        _ view: Content,
        size: NSSize,
        fake: OwedAnswers,
        file: StaticString = #filePath,
        line: UInt = #line,
        _ body: (NSWindow, HostedView<AnyView>) async throws -> Value
    ) async throws -> Value {
        let pending = WindowPendingWork()
        return try await withHostedWindow(
            AnyView(
                view.layerEnvironment {
                    $0.environment(\.windowPendingWork, pending)
                }
            ),
            size: size,
            file: file,
            line: line
        ) { window, host in
            window.pendingViewWork = pending
            defer { pending.close() }
            try await Wait.untilSettled(
                window: window,
                fake: fake,
                file: file,
                line: line
            )
            return try await body(window, host)
        }
    }

    /// Host `view` (sized to `size`) in a borderless window past the edge of
    /// every display for the length of `body`, which uses the host to read
    /// its view tree or send events through the window, and sets
    /// `host.rootView.content` to show another view. When `body` returns or
    /// throws, the host takes the test's views down, so each view's
    /// `onDisappear` and the end of its state run before the next test, and
    /// the window is closed and it and its host are let go. A window a press
    /// was sent into is hidden instead, and kept with its host, which now
    /// shows nothing, for the rest of the run.
    ///
    /// `sizing` is what the window takes from its content, as AppKit's
    /// default where nil.
    ///
    /// The window never becomes key. Whether a window is key follows whether
    /// the test host is the active app, which is whatever the person at the
    /// machine last clicked; a window that is never key lays out the same
    /// controls every time. First responders and sent events do not need a
    /// key window.
    @MainActor
    public static func withHostedWindow<V: View, Value>(
        _ view: V,
        size: NSSize,
        sizing: NSHostingSizingOptions? = nil,
        styleMask: NSWindow.StyleMask = [.borderless],
        file: StaticString = #filePath,
        line: UInt = #line,
        _ body: (NSWindow, HostedView<V>) async throws -> Value
    ) async throws -> Value {
        // A sheet, alert or layer on the window that becomes key outside a
        // turn fails the case that hosted it.
        try await KeyFocusCheck.reporting {
            NoticePools.install()
            weak var released: NSWindow?
            var retired = false
            var closing = "never closed"
            let result: Value
            do {
                let (window, host) = autoreleasepool {
                    openWindow(
                        hosting: view,
                        size: size,
                        sizing: sizing,
                        styleMask: styleMask
                    )
                }
                released = window
                defer {
                    // A double click's timer can reach the host after its test
                    // ends, including when the test throws. Keep the host, with
                    // its hidden window, until the run ends.
                    if HostedInput.wasPressed(window) {
                        retired = true
                        autoreleasepool {
                            hide(window)
                            takeDown(host)
                        }
                        HostedInput.keep(window)
                    }
                    else {
                        closing = autoreleasepool {
                            close(window, hosting: host)
                        }
                    }
                }
                try await Wait.untilListed(window, file: file, line: line)
                result = try await body(window, host)
            }
            // Closed is not gone: a window something still holds lives on in
            // the process. XCTest drains an autorelease pool after each test,
            // which lets go of whatever that test's own AppKit calls kept;
            // Swift Testing drains none until the run ends, so under it a window
            // not let go here would stay for the rest of the run.
            if Test.current != nil, !retired {
                do {
                    try await Wait.untilIdle(
                        before: ContinuousClock.now.advanced(by: releaseLimit),
                        file: file,
                        line: line
                    ) {
                        released == nil
                    }
                }
                catch {
                    let failure = WindowNotReleased(
                        wait: error,
                        state: autoreleasepool { describe(released) },
                        closing: closing,
                        holders: released.map(holders(of:))
                            ?? "the window is gone"
                    )
                    // The trace can take the test past its time limit, whose
                    // issue then stands in for this error, so the log gets it
                    // too.
                    hostedWindowLogger.error(failure.description)
                    throw failure
                }
            }
            return result
        }
    }

    /// How long a closed window that nothing holds may take to go: it goes
    /// within a few idles of the run loop. The wait ends there, not at the
    /// hang guard, so a window that something holds reports it, with
    /// leaks' trace, inside the minute XCTest gives the test.
    private static let releaseLimit: Duration = .seconds(10)

    /// What AppKit still has of a window that outlived its test: whether it
    /// is on screen, what it is attached to, and what the app lists with it.
    @MainActor
    private static func describe(_ window: NSWindow?) -> String {
        guard let window else { return "the window is gone" }
        return """
            visible \(window.isVisible), sheet parent \
            \(window.sheetParent.map { "\(type(of: $0))" } ?? "none"), \
            attached sheet \
            \(window.attachedSheet.map { "\(type(of: $0))" } ?? "none"), \
            parent \(window.parent.map { "\(type(of: $0))" } ?? "none"), \
            children \(window.childWindows?.count ?? 0), \
            content view \(window.contentView == nil ? "none" : "kept"), \
            \(listing(window)), \
            delegate \(window.delegate.map { "\(type(of: $0))" } ?? "none"), \
            app windows \(NSApp.windows.count), \
            app active \(NSApp.isActive), \
            the app's sheets \(sheets(of: window))
            """
    }

    /// What holds `window`: the references to it that `leaks` traces back
    /// to the process's roots, or why the trace failed. A window that
    /// outlives its test is held by something no AppKit property names.
    @MainActor
    private static func holders(of window: NSWindow) -> String {
        let address = String(
            format: "0x%lx",
            UInt(bitPattern: Unmanaged.passUnretained(window).toOpaque())
        )
        let process = Process()
        process.executableURL = URL(fileURLWithPath: "/usr/bin/leaks")
        process.arguments = [
            "--traceTree=\(address)",
            "\(ProcessInfo.processInfo.processIdentifier)",
        ]
        let output = Pipe()
        process.standardOutput = output
        process.standardError = output
        do { try process.run() }
        catch { return "leaks did not start: \(error)" }
        let trace = output.fileHandleForReading.readDataToEndOfFile()
        process.waitUntilExit()
        guard let text = String(bytes: trace, encoding: .utf8) else {
            return "leaks printed \(trace.count) bytes that are not UTF-8"
        }
        // The tree's top lines name the closest holders. A line that ends a
        // path in a library's global data is a word leaks' scan took for a
        // pointer, and hundreds of them would push the other paths out.
        return text.split(separator: "\n")
            .filter { !$0.contains(" Region ") }
            .prefix(150)
            .joined(separator: "\n")
    }

    /// Each sheet the app lists: its type, whether it is visible, and
    /// whether its parent is `window`.
    @MainActor
    private static func sheets(of window: NSWindow) -> String {
        let sheets = NSApp.windows.filter(\.isSheet)
            .map {
                "\(type(of: $0)) visible \($0.isVisible) on this window \($0.sheetParent === window)"
            }
        return sheets.isEmpty ? "none" : sheets.joined(separator: "; ")
    }

    /// Whether the app lists `window`, and its window number.
    @MainActor
    private static func listing(_ window: NSWindow) -> String {
        let listed = NSApp.windows.contains { $0 === window }
        return "listed \(listed), number \(window.windowNumber)"
    }

    @MainActor
    private static func openWindow<V: View>(
        hosting view: V,
        size: NSSize,
        sizing: NSHostingSizingOptions?,
        styleMask: NSWindow.StyleMask
    ) -> (window: NSWindow, host: HostedView<V>) {
        let host = HostedView(rootView: HostedRoot(content: view))
        if let sizing { host.sizingOptions = sizing }
        host.frame = NSRect(origin: .zero, size: size)
        let window = SnapshotTestWindow(
            contentRect: NSRect(origin: offscreenOrigin, size: size),
            styleMask: styleMask,
            backing: .buffered,
            defer: false
        )
        // The window is closed and then let go by `withHostedWindow`; one
        // that released itself on close would be released a second time.
        window.isReleasedWhenClosed = false
        // Ordering a window in plays its zoom-in on a thread of its own,
        // paced by the display the window is on. Past every display there
        // is none, so the animation never ends and its thread is never
        // given back: a full run held more than a hundred of them, and a
        // later dispatch waited for a thread that never came.
        window.animationBehavior = .none
        window.contentView = host
        window.orderFront(nil)
        host.layoutSubtreeIfNeeded()
        return (window, host)
    }

    /// Return once `condition` holds of AppKit's windows, which send no
    /// change notice: it is read at once and at each idle of the run loop,
    /// in a pool of its own. The wait ends on the windows' own state, not on
    /// a stretch with no notices.
    @MainActor
    public static func untilWindows(
        file: StaticString = #filePath,
        line: UInt = #line,
        _ condition: @MainActor () throws -> Bool
    ) async throws {
        try await Wait.untilIdle(
            before: ContinuousClock.now.advanced(by: HangGuard.duration),
            file: file,
            line: line,
            condition
        )
    }

    /// Whether `condition` holds before the window wait times out.
    @MainActor
    public static func windowsHold(
        file: StaticString = #filePath,
        line: UInt = #line,
        _ condition: @MainActor () -> Bool
    ) async -> Bool {
        do {
            try await untilWindows(file: file, line: line, condition)
            return true
        }
        catch { return false }
    }

    /// Return once `window` has a sheet attached, or none, as `attached`
    /// says, and once a sheet ended, no sheet of the app's is on screen. A
    /// sheet begun or ended is not done when the call returns: the window
    /// server finishes it, and tells the app with notices, and the window
    /// of an ended sheet leaves the screen after it leaves its parent.
    @MainActor
    public static func untilSheet(
        on window: NSWindow,
        attached: Bool,
        file: StaticString = #filePath,
        line: UInt = #line
    ) async throws {
        try await untilWindows(file: file, line: line) {
            (window.attachedSheet != nil) == attached
                && (attached
                    || !NSApp.windows.contains { $0.isSheet && $0.isVisible })
        }
    }

    /// Take any sheet the test left on `window`, and then the window, off the
    /// screen.
    @MainActor
    private static func hide(_ window: NSWindow) {
        while let sheet = window.attachedSheet {
            window.endSheet(sheet)
            sheet.orderOut(nil)
        }
        window.orderOut(nil)
    }

    /// Take the test's views out of `host`, which then shows nothing, and
    /// have SwiftUI apply the change now: a window that is off the screen
    /// draws nothing, so nothing else would.
    @MainActor
    private static func takeDown<V: View>(_ host: HostedView<V>) {
        host.rootView.ended = true
        host.layoutSubtreeIfNeeded()
    }

    /// End a hosted window: any sheet the test left on it, the test's views,
    /// the window, and the host. Returns what the app listed of the window
    /// before and after the close, which a window that outlives its test
    /// reports.
    @MainActor
    private static func close<V: View>(
        _ window: NSWindow,
        hosting host: HostedView<V>
    ) -> String {
        let before = listing(window)
        let sheet = window.attachedSheet.map { "\(type(of: $0))" } ?? "none"
        let sheets = sheets(of: window)
        hide(window)
        takeDown(host)
        window.contentView = nil
        window.close()
        return
            "before the close \(before), attached sheet \(sheet), the app's sheets \(sheets); after it \(listing(window))"
    }

    /// A window origin past the right edge of every display the Mac has as
    /// the window opens, so nothing flashes on the screen of the person
    /// running the suite and their pointer never hovers a hosted row. When
    /// the displays change, the window server can move the window onto one
    /// (`NoticePools`).
    @MainActor
    private static var offscreenOrigin: NSPoint {
        let right = NSScreen.screens.map(\.frame.maxX).max() ?? 0
        return NSPoint(x: right + 1_000, y: 0)
    }
}

/// The host of a test's view in `SnapshotTestSupport.withHostedWindow`.
public typealias HostedView<Content: View> = NSHostingView<HostedRoot<Content>>

/// A hosted test's view, which the host takes down when the test ends while
/// the host itself stays: SwiftUI then removes the test's views as it does
/// any view that leaves the screen.
public struct HostedRoot<Content: View>: View {
    /// The view the test shows.
    public var content: Content
    /// Whether the test has ended, and the host shows nothing.
    var ended = false

    public var body: some View {
        if !ended { content }
    }
}

final class SnapshotTestWindow: NSWindow {
    /// A sheet — a confirmation dialog, an alert — brings the window it is
    /// on onto a display, sliding it in from past the edge, and shows
    /// itself there. Both stay transparent to the eye and to the pointer:
    /// the test presses the sheet's buttons itself.
    override func beginSheet(
        _ sheetWindow: NSWindow,
        completionHandler handler: ((NSApplication.ModalResponse) -> Void)? =
            nil
    ) {
        for window in [self, sheetWindow] {
            window.alphaValue = 0
            window.ignoresMouseEvents = true
        }
        super.beginSheet(sheetWindow, completionHandler: handler)
    }

    /// How many times the window server has said where it placed or moved
    /// this window.
    private(set) var moves = 0
    /// How many times the pointer's tracking has said it entered or left
    /// this window.
    private(set) var crossings = 0

    override func sendEvent(_ event: NSEvent) {
        if event.type == .appKitDefined, event.subtype == .windowMoved {
            moves += 1
        }
        if event.type == .mouseEntered || event.type == .mouseExited {
            crossings += 1
        }
        super.sendEvent(event)
    }

    override var canBecomeKey: Bool { false }
    override var canBecomeMain: Bool { false }
}

/// Hands each notice the window server sends the app, each event of the app
/// becoming active, and each event of the pointer's tracking, to AppKit inside
/// an autorelease pool of its own, whoever takes it off the queue.
///
/// Handling one autoreleases the window it names. One that comes while a
/// Swift Testing test waits is handled by XCTest's waiter, which runs the
/// test host's run loop from inside a pool that drains only when the whole
/// run ends, so the window it named would outlive its test. The pointer's
/// tracking reaches a hosted window when the displays change, as when
/// another build's shots add or remove the display they draw on: the window
/// server then moves windows that are past every display onto one, and the
/// pointer enters and leaves them. Installed once, for the rest of the run:
/// AppKit calls the monitor from inside its handling of each event, and the
/// monitor hands the event back to AppKit in a pool and stops AppKit's own
/// handling. The monitor leaves clicks and keys alone: the app's own monitors
/// watch them, and the tests send them to a window themselves.
@MainActor
private enum NoticePools {
    /// The events that come as the app becomes active. AppKit's headers name
    /// no event of their type, 21.
    private static let activation = NSEvent.EventTypeMask(rawValue: 1 << 21)

    private static var monitor: Any?
    /// Whether the monitor is handing a notice back to AppKit, which calls
    /// the monitor again for it.
    private static var handing = false

    static func install() {
        guard monitor == nil else { return }
        monitor = NSEvent.addLocalMonitorForEvents(
            matching: [
                .appKitDefined, activation, .mouseEntered, .mouseExited,
                .mouseMoved, .cursorUpdate,
            ]
        ) { notice in
            let handed = MainActor.assumeIsolated { hand(notice) }
            return handed ? nil : notice
        }
    }

    /// Hand `notice` to AppKit in a pool of its own; false when the notice
    /// is the one being handed now, which AppKit then handles as it is.
    private static func hand(_ notice: NSEvent) -> Bool {
        if handing { return false }
        handing = true
        defer { handing = false }
        autoreleasepool { NSApp.sendEvent(notice) }
        return true
    }
}

/// A closed hosted window that stayed alive: the wait's own failure, and what
/// AppKit still had of the window when the wait ended.
struct WindowNotReleased: Error, CustomStringConvertible {
    let wait: any Error
    let state: String
    /// What the app listed of the window as the test closed it.
    let closing: String
    /// What `leaks` traced holding the window.
    let holders: String

    var description: String {
        "a closed hosted window was never released (\(state); \(closing)): \(wait)\nwhat holds it:\n\(holders)"
    }
}
