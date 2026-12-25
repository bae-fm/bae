import BaeKit
import BaeKitServices
import BaeKitStore
import MacComponents
import MacServices
import SwiftUI

extension MacImportWindow {
    /// Run one action the selection or a row's menu offers — the pane a
    /// selection opens and the list's menu offer the same actions. One that
    /// replaces what a person may have chosen is asked about first.
    func requestCandidateAction(_ offer: ImportCandidateActionOffer) {
        guard offer.enabled else { return }
        if offer.action.needsConfirmation {
            candidateActionConfirmation = offer
            return
        }
        performCandidateAction(offer)
    }

    /// Every action runs over the selected rows, so a row's own action first
    /// makes that row the selection.
    func performCandidateAction(_ offer: ImportCandidateActionOffer) {
        if offer.action == .revealFolder, let key = offer.rowKey {
            revealCandidateSources(key)
            return
        }
        // One run over the selection at a time; the pane shows it running.
        guard !importSelection.isRunning else { return }
        // The row is selected and its run starts at the press, so what is
        // asked for next finds the run under way.
        if let key = offer.rowKey { listSlot.selectOnly(key) }
        let taskKey = ImportTaskKey.selectionAction
        candidateMutationTasks[taskKey]?.cancel()
        candidateMutationTasks[taskKey] = nil
        switch offer.action {
        case .resetToFileMetadata, .clearMetadata:
            // These write the draft of each folder, and each folder records
            // the change from the press.
            let ended = importer.draftWrites.press(over: importSelection.keys)
            importSelection.start(offer.action, uiStore: uiStore) {
                keys,
                run in
                defer { ended() }
                await changeDrafts(of: keys, with: run)
            }
        case .combine:
            candidateMutationTasks[taskKey] = UnansweredCommand.task(
                counting: importer.unanswered
            ) {
                defer { candidateMutationTasks[taskKey] = nil }
                let selected = importSelection.keys
                guard await commitAndEndEditing(over: selected) == .stored
                else { return }
                await ImportCandidateCombineAction(
                    selection: importSelection,
                    keys: selected,
                    uiStore: uiStore
                )
                .run()
            }
        case .revealFolder:
            revealSelectionSources()
        case .import:
            importSelection.start(offer.action, uiStore: uiStore) {
                keys,
                run in
                guard
                    await commitAndEndEditing(
                        toImport: keys,
                        selectingRefused: true
                    ) == .stored
                else { return }
                _ = await run()
            }
        case .identify, .cancelIdentification, .cancelImport,
            .retryIdentification, .separate, .skip, .restore:
            importSelection.start(offer.action, uiStore: uiStore) {
                keys,
                run in
                guard await commitAndEndEditing(over: keys) == .stored
                else { return }
                _ = await run()
            }
        }
    }

    /// Show every selected folder in Finder.
    private func revealSelectionSources() {
        let taskKey = ImportTaskKey.revealSelection
        candidateMutationTasks[taskKey]?.cancel()
        candidateMutationTasks[taskKey] = UnansweredCommand.task(
            counting: importer.unanswered
        ) {
            defer { candidateMutationTasks[taskKey] = nil }
            do {
                let paths = try await importSelection.sourceFolders()
                try Task.checkCancellation()
                for path in paths { filePanels.reveal(folder: path) }
            }
            catch is CancellationError {}
            catch { uiStore.showError(error) }
        }
    }
}
