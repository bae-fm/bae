import BaeKit
import BaeKitServices
import SwiftUI

/// What the app shows: a call in flight, the welcome, the open library, a
/// screen that recovers a library that didn't open or can't sync, or a
/// failure that stopped the app getting further.
public enum AppScreen {
    /// A wait no step of which runs yet, which the screen names.
    case loading(LoadingWork)
    /// A library opening, whose steps the screen draws once the open runs one.
    case opening(LibraryOpenProgress)
    /// The open library closing, or being removed, as the work names it,
    /// whose steps the screen shows as they run.
    case closing(LibraryClosingSteps, LoadingWork)
    /// Finishing removals an earlier run left unfinished, whose steps count
    /// the removals as they finish.
    case finishingRemovals(LibrarySetupSteps)
    /// A device reset loading its library again `from` where it is stored:
    /// where the reset stands and the counted step it runs.
    case resetting(DeviceResetSteps, from: BridgeStoredAt)
    /// The welcome: the libraries on this iPhone, or a new iPhone's two ways
    /// in.
    case onboarding
    case libraryOpen(AppService)
    case recovery(Recovery)
    /// A library left its store, but this device's files for it remain;
    /// finishing deletes them. The error is why the last attempt stopped,
    /// none when core says it has nothing to show, and `canRetry` whether
    /// core says finishing again can succeed.
    case removalIncomplete(DisplayError?, canRetry: Bool)
    case failed(ScreenFailure)
}

/// What a loading screen waits on before any step of it runs.
public enum LoadingWork {
    /// Reading which libraries this iPhone holds.
    case findingLibraries
    case opening
    case closing
    /// The open library being removed from this iPhone.
    case removing

    /// The words that name the wait.
    public var title: Text {
        switch self {
        case .findingLibraries: Text("Finding your libraries…")
        case .opening: Text("Opening the library…")
        case .closing: Text("Closing the library…")
        case .removing: Text("Leaving the library…")
        }
    }
}

/// A library that didn't open, or can't sync, and the one call that
/// recovers it.
public enum Recovery {
    /// bae can't open this iPhone's copy as it is, because its data is
    /// damaged and the library has storage, or because sync found another
    /// installation in this iPhone's place. Resetting loads the library again
    /// `from` where it is stored, under a new device id. The failure is why the
    /// open or the last reset failed; none when a reset failed with nothing to
    /// show.
    case resetOffered(libraryId: String, from: BridgeStoredAt, ScreenFailure?)
    /// Another of the person's devices made a new restore code, which
    /// replaced their keys, so this copy can't sync. The library is closed,
    /// and the person's current restore code restores it over this copy.
    /// The screen says `warning`, what the restore does to this copy.
    case restoreOffered(libraryId: String, warning: BridgeMessage)
    /// A reset of this iPhone's copy stopped partway, and finishing it
    /// failed; finishing tries again, and the library opens once it does.
    case resetUnfinished(libraryId: String, from: BridgeStoredAt, ScreenFailure?)
    /// A restore of this iPhone's copy stopped partway. Core finishes it from
    /// what it kept as the library opens; once that stopped, the person's
    /// current restore code finishes it.
    case restoreUnfinished(RestoreFinishing)
    /// Removing the library from this iPhone stopped partway, after this
    /// iPhone began leaving it; it never opens again, and finishing the
    /// removal ends it.
    case deletionUnfinished(libraryId: String, ScreenFailure?)

    public var libraryId: String {
        switch self {
        case .resetOffered(let libraryId, _, _), .restoreOffered(let libraryId, _),
            .resetUnfinished(let libraryId, _, _), .deletionUnfinished(let libraryId, _):
            libraryId
        case .restoreUnfinished(let finishing): finishing.libraryId
        }
    }
}

/// A step of bringing a library up that can fail, which titles its failure
/// and, at launch, says what is wrong and what the person can do.
public enum FailedStep: Equatable {
    /// Building bae's directory or the host at launch.
    case startup
    /// Opening the keychain every library's keys are kept in, at launch.
    case secureStorage
    /// Reading which libraries are on this iPhone.
    case libraryList
    /// Opening the library, which Retry opens again.
    case libraryOpen(libraryId: String)
    /// Resetting this iPhone's copy of a library, which the reset loads again
    /// `from` where it is stored and which shows `notice` once
    /// it opens: core's word on what a reset of a copy behind another
    /// installation did not keep, none for a reset the person chose.
    /// `offersSignIn` says whether the failure offers Sign in again: the
    /// provider refused the sign-in the reset started from.
    case deviceReset(from: BridgeStoredAt, notice: DisplayError?, offersSignIn: Bool)
    /// Removing a library from this iPhone.
    case removal

    /// The failure's title, in the person's language.
    public var title: String {
        switch self {
        case .startup: localizedCoreString("ui.load_error.startup.title")
        case .secureStorage:
            localizedCoreString("ui.load_error.secure_storage.title")
        case .libraryList:
            localizedCoreString("ui.load_error.library_list.title")
        case .libraryOpen:
            localizedCoreString("ui.load_error.library_open.title")
        case .deviceReset(let from, _, _):
            bridgeResetWords(from: from).failed.localizedLine
        case .removal: localizedCoreString("ui.load_error.removal.title")
        }
    }

    /// What is wrong and what the person can do, in the person's language,
    /// for the launch steps no button can run again: bae couldn't set itself
    /// up, or couldn't open its secure storage. Every other step's title says
    /// what failed, its Details why, and its screen's button is the fix.
    public var line: String? {
        switch self {
        case .startup: localizedCoreString("ui.load_error.startup.line")
        case .secureStorage:
            localizedCoreString("ui.load_error.secure_storage.line")
        case .libraryList, .libraryOpen, .deviceReset, .removal: nil
        }
    }
}

/// A failure a screen shows: the step that failed and its error, none when
/// core says the failure has nothing to show.
public struct ScreenFailure {
    public let step: FailedStep
    public let error: DisplayError?

    public init(
        step: FailedStep,
        error: DisplayError?
    ) {
        self.step = step
        self.error = error
    }

    /// The reset `from` where the library is stored that `error` failed, which
    /// was to show `notice`, and which
    /// offers Sign in again when core failed it as
    /// `BridgeErrorCategory.signedOut`. Fails when core says the error has
    /// nothing to show: a cancellation.
    public init?(
        resetFrom from: BridgeStoredAt,
        failedWith error: any Error,
        notice: DisplayError?
    ) {
        guard let shown = DisplayError(error) else { return nil }
        self.init(
            step: .deviceReset(
                from: from,
                notice: notice,
                offersSignIn: (error as? BridgeError)?.offersSignIn == true
            ),
            error: shown
        )
    }

    /// Whether the screen of this failure offers Sign in again.
    public var offersSignIn: Bool {
        if case .deviceReset(_, _, offersSignIn: true) = step {
            true
        }
        else {
            false
        }
    }

    /// The notice the failed reset was to show once the library opened; none
    /// for a failure of another step.
    public var resetNotice: DisplayError? {
        if case .deviceReset(_, let notice, _) = step {
            notice
        }
        else {
            nil
        }
    }

    /// The line under the failure's title where the screen offers Sign in
    /// again: the error's line, which names the provider this iPhone is
    /// signed out of. None where it offers no sign-in.
    public var signInLine: String? {
        offersSignIn ? error?.line : nil
    }
}
