import BaeKit
import BaeKitServices
import MacServices

/// Everything `MacFindOnline` renders from — the identify verdict and its
/// run, the typed search, and the surrounding flags. The editable form fields
/// (search bindings) and the actions stay separate; this is the read-only
/// display state.
public struct ImportSearchState: Sendable {
    /// What identification shows for the candidate, as core's runtime read
    /// says, with the failure over it while that read fails.
    let identification: LibraryProjectionState<Identification>
    /// The album cards identification is offering, then the cards all of whose
    /// rows agreement set aside, as the key's cards read says, with the failure
    /// over them while that read fails. A run still going offers what has
    /// landed so far; a failed run still carries whatever the surviving source
    /// found.
    let matches: LibraryProjectionState<[ReleaseGroup]>
    /// The pane's failed command, while it states one.
    let error: DisplayError?
    /// The typed search submitted for this candidate, as its providers land,
    /// with the failure over it while a read of it fails. No value before one
    /// is submitted and after it is cleared.
    let search: LibraryProjectionState<TypedSearch>
    /// The release the person picked, while core reads it in full from the
    /// network. Its row shows which lookup core is waiting on.
    let loadingPick: LoadingPick?
    var releaseSelectionFailure: ReleaseSelectionFailure?
    let isImporting: Bool
    /// Whether the page's controls work: off for a folder that can't be
    /// worked on. The Details of a failed command or read opens either way.
    let isActionable: Bool
    let signals: Signals?
    /// The image of the artwork bae is reading, once it reads one.
    let artworkImage: BridgeArtworkImageNumber?
    /// Why the folder waits on the person, while it does: the page opens with
    /// the sentence saying so. `nil` otherwise, and for a library release
    /// being identified again, which is not on Found.
    let needsYou: BridgeNeedsYouReason?

    /// What identification shows; `nil` until its read answers, and while the
    /// read fails.
    private var shownIdentification: Identification? {
        identification.error == nil ? identification.value : nil
    }

    var identifyState: IdentifyState? {
        shownIdentification?.state
    }

    /// Whether the page says that MusicBrainz is busy, as core says.
    var musicBrainzBusy: Bool {
        shownIdentification?.musicBrainzBusy ?? false
    }

    var identifiedGroups: [ReleaseGroup] {
        matches.value ?? []
    }

    /// Whether the identify state has any card, as core says.
    var hasIdentifiedGroups: Bool {
        shownIdentification?.hasGroups ?? false
    }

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

    /// Why the cover of the pick could not be fetched, which the section
    /// says under the matches with a Retry of that fetch.
    var coverFailure: BridgeCoverFailure? {
        identifyState?.coverFailure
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

/// What core's runtime read says identification shows.
struct Identification: Sendable {
    let state: IdentifyState
    /// Whether the identify state has any card, as core says.
    let hasGroups: Bool
    /// Whether MusicBrainz keeps the identification run, the typed search or
    /// the release reads of *Not sure* waiting by turning everyone away.
    let musicBrainzBusy: Bool
}
