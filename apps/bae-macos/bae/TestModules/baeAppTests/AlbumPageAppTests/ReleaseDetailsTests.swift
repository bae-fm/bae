import AppKit
import BaeKit
import FakeCore
import Testing

@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// The person reads a release's Details sheet on the album's page over a fake
/// core: they open a catalog's page, read a failed read's causes, read the
/// sheet with VoiceOver and close it, and core takes the release away or
/// answers late. Each test checks what the app then shows, and each view's
/// work against its budget.
///
/// Spec, §2.4, *Details*: the sheet follows its release, so it closes when the
/// library no longer has the release and shows a failed read's error; each
/// catalog's link opens the catalog's page; a desktop's screen reader reads
/// the cover and links, then the head, then each credits section, and Done
/// last.
@MainActor
@Suite("An album page's Details sheet", .serialized)
struct ReleaseDetailsTests {
    private static let catalogPage = "https://example.com/release"

    @Test("A catalog's link in Details opens the catalog's page")
    func aCatalogLinkOpensTheCatalogPage() async throws {
        let pages = try Self.pagesWithCatalog()
        try await PageAlbum.open(pages: pages) { run in
            try await run.withKeyFocus {
                try await Self.openDetails(run)
                let link = try await run.layerElement(
                    bridgeCatalogName(catalog: .musicBrainz)
                )
                let over = try await run.overBudget(.details(.openCatalog)) {
                    try run.press(link)
                }
                #expect(
                    run.openedLinks.addresses.map(\.absoluteString)
                        == [Self.catalogPage]
                )
                #expect(run.window.attachedSheet != nil)
                let sheet = try #require(run.window.attachedSheet)
                #expect(
                    try !run.layerWords(in: sheet)
                        .contains(bridgeDiscogsDataNotice())
                )
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("Details' Discogs data notice opens the page with the data")
    func theDiscogsNoticeOpensThePageWithTheData() async throws {
        let page = "https://www.discogs.com/release/1"
        let url = try #require(URL(string: page))
        let pages = PageAlbum.releases {
            $0.details.head.discogsPage = url
        }
        try await PageAlbum.open(pages: pages) { run in
            try await run.withKeyFocus {
                try await Self.openDetails(run)
                let link = try await run.layerElement(
                    bridgeDiscogsDataNotice()
                )
                let over = try await run.overBudget(
                    .details(.openDiscogsNotice)
                ) {
                    try run.press(link)
                }
                #expect(
                    run.openedLinks.addresses.map(\.absoluteString) == [page]
                )
                #expect(run.window.attachedSheet != nil)
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("A failed read of the details shows its error in the sheet")
    func aFailedReadShowsItsErrorInDetails() async throws {
        let cause = "The release could not be read"
        try await PageAlbum.open { run in
            let albums = try #require(run.app.handle.albumArea)
            albums.detailsFailure.change {
                $0 = .Diagnostic(category: .database, detail: cause)
            }
            try await run.withKeyFocus {
                let details = try run.enabledElement(named: "Details")
                var over = try await run.overBudget(
                    .details(.openWhoseReadFails)
                ) {
                    try run.click(centerOf: details)
                }
                let sheet = try #require(run.window.attachedSheet)
                let causes = try await run.layerControl(
                    named: "Details",
                    "the failure's Details"
                )
                over += try await run.overBudget(.details(.showFailureCauses)) {
                    try run.press(causes)
                    try await run.settled("the causes to show") {
                        sheet.attachedSheet != nil
                    }
                }
                let alert = try #require(sheet.attachedSheet)
                let words = try run.alertWords(in: alert)
                #expect(words.contains { $0.contains(cause) }, "\(words)")
                #expect(run.window.attachedSheet === sheet)
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("VoiceOver reads the cover, the head, the sections, then Done")
    func aScreenReaderHearsTheCoverTheHeadTheSectionsThenDone() async throws {
        let pages = try Self.pagesWithCatalog { answers in
            answers.details.cover = BridgeImageRef(
                id: "sheet-cover",
                version: "v1",
                imageType: .cover
            )
            answers.details.creditSections.insert(
                Self.piano("Juno Vale"),
                at: 0
            )
        }
        try await PageAlbum.open(pages: pages) { run in
            try await run.withKeyFocus {
                try await Self.openDetails(run)
                let sheet = try #require(run.window.attachedSheet)
                let read = try run.layerWords(in: sheet)
                let order = [
                    "Cover",
                    bridgeCatalogName(catalog: .musicBrainz),
                    PageAlbum.title,
                    "Musicians",
                    "Juno Vale",
                    "Piano",
                    "Works",
                    PageAlbum.work,
                    "Done",
                ]
                let heard = try order.map { words in
                    try #require(
                        read.firstIndex(of: words),
                        "VoiceOver reads no \(words): \(read)"
                    )
                }
                #expect(heard == heard.sorted(), "\(read)")
                #expect(read.last == "Done", "\(read)")
            }
        }
    }

    @Test("A late answer for a closed sheet changes nothing in the next one")
    func anAnswerForAnEarlierReleaseChangesNoLine() async throws {
        let pages = PageAlbum.releases {
            let isFirst = $0.release.id == PageAlbum.releaseId
            $0.details.title = isFirst ? "Harbor Lines" : "Salt Meadow"
        }
        try await PageAlbum.open(pages: pages) { run in
            try await run.withKeyFocus {
                let segments = try run.elements(of: .tab).sorted { $0.x < $1.x }
                try #require(segments.count == 2)
                run.app.line.hold(read: "ReleaseDetailsSubscription")
                let first = try run.enabledElement(named: "Details")
                try run.click(centerOf: first)
                _ = try await run.openSheet()
                // A sheet's window that the test keeps keeps the sheet's
                // views, whose `onDisappear` ends the read.
                try autoreleasepool {
                    let unanswered = try #require(run.window.attachedSheet)
                    try HostedInput.dispatch(.escape, in: unanswered)
                }
                try await run.settled("the sheet to close") {
                    run.window.attachedSheet == nil
                }
                #expect(
                    !run.app.line.openReads.contains {
                        $0.subscription.name == "ReleaseDetailsSubscription"
                    },
                    "the closed sheet's read goes on"
                )
                try run.click(centerOf: segments[1])
                try await run.settled()
                let second = try run.enabledElement(named: "Details")
                let over = try await run.overBudget(.details(.open)) {
                    try run.click(centerOf: second)
                    try await run.settled("the second sheet's read") {
                        run.calls("releaseDetails.setId").count == 2
                    }
                    #expect(
                        run.app.line.handOn(read: "ReleaseDetailsSubscription")
                    )
                }
                let sheet = try #require(run.window.attachedSheet)
                let words = try run.layerWords(in: sheet)
                #expect(words.contains("Salt Meadow"), "\(words)")
                #expect(!words.contains("Harbor Lines"), "\(words)")
                #expect(
                    run.calls("releaseDetails.setId")
                        == [PageAlbum.releaseId, PageAlbum.otherReleaseId]
                )
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("Details closes when its release leaves the library")
    func detailsClosesWhenItsReleaseLeavesTheLibrary() async throws {
        try await PageAlbum.open { run in
            let albums = try #require(run.app.handle.albumArea)
            try await run.withKeyFocus {
                try await Self.openDetails(run)
                let over = try await run.overBudget(
                    .details(.releaseLeft),
                    settling: "the sheet to close",
                    until: { run.window.attachedSheet == nil }
                ) {
                    albums.releaseLeft(PageAlbum.releaseId)
                }
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("Escape closes the Details sheet")
    func escapeClosesDetails() async throws {
        try await PageAlbum.open { run in
            try await run.withKeyFocus {
                try await Self.openDetails(run)
                let sheet = try #require(run.window.attachedSheet)
                let over = try await run.overBudget(
                    .details(.close),
                    settling: "the sheet to close",
                    until: { run.window.attachedSheet == nil }
                ) {
                    try HostedInput.dispatch(.escape, in: sheet)
                }
                #expect(try run.windowWords().contains(PageAlbum.track))
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    /// Opens the page's Details sheet, as the test's setup.
    private static func openDetails(_ run: HarnessWindow) async throws {
        try await run.openDetails(
            from: run.enabledElement(named: "Details"),
            showing: PageAlbum.work
        )
    }

    /// The album's pages whose Details list one catalog, after `edit`.
    private static func pagesWithCatalog(
        _ edit: (inout PageAlbum.Answers) -> Void = { _ in }
    ) throws -> [FakeAlbumPage] {
        let url = try #require(URL(string: catalogPage))
        return PageAlbum.releases {
            $0.details.head.catalogs = [
                BridgeReleaseRecord(catalog: .musicBrainz, url: url)
            ]
            edit(&$0)
        }
    }

    /// The musicians' section with `name` on the piano.
    private static func piano(_ name: String) -> BridgeCreditsSection {
        .musicians(credits: [
            BridgeDetailsCredit(
                role: .word("Piano"),
                people: [
                    BridgeNameLink(
                        name: name,
                        link: .artist(id: "person-pianist"),
                        picture: nil
                    )
                ],
                picture: nil,
                tracks: nil
            )
        ])
    }
}
