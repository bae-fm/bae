import AppKit
import SwiftUI
import Testing

@testable import BaeKit
@testable import BaeKitViews
@testable import MacComponents
@testable import ShotsHarness
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeTestSupport

/// Where bae's menu opens from its buttons and in a corner of the screen.
@MainActor
@Suite("where bae's menu opens")
struct MacMenuPlaceTests {
    // The board sets a pop-up's menu 31 points before its button's leading
    // edge.

    @Test(
        "a pop-up's menu starts 31 points before its button",
        AppHost.foreground
    )
    func aPlainPopUpsMenuLiesWhereItsBoardSetsIt() async throws {
        try await Self.withOpenPopUp(layoutDirection: .leftToRight) {
            face,
            button in
            #expect(abs(button.minX - face.minX - 31) <= 0.5, "\(face)")
        }
    }

    @Test(
        "from right to left a pop-up's menu ends 31 points past its button",
        AppHost.foreground
    )
    func aPlainPopUpsMenuMirrorsFromTheRight() async throws {
        try await Self.withOpenPopUp(layoutDirection: .rightToLeft) {
            face,
            button in
            #expect(abs(face.maxX - button.maxX - 31) <= 0.5, "\(face)")
        }
    }

    @Test(
        "from right to left an inline menu's value ends at its right edge, and its menu opens under it there",
        AppHost.foreground
    )
    func anInlineMenuReadsFromTheRight() async throws {
        // Full blocks, which draw taller than the arrow and up to the edges
        // of their room.
        let menu = MacInlineMenu("▇▇▇▇") {
            MacMenuItem(verbatim: "First") {}
        }
        try await SnapshotTestSupport.withHostedWindow(
            menu.environment(\.layoutDirection, .rightToLeft),
            size: NSSize(width: 200, height: 60)
        ) { window, host in
            try await SnapshotTestSupport.settle(host)
            let control = try #require(
                try HostedMenus.controls(in: host).first
            )
            let picture = try SnapshotTestSupport.bitmap(
                of: host,
                in: control
            )
            let runs = try picture.inkedColumns()
            let scale = CGFloat(picture.pixelsWide) / control.width
            let arrow = try #require(runs.first)
            let value = try #require(runs.last)
            #expect(
                arrow.rows.count < value.rows.count,
                "the arrow stands to the value's left: \(runs)"
            )
            #expect(
                CGFloat(picture.pixelsWide - 1 - value.columns.upperBound)
                    <= scale,
                "the value ends at the right edge: \(runs)"
            )

            try HostedInput.click(
                at: NSPoint(x: control.midX, y: control.midY),
                in: host
            )
            defer {
                #expect(throws: Never.self) { try HostedMenus.close() }
            }

            let face = try MacMenuTestWindow.face(listing: "First")
            let button = window.convertToScreen(host.convert(control, to: nil))
            #expect(abs(face.maxX - button.maxX) <= 0.5, "\(face) \(button)")
            #expect(face.maxY <= button.minY, "\(face) under \(button)")
        }
    }

    @Test(
        "a long submenu at a lower corner of the screen stays on it, and End shows its last line",
        AppHost.foreground
    )
    func aLongSubmenuAtALowerCornerStaysInTheWindow() throws {
        let window = try MacMenuTestWindow.open()
        defer { window.close() }
        let visible = try LeasedDisplay.area()
        let count = Int(visible.height / MacMenuMetrics.itemHeight) + 2
        let long = (0..<count)
            .map { line in
                MacMenuEntry.item(
                    MacMenuItem(verbatim: "Add to the playlist \(line)") {}
                )
            }
        let session = try #require(
            MacMenuTestWindow.present(
                over: window,
                [.submenu("More", long, nil)],
                placement: .at(
                    NSPoint(x: visible.maxX - 2, y: visible.minY + 2)
                )
            )
        )
        defer { session.close(.byOpener) }

        try HostedInput.dispatch(.downArrow, in: window)
        try HostedInput.dispatch(.rightArrow, in: window)

        let parent = try MacMenuTestWindow.face(listing: "More")
        let submenu = try MacMenuTestWindow.face(
            listing: "Add to the playlist 0"
        )
        #expect(submenu.maxX <= parent.minX + 8, "\(submenu) beside \(parent)")
        #expect(visible.contains(submenu), "\(submenu) in \(visible)")
        try HostedInput.dispatch(.end, in: window)
        let last = try #require(
            OpenMenu.line("Add to the playlist \(count - 1)")
        )
        .accessibilityFrame()
        #expect(
            last.minY >= submenu.minY && last.maxY <= submenu.maxY,
            "\(last) in \(submenu)"
        )
    }

    @Test(
        "a menu that opens on a chosen line far down shows that line",
        AppHost.foreground
    )
    func menuKeepsCurrentRowVisible() throws {
        let window = try MacMenuTestWindow.open()
        defer { window.close() }
        let visible = try LeasedDisplay.area()
        // More lines than the screen shows at once.
        let count = Int(visible.height / MacMenuMetrics.itemHeight) + 20
        let chosen = count - 10
        var answers: [Int] = []
        let session = try #require(
            MacMenuTestWindow.present(
                over: window,
                (0..<count)
                    .map { line in
                        .item(
                            MacMenuItem(verbatim: "Line \(line)") {
                                answers.append(line)
                            }
                        )
                    },
                placement: .over(
                    anchor: NSRect(
                        x: visible.maxX - 130,
                        y: visible.minY + 10,
                        width: 120,
                        height: 24
                    ),
                    chosen: chosen
                )
            )
        )
        defer { session.close(.byOpener) }

        let face = try MacMenuTestWindow.face(listing: "Line \(chosen)")
        let row = try #require(OpenMenu.line("Line \(chosen)"))
            .accessibilityFrame()
        #expect(
            row.minY >= face.minY && row.maxY <= face.maxY,
            "\(row) in \(face)"
        )
        try HostedInput.dispatch(.return, in: window)
        #expect(answers == [chosen])
    }

    /// Opens the menu of a pop-up in a window that reads in
    /// `layoutDirection` with a click, and gives `check` the menu's face and
    /// the button, both on the screen.
    private static func withOpenPopUp(
        layoutDirection: LayoutDirection,
        _ check: (_ face: NSRect, _ button: NSRect) -> Void
    ) async throws {
        let popUp = MacPopUpButton(
            "Share with",
            selection: .constant("Only me")
        ) {
            MacPopUpOption(verbatim: "Off", value: "Off")
            MacPopUpOption(verbatim: "Only me", value: "Only me")
        }
        try await SnapshotTestSupport.withHostedWindow(
            popUp
                .environment(BugReports.recording())
                .environment(\.layoutDirection, layoutDirection),
            size: NSSize(width: 300, height: 100)
        ) { window, host in
            try await SnapshotTestSupport.settle(host)
            let control = try #require(
                try HostedMenus.controls(in: host).first
            )
            try HostedInput.click(
                at: NSPoint(x: control.midX, y: control.midY),
                in: host
            )
            defer {
                #expect(throws: Never.self) { try HostedMenus.close() }
            }
            check(
                try MacMenuTestWindow.face(listing: "Only me"),
                window.convertToScreen(host.convert(control, to: nil))
            )
        }
    }
}
