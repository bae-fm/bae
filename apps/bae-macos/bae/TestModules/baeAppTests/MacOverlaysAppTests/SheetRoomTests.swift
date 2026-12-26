import AppKit
import SwiftUI
import Testing

@testable import MacComponents
@testable import MacServices
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeTestSupport

/// SwiftUI puts a sheet's views in its window before AppKit attaches it, and
/// the view that limits a sheet's height still learns the height of the window
/// the sheet hangs from, and each new height of it.
///
/// The test reads the height from the view: macOS 27 keeps a sheet inside its
/// window more tightly than the limit, so the sheet's frame cannot show it.
@MainActor
@Suite("The room under a sheet")
struct SheetRoomTests {
    @Test(
        "The room is the window's height less where the sheet hangs",
        AppHost.foreground
    )
    func roomFollowsTheWindow() async throws {
        let uiStore = UiStore()
        uiStore.presentSheet { _ in
            Color.clear
                .frame(width: 300, height: 200)
                .fitsParentWindow()
        }
        let content = Color.clear
            .frame(maxWidth: .infinity, maxHeight: .infinity)
            .sheetStack()
            .environment(uiStore)
        try await SnapshotTestSupport.withHostedWindow(
            content,
            size: NSSize(width: 900, height: 700)
        ) { window, _ in
            try await SnapshotTestSupport.untilSheet(on: window, attached: true)
            let sheet = try #require(window.attachedSheet)
            let sheetContent = try #require(sheet.contentView)
            let view = try #require(
                SnapshotTestSupport.descendants(of: sheetContent)
                    .compactMap { $0 as? SheetRoom.RoomView }
                    .first
            )
            #expect(
                await SnapshotTestSupport.windowsHold {
                    view.room == window.frame.height - 36
                },
                "the room is \(view.room) on a window of \(window.frame.size)"
            )
            var frame = window.frame
            frame.size.height -= 120
            window.setFrame(frame, display: true)
            #expect(window.frame.height == frame.height)
            #expect(
                await SnapshotTestSupport.windowsHold {
                    view.room == window.frame.height - 36
                },
                "after the resize, the room is \(view.room) on a window of \(window.frame.size)"
            )
            uiStore.dismissAllSheets()
            try await SnapshotTestSupport.untilSheet(
                on: window,
                attached: false
            )
        }
    }
}
