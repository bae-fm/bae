import AppKit
import BaeKit
import BaeKitViews
import Observation
import SwiftUI
import Testing

@testable import ShotsHarness
@testable import bae
@testable import baeTestSupport

@Suite("A Mac popover's face", .serialized)
@MainActor
struct MacPopoverTests {
    /// The popover's panel is a window of its own, so the face draws in the
    /// opening window's look only when the popover installs it. The system is
    /// in the other mode, and no colour here is the standard tone's or accent's.
    @Test(
        "the face and content draw in the opening window's mode, tone and accent",
        arguments: [
            (AppearanceMode.dark, NSAppearance.Name.aqua),
            (AppearanceMode.light, NSAppearance.Name.darkAqua),
        ]
    )
    func faceTakesTheWindowsTheme(
        mode: AppearanceMode,
        system: NSAppearance.Name
    ) async throws {
        let systemAppearance = NSApp.appearance
        NSApp.appearance = NSAppearance(named: system)
        defer { NSApp.appearance = systemAppearance }
        try await withPopover(mode: mode, x: \.midX) { window, panel, _ in
            let opened = try Self.bitmap(of: window)
            let shown = try Self.bitmap(of: panel)
            // The window and the popover's content are each the raised colour
            // on the left and the accent on the right. The popover's left half
            // is clear, so its face shows there.
            for part in [0.4, 0.6] {
                let wanted = try Self.colour(in: opened, across: part)
                let drawn = try Self.colour(in: shown, across: part)
                #expect(abs(drawn.redComponent - wanted.redComponent) < 0.02)
                #expect(
                    abs(drawn.greenComponent - wanted.greenComponent) < 0.02
                )
                #expect(abs(drawn.blueComponent - wanted.blueComponent) < 0.02)
            }
        }
    }

    @Test("a popover that a screen edge moves aside runs its face once")
    func faceRunsOnceBesideAScreenEdge() async throws {
        try await withPopover(mode: .dark, x: \.maxX) { window, panel, work in
            #expect(panel.frame.midX < window.frame.midX)
            #expect(work.work(of: "MacPopoverFace")?.bodies == 1)
        }
    }

    @Test("a popover with no room below its anchor runs its face once above it")
    func faceRunsOnceOnTheOtherSide() async throws {
        try await withPopover(mode: .dark, x: \.midX, y: \.minY) {
            window,
            panel,
            work in
            #expect(panel.frame.midY > window.frame.maxY)
            #expect(work.work(of: "MacPopoverFace")?.bodies == 1)
        }
    }

    /// Opens a popover from the whole of a window whose centre is at `x` of
    /// the screen, or as near as the window fits, and whose bottom is at `y`
    /// of it. Gives `check` the window, the popover's panel and the count of
    /// both windows' work. A window past the screen's edge could be on the
    /// display beside it, where the popover has room.
    private func withPopover(
        mode: AppearanceMode,
        x: KeyPath<NSRect, CGFloat>,
        y: KeyPath<NSRect, CGFloat> = \.midY,
        check: (NSWindow, NSWindow, ViewWorkCounter) throws -> Void
    ) async throws {
        let counter = ViewWorkCounter()
        let presentation = PopoverPresentation()
        let controller = HostingWindowController(
            content: PopoverOpener(presentation: presentation)
                .appearance(mode: mode, accent: .mint, tone: .midnight)
                .layerEnvironment {
                    $0.environment(\.viewWorkCounter, counter)
                }
                .modalWindows(ModalWindows(bugReporter: BugReports.recording())),
            contentSize: CGSize(width: 100, height: 60),
            sizing: [],
            bridging: [],
            onClose: {}
        )
        defer { controller.close() }
        let window = try #require(controller.window)
        let visible = try #require(NSScreen.main).visibleFrame
        window.animationBehavior = .none
        window.setFrameOrigin(
            NSPoint(
                x: min(
                    visible[keyPath: x] - window.frame.width / 2,
                    visible.maxX - window.frame.width
                ),
                y: visible[keyPath: y]
            )
        )
        window.orderFront(nil)
        let root = try #require(window.contentView)
        try await SnapshotTestSupport.settle(root)
        // A popover closes when its window moves, so it opens once the window
        // is in its place.
        presentation.isPresented = true
        try await Wait.untilLaidOut(root) {
            window.childWindows?.isEmpty == false
        }
        let panel = try #require(window.childWindows?.first)
        try await SnapshotTestSupport.settle(try #require(panel.contentView))
        try check(window, panel, counter)
    }

    private static func bitmap(of window: NSWindow) throws -> NSBitmapImageRep {
        let view = try #require(window.contentView)
        let bitmap = try #require(
            view.bitmapImageRepForCachingDisplay(in: view.bounds)
        )
        view.cacheDisplay(in: view.bounds, to: bitmap)
        return bitmap
    }

    /// The colour at half the bitmap's height, `part` of the way across it.
    private static func colour(in bitmap: NSBitmapImageRep, across part: Double)
        throws -> NSColor
    {
        try #require(
            bitmap.colorAt(
                x: Int(Double(bitmap.pixelsWide) * part),
                y: bitmap.pixelsHigh / 2
            )?
            .usingColorSpace(.sRGB)
        )
    }
}

/// Whether the test's popover is open.
@MainActor
@Observable
private final class PopoverPresentation {
    var isPresented = false
}

/// The raised colour beside the accent, with a popover open over it whose
/// content is clear beside the accent.
private struct PopoverOpener: View {
    @Bindable
    var presentation: PopoverPresentation

    var body: some View {
        HStack(spacing: 0) {
            Rectangle().fill(Theme.surfaceElevated)
            Rectangle().fill(Theme.accent)
        }
        .macPopover(
            isPresented: $presentation.isPresented,
            takesKeyboard: false
        ) {
            HStack(spacing: 0) {
                Color.clear
                Rectangle().fill(Theme.accent)
            }
            .frame(width: 200, height: 100)
        }
    }
}
