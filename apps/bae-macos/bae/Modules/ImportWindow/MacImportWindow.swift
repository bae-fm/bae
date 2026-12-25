import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import MacComponents
import MacServices
import ReleaseEditing
import SwiftUI
import os.log

private let importWindowLogger = Logger.bae("ImportWindow")

public struct MacImportWindow: View {
    @CountsBody(MacImportWindow.self)
    private var countsBody

    /// End the window's active field edit before a metadata source replaces
    /// the candidate draft.
    let endEditing: () -> Void

    public init(endEditing: @escaping () -> Void) {
        self.endEditing = endEditing
    }

    @Environment(Importer.self)
    var importer
    @Environment(PreviewAudio.self)
    var previewAudio
    @Environment(Playback.self)
    var playback
    @Environment(ReleaseEditor.self)
    var releaseEditor
    @Environment(ImportStore.self)
    var importStore

    /// Store where imports go; the destination shows only when the library
    /// syncs.
    func setImportDestination(_ destination: BridgeImportDestination) {
        UnansweredCommand.task(counting: importer.unanswered) {
            do { try await importer.setImportDestination(destination) }
            catch { uiStore.showError(error) }
        }
    }

    /// Candidate commands by what they act on; a repeated command cancels the
    /// one it replaces. Leaving the view cancels the reads that reveal folders
    /// and leaves the writes running.
    @State
    var candidateMutationTasks: [ImportTaskKey: Task<Void, Never>] = [:]
    /// The *Import* or *Retry import* that waits for core to answer each
    /// change to the folder, before the import is sent.
    @State
    var importWaitingForWrites: Task<Void, Never>?
    /// Commits the active field edit before a metadata source replaces the
    /// draft.
    @State
    var editingCommands = EditingCommitCommands()
    /// An action awaiting confirmation because it replaces the person's
    /// choices.
    @State
    var candidateActionConfirmation: ImportCandidateActionOffer?
    @Environment(UiStore.self)
    var uiStore
    @Environment(ImportListSlot.self)
    var listSlot
    @Environment(ImportSelection.self)
    var importSelection

    var selectedCandidate: Candidate? {
        importSelection.summary.single?.candidateKey
            .flatMap {
                importStore.candidateShown(whileSelecting: $0)
            }
    }

    /// The selected folder that failed validation, once its read lands.
    var selectedInvalidCandidate: InvalidFolder? {
        importSelection.summary.single?.invalidCandidateKey
            .flatMap {
                importStore.invalidCandidateShown(whileSelecting: $0)
            }
    }

    /// Store the field with the focus and end its editing, before a command
    /// over the folders of `candidateKeys`. Returns once the draft writes of
    /// those folders asked for before it have ended, so that what the caller
    /// asks core next comes after them. Answers `notStored` when core refused
    /// the field's text or one of those writes.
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
        // made above, so that their turns are taken.
        await Task {
            await writes.ended(of: candidateKeys, counting: unanswered)
        }
        .value
        let text = await EditingCommitCommands.answer(of: field)
        let folderRefused = showRefusedFolder(since: before, by: refused)
        return text == .stored && !folderRefused ? .stored : .notStored
    }

    /// Store the field with the focus and end its editing, then run `change`,
    /// one call that writes the drafts of `candidateKeys` and answers with
    /// those core failed on. `command` is the record of `change` made at the
    /// press. `change` takes its place among each folder's draft writes: it
    /// runs after those asked for before this call, and not at all when core
    /// refused one of them or the field's text, and those asked for while it
    /// runs, an import's wait included, come after it.
    func changeDrafts(
        of candidateKeys: Set<Data>,
        as command: KeyedSerialCommands<Data>.ExpectedCommand?,
        with change: @escaping @MainActor () async -> Set<Data>
    ) async {
        let writes = importer.draftWrites
        let refused = { writes.failures(of: [$0]) }
        let before = refusals(of: candidateKeys, by: refused)
        let field = editingCommands.sendActiveEdits()
        endEditing()
        // A task made now runs after those of the fields' writes, made above,
        // so that the turns taken next come after theirs.
        await Task {}.value
        await writes.perform(
            over: candidateKeys,
            as: command,
            counting: importer.unanswered
        ) {
            let text = await EditingCommitCommands.answer(of: field)
            let folderRefused = showRefusedFolder(since: before, by: refused)
            guard text == .stored, !folderRefused else { return [] }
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

    /// Select the first folder of `before` of which `refused` counts more
    /// changes than it did then, whose pane says why core refused one, and
    /// answer whether there is one. A selection's pane states no folder's
    /// failure.
    private func showRefusedFolder(
        since before: [Data: Int],
        by refused: (Data) -> Int
    ) -> Bool {
        guard
            let key = Set(before.keys).inByteOrder
                .first(where: { refused($0) != before[$0] })
        else { return false }
        importWindowLogger.warning(
            "core refused a change to \(bridgeCandidateKeyText(candidateKey: key)), so the command does nothing"
        )
        listSlot.selectOnly(key)
        return true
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
        await Task { await writes.ended(counting: unanswered) }.value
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
    /// field's text, or when the calling task is cancelled.
    ///
    /// Call it from a task, as `commitAndEndEditing(of:)`.
    func commitAndEndEditing(
        toImport candidateKeys: Set<Data>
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
            let folderRefused = showRefusedFolder(since: before, by: refused)
            guard text == .stored, !folderRefused else { return .notStored }
            // A field the person went to meanwhile may have text core has
            // not got.
            field = editingCommands.sendActiveEdits()
        } while field != nil
        return .stored
    }

    public var body: some View {
        VStack(spacing: 0) {
            ZStack {
                if let failure = listSlot.loadFailure {
                    MacImportListFailed(
                        failure: failure,
                        onRetry: { listSlot.startLoad() }
                    )
                }
                else if let hasWatchedFolders = importStore.hasWatchedFolders {
                    if hasWatchedFolders {
                        splitContent
                    }
                    else {
                        MacImportEmptyState()
                    }
                }
                else {
                    Rectangle().fill(Theme.surface)
                }
            }
            .onChange(of: importSelection.summary.single) { _, _ in
                uiStore.closeLightbox()
            }
            .onChange(of: importSelection.summary.single?.candidateKey) {
                cancelImportWaitingForWrites()
            }
            .onDisappear {
                cancelImportWaitingForWrites()
                // The reads that reveal folders end with the view, and the
                // writes run on.
                for (key, task) in candidateMutationTasks {
                    switch key {
                    case .revealSources, .revealSelection:
                        task.cancel()
                    case .candidate, .combineFolder, .separateSelection,
                        .selectionAction:
                        break
                    }
                }
            }
        }
        .macAlert(item: $candidateActionConfirmation) { offer in
            (
                MacAlertWords(
                    String(localized: "Replace selected metadata?"),
                    message: String(
                        localized:
                            "This replaces metadata and cover choices for the selected folders. Source files and track layout are unchanged."
                    )
                ),
                [
                    MacAlertButton(
                        offer.action.label(count: offer.applicable),
                        role: .destructive
                    ) { performCandidateAction(offer) },
                    MacAlertButton(String(localized: "Cancel"), role: .cancel),
                ]
            )
        }
        .countsLayout(countsBody)
    }

    /// Stop watching `path`. Its candidates leave the selection in the same
    /// write that removes them.
    func removeWatchedFolder(_ path: Data) {
        UnansweredCommand.task(counting: importer.unanswered) {
            do {
                try await importer.removeWatchedFolder(path)
            }
            catch {
                if let failure = DisplayError(error)?
                    .rewording({
                        String(localized: "Could not remove folder: \($0)")
                    })
                {
                    uiStore.showError(failure)
                }
            }
        }
    }

    func refreshWatchedFolder(_ folder: BridgeWatchedFolderScanStatus) {
        uiStore.setWatchedFolderRefreshing(folder.folder.path, true)
        UnansweredCommand.task(counting: importer.unanswered) {
            defer {
                uiStore.setWatchedFolderRefreshing(
                    folder.folder.path,
                    false
                )
            }
            do {
                try await importer.refreshWatchedFolder(
                    folder.folder.path
                )
            }
            catch {
                guard let displayed = DisplayError(error) else {
                    return
                }
                uiStore.showError(
                    displayed.addingContext(
                        "\(folder.folder.name) (\(folder.folder.pathText))"
                    )
                )
            }
        }
    }
}

/// What one of the import view's candidate commands acts on.
enum ImportTaskKey: Hashable {
    /// A write to one candidate, by its key.
    case candidate(Data)
    /// Revealing one candidate's folders in Finder.
    case revealSources(Data)
    /// Reading every release below a folder as one.
    case combineFolder(BridgeFolderReleaseDecisionKey)
    case separateSelection
    case selectionAction
    case revealSelection
}
