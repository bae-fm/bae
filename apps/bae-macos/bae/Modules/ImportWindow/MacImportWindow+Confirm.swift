import BaeKit
import BaeKitStore
import MacServices
import SwiftUI
import os.log

private let importConfirmLogger = Logger.bae("ImportConfirm")

// MARK: - Commit

extension MacImportWindow {
    /// Commit the selected candidate, once core stored the focused field and
    /// answered each write of the folder made before the press; core holds
    /// everything it commits. Nothing starts when core refuses the text or one
    /// of those writes. A press while an import waits does nothing.
    ///
    /// A failure — a folder that moved, an album title left empty — lands on
    /// the candidate's banner and the fields stay as they were.
    func commitConfirmedImport(candidate: Candidate) {
        guard case .folder = candidate.source, importWaitingForWrites == nil
        else {
            return
        }
        let pick = importStore.pickInFlight(forKey: candidate.key)
        importWaitingForWrites = UnansweredCommand.task(
            counting: importer.unanswered
        ) {
            let stored = await commitAndEndEditing(of: candidate.key)
            // Asked in this task, which runs after that of a cover dropped
            // before the press.
            let cover = importer.coverWritesEnded(candidate.key)
            let fields = await stored.value
            let coverStored = await cover.value
            // The pick's task states its failure in the store as it ends.
            if fields == .notStored { await pick?.value }
            // Whoever cancelled the wait cleared it.
            guard !Task.isCancelled else { return }
            importWaitingForWrites = nil
            guard fields == .stored, coverStored else {
                // A pick that failed says why on its Find online row alone,
                // which the person has left.
                if pick != nil,
                    let failure = importStore.releaseSelectionFailure(
                        forKey: candidate.key
                    )
                {
                    uiStore.showError(failure.error)
                }
                return
            }
            runCandidateMutation(candidate: candidate) {
                try await importer.startImport(candidate.key)
            }
        }
    }

    /// Start no import that still waits for a write. The write goes on, and so
    /// does an import already sent.
    func cancelImportWaitingForWrites() {
        importWaitingForWrites?.cancel()
        importWaitingForWrites = nil
    }

    /// Run one of the pane's commands. Core clears the failure the pane states
    /// as it starts and stores this one's in its place, so a failure comes
    /// back here only when the pane does not state it.
    private func runCandidateMutation(
        candidate: Candidate,
        operation: @escaping @MainActor () async throws -> BridgePaneOutcome
    ) {
        candidateMutationTasks[.candidate(candidate.key)]?.cancel()
        candidateMutationTasks[.candidate(candidate.key)] =
            UnansweredCommand.task(
                counting: importer.unanswered
            ) {
                do {
                    _ = try await operation()
                }
                catch is CancellationError {
                    importConfirmLogger.debug(
                        "candidate command cancelled for \(bridgeCandidateKeyText(candidateKey: candidate.key))"
                    )
                }
                catch {
                    uiStore.showError(error)
                }
            }
    }
}
