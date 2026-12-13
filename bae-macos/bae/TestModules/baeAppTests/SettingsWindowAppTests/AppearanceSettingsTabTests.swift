import AppKit
import BaeKit
import BaeKitServices
import BaeKitViews
import SwiftUI
import Testing

@testable import SettingsWindow
@testable import ShotsHarness
@testable import bae
@testable import baeAppTestSupport
@testable import baeTestSupport

@MainActor
struct AppearanceSettingsTabTests {
    @Test("Clicking another Detail choice changes the library's setting")
    func clickingChangesDetail() async throws {
        let counter = ViewWorkCounter()
        try await AppHostedView.open(
            AppearanceSettingsTab().environment(\.viewWorkCounter, counter),
            size: NSSize(width: 520, height: 460)
        ) { window, host in
            let service = try await GridHost.service()
            let target = service.mainAppMenuTarget
            let display = try await GridHost.display()
            let area = try display.visibleFrame()
            window.setFrameOrigin(
                NSPoint(x: area.minX, y: area.maxY - window.frame.height)
            )
            let original = target.configStore.config.albumHeadDetail
            let next: BridgeAlbumHeadDetail = original == .less ? .more : .less
            try await Wait.untilSettled(
                "Appearance to show the current Detail setting",
                window: window,
                core: service
            ) {
                let selected = detailRadio(original, in: host)
                return selected?.isAccessibilitySelected() == true
                    && detailRadio(next, in: host) != nil
            }
            let radio = try #require(detailRadio(next, in: host))
            let frame = window.convertFromScreen(radio.accessibilityFrame())
            try #require(!frame.isEmpty)
            #expect(!radio.isAccessibilitySelected())

            do {
                counter.startInteraction()
                try HostedInput.click(
                    at: NSPoint(x: frame.midX, y: frame.midY),
                    in: window
                )
                try await Wait.untilSettled(
                    "Appearance to show the saved Detail setting",
                    window: window,
                    core: service
                ) {
                    let selected = detailRadio(next, in: host)
                    return target.configStore.config.albumHeadDetail == next
                        && selected?.isAccessibilitySelected() == true
                }
                let over = WorkBudgets.overBudget(
                    .changeAlbumDetail,
                    counter: counter
                )
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
            catch {
                Issue.record(error)
            }
            try await target.library.setAlbumHeadDetail(original)
            try await Wait.until("the original Detail setting") {
                target.configStore.config.albumHeadDetail == original
            }
        }
    }

    private func detailRadio(_ detail: BridgeAlbumHeadDetail, in host: NSView)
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
