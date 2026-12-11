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
            if let appService = appDelegate.appService {
                appService.installEnvironment(MacStorageWindow())
                    .environment(
                        \.openSettingsWindow,
                        OpenSettingsWindowAction {
                            appDelegate.showSettingsWindow(nil)
                        }
                    )
            }
            else {
                StorageManagerNoLibrary()
            }
        }
        .errorAlert(appDelegate.uiStore, in: .storageManager)
        .countsLayout(countsBody)
    }
}

/// The Storage Manager window with no library open: its toolbar controls,
/// each off, over the message that says why.
struct StorageManagerNoLibrary: View {
    @CountsBody(StorageManagerNoLibrary.self)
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
        .modifier(
            MacStorageToolbar(
                filter: .constant(.all),
                search: .constant(""),
                inspectorPresented: .constant(false),
                off: true
            )
        )
        .countsLayout(countsBody)
    }
}
