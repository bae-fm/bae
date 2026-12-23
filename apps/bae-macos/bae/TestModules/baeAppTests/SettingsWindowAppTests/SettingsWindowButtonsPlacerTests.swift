import AppKit
import BaeKit
import FakeCore
import SwiftUI
import Testing

@testable import MacServices
@testable import SettingsWindow
@testable import ShotsHarness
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
}
