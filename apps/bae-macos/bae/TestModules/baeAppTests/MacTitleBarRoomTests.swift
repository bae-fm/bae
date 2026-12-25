import AppKit
import BaeKit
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
        let direction = TitleBarDirection()
        direction.layoutDirection = titleBar
        let size = NSSize(width: 1_100, height: MacTitleBar.height)
        var fieldPlace: SearchFieldPlace?
        let bar = MacTitleBar(
            searchText: .constant(""),
            searchFieldPlace: Binding(
                get: { fieldPlace },
                set: { fieldPlace = $0 }
            )
        )
        .environment(direction)
        // The person's menu ends the bar once the sync state is read.
        .environment(PreviewData.syncStatus(hasCloudHome: true))
        .environment(\.layoutDirection, layout)

        try await AppHostedWindow.with(bar, in: .stores, size: size) {
            window,
            _ in
            let nodes =
                try AccessibilityTree.read(
                    of: window,
                    subject: "the title bar"
                )
                .nodes
            func element(_ name: String) throws -> CGRect {
                let named = nodes.filter { $0.names.contains(name) }
                try #require(named.count == 1, "\(named.count) named \(name)")
                return CGRect(
                    x: named[0].x,
                    y: named[0].y,
                    width: named[0].width,
                    height: named[0].height
                )
            }
            let tabs = try element("Library").union(element("Import"))
            // The tabs' edges are rounded to whole pixels.
            #expect(abs(tabs.midX - size.width / 2) <= 0.5)

            // The person's menu is the last thing in the bar.
            let menu = try element("Your menu")
            let fromTheTrailingEdge =
                layout == .leftToRight ? size.width - menu.maxX : menu.minX
            let room = titleBar == layout ? ThemeSpace.edge : 80
            #expect(fromTheTrailingEdge == room)

            // The search field ends before the person's menu, and the search
            // card hangs from where the bar says the field is.
            let place = try #require(fieldPlace)
            #expect(
                place.field.trailingInset
                    == room + menu.width + ThemeSpace.group
            )
        }
    }
}
