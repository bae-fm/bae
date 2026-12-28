import AppKit
import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import MacComponents
import SwiftUI
import Testing

@testable import Fixtures
@testable import MacServices
@testable import ShotsHarness
@testable import bae
@testable import baeAppTestSupport
@testable import baeTestSupport

/// Where the main window's title bar leaves its room for the window's
/// buttons, which macOS puts at the side that the title bar starts from.
@MainActor
@Suite("MacTitleBar's room for the window buttons")
struct MacTitleBarRoomTests {
    @Test(
        "the title bar leaves its room for the buttons at their side",
        arguments: LayoutDirection.allCases,
        LayoutDirection.allCases
    )
    func theRoomForTheButtonsIsAtTheirSide(
        titleBar: LayoutDirection,
        layout: LayoutDirection
    ) async throws {
        try await withBar(
            titleBar: titleBar,
            layout: layout,
            moving: true
        ) { bar in
            let tabs = try bar.element("Library")
                .union(bar.element("Import"))
            // The tabs' edges are rounded to whole pixels.
            #expect(abs(tabs.midX - bar.width / 2) <= 0.5)

            // The person's menu is the last thing in the bar.
            let menu = try bar.element("Your menu")
            let fromTheTrailingEdge =
                layout == .leftToRight ? bar.width - menu.maxX : menu.minX
            let room = titleBar == layout ? ThemeSpace.edge : 80
            #expect(fromTheTrailingEdge == room)

            // The search field ends before the person's menu, and the search
            // card hangs from where the bar says the field is.
            let activity = try bar.element(
                localizedCoreString("core.activity.title")
            )
            #expect(
                bar.fieldTrailingInset
                    == room + menu.width + activity.width + 2
                    * ThemeSpace.group
            )
            // The field ends short of the tabs, whose end is this far from
            // the window's trailing edge.
            #expect(
                bar.fieldTrailingInset + bar.fieldWidth
                    <= (bar.width - tabs.width) / 2
            )
        }
    }

    @Test("a hidden Activity button leaves the search field's width alone")
    func theActivityButtonLeavesTheFieldsWidth() async throws {
        var widths: [CGFloat] = []
        for moving in [false, true] {
            try await withBar(
                titleBar: .leftToRight,
                layout: .leftToRight,
                moving: moving
            ) { bar in
                widths.append(bar.fieldWidth)
            }
        }
        #expect(widths[0] == widths[1])
    }

    /// What a test reads of a hosted title bar.
    private struct HostedBar {
        let width: CGFloat
        /// Where the bar says its search field ends, from the window's
        /// trailing edge, and how wide it says the field is.
        let fieldTrailingInset: CGFloat
        let fieldWidth: CGFloat
        let nodes: [AccessibilityTree.Node]

        func element(_ name: String) throws -> CGRect {
            let named = nodes.filter { $0.names.contains(name) }
            try #require(named.count == 1, "\(named.count) named \(name)")
            return named[0].frame
        }
    }

    /// Hosts the bar in the narrowest window, where its parts have the least
    /// room, with bytes moving where `moving`, which shows the Activity button.
    private func withBar(
        titleBar: LayoutDirection,
        layout: LayoutDirection,
        moving: Bool,
        _ body: (HostedBar) throws -> Void
    ) async throws {
        let direction = TitleBarDirection()
        direction.layoutDirection = titleBar
        let size = NSSize(
            width: MainWindow.minSize.width,
            height: MacTitleBar.height
        )
        let measurements = TitleBarMeasurements()
        let bar = MacTitleBar(
            search: TitleBarSearch(),
            measurements: measurements
        )
        .environment(direction)
        // The person's menu ends the bar once the sync state is read.
        .environment(PreviewData.syncStatus(hasCloudHome: true))
        .environment(
            SyncActivityStore(
                indicator: BridgeSyncIndicator(
                    ring: moving ? .turns : nil,
                    held: false,
                    metadataWaiting: false,
                    failure: nil,
                    fullDisk: nil
                )
            )
        )
        .environment(\.layoutDirection, layout)

        try await AppHostedWindow.with(bar, in: .mainWindow, size: size) {
            window,
            _ in
            let nodes =
                try AccessibilityTree.read(
                    of: window,
                    subject: "the title bar"
                )
                .nodes
            let place = try #require(measurements.searchFieldPlace)
            try body(
                HostedBar(
                    width: size.width,
                    fieldTrailingInset: place.trailingInset,
                    fieldWidth: place.width.points,
                    nodes: nodes
                )
            )
        }
    }
}
