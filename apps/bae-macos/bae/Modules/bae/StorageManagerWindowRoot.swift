import BaeKit
import BaeKitViews
import MacComponents
import MacServices
import StorageManager
import SwiftUI

/// The Storage Manager window's content. A `View` so Observation tracks its
/// `appService` read and it re-renders once the library opens.
struct StorageManagerWindowRoot: View {
    @CountsBody(StorageManagerWindowRoot.self)
    private var countsBody

    let appDelegate: AppDelegate

    var body: some View {
        Group {
            if let appService = appDelegate.sideWindowsService {
                appService.installEnvironment(MacStorageWindow())
                    .environment(
                        \.openSettingsWindow,
                        OpenSettingsWindowAction {
                            appDelegate.showSettingsWindow(nil)
                        }
                    )
                    // The list, its selection and its actions are one
                    // library's, so another library builds them anew.
                    .id(ObjectIdentifier(appService))
            }
            else {
                MacStorageWindowNoLibrary()
            }
        }
        .errorAlert(appDelegate.uiStore, in: .storageManager)
        .countsLayout(countsBody)
    }
}

/// The Storage Manager window with no library open: its toolbar controls,
/// each off, over the message that says why.
struct MacStorageWindowNoLibrary: View {
    @CountsBody(MacStorageWindowNoLibrary.self)
    private var countsBody

    var body: some View {
        MacContentUnavailable(
            title: "No library loaded",
            description: "Open a library first"
        )
        .frame(
            minWidth: StorageManagerWindowSize.minimumWidth,
            maxWidth: .infinity,
            minHeight: StorageManagerWindowSize.minimumHeight,
            maxHeight: .infinity
        )
        .windowBackground()
        .modifier(MacStorageToolbar(controls: .unavailable))
        .countsLayout(countsBody)
    }
}
