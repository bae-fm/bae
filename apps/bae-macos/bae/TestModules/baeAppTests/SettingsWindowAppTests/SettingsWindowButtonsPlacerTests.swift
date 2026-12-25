import AppKit
import BaeKit
import FakeCore
import SwiftUI
import Testing

@testable import MacServices
@testable import SettingsWindow
@testable import ShotsHarness
@testable import bae
@testable import baeAppTestSupport
@testable import baeTestSupport

@MainActor
struct SettingsWindowButtonsPlacerTests {
    @Test(
        "Settings reports missing title bar buttons even if the view detaches"
    )
    func missingButtonsReportAndShowError() async throws {
        let reporter = RecordingBugReporter()
        let uiStore = UiStore()
        try await SnapshotTestSupport.withHostedWindow(
            AnyView(Color.clear),
            size: NSSize(width: 300, height: 100)
        ) { window, host in
            // The placer reports as it enters the window and queues the error
            // on the main queue. The alert keeps the error in Settings only if
            // the window is marked as Settings when the queue runs it, so mark
            // the window before the placer enters it.
            window.identifier = ErrorAlertWindow.settings.identifier
            try #require(window.standardWindowButton(.closeButton) == nil)
            host.rootView.content = AnyView(
                Color.clear
                    .settingsWindowButtonsInSidebar()
                    .environment(BugReports(reporter))
                    .environment(uiStore)
            )
            host.layoutSubtreeIfNeeded()
            NotificationCenter.default.post(
                name: NSWindow.didUpdateNotification,
                object: window
            )
            window.contentView = nil
            try #require(host.window == nil)
            try await Wait.until("Settings to show the window button error") {
                uiStore.error(in: .settings) != nil
            }
            #expect(reporter.operations == ["Place Settings window buttons"])
        }
    }

    @Test(
        "Settings insets the buttons from the side where macOS puts them",
        arguments: LayoutDirection.allCases
    )
    func buttonsAreInsetFromTheSideTheyAreAt(
        titleBar: LayoutDirection
    ) async throws {
        let reporter = RecordingBugReporter()
        let usual = Self.window(titleBar: titleBar, hosting: Color.clear)
        let placed = Self.window(
            titleBar: titleBar,
            hosting: Color.clear
                .settingsWindowButtonsInSidebar()
                .environment(BugReports(reporter))
                .environment(UiStore())
        )
        defer {
            usual.close()
            placed.close()
        }
        let spacing = try Self.buttonSpacing(in: usual)

        try await Wait.untilLaidOut(try #require(placed.contentView)) {
            let close = try Self.buttonFrame(.closeButton, in: placed)
            let fromItsSide =
                titleBar == .rightToLeft
                ? placed.frame.width - close.maxX : close.minX
            return try fromItsSide == 20
                && placed.frame.height - close.maxY == 20
                && Self.buttonSpacing(in: placed) == spacing
        }
        #expect(reporter.operations.isEmpty)
    }

    /// A window with Settings' hidden title bar hosting `view`, never ordered
    /// in, whose title bar runs as `titleBar` says.
    private static func window<V: View>(
        titleBar: LayoutDirection,
        hosting view: V
    ) -> NSWindow {
        let window = NSWindow.offScreen(
            titleBar: titleBar,
            styleMask: [.titled, .closable, .miniaturizable]
        )
        window.showOnlyWindowButtons()
        window.contentView = NSHostingView(rootView: view)
        return window
    }

    private static func buttonFrame(
        _ kind: NSWindow.ButtonType,
        in window: NSWindow
    ) throws -> CGRect {
        window.contentView?.superview?.layoutSubtreeIfNeeded()
        let button = try #require(window.standardWindowButton(kind))
        return button.convert(button.bounds, to: nil)
    }

    /// Where the minimise and zoom buttons are from the close button.
    private static func buttonSpacing(
        in window: NSWindow
    ) throws -> [CGFloat] {
        let close = try buttonFrame(.closeButton, in: window)
        return try [NSWindow.ButtonType.miniaturizeButton, .zoomButton]
            .map { try buttonFrame($0, in: window).minX - close.minX }
    }
}
