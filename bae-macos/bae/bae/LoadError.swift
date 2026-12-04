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
        /// Opening the library `libraryId`. `offersReset` says whether the
        /// failure offers Reset from cloud in place of Retry: core failed the
        /// open with an error that a reset from the cloud fixes.
        case libraryOpen(libraryId: String, offersReset: Bool)
        /// Reading which libraries are on this Mac.
        case libraryList
        /// Closing the open library `libraryId` to restore it over this
        /// Mac's copy.
        case restoreClose(libraryId: String)
        /// Resetting this Mac's copy of the library `libraryId`, which shows
        /// `notice` once it opens: core's word on what a reset of a copy
        /// behind another installation did not keep, none for a reset the
        /// person chose. `offersSignIn` says whether the failure offers Sign
        /// in again: the provider refused the sign-in the reset started from.
        case deviceReset(libraryId: String, notice: String?, offersSignIn: Bool)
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

        /// What is wrong, for a step whose title doesn't say it all: a close
        /// that failed still closed the library. A failed open's row offers
        /// Retry or Reset from cloud, and a failed listing or reset offers
        /// Retry, under their titles alone.
        var line: String? {
            switch self {
            case .libraryOpen, .libraryList, .deviceReset:
                nil
            case .restoreClose:
                localizedCoreString("ui.load_error.restore_close.line")
            case .shutdown:
                localizedCoreString("ui.load_error.shutdown.line")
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

    init(_ step: Step, _ error: DisplayError) {
        self.step = step
        self.error = error
    }

    /// What the button on the welcome's notice of this failure does.
    enum Fix: Equatable {
        /// Run the failed step again: list this Mac's libraries, or reset
        /// the library.
        case retry
        /// Go on to the restore that the failed close was for: the library
        /// is closed all the same.
        case restore

        /// The button's words.
        var label: String {
            switch self {
            case .retry: String(localized: "Retry")
            case .restore:
                String(
                    localized: "Restore…",
                    comment:
                        "Welcome notice button after closing the library to restore it failed: opens the restore of the library"
                )
            }
        }
    }

    /// The welcome notice's fix for this failure, none when no button can
    /// fix it: a listing or a reset offers Retry when making the same call
    /// again can get past the failure, and a failed close before a restore
    /// goes on to the restore.
    var fix: Fix? {
        switch step {
        case .libraryList, .deviceReset: error.offersRetry ? .retry : nil
        case .restoreClose: .restore
        case .libraryOpen, .shutdown: nil
        #if BAE_DEV_RESET
            case .devReset: nil
        #endif
        }
    }

    /// The failure as the Activity panel lists it.
    var problem: AppProblem {
        AppProblem(
            id: .libraryLoad,
            title: step.title,
            advice: step.line,
            error: error
        )
    }

    /// Fails when core says the error has nothing to show: a cancellation.
    init?(_ step: Step, _ error: any Error) {
        guard let error = DisplayError(error) else { return nil }
        self.init(step, error)
    }

    /// The failed reset of `libraryId`, with the `notice` the reset was to
    /// show, which offers Sign in again when core failed it as
    /// `BridgeErrorCategory.signedOut`. Fails when core says the error has
    /// nothing to show: a cancellation.
    init?(
        resetOf libraryId: String,
        notice: String?,
        failedWith error: any Error
    ) {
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
            .deviceReset(
                libraryId: libraryId,
                notice: notice,
                offersSignIn: offersSignIn
            ),
            shown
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
            .libraryOpen(libraryId: libraryId, offersReset: offersReset),
            shown
        )
    }
}

extension EnvironmentValues {
    /// The failure of the last step that opened, closed or removed a library
    /// while another stays open, for the Activity panel to list.
    @Entry
    var libraryLoadError: LoadError?
}
