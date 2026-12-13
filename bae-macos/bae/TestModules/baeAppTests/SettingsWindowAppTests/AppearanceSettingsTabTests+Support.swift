import AppKit
import ApplicationServices
import BaeKit
import BaeKitConcurrency
import BaeKitServices
import BaeKitStore
import SwiftUI
import Testing

@testable import BaeKitViews
@testable import MacComponents
@testable import MacServices
@testable import SettingsWindow
@testable import ShotsHarness
@testable import bae
@testable import baeAppTestSupport
@testable import baeTestSupport

/// The window, input and budget helpers the Appearance tests share.
extension AppearanceSettingsTabTests {
    func withSettings(
        decorate: (MacSettingsWindow) -> some View,
        body: (NSWindow, NSView) async throws -> Void
    ) async throws {
        let service = try await GridHost.service()
        let checkForUpdates =
            GridHost.delegate.requiredApplicationServices
            .checkForUpdatesViewModel
        let settings = MacSettingsWindow(
            checkForUpdatesViewModel: checkForUpdates,
            onResetDevice: {},
            onRestoreFromCode: {},
            onRenameLibrary: {},
            onRemoveLibrary: {}
        )
        let content = decorate(settings).environment(SettingsNavigation())
        try await GridHost.alone {
            try await SnapshotTestSupport.withHostedWindow(
                service.installEnvironment(content),
                size: NSSize(width: 690, height: 600),
                styleMask: [
                    .titled, .closable, .miniaturizable, .resizable,
                    .fullSizeContentView,
                ]
            ) { window, host in
                window.identifier = ErrorAlertWindow.settings.identifier
                try await putOnDisplay(window)
                try await body(window, host)
            }
        }
    }

    func clickPane(_ name: String, in window: NSWindow) throws {
        let tree = try AccessibilityTree.read(of: window, subject: "Settings")
        let button = try #require(
            tree.nodes.first {
                $0.role == kAXButtonRole && $0.controlName == name
            }
        )
        try HostedInput.click(at: button.center(in: window), in: window)
    }

    func putOnDisplay(_ window: NSWindow) async throws {
        let display = try await GridHost.display()
        let area = try display.visibleFrame()
        window.setFrameTopLeftPoint(NSPoint(x: area.minX, y: area.maxY))
    }

    func detailClickPoint(
        _ detail: BridgeAlbumHeadDetail,
        host: NSView,
        window: NSWindow
    ) throws -> NSPoint {
        let radio = try #require(detailRadio(detail, in: host))
        let frame = window.convertFromScreen(radio.accessibilityFrame())
        try #require(!frame.isEmpty)
        #expect(!radio.isAccessibilitySelected())
        return NSPoint(x: frame.midX, y: frame.midY)
    }

    func expectWorkWithinBudget(_ counter: ViewWorkCounter) {
        let over = WorkBudgets.overBudget(.changeAlbumDetail, counter: counter)
        #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
    }

    func detailRadio(_ detail: BridgeAlbumHeadDetail, in host: NSView)
        -> NSAccessibilityElement?
    {
        SnapshotTestSupport.descendants(of: host)
            .compactMap { $0 as? MacRadioGroupAccessibility.RadioGroupView }
            .first { $0.accessibilityLabel() == "Detail" }?
            .accessibilityChildren()?
            .compactMap { $0 as? NSAccessibilityElement }
            .first { $0.accessibilityLabel() == detail.title }
    }
}
