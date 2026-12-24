import BaeKit
import MacServices

/// Everything `MacFindOnline` renders from — the identify verdict and its
/// run, the typed search, and the surrounding flags. The editable form fields
/// (search bindings) and the actions stay separate; this is the read-only
/// display state.
public struct ImportSearchState: Sendable {
    /// What identification shows for the candidate, as core's runtime read
    /// says; `nil` until that read answers, and while it fails.
    let identifyState: IdentifyState?
    /// The album cards identification is offering, then the cards all of whose
    /// rows agreement set aside, as the key's cards read says. A run still
    /// going offers what has landed so far; a failed run still carries
    /// whatever the surviving source found.
    let identifiedGroups: [ReleaseGroup]
    /// Whether the identify state has any card, as core says.
    let hasIdentifiedGroups: Bool
    /// The pane's failed command, while it states one.
    let error: DisplayError?
    /// The typed search submitted for this candidate, as its providers land.
    /// `nil` before one is submitted and after it is cleared.
    let search: TypedSearch?
    /// Why the read of the run's state failed, while it does.
    let runFailure: DisplayError?
    /// Why the read of the matches failed, while it does.
    let matchesFailure: DisplayError?
    /// Why a read of the typed search failed, while one does.
    let searchFailure: DisplayError?
    /// The release the person picked, while core reads it in full from the
    /// network. Its row shows which lookup core is waiting on.
    let loadingPick: LoadingPick?
    var releaseSelectionFailure: ReleaseSelectionFailure?
    let isImporting: Bool
    /// Whether the page's controls work: off for a folder that can't be
    /// worked on. The Details of a failed command or read opens either way.
    let isActionable: Bool
    let signals: Signals?
    /// Why the folder waits on the person, while it does: the page opens with
    /// the sentence saying so. `nil` otherwise, and for a library release
    /// being identified again, which is not on Found.
    let needsYou: BridgeNeedsYouReason?

    /// The run as its ledger, while there is one to lay out.
    var run: BridgeIdentifyRun? {
        identifyState?.run
    }

    /// How many rows the signals' agreement left out of the offered ones —
    /// what the AUTOMATIC section's disclosure counts.
    var narrowedOutCount: UInt32 {
        identifyState?.narrowedOutCount ?? 0
    }

    /// Whether the offered rows are several pressings of one album, which
    /// the folder can be linked to with its pressing unknown.
    public var offersSharedAlbum: Bool {
        identifyState?.offersSharedAlbum ?? false
    }

    /// The check against the folder the found release failed: why nothing
    /// was picked.
    var folderCheck: BridgeFolderCheck? {
        identifyState?.folderCheck
    }

    /// The automatic lookups that failed where no cell of the band shows
    /// them, which the section draws in lines of their own. Core chooses
    /// which ones, and sends `nil` when a cell shows every failure. This
    /// getter returns `nil` when the run did not fail.
    var failureLines: BridgeFailureLines? {
        guard
            case .failed(_, let failureLines, _, _) = identifyState
        else { return nil }
        return failureLines
    }
}
