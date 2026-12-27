import AppKit
import BaeKit
import BaeKitStore
import BaeKitViews
import SwiftUI
import Testing

@testable import ShotsHarness
@testable import bae
@testable import baeAppTestSupport
@testable import baeTestSupport

/// A hosted window's lifetime across opens.
@MainActor
@Suite("Hosting window")
struct HostingWindowControllerTests {
    @Test("closing the window tells its owner, which lets it go")
    func closingLetsTheWindowGo() async throws {
        // What SwiftUI lets go once the window has closed goes only while this
        // loop runs.
        await PooledRunLoop.begin()
        defer { PooledRunLoop.end() }
        let owner = WindowOwner()
        weak var released: HostingWindowController?
        let release = autoreleasepool {
            let controller = HostingWindowController(
                content: Text(verbatim: "Window")
                    .modalWindows(
                        ModalWindows(bugReporter: BugReports.recording())
                    ),
                contentSize: CGSize(width: 200, height: 100),
                sizing: [],
                bridging: [],
                onClose: { owner.controller = nil }
            )
            owner.controller = controller
            released = controller
            return Wait.release(of: controller)
        }
        #expect(released != nil)

        autoreleasepool {
            owner.controller?.window?.close()
        }

        #expect(owner.controller == nil)
        try await Wait.until { release.value }
        #expect(released == nil)
    }

    @Test("the window's views read the direction of its title bar")
    func viewsReadTheTitleBarsDirection() async throws {
        let read = Recorded<LayoutDirection?>(nil)
        let controller = HostingWindowController(
            content: TitleBarDirectionReader { direction in
                read.change { $0 = direction }
            }
            .modalWindows(
                ModalWindows(bugReporter: BugReports.recording())
            ),
            contentSize: CGSize(width: 200, height: 100),
            sizing: [],
            bridging: [],
            window: { RightToLeftTitleBarWindow(contentViewController: $0) },
            onClose: {}
        )
        defer { controller.window?.close() }
        controller.window?.contentView?.layoutSubtreeIfNeeded()

        try await Wait.until { read.value == .rightToLeft }
    }
}

/// Passes on the direction of the title bar as a view in the window reads it.
private struct TitleBarDirectionReader: View {
    @Environment(TitleBarDirection.self)
    private var titleBar: TitleBarDirection?

    let onRead: (LayoutDirection?) -> Void

    var body: some View {
        Color.clear
            .onChange(of: titleBar?.layoutDirection, initial: true) {
                _,
                direction in
                onRead(direction)
            }
    }
}

/// Holds a window's controller while it is open, as the app delegate does.
@MainActor
final class WindowOwner {
    var controller: HostingWindowController?
}
