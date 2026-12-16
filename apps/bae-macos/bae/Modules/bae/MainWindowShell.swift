import AppKit
import BaeKit
import BaeKitStore
import BaeKitViews
import MacComponents
import MacServices
import SwiftUI

extension View {
    /// What the primary window gives its content for errors and looks: the
    /// error alert of the main window and the app's appearance.
    func mainWindowErrorsAndAppearance(_ uiStore: UiStore) -> some View {
        self
            .errorAlert(uiStore, in: .main)
            .appAppearance()
    }

    /// What the primary window gives the content it hosts: the answers to
    /// alignment questions, the recorder and the file panels' presenter, which
    /// reach the content's views and every layer they present, and the modal
    /// windows.
    func mainWindowShell(
        motionRecorder: MotionRecorderHandle?,
        filePanels: any FilePanelPresenter,
        modalWindows: ModalWindows
    ) -> ModalHosted<some View> {
        self
            .stoppingAlignmentQuestions()
            .layerEnvironment { content in
                content.motionRecorder(motionRecorder)
                    .environment(\.filePanels, filePanels)
            }
            .modalWindows(modalWindows)
    }
}

extension NSWindow {
    /// Sets up the primary window: the title bar shows only the window
    /// buttons, the window takes `limits` and has no title (AppKit's default
    /// is "Untitled"), and the error alert finds it as the main window.
    func configureAsMainWindow(limits: MainWindowLimits) {
        showOnlyWindowButtons()
        limits.apply(to: self)
        title = ""
        identifier = ErrorAlertWindow.main.identifier
    }
}
