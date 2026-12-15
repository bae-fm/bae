import BaeKit
import BaeKitServices
import BaeKitViews
import MacComponents
import StorageManager
import SwiftUI

/// A release's Storage sheet: its storage status band over a sortable table of
/// its files, which core reads in the order the table sorts by. The band
/// follows its own live read, so a storage action's result shows while the
/// sheet is open.
struct ReleaseStorageSheet: View {
    @CountsBody(ReleaseStorageSheet.self)
    private var countsBody

    @Environment(StorageReads.self)
    private var storageReads

    let releaseId: String
    /// The album's title, which Unpin's alert names the release by.
    let albumTitle: String
    /// Whether Unpin asks first (the person's "Ask before unpinning").
    let asksBeforeUnpinning: Bool
    let onAction: (BridgeReleaseStorageAction) -> Void
    /// Unpin, after the alert asked: `dontShowAgain` is its box.
    let onUnpinConfirmed: (_ dontShowAgain: Bool) -> Void
    let onCancelPin: () -> Void
    let onExport: () -> Void
    let onSaveAs: () -> Void
    let onDone: () -> Void

    /// The band's values as its read last gave them; nil until it first
    /// answers.
    @State
    private var storage: StorageBandValues?
    /// Why the band's read gives nothing to show: it failed, or the release is
    /// no longer in the library.
    @State
    private var storageError: DisplayError?
    /// The sheet's one read of its band.
    @State
    private var storageReader: DetailReader<BridgeReleaseStorageBand>?

    /// The file table's sort, which names the column and direction core
    /// reads the files in; the Audio column has none, as its value is
    /// optional.
    @State
    private var fileOrder = BridgeReleaseFileOrder(
        column: .name,
        descending: false
    )
    /// The sheet's one read of the release's files, moved as the sort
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
    /// The release Unpin's alert is asking about, while it shows.
    @State
    private var pendingUnpin: PendingUnpin?
    /// Whether the alert that asks before the release moves to the cloud
    /// shows.
    @State
    private var asksToMoveToCloud = false

    /// The sheet for the release `releaseId` names.
    init(
        releaseId: String,
        albumTitle: String,
        asksBeforeUnpinning: Bool,
        onAction: @escaping (BridgeReleaseStorageAction) -> Void,
        onUnpinConfirmed: @escaping (Bool) -> Void,
        onCancelPin: @escaping () -> Void,
        onExport: @escaping () -> Void,
        onSaveAs: @escaping () -> Void,
        onDone: @escaping () -> Void
    ) {
        self.releaseId = releaseId
        self.albumTitle = albumTitle
        self.asksBeforeUnpinning = asksBeforeUnpinning
        self.onAction = onAction
        self.onUnpinConfirmed = onUnpinConfirmed
        self.onCancelPin = onCancelPin
        self.onExport = onExport
        self.onSaveAs = onSaveAs
        self.onDone = onDone
    }

    var body: some View {
        VStack(spacing: 0) {
            MacModalHeader(title: "Storage") {
                MacButton("Done") { onDone() }
                    .keyboardShortcut(.cancelAction)
            }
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
                    onExport: onExport,
                    onSaveAs: onSaveAs
                )
            }
            Divider()
            filesSection
        }
        .errorAlert("Error", error: $tableError)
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
                title: albumTitle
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

    private var filesSection: some View {
        VStack(spacing: 0) {
            HStack {
                MacEyebrow("Files")
                Spacer()
            }
            .padding(.horizontal)
            .padding(.top, ThemeSpace.related)
            .padding(.bottom, ThemeSpace.inline)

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
        .readOnAppear { showFiles() }
        .readOnChange(of: fileOrder) { showFiles() }
        .onDisappear { reader?.close() }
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
