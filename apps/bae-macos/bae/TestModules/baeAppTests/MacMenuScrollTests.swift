import AppKit
import SwiftUI
import Testing

@testable import BaeKit
@testable import BaeKitViews
@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeWorkBudgets

/// A menu taller than the screen: its panel fits the screen, and its lines
/// scroll.
private let menuTestAnchor = NSRect(x: -3000, y: 500, width: 120, height: 24)

/// A control in the middle of a screen, and a menu wider than it.
private let rtlAnchor = NSRect(x: 600, y: 500, width: 120, height: 24)
private let rtlMenuWidth: CGFloat = 200

@MainActor
@Suite("Mac menu taller than the screen")
struct MacMenuScrollTests {
    private static func lines(_ count: Int) -> [MacMenuEntry] {
        (0..<count).map { .item(MacMenuItem(verbatim: "Line \($0)") {}) }
    }

    @Test("the face is as tall as its lines until they pass the screen")
    func faceHeightFollowsTheScreen() {
        let entries = Self.lines(100)
        let all = MacMenuMetrics.faceHeight(of: entries)
        #expect(
            MacMenuMetrics.faceHeight(of: entries, tallest: all + 50) == all
        )
        #expect(MacMenuMetrics.faceHeight(of: entries, tallest: 500) == 500)
        #expect(
            MacMenuMetrics.scrollingHeight(of: entries, tallest: 500) == 500
        )
        #expect(
            MacMenuMetrics.scrollingHeight(of: entries, tallest: all) == nil
        )
        #expect(MacMenuMetrics.tallestFace(onScreenOf: 800) == 792)
    }

    @Test(
        "a menu opens on the display of its anchor, not the pointer's",
        arguments: [
            MacMenuPlacement.below(anchor: menuTestAnchor),
            .underTrailing(anchor: menuTestAnchor),
            .over(anchor: menuTestAnchor, chosen: 1),
            .at(NSPoint(x: menuTestAnchor.minX, y: menuTestAnchor.maxY)),
        ]
    )
    func menuOpensOnTheAnchorsDisplay(placement: MacMenuPlacement) throws {
        let first = NSRect(x: 0, y: 0, width: 1600, height: 1000)
        let second = NSRect(x: -3200, y: 0, width: 1600, height: 1000)
        let index = try #require(placement.displayIndex(in: [first, second]))
        #expect(index == 1)
        let (face, _) = MacMenuSession.face(
            NSSize(width: 200, height: 100),
            placement: placement,
            entries: Self.lines(5),
            visible: [first, second][index],
            layoutDirection: .leftToRight
        )
        #expect(second.contains(face), "\(placement) gave \(face)")
    }

    @Test("a menu with no room below its anchor flips above it")
    func menuFlipsAboveOnItsDisplay() {
        let screen = NSRect(x: -3200, y: 0, width: 1600, height: 1000)
        let anchor = NSRect(x: -3000, y: 10, width: 120, height: 24)
        let (face, _) = MacMenuSession.face(
            NSSize(width: 200, height: 100),
            placement: .below(anchor: anchor),
            entries: Self.lines(3),
            visible: screen,
            layoutDirection: .leftToRight
        )
        #expect(face.minY >= anchor.maxY)
        #expect(screen.contains(face))
    }

    @Test("the lines scroll by what the face hides, no further")
    func scrollRangeIsWhatTheFaceHides() {
        let entries = Self.lines(100)
        let all = MacMenuMetrics.faceHeight(of: entries)
        #expect(
            MacMenuMetrics.scrollRange(of: entries, faceHeight: all) == 0
        )
        #expect(
            MacMenuMetrics.scrollRange(of: entries, faceHeight: 500)
                == all - 500
        )
        #expect(
            MacMenuMetrics.clampedScroll(
                -20,
                of: entries,
                faceHeight: 500
            ) == 0
        )
        #expect(
            MacMenuMetrics.clampedScroll(
                1e6,
                of: entries,
                faceHeight: 500
            ) == all - 500
        )
    }

    @Test("showing a line scrolls only as far as the line needs")
    func showingALineMovesLeastFar() {
        let entries = Self.lines(100)
        let face: CGFloat = 500
        let shown = face - 2 * MacMenuMetrics.padding
        let height = MacMenuMetrics.itemHeight
        // A line already showing leaves the offset alone.
        #expect(
            MacMenuMetrics.scroll(
                toShow: 3,
                of: entries,
                faceHeight: face,
                from: 0
            ) == 0
        )
        // A line below the face scrolls its bottom to the face's bottom.
        #expect(
            MacMenuMetrics.scroll(
                toShow: 50,
                of: entries,
                faceHeight: face,
                from: 0
            ) == 51 * height - shown
        )
        // A line above the face scrolls its top to the face's top.
        #expect(
            MacMenuMetrics.scroll(
                toShow: 2,
                of: entries,
                faceHeight: face,
                from: 600
            ) == 2 * height
        )
        // The last line leaves no gap under it.
        #expect(
            MacMenuMetrics.scroll(
                toShow: 99,
                of: entries,
                faceHeight: face,
                from: 0
            ) == MacMenuMetrics.scrollRange(of: entries, faceHeight: face)
        )
    }

    @Test(
        "the panel fits the screen and arrow keys scroll the highlight in",
        AppHost.foreground
    )
    func panelFitsAndHighlightScrollsIn() async throws {
        let window = NSWindow(
            contentRect: NSRect(x: 0, y: 0, width: 400, height: 300),
            styleMask: [.titled],
            backing: .buffered,
            defer: false
        )
        window.isReleasedWhenClosed = false
        window.animationBehavior = .none
        defer { window.close() }
        let visible = try LeasedDisplay.area()
        let lineCount = Int(visible.height / MacMenuMetrics.itemHeight) + 2
        let counter = ViewWorkCounter()
        let session = try await openMenu(
            over: window,
            lines: lineCount,
            counter: counter
        )
        defer { session.close(.byOpener) }
        #expect(window.isKeyWindow)
        let content = try menuContent(over: window)
        let panel = try #require(content.window)
        let room = MacMenuMetrics.shadowRoom
        let face = panel.frame.insetBy(dx: room, dy: room)
        #expect(
            visible.contains(face),
            "the face \(face), panel \(panel.frame), room \(room), is not in \(visible)"
        )

        try await Wait.untilSettled(window: panel, core: nil)
        let initialLines = try #require(
            content.accessibilityChildren() as? [NSAccessibilityElement]
        )
        let lastLine = try #require(initialLines.last)
        try #require(!initialLines.contains { $0.isAccessibilitySelected() })
        #expect(lastLine.accessibilityFrame().maxY < face.minY)

        try await CountedInteraction.run(
            "scroll the menu",
            counter: counter,
            settle: { try await Wait.untilSettled(window: panel, core: nil) },
            body: {
                try HostedInput.dispatch(.upArrow, in: window)
                try await Wait.untilSettled(window: panel, core: nil)
            }
        )
        let lines = try #require(
            content.accessibilityChildren() as? [NSAccessibilityElement]
        )
        let highlighted = try #require(
            lines.first { $0.isAccessibilitySelected() }
        )
        #expect(highlighted.accessibilityLabel() == "Line \(lineCount - 1)")
        let frame = highlighted.accessibilityFrame()
        #expect(frame.minY >= face.minY - 0.5 && frame.maxY <= face.maxY + 0.5)
        #expect(counter.work(of: "MacMenuFace")?.bodies == 1)
        let over = WorkBudgets.overBudget(
            .mainWindow(.scrollMenuToHighlight),
            counter: counter
        )
        #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
    }

    /// The hosting view of the menu open over `window`, in its child panel.
    private func menuContent(over window: NSWindow) throws
        -> NSHostingView<AnyView>
    {
        try #require(
            window.childWindows?.compactMap(\.contentView)
                .first { $0.accessibilityRole() == .menu }
                as? NSHostingView<AnyView>
        )
    }

    /// Opens a menu of `lines` lines over `window`, whose views count their
    /// work with `counter`.
    private func openMenu(
        over window: NSWindow,
        lines: Int,
        counter: ViewWorkCounter
    ) async throws -> MacMenuSession {
        try LeasedDisplay.put(window)
        NSApp.activate(ignoringOtherApps: true)
        window.makeKeyAndOrderFront(nil)
        try await Wait.until(
            notices: [
                Wait.Notice(NSWindow.didBecomeKeyNotification, of: window),
                Wait.Notice(
                    NSApplication.didBecomeActiveNotification,
                    of: NSApp
                ),
            ],
            by: ContinuousClock.now.advanced(by: .seconds(5))
        ) {
            window.isKeyWindow && NSApp.isActive
        }
        let pointer = NSEvent.mouseLocation
        let visible = try LeasedDisplay.area()
        // The menu opens away from the pointer, which would highlight a line.
        // The point at `maxX` is the first of a display to the right, and the
        // menu would open there.
        let x = pointer.x < visible.midX ? visible.maxX - 1 : visible.minX
        return try #require(
            MacMenuSession.present(
                Self.lines(lines),
                over: window,
                placement: .at(NSPoint(x: x, y: visible.midY)),
                origin: MacMenuOrigin(
                    appearance: HostedAppearance(
                        tone: .standard,
                        accent: .standard
                    ),
                    layoutDirection: .leftToRight,
                    clock: DebounceClock(ContinuousClock()),
                    hosting: {
                        AnyView($0.environment(\.viewWorkCounter, counter))
                    }
                ),
                kind: .menu
            )
        )
    }
}

extension MacMenuScrollTests {
    @Test(
        "a face is on whole points, so its panel is the size it was measured at",
        arguments: [
            MacMenuPlacement.over(
                anchor: NSRect(x: 100.5, y: 400.5, width: 120, height: 24),
                chosen: 1
            ),
            .at(NSPoint(x: 100.5, y: 400.25)),
        ]
    )
    func faceIsOnWholePoints(placement: MacMenuPlacement) {
        let (face, _) = MacMenuSession.face(
            NSSize(width: 200, height: 100),
            placement: placement,
            entries: Self.lines(5),
            visible: NSRect(x: 0, y: 0, width: 1600, height: 1000),
            layoutDirection: .leftToRight
        )
        #expect(face.integral == face, "\(placement) gave \(face)")
    }
}

extension MacMenuScrollTests {
    @Test(
        "a menu from right to left lines up with its control's right edge",
        arguments: [
            (MacMenuPlacement.below(anchor: rtlAnchor), rtlAnchor.maxX),
            // Under the field's left edge, which is its trailing one.
            (
                .underTrailing(anchor: rtlAnchor),
                rtlAnchor.minX + rtlMenuWidth
            ),
            (
                .over(anchor: rtlAnchor, chosen: 1),
                rtlAnchor.maxX + MacMenuMetrics.wordsInset
            ),
            (.at(NSPoint(x: 700, y: 500)), 700),
        ]
    )
    func aMenuFromRightToLeftLinesUpWithTheRightEdge(
        placement: MacMenuPlacement,
        right: CGFloat
    ) {
        let (face, _) = MacMenuSession.face(
            NSSize(width: rtlMenuWidth, height: 100),
            placement: placement,
            entries: Self.lines(3),
            visible: NSRect(x: 0, y: 0, width: 1600, height: 1000),
            layoutDirection: .rightToLeft
        )
        #expect(face.maxX == right, "\(placement) gave \(face)")
    }

    @Test("a menu from right to left stays on its screen")
    func aMenuFromRightToLeftStaysOnItsScreen() {
        let screen = NSRect(x: 0, y: 0, width: 1600, height: 1000)
        let (face, _) = MacMenuSession.face(
            NSSize(width: rtlMenuWidth, height: 100),
            placement: .below(
                anchor: NSRect(x: 40, y: 500, width: 120, height: 24)
            ),
            entries: Self.lines(3),
            visible: screen,
            layoutDirection: .rightToLeft
        )
        #expect(face.minX == MacMenuMetrics.screenMargin, "\(face)")
    }
}
