import BaeKit
import BaeKitViews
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

extension FindOnlineCommandTests {
    /// Spec, §3.5: an album's rows end with one Discogs data notice where one
    /// of them has a record from Discogs, and the notice opens the page with
    /// the data.
    @Test("Each album's Discogs data notice opens the page with its data")
    func eachAlbumsNoticeOpensItsPage() async throws {
        let reissue = try #require(
            PreviewData.searchGroupsManualBridge.last?.sections.first
        )
        var group = PreviewData.searchGroupExactBridge
        group.sections = [
            Self.album(
                "Album Title",
                pressings: [PreviewData.exactPressings[0]],
                discogsPage: nil
            ),
            Self.album(
                "Album Title (Live)",
                pressings: [PreviewData.exactPressings[1]],
                discogsPage: PreviewData.web(
                    "https://www.discogs.com/master/master-6"
                )
            ),
            Self.album(
                "Album Title (Remastered)",
                pressings: reissue.pressings,
                discogsPage: reissue.discogsPage
            ),
        ]
        try await ImportPaneFixture.openInMainWindow(
            candidate: Self.onFindOnline()
        ) { _ in
        } _: { run in
            try await run.withKeyFocus {
                try await Self.showMatches(in: run, group: group)
                let notices = try Self.discogsNotices(in: run)
                try #require(notices.count == 2)

                let over = try await run.overBudget(
                    .importPane(.openDiscogsNotice)
                ) {
                    try run.clickWords(of: notices[0])
                }
                #expect(
                    run.openedLinks.addresses.map(\.absoluteString)
                        == ["https://www.discogs.com/master/master-6"]
                )
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    /// Spec, §3.5: the rows set aside count while they show.
    @Test("A set-aside Discogs release brings the notice with it")
    func aSetAsideDiscogsReleaseBringsTheNotice() async throws {
        var group = PreviewData.searchGroupExactBridge
        group.sections[0].pressings = [PreviewData.exactPressings[0]]
        group.sections[0].narrowedOut = [PreviewData.exactPressings[1]]
        group.sections[0].discogsPage = nil
        try await ImportPaneFixture.openInMainWindow(
            candidate: Self.onFindOnline()
        ) { _ in
        } _: { run in
            try await run.withKeyFocus {
                try await Self.showMatches(
                    in: run,
                    group: group,
                    narrowedOutCount: 1
                )
                #expect(try Self.discogsNotices(in: run).isEmpty)

                let over = try await run.overBudget(
                    .importPane(.showSetAsideReleases),
                    settling: "the release set aside to list",
                    until: { try run.lists(Self.secondPressing) }
                ) {
                    try run.press(
                        MacNarrowedOut.title(count: 1, isExpanded: false)
                    )
                }
                #expect(try Self.discogsNotices(in: run).count == 1)
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    /// A section of a card that splits its rows by album, as core sends it.
    private static func album(
        _ title: String,
        pressings: [BridgePressing],
        discogsPage: URL?
    ) -> BridgePressingSection {
        BridgePressingSection(
            album: BridgeAlbumHeading(
                title: title,
                source: PreviewData.searchGroupExactBridge.sources[0]
            ),
            pressings: pressings,
            narrowedOut: [],
            offersRows: true,
            discogsPage: discogsPage,
            discogsPageWithNarrowedOut: discogsPage
        )
    }

    private static func discogsNotices(
        in run: HarnessWindow
    ) throws -> [AccessibilityTree.Node] {
        try run.elements(of: .link)
            .filter { $0.names.contains(bridgeDiscogsDataNotice()) }
    }
}
