import AppKit
import BaeKit
import FakeCore
import Testing

@testable import Fixtures
@testable import MacServices
@testable import ReleaseEditing
@testable import ShotsHarness
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baeReleaseEditorTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// The artist field's dropdown when the catalogs' read fails. Spec §2.3, the
/// artist dropdown.
extension ReleaseEditorInteractionTests {
    @Test("A failed catalogs read says why in their people's place")
    func catalogsFailureShowsInTheDropdown() async throws {
        let clock = ManualClock()
        var people = EditorFixture.artistSearch()
        people.artistMatches[EditorFixture.addedArtist] = [Self.libraryPerson]
        people.catalogPeople[EditorFixture.addedArtist] = .failure(
            Self.catalogsFailure
        )
        let line = try #require(DisplayError(Self.catalogsFailure)).line
        try await EditorFixture.open(
            handle: EditorFixture.handle(people: people),
            debounceClock: clock
        ) { run in
            try await EditorFixture.openEditor(in: run)
            let add = try await EditorFixture.typedArtist(in: run, clock: clock)
            try await run.settled("the dropdown to say the catalogs failed") {
                try run.layerWords(in: add.window)
                    .contains { $0.contains(line) }
            }
            _ = try await run.layerControl(
                named: "Details",
                "the failed read's Details"
            )
            #expect(
                try !run.layerWords(in: add.window)
                    .contains { $0.hasPrefix("Loading") }
            )
            #expect(run.target.uiStore.alert.errors.isEmpty)

            let person = try await run.layerControl(
                containing: Self.libraryPerson.artist.name,
                "the library's person"
            )
            let over = try await run.overBudget(
                .releaseEditor(.addLibraryReleaseArtist)
            ) {
                try run.press(person)
                // A click in the found rows' scroll view lands after the
                // window first looks settled.
                try await Wait.until("the form to take the library's person") {
                    !run.calls("releaseEdit.withAlbumPeople").isEmpty
                }
            }
            let assignments =
                EditorFixture.credits(
                    EditorFixture.kept + [EditorFixture.removed]
                )
                .map(\.credited) + [.picked(Self.libraryPerson.artist)]
            #expect(
                run.calls("releaseEdit.withAlbumPeople") == ["\(assignments)"]
            )
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Details opens why the catalogs read failed")
    func catalogsFailureDetailsOpen() async throws {
        let clock = ManualClock()
        var people = EditorFixture.artistSearch()
        people.catalogPeople[EditorFixture.addedArtist] = .failure(
            Self.catalogsFailure
        )
        try await EditorFixture.open(
            handle: EditorFixture.handle(people: people),
            debounceClock: clock
        ) { run in
            try await EditorFixture.openEditor(in: run)
            let add = try await EditorFixture.typedArtist(in: run, clock: clock)
            let details = try await run.layerControl(
                named: "Details",
                "the failed read's Details"
            )
            let over = try await run.overBudget(
                .releaseEditor(.openArtistCatalogsFailureDetails)
            ) {
                try run.press(details)
                try await run.settled("Details to open the failure's alert") {
                    add.window.attachedSheet != nil
                }
            }
            let alert = try #require(add.window.attachedSheet)
            #expect(
                try run.alertWords(in: alert)
                    .contains { $0.contains(Self.cause) }
            )
            HostedInput.press(try run.button("OK", of: alert))
            try await run.settled("the alert to close") {
                add.window.attachedSheet == nil
            }
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("The catalogs' next answer takes the failure's place")
    func catalogsAnswerReplacesTheFailure() async throws {
        let clock = ManualClock()
        var people = EditorFixture.artistSearch()
        people.catalogPeople[EditorFixture.addedArtist] = .failure(
            Self.catalogsFailure
        )
        let line = try #require(DisplayError(Self.catalogsFailure)).line
        let handle = EditorFixture.handle(people: people)
        try await EditorFixture.open(
            handle: handle,
            debounceClock: clock
        ) { run in
            try await EditorFixture.openEditor(in: run)
            let add = try await EditorFixture.typedArtist(in: run, clock: clock)
            try await run.settled("the dropdown to say the catalogs failed") {
                try run.layerWords(in: add.window)
                    .contains { $0.contains(line) }
            }
            handle.fakePeople.publishCatalogPeople(
                .success(
                    .answered(people: [], unreachable: [.musicBrainz])
                ),
                for: EditorFixture.addedArtist
            )
            try await run.settled("the catalogs' answer to show") {
                try run.layerWords(in: add.window)
                    .contains { $0.contains("cannot reach") }
            }
            #expect(
                try !run.layerWords(in: add.window)
                    .contains { $0.contains(line) }
            )
            #expect(run.target.uiStore.alert.errors.isEmpty)
        }
    }

    private static let cause = "The catalogs stopped answering"

    private static let catalogsFailure = BridgeError.Diagnostic(
        category: .internal,
        detail: cause
    )

    private static let libraryPerson = BridgeArtistSearchResult(
        artist: BridgeExistingPerson(
            personId: "library-guest-four",
            name: "Guest Four Quartet",
            sortName: nil,
            musicbrainzArtistId: nil,
            discogsArtistId: nil
        ),
        image: nil,
        matchedOtherName: nil,
        says: nil
    )
}
