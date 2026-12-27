import BaeKit
import BaeKitStore
import FakeCore
import Foundation
import Testing

@testable import BaeKitServices
@testable import Fixtures
@testable import MacServices
@testable import ReleaseEditing
@testable import ShotsHarness
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeReleaseEditorTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

extension ReleaseEditorInteractionTests {
    /// Spec, §2.5: a release that shows values from Discogs has the data
    /// notice, which opens the page the values came from.
    @Test("The editor's Discogs data notice opens the page with the data")
    func theDiscogsNoticeOpensThePageWithTheData() async throws {
        let page = "https://www.discogs.com/release/fixture-release"
        var opening = EditorFixture.opening
        opening.head?.records = PreviewData.boardRecords("fixture-release")
        opening.head?.discogsPage = PreviewData.web(page)
        try await EditorFixture.open(
            handle: EditorFixture.handle(opening: opening)
        ) { run in
            try await EditorFixture.openEditor(in: run)
            let link = try await run.layerElement(bridgeDiscogsDataNotice())
            let over = try await run.overBudget(
                .releaseEditor(.openDiscogsNotice)
            ) {
                try run.press(link)
            }
            #expect(
                run.openedLinks.addresses.map(\.absoluteString) == [page]
            )
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }
}
