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
            Color.clear
                .settingsWindowButtonsInSidebar()
                .environment(BugReports(reporter))
                .environment(uiStore),
            size: NSSize(width: 300, height: 100)
        ) { window, host in
            window.identifier = ErrorAlertWindow.settings.identifier
            try #require(window.standardWindowButton(.closeButton) == nil)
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
