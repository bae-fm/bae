import AppKit
import BaeKit
import SwiftUI
import Testing

@testable import bae

@Suite("Import candidate selection")
struct ImportCandidateSelectionTests {
    @MainActor
    @Test("a row renders without resolving the outbox environment")
    func rowRendersFromSuppliedUploadPresentation() async throws {
        let size = NSSize(width: 400, height: 80)
        try await SnapshotTestSupport.withHostedWindow(
            MacImportRow(
                row: PreviewData.triageRowDoneImported,
                coverContent: nil,
                isGroupMember: false
            )
            .environment(ImageStore.stub())
            .frame(width: size.width, height: size.height),
            size: size
        ) { _, host in

            host.layoutSubtreeIfNeeded()
            #expect(host.fittingSize.height > 0)
        }
    }
}
