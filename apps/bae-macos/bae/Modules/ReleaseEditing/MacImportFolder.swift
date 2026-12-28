import BaeKit
import BaeKitServices
import BaeKitViews
import ImportConfirmation
import MacComponents
import MacServices
import SwiftUI

/// The one surface a folder becomes a release on: the folder it is about, two
/// sections and a commit bar. Section one is where the folder's metadata comes
/// from; section two is every source unit it offers alongside the track
/// committing makes of it.
///
/// There is no source⇄confirm layout flip. The table is the same table before
/// and after a metadata source is selected — selecting one fills its BECOMES
/// column in place.
public struct MacImportFolder: View {
    @CountsBody(MacImportFolder.self)
    private var countsBody

    let candidate: Candidate
    /// Whether the candidate is the selected folder. The window keeps drawing
    /// the previous folder until the selected one's reads have answered.
    let isSelected: Reading<Bool>
    /// The store the candidate comes from, for Find online, which reads its
    /// pick there and writes its form and picks to it.
    let importStore: ImportStore
    /// The window's follower of identification, which Find online draws from.
    let identifyFollower: CandidateIdentifyFollower
    let libraryStatus: BridgeLibraryStatus?
    let hasCoverOptions: Bool
    let coverContent: ImageContent?
    /// Where an album-level field's typed value goes: a row under this
    /// candidate, written as the field is left.
    let editActions: ReleaseFieldWriter
    let editingCommands: EditingCommitCommands
    let endEditing: @MainActor (Data) async -> Task<CommitAnswer, Never>
    /// Send the import destination the person picks.
    let onSelectDestination: (BridgeImportDestination) -> Void
    let mappingActions: ImportMappingActions
    let commitActions: ImportCommitActions
    let albumActions: DraftAlbumActions
    /// Move the pane as the person asked.
    let onMovePane: (Data, PaneMove) -> Void
    let onIdentify: () -> Void
    let onSearchForRelease: () -> Void
    let onResetToFileMetadata: () -> Void
    let onClearMetadata: () -> Void
    let onUnlink: () -> Void
    let onEditCover: () -> Void
    let onDropCoverImage: (String) -> Void
    /// Shows that a drop's items failed to load.
    let onDropFailed: @MainActor (DisplayError) -> Void
    let onNavigateToPlacement: (Data) -> Void

    public init(
        candidate: Candidate,
        isSelected: Reading<Bool>,
        importStore: ImportStore,
        identifyFollower: CandidateIdentifyFollower,
        libraryStatus: BridgeLibraryStatus?,
        hasCoverOptions: Bool,
        coverContent: ImageContent?,
        editActions: ReleaseFieldWriter,
        editingCommands: EditingCommitCommands,
        endEditing:
            @escaping @MainActor (Data) async -> Task<CommitAnswer, Never>,
        onSelectDestination: @escaping (BridgeImportDestination) -> Void,
        mappingActions: ImportMappingActions,
        commitActions: ImportCommitActions,
        albumActions: DraftAlbumActions,
        onMovePane: @escaping (Data, PaneMove) -> Void,
        onIdentify: @escaping () -> Void,
        onSearchForRelease: @escaping () -> Void,
        onResetToFileMetadata: @escaping () -> Void,
        onClearMetadata: @escaping () -> Void,
        onUnlink: @escaping () -> Void,
        onEditCover: @escaping () -> Void,
        onDropCoverImage: @escaping (String) -> Void,
        onDropFailed: @escaping @MainActor (DisplayError) -> Void,
        onNavigateToPlacement: @escaping (Data) -> Void
    ) {
        self.candidate = candidate
        self.isSelected = isSelected
        self.importStore = importStore
        self.identifyFollower = identifyFollower
        self.libraryStatus = libraryStatus
        self.hasCoverOptions = hasCoverOptions
        self.coverContent = coverContent
        self.editActions = editActions
        self.editingCommands = editingCommands
        self.endEditing = endEditing
        self.onSelectDestination = onSelectDestination
        self.mappingActions = mappingActions
        self.commitActions = commitActions
        self.albumActions = albumActions
        self.onMovePane = onMovePane
        self.onIdentify = onIdentify
        self.onSearchForRelease = onSearchForRelease
        self.onResetToFileMetadata = onResetToFileMetadata
        self.onClearMetadata = onClearMetadata
        self.onUnlink = onUnlink
        self.onEditCover = onEditCover
        self.onDropCoverImage = onDropCoverImage
        self.onDropFailed = onDropFailed
        self.onNavigateToPlacement = onNavigateToPlacement
    }

    public var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: ThemeSpace.group) {
                MacImportFolderLine(
                    tab: candidate.tab,
                    folderName: candidate.displayName,
                    folderPaths: candidate.sourceFolderPaths,
                    onNavigateToPlacement: {
                        onNavigateToPlacement(candidate.key)
                    }
                )
                banners
                editor
            }
            .padding(.horizontal, ThemeSpace.section)
            .padding(.top, ThemeSpace.section)
            .padding(.bottom, ThemeSpace.page)
        }
        .countsLayout(countsBody)
    }

    /// Whether the folder takes changes: it is the selected one, and core can
    /// act on it. The views that turn off read it in their own bodies, and it
    /// reads the store for the head core last sent.
    private var actionable: Reading<Bool> {
        let isSelected = isSelected
        let importStore = importStore
        let key = candidate.key
        return .live {
            guard isSelected(), let shown = importStore.shownCandidate,
                shown.key == key
            else { return false }
            return shown.head?.actionable == true
        }
    }

    private var searching: Bool {
        candidate.metadataPresentation == .findOnline
    }

    /// The release editor over the candidate's draft, or Find online while
    /// the draft is still a read away.
    @ViewBuilder
    private var editor: some View {
        if let summary = candidate.draft.summary {
            let edit = summary.metadataDraft
            MacReleaseEditor(
                actionRow: .importing(commitControls(summary)),
                commands: ReleaseEditorCommands(
                    identifyAutomatically: onIdentify,
                    search: onSearchForRelease,
                    metadataCommand: { command in
                        command.run(
                            resetToFileMetadata: onResetToFileMetadata,
                            clearMetadata: onClearMetadata
                        )
                    },
                    unlink: onUnlink,
                    identifyEnabled: .live {
                        [importStore, key = candidate.key] in
                        !importStore.isApplyingMetadata(forKey: key)
                    }
                ),
                card: ReleaseEditorCard(
                    values: { edit },
                    pressingOffers: { summary.pressingOffers },
                    albumPeople: { candidate.draft.albumArtists },
                    writer: editActions,
                    cover: ReleaseCover(
                        content: { coverContent },
                        onEdit: hasCoverOptions ? onEditCover : nil,
                        drop: ReleaseCoverDrop(
                            enabled: actionable,
                            send: onDropCoverImage,
                            failed: onDropFailed
                        )
                    ),
                    sourceAudio: { summary.sourceAudio },
                    // A blank draft files under nothing yet.
                    album: {
                        candidate.metadataDraftIsBlank
                            ? nil : candidate.draft.filedAlbum
                    },
                    albumActions: albumActions
                ),
                catalogs: .value(
                    ReleaseEditorCatalogs(
                        records: candidate.records,
                        discogsPage: candidate.discogsPage,
                        link: summary.releaseLink
                    )
                ),
                tracks: ReleaseEditorTracks(
                    images: {
                        candidate.draft.images?.images
                            .map {
                                ImportImage($0, open: mappingActions.openImages)
                            }
                    },
                    sides: { candidate.draft.tracks?.sides },
                    files: { candidate.draft.files?.rows },
                    actions: mappingActions.trackTable
                ),
                editingCommands: editingCommands,
                editable: actionable,
                searching: searching,
                search: { onlineBrowser }
            )
        }
        else if searching {
            onlineBrowser
        }
        else {
            // The candidate's draft is a local read; nothing shows until it
            // lands.
            Color.clear
                .frame(maxWidth: .infinity, minHeight: 180)
        }
    }

    private var onlineBrowser: some View {
        ImportOnlineMetadataBrowser(
            candidate: candidate,
            importStore: importStore,
            identifyFollower: identifyFollower,
            endEditing: endEditing,
            onMovePane: onMovePane
        )
        .equatable()
        // The editor's `editable` leaves identification's results on.
        .enabled(while: isSelected)
    }

    /// The card's commit row over the draft's `summary`, absent while the
    /// draft is entirely blank.
    private func commitControls(
        _ summary: BridgeCandidateDraftSummary
    ) -> ImportCommitControls? {
        guard !summary.metadataDraftIsBlank else {
            return nil
        }
        return ImportCommitControls(
            untitledTrackCount: Int(summary.untitledTrackCount),
            folderCheck: candidate.folderCheck,
            leftOutAudio: candidate.draft.leftOut,
            importStatus: candidate.importStatus,
            selectDestination: onSelectDestination,
            actions: commitActions,
        )
    }

    @ViewBuilder
    private var banners: some View {
        if candidate.head != nil {
            ImportConfirmationBanners(
                libraryStatus: libraryStatus,
                importStatus: candidate.importStatus,
                // Find online states the pane's failure while it stands in
                // the editor's place.
                error: searching ? nil : candidate.error,
                failure: candidate.failure,
                canEdit: actionable,
                onRetry: commitActions.confirmImport,
                onViewInLibrary: commitActions.viewInLibrary,
            )
        }
    }
}
