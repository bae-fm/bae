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
            let target = try await GridHost.library()
            let original = target.configStore.config.albumHeadDetail
            let next: BridgeAlbumHeadDetail = original == .less ? .more : .less
            try await Wait.untilLaidOut(host) {
                detailRadio(next, in: host) != nil
            }
            let radio = try #require(detailRadio(next, in: host))
            let frame = window.convertFromScreen(radio.accessibilityFrame())
            try #require(!frame.isEmpty)
            #expect(!radio.isAccessibilitySelected())

            let result: Result<Void, Error>
            do {
                counter.startInteraction()
                try HostedInput.click(
                    at: NSPoint(x: frame.midX, y: frame.midY),
                    in: window
                )
                try await Wait.until(
                    "the library to report the new Detail setting"
                ) {
                    target.configStore.config.albumHeadDetail == next
                }
                try await Wait.untilLaidOut(host) {
                    detailRadio(next, in: host)?.isAccessibilitySelected()
                        == true
                }
                let over = WorkBudgets.overBudget(
                    .changeAlbumDetail,
                    counter: counter
                )
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
                result = .success(())
            }
            catch {
                result = .failure(error)
            }
            try await target.library.setAlbumHeadDetail(original)
            try await Wait.until("the original Detail setting") {
                target.configStore.config.albumHeadDetail == original
            }
            try result.get()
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
