import AppKit
import BaeKit
import SwiftUI
import Testing

@testable import Fixtures
@testable import ImportWindow
@testable import MacServices
@testable import baeAppTestSupport

@Suite("Import candidate selection")
struct ImportCandidateSelectionTests {
    @MainActor
    @Test("a row renders without resolving the outbox environment")
    func rowRendersFromSuppliedUploadPresentation() async throws {
        let size = NSSize(width: 400, height: 80)
        try await AppHostedWindow.with(
            MacImportRow(
                row: PreviewData.triageRowDoneImported,
                coverContent: nil,
                isGroupMember: false
            )
            .frame(width: size.width, height: size.height),
            in: .mainWindow,
            size: size
        ) { _, host in

            host.layoutSubtreeIfNeeded()
            #expect(host.fittingSize.height > 0)
        }
    }
}
