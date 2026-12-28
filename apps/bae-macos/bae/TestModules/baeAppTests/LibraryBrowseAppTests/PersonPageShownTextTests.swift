import AppKit
import BaeKit
import FakeCore
import Testing

@testable import LibraryKit
@testable import MacServices
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baePeopleTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// The bio and links a person's page shows, in a window of the test's own over
/// a fake core (`FakePeopleState.runLibrary`).
@MainActor
@Suite("A person's bio and links")
struct PersonPageShownTextTests {
    @Test("A link to a site bae does not name asks first, and Open opens it")
    func aLinkToAnotherSiteAsksFirst() async throws {
        let url = "https://example.invalid/band"
        let handle = PeopleWindow.handle { people in
            people.persons[0].shownText = BridgePersonShownText(
                bio: nil,
                links: [
                    BridgeWebLink(
                        url: url,
                        site: .bandcamp,
                        opensAtOnce: false
                    )
                ],
                discogsPage: nil
            )
        }
        try await PeopleWindow.open(.artists, handle: handle) { run in
            try await run.pickPerson("Artist", showing: "Albums")
            try await run.withKeyFocus {
                try await run.interact(.personPage(.askAboutLink)) {
                    try run.pressElement(of: .link) { $0 == "Bandcamp" }
                } check: {
                    #expect(run.questionPanel != nil)
                }

                try await run.interact(.personPage(.cancelLink)) {
                    let question = try #require(run.questionPanel)
                    try run.press(
                        try run.listedControl(named: "Cancel", in: question)
                    )
                } check: {
                    #expect(run.questionPanel == nil)
                    #expect(run.openedLinks.addresses.isEmpty)
                }

                try run.pressElement(of: .link) { $0 == "Bandcamp" }
                try await run.settled("the question to show again") {
                    run.questionPanel != nil
                }
                let question = try #require(run.questionPanel)
                #expect(
                    try run.alertWords(in: question)
                        .contains("The link goes to \(url)")
                )

                try await run.interact(.personPage(.openLink)) {
                    try run.press(
                        try run.listedControl(named: "Open", in: question)
                    )
                } check: {
                    #expect(run.questionPanel == nil)
                    #expect(
                        run.openedLinks.addresses.map(\.absoluteString) == [url]
                    )
                }
            }
        }
    }

    @Test("More shows the whole bio, goes away and asks core for nothing")
    func moreShowsTheWholeBio() async throws {
        let handle = PeopleWindow.handle { people in
            people.persons[0].shownText = BridgePersonShownText(
                bio: BridgePersonBio(
                    text: String(
                        repeating: "A sentence about this person. ",
                        count: 40
                    ),
                    source: .wikipedia
                ),
                links: [],
                discogsPage: nil
            )
        }
        try await PeopleWindow.open(.artists, handle: handle) { run in
            try await run.pickPerson("Artist", showing: "Albums")
            let under = try run.textFrame("From Wikipedia")

            try await run.interact(.personPage(.showWholeBio)) {
                try run.pressElement { $0 == "More" }
            } check: {
                let button = try run.element(named: "More", as: .button)
                let source = try run.textFrame("From Wikipedia")
                #expect(button == nil)
                #expect(source.minY > under.minY)
            }
        }
    }

    @Test("The notice about Discogs' data opens the page with the data")
    func theDiscogsNoticeOpensThePageWithTheData() async throws {
        let page = "https://www.discogs.com/artist/1"
        let url = try #require(URL(string: page))
        let handle = PeopleWindow.handle { people in
            people.persons[0].shownText = BridgePersonShownText(
                bio: BridgePersonBio(text: "A bio.", source: .discogs),
                links: nil,
                discogsPage: url
            )
        }
        try await PeopleWindow.open(.artists, handle: handle) { run in
            try await run.pickPerson("Artist", showing: "Albums")
            let notice = try run.enabledElement(
                named: bridgeDiscogsDataNotice()
            )
            #expect(
                !(try run.layerWords(in: run.window)).contains("From Discogs")
            )
            try await run.withKeyFocus {
                try await run.interact(.personPage(.openDiscogsNotice)) {
                    try run.clickWords(of: notice)
                } check: {
                    #expect(
                        run.openedLinks.addresses.map(\.absoluteString) == [
                            page
                        ]
                    )
                }
            }
        }
    }

    @Test("A bio from another source has no Discogs notice")
    func aBioFromAnotherSourceHasNoDiscogsNotice() async throws {
        let handle = PeopleWindow.handle { people in
            people.persons[0].shownText = BridgePersonShownText(
                bio: BridgePersonBio(text: "A bio.", source: .wikipedia),
                links: nil,
                discogsPage: nil
            )
        }
        try await PeopleWindow.open(.artists, handle: handle) { run in
            try await run.pickPerson("Artist", showing: "Albums")
            _ = try run.textFrame("From Wikipedia")
            #expect(
                !(try run.layerWords(in: run.window))
                    .contains(bridgeDiscogsDataNotice())
            )
        }
    }

    @Test("The notice under a band's members opens the page with the data")
    func theMembersDiscogsNoticeOpensThePageWithTheData() async throws {
        let page = "https://www.discogs.com/artist/1"
        let url = try #require(URL(string: page))
        let handle = PeopleWindow.handle { people in
            people.persons[0].sections = [Self.members(of: 1)]
        }
        handle.fakePeople.publishPersonMembers(
            [Self.member],
            of: .members,
            personId: FakePeopleState.personId("Artist"),
            discogsPage: url
        )
        try await PeopleWindow.open(.artists, handle: handle) { run in
            try await run.pickPerson("Artist", showing: "Members")
            let notice = try run.enabledElement(
                named: bridgeDiscogsDataNotice()
            )
            try await run.withKeyFocus {
                try await run.interact(.personPage(.openDiscogsNotice)) {
                    try run.clickWords(of: notice)
                } check: {
                    #expect(
                        run.openedLinks.addresses.map(\.absoluteString) == [
                            page
                        ]
                    )
                }
            }
        }
    }

    @Test("See all shows the notice for members the page does not show")
    func seeAllHasTheNoticeForMembersThePageDoesNotShow() async throws {
        let url = try #require(
            URL(string: "https://www.discogs.com/artist/1")
        )
        let handle = PeopleWindow.handle { people in
            people.persons[0].sections = [Self.members(of: 7)]
        }
        handle.fakePeople.publishPersonMembers(
            [Self.member],
            of: .members,
            personId: FakePeopleState.personId("Artist"),
            count: 7,
            seeAllDiscogsPage: url
        )
        try await PeopleWindow.open(.artists, handle: handle) { run in
            try await run.pickPerson("Artist", showing: "Members")
            try await run.settled()
            #expect(
                !(try run.layerWords(in: run.window))
                    .contains(bridgeDiscogsDataNotice())
            )
            try run.pressElement(of: .link) { $0 == "See all" }
            try await run.settled()
            _ = try run.enabledElement(named: bridgeDiscogsDataNotice())
        }
    }

    private static let member = BridgePersonMember(
        personId: "member",
        name: "Member",
        picture: nil,
        instruments: []
    )

    /// A *Members* section of `count` people, of whom the page shows five at
    /// most.
    private static func members(of count: UInt64) -> BridgeListedSection {
        BridgeListedSection.ofLibrary(
            kind: .members,
            count: count,
            shown: min(count, 5),
            most: 5,
            showsSeeAll: count > 5
        )
    }
}
