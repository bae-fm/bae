import AppKit
import BaeKit
import BaeKitViews
import Observation
import SwiftUI
import Testing

@testable import ShotsHarness
@testable import bae
@testable import baeAppTestSupport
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
            let opened = try SnapshotTestSupport.bitmap(
                of: try #require(window.contentView)
            )
            let shown = try SnapshotTestSupport.bitmap(
                of: try #require(panel.contentView)
            )
            // The window and the popover's content are each the raised colour
            // on the left and the accent on the right. The popover's left half
            // is clear, so its face shows there.
            for part in [0.4, 0.6] {
                let wanted = try SnapshotTestSupport.colour(
                    in: opened,
                    across: part
                )
                let drawn = try SnapshotTestSupport.colour(
                    in: shown,
                    across: part
                )
                #expect(abs(drawn.redComponent - wanted.redComponent) < 0.02)
                #expect(
                    abs(drawn.greenComponent - wanted.greenComponent) < 0.02
                )
                #expect(abs(drawn.blueComponent - wanted.blueComponent) < 0.02)
            }
        }
    }

    /// As the boards hang a popover from a control: its body under the arrow
    /// `space-related` from the control.
    @Test("a popover's body is space-related under its anchor")
    func bodyHangsUnderItsAnchor() async throws {
        try await withPopover(mode: .dark, x: \.midX) { window, panel, _ in
            let root = try #require(window.contentView)
            let anchor = window.convertToScreen(
                root.convert(root.bounds, to: nil)
            )
            let bodyTop =
                panel.frame.maxY - MacPopoverMetrics.shadowRoom
                - MacPopoverMetrics.arrowLength
            #expect(anchor.minY - bodyTop == ThemeSpace.related)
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

    /// The popover's panel is a window of its own, which draws in the
    /// opening view's direction and takes no alignment from it.
    @Test("a popover's text starts at the right under a parent that centers it")
    func aPopoverInACenteredParentStartsItsTextAtTheRightInHebrew()
        async throws
    {
        // A long line, and a short one under it that a centred text would
        // draw with room at both its sides.
        let text = "אבגד הוזח טיכל מנסע\nאב"
        try await withPopover(
            mode: .dark,
            x: \.midX,
            layoutDirection: .rightToLeft,
            alignment: .center,
            content: Text(verbatim: text).themeText(.body).padding(20)
        ) { _, panel, _ in
            try await Wait.untilListed(panel)
            let node = try #require(
                try AccessibilityTree.read(of: panel, subject: "the popover")
                    .nodes.first { $0.textWords == text }
            )
            let content = try #require(panel.contentView)
            let picture = try SnapshotTestSupport.bitmap(
                of: content,
                in: NSRect(
                    x: node.x - 4,
                    y: node.y - 4,
                    width: node.width + 8,
                    height: node.height + 8
                )
            )
            let lines = try picture.inkedLines().map(\.columns)
            try #require(lines.count == 2, "\(lines)")
            let scale = CGFloat(picture.pixelsWide) / (node.width + 8)
            #expect(
                CGFloat(abs(lines[0].upperBound - lines[1].upperBound))
                    <= 1.5 * scale,
                "\(lines)"
            )
            #expect(lines[1].lowerBound > lines[0].lowerBound, "\(lines)")
        }
    }

    /// The outline's arrow points where the session measured it, a distance
    /// on the screen, which the layout direction leaves alone.
    @Test("a popover moved aside points at its control from right to left")
    func theArrowPointsAtItsControlFromRightToLeft() async throws {
        let leftToRight = try await pictureBesideAScreenEdge(.leftToRight)
        let rightToLeft = try await pictureBesideAScreenEdge(.rightToLeft)
        #expect(leftToRight == rightToLeft, "the two arrows differ")
    }

    /// The picture of a popover with nothing in it, which a screen edge
    /// moves aside.
    private func pictureBesideAScreenEdge(
        _ layoutDirection: LayoutDirection
    ) async throws -> Data {
        var picture: Data?
        try await withPopover(
            mode: .dark,
            x: \.maxX,
            layoutDirection: layoutDirection,
            content: Color.clear.frame(width: 200, height: 100)
        ) { _, panel, _ in
            picture =
                try SnapshotTestSupport.bitmap(
                    of: try #require(panel.contentView)
                )
                .tiffRepresentation
        }
        return try #require(picture)
    }

    /// Opens a popover from the whole of a window whose centre is at `x` of
    /// the screen, or as near as the window fits, and whose bottom is at `y`
    /// of it. The window's view lays out in `layoutDirection` and aligns its
    /// text by `alignment`. Gives `check` the window, the popover's panel and
    /// the count of both windows' work. A window past the screen's edge could
    /// be on the display beside it, where the popover has room.
    private func withPopover(
        mode: AppearanceMode,
        x: KeyPath<NSRect, CGFloat>,
        y: KeyPath<NSRect, CGFloat> = \.midY,
        layoutDirection: LayoutDirection = .leftToRight,
        alignment: TextAlignment = .leading,
        content: some View = HalfAccent(),
        check: (NSWindow, NSWindow, ViewWorkCounter) async throws -> Void
    ) async throws {
        let counter = ViewWorkCounter()
        let presentation = PopoverPresentation()
        let controller = HostingWindowController(
            content: PopoverOpener(presentation: presentation, content: content)
                .environment(\.layoutDirection, layoutDirection)
                .multilineTextAlignment(alignment)
                .appearance(mode: mode, accent: .mint, tone: .midnight)
                .layerEnvironment {
                    $0.environment(\.viewWorkCounter, counter)
                }
                .modalWindows(ModalWindows(bugReporter: BugReports.recording())),
            contentSize: CGSize(width: 100, height: 60),
            sizing: [],
            bridging: [],
            window: { PointerOutsideWindow(contentViewController: $0) },
            onClose: {}
        )
        defer { controller.close() }
        let window = try #require(controller.window)
        window.animationBehavior = .none
        let width = window.frame.width
        try LeasedDisplay.put(
            window,
            at: .at { area in
                NSPoint(
                    x: min(
                        area[keyPath: x] - width / 2,
                        area.maxX - width
                    ),
                    y: area[keyPath: y]
                )
            }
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
        try await check(window, panel, counter)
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
private struct PopoverOpener<Popover: View>: View {
    @Bindable
    var presentation: PopoverPresentation

    let content: Popover

    var body: some View {
        HStack(spacing: 0) {
            Rectangle().fill(Theme.surfaceElevated)
            Rectangle().fill(Theme.accent)
        }
        .macPopover(
            isPresented: $presentation.isPresented,
            takesKeyboard: false
        ) {
            content
        }
    }
}

/// Clear beside the accent.
private struct HalfAccent: View {
    var body: some View {
        HStack(spacing: 0) {
            Color.clear
            Rectangle().fill(Theme.accent)
        }
        .frame(width: 200, height: 100)
    }
}
