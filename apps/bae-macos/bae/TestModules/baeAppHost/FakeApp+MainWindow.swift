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
    /// A library window over this fake core's library: the content the
    /// primary window shows once a library is open, with the window's size
    /// limits and the recorder and file panels a test gives it, laid out in
    /// `layoutDirection`. The window is of the test's own, not the started
    /// bae's, and has no app session, so it takes none of the File menu's
    /// session commands.
    func mainWindow(
        layoutDirection: LayoutDirection,
        motionRecorder: MotionRecorderHandle?,
        filePanels: any FilePanelPresenter,
        debounceClock: any Clock<Duration>
    ) -> HostingWindowController {
        let service = service
        let searchFocusRequests = PassthroughSubject<Void, Never>()
        return LibraryWindowController(
            library: { service.mainAppMenuTarget },
            libraryIsVisible: { true },
            searchFocusRequests: searchFocusRequests,
            limits: .library,
            content: primaryContent(
                MainWindowChrome { MacMainWindowContainer() },
                searchFocusRequests: searchFocusRequests,
                layoutDirection: layoutDirection,
                motionRecorder: motionRecorder,
                filePanels: filePanels,
                debounceClock: debounceClock
            ),
            window: { PointerOutsideWindow(contentViewController: $0) },
            onClose: {}
        )
    }

    /// `content` over this fake core's library, with what the primary window
    /// gives the content it hosts.
    func primaryContent(
        _ content: some View,
        searchFocusRequests: PassthroughSubject<Void, Never>,
        layoutDirection: LayoutDirection = .leftToRight,
        motionRecorder: MotionRecorderHandle?,
        filePanels: any FilePanelPresenter,
        debounceClock: any Clock<Duration>
    ) -> ModalHosted<some View> {
        let service = service
        return
            content
            .layerEnvironment {
                service.installEnvironment($0)
                    .environment(\.debounceClock, DebounceClock(debounceClock))
            }
            .mainWindowErrorsAndAppearance(service.mainAppMenuTarget.uiStore)
            .mainWindowPreviewEnvironment(
                searchFocusRequests: searchFocusRequests
            )
            .environment(\.layoutDirection, layoutDirection)
            .mainWindowShell(
                motionRecorder: motionRecorder,
                filePanels: filePanels,
                modalWindows: modalWindows
            )
    }
}
