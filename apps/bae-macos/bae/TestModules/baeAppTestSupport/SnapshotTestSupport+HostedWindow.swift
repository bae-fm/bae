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

    /// Host `view` (sized to `size`) in a borderless window in the middle of
    /// the leased display (`LeasedDisplay`) for the length of `body`, which
    /// uses the host to read its view tree or send events through the window,
    /// and sets `host.rootView.content` to show another view. When `body`
    /// returns or throws, the host takes the test's views down, so each view's
    /// `onDisappear` and the end of its state run before the next test, and
    /// the window is closed and it and its host are let go. A window a press
    /// was sent into is hidden instead, and kept with its host, which now
    /// shows nothing, for the rest of the run.
    ///
    /// `sizing` is what the window takes from its content, as AppKit's
    /// default where nil.
    ///
    /// The window becomes key only in `withKeyWindow`. Whether a window is
    /// key follows whether the test host is the active app, which is whatever
    /// the person at the machine last clicked; a window that is not key lays
    /// out the same controls every time. First responders and sent clicks do
    /// not need a key window.
    ///
    /// Tab stops at its buttons, checkboxes and switches only in
    /// `withKeyboardNavigation`, and `view` hears that Keyboard navigation is
    /// on only there, whatever the Mac's setting.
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
            await PooledRunLoop.begin()
            defer { PooledRunLoop.end() }
            weak var released: NSWindow?
            var retired = false
            var closing = "never closed"
            let result: Value
            do {
                let (window, host) = try autoreleasepool {
                    try openWindow(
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
            // not let go here would stay for the rest of the run. macOS 27.0's
            // AppKit adds each listed window to that undrained pool whenever
            // XCTest asks it for the next event, so its windows stay, held by
            // no code of bae's.
            if #available(macOS 27.2, *), Test.current != nil, !retired {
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

    /// Runs `body` with Tab stopping at the buttons, checkboxes and switches
    /// of `window`, a hosted window, and with its views told that the Mac's
    /// Keyboard navigation is on, as both go while that setting is on.
    @MainActor
    public static func withKeyboardNavigation<Value>(
        in window: NSWindow,
        _ body: () async throws -> Value
    ) async throws -> Value {
        let hosted = try snapshotWindow(window)
        let before = hosted.keyboardNavigation.isOn
        hosted.keyboardNavigation.isOn = true
        defer { hosted.keyboardNavigation.isOn = before }
        return try await body()
    }

    /// Runs `body` with `window`, a hosted window, as the key window of the
    /// active app (`KeyFocusScope.run`), which SwiftUI and AppKit need to act
    /// on a key such as Space.
    @MainActor
    public static func withKeyWindow<Value>(
        _ window: NSWindow,
        settle: @MainActor () async throws -> Void,
        _ body: () async throws -> Value
    ) async throws -> Value {
        let hosted = try snapshotWindow(window)
        let before = hosted.takesKey
        hosted.takesKey = true
        defer { hosted.takesKey = before }
        return try await KeyFocusScope.run(window, settle: settle, body)
    }

    private static func snapshotWindow(_ window: NSWindow) throws
        -> SnapshotTestWindow
    {
        try #require(
            window as? SnapshotTestWindow,
            "only a window that withHostedWindow made takes this scope"
        )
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
    ) throws -> (window: NSWindow, host: HostedView<V>) {
        let window = SnapshotTestWindow(
            contentRect: NSRect(origin: .zero, size: size),
            styleMask: styleMask,
            backing: .buffered,
            defer: false
        )
        let host = HostedView(
            rootView: HostedRoot(
                content: view,
                keyboardNavigation: window.keyboardNavigation
            )
        )
        if let sizing { host.sizingOptions = sizing }
        host.frame = NSRect(origin: .zero, size: size)
        // The window is closed and then let go by `withHostedWindow`; one
        // that released itself on close would be released a second time.
        window.isReleasedWhenClosed = false
        // The window shows at its size at once, with no zoom-in.
        window.animationBehavior = .none
        window.contentView = host
        try LeasedDisplay.put(window)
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
}

/// The host of a test's view in `SnapshotTestSupport.withHostedWindow`.
public typealias HostedView<Content: View> = NSHostingView<HostedRoot<Content>>

/// A hosted test's view, which the host takes down when the test ends while
/// the host itself stays: SwiftUI then removes the test's views as it does
/// any view that leaves the screen.
public struct HostedRoot<Content: View>: View {
    /// The view the test shows.
    public var content: Content
    /// The window's Keyboard navigation, which the view hears.
    let keyboardNavigation: HostedKeyboardNavigation
    /// Whether the test has ended, and the host shows nothing.
    var ended = false

    public var body: some View {
        if !ended {
            content.modifier(
                HearsKeyboardNavigation(navigation: keyboardNavigation)
            )
        }
    }
}

/// Whether a hosted window behaves as one does while the Mac's Keyboard
/// navigation is on (`SnapshotTestSupport.withKeyboardNavigation`).
@MainActor
@Observable
final class HostedKeyboardNavigation {
    var isOn = false
}

/// Tells the hosted view the window's answer. The answer is read here, so that
/// a change to it runs this body and not the hosted view's.
private struct HearsKeyboardNavigation: ViewModifier {
    let navigation: HostedKeyboardNavigation

    func body(content: Content) -> some View {
        content.environment(\.keyboardNavigation, .fixed(navigation.isOn))
    }
}

final class SnapshotTestWindow: PointerOutsideWindow {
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

    /// Whether Tab stops at buttons, checkboxes and switches
    /// (`SnapshotTestSupport.withKeyboardNavigation`).
    let keyboardNavigation = HostedKeyboardNavigation()

    /// Answers AppKit's private `-[NSWindow _allowsAnyValidResponder]`, by
    /// which a window decides whether Tab stops at those controls, so that a
    /// test's result does not follow the Mac's Keyboard navigation setting. No
    /// documented way does the job: AppKit reads the setting from the person's
    /// global preferences, past a process's own defaults, and never reads an
    /// override of `NSApplication.isFullKeyboardAccessEnabled`.
    @objc(_allowsAnyValidResponder)
    func allowsAnyValidResponder() -> Bool { keyboardNavigation.isOn }

    /// Whether the window can become key
    /// (`SnapshotTestSupport.withKeyWindow`).
    var takesKey = false

    override var canBecomeKey: Bool { takesKey }
    override var canBecomeMain: Bool { false }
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
