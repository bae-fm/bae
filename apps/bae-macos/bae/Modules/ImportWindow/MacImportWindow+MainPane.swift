import BaeKit
import BaeKitStore
import ImportConfirmation
import MacComponents
import MacServices
import ReleaseEditing
import SwiftUI
import os.log

private let mainPaneLogger = Logger.bae("ImportMainPane")

// MARK: - Candidate list and main pane

extension MacImportWindow {
    var candidateList: some View {
        MacImportSidebarContainer(
            importStore: importStore,
            listSlot: listSlot,
            onAddFolder: {
                uiStore.setImportFolderPickerPresented(true)
            },
            onRemoveFolder: { path in removeWatchedFolder(path) },
            onRefreshFolder: { folder in refreshWatchedFolder(folder) },
            onCombineFolder: { key in combineFolder(key) },
            onSeparate: { key in separateCandidate(key) },
            onShowInLibrary: { release in
                uiStore.navigateToAlbum(
                    release.albumId,
                    releaseId: release.releaseId
                )
            },
            onPerform: requestCandidateAction,
            onCancelAllIdentification: {
                UnansweredCommand.task(counting: importer.unanswered) {
                    do { try await importer.cancelAllIdentification() }
                    catch { uiStore.showError(error) }
                }
            },
            onCancelAllImports: { importer.cancelAllImports() }
        )
    }

    // MARK: - Main pane

    /// The mapping pane for the selected candidate: metadata source, mapping
    /// table, and commit bar. What is in flight for it is read by the leaves
    /// that draw it, so a progress step redraws those alone.
    func mainPane(for candidate: Candidate) -> some View {
        VStack(spacing: 0) {
            if case .folder(_, .several(let parts)) = candidate.source {
                ImportCombinedSourceView(
                    parts: parts,
                    canSeparate: candidate.live?.offers
                        .contains { $0.action == .separate } == true,
                    onSeparate: { separateSelectedCandidate() }
                )
            }
            mappingPane(for: candidate)
        }
        .id(candidate.key)
    }

    @ViewBuilder
    private func mappingPane(for candidate: Candidate) -> some View {
        switch candidate.importStatus {
        case .complete(let release):
            let releaseEditor = releaseEditor
            let mappingActions = mappingActions(for: candidate)
            ScrollView {
                MacImportFolderImported(
                    candidate: candidate,
                    releaseId: release.releaseId,
                    albumId: release.albumId,
                    editCommands: releaseEditor.editCommands(),
                    onViewInLibrary: { uiStore.navigateToAlbum($0) },
                    onOpenImages: mappingActions.openImages,
                    onPlayTrack: { trackId in
                        playback.playRelease(
                            release.releaseId,
                            trackId,
                            false
                        )
                    }
                )
                .id(release.releaseId)
            }
        case .importing(let step):
            MacImportFolderImporting(
                candidate: candidate,
                step: step,
                coverContent: candidate.cover?.imageContent
            )
        case .error, nil:
            preparingMappingPane(for: candidate)
        }
    }

    private func preparingMappingPane(for candidate: Candidate) -> some View {
        MacImportFolder(
            candidate: candidate,
            importStore: importStore,
            isApplyingMetadata: importStore.isApplyingMetadata(
                forKey: candidate.key
            ),
            libraryStatus: candidate.pickedLibraryStatus,
            hasCoverOptions: hasCoverOptions(candidate),
            coverContent: candidate.cover?.imageContent,
            editActions: editActions(for: candidate),
            editingCommands: editingCommands,
            endEditing: commitAndEndEditing,
            onSelectDestination: setImportDestination,
            mappingActions: mappingActions(for: candidate),
            commitActions: commitActions(for: candidate),
            albumActions: albumActions(for: candidate),
            onMovePane: { key, move in movePane(move, forKey: key) },
            onIdentify: { identify(candidate) },
            onSearchForRelease: { searchForRelease(candidate) },
            onResetToFileMetadata: {
                ImportMappingFlow.resetToFileMetadata(
                    key: candidate.key,
                    services: mappingServices
                )
            },
            onClearMetadata: {
                ImportMappingFlow.clearMetadata(
                    key: candidate.key,
                    services: mappingServices
                )
            },
            onUnlink: {
                ImportMappingFlow.unlink(
                    key: candidate.key,
                    services: mappingServices
                )
            },
            onEditCover: { presentCoverPicker(forKey: candidate.key) },
            onDropCoverImage: { fileId in
                selectCover(.releaseImage(fileId: fileId), for: candidate)
            },
            onNavigateToPlacement: { key in
                uiStore.navigateToImportCandidate(key)
            },
        )
        .animation(nil, value: importSelection.summary.single)
    }

    private func commitActions(for candidate: Candidate) -> ImportCommitActions
    {
        ImportCommitActions(
            confirmImport: { commitConfirmedImport(candidate: candidate) },
            viewInLibrary: { uiStore.navigateToAlbum($0) }
        )
    }

    /// The album row's actions: pick a library album or a new album for this
    /// candidate, or leave it to its release's album, and find albums to pick.
    private func albumActions(for candidate: Candidate) -> DraftAlbumActions {
        let key = candidate.key
        return DraftAlbumActions(
            pick: { pick in
                UnansweredCommand.task(counting: importer.unanswered) {
                    await saveCandidateEdit {
                        try await importer.setCandidateAlbum(key, pick)
                    }
                }
            },
            search: releaseEditor.albumSearch
        )
    }

    /// Where one album-level field's typed value goes: a row under this
    /// candidate, written as the field is left.
    private func editActions(for candidate: Candidate) -> ReleaseFieldWriter {
        let key = candidate.key
        return ReleaseFieldWriter(
            setField: { field, value in
                await saveCandidateEdit {
                    try await importer.setCandidateEditField(key, field, value)
                }
            },
            setLabels: { labels in
                await saveCandidateEdit {
                    try await importer.setCandidateLabels(key, labels)
                }
            },
            setBarcodes: { barcodes in
                await saveCandidateEdit {
                    try await importer.setCandidateBarcodes(key, barcodes)
                }
            },
            setPressingFact: { fact in
                await saveCandidateEdit {
                    try await importer.setCandidatePressingFact(key, fact)
                }
            },
            setAlbumPeople: { assignments in
                await saveCandidateEdit {
                    try await importer.setCandidateAlbumPeople(
                        key,
                        assignments
                    )
                }
            }
        )
    }

    private func saveCandidateEdit(
        _ save: @escaping @MainActor () async throws -> Void
    ) async {
        do {
            try await save()
        }
        catch is CancellationError {}
        catch {
            if let failure = DisplayError(error)?
                .rewording({
                    String(localized: "Could not save that change: \($0)")
                })
            {
                uiStore.showError(failure)
            }
        }
    }

    /// Whether the cover is worth opening a picker for: the linked pressing's
    /// or album's remote art, or artwork found in the folder.
    private func hasCoverOptions(_ candidate: Candidate) -> Bool {
        candidate.releaseLink != nil
            || candidate.draft.summary?.hasCoverFiles == true
    }

    /// Open Change cover on the candidate at `key`, on the cover it has as
    /// the picker opens: the cover well keeps this action while its cover
    /// draws the same, so the action reads the cover itself. The pane is
    /// keyed by its candidate, so its well's click comes only while the pane
    /// draws the candidate at `key`.
    private func presentCoverPicker(forKey key: Data) {
        guard let candidate = selectedCandidate, candidate.key == key else {
            uiStore.showError(
                mainPaneLogger.reportBug(
                    operation: "open Change cover",
                    detail:
                        "the pane draws no candidate at key \(key.base64EncodedString())",
                    to: bugReports
                )
            )
            return
        }
        let selectedCover = candidate.cover?.selection
        uiStore.presentSheet(size: CoverGalleryFrame.sheetSize(in:)) { close in
            MacAlbumChangeCover(
                owner: .candidate(
                    key: key,
                    open: { importer.coverGallery() }
                ),
                selectedCover: selectedCover,
                lightboxLoad: LightboxImageLoad(),
                counting: importer.unanswered,
                onFindRelease: {
                    close()
                    movePane(.findOnline, forKey: key)
                },
                refreshCovers: {
                    try await releaseEditor.refreshCandidateCovers(key)
                },
                onSelect: { selection in
                    try await importer.setCandidateCover(key, selection)
                },
                onDone: close,
            )
        }
    }

    private func selectCover(
        _ selection: BridgeCoverSelection,
        for candidate: Candidate
    ) {
        selectCover(selection, forKey: candidate.key)
    }

    private func selectCover(
        _ selection: BridgeCoverSelection,
        forKey key: Data
    ) {
        UnansweredCommand.task(counting: importer.unanswered) {
            do {
                try await importer.setCandidateCover(key, selection)
            }
            catch is CancellationError {}
            catch {
                if let failure = DisplayError(error)?
                    .rewording({
                        String(localized: "Could not change the cover: \($0)")
                    })
                {
                    uiStore.showError(failure)
                }
            }
        }
    }
}
