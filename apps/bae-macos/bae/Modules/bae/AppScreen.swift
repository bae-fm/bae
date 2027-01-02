import BaeKit
import BaeKitServices
import Foundation
import WelcomeScreen

/// What the main window shows: what it waits on, a library's recovery after
/// it couldn't open or sync, or the window's home.
enum AppScreen {
    case loading(LoadingWork)
    /// Nothing else is up: the open library when one is open, else the
    /// welcome. Whether a library is open decides which, so the window can't
    /// show the welcome over an open library or ask for the library without
    /// one.
    case home
    /// The person chose the reset of this device's copy of the library,
    /// which `cause` makes unusable, and can confirm it here. The reset loads
    /// the library again `from` where it is stored.
    case resetRequired(
        libraryId: String,
        from: BridgeStoredAt,
        cause: MacWelcomeReset.Cause
    )
    /// Another of the person's devices replaced their keys; the library is
    /// closed and the person restores it with their current restore code. The
    /// screen says `warning`, what the restore does to this Mac's copy.
    case restoreRequired(libraryId: String, warning: BridgeMessage)
    /// A reset of this device's copy stopped partway, and finishing it
    /// failed; finishing tries again.
    case resetUnfinished(libraryId: String, from: BridgeStoredAt)
    /// A restore of this device's copy stopped partway. Core finishes it from
    /// what it kept as the library opens; once that stopped, the person's
    /// current restore code finishes it.
    case restoreUnfinished(RestoreFinishing)
    case keychainLocked(libraryId: String)

    /// What the loading screen waits on, which it names while no step of it
    /// runs.
    enum LoadingWork {
        /// Reading which libraries this Mac holds, at launch.
        case findingLibraries
        /// A setup call before any library is open: the debug app's dev
        /// reset.
        case settingUp
        case opening
        /// Closing the open library, with the steps of the close.
        case closing(LibraryClosingSteps)
        /// Resetting this device's copy of a library, with the steps of the
        /// reset, which loads the library `from` where it is stored.
        case resetting(DeviceResetSteps, from: BridgeStoredAt)

        /// The close the screen follows; nil when it waits on other work.
        var closingSteps: LibraryClosingSteps? {
            if case .closing(let steps) = self {
                steps
            }
            else {
                nil
            }
        }

        /// The reset the screen follows; nil when it waits on other work.
        var resetSteps: DeviceResetSteps? {
            if case .resetting(let steps, _) = self {
                steps
            }
            else {
                nil
            }
        }

        /// What the screen says it waits on.
        var title: String {
            switch self {
            case .findingLibraries:
                String(
                    localized: "Finding your libraries…",
                    comment:
                        "Loading screen at launch, while bae reads which libraries this Mac holds."
                )
            case .settingUp:
                String(
                    localized: "Setting up the library…",
                    comment:
                        "Loading screen while a setup call runs, before it reports its first step."
                )
            case .opening:
                String(
                    localized: "Opening the library…",
                    comment:
                        "Loading screen while a library opens and no step of the open is running."
                )
            case .closing:
                String(
                    localized: "Closing the library…",
                    comment:
                        "Loading screen while the open library closes, before the close reports its first step."
                )
            case .resetting(_, let from):
                bridgeResetWords(from: from).running.localizedLine
            }
        }
    }
}
