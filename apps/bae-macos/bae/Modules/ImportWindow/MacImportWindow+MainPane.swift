import BaeKit
import BaeKitStore
import ImportConfirmation
import MacComponents
import MacServices
import ReleaseEditing
import SwiftUI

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
            onCancelAllImports: {
                UnansweredCommand.task(counting: importer.unanswered) {
                    do { try await importer.cancelAllImports() }
                    catch { uiStore.showError(error) }
                }
            }
        )
    }

    // MARK: - Main pane

    /// The mapping pane for the selected candidate: metadata source, mapping
    /// table, and commit bar. What is in flight for it is read by the leaves
    /// that draw it, so a progress step redraws those alone.
    func mainPane(for candidate: Candidate) -> some View {
        // Until the newly selected folder's reads have answered, the pane
        // draws the previous one, which takes no change. The selection's keys
        // change before the read of what they hold answers. The views that
        // turn off read the keys, so a change to them runs no body here.
        let selection = importSelection
        let key = candidate.key
        let isSelected = Reading<Bool>
            .live { selection.keys.contains(key) }
        return VStack(spacing: 0) {
            if case .folder(_, .several(let parts)) = candidate.source {
                ImportCombinedSourceView(
                    parts: parts,
                    canSeparate: candidate.live?.offers
                        .contains { $0.action == .separate } == true,
                    isSelected: isSelected,
                    onSeparate: { separateShownCandidate(candidate.key) }
                )
            }
            mappingPane(for: candidate, isSelected: isSelected)
        }
        // The text in the fields, an open question and the scroll place belong
        // to one folder. The follower outlives them.
        .id(candidate.key)
        // Only results the person was looking at stay while the next folder's
        // are read, not those of a folder from before.
        .onChange(of: isOnFindOnline(candidate), initial: true) {
            _,
            onFindOnline in
            if !onFindOnline { identifyFollower.stop() }
        }
        .onDisappear { identifyFollower.stop() }
    }

    private func isOnFindOnline(_ candidate: Candidate) -> Bool {
        switch candidate.importStatus {
        case .complete, .importing: false
        case .error, nil: candidate.metadataPresentation == .findOnline
        }
    }

    @ViewBuilder
    private func mappingPane(
        for candidate: Candidate,
        isSelected: Reading<Bool>
    ) -> some View {
        switch candidate.importStatus {
        case .complete(let release):
            let releaseEditor = releaseEditor
            let mappingActions = mappingActions(for: candidate)
            ScrollView {
                MacImportFolderImported(
                    candidate: candidate,
                    isSelected: isSelected,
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
                coverContent: candidate.cover
            )
        case .error, nil:
            preparingMappingPane(for: candidate, isSelected: isSelected)
        }
    }

    private func preparingMappingPane(
        for candidate: Candidate,
        isSelected: Reading<Bool>
    ) -> some View {
        MacImportFolder(
            candidate: candidate,
            isSelected: isSelected,
            importStore: importStore,
            identifyFollower: identifyFollower,
            libraryStatus: candidate.pickedLibraryStatus,
            hasCoverOptions: candidate.draft.summary?.hasCoverOptions == true,
            coverContent: candidate.cover,
            editActions: editActions(for: candidate),
            editingCommands: editingCommands,
            endEditing: commitAndEndEditing(of:),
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
            onDropFailed: { uiStore.showError($0) },
            onNavigateToPlacement: { key in
                uiStore.navigateToImportCandidate(key)
            },
        )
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
                importer.draftChangeTasks(of: key)
                    .start(
                        counting: importer.unanswered
                    ) {
                        await saveCandidateEdit(key) {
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
            changeTasks: importer.draftChangeTasks(of: key),
            setField: { field, value in
                await saveCandidateEdit(key) {
                    try await importer.setCandidateEditField(key, field, value)
                }
            },
            changeLabels: { changes in
                await saveCandidateList {
                    try await importer.changeCandidateLabels(key, changes)
                }
            },
            changeBarcodes: { changes in
                await saveCandidateList {
                    try await importer.changeCandidateBarcodes(key, changes)
                }
            },
            listWrites: importer.draftWrites[key],
            setPressingFact: { fact in
                _ = await saveCandidateEdit(key) {
                    try await importer.setCandidatePressingFact(key, fact)
                }
            },
            editAlbumPeople: { edit in
                _ = await saveCandidateEdit(key) {
                    try await importer.editCandidateAlbumPeople(key, edit)
                }
            }
        )
    }

    /// Run `save` once the draft writes of `candidateKey` asked for before it
    /// have ended.
    private func saveCandidateEdit(
        _ candidateKey: Data,
        _ save: @escaping @MainActor () async throws -> Void
    ) async -> CommitAnswer {
        await answerCandidateEdit {
            try await importer.draftWrites[candidateKey]
                .perform(
                    counting: importer.unanswered,
                    save
                )
        }
    }

    /// Run `save`, a list's write, in the turn its change took. It runs in a
    /// task of its own: a later change to a field cancels this one, which
    /// would drop core's call and count as a refusal.
    private func saveCandidateList(
        _ save: @escaping @MainActor () async throws -> Void
    ) async -> CommitAnswer {
        await Task { await answerCandidateEdit(save) }.value
    }

    /// Run `save` now, and tell the person why core refused it.
    private func answerCandidateEdit(
        _ save: @MainActor () async throws -> Void
    ) async -> CommitAnswer {
        do {
            try await save()
            return .stored
        }
        catch is CancellationError {
            return .notStored
        }
        catch {
            if let failure = DisplayError(error)?
                .rewording({
                    String(localized: "Could not save that change: \($0)")
                })
            {
                uiStore.showError(failure)
            }
            return .notStored
        }
    }

    /// Open Change cover on the candidate at `key`.
    private func presentCoverPicker(forKey key: Data) {
        uiStore.presentSheet(size: CoverGalleryFrame.sheetSize(in:)) { close in
            MacAlbumChangeCover(
                owner: .candidate(
                    key: key,
                    open: { importer.coverGallery() }
                ),
                lightboxLoad: LightboxImageLoad(),
                counting: importer.unanswered,
                changeTasks: importer.coverChangeTasks(of: key),
                findRelease: MacFindRelease(action: {
                    close()
                    movePane(.findOnline, forKey: key)
                }),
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
        importer.coverChangeTasks(of: key)
            .start(
                counting: importer.unanswered
            ) {
                do {
                    try await importer.setCandidateCover(key, selection)
                }
                catch is CancellationError {}
                catch {
                    if let failure = DisplayError(error)?
                        .rewording({
                            String(
                                localized: "Could not change the cover: \($0)"
                            )
                        })
                    {
                        uiStore.showError(failure)
                    }
                }
            }
    }
}
