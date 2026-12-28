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
@testable import baeWorkBudgets

/// Spec §2.3, the artist dropdown: while a busy MusicBrainz keeps the
/// catalogs' search waiting, the dropdown says so.
extension PeoplePickerTests {
    @Test("The dropdown says MusicBrainz is busy while the catalogs wait")
    func theDropdownSaysMusicBrainzIsBusy() async throws {
        let clock = ManualClock()
        var people = EditorFixture.artistSearch()
        people.catalogPeople[EditorFixture.addedArtist] = .success(
            .searching(musicbrainzBusy: false)
        )
        let handle = EditorFixture.handle(people: people)
        try await EditorFixture.open(
            handle: handle,
            debounceClock: clock
        ) { run in
            try await EditorFixture.openEditor(in: run)
            let dropdown =
                try await EditorFixture.typedArtist(
                    in: run,
                    clock: clock
                )
                .window
            try await run.settled("the catalogs to be asked") {
                !run.calls("subscribeCatalogPeople").isEmpty
            }
            let busy = String.musicBrainzBusy
            func publish(busy waiting: Bool) {
                handle.fakePeople.publishCatalogPeople(
                    .success(.searching(musicbrainzBusy: waiting)),
                    for: EditorFixture.addedArtist
                )
            }

            var over = try await run.overBudget(
                .releaseEditor(.showCatalogPeopleBusy)
            ) {
                publish(busy: true)
            }
            var words = try run.layerWords(in: dropdown)
            #expect(words.contains(busy), "the dropdown shows \(words)")
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")

            over = try await run.overBudget(
                .releaseEditor(.hideCatalogPeopleBusy)
            ) {
                publish(busy: false)
            }
            words = try run.layerWords(in: dropdown)
            #expect(!words.contains(busy), "the dropdown shows \(words)")
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }
}
