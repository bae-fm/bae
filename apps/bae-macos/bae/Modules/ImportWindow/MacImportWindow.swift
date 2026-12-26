import AppKit
import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import MacComponents
import MacServices
import ReleaseEditing
import SwiftUI

public struct MacImportWindow: View {
    @CountsBody(MacImportWindow.self)
    private var countsBody

    public init() {}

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
    @Environment(\.filePanels)
    var filePanels

    /// Store where imports go; the destination shows only when the library
    /// syncs.
    func setImportDestination(_ destination: BridgeImportDestination) {
        UnansweredCommand.task(counting: importer.unanswered) {
            do { try await importer.setImportDestination(destination) }
            catch { uiStore.showError(error) }
        }
    }

    /// The commands over found folders. Leaving the view cancels the reads
    /// that reveal folders and leaves the writes running.
    ///
    /// One object keeps the slots: with a dictionary of them as view state,
    /// SwiftUI would update the split's list and pane at each run of this
    /// body.
    @State
    var commandSlots = ImportCommandSlots()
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
    /// Follows identification of the folder whose pane is on Find online, and
    /// keeps the previous folder's results while the next one's reads are out.
    @State
    var identifyFollower = CandidateIdentifyFollower()
    @Environment(UiStore.self)
    var uiStore
    @Environment(ImportListSlot.self)
    var listSlot
    @Environment(ImportSelection.self)
    var importSelection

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
            .modifier(
                SelectionMoves(
                    selection: importSelection,
                    onMove: { uiStore.closeLightbox() },
                    onFolderMove: { cancelImportWaitingForWrites() }
                )
            )
            .onDisappear {
                cancelImportWaitingForWrites()
                // The reads that reveal folders end with the view, and the
                // writes run on.
                commandSlots.cancelReveals()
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

    /// End the window's active field edit before a metadata source replaces
    /// the candidate draft.
    func endEditing() {
        NSApp.keyWindow?.makeFirstResponder(nil)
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

/// Runs what a move of the selection ends. The modifier reads the selection in
/// its own body, so a move runs that body and not the window's.
private struct SelectionMoves: ViewModifier {
    let selection: ImportSelection
    /// The selected row changed.
    let onMove: () -> Void
    /// The selected folder changed.
    let onFolderMove: () -> Void

    func body(content: Content) -> some View {
        content
            .onChange(of: selection.summary.single) { _, _ in onMove() }
            .onChange(of: selection.summary.single?.candidateKey) {
                onFolderMove()
            }
    }
}
