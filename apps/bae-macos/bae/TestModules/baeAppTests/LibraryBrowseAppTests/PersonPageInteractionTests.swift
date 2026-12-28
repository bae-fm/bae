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

/// The person works in a person's page, in a window of the test's own over a
/// fake core (`FakePeopleState.runLibrary`), where one artist has every album
/// and two composers have one work each.
///
/// Spec, §2.3, *A person's page*: See all in a section's heading opens the
/// whole list in the page's place, titled with the section's name and the
/// person's name, and its Back returns to the page; a page opened from search
/// opens in the Library in place of what it showed, and its Back is named *Back
/// to* and the view's name; a row of a section opens the album or the work.
@MainActor
@Suite("Working in a person's page")
struct PersonPageInteractionTests {
    @Test("See all shows the section's whole list in the page's place")
    func seeAllShowsTheWholeList() async throws {
        try await PeopleWindow.open(.artists, listing: "Artist") { run in
            try await run.pickPerson("Artist", showing: "Albums")

            let over = try await run.overBudget(
                .personAndWorkPages(.openSeeAll),
                settling: "the whole list of Albums to show",
                until: { run.session.seeAll != nil }
            ) {
                try run.pressElement(of: .link) { $0 == "See all" }
            }

            #expect(
                try run.lists("Albums") && run.lists("Artist"),
                "the list shows \(run.shownWords())"
            )
            #expect(try run.element(named: "See all", as: .link) == nil)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Back over the whole list shows the person's page")
    func backFromSeeAllShowsThePage() async throws {
        try await PeopleWindow.open(.artists, listing: "Artist") { run in
            try await run.pickPerson("Artist", showing: "Albums")
            try run.pressElement(of: .link) { $0 == "See all" }
            try await run.settled("the whole list to show") {
                run.session.seeAll != nil
            }

            let over = try await run.overBudget(
                .personAndWorkPages(.goBackFromSeeAll),
                settling: "the page to show again",
                until: { run.session.seeAll == nil }
            ) {
                try run.pressBack()
            }

            #expect(try run.element(named: "See all", as: .link) != nil)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("A new name of the person shows over the whole list and on Back")
    func newNameShowsOverTheWholeList() async throws {
        try await PeopleWindow.open(.artists, listing: "Artist") { run in
            try await run.pickPerson("Artist", showing: "Albums")
            try run.pressElement(of: .link) { $0 == "See all" }
            try await run.settled("the whole list to show") {
                run.session.seeAll != nil
            }

            run.handle.fakePeople.publishHead(
                BridgePersonHead(
                    personId: FakePeopleState.personId("Artist"),
                    name: "Renamed Artist",
                    picture: nil,
                    alsoKnownAs: nil,
                    linked: [],
                    unlinked: [.musicBrainz, .discogs]
                ),
                for: FakePeopleState.personId("Artist")
            )
            try await run.settled()

            #expect(
                try run.lists("Renamed Artist"),
                "the list shows \(run.shownWords())"
            )
            #expect(
                run.buttonNames().contains("Back to Renamed Artist"),
                "the buttons are \(run.buttonNames())"
            )
        }
    }

    @Test("Back over a page opened in place shows the grid again")
    func backFromOpenedPageShowsTheGrid() async throws {
        try await PeopleWindow.openGrid { run in
            let uiStore = run.target.uiStore
            // The page opens in place, as it does from an album, a credit or
            // search.
            uiStore.openPerson("person-artist")
            try await run.settled("the page of Artist to open") {
                !uiStore.libraryPages.isEmpty
            }

            let over = try await run.overBudget(
                .personAndWorkPages(.goBackFromPersonPage),
                settling: "the grid to show again",
                until: { uiStore.libraryPages.isEmpty }
            ) {
                try run.pressBack()
            }

            #expect(try run.gridShows("Album 39"))
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("A click on an album of the Albums section opens the album")
    func albumOfTheSectionOpens() async throws {
        try await PeopleWindow.open(.artists, listing: "Artist") { run in
            try await run.pickPerson("Artist", showing: "Albums")
            let name = "Album 01"
            let uiStore = run.target.uiStore

            let over = try await run.overBudget(
                .personAndWorkPages(.openAlbumFromPersonPage),
                settling: "the album to open",
                until: { uiStore.selectedAlbumId != nil }
            ) {
                try run.pressElement { $0.hasPrefix(name) }
            }

            #expect(uiStore.libraryBrowserMode == .albums)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("A click on a member's row opens that person's page")
    func aMemberOpensTheirPage() async throws {
        let artist = FakePeopleState.personId("Artist")
        let member = FakePeopleState.personId("Composer 01")
        let handle = Self.handleWithAMember(member)
        try await PeopleWindow.open(.artists, handle: handle) { run in
            try await run.pickPerson("Artist", showing: "Member of")
            let uiStore = run.target.uiStore

            let over = try await run.overBudget(
                .personPage(.openMember),
                settling: "the member's page to open",
                until: { uiStore.libraryPages.last == .person(member) }
            ) {
                try run.pressElement { $0.hasPrefix("Composer 01") }
            }

            #expect(
                try run.listsHeading("Works"),
                "the page shows \(run.shownWords())"
            )
            // Core hears that the member's page is open and the artist's
            // is not.
            #expect(
                Self.arguments(of: "openPersonPage", handle) == [
                    artist, member,
                ]
            )
            #expect(Self.arguments(of: "closePersonPage", handle) == [artist])
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("A member's page shows what downloads while it is open")
    func aMembersPageShowsWhatDownloadsWhileOpen() async throws {
        let member = FakePeopleState.personId("Composer 01")
        let handle = Self.handleWithAMember(member)
        try await PeopleWindow.open(.artists, handle: handle) { run in
            try await run.pickPerson("Artist", showing: "Member of")
            let uiStore = run.target.uiStore
            try run.pressElement { $0.hasPrefix("Composer 01") }
            try await run.settled("the member's page to open") {
                uiStore.libraryPages.last == .person(member)
            }

            let shown = try await run.overBudget(
                .personPage(.showDownloadedName),
                settling: "the downloaded name to show",
                until: { run.shownWords().contains("Downloaded Name") }
            ) {
                handle.fakePeople.publishHead(
                    BridgePersonHead(
                        personId: member,
                        name: "Composer 01",
                        picture: nil,
                        alsoKnownAs: [
                            BridgeOtherName(
                                key: "downloaded name",
                                name: "Downloaded Name"
                            )
                        ],
                        linked: [],
                        unlinked: []
                    ),
                    for: member
                )
            }

            let back = try await run.overBudget(
                .personPage(.goBackFromMember),
                settling: "the member's page to close",
                until: { uiStore.libraryPages.isEmpty }
            ) {
                try run.pressBack()
            }

            #expect(
                Self.arguments(of: "closePersonPage", handle).contains(member)
            )
            #expect(shown.isEmpty, "\(shown.joined(separator: "\n"))")
            #expect(back.isEmpty, "\(back.joined(separator: "\n"))")
        }
    }

    /// A fake core where the artist's page lists `member` under *Member of*.
    private static func handleWithAMember(_ member: String) -> FakeAppHandle {
        PeopleWindow.handle { people in
            people.persons[0].sections = [
                BridgeListedSection.ofLibrary(
                    kind: .memberOf,
                    count: 1,
                    shown: 1,
                    most: 5,
                    showsSeeAll: false
                )
            ]
            people.persons[0].members = [
                .memberOf: [
                    BridgePersonMember(
                        personId: member,
                        name: "Composer 01",
                        picture: nil,
                        instruments: []
                    )
                ]
            ]
        }
    }

    /// The arguments of each call of `name` that the fake core recorded.
    private static func arguments(
        of name: String,
        _ handle: FakeAppHandle
    ) -> [String] {
        handle.line.calls.all.filter { $0.name == name }.map(\.arguments)
    }
}
