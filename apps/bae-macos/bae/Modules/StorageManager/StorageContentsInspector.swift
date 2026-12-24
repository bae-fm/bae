import BaeKit
import BaeKitServices
import BaeKitViews
import MacComponents
import SwiftUI

/// The selected release's transfers and files, read for it in core, and the
/// details of the file selected among them, read for that file by its id.
/// Detail observation lives here so list rows depend only on their summary
/// projection.
struct StorageContentsInspector: View {
    @CountsBody(StorageContentsInspector.self)
    private var countsBody

    @Environment(StorageReads.self)
    private var storageReads

    let releaseId: String
    /// The inspector's Restore source file… sheet, which the transfer
    /// controls open and which closes once a read says the upload no longer
    /// waits for its file.
    @Binding
    private var restoring: RestoreFileSheetState?

    init(
        releaseId: String,
        initialSelectedFileId: String?,
        restoring: Binding<RestoreFileSheetState?>
    ) {
        self.releaseId = releaseId
        _restoring = restoring
        _selectedFileId = State(initialValue: initialSelectedFileId)
    }

    /// The inspector's one read, moved as `releaseId` changes.
    @State
    private var reader: DetailReader<BridgeStorageInspector>?
    /// The release as last read; `nil` until it is, and while the library
    /// holds no such release. Core answers a new release within a frame or
    /// two, so the pane stays empty until it does rather than flashing a
    /// spinner.
    @State
    private var inspector: BridgeStorageInspector?
    @State
    private var error: DisplayError?
    /// The file whose details show under the list; `nil` while none is
    /// selected, and again once the inspector moves to another release.
    @State
    private var selectedFileId: String?
    /// The read of the selected file, moved as the selection changes.
    @State
    private var fileReader: DetailReader<BridgeFile>?
    /// The selected file as last read; `nil` while none is selected, until
    /// its read answers, and while the library holds no such file.
    @State
    private var selectedFile: BridgeFile?

    var body: some View {
        Group {
            if let error {
                MacNotice(
                    error: error,
                    look: .centered,
                    action: error.retryAction {
                        reader?.retry()
                        fileReader?.retry()
                    }
                )
            }
            else if let inspector {
                VStack(spacing: 0) {
                    StorageTransferControls(
                        items: inspector.transfers,
                        restoring: $restoring
                    )
                    fileList(inspector)
                    if let selectedFile {
                        MacDivider()
                        MacFileDetails(file: selectedFile) {
                            selectedFileId = nil
                        }
                    }
                }
            }
            else {
                // The release's read is local; nothing shows until it lands.
                Color.clear
            }
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity)
        .readOnAppear {
            showRelease(releaseId)
            showFile(selectedFileId)
        }
        .readOnChange(of: releaseId) {
            selectedFileId = nil
            showRelease(releaseId)
        }
        .readOnChange(of: selectedFileId) { showFile(selectedFileId) }
        .onDisappear {
            reader?.close()
            fileReader?.close()
        }
        .countsLayout(countsBody)
    }

    private func fileList(_ inspector: BridgeStorageInspector) -> some View {
        Group {
            if inspector.hasFiles {
                AccentSelectionList(
                    rows: inspector.files,
                    id: \.id,
                    selection: $selectedFileId
                ) { row in
                    MacFileRow(row: row)
                }
                .contentMargins(
                    .top,
                    ThemeSpace.inline,
                    for: .scrollContent
                )
                .accessibilityIdentifier("storage-inspector-files")
            }
            else {
                MacContentUnavailable(title: "No files")
            }
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity)
    }

    private func showRelease(_ releaseId: String) {
        // Another release's value shows nothing of this one.
        if releaseId != reader?.id {
            inspector = nil
            error = nil
        }
        let reader =
            reader
            ?? DetailReader(
                open: storageReads.storageInspector,
                onValue: { _, value in
                    inspector = value
                    error = nil
                    if let sheet = restoring,
                        value?.uploadWaits(for: sheet.missing) != true
                    {
                        restoring = nil
                    }
                },
                onError: { _, error in self.error = DisplayError(error) }
            )
        self.reader = reader
        reader.show(releaseId)
    }

    /// Read the file `fileId` names for its details, or end the read when no
    /// file is selected.
    private func showFile(_ fileId: String?) {
        guard let fileId else {
            fileReader?.close()
            selectedFile = nil
            return
        }
        // Clear the previous file's details so they do not show while this
        // file's read is pending.
        if fileId != fileReader?.id {
            selectedFile = nil
        }
        let fileReader =
            fileReader
            ?? DetailReader(
                open: storageReads.storageFile,
                onValue: { _, value in selectedFile = value },
                onError: { _, error in self.error = DisplayError(error) }
            )
        self.fileReader = fileReader
        fileReader.show(fileId)
    }
}

extension BridgeStorageInspector {
    /// Whether an upload of the release waits for the file `missing`.
    fileprivate func uploadWaits(for missing: String) -> Bool {
        transfers.contains { transfer in
            guard case .upload(_, let upload) = transfer else { return false }
            return upload.step == .waitingForFile(fileName: missing)
        }
    }
}
