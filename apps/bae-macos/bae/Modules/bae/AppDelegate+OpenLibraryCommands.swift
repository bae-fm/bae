import BaeKit
import BaeKitServices
import BaeKitViews
import MacComponents
import MacServices

/// The main menu's commands that act on the open library and leave it open
/// under the same name. The menu disables them while no library is open.
extension AppDelegate {
    func syncNow() {
        guard let appService else {
            preconditionFailure("Sync Now is disabled without a library")
        }
        appService.triggerSync()
    }

    /// Opens the library's folder in Finder through the main window's
    /// `panels`, and says why when Finder does not show it.
    func revealLibraryInFinder(through panels: any FilePanelPresenter) {
        guard let appService else {
            preconditionFailure("Reveal Library is disabled without a library")
        }
        let path = appService.libraryPath
        if let failure = panels.openInFinder(folderAt: path) {
            uiStore.showError(failure.line)
        }
    }

    func copyLibraryId() {
        guard let appService else {
            preconditionFailure("Copy Library ID is disabled without a library")
        }
        if !Pasteboard.copy(appService.libraryId, to: pasteboard) {
            uiStore.showError(.copyRefused)
        }
    }
}
