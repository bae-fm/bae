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
    /// What the pane shows of core's answers. A release stays until core
    /// answers for the one `releaseId` names now.
    @State
    private var shown = Shown.nothing
    /// The file selected in the list; `nil` while none is selected, and again
    /// once the pane leaves its release or core answers that the library holds
    /// no such release.
    @State
    private var selectedFileId: String?
    /// The read of the selected file, moved as the selection changes.
    @State
    private var fileReader: DetailReader<BridgeFile>?
    /// What shows under the list: the selected file's details or why its read
    /// failed, or the details of the file selected before until core answers
    /// for the selected one. `nil` while none is selected, until a read
    /// answers, and while the library holds no such file.
    @State
    private var shownFile: ShownFile?

    private enum Shown {
        /// No answer to show: core owes the first one, or the library holds
        /// no such release. Core answers a release within a frame or two, so
        /// the pane stays empty until it does rather than flashing a spinner.
        case nothing
        case release(id: String, BridgeStorageInspector)
        /// Why the release's last read failed.
        case failure(DisplayError)
    }

    private enum ShownFile {
        case details(BridgeFile)
        case failure(DisplayError)
    }

    var body: some View {
        Group {
            switch shown {
            case .failure(let error):
                MacNotice(
                    error: error,
                    look: .centered,
                    action: error.retryAction { reader?.retry() }
                )
            case .release(let id, let inspector):
                VStack(spacing: 0) {
                    StorageTransferControls(
                        items: inspector.transfers,
                        waitingFile: inspector.waitingFile,
                        restoring: $restoring
                    )
                    fileList(inspector)
                    underList
                }
                // Another release's list starts at its top.
                .id(id)
            case .nothing:
                Color.clear
            }
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity)
        .readOnAppear {
            showRelease(releaseId)
            readFile(selectedFileId)
        }
        .readOnChange(of: releaseId) { showRelease(releaseId) }
        .readOnChange(of: selectedFileId) { readFile(selectedFileId) }
        .onDisappear {
            reader?.close()
            fileReader?.close()
        }
        .countsLayout(countsBody)
    }

    /// The selected file's details, or why they could not be read.
    @ViewBuilder
    private var underList: some View {
        switch shownFile {
        case .details(let details):
            MacFileDetails(file: details) { deselectFile() }
        case .failure(let error):
            MacNotice(
                error: error,
                look: .quiet,
                action: error.retryAction { fileReader?.retry() }
            )
            .padding(ThemeSpace.edge)
            .overlay(alignment: .top) { MacDivider() }
        case nil:
            EmptyView()
        }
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
        if let named = reader?.id, named != releaseId {
            // A release stays on the pane, with its selected file, until
            // core answers for this one. Anything else goes now.
            switch shown {
            case .release:
                break
            case .nothing, .failure:
                shown = .nothing
                deselectFile()
            }
        }
        let reader =
            reader
            ?? DetailReader(
                open: storageReads.storageInspector,
                onValue: { id, value in
                    // A file goes with its release, when the pane leaves
                    // that release and when the library no longer holds it.
                    let leaves =
                        if case .release(let shownId, _) = shown {
                            shownId != id
                        }
                        else {
                            false
                        }
                    if leaves || value == nil {
                        deselectFile()
                    }
                    shown =
                        value.map { .release(id: id, $0) } ?? .nothing
                    if let sheet = restoring,
                        value?.waitingFile != sheet.missing
                    {
                        restoring = nil
                    }
                },
                onError: { id, error in
                    guard let failure = DisplayError(error) else { return }
                    // A release kept from before leaves with its file.
                    if case .release(let shownId, _) = shown, shownId != id {
                        deselectFile()
                    }
                    shown = .failure(failure)
                }
            )
        self.reader = reader
        reader.show(releaseId)
    }

    /// Read the file `fileId` names for its details, or end the read when no
    /// file is selected.
    private func readFile(_ fileId: String?) {
        guard let fileId else {
            fileReader?.close()
            shownFile = nil
            return
        }
        // The details shown stay until core answers. A failure says nothing
        // of the file selected now.
        if case .failure = shownFile { shownFile = nil }
        let fileReader =
            fileReader
            ?? DetailReader(
                open: storageReads.storageFile,
                onValue: { _, value in
                    shownFile = value.map(ShownFile.details)
                },
                onError: { _, error in
                    guard let failure = DisplayError(error) else { return }
                    shownFile = .failure(failure)
                }
            )
        self.fileReader = fileReader
        fileReader.show(fileId)
    }

    /// Deselect the file and drop what shows under the list.
    private func deselectFile() {
        selectedFileId = nil
        shownFile = nil
    }
}
