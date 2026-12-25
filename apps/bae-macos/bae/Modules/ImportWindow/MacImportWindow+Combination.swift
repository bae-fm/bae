import BaeKit
import BaeKitStore
import MacComponents
import SwiftUI
import os.log

private let importCombinationLogger = Logger.bae("ImportCombination")

extension MacImportWindow {
    func revealCandidateSources(_ key: Data) {
        let taskKey = ImportTaskKey.revealSources(key)
        candidateMutationTasks[taskKey]?.cancel()
        candidateMutationTasks[taskKey] = UnansweredCommand.task(
            counting: importer.unanswered
        ) {
            defer { candidateMutationTasks[taskKey] = nil }
            do {
                let paths = try await importer.candidateSourceFolders(key)
                try Task.checkCancellation()
                for path in paths { SystemActions.revealInFinder(folder: path) }
            }
            catch is CancellationError {}
            catch { uiStore.showError(error) }
        }
    }

    /// Read the release at `key` as the folders it is made of: a broken
    /// combined row's "Keep as separate releases".
    func separateCandidate(_ key: Data) {
        candidateMutationTasks[.candidate(key)]?.cancel()
        candidateMutationTasks[.candidate(key)] = UnansweredCommand.task(
            counting: importer.unanswered
        ) {
            defer { candidateMutationTasks[.candidate(key)] = nil }
            guard await commitAndEndEditing(over: [key]) == .stored else {
                return
            }
            do {
                try await importer.separateCandidate(key)
            }
            catch is CancellationError {}
            catch {
                uiStore.showError(error)
            }
        }
    }

    /// Read the release at `key`, which the pane shows, as the folders it is
    /// made of: the pane's "Keep as separate releases". ImportSelection
    /// selects the releases it returns. The pane shows a release until core
    /// answers a new selection, so this does nothing once `key` has left the
    /// selection.
    func separateShownCandidate(_ key: Data) {
        guard importSelection.keys.contains(key) else {
            importCombinationLogger.debug(
                "not separating \(bridgeCandidateKeyText(candidateKey: key)), which left the selection"
            )
            return
        }
        let taskKey = ImportTaskKey.separateSelection
        candidateMutationTasks[taskKey]?.cancel()
        candidateMutationTasks[taskKey] = UnansweredCommand.task(
            counting: importer.unanswered
        ) {
            defer { candidateMutationTasks[taskKey] = nil }
            guard await commitAndEndEditing(over: [key]) == .stored else {
                return
            }
            do {
                try await importSelection.separate(key)
            }
            catch is CancellationError {}
            catch {
                uiStore.showError(error)
            }
        }
    }

    /// Read every release below the folder `key` names as one: a group
    /// header's "Combine as one release". The release it makes is selected and
    /// revealed.
    func combineFolder(_ key: BridgeFolderReleaseDecisionKey) {
        let taskKey = ImportTaskKey.combineFolder(key)
        candidateMutationTasks[taskKey]?.cancel()
        candidateMutationTasks[taskKey] = UnansweredCommand.task(
            counting: importer.unanswered
        ) {
            defer { candidateMutationTasks[taskKey] = nil }
            guard
                await commitAndEndEditingBeforeCombiningFolder() == .stored
            else { return }
            do {
                let release = try await importer.combineFolder(key)
                try Task.checkCancellation()
                uiStore.revealImportCandidateIfImporting(release)
            }
            catch is CancellationError {}
            catch {
                uiStore.showError(error)
            }
        }
    }
}
