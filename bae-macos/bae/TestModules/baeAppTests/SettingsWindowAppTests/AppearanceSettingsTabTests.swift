import AppKit
import BaeKit
import BaeKitServices
import BaeKitViews
import SwiftUI
import Testing

@testable import MacServices
@testable import SettingsWindow
@testable import ShotsHarness
@testable import baeAppTestSupport
@testable import baeTestSupport

@MainActor
struct AppearanceSettingsTabTests {
    @Test(
        "Detail selects the pending value and restores the stored value after a refusal"
    )
    func selectionFollowsPendingWrite() async throws {
        let (resume, write) = AsyncStream<Void>.makeStream()
        defer { write.finish() }
        let library = Library(setAlbumHeadDetail: { _ in
            for await _ in resume {
                throw BridgeError.Diagnostic(
                    category: .internal,
                    detail: "Test write refused"
                )
            }
        })
        let uiStore = UiStore()
        let size = NSSize(width: 520, height: 460)
        try await SnapshotTestSupport.withHostedWindow(
            AppearanceSettingsTab()
                .environment(PreviewData.configStore())
                .environment(library)
                .environment(uiStore),
            size: size
        ) { _, host in
            try await SnapshotTestSupport.settle(host)
            let more = try #require(detailRadio(.more, in: host))
            #expect(!more.isAccessibilitySelected())
            #expect(more.accessibilityPerformPress())
            try await SnapshotTestSupport.settle(host)
            try #require(more.isAccessibilitySelected())

            write.yield()
            try await Wait.until { uiStore.error(in: .settings) != nil }
            try await Wait.untilLaidOut(host) {
                !more.isAccessibilitySelected()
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
