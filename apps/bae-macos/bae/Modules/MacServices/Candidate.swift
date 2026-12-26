import BaeKit
import BaeKitServices
import Foundation

// MARK: - CandidateSource

/// Source-specific data for a candidate. Folder candidates carry the watched
/// folder the scan found them in and the folders their files come from, each
/// as coven's bytes for its path; re-identify candidates carry the existing
/// library release id.
public enum CandidateSource: Equatable, Sendable {
    case folder(
        watchedFolderPath: Data,
        folders: CandidateFolders
    )
    case releaseReIdentify(releaseId: String)
}

/// The folders a folder candidate's files come from, as its read reports
/// them: one folder, or the parts of a release that combines several.
public enum CandidateFolders: Equatable, Sendable {
    case one(folderPath: Data)
    case several(parts: [BridgeReleasePart])

    /// The candidate's read counts its parts in SQL, and a count of 0 means
    /// one folder.
    init(head: BridgeImportCandidateHead) {
        self =
            head.partCount == 0
            ? .one(folderPath: head.candidate.folderPath)
            : .several(parts: head.candidate.parts)
    }
}

// MARK: - SearchTab

public enum SearchTab: Hashable, CaseIterable, Sendable {
    case general
    case catalogNumber
    case barcode

    /// The tab's place among the segments of the search form.
    public var segment: Int {
        guard let index = Self.allCases.firstIndex(of: self) else {
            preconditionFailure("\(self) is missing from SearchTab.allCases")
        }
        return index
    }

    /// The label of the tab's segment in the search form.
    public var title: String {
        switch self {
        case .general: String(localized: "General")
        case .catalogNumber: String(localized: "Catalog #")
        case .barcode: String(localized: "Barcode")
        }
    }
}

public enum CandidateMetadataPresentation: Equatable, Sendable {
    case draft
    case findOnline

    init(bridge: BridgeMetadataPresentation) {
        switch bridge {
        case .draft: self = .draft
        case .findOnline: self = .findOnline
        }
    }
}

/// Which section of the Find online page is open.
public enum FindOnlineSection: Equatable, Sendable {
    /// Identification: the run's ledger and what it matched.
    case automatic
    /// The typed search: its form and what it turned up.
    case search
}

/// Every way the person, or a command they ran, moves the pane between the
/// draft and the Find online page.
public enum PaneMove: Equatable {
    /// Identification's results.
    case automatic
    /// The typed search.
    case search
    /// One section of the Find online page.
    case openSection(FindOnlineSection)
    /// The Find online page, on the section last open.
    case findOnline
    /// A source the person picked landed in the draft.
    case picked
    /// Back to the draft.
    case back
}

/// Where the pane stands: the draft, or the Find online page. The section
/// of the Find online page stays while the draft shows, so the page opens on
/// it again.
public struct CandidatePanePosition: Equatable {
    var presentation: CandidateMetadataPresentation
    public var findOnlineSection: FindOnlineSection
}

/// What one metadata application makes the draft from: a picked release,
/// which the candidate is then linked to; the files' own tags, which leave the
/// link as it is; the folder's own draft, kept over what its lookup offered;
/// or the album that the offered pressings share, the pressing unknown.
public enum MetadataApplication: Equatable, Sendable {
    case pick(BridgePressingLink)
    case fileTags
    case keepOwnDraft
    case linkSharedAlbum
}

/// The pick a person made on a row while core reads it: the release the row
/// shows first, which identifies that row, and the apply that holds the step
/// core's read is at.
public struct LoadingPick: Sendable {
    public let pressing: BridgeLookupRef
    /// `nil` when no bridge runs the read, as in a shot or a test.
    public let apply: (any CatalogApplySource)?
}

/// Whose read a pick is, which says what its row can name.
public enum PickReading {
    /// A person's pick, whose apply's row holds each network read it waits
    /// on while it waits; `nil` where no bridge is behind the pick.
    case followed((any CatalogApplySource)?)
    /// The run's own pick, which core reads in full before it stores the
    /// answer.
    case unattended
}

/// One metadata application, from its click until the read it dispatched
/// ends. The store owns it under the candidate's key; dropping that entry
/// cancels the read.
public final class CandidateMetadataApplicationSession: Equatable,
    @unchecked Sendable
{
    let application: MetadataApplication
    /// The apply a pick's read writes its steps to, whose step the row
    /// reads while the session lives; `nil` for an application that picks no
    /// release, and where no bridge is behind the pick.
    let apply: (any CatalogApplySource)?
    /// What the pick waits on core through.
    public let waits: AudioPickWaits

    private(set) var task: Task<Void, Never>?

    init(
        application: MetadataApplication,
        apply: (any CatalogApplySource)?,
        waits: AudioPickWaits
    ) {
        self.application = application
        self.apply = apply
        self.waits = waits
    }

    public func install(_ task: Task<Void, Never>) {
        precondition(self.task == nil)
        self.task = task
    }

    deinit {
        task?.cancel()
    }

    public static func == (
        lhs: CandidateMetadataApplicationSession,
        rhs: CandidateMetadataApplicationSession
    ) -> Bool {
        lhs === rhs
    }
}

// MARK: - CandidateSearchState

/// The typed-search form: which query it is asking and what has been typed
/// into it. What the search turned up is not here — every configured provider
/// answers it separately, so the run lives on the candidate's runtime and the
/// pane draws it as each provider lands.
public struct CandidateSearchState: Equatable, Sendable {
    public var searchArtist: String = ""
    public var searchAlbum: String = ""
    public var searchCatalog: String = ""
    public var searchBarcode: String = ""
    public var activeTab: SearchTab = .general

    public init(
        searchArtist: String = "",
        searchAlbum: String = "",
        searchCatalog: String = "",
        searchBarcode: String = "",
        activeTab: SearchTab = .general
    ) {
        self.searchArtist = searchArtist
        self.searchAlbum = searchAlbum
        self.searchCatalog = searchCatalog
        self.searchBarcode = searchBarcode
        self.activeTab = activeTab
    }
}

// MARK: - CandidatePaneState

/// What the pane holds of a candidate while it shows it: where the person
/// moved it and what they typed in the search form. Only the screen has this
/// state, so the pane holds it and no table stores it; showing another
/// candidate forgets it.
struct CandidatePaneState: Equatable, Sendable {
    /// The surface the person moved the pane to; `nil` until they move it,
    /// while the pane stands where core says it opens.
    var presentation: CandidateMetadataPresentation?
    /// The section of the Find online page the person last opened, which
    /// stays while the draft shows. Find online opens on Automatic until
    /// they open another.
    var findOnlineSection: FindOnlineSection = .automatic
    var search = CandidateSearchState()

    /// Write what `paneMove` says: the surface it moves the pane to, and the
    /// section of the Find online page when it names one. A move that names
    /// no section leaves the one last opened.
    mutating func apply(_ paneMove: PaneMove) {
        switch paneMove {
        case .automatic:
            presentation = .findOnline
            findOnlineSection = .automatic
        case .search:
            presentation = .findOnline
            findOnlineSection = .search
        case .openSection(let section):
            presentation = .findOnline
            findOnlineSection = section
        case .findOnline:
            presentation = .findOnline
        case .picked, .back:
            presentation = .draft
        }
    }
}

extension BridgePaneFailure {
    /// The failure as the pane states it: a line that says what the command
    /// was doing, where saying so helps, and why it failed, with the error's
    /// cause. `nil` when the error has no line to show.
    public var displayError: DisplayError? {
        DisplayError(error)?
            .rewording { why in
                switch command {
                case .import, .keepOwnDraft, .linkSharedAlbum, .unlink:
                    why
                case .readFileTags:
                    String(localized: "Could not read file tags: \(why)")
                case .changeLookups:
                    String(
                        localized:
                            "Could not change what identification looks up: \(why)"
                    )
                case .changeSearchWords:
                    String(
                        localized:
                            "Could not change what identification searches by: \(why)"
                    )
                case .changeAgreements:
                    String(
                        localized:
                            "Could not change what counts as an agreement: \(why)"
                    )
                }
            }
    }
}

// MARK: - Candidate

/// A candidate's draft as core's reads return it, one read for each thing the
/// pane shows of it. Each part is `nil` while its read holds no value for the
/// candidate, and for a candidate that holds no draft: a re-identify session,
/// or one this device imported a release from, whose folder's images the
/// images read still returns.
public struct CandidateDraft: Equatable, Sendable {
    /// The draft's values, its cover choice, link and linked records, and the
    /// tallies of its tracks.
    public var summary: BridgeCandidateDraftSummary?
    /// The draft's album artists, each with how it stands to the library;
    /// `nil` when the draft names none.
    public var albumArtists: BridgeArtistField?
    /// The draft's tracks on the track table's sides.
    public var tracks: BridgeCandidateTracks?
    /// The files no track plays from, and the CUE sheets that carve no track.
    public var files: BridgeCandidateUnplayedFiles?
    /// The images of the candidate's folder.
    public var images: BridgeCandidateImages?
    /// The library album an import of the draft files under.
    public var filedAlbum: BridgeDraftAlbum?
    /// The audio an import of the draft leaves out; `nil` where it takes all
    /// the folder's audio.
    public var leftOut: BridgeLeftOutAudio?
}

/// A scanned import candidate, including all dynamic state the UI needs while
/// the user works through identification and import.
public struct Candidate: Equatable, Identifiable, Sendable {
    public let source: CandidateSource
    /// The key core names the candidate by: its folder's path bytes, or
    /// its grouping's or re-identify session's key. Used as the dictionary
    /// key.
    public let key: Data
    public let displayName: String

    /// Core's identity of the audio files behind a file-metadata preview.
    /// A pick is a claim about the audio it was made about.
    var fileMetadataIdentity: String
    /// Where this candidate stands, as core reads it back for this key: its
    /// placement, what runs for it, where its import stands, the failure of
    /// its last import and command, and where the pane opens. `nil` for a
    /// re-identify session, which has no folder. The app makes each folder
    /// candidate from its reads, and only a fixture makes one without them.
    ///
    /// The pane keeps no copy of any of it. A control writes through the
    /// importer, core commits, and the next value of this lands here.
    public var head: BridgeImportCandidateHead?
    /// The candidate's draft and what goes with it, as core's reads return it
    /// for this key, one read for each part. Every part is `nil` for a
    /// re-identify session, and once this device imported the candidate's
    /// files, when it holds no draft, except the folder's images.
    public var draft = CandidateDraft()
    /// Where the queue places this candidate, with what the pane states
    /// beside it — read by key alongside the folder. `nil` for a re-identify
    /// session, which has no scanned folder and so no place in the queue.
    var placement: BridgeCandidatePanePlacement?
    /// What is running for this candidate right now and the commands it
    /// offers with it, read with its head. `nil` for a re-identify session.
    public var live: BridgeCandidateLiveState?
    /// What the pane holds of this candidate while it shows it.
    var pane = CandidatePaneState()
    /// Where the pane stands: the surface the person moved it to, or else
    /// the one core says it opens on, with the section of the Find online
    /// page the person last opened.
    public var panePosition: CandidatePanePosition {
        CandidatePanePosition(
            presentation: pane.presentation
                ?? opensOn.map {
                    CandidateMetadataPresentation(bridge: $0)
                } ?? .draft,
            findOnlineSection: pane.findOnlineSection
        )
    }
    /// The draft, or the Find online page, occupying the metadata slot.
    /// Opening the page never replaces the stored draft; applying a result
    /// does.
    public var metadataPresentation: CandidateMetadataPresentation {
        panePosition.presentation
    }
    public var search: CandidateSearchState { pane.search }
    /// The last command this pane ran, when it failed, as core stored it.
    /// The draft's banner or Find online states it until the pane's next
    /// command clears it.
    public var error: DisplayError? { paneFailure?.displayError }

    public var id: Data {
        key
    }

    /// Where this candidate's import stands for the pane: running now, or
    /// what the last one left.
    public var importStatus: BridgeCandidateImportStatus? { head?.importStatus }
    /// Each folder's path, as coven's bytes for it; none for a library
    /// release being identified again.
    public var sourceFolderPaths: [Data] {
        switch source {
        case .folder(_, .one(let folderPath)):
            [folderPath]
        case .folder(_, .several(let parts)):
            parts.map(\.folderPath)
        case .releaseReIdentify:
            []
        }
    }

    /// A folder candidate, and the folders its files come from.
    public init(folder: BridgeFolderCandidate, folders: CandidateFolders) {
        source = .folder(
            watchedFolderPath: folder.watchedFolderPath,
            folders: folders
        )
        key = folder.candidateKey
        displayName = folder.sourceFolderName
        fileMetadataIdentity = folder.fileMetadataIdentity
    }

    /// The reads of a selected candidate: the folder with where the queue
    /// places it, and the parts of its draft.
    public init(
        head: BridgeImportCandidateHead,
        draft: CandidateDraft
    ) {
        self.init(
            folder: head.candidate,
            folders: CandidateFolders(head: head)
        )
        placement = head.placement
        live = head.live
        self.head = head
        self.draft = draft
    }

    /// The candidate's next head, which leaves its draft and the pane's own
    /// state as they were.
    mutating func apply(head: BridgeImportCandidateHead) {
        self = Candidate(head: head, draft: draft, pane: pane)
    }

    private init(
        head: BridgeImportCandidateHead,
        draft: CandidateDraft,
        pane: CandidatePaneState
    ) {
        self.init(head: head, draft: draft)
        self.pane = pane
    }

    /// Construct a re-identify candidate. The release already lives in the
    /// library, so this carries only the session's own work — the result, the
    /// search state. Its run's identify state comes from the candidate-runtime
    /// signal under the same key, which is how the existing `MacFindOnline`
    /// UI renders unchanged.
    public init(
        reIdentifyKey: Data,
        releaseId: String,
        displayName: String
    ) {
        source = .releaseReIdentify(releaseId: releaseId)
        key = reIdentifyKey
        self.displayName = displayName
        // Re-identify candidates read their files from the DB, not the
        // scanner's scan-event channel, so they start with an empty set.
        fileMetadataIdentity =
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    }

    /// The folder's images, once this device imported its files: the
    /// gallery the imported folder's pane shows beside the library release;
    /// `nil` when the folder holds no image.
    public var importedImages: [BridgeMappingImage]? {
        guard case .imported = head?.stage else { return nil }
        return draft.images?.images
    }

    /// The picture of the cover this candidate commits with.
    public var cover: ImageContent? {
        draft.summary?.cover.map(ImageContent.init(bridge:))
    }

    /// The last import of this candidate that failed, as it survives a
    /// relaunch.
    public var failure: BridgeError? {
        guard case .drafting(let failure, _, _) = head?.stage else {
            return nil
        }
        return failure
    }

    /// The failure of the last command the pane ran, as core stored it.
    var paneFailure: BridgePaneFailure? {
        guard case .drafting(_, let paneFailure, _) = head?.stage else {
            return nil
        }
        return paneFailure
    }

    /// Where core says the pane opens on this candidate; `nil` once this
    /// device imported its files.
    var opensOn: BridgeMetadataPresentation? {
        guard case .drafting(_, _, let opensOn) = head?.stage else {
            return nil
        }
        return opensOn
    }

    /// Whether the applied external release is already in the library.
    public var pickedLibraryStatus: BridgeLibraryStatus? {
        draft.summary?.pickedLibraryStatus
    }

    /// Every catalog that describes the release the candidate is linked
    /// to, in the order core lists them; `nil` while it is linked to none.
    public var records: [BridgeReleaseRecord]? {
        draft.summary?.records
    }

    /// The tab the queue places this candidate on.
    public var tab: BridgeTriageTab? {
        switch placement {
        case .pending: .pending
        case .skipped: .skipped
        case .done: .done
        case nil: nil
        }
    }

    /// The check against the folder this candidate's found release did not
    /// pass, stated beside its Import.
    public var folderCheck: BridgeFolderCheck? {
        guard case .pending(let folderCheck) = placement else { return nil }
        return folderCheck
    }

    public var metadataDraftIsBlank: Bool {
        draft.summary?.metadataDraftIsBlank ?? true
    }
}
