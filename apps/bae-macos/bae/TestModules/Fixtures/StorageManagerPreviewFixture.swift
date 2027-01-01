import BaeKit
import BaeKitServices
import BaeKitStore
import Foundation
import SwiftUI

@testable import MacServices
@testable import ReleaseEditing

@MainActor
struct StorageManagerPreviewFixture {
    let library: Library
    let storageReads: StorageReads
    let storageManagerStore: StorageManagerStore
    let uiStore: UiStore
    let downloadStore: DownloadStore
    let outputStore: OutputStore
    let outboxStore: OutboxStore

    let initialSearch: String
    let initialSelection: Set<String>
    let initialInspectorPresented: Bool
    let initialSelectedFileId: String?

    init(
        rows: [BridgeStorageRow] = PreviewData.storageRows,
        search: String = "",
        selectedReleaseId: String? = nil,
        inspectorPresented: Bool = false,
        selectedFileId: String? = nil,
        downloads: [BridgeDownloadOp] = PreviewData.downloadOps,
        outputs: [BridgeOutputOp] = PreviewData.outputOps,
        uploads: [PreviewData.PreviewReleaseUpload] =
            PreviewData.defaultUploads,
        answers: UnansweredCount = UnansweredCount(),
        selections: [Set<String>: BridgeStorageSelection] = [:],
        loading: Int = 0,
        unloadedSize: UInt64 = 0,
        queues: PreviewData.PreviewStorageQueues? = nil,
        files: [String: [BridgeFile]] = [:],
        inspectors: [String: BridgeStorageInspector] = [:],
        inspectorFailure: BridgeError? = nil,
        fileFailure: BridgeError? = nil
    ) {
        let library = PreviewData.storageLibrary(
            answers: answers,
            rows: rows,
            downloads: downloads,
            outputs: outputs,
            uploads: uploads,
            selections: selections,
            loading: loading,
            unloadedSize: unloadedSize,
            queues: queues
        )
        let uiStore = UiStore()
        self.library = library
        storageReads = PreviewData.storageReads(
            answers: answers,
            rows: rows,
            downloads: downloads,
            outputs: outputs,
            uploads: uploads,
            files: files,
            inspectors: inspectors,
            inspectorFailure: inspectorFailure,
            fileFailure: fileFailure
        )
        self.storageManagerStore = StorageManagerStore(
            library: library,
            onError: { uiStore.showError($0) }
        )
        self.uiStore = uiStore
        initialSearch = search
        initialSelection = selectedReleaseId.map { [$0] } ?? []
        initialInspectorPresented = inspectorPresented
        initialSelectedFileId = selectedFileId
        downloadStore = PreviewData.downloadStore(downloads: downloads)
        outputStore = PreviewData.outputStore()
        outboxStore = PreviewData.outboxStore()
    }

    /// The environment the Storage Manager's views read, as the app's window
    /// installs it, over this fixture's stores unless `downloads`, `outputs`
    /// or `outbox` replace the transfer streams. `configStore` says where the
    /// library is kept.
    func environment(
        of view: some View,
        downloads: DownloadStore? = nil,
        outputs: OutputStore? = nil,
        outbox: OutboxStore? = nil,
        images: ImageStore = .stub(),
        configStore: ConfigStore = PreviewData.configStore()
    ) -> some View {
        view
            .environment(library)
            .environment(storageReads)
            .environment(storageManagerStore)
            .environment(images)
            .environment(ReleaseEditor.stub())
            .environment(Sync.stub())
            .environment(Downloads.stub())
            .environment(Outputs.stub())
            .environment(configStore)
            .libraryHome(of: configStore)
            .environment(Importer.stub())
            .environment(uiStore)
            .environment(SettingsNavigation())
            .environment(\.openSettingsWindow, OpenSettingsWindowAction {})
            .environment(downloads ?? downloadStore)
            .environment(outputs ?? outputStore)
            .environment(outbox ?? outboxStore)
    }
}
