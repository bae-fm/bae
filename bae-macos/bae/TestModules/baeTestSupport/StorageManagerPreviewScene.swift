import BaeKit
import BaeKitServices
import BaeKitStore
import SwiftUI

@testable import Fixtures
@testable import MacServices
@testable import StorageManager

@MainActor
struct StorageManagerPreviewScene: View {
    private let fixture: StorageManagerPreviewFixture
    /// The scene's reads not yet answered.
    let answers: UnansweredCount

    init(
        rows: [BridgeStorageRow] = PreviewData.storageRows,
        search: String = "",
        selectedReleaseId: String? = nil,
        inspectorPresented: Bool = false,
        selectedFileId: String? = nil,
        downloads: [BridgeDownloadOp] = PreviewData.downloadOps,
        outputs: [BridgeOutputOp] = PreviewData.outputOps,
        uploads: [PreviewData.PreviewReleaseUpload] =
            PreviewData.defaultUploads
    ) {
        let answers = UnansweredCount()
        self.answers = answers
        fixture = StorageManagerPreviewFixture(
            rows: rows,
            search: search,
            selectedReleaseId: selectedReleaseId,
            inspectorPresented: inspectorPresented,
            selectedFileId: selectedFileId,
            downloads: downloads,
            outputs: outputs,
            uploads: uploads,
            answers: answers
        )
    }

    /// The manager's store, which holds the list once its first page lands.
    var store: StorageManagerStore { fixture.storageManagerStore }

    var body: some View {
        fixture.environment(
            of: MacStorageWindow(
                initialSearch: fixture.initialSearch,
                initialSelection: fixture.initialSelection,
                initialInspectorPresented: fixture.initialInspectorPresented,
                initialSelectedFileId: fixture.initialSelectedFileId
            )
        )
    }
}
