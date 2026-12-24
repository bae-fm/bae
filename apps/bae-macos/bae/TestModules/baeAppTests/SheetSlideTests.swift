import AppKit
import SwiftUI
import Testing

@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeTestSupport

/// The test host's sheets open and close with no slide
/// (`AppHost.register`).
@MainActor
@Suite("Sheets without a slide")
struct SheetSlideTests {
    /// AppKit slides a sheet inside the call that opens or closes it, in a run
    /// loop mode of its own, which it runs once for each step of the slide. A
    /// slide of no length has one step. A slide of AppKit's own length has a
    /// step for each frame of the display, and AppKit names the mode anew when
    /// the count is zero.
    @Test("a sheet opens and closes in one step", AppHost.foreground)
    func sheetTakesOneStep() async throws {
        try await SnapshotTestSupport.withHostedWindow(
            Color.clear,
            size: NSSize(width: 600, height: 400)
        ) { window, _ in
            let sheet = NSPanel(
                contentRect: NSRect(x: 0, y: 0, width: 300, height: 120),
                styleMask: [.titled],
                backing: .buffered,
                defer: false
            )
            sheet.isReleasedWhenClosed = false
            let opening = Self.slideSteps {
                window.beginSheet(sheet, completionHandler: nil)
            }
            #expect(autoreleasepool { window.attachedSheet } === sheet)
            let closing = Self.slideSteps { window.endSheet(sheet) }
            #expect(autoreleasepool { window.attachedSheet } == nil)
            #expect(opening == 1)
            #expect(closing == 1)
        }
    }

    /// How many times the main run loop ran in the mode of AppKit's window
    /// slides while `change` ran.
    ///
    /// Apple does not document the mode's name. No documented way shows
    /// whether a sheet slid: AppKit posts the same sheet notifications for a
    /// slide of either length, and the time `change` takes grows with the
    /// Mac's load.
    private static func slideSteps(_ change: () -> Void) -> Int {
        var steps = 0
        let observer = CFRunLoopObserverCreateWithHandler(
            nil,
            CFRunLoopActivity.entry.rawValue,
            true,
            0
        ) { _, _ in steps += 1 }
        CFRunLoopAddObserver(
            CFRunLoopGetMain(),
            observer,
            CFRunLoopMode("_NSMoveTimerRunLoopMode" as CFString)
        )
        defer { CFRunLoopObserverInvalidate(observer) }
        autoreleasepool(invoking: change)
        return steps
    }
}
