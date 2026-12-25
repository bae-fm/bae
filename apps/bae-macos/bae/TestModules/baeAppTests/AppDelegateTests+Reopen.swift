import AppKit
import BaeKitViews
import FakeCore
import MacComponents
import Testing

@testable import ShotsHarness
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

extension AppDelegateTests {
    /// Spec, §1.1: opening the app while it runs brings its open windows
    /// forward, which macOS does, and with none open the delegate shows a new
    /// main window.
    @Test(
        "a reopen keeps the open window and replaces a closed one",
        ForegroundTest()
    )
    func launchActivatesAnExistingWindowAndRecreatesAClosedOne() async throws {
        let host = FakeBridgeHost()
        defer { host.line.close() }
        let recorder = MotionRecorder()
        let delegate = delegate(
            over: host,
            makeMainWindow: Self.windowOnTheLeasedDisplay(recorder)
        )
        defer { delegate.mainWindow?.close() }
        delegate.showMainWindow()
        let first = try #require(delegate.mainWindow?.window)
        try await ForegroundTest.activate()
        try await Wait.untilSettled(window: first, core: nil)

        recorder.viewWork.startInteraction()
        // `true` leaves AppKit to bring the open windows forward.
        #expect(
            delegate.applicationShouldHandleReopen(
                NSApp,
                hasVisibleWindows: true
            )
        )
        #expect(delegate.mainWindow?.window === first)
        try await Wait.untilSettled(window: first, core: nil)
        #expect(recorder.viewWork.allWork.isEmpty)

        first.close()
        #expect(delegate.mainWindow == nil)

        recorder.viewWork.startInteraction()
        #expect(
            !delegate.applicationShouldHandleReopen(
                NSApp,
                hasVisibleWindows: false
            )
        )
        let second = try #require(delegate.mainWindow?.window)
        #expect(second !== first)
        try await Wait.untilSettled(window: second, core: nil) {
            second.isKeyWindow
        }
        WorkBudgets.expectWithin(
            .reopenClosedMainWindow,
            counter: recorder.viewWork
        )
        #expect(
            NSApp.windows.filter {
                $0.isVisible && $0.windowController is MainWindowController
            } == [second]
        )
    }

    /// The app's primary window as `showMainWindow` makes it, placed on the
    /// test's display before it shows.
    private static func windowOnTheLeasedDisplay(
        _ recorder: MotionRecorder
    ) -> AppDelegate.MakeMainWindow {
        { delegate, onClose in
            let controller = PrimaryWindow.controller(
                over: delegate,
                recorder: recorder,
                panels: SystemPanel.Asked(),
                onClose: onClose
            )
            // Cascading would move the window off the place it is given.
            controller.shouldCascadeWindows = false
            guard let window = controller.window else {
                preconditionFailure("the primary window has its window")
            }
            window.animationBehavior = .none
            do { try LeasedDisplay.put(window, at: .topLeft) }
            catch { preconditionFailure("\(error)") }
            return controller
        }
    }
}
