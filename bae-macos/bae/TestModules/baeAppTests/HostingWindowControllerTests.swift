import AppKit
import BaeKit
import BaeKitViews
import SwiftUI
import Testing

@testable import ShotsHarness
@testable import bae
@testable import baeTestSupport

/// A hosted window's lifetime across opens.
@MainActor
@Suite("Hosting window")
struct HostingWindowControllerTests {
    @Test("closing the window tells its owner, which lets it go")
    func closingLetsTheWindowGo() async throws {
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
}

/// Holds a window's controller while it is open, as the app delegate does.
@MainActor
final class WindowOwner {
    var controller: HostingWindowController?
}
