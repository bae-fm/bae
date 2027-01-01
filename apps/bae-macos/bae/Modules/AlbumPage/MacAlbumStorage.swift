import BaeKit
import BaeKitServices
import BaeKitViews
import MacComponents
import StorageManager
import SwiftUI

/// A release's Storage sheet: its storage status band over a sortable table of
/// its files, which core reads in the order the table sorts by. The band and
/// the table each follow a live read of their own, so a storage action's
/// result shows while the sheet is open, and an answer to one read runs the
/// body of the part that shows it, not the sheet's header or the other part.
struct MacAlbumStorage: View {
    @CountsBody(MacAlbumStorage.self)
    private var countsBody

    let releaseId: String
    /// The album's title, which Unpin's alert names the release by.
    let albumTitle: String
    /// Whether Unpin asks first (the person's "Ask before unpinning").
    let asksBeforeUnpinning: Bool
    let onAction: (BridgeReleaseStorageAction) -> Void
    /// Unpin, after the alert asked: `dontShowAgain` is its box.
    let onUnpinConfirmed: (_ dontShowAgain: Bool) -> Void
    let onCancelPin: () -> Void
    let onRetryPin: () -> Void
    let onCancelUpload: () -> Void
    let onExport: () -> Void
    let onSaveAs: () -> Void
    let onDone: () -> Void

    var body: some View {
        VStack(spacing: 0) {
            MacModalHeader(title: "Storage") {
                MacButton("Done") { onDone() }
                    .keyboardShortcut(.cancelAction)
            }
            ReleaseStorageSheetBand(
                releaseId: releaseId,
                albumTitle: albumTitle,
                asksBeforeUnpinning: asksBeforeUnpinning,
                onAction: onAction,
                onUnpinConfirmed: onUnpinConfirmed,
                onCancelPin: onCancelPin,
                onRetryPin: onRetryPin,
                onCancelUpload: onCancelUpload,
                onExport: onExport,
                onSaveAs: onSaveAs
            )
            MacDivider()
            HStack {
                MacEyebrow("Files")
                Spacer()
            }
            .padding(.horizontal)
            .padding(.top, ThemeSpace.related)
            .padding(.bottom, ThemeSpace.inline)
            ReleaseStorageSheetFiles(releaseId: releaseId)
        }
        .countsLayout(countsBody)
    }
}

/// The Storage sheet's band, as the band's live read last gave it: the
/// release's storage, or a notice of why the read gives nothing to show.
/// Nothing shows until the read first answers.
private struct ReleaseStorageSheetBand: View {
    @CountsBody(ReleaseStorageSheetBand.self)
    private var countsBody

    @Environment(StorageReads.self)
    private var storageReads

    let releaseId: String
    let albumTitle: String
    let asksBeforeUnpinning: Bool
    let onAction: (BridgeReleaseStorageAction) -> Void
    let onUnpinConfirmed: (_ dontShowAgain: Bool) -> Void
    let onCancelPin: () -> Void
    let onRetryPin: () -> Void
    let onCancelUpload: () -> Void
    let onExport: () -> Void
    let onSaveAs: () -> Void

    /// The band's values as its read last gave them; nil until it first
    /// answers.
    @State
    private var storage: StorageBandValues?
    /// Why the band's read gives nothing to show: it failed, or the release is
    /// no longer in the library.
    @State
    private var storageError: DisplayError?
    /// The band's one read.
    @State
    private var storageReader: DetailReader<BridgeReleaseStorageBand>?
    /// The release Unpin's alert is asking about, while it shows.
    @State
    private var pendingUnpin: PendingUnpin?
    /// Whether the alert that asks before the release moves to the cloud
    /// shows.
    @State
    private var asksToMoveToCloud = false

    var body: some View {
        VStack(spacing: 0) {
            if let storageError {
                MacNotice(error: storageError)
                    .padding()
            }
            else if let storage {
                MacStorageBand(
                    releaseId: releaseId,
                    storage: storage,
                    onAction: act,
                    onCancelPin: onCancelPin,
                    onRetryPin: onRetryPin,
                    onCancelUpload: onCancelUpload,
                    onExport: onExport,
                    onSaveAs: onSaveAs
                )
            }
        }
        .readOnAppear { showStorage() }
        .onDisappear { storageReader?.close() }
        .unpinConfirmation(pending: $pendingUnpin) { _, answer in
            if case .unpin(let dontShowAgain) = answer {
                onUnpinConfirmed(dontShowAgain)
            }
        }
        .moveToCloudConfirmation(isPresented: $asksToMoveToCloud) {
            onAction(.upload)
        }
        .countsLayout(countsBody)
    }

    /// A storage action from the band: Move to cloud asks first, Unpin asks
    /// first while the setting says to, the rest go straight on.
    private func act(_ action: BridgeReleaseStorageAction) {
        if action == .upload {
            asksToMoveToCloud = true
        }
        else if action == .unpin,
            UnpinAsk.asks(askBeforeUnpinning: asksBeforeUnpinning)
        {
            pendingUnpin = PendingUnpin(
                releaseIds: [releaseId],
                naming: .release(title: albumTitle)
            )
        }
        else {
            onAction(action)
        }
    }

    private func showStorage() {
        let reader =
            storageReader
            ?? DetailReader(
                open: storageReads.releaseStorageBand,
                onValue: { _, read in
                    guard let read else {
                        storageError = DisplayError(
                            line: String(
                                localized:
                                    "This release is no longer in the library."
                            )
                        )
                        return
                    }
                    storage = StorageBandValues(read)
                    storageError = nil
                },
                onError: { _, error in storageError = DisplayError(error) }
            )
        storageReader = reader
        reader.show(releaseId)
    }
}

/// The Storage sheet's table of the release's files, as their live read last
/// gave them in the table's sort, or a notice of why the read failed.
private struct ReleaseStorageSheetFiles: View {
    @CountsBody(ReleaseStorageSheetFiles.self)
    private var countsBody

    @Environment(StorageReads.self)
    private var storageReads

    let releaseId: String

    /// The table's sort, which names the column and direction core reads the
    /// files in; the Audio column has none, as its value is optional.
    @State
    private var fileOrder = BridgeReleaseFileOrder(
        column: .name,
        descending: false
    )
    /// The table's one read of the release's files, moved as the sort
    /// changes.
    @State
    private var reader: ReleaseFilesReader?
    /// The files as last read, in the sort's order; empty until they are.
    @State
    private var files: [BridgeFile] = []
    @State
    private var error: DisplayError?
    @State
    private var tableError: DisplayError?

    var body: some View {
        VStack(spacing: 0) {
            if let error {
                MacNotice(
                    error: error,
                    look: .centered,
                    action: error.retryAction {
                        self.error = nil
                        reader?.retry()
                    }
                )
            }
            else {
                MacReleaseFileTable(
                    files: files,
                    order: $fileOrder,
                    presentError: { tableError = $0 }
                )
                // The rows and their stripes sit inside the sheet's margin,
                // as the board draws them.
                .padding(.horizontal, ThemeSpace.fieldInset)
            }
        }
        .errorAlert("Error", error: $tableError)
        .readOnAppear { showFiles() }
        .readOnChange(of: fileOrder) { showFiles() }
        .onDisappear { reader?.close() }
        .countsLayout(countsBody)
    }

    private func showFiles() {
        error = nil
        let reader =
            reader
            ?? ReleaseFilesReader(
                open: storageReads.releaseFiles,
                onFiles: { read in
                    files = read ?? []
                    error = nil
                },
                onError: { error = DisplayError($0) }
            )
        self.reader = reader
        reader.show(
            BridgeReleaseFilesRequest(releaseId: releaseId, order: fileOrder)
        )
    }
}
