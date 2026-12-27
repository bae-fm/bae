import AppKit
import BaeKit
import FakeCore
import Testing

@testable import LibraryKit
@testable import MacServices
@testable import ShotsHarness
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baePeopleTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// The person picks a person in the artists or the composers list, and goes
/// back to the list, in a window of the test's own over a fake core
/// (`FakePeopleState.runLibrary`), where one artist has every album and two
/// composers have one work each.
///
/// Spec, §2.1, *Browsing*: the artists and composers views show their lists
/// while the person picked in the list is open, as a card beside the list;
/// Back is at the start of the heading above the page and clears the pick (§2.3,
/// *A person's page*).
@MainActor
@Suite("Picking people in the lists")
struct PersonListInteractionTests {
    @Test("A click on an artist's row shows their page beside the list")
    func pickedArtistShowsTheirPage() async throws {
        try await PeopleWindow.open(.artists, listing: "Artist") { run in
            let row = try run.middle(of: "Artist")

            let over = try await run.overBudget(
                .personAndWorkPages(.pickArtistInList),
                settling: "the page of Artist to show",
                until: { run.session.selectedArtistId != nil }
            ) {
                try run.click(at: row)
            }

            #expect(
                try run.listsHeading("Albums"),
                "the page shows \(run.shownWords())"
            )
            #expect(try run.element(named: "See all", as: .link) != nil)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("A click on a composer's row shows their page beside the list")
    func pickedComposerShowsTheirPage() async throws {
        try await PeopleWindow.open(.composers, listing: "Composer 01") { run in
            let row = try run.middle(of: "Composer 01")

            let over = try await run.overBudget(
                .personAndWorkPages(.pickComposerInList),
                settling: "the page of Composer 01 to show",
                until: { run.session.selectedComposerId != nil }
            ) {
                try run.click(at: row)
            }

            #expect(
                try run.listsHeading("Works"),
                "the page shows \(run.shownWords())"
            )
            #expect(
                try run.element(startingWith: "Work 01", as: .button) != nil,
                "the page shows \(run.shownWords())"
            )
            let rows = try ["Composer 01", "Composer 02"]
                .map {
                    try #require(
                        try run.element(startingWith: $0, as: .button),
                        "the list shows no \($0): \(run.shownWords())"
                    )
                }
            #expect(rows.map { $0.selected == true } == [true, false])
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("VoiceOver reads the rows as buttons in order, the pick selected")
    func eachRowIsAButtonReadInOrderWithThePickSelected() async throws {
        let names = ["Artist 001", "Artist 002", "Artist", "Artist 003"]
        let handle = PeopleWindow.handle(change: { people in
            let artist = people.artists[0]
            people.artists = names.map { name in
                if name == artist.name { return artist }
                return BridgeArtistSummary(
                    personId: FakePeopleState.personId(name),
                    name: name,
                    countLine: artist.countLine,
                    image: nil
                )
            }
        })
        try await PeopleWindow.open(.artists, handle: handle) { run in
            try await run.settled("the artists to show") {
                try run.element(named: "Artist", as: .button) != nil
            }
            try await run.pickPerson("Artist", showing: "Albums")

            let rows = try run.elements(of: .button)
                .filter { node in node.names.contains(where: names.contains) }

            #expect(
                rows.compactMap { $0.names.first(where: names.contains) }
                    == names
            )
            #expect(
                rows.map { $0.selected == true } == [false, false, true, false]
            )
        }
    }

    @Test("A click on Back over the page clears the pick and shows the list")
    func backClearsThePick() async throws {
        try await PeopleWindow.open(.artists, listing: "Artist") { run in
            try await run.pickPerson("Artist", showing: "Albums")

            let over = try await run.overBudget(
                .personAndWorkPages(.goBackToArtistList),
                settling: "the page to go",
                until: { run.session.selectedArtistId == nil }
            ) {
                try run.pressBack()
            }

            #expect(
                try !run.listsHeading("Albums"),
                "the window shows \(run.shownWords())"
            )
            #expect(try run.element(named: "Artist", as: .button) != nil)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }
}
