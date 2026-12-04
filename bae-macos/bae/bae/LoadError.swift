import BaeKit
import SwiftUI

/// Why a step the app runs to open, reset, close or remove a library
/// failed, and which step it was. Launch's own problems are `LaunchProblems`,
/// kept apart so neither replaces the other. Each step titles the failure by what failed, wherever
/// the failure shows: the welcome screen, the Activity panel, or the reset
/// screen. The screen's button runs the step again where it can; a step it
/// can't says what the person can do next.
struct LoadError: Equatable {
    enum Step: Equatable {
        /// Opening a library. `offersReset` says whether the failure offers
        /// Reset from cloud in place of Retry: core failed the open with an
        /// error that a reset from the cloud fixes.
        case libraryOpen(offersReset: Bool)
        /// Reading which libraries are on this Mac.
        case libraryList
        /// Closing the open library to restore it over this Mac's copy.
        case restoreClose
        /// Resetting this Mac's copy of a library. `offersSignIn` says whether
        /// the failure offers Sign in again: the provider refused the sign-in
        /// the reset started from.
        case deviceReset(offersSignIn: Bool)
        /// Closing the open library.
        case shutdown
        #if BAE_DEV_RESET
            /// The debug app's `--dev-reset` launch.
            case devReset
        #endif

        /// What failed.
        var title: String {
            switch self {
            case .libraryOpen:
                String(localized: "Could not open")
            case .libraryList:
                localizedCoreString("ui.load_error.library_list.title")
            case .restoreClose:
                localizedCoreString("ui.load_error.restore_close.title")
            case .deviceReset:
                localizedCoreString("ui.load_error.device_reset.title")
            case .shutdown:
                localizedCoreString("ui.load_error.shutdown.title")
            #if BAE_DEV_RESET
                case .devReset:
                    String(localized: "Dev reset failed")
            #endif
            }
        }

        /// What the person can do next, for a step no button on the screen
        /// runs again. A failed open's row offers Retry or Reset from cloud,
        /// and a failed listing or reset offers Retry.
        var advice: String? {
            switch self {
            case .libraryOpen, .libraryList, .deviceReset:
                nil
            case .restoreClose:
                localizedCoreString("ui.load_error.restore_close.advice")
            case .shutdown:
                localizedCoreString("ui.load_error.shutdown.advice")
            #if BAE_DEV_RESET
                case .devReset:
                    String(
                        localized:
                            "Nothing after the failed step ran. Fix what the error names, then run scripts/reset-bae.py again."
                    )
            #endif
            }
        }
    }

    let step: Step
    let error: DisplayError
    /// The library the step ran for, where it ran for one.
    let libraryId: String?

    init(_ step: Step, _ error: DisplayError, libraryId: String? = nil) {
        self.step = step
        self.error = error
        self.libraryId = libraryId
    }

    /// Whether the welcome's notice of this failure offers Retry: making
    /// the same call again can get past it, and the step is one the welcome
    /// runs again, listing this Mac's libraries or resetting the library it
    /// names.
    var offersRetry: Bool {
        guard error.offersRetry else { return false }
        switch step {
        case .libraryList: return true
        case .deviceReset: return libraryId != nil
        case .libraryOpen, .restoreClose, .shutdown: return false
        #if BAE_DEV_RESET
            case .devReset: return false
        #endif
        }
    }

    /// The failure as the Activity panel lists it.
    var problem: AppProblem {
        AppProblem(
            id: .libraryLoad,
            title: step.title,
            advice: step.advice,
            error: error
        )
    }

    /// Fails when core says the error has nothing to show: a cancellation.
    init?(_ step: Step, _ error: any Error, libraryId: String? = nil) {
        guard let error = DisplayError(error) else { return nil }
        self.init(step, error, libraryId: libraryId)
    }

    /// The failed reset of `libraryId`, which offers Sign in again when core
    /// failed it as `BridgeErrorCategory.signedOut`. Fails when core says the
    /// error has nothing to show: a cancellation.
    init?(resetOf libraryId: String, failedWith error: any Error) {
        guard let shown = DisplayError(error) else { return nil }
        let offersSignIn =
            if case BridgeError.Diagnostic(category: .signedOut, detail: _) =
                error
            {
                true
            }
            else {
                false
            }
        self.init(
            .deviceReset(offersSignIn: offersSignIn),
            shown,
            libraryId: libraryId
        )
    }

    /// The failed open of `libraryId`, which offers Reset from cloud when
    /// core failed it as `BridgeOpenError.ResetFromCloud`. Fails when core
    /// says the error has nothing to show: a cancellation.
    init?(openOf libraryId: String, failedWith error: any Error) {
        guard let shown = DisplayError(error) else { return nil }
        let offersReset =
            if case BridgeOpenError.ResetFromCloud = error { true }
            else {
                false
            }
        self.init(
            .libraryOpen(offersReset: offersReset),
            shown,
            libraryId: libraryId
        )
    }
}

extension EnvironmentValues {
    /// The failure of the last step that opened, closed or removed a library
    /// while another stays open, for the Activity panel to list.
    @Entry
    var libraryLoadError: LoadError?
}
