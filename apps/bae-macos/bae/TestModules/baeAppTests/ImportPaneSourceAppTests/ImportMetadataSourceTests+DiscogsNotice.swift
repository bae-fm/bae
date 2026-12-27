import BaeKit
import BaeKitServices
import BaeKitStore
import FakeCore
import Foundation
import Testing

@testable import Fixtures
@testable import MacServices
@testable import ReleaseEditing
@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeImportTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

extension ImportMetadataSourceTests {
    /// Spec, §2.5: a draft that shows data from Discogs has the data notice,
    /// which opens the page with the data.
    @Test("The draft's Discogs data notice opens the page with the data")
    func theDiscogsNoticeOpensThePageWithTheData() async throws {
        let page = "https://www.discogs.com/release/fixture-release"
        var candidate = ImportPaneFixture.candidate
        candidate.summary?.records = PreviewData.boardRecords("fixture-release")
        candidate.summary?.discogsPage = PreviewData.web(page)
        try await ImportPaneFixture.openInMainWindow(
            takesKey: false,
            candidate: candidate
        ) {
            _ in
        } _: { run in
            let notice = try #require(
                try run.element(named: bridgeDiscogsDataNotice(), as: .link)
            )
            let over = try await run.overBudget(
                .importPane(.openDiscogsNotice)
            ) {
                try run.clickWords(of: notice)
            }
            #expect(
                run.openedLinks.addresses.map(\.absoluteString) == [page]
            )
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }
}
