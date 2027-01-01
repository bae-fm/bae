import BaeKit
import BaeKitServices
import SwiftUI

/// Why a step the app runs to open, reset or remove a library failed, and
/// which step it was. Launch's own problems are `LaunchProblems`,
/// kept apart so neither replaces the other. Each step titles the failure by what failed, wherever
/// the failure shows: the welcome screen, the Activity panel, or the reset
/// screen. The screen's button runs the step again where it can; a step it
/// can't says what the person can do next.
public struct LoadError: Equatable {
    public enum Step: Equatable {
        /// Opening the library `libraryId`. With `resetFrom` the failure
        /// offers a reset, which loads the library again from there, in place
        /// of Retry: core failed the open with an error that a reset fixes.
        case libraryOpen(libraryId: String, resetFrom: BridgeStoredAt?)
        /// Reading which libraries are on this Mac.
        case libraryList
        /// Resetting this Mac's copy of the library `libraryId`, which the
        /// reset loads again `from` where it is stored and which shows
        /// `notice` once it opens: core's word on what a reset of a copy
        /// behind another installation did not keep, none for a reset the
        /// person chose. `offersSignIn` says whether the failure offers Sign
        /// in again: the provider refused the sign-in the reset started from.
        case deviceReset(
            libraryId: String,
            from: BridgeStoredAt,
            notice: String?,
            offersSignIn: Bool
        )
        #if BAE_DEV_RESET
            /// A dev build's `--dev-reset` launch.
            case devReset
        #endif

        /// What failed.
        public var title: String {
            switch self {
            case .libraryOpen:
                LoadError.libraryOpenTitle
            case .libraryList:
                localizedCoreString("ui.load_error.library_list.title")
            case .deviceReset(_, let from, _, _):
                bridgeResetWords(from: from).failed.localizedLine
            #if BAE_DEV_RESET
                case .devReset:
                    String(localized: "Dev reset failed")
            #endif
            }
        }

        /// What the person can do next, for a step no button on the screen
        /// runs again. A failed open's row offers Retry or a reset, and a
        /// failed listing or reset offers Retry.
        public var advice: String? {
            switch self {
            case .libraryOpen, .libraryList, .deviceReset:
                nil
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

    /// What failed when a library did not open.
    public static var libraryOpenTitle: String {
        String(localized: "Could not open")
    }

    /// What is wrong with a library that did not open and that a reset loads
    /// again.
    public static var damagedLibraryLine: String {
        String(localized: "Something is wrong with this library’s data.")
    }

    public let step: Step
    public let error: DisplayError

    public init(_ step: Step, _ error: DisplayError) {
        self.step = step
        self.error = error
    }

    /// Whether the welcome's notice of this failure offers Retry: making
    /// the same call again can get past it, and no reset takes its place.
    public var offersRetry: Bool {
        switch step {
        case .libraryList, .deviceReset: return error.offersRetry
        case .libraryOpen(_, let resetFrom):
            return resetFrom == nil && error.offersRetry
        #if BAE_DEV_RESET
            case .devReset: return false
        #endif
        }
    }

    /// Whether the welcome's or the reset screen's notice of this failure
    /// offers Sign in again: the provider refused the sign-in the reset
    /// started from.
    public var offersSignIn: Bool {
        if case .deviceReset(_, _, _, offersSignIn: true) = step {
            true
        }
        else {
            false
        }
    }

    /// The failure as the Activity panel lists it.
    public var problem: AppProblem {
        AppProblem(
            id: .libraryLoad,
            title: step.title,
            advice: step.advice,
            error: error
        )
    }

    /// Fails when core says the error has nothing to show: a cancellation.
    public init?(_ step: Step, _ error: any Error) {
        guard let error = DisplayError(error) else { return nil }
        self.init(step, error)
    }

    /// The failed reset of `libraryId` `from` where it is stored, with the
    /// `notice` the reset was to show, which offers Sign in again when core failed it as
    /// `BridgeErrorCategory.signedOut`. Fails when core says the error has
    /// nothing to show: a cancellation.
    public init?(
        resetOf libraryId: String,
        from: BridgeStoredAt,
        notice: String?,
        failedWith error: any Error
    ) {
        guard let shown = DisplayError(error) else { return nil }
        self.init(
            .deviceReset(
                libraryId: libraryId,
                from: from,
                notice: notice,
                offersSignIn: (error as? BridgeError)?.offersSignIn == true
            ),
            shown
        )
    }

    /// The failed open of `libraryId`, which offers a reset when core failed
    /// it as `BridgeOpenError.ResetOffered`. Fails when core says the error has
    /// nothing to show: a cancellation.
    public init?(openOf libraryId: String, failedWith error: any Error) {
        guard let shown = DisplayError(error) else { return nil }
        let resetFrom: BridgeStoredAt? =
            if case BridgeOpenError.ResetOffered(let from, _) = error { from }
            else {
                nil
            }
        self.init(
            .libraryOpen(libraryId: libraryId, resetFrom: resetFrom),
            shown
        )
    }
}

extension EnvironmentValues {
    /// The failure of the last step that opened or removed a library
    /// while another stays open, for the Activity panel to list.
    @Entry
    public var libraryLoadError: LoadError?
}
