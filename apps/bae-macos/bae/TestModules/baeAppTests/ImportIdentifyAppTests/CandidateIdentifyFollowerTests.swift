import BaeKit
import BaeKitServices
import BaeKitStore
import Foundation
import Testing

@testable import ReleaseEditing
@testable import ShotsHarness
@testable import baeAppTestSupport
@testable import baeTestSupport

/// The values and failures a test sends to one pulled read.
private final class Feed<Value: Sendable>: @unchecked Sendable {
    private let continuation: AsyncStream<Result<Value, any Error>>.Continuation
    private var iterator: AsyncStream<Result<Value, any Error>>.Iterator

    init() {
        let (stream, continuation) = AsyncStream.makeStream(
            of: Result<Value, any Error>.self
        )
        self.continuation = continuation
        iterator = stream.makeAsyncIterator()
    }

    func send(_ value: Value) {
        continuation.yield(.success(value))
    }

    func fail(_ error: any Error) {
        continuation.yield(.failure(error))
    }

    var values: PulledValues<Value> {
        PulledValues(read: { [self] in
            guard let answer = await iterator.next() else {
                throw CancellationError()
            }
            return try answer.get()
        })
    }
}

/// The five reads of one key.
private struct KeyFeeds {
    let runtime = Feed<BridgeCandidateRuntimeSnapshot>()
    let cards = Feed<BridgeCandidateCards>()
    let searchHead = Feed<BridgeSearchHead>()
    let searchSources = Feed<BridgeSearchSources>()
    let searchCards = Feed<BridgeSearchCards>()

    /// A key's three search reads answer: it holds no typed search.
    func sendNoSearch() {
        searchHead.send(
            BridgeSearchHead(typed: nil, signals: nil, artworkImage: nil)
        )
        searchSources.send(BridgeSearchSources(sources: []))
        searchCards.send(BridgeSearchCards(groups: []))
    }
}

private func runtime(
    _ state: BridgeIdentifyState,
    hasGroups: Bool = false
) -> BridgeCandidateRuntimeSnapshot {
    BridgeCandidateRuntimeSnapshot(
        identifyState: .state(state: state),
        hasGroups: hasGroups,
        musicbrainzBusy: false
    )
}

/// The track count a manual-only state states; `nil` for any other.
private func trackCount(_ read: CandidateIdentifyRead?) -> UInt32? {
    guard
        case .state(.manualOnly(let count, _))? = read?.runtime.value?
            .identifyState
    else {
        return nil
    }
    return count
}

private let failure = BridgeError.Diagnostic(
    category: .database,
    detail: "the matches would not read"
)

private func cards(groups: [BridgeReleaseGroup] = []) -> BridgeCandidateCards {
    BridgeCandidateCards(groups: groups)
}

@MainActor
struct CandidateIdentifyFollowerTests {
    private let keyA = Data([1])
    private let keyB = Data([2])

    private func opening(_ feeds: [Data: KeyFeeds]) -> CandidateIdentifyOpening
    {
        CandidateIdentifyOpening(
            runtime: { feeds[$0]?.runtime.values },
            cards: { feeds[$0]?.cards.values },
            searchHead: { feeds[$0]?.searchHead.values },
            searchSources: { feeds[$0]?.searchSources.values },
            searchCards: { feeds[$0]?.searchCards.values }
        )
    }

    /// A key's section draws once all five of its reads have answered.
    @Test
    func aKeyShowsOnceAllReadsAnswered() async throws {
        let a = KeyFeeds()
        let follower = CandidateIdentifyFollower()
        follower.follow(key: keyA, opening: opening([keyA: a]))
        a.runtime.send(runtime(.idle))
        a.cards.send(cards())
        a.sendNoSearch()
        try await Wait.until("the key to show") { follower.shown != nil }
    }

    /// Following another key shows the new key's values once all its reads
    /// have answered, with the new key as the shown one; after that each part
    /// redraws on its own read's values.
    @Test
    func aNewKeyShowsOnceAllItsReadsAnswered() async throws {
        let a = KeyFeeds()
        let b = KeyFeeds()
        let feeds = [keyA: a, keyB: b]
        let follower = CandidateIdentifyFollower()
        follower.follow(key: keyA, opening: opening(feeds))
        a.runtime.send(runtime(.idle))
        a.cards.send(cards())
        a.sendNoSearch()
        try await Wait.until("the first key to show") { follower.shown != nil }
        #expect(trackCount(follower.shown?.read) == nil)

        follower.follow(key: keyB, opening: opening(feeds))
        b.runtime.send(runtime(.manualOnly(trackCount: 7, run: nil)))
        b.cards.send(cards())
        b.sendNoSearch()
        try await Wait.until("the new key to show") {
            trackCount(follower.shown?.read) == 7
        }
        #expect(follower.shown?.key == keyB)

        b.runtime.send(runtime(.manualOnly(trackCount: 8, run: nil)))
        try await Wait.until("the new key's runtime to redraw alone") {
            trackCount(follower.shown?.read) == 8
        }
    }

    /// A read that failed counts as answered: the key shows, with that
    /// failure.
    @Test
    func aKeyShowsWithAFailedRead() async throws {
        let a = KeyFeeds()
        let follower = CandidateIdentifyFollower()
        follower.follow(key: keyA, opening: opening([keyA: a]))
        a.runtime.send(runtime(.idle))
        a.cards.fail(failure)
        a.sendNoSearch()
        try await Wait.until("the key to show") { follower.shown != nil }
        #expect(follower.shown?.read.cards.error == DisplayError(failure))
        #expect(follower.shown?.read.runtime.error == nil)
        #expect(follower.shown?.read.typedSearch.error == nil)
    }

    /// The form's clues come from the head's read, so a failure of another
    /// search read leaves them.
    @Test
    func theHeadsCluesStayWhenAnotherSearchReadFails() async throws {
        let a = KeyFeeds()
        let follower = CandidateIdentifyFollower()
        follower.follow(key: keyA, opening: opening([keyA: a]))
        let signals = BridgeSignals(
            text: .scanning(catalogs: [], freeText: ["Album Title"])
        )
        a.runtime.send(runtime(.idle))
        a.cards.send(cards())
        a.searchHead.send(
            BridgeSearchHead(
                typed: nil,
                signals: signals,
                artworkImage: nil
            )
        )
        a.searchSources.fail(failure)
        a.searchCards.send(BridgeSearchCards(groups: []))
        try await Wait.until("the key to show") { follower.shown != nil }
        #expect(follower.shown?.read.searchHead.value?.signals == signals)
    }

    /// The next value a failed read delivers takes its failure away.
    @Test
    func aNewValueClearsAReadsFailure() async throws {
        let a = KeyFeeds()
        let follower = CandidateIdentifyFollower()
        follower.follow(key: keyA, opening: opening([keyA: a]))
        a.runtime.send(runtime(.idle))
        a.cards.fail(failure)
        a.sendNoSearch()
        try await Wait.until("the key to show") { follower.shown != nil }

        a.cards.send(cards())
        try await Wait.until("the matches to read again") {
            follower.shown?.read.cards.error == nil
        }
        #expect(follower.shown?.read.cards.value == cards())
    }
}

/// A pane keeps the candidate it shows, with that candidate's values, until
/// the next candidate's reads have all answered.
struct HeldValueTests {
    private let keyA = Data([1])
    private let keyB = Data([2])

    @Test
    func aCandidateWhoseReadsAreOutIsDrawnAsThePreviousOne() {
        let held = HeldValue<String>()

        let first = held.drawn(own: "a", key: keyA, shownKey: nil)
        #expect(first.value == "a", "nothing was shown before: draw the own")

        let settled = held.drawn(own: "a2", key: keyA, shownKey: keyA)
        #expect(settled.value == "a2")

        let waiting = held.drawn(own: "b", key: keyB, shownKey: keyA)
        #expect(waiting.key == keyA)
        #expect(waiting.value == "a2", "the previous candidate stays")

        let answered = held.drawn(own: "b", key: keyB, shownKey: keyB)
        #expect(answered.key == keyB)
        #expect(answered.value == "b")
    }
}
