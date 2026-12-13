import AppKit
import BaeKit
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
        "A Settings window without title bar buttons reports one bug and shows the error"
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
            try #require(window.standardWindowButton(.closeButton) == nil)
            try await SnapshotTestSupport.settle(host)
            NotificationCenter.default.post(
                name: NSWindow.didUpdateNotification,
                object: window
            )
            try await SnapshotTestSupport.settle(host)

            #expect(reporter.operations == ["Place Settings window buttons"])
            #expect(uiStore.error(in: .settings) != nil)
        }
    }
}
