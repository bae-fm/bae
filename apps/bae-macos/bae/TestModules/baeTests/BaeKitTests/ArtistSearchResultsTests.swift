import BaeKit
import BaeKitServices
import BaeKitStore
import FakeCore
import Foundation
import Testing

@testable import ShotsHarness
@testable import baeTestSupport

private struct ReadFailed: Error {}

private func artist(_ id: String) -> BridgeArtistSearchResult {
    BridgeArtistSearchResult(
        artist: BridgeExistingPerson(
            personId: id,
            name: "Artist Name",
            sortName: nil,
            musicbrainzArtistId: nil,
            discogsArtistId: nil
        ),
        image: nil,
        matchedOtherName: nil,
        says: nil
    )
}

/// The texts an artist picker's search opened lists for, in order.
private final class OpenedTexts: @unchecked Sendable {
    private let lock = NSLock()
    private var texts: [String] = []

    var all: [String] { lock.withLock { texts } }

    func opener(
        _ found: @escaping @Sendable (String) -> [BridgeArtistSearchResult]
    ) -> ArtistSearchOpener {
        { [self] text in
            lock.withLock { texts.append(text) }
            return .fixed(found(text), answers: UnansweredCount())
        }
    }
}

/// A search's list whose view answers what a test sends it: rows, or a
/// failed read.
private struct AnsweringSearch {
    let view = Feed<ListViewDelivery<BridgeArtistSearchResult>>()

    var queries: BridgeListQueries<BridgeArtistSearchResult> {
        BridgeListQueries(
            view: { [view] _ in
                ListViewQuery(
                    setVisible: { _ in },
                    values: PulledValues(read: {
                        ListViewAnswer(window: try await view.next())
                    })
                )
            },
            count: {
                .fixed(
                    LibraryListCount(
                        rows: 1,
                        items: 1,
                        extra: .library(.none)
                    ),
                    answers: UnansweredCount()
                )
            }
        )
    }

    func answer(_ id: String) {
        view.emit(
            ListViewDelivery(start: 0, rows: [artist(id)])
        )
    }
}

@Suite("ArtistSearchResults")
struct ArtistSearchResultsTests {
    @MainActor
    @Test("a typed text's list replaces the one shown once it answers")
    func typedTextShowsItsList() async throws {
        let found = [artist("artist-1"), artist("artist-2")]
        let clock = ManualClock()
        let search = ArtistSearchResults(
            open: { _ in .fixed(found, answers: UnansweredCount()) },
            clock: clock
        )
        #expect(search.list == nil)

        search.search("Artist")
        try await clock.untilSleeps(begun: 1)
        clock.advance(by: .milliseconds(200))
        try await Wait.until { search.list?.count?.rows == 2 }

        #expect(search.list?.row(at: 1)?.id == "artist-2")
        search.close()
    }

    @MainActor
    @Test("rows that answer before their count show no count")
    func rowsBeforeTheirCountShowNoCount() async throws {
        let view = Feed<ListViewDelivery<BridgeArtistSearchResult>>()
        let count = Feed<LibraryListCount>()
        let pulls = Counter()
        let search = ArtistSearchResults(open: { _ in
            BridgeListQueries(
                view: { _ in
                    ListViewQuery(
                        setVisible: { _ in },
                        values: PulledValues(read: {
                            pulls.increment()
                            return ListViewAnswer(window: try await view.next())
                        })
                    )
                },
                count: { PulledValues(read: { try await count.next() }) }
            )
        })
        view.emit(ListViewDelivery(start: 0, rows: [artist("artist-1")]))

        search.show("Artist")
        // The list asks for its next rows once it has taken the first ones.
        try await Wait.until { pulls.count == 2 }

        #expect(search.list == nil)
        count.emit(
            LibraryListCount(rows: 1, items: 1, extra: .library(.none))
        )
        try await Wait.until { search.list != nil }
        #expect(search.list?.count?.rows == 1)
        #expect(search.list?.row(at: 0)?.id == "artist-1")
        search.close()
    }

    @MainActor
    @Test("typing again inside the pause opens a list for the last text only")
    func typingAgainOpensOnce() async throws {
        let opened = OpenedTexts()
        let clock = ManualClock()
        let search = ArtistSearchResults(
            open: opened.opener { _ in [artist("artist-1")] },
            clock: clock
        )

        search.search("Art")
        try await clock.untilSleeps(begun: 1)
        search.search("Artist")
        try await clock.untilSleeps(begun: 2)
        clock.advance(by: .milliseconds(200))
        try await Wait.until { search.list != nil }

        #expect(
            opened.all == ["Artist"],
            "the search never opens a list for the text typed first"
        )
        search.close()
    }

    @MainActor
    @Test("a text typed as the pause ends opens no list for the one before it")
    func typingAsThePauseEndsOpensOnce() async throws {
        let opened = OpenedTexts()
        let clock = ManualClock()
        let search = ArtistSearchResults(
            open: opened.opener { _ in [artist("artist-1")] },
            clock: clock
        )

        search.search("Art")
        try await clock.untilSleeps(begun: 1)
        clock.advance(by: .milliseconds(200))
        // The pause has ended, and its run waits for the main actor, which
        // this test keeps until it awaits.
        search.search("Artist")
        try await clock.untilSleeps(begun: 2)
        clock.advance(by: .milliseconds(200))
        try await Wait.until { search.list != nil }

        #expect(opened.all == ["Artist"])
        search.close()
    }

    @MainActor
    @Test(
        "the search opens a list for each text, and the later list replaces the earlier one"
    )
    func eachTextIsItsOwnList() async throws {
        let opened = OpenedTexts()
        let clock = ManualClock()
        let search = ArtistSearchResults(
            open: opened.opener { text in
                [artist(text == "First" ? "artist-1" : "artist-2")]
            },
            clock: clock
        )

        search.search("First")
        try await clock.untilSleeps(begun: 1)
        clock.advance(by: .milliseconds(200))
        try await Wait.until { search.list?.row(at: 0)?.id == "artist-1" }

        search.search("Second")
        try await clock.untilSleeps(begun: 2)
        clock.advance(by: .milliseconds(200))
        try await Wait.until { search.list?.row(at: 0)?.id == "artist-2" }

        #expect(opened.all == ["First", "Second"])
        search.close()
    }

    @MainActor
    @Test("a text whose read fails shows the failure, not the list before it")
    func failedTextShowsItsFailure() async throws {
        let clock = ManualClock()
        let search = ArtistSearchResults(
            open: { text in
                text == "First"
                    ? .fixed([artist("artist-1")], answers: UnansweredCount())
                    : .failing(ReadFailed(), answers: UnansweredCount())
            },
            clock: clock
        )

        search.search("First")
        try await clock.untilSleeps(begun: 1)
        clock.advance(by: .milliseconds(200))
        try await Wait.until { search.list?.row(at: 0)?.id == "artist-1" }

        search.search("Second")
        try await clock.untilSleeps(begun: 2)
        clock.advance(by: .milliseconds(200))
        try await Wait.until { search.error != nil }

        #expect(search.list == nil, "the first text's list is gone")
        search.close()
    }

    @MainActor
    @Test(
        "a text the picker opens with shows its list without waiting for a pause"
    )
    func openingTextShowsAtOnce() async throws {
        let clock = ManualClock()
        let search = ArtistSearchResults(
            open: { _ in
                .fixed([artist("artist-1")], answers: UnansweredCount())
            },
            clock: clock
        )

        search.show("Artist")
        try await Wait.until { search.list != nil }

        #expect(search.list?.row(at: 0)?.id == "artist-1")
        search.close()
    }

    @MainActor
    @Test("a shown list's failed read shows until that read answers again")
    func failureEndsWhenTheReadAnswers() async throws {
        let answering = AnsweringSearch()
        let search = ArtistSearchResults(open: { _ in answering.queries })
        answering.answer("artist-1")
        search.show("Artist")
        try await Wait.until { search.list?.count?.rows == 1 }

        answering.view.fail(ReadFailed())
        try await Wait.until { search.error != nil }
        answering.answer("artist-2")
        try await Wait.until { search.list?.row(at: 0)?.id == "artist-2" }

        #expect(search.error == nil)
        search.close()
    }

    @MainActor
    @Test("a replaced list's failed read goes with the list")
    func replacedListsFailureGoes() async throws {
        let first = AnsweringSearch()
        let second = AnsweringSearch()
        let search = ArtistSearchResults(open: { text in
            text == "First" ? first.queries : second.queries
        })
        first.answer("artist-1")
        search.show("First")
        try await Wait.until { search.list?.count?.rows == 1 }
        first.view.fail(ReadFailed())
        try await Wait.until { search.error != nil }

        second.answer("artist-2")
        search.show("Second")
        try await Wait.until { search.list?.row(at: 0)?.id == "artist-2" }

        #expect(search.error == nil)
        search.close()
    }
}
