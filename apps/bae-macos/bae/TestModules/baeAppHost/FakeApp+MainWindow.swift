import AppKit
import BaeKit
import BaeKitViews
import MacComponents
import SwiftUI

@testable import MacServices
@testable import bae
@testable import baeAppTestSupport

extension FakeApp {
    /// The primary window over this fake core's library: the content the
    /// primary window shows once a library is open, with the window's size
    /// limits and the recorder and file panels a test gives it. The window is
    /// of the test's own, not the started bae's.
    func mainWindow(
        motionRecorder: MotionRecorderHandle?,
        filePanels: any FilePanelPresenter
    ) -> HostingWindowController {
        let service = service
        let uiStore = service.mainAppMenuTarget.uiStore
        let content = MainWindowChrome { MacMainWindowContainer() }
            .layerEnvironment { service.installEnvironment($0) }
            .mainWindowErrorsAndAppearance(uiStore)
            .mainWindowPreviewEnvironment()
            .mainWindowShell(
                motionRecorder: motionRecorder,
                filePanels: filePanels,
                modalWindows: modalWindows
            )
        let controller = HostingWindowController(
            content: content,
            contentSize: MainWindowLimits.library.openingSize,
            sizing: [],
            bridging: [],
            onClose: {}
        )
        guard let window = controller.window else {
            preconditionFailure("the primary window controller has its window")
        }
        window.configureAsMainWindow(limits: .library)
        return controller
    }
}
