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
        let draftCommand = expectedDraftCommand(for: offer)
        let taskKey = ImportTaskKey.selectionAction
        candidateMutationTasks[taskKey]?.cancel()
        candidateMutationTasks[taskKey] = UnansweredCommand.task(
            counting: importer.unanswered
        ) {
            defer { candidateMutationTasks[taskKey] = nil }
            if let key = offer.rowKey { listSlot.selectOnly(key) }
            switch offer.action {
            case .combine:
                let selected = importSelection.keys
                guard await commitAndEndEditing(over: selected) == .stored
                else { return }
                await ImportCandidateCombineAction(
                    selection: importSelection,
                    keys: selected,
                    uiStore: uiStore
                )
                .run()
            case .revealFolder:
                revealSelectionSources()
            case .import:
                importSelection.start(offer.action, uiStore: uiStore) {
                    keys,
                    run in
                    guard await commitAndEndEditing(toImport: keys) == .stored
                    else { return }
                    _ = await run()
                }
            case .resetToFileMetadata, .clearMetadata:
                // These write the draft of each folder.
                let started = importSelection.start(
                    offer.action,
                    uiStore: uiStore
                ) {
                    await changeDrafts(of: $0, as: draftCommand, with: $1)
                }
                // Another run started first, so this one takes no turn.
                if started == nil, let draftCommand {
                    importer.draftWrites.withdraw(draftCommand)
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
    }

    /// Records a command of `offer` that writes drafts, at the press: it takes
    /// its turns among the folders' writes after other work, and an import
    /// pressed meanwhile waits for it.
    private func expectedDraftCommand(
        for offer: ImportCandidateActionOffer
    ) -> KeyedSerialCommands<Data>.ExpectedCommand? {
        switch offer.action {
        case .resetToFileMetadata, .clearMetadata:
            importer.draftWrites.expect(
                over: offer.rowKey.map { [$0] } ?? importSelection.keys
            )
        case .import, .identify, .cancelIdentification, .cancelImport,
            .retryIdentification, .combine, .separate, .skip, .restore,
            .revealFolder:
            nil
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
