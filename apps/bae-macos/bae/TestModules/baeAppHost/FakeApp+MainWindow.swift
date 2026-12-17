import AppKit
import BaeKit
import BaeKitViews
import Combine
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
        filePanels: any FilePanelPresenter,
        debounceClock: any Clock<Duration>
    ) -> HostingWindowController {
        let service = service
        let uiStore = service.mainAppMenuTarget.uiStore
        let searchFocusRequests = PassthroughSubject<Void, Never>()
        let content = MainWindowChrome { MacMainWindowContainer() }
            .layerEnvironment {
                service.installEnvironment($0)
                    .environment(\.debounceClock, debounceClock)
            }
            .mainWindowErrorsAndAppearance(uiStore)
            .mainWindowPreviewEnvironment(
                searchFocusRequests: searchFocusRequests
            )
            .mainWindowShell(
                motionRecorder: motionRecorder,
                filePanels: filePanels,
                modalWindows: modalWindows
            )
        return MainWindowController(
            appDelegate: nil,
            library: { service.mainAppMenuTarget },
            libraryIsVisible: { true },
            searchFocusRequests: searchFocusRequests,
            limits: .library,
            content: content,
            onClose: {}
        )
    }
}
