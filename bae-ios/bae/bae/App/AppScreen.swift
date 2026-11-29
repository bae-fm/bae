import BaeKit
import SwiftUI

/// What the app shows: a call in flight, the welcome, the open library, a
/// screen that recovers a library that didn't open or can't sync, or a
/// failure that stopped the app getting further.
enum AppScreen {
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
    /// A device reset loading its library from storage again: where it
    /// stands and the counted step it runs; nil before the reset starts.
    case resetting(DeviceResetSteps?)
    /// The welcome: the libraries on this iPhone, or a new iPhone's two ways
    /// in. `askingToRemove` is the id of the library the welcome asks to
    /// remove as it shows, after it closed for that.
    case onboarding(askingToRemove: String?)
    case libraryOpen(AppService)
    case recovery(Recovery)
    /// A library left its store, but this device's files for it remain;
    /// finishing deletes them. The error is why the last attempt stopped,
    /// none when core says it has nothing to show.
    case removalIncomplete(DisplayError?)
    case failed(ScreenFailure)
}

/// What a loading screen waits on before any step of it runs.
enum LoadingWork {
    /// Reading which libraries this iPhone holds.
    case findingLibraries
    case opening
    case closing
    /// The open library being removed from this iPhone.
    case removing

    /// The words that name the wait.
    var title: Text {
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
enum Recovery {
    /// bae can't open this iPhone's copy as it is, because its data is
    /// damaged and the library has storage, or because sync found another
    /// installation in this iPhone's place. Resetting loads the library from
    /// storage again under a new device id. The failure is why the open or
    /// the last reset failed; none after the person cancelled a reset, or
    /// when the Sync page offered the reset.
    case resetOffered(libraryId: String, ScreenFailure?)
    /// Another of the person's devices replaced their keys, so this copy
    /// can't send. The library is closed and the person restores it with
    /// their current restore code, which registers this iPhone again.
    case restoreOffered(libraryId: String)
    /// A reset of this iPhone's copy stopped partway, and finishing it
    /// failed; finishing tries again, and the library opens once it does.
    case resetUnfinished(libraryId: String, ScreenFailure?)
    /// A restore of this iPhone's copy stopped partway. Finishing it from
    /// what core kept begins at once; the person's current restore code
    /// finishes it too.
    case restoreUnfinished(libraryId: String)
    /// Removing the library from this iPhone stopped partway, after this
    /// iPhone began leaving it; it never opens again, and finishing the
    /// removal ends it.
    case deletionUnfinished(libraryId: String, ScreenFailure?)

    var libraryId: String {
        switch self {
        case .resetOffered(let libraryId, _), .restoreOffered(let libraryId),
            .resetUnfinished(let libraryId, _),
            .restoreUnfinished(let libraryId),
            .deletionUnfinished(let libraryId, _):
            libraryId
        }
    }
}

/// A step of bringing a library up that can fail, which titles its failure
/// and says what to do next.
enum FailedStep: Equatable {
    /// Building bae's directory or the host at launch.
    case startup
    /// Reading which libraries are on this iPhone.
    case libraryList
    /// Opening the library, which Retry opens again.
    case libraryOpen(libraryId: String)
    /// Resetting this iPhone's copy of a library.
    case deviceReset
    /// Removing a library from this iPhone.
    case removal

    /// The failure's title, in the person's language.
    var title: String {
        switch self {
        case .startup: localizedCoreString("ui.load_error.startup.title")
        case .libraryList:
            localizedCoreString("ui.load_error.library_list.title")
        case .libraryOpen:
            localizedCoreString("ui.load_error.library_open.title")
        case .deviceReset:
            localizedCoreString("ui.load_error.device_reset.title")
        case .removal: localizedCoreString("ui.load_error.removal.title")
        }
    }

    /// What to do next, in the person's language; none for a removal.
    var advice: String? {
        switch self {
        case .startup: localizedCoreString("ui.load_error.startup.advice")
        case .libraryList:
            localizedCoreString("ui.load_error.library_list.advice")
        case .libraryOpen:
            localizedCoreString("ui.load_error.library_open.advice")
        case .deviceReset:
            localizedCoreString("ui.load_error.device_reset.advice")
        case .removal: nil
        }
    }
}

/// A failure a screen shows: the step that failed and its error, none when
/// core says the failure has nothing to show.
struct ScreenFailure {
    let step: FailedStep
    let error: DisplayError?
}
