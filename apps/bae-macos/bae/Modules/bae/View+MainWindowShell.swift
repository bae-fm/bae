import BaeKit
import BaeKitStore
import BaeKitViews
import MacComponents
import MacServices
import SwiftUI

/// The alert that says bae took in no folder because no library is open. Its
/// own view reads the delegate's flag, so a change runs this body and not the
/// window's.
private struct FolderWithoutLibraryAlert: View {
    @CountsBody(FolderWithoutLibraryAlert.self)
    private var countsBody

    let appDelegate: AppDelegate

    var body: some View {
        Color.clear
            .allowsHitTesting(false)
            .macAlert(
                isPresented: Binding(
                    get: { appDelegate.reportsFolderWithoutLibrary },
                    set: { appDelegate.reportsFolderWithoutLibrary = $0 }
                )
            ) {
                (
                    MacAlertWords(
                        localizedCoreString(
                            "ui.folder_open.no_library.title"
                        ),
                        message: localizedCoreString(
                            "ui.folder_open.no_library"
                        ),
                        statesFailure: true
                    ),
                    [MacAlertButton(String(localized: "OK"))]
                )
            }
            .countsLayout(countsBody)
    }
}

extension View {
    /// Hosts the notice of a folder that `appDelegate` took in none of.
    func folderWithoutLibraryAlert(_ appDelegate: AppDelegate) -> some View {
        background { FolderWithoutLibraryAlert(appDelegate: appDelegate) }
    }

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
