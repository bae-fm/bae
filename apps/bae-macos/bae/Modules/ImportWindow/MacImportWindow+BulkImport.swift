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
        let taskKey = ImportTaskKey.selectionAction
        candidateMutationTasks[taskKey]?.cancel()
        switch offer.action {
        case .resetToFileMetadata, .clearMetadata:
            // These write the draft of each folder, so the run starts at the
            // press, and each folder records the change from it.
            candidateMutationTasks[taskKey] = nil
            if let key = offer.rowKey { listSlot.selectOnly(key) }
            let ended = importer.draftWrites.press(over: importSelection.keys)
            importSelection.start(offer.action, uiStore: uiStore) {
                keys,
                run in
                defer { ended() }
                await changeDrafts(of: keys, with: run)
            }
        case .combine:
            startSelectionTask(of: offer) {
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
            startSelectionTask(of: offer) { revealSelectionSources() }
        case .import:
            startSelectionTask(of: offer) {
                importSelection.start(offer.action, uiStore: uiStore) {
                    keys,
                    run in
                    guard await commitAndEndEditing(toImport: keys) == .stored
                    else { return }
                    _ = await run()
                }
            }
        case .identify, .cancelIdentification, .cancelImport,
            .retryIdentification, .separate, .skip, .restore:
            startSelectionTask(of: offer) {
                importSelection.start(offer.action, uiStore: uiStore) {
                    keys,
                    run in
                    guard await commitAndEndEditing(over: keys) == .stored
                    else { return }
                    _ = await run()
                }
            }
        }
    }

    /// Run `action`, what `offer` does, in the selection action's task, once
    /// the row it names is the selection.
    private func startSelectionTask(
        of offer: ImportCandidateActionOffer,
        _ action: @escaping @MainActor () async -> Void
    ) {
        let taskKey = ImportTaskKey.selectionAction
        candidateMutationTasks[taskKey] = UnansweredCommand.task(
            counting: importer.unanswered
        ) {
            defer { candidateMutationTasks[taskKey] = nil }
            if let key = offer.rowKey { listSlot.selectOnly(key) }
            await action()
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
                for path in paths { SystemActions.revealInFinder(folder: path) }
            }
            catch is CancellationError {}
            catch { uiStore.showError(error) }
        }
    }
}
