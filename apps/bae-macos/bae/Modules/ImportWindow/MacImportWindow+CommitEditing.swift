import BaeKit
import BaeKitServices
import BaeKitStore
import Foundation
import MacComponents
import MacServices
import os.log

private let importWindowLogger = Logger.bae("ImportWindow")

/// Each command of the window stores the field with the focus first, so that
/// core has the field's text before it is asked for the command.
extension MacImportWindow {
    /// Store the field with the focus and end its editing, before a command
    /// over the folders of `candidateKeys`. Returns once the draft writes of
    /// those folders asked for before it have ended, so that what the caller
    /// asks core next comes after them. Answers `notStored` when core refused
    /// the field's text or one of those writes, or when the calling task is
    /// cancelled, which leaves the selection as it is.
    func commitAndEndEditing(
        over candidateKeys: Set<Data>
    ) async -> CommitAnswer {
        let writes = importer.draftWrites
        let unanswered = importer.unanswered
        let refused = { writes.failures(of: [$0]) }
        let before = refusals(of: candidateKeys, by: refused)
        let field = editingCommands.sendActiveEdits()
        endEditing()
        // In a task of its own, which runs after those of the fields' writes,
        // made above, so that their turns are taken. Its closure names the
        // main actor: otherwise Swift promises no order for the starts of two
        // tasks.
        await Task { @MainActor in
            await writes.ended(of: candidateKeys, counting: unanswered)
        }
        .value
        let text = await EditingCommitCommands.answer(of: field)
        guard !Task.isCancelled else { return .notStored }
        let folders = refusedFolders(since: before, by: refused)
        showRefusedFolders(folders)
        return text == .stored && folders.isEmpty ? .stored : .notStored
    }

    /// Store the field with the focus and end its editing, then run `change`,
    /// one call that writes the drafts of `candidateKeys` and answers with
    /// those core failed on. `change` takes its place among each folder's draft
    /// writes: it runs after those asked for before this call and after the
    /// covers asked for before it, and the draft writes asked for while it runs
    /// come after it. When core refused one of the earlier writes or covers or
    /// the field's text, `change` does not run, and each folder
    /// counts that as a refused change, and with several folders an alert says
    /// that the command did nothing. A cancelled call does not run `change`
    /// either, and counts nothing.
    func changeDrafts(
        of candidateKeys: Set<Data>,
        with change: @escaping @MainActor () async -> Set<Data>
    ) async {
        let importer = importer
        let writes = importer.draftWrites
        let refused = { writes.failures(of: [$0]) }
        let before = refusals(of: candidateKeys, by: refused)
        // Covers dropped after this call do not stop the command, so their
        // refusals are not counted.
        let covers = importer.coversAnswered(for: candidateKeys)
        // Core's answer to the text sent now: text typed after waits behind
        // the command's turn, so the command cannot wait for its answer.
        let field = editingCommands.sendActiveTexts()
        endEditing()
        // A task made now runs after those of the fields' writes, made above,
        // so that the turns taken next come after theirs. Its closure names
        // the main actor: otherwise Swift promises no order for the starts of
        // two tasks.
        await Task { @MainActor in }.value
        await writes.perform(
            over: candidateKeys,
            counting: importer.unanswered
        ) {
            let text = await EditingCommitCommands.answer(of: field)
            let refusedCovers = await covers.value
            guard !Task.isCancelled else { return [] }
            let folders = refusedFolders(since: before, by: refused)
                .union(refusedCovers)
            showRefusedFolders(folders)
            guard text == .stored, folders.isEmpty else {
                // The other folders' panes state no failure. Refused text and
                // several refused folders have alerts of their own.
                if text == .stored, folders.count == 1,
                    candidateKeys.count > 1
                {
                    uiStore.showError(
                        String(
                            localized:
                                "bae could not save a change in one of the selected folders, so it did not change the metadata of any of them."
                        )
                    )
                }
                return candidateKeys
            }
            return await change()
        }
    }

    /// How many changes `refused` counts of each folder of `candidateKeys`.
    private func refusals(
        of candidateKeys: Set<Data>,
        by refused: (Data) -> Int
    ) -> [Data: Int] {
        Dictionary(
            uniqueKeysWithValues: candidateKeys.map { ($0, refused($0)) }
        )
    }

    /// The folders of `before` of which `refused` counts more changes than it
    /// did then.
    private func refusedFolders(
        since before: [Data: Int],
        by refused: (Data) -> Int
    ) -> Set<Data> {
        Set(before.keys.filter { refused($0) != before[$0] })
    }

    private func logRefusedFolders(_ folders: Set<Data>) {
        for key in folders.inByteOrder {
            importWindowLogger.warning(
                "a change to \(bridgeCandidateKeyText(candidateKey: key)) was not made, so the command does nothing"
            )
        }
    }

    /// Log and select the folders core refused a change of. One folder's pane
    /// says why. A selection's pane states no folder's failure, so with
    /// several folders an alert says that each has one.
    private func showRefusedFolders(_ folders: Set<Data>) {
        guard !folders.isEmpty else { return }
        logRefusedFolders(folders)
        importSelection.select(folders)
        if folders.count > 1 {
            uiStore.showError(
                String(
                    localized:
                        "bae could not save a change in each of the selected folders, so it did not continue. Select a folder by itself to check it."
                )
            )
        }
    }

    /// Store the field with the focus and end its editing, before a folder's
    /// *Combine as one release*, whose releases core alone knows. Returns once
    /// the draft writes of every folder asked for before it have ended, and
    /// answers `notStored` when core refused the field's text.
    func commitAndEndEditingBeforeCombiningFolder() async -> CommitAnswer {
        let writes = importer.draftWrites
        let unanswered = importer.unanswered
        let field = editingCommands.sendActiveEdits()
        endEditing()
        // In a task of its own, which runs after those of the fields' writes,
        // made above, so that their turns are taken. Its closure names the
        // main actor: otherwise Swift promises no order for the starts of two
        // tasks.
        await Task { @MainActor in
            await writes.ended(counting: unanswered)
        }
        .value
        return await EditingCommitCommands.answer(of: field)
    }

    /// Store the field with the focus and end its editing. The answer comes
    /// once the draft writes of `candidateKey` asked for before this call have
    /// ended, those of the fields included, and is `notStored` when core
    /// refused one of them.
    ///
    /// Call it from a task: SwiftUI holds a request sent during a view's action
    /// until the action returns, after the focused field has lost the focus
    /// and so sends nothing. `async` keeps an action from calling it.
    func commitAndEndEditing(
        of candidateKey: Data
    ) async -> Task<CommitAnswer, Never> {
        let writes = importer.draftWrites[candidateKey]
        let failedBefore = writes.failures
        editingCommands.sendActiveEdits()
        endEditing()
        let unanswered = importer.unanswered
        // Asked in a task of its own, which runs after those of the fields'
        // writes, made above, so that its turn comes after theirs.
        return UnansweredCommand.task(counting: unanswered) {
            await writes.enqueue(counting: unanswered) { () -> CommitAnswer in
                writes.failures == failedBefore ? .stored : .notStored
            }
            .value
        }
    }

    /// Store the field with the focus and end its editing, before an import
    /// of `candidateKeys`. Returns once core has answered each change to what
    /// the import commits: those asked for before this call, and those the
    /// person makes while it waits, the text they type meanwhile in a field
    /// included. Answers `notStored` when core refused one of them or a
    /// field's text, or when the calling task is cancelled. When
    /// `selectingRefused`, as a selection's *Import* asks, the folders core
    /// refused a change of become the selection. The pane's *Import* leaves
    /// the selection where it is: the pane shows its folder, and a command
    /// that moved the selection off it has said why.
    ///
    /// Call it from a task, as `commitAndEndEditing(of:)`.
    func commitAndEndEditing(
        toImport candidateKeys: Set<Data>,
        selectingRefused: Bool
    ) async -> CommitAnswer {
        let importer = importer
        let refused = { importer.refusedChanges(to: [$0]) }
        let before = refusals(of: candidateKeys, by: refused)
        var field = editingCommands.sendActiveEdits()
        endEditing()
        repeat {
            let text = await EditingCommitCommands.answer(of: field)
            await importer.changesAnswered(for: candidateKeys)
            guard !Task.isCancelled else { return .notStored }
            let folders = refusedFolders(since: before, by: refused)
            if selectingRefused {
                showRefusedFolders(folders)
            }
            else {
                logRefusedFolders(folders)
            }
            guard text == .stored, folders.isEmpty else { return .notStored }
            // A field the person went to meanwhile may have text core has
            // not got.
            field = editingCommands.sendActiveEdits()
        } while field != nil
        return .stored
    }
}
