import AppKit
import BaeKit
import FakeCore
import Testing

@testable import Fixtures
@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeReleaseEditorTestSupport
@testable import baeTestSupport

/// What the artist dropdown's searches ask and show as the person types.
/// Spec §2.3, the artist dropdown.
@MainActor
@Suite("Artist dropdown searches", .serialized)
struct PeoplePickerTests {
    @Test("A catalog out of reach keeps the library's rows")
    func aCatalogOutOfReachKeepsTheLibrarysRows() async throws {
        let clock = ManualClock()
        var people = EditorFixture.artistSearch()
        people.artistMatches[EditorFixture.addedArtist] = [
            EditorFixture.libraryPerson
        ]
        people.catalogPeople[EditorFixture.addedArtist] = .success(
            .answered(people: [], unreachable: [.musicBrainz, .discogs])
        )
        try await EditorFixture.open(
            handle: EditorFixture.handle(people: people),
            debounceClock: clock
        ) { run in
            try await EditorFixture.openEditor(in: run)
            let add = try await EditorFixture.typedArtist(in: run, clock: clock)
            try await run.settled("the dropdown to name the catalogs") {
                try run.layerWords(in: add.window)
                    .contains("bae cannot reach MusicBrainz or Discogs.")
            }
            let words = try run.layerWords(in: add.window)
            for shown in [
                EditorFixture.libraryPerson.artist.name,
                "Add “\(EditorFixture.addedArtist)” as a new person",
            ] {
                #expect(words.contains { $0.contains(shown) }, "\(words)")
            }
        }
    }

    @Test("A late answer for earlier words changes no row")
    func aLateAnswerChangesNoRow() async throws {
        let clock = ManualClock()
        var people = EditorFixture.artistSearch()
        for words in ["Zed", "Ann"] {
            people.artistMatches[words] = [Self.found("\(words) Arlen")]
            people.catalogPeople[words] = .success(
                .answered(
                    people: [
                        EditorFixture.catalogPerson(named: "\(words) Quill")
                    ],
                    unreachable: nil
                )
            )
        }
        let handle = EditorFixture.handle(people: people)
        try await EditorFixture.open(
            handle: handle,
            debounceClock: clock
        ) { run in
            try await EditorFixture.openEditor(in: run)
            let dropdown = try await openDropdown(in: run)
            // Both catalog calls wait. The fake answers equal calls in their
            // arguments' order, so "Ann", typed second, is answered before
            // "Zed".
            handle.line.hold(call: "subscribeCatalogPeople")
            let search = try #require(dropdown.firstResponder as? NSTextView)
            for (index, words) in ["Zed", "Ann"].enumerated() {
                search.selectAll(nil)
                search.insertText(
                    words,
                    replacementRange: search.selectedRange()
                )
                await clock.untilSleeps(begun: 2 * (index + 1))
                clock.advance(by: .milliseconds(500))
                try await run.settled("the catalogs to be asked for \(words)") {
                    run.calls("subscribeCatalogPeople").last == words
                }
            }
            handle.line.release(call: "subscribeCatalogPeople")
            try await run.settled("the later words' answer to show") {
                try run.layerWords(in: dropdown)
                    .contains { $0.contains("Ann Quill") }
            }

            #expect(run.calls("subscribeCatalogPeople") == ["Zed", "Ann"])
            let shown = try run.layerWords(in: dropdown)
            #expect(shown.contains { $0.contains("Ann Arlen") }, "\(shown)")
            #expect(!shown.contains { $0.contains("Zed Arlen") }, "\(shown)")
            #expect(!shown.contains { $0.contains("Zed Quill") }, "\(shown)")
        }
    }

    @Test("Each search asks once, for the text as the person left it")
    func eachSearchAsksOnceForTheSettledText() async throws {
        let clock = ManualClock()
        let words = "Mara"
        var people = EditorFixture.artistSearch()
        people.artistMatches[words] = [Self.found("Mara Quill")]
        people.catalogPeople[words] = .success(
            .answered(
                people: [EditorFixture.catalogPerson(named: "Mara Quell")],
                unreachable: nil
            )
        )
        try await EditorFixture.open(
            handle: EditorFixture.handle(people: people),
            debounceClock: clock
        ) { run in
            try await EditorFixture.openEditor(in: run)
            let dropdown = try await openDropdown(in: run)
            let asked = run.calls("people.subscribeListView").count
            let search = try #require(dropdown.firstResponder as? NSTextView)
            for (index, letter) in words.enumerated() {
                search.insertText(
                    String(letter),
                    replacementRange: search.selectedRange()
                )
                // Each letter starts both searches' pauses again.
                await clock.untilSleeps(begun: 2 * (index + 1))
            }
            let searches = {
                run.calls("people.subscribeListView").dropFirst(asked)
            }

            clock.advance(by: .milliseconds(199))
            try await run.settled()
            #expect(searches().isEmpty)
            clock.advance(by: .milliseconds(1))
            try await run.settled("the library to be searched") {
                !searches().isEmpty
            }
            #expect(searches().count == 1, "\(searches())")
            #expect(searches().first?.contains(words) == true, "\(searches())")
            #expect(run.calls("subscribeCatalogPeople").isEmpty)

            clock.advance(by: .milliseconds(299))
            try await run.settled()
            #expect(run.calls("subscribeCatalogPeople").isEmpty)
            clock.advance(by: .milliseconds(1))
            try await run.settled("the catalogs' people to show") {
                try run.layerWords(in: dropdown)
                    .contains { $0.contains("Mara Quell") }
            }
            #expect(run.calls("subscribeCatalogPeople") == [words])
            #expect(searches().count == 1, "\(searches())")
        }
    }

    /// Opens the album artist's dropdown and returns its window.
    private func openDropdown(in run: HarnessWindow) async throws -> NSWindow {
        let field = try await run.layerControl(
            containing: EditorFixture.kept[0],
            "the editor's artist field"
        )
        try run.press(field)
        let remove = try await run.layerControl(
            named: "Remove \(EditorFixture.kept[0])",
            "the open artist dropdown"
        )
        return remove.window
    }

    private static func found(_ name: String) -> BridgeArtistSearchResult {
        var person = EditorFixture.libraryPerson
        person.artist.personId = name
        person.artist.name = name
        return person
    }
}
