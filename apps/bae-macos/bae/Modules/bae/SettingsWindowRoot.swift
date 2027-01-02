import BaeKit
import BaeKitViews
import MacComponents
import SettingsWindow
import SwiftUI

/// The Settings window's content. A `View` so Observation tracks its
/// `appService` read and it re-renders once the library opens.
struct SettingsWindowRoot: View {
    @CountsBody(SettingsWindowRoot.self)
    private var countsBody

    let appDelegate: AppDelegate
    let checkForUpdatesViewModel: CheckForUpdatesViewModel

    var body: some View {
        Group {
            if let appService = appDelegate.sideWindowsService {
                appService.installEnvironment(
                    MacSettingsWindow(
                        checkForUpdatesViewModel: checkForUpdatesViewModel,
                        onResetDevice: { cause, from in
                            appDelegate.presentDeviceReset(
                                libraryId: appService.libraryId,
                                from: from,
                                cause: .syncStopped(cause)
                            )
                        },
                        onRestoreFromCode: { warning in
                            appDelegate.presentDeviceRestore(
                                libraryId: appService.libraryId,
                                warning: warning
                            )
                        },
                        onRenameLibrary: {
                            appDelegate.libraryRename.present(over: appService)
                        },
                        onRemoveLibrary: { appDelegate.closeLibrary() }
                    )
                    .onAppear { appService.reportScreen(.settings) }
                )
                // The pages are one library's, so another library builds
                // them anew.
                .id(ObjectIdentifier(appService))
            }
            else {
                MacContentUnavailable(
                    title: "No library loaded",
                    description: "Open a library first to access settings"
                )
                .frame(
                    width: NoLibraryPlaceholder.width,
                    height: NoLibraryPlaceholder.height
                )
                .errorAlert(appDelegate.uiStore, in: .settings)
            }
        }
        .countsLayout(countsBody)
    }
}

/// A window's "No library loaded" placeholder.
enum NoLibraryPlaceholder {
    static let width: CGFloat = 300
    static let height: CGFloat = 200
}
