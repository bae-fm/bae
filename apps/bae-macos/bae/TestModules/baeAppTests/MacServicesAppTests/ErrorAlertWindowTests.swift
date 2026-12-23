import AppKit
import BaeKit
import BaeKitViews
import SwiftUI
import Testing

@testable import MacServices
@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeTestSupport

/// The shared error alert shows in one window.
@MainActor
@Suite("Error alert window choice", .serialized)
struct ErrorAlertWindowTests {
    /// The stack that every window of the test presents on.
    let modals = ModalWindows(
        animates: false,
        bugReporter: BugReports.recording()
    )

    /// A window that can host the shared error alert.
    private struct Window: View {
        let uiStore: UiStore
        let kind: ErrorAlertWindow
        let modals: ModalWindows

        var body: some View {
            Color.clear.errorAlert(uiStore, in: kind).modalWindows(modals)
        }
    }

    @Test(
        "a shared error shows only in the front window",
        AppHost.foreground
    )
    func aSharedErrorShowsOnlyInTheFrontWindow() async throws {
        try await HostedInApp.withUiStore {
            try await aSharedErrorShowsOnlyInTheFrontWindow(in: $0)
        }
    }

    /// The test over the app's own store of the error the alerts show.
    private func aSharedErrorShowsOnlyInTheFrontWindow(in uiStore: UiStore)
        async throws
    {
        let size = NSSize(width: 600, height: 400)
        try await SnapshotTestSupport.withHostedWindow(
            Window(uiStore: uiStore, kind: .settings, modals: modals),
            size: size
        ) { back, _ in
            back.identifier = ErrorAlertWindow.settings.identifier
            try await SnapshotTestSupport.withHostedWindow(
                Window(uiStore: uiStore, kind: .main, modals: modals),
                size: size
            ) { front, _ in
                front.identifier = ErrorAlertWindow.main.identifier
                uiStore.showError("Could not reach the cloud.")
                try await SnapshotTestSupport.untilWindows {
                    front.attachedSheet != nil
                }
                try await Wait.nextIdle(
                    before: ContinuousClock.now.advanced(
                        by: HangGuard.duration
                    ),
                    file: #filePath,
                    line: #line
                )
                #expect(autoreleasepool { back.attachedSheet } == nil)

                uiStore.showError(
                    DisplayError(line: "Could not save the window position."),
                    in: .settings
                )
                // Once the person dismisses the first error, the second's
                // alert shows in the window it belongs to.
                let first = try #require(uiStore.error(in: .main))
                uiStore.dismissError(first.id)
                try await SnapshotTestSupport.untilWindows {
                    back.attachedSheet != nil && front.attachedSheet == nil
                }
                let second = try #require(uiStore.error(in: .settings))
                uiStore.dismissError(second.id)
                try await SnapshotTestSupport.untilWindows {
                    back.attachedSheet == nil
                }
            }
        }
    }
}
