import BaeKit
import BaeKitServices
import BaeKitViews
import MacComponents
import SwiftUI

/// The transfers and files of the one release the list has among the selected
/// ones, read for them in core, and the details of the file selected among its
/// files, read for that file by its id. Detail observation lives here so list
/// rows depend only on their summary projection.
struct StorageContentsInspector: View {
    @CountsBody(StorageContentsInspector.self)
    private var countsBody

    @Environment(StorageReads.self)
    private var storageReads

    /// The inspector's Restore source file… sheet, which the transfer
    /// controls open and which closes once a read says the upload no longer
    /// waits for its file.
    @Binding
    private var restoring: RestoreFileSheetState?

    init(
        initialSelectedFileId: String?,
        restoring: Binding<RestoreFileSheetState?>
    ) {
        _restoring = restoring
        _selectedFileId = State(initialValue: initialSelectedFileId)
    }

    /// The inspector's one read, moved as the store's request changes.
    @State
    private var reader:
        KeyedDetailReader<
            BridgeStorageInspector, BridgeStorageInspectorRequest
        >?
    /// What the pane shows of core's answers. A release stays until core
    /// answers for the store's request.
    @State
    private var shown = Shown.noRelease
    /// The request the release shown answers. Nothing draws from it, so that
    /// the same release answered for another request draws nothing.
    @State
    private var answered: BridgeStorageInspectorRequest?
    /// The file selected in the list; `nil` while none is selected, and again
    /// once the pane leaves its release.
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
        /// No release: nothing is selected, the list has none or several of
        /// the selected ones, or no list shows.
        case noRelease
        /// Core owes the answer and no release is on the pane: the first read
        /// of a selection, or the one that follows a failed read. It answers
        /// within a frame or two, so the pane stays empty until it does rather
        /// than flashing a spinner.
        case reading
        case release(BridgeStorageInspector)
        /// Why the last read failed, and the release the pane showed for the
        /// same request before it.
        case failure(DisplayError, releaseId: String?)

        /// The release the selected file belongs to.
        var releaseId: String? {
            switch self {
            case .release(let inspector): inspector.releaseId
            case .failure(_, let releaseId): releaseId
            case .noRelease, .reading: nil
            }
        }
    }

    private enum ShownFile {
        case details(BridgeFile)
        case failure(DisplayError)
    }

    var body: some View {
        Group {
            switch shown {
            case .failure(let error, _):
                MacNotice(
                    error: error,
                    look: .centered,
                    action: error.retryAction { reader?.retry() }
                )
            case .release(let inspector):
                VStack(spacing: 0) {
                    if let originals = inspector.unavailable {
                        MacOriginalNotice(
                            releaseId: inspector.releaseId,
                            originals: originals,
                            look: .quiet
                        )
                        .padding(.horizontal)
                        .padding(.vertical, ThemeSpace.related)
                        MacDivider()
                    }
                    StorageTransferControls(
                        items: inspector.transfers,
                        waitingFile: inspector.waitingFile,
                        restoring: $restoring
                    )
                    fileList(inspector)
                    underList
                }
                // Another release's list starts at its top.
                .id(inspector.releaseId)
            case .noRelease:
                MacContentUnavailable(title: "Select a release")
            case .reading:
                Color.clear
            }
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity)
        .modifier(InspectorRequestReads(show: showRequest))
        .readOnAppear { readFile(selectedFileId) }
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

    private func showRequest(_ request: BridgeStorageInspectorRequest?) {
        guard let request else {
            // With no list on screen, there is nothing to ask core about.
            reader?.close()
            // A file named before any release showed stays for the first.
            if shown.releaseId != nil { leaveRelease() }
            shown = .noRelease
            return
        }
        // While core owes the first answer about a selection, the pane stays
        // empty, for the list may show one of the selected releases.
        if reader?.id == nil, !request.selected.isEmpty {
            shown = .reading
        }
        // A release stays on the pane, with its selected file, until core
        // answers for this request. A failure goes now.
        if let asked = reader?.id, asked != request, case .failure = shown {
            leaveRelease()
            shown = .reading
        }
        let reader =
            reader
            ?? KeyedDetailReader(
                open: storageReads.storageInspector,
                onValue: { request, value in
                    // A file goes with its release, when the pane leaves
                    // that release.
                    if let last = shown.releaseId, last != value?.releaseId {
                        leaveRelease()
                    }
                    answered = request
                    show(value)
                    if let sheet = restoring,
                        value?.waitingFile != sheet.missing
                    {
                        restoring = nil
                    }
                },
                onError: { request, error in
                    guard let failure = DisplayError(error) else { return }
                    // A release that answered an earlier request leaves with
                    // its file.
                    if case .release = shown, answered != request {
                        leaveRelease()
                        shown = .noRelease
                    }
                    shown = .failure(failure, releaseId: shown.releaseId)
                }
            )
        self.reader = reader
        reader.show(request)
    }

    /// Show core's answer, unless the pane shows it already.
    private func show(_ inspector: BridgeStorageInspector?) {
        switch (shown, inspector) {
        case (.noRelease, nil):
            break
        case (.release(let last), let next?) where last == next:
            break
        default:
            shown = inspector.map(Shown.release) ?? .noRelease
        }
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

    /// Drop what belongs to the release on the pane: its selected file and
    /// its restore sheet.
    private func leaveRelease() {
        deselectFile()
        restoring = nil
    }

    /// Deselect the file and drop what shows under the list.
    private func deselectFile() {
        selectedFileId = nil
        shownFile = nil
    }
}

/// Hands `show` the store's request as the inspector appears and as the request
/// changes. It reads the request in its own body, so that a new request runs no
/// body of the inspector.
private struct InspectorRequestReads: ViewModifier {
    @Environment(StorageManagerStore.self)
    private var storageManagerStore

    let show: @MainActor (BridgeStorageInspectorRequest?) -> Void

    func body(content: Content) -> some View {
        content
            .readOnAppear { show(storageManagerStore.inspectorRequest) }
            .readOnChange(of: storageManagerStore.inspectorRequest) {
                show(storageManagerStore.inspectorRequest)
            }
    }
}
