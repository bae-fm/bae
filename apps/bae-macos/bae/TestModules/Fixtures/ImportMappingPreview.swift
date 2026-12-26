import BaeKit
import BaeKitServices
import BaeKitStore
import SwiftUI

@testable import MacComponents
@testable import MacServices
@testable import ReleaseEditing
@testable import bae

/// The stores every import shot reads plus the app's window background,
/// injected as one modifier: ImageStore + UiStore for the search pane and
/// the lightbox, ImportSelection for the list and the pane a selection
/// opens, Library for artist search, OutboxStore + ConfigStore for
/// the commit bar, Importer for the Find online header's source
/// checkboxes, the primary window's values the Import tab reads (Settings
/// for the metadata sources), and `windowBackground()` so the shot
/// reproduces the shell the panes are transparent over.
extension View {
    func importPreviewEnvironment() -> some View {
        self
            .environment(PreviewData.artImageStore())
            .importPreviewStores()
            .windowBackground()
    }

    /// [`importPreviewEnvironment()`] with its images from `images`, for
    /// a screenshot that waits until they are there.
    func importPreviewEnvironment(images: ImageStore) -> some View {
        self
            .environment(images)
            .importPreviewStores()
            .windowBackground()
    }

    /// Every store of [`importPreviewEnvironment()`] but its images. The
    /// images are injected where the modifier names them, so the
    /// environment audit can read their type off the call it sees.
    func importPreviewStores(syncs: Bool = true) -> some View {
        self
            .environment(UiStore())
            .environment(ImportSelection())
            .environment(OutboxStore(uploadsPaused: false))
            .environment(
                PreviewData.configStore(
                    storage: syncs ? PreviewData.previewStorage : nil
                )
            )
            .environment(Importer.stub())
            .environment(Library.stub())
            .environment(Playback.stub())
            .environment(PreviewData.releaseEditor())
            .environment(SettingsNavigation())
            .mainWindowPreviewEnvironment()
    }
}

/// Scene builder for the mapping pane — fixes the callbacks and the
/// stores, exposing only the candidate and the editor a permutation varies.
enum ImportMappingPreview {
    @MainActor
    static func make(
        candidate: Candidate,
        libraryStatus: BridgeLibraryStatus? = nil,
        read: CandidateIdentifyRead? = nil
    ) -> some View {
        let store = ImportStore()
        store.selectedCandidates[candidate.key] = candidate
        return MacImportFolder(
            candidate: candidate,
            isSelected: .value(true),
            importStore: store,
            identifyFollower: CandidateIdentifyFollower(),
            isApplyingMetadata: false,
            libraryStatus: libraryStatus,
            hasCoverOptions: true,
            coverContent: nil,
            editActions: ReleaseFieldWriter.withoutForm(),
            editingCommands: EditingCommitCommands(),
            endEditing: { _ in Task { .stored } },
            onSelectDestination: { _ in },
            mappingActions: inertMappingActions(),
            commitActions: ImportCommitActions(
                confirmImport: {},
                viewInLibrary: { _ in },
            ),
            albumActions: DraftAlbumActions(
                pick: { _ in },
                search: { _ in .fixed([]) }
            ),
            onMovePane: { _, _ in },
            onIdentify: {},
            onSearchForRelease: {},
            onResetToFileMetadata: {},
            onClearMetadata: {},
            onUnlink: {},
            onEditCover: {},
            onDropCoverImage: { _ in },
            onNavigateToPlacement: { _ in },
        )
        .environment(store)
        .environment(Importer.stub())
        // The pane's leaves read what is in flight by the candidate's key.
        .environment(
            \.heldCandidateIdentify,
            read.map { [candidate.key: $0] } ?? [:]
        )
    }
}

/// Every control wired to nothing, so a shot renders the real rows
/// without a store behind them.
func inertMappingActions() -> ImportMappingActions {
    ImportMappingActions(
        sheetCaption: SheetCaptionActions(
            open: { _, _ in },
            place: { _, _ in },
            bind: { _, _, _ in }
        ),
        openImages: { _ in },
        preview: { _ in },
        stopPreview: {},
        editTrack: { _, _ in .stored },
        changeTasks: .uncounted
    )
}
