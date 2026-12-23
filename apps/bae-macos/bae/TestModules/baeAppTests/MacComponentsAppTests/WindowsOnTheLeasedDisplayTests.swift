import AppKit
import BaeKit
import BaeKitViews
import SwiftUI
import Testing

@testable import MacComponents
@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeTestSupport

/// A hosted window and what bae opens over it show wholly on the virtual
/// display that builds leases to the run, where the person at the Mac sees
/// none of them.
@MainActor
@Suite("Windows on the leased display", .serialized)
struct WindowsOnTheLeasedDisplayTests {
    let modals = ModalWindows(
        animates: false,
        bugReporter: BugReports.recording()
    )

    @MainActor
    @Observable
    final class Shown {
        var sheet = false
        var alert = false
    }

    /// Raises a sheet and an alert, each larger than the test's window.
    private struct Raising: View {
        @Bindable
        var shown: Shown

        var body: some View {
            Color.clear
                .macAlert(isPresented: $shown.alert) {
                    (
                        MacAlertWords("Delete this album?"),
                        [MacAlertButton("Keep", role: .cancel)]
                    )
                }
                .sheet(isPresented: $shown.sheet) {
                    Color.clear.frame(width: 300, height: 200)
                        .background { DisableSheetAnimation() }
                }
        }
    }

    /// Expects each window that the app shows wholly on the leased display.
    private func expectWindowsOnDisplay(
        atLeast count: Int,
        sourceLocation: SourceLocation = #_sourceLocation
    ) throws {
        let display = try ShotDisplay.leased().screen().frame
        let windows = autoreleasepool {
            NSApp.windows.filter(\.isVisible)
                .map { (type: "\(type(of: $0))", frame: $0.frame) }
        }
        try #require(
            windows.count >= count,
            "the app shows \(windows)",
            sourceLocation: sourceLocation
        )
        for window in windows {
            // The test raises no sheet once a window is off the display.
            try #require(
                display.contains(window.frame),
                "\(window.type) at \(window.frame) is off \(display)",
                sourceLocation: sourceLocation
            )
        }
    }

    /// The windows that the app shows, by their window numbers.
    private func visibleWindows() -> [Int: String] {
        autoreleasepool {
            Dictionary(
                uniqueKeysWithValues: NSApp.windows.filter(\.isVisible)
                    .map {
                        ($0.windowNumber, "\(type(of: $0)) at \($0.frame)")
                    }
            )
        }
    }

    @Test(
        "a window, its sheet and the alert on the sheet are on the display",
        AppHost.foreground
    )
    func aSheetAndItsAlert() async throws {
        let shown = Shown()
        try await SnapshotTestSupport.withHostedWindow(
            Raising(shown: shown).modalWindows(modals),
            size: NSSize(width: 100, height: 60)
        ) { window, _ in
            try expectWindowsOnDisplay(atLeast: 1)
            shown.sheet = true
            try await SnapshotTestSupport.untilSheet(on: window, attached: true)
            try expectWindowsOnDisplay(atLeast: 2)
            let sheet = try #require(autoreleasepool { window.attachedSheet })
            shown.alert = true
            try await SnapshotTestSupport.untilSheet(on: sheet, attached: true)
            try expectWindowsOnDisplay(atLeast: 3)
        }
    }

    @Test("a window larger than the display fails its test and never shows")
    func aWindowTooLarge() async throws {
        // An alert of an earlier test can leave its glass window visible.
        let before = visibleWindows()
        var opened = false
        await #expect(throws: LeasedDisplay.WindowOffDisplay.self) {
            try await SnapshotTestSupport.withHostedWindow(
                Color.clear,
                size: NSSize(width: ShotDisplay.size.width + 1, height: 60)
            ) { _, _ in opened = true }
        }
        #expect(!opened)
        let shown = visibleWindows().filter { before[$0.key] == nil }
        #expect(shown.isEmpty)
    }

    @Test(
        "a layer's panel and the alert on it are on the display",
        AppHost.foreground
    )
    func aLayerAndItsAlert() async throws {
        let shown = Shown()
        try await SnapshotTestSupport.withHostedWindow(
            Color.clear
                .macLayers([MacLayer(id: "editor") { Raising(shown: shown) }])
                .modalWindows(modals),
            size: NSSize(width: 100, height: 60)
        ) { _, _ in
            try expectWindowsOnDisplay(atLeast: 1)
            let panel = try await LayerPanels.top(modals)
            try expectWindowsOnDisplay(atLeast: 2)
            shown.alert = true
            try await SnapshotTestSupport.untilSheet(on: panel, attached: true)
            try expectWindowsOnDisplay(atLeast: 3)
        }
    }
}
