import AppKit
import SwiftUI
import Testing

@testable import MacComponents
@testable import MacServices
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeTestSupport

/// The person drags the window's edge while a sheet that sizes itself to the
/// window is open. The sheet follows the window's size, and no view code runs
/// at any step of the drag: neither the window's content, which presents the
/// sheets, nor the sheet's.
@MainActor
@Suite("A live resize of the window under a sheet")
struct SheetStackResizeTests {
    private static let size = NSSize(width: 900, height: 700)

    /// A sheet 100 points smaller than the window each way.
    nonisolated private static func sheetSize(in window: CGSize) -> CGSize {
        CGSize(width: window.width - 100, height: window.height - 100)
    }

    @Test(
        "Resizing the window resizes the sheet and runs no view code",
        AppHost.foreground
    )
    func resizeBuildsNoContent() async throws {
        let builds = WorkCount()
        let windowBuilds = WorkCount()
        let uiStore = UiStore()
        uiStore.presentSheet(size: Self.sheetSize(in:)) { _ in
            CountedContent(builds: builds, onClose: {})
        }
        let content = CountedWindow(builds: windowBuilds)
            .environment(uiStore)
        try await SnapshotTestSupport.withHostedWindow(
            content,
            size: Self.size
        ) { window, _ in
            try await SnapshotTestSupport.untilSheet(on: window, attached: true)
            let sheet = try #require(window.attachedSheet)
            #expect(
                await sized(sheet, on: window),
                "the sheet is \(sheet.contentLayoutRect.size), limits \(sheet.contentMinSize) to \(sheet.contentMaxSize), frame \(sheet.frame), on a window of \(window.frame.size), not \(Self.sheetSize(in: window.frame.size))"
            )
            let before = builds.value
            let windowBefore = windowBuilds.value
            try await HostedResize.narrow(window, steps: 1, stride: 300)
            #expect(window.frame.width < Self.size.width)
            #expect(await sized(sheet, on: window))
            try await HostedResize.shorten(window, steps: 1, stride: 120)
            #expect(window.frame.height < Self.size.height)
            #expect(
                await sized(sheet, on: window),
                "after the resize, the sheet is \(sheet.contentLayoutRect.size), limits \(sheet.contentMinSize) to \(sheet.contentMaxSize), frame \(sheet.frame), parent frame \(window.frame), on a window of \(window.frame.size), not \(Self.sheetSize(in: window.frame.size))"
            )
            #expect(
                builds.value == before,
                "the sheet's content was built \(builds.value - before) times during the resize"
            )
            #expect(
                windowBuilds.value == windowBefore,
                "the window's content was built \(windowBuilds.value - windowBefore) times during the resize"
            )
            uiStore.dismissAllSheets()
            try await SnapshotTestSupport.untilSheet(
                on: window,
                attached: false
            )
        }
    }

    /// Whether `sheet` takes its size on `window` within the hang guard.
    private func sized(_ sheet: NSWindow, on window: NSWindow) async -> Bool {
        await SnapshotTestSupport.windowsHold {
            sheet.contentLayoutRect.size
                == Self.sheetSize(in: window.frame.size)
        }
    }
}

/// The window's content, which presents the store's sheets.
private struct CountedWindow: View {
    let builds: WorkCount

    var body: some View {
        builds.counting(
            Color.clear
                .frame(maxWidth: .infinity, maxHeight: .infinity)
                .sheetStack()
        )
    }
}

/// A sheet's content as an app sheet holds it: a closure, which SwiftUI
/// cannot compare, so any new copy of the view builds its body again.
private struct CountedContent: View {
    let builds: WorkCount
    let onClose: () -> Void

    var body: some View {
        builds.counting(Color.blue)
            .background { DisableSheetAnimation() }
    }
}
