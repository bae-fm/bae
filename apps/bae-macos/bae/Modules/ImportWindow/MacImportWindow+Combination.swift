import BaeKit
import BaeKitServices
import BaeKitStore
import MacComponents
import SwiftUI
import os.log

private let importCombinationLogger = Logger.bae("ImportCombination")

extension MacImportWindow {
    func revealCandidateSources(_ key: Data) {
        commandSlots[.revealSources(key)]
            .replace(counting: importer.unanswered) {
                do {
                    let paths = try await importer.candidateSourceFolders(key)
                    try Task.checkCancellation()
                    for path in paths { filePanels.reveal(folder: path) }
                }
                catch is CancellationError {}
                catch { uiStore.showError(error) }
            }
    }

    /// Read the release at `key` as the folders it is made of: a broken
    /// combined row's "Keep as separate releases".
    func separateCandidate(_ key: Data) {
        commandSlots[.candidate(key)]
            .replace(counting: importer.unanswered) {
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
        commandSlots[.separateSelection]
            .replace(counting: importer.unanswered) {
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
        commandSlots[.combineFolder(key)]
            .replace(counting: importer.unanswered) {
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
