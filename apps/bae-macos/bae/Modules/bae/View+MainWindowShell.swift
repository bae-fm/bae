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
