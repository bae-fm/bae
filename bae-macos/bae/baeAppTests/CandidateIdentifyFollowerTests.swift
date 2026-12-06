import BaeKit
import Foundation
import Testing
import os

@testable import bae

/// The values a test sends to one pulled read.
private final class Feed<Value: Sendable>: @unchecked Sendable {
    private let continuation: AsyncStream<Value>.Continuation
    private var iterator: AsyncStream<Value>.Iterator
    private let started = OSAllocatedUnfairLock(initialState: 0)

    /// How many reads the follower has started: one when it subscribes, and
    /// one more each time it has handled a value and asks for the next, so
    /// `n + 1` says it handled `n` values.
    var startedReads: Int { started.withLock { $0 } }

    init() {
        let (stream, continuation) = AsyncStream.makeStream(of: Value.self)
        self.continuation = continuation
        iterator = stream.makeAsyncIterator()
    }

    func send(_ value: Value) {
        continuation.yield(value)
    }

    var values: PulledValues<Value> {
        PulledValues(read: { [self] in
            started.withLock { $0 += 1 }
            guard let value = await iterator.next() else {
                throw CancellationError()
            }
            return value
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
        searchHead.send(BridgeSearchHead(typed: nil, signals: nil))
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
        hasGroups: hasGroups
    )
}

/// The track count a manual-only state states; `nil` for any other.
private func trackCount(_ read: CandidateIdentifyRead?) -> UInt32? {
    guard case .state(.manualOnly(let count, _))? = read?.runtime.identifyState
    else {
        return nil
    }
    return count
}

private func cards(groups: [BridgeReleaseGroup] = []) -> BridgeCandidateCards {
    BridgeCandidateCards(groups: groups, agreements: [:])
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
        follower.follow(
            key: keyA,
            opening: opening([keyA: a]),
            onError: { _ in }
        )
        a.runtime.send(runtime(.idle))
        try await Wait.until("the runtime to reach the follower") {
            a.runtime.startedReads >= 2
        }
        #expect(follower.shown == nil)

        a.cards.send(cards())
        a.sendNoSearch()
        try await Wait.until("the key to show") { follower.shown != nil }
    }

    /// Following another key keeps drawing the previous key's values until
    /// all reads of the new key have answered; after that each part redraws
    /// on its own read's values.
    @Test
    func aNewKeyReplacesTheShownOneOnlyOnceAllReadsAnswered() async throws {
        let a = KeyFeeds()
        let b = KeyFeeds()
        let feeds = [keyA: a, keyB: b]
        let follower = CandidateIdentifyFollower()
        follower.follow(key: keyA, opening: opening(feeds), onError: { _ in })
        a.runtime.send(runtime(.idle))
        a.cards.send(cards())
        a.sendNoSearch()
        try await Wait.until("the first key to show") { follower.shown != nil }
        #expect(trackCount(follower.shown) == nil)

        follower.follow(key: keyB, opening: opening(feeds), onError: { _ in })
        b.runtime.send(runtime(.manualOnly(trackCount: 7, run: nil)))
        try await Wait.until("the new key's runtime to reach the follower") {
            b.runtime.startedReads >= 2
        }
        #expect(
            follower.shown != nil && trackCount(follower.shown) == nil,
            "the first key keeps showing while the new key's cards are out"
        )
        #expect(
            follower.shownKey == keyA,
            "and the values shown are still the first key's"
        )

        b.cards.send(cards())
        b.sendNoSearch()
        try await Wait.until("the new key to show") {
            trackCount(follower.shown) == 7
        }
        #expect(follower.shownKey == keyB)

        b.runtime.send(runtime(.manualOnly(trackCount: 8, run: nil)))
        try await Wait.until("the new key's runtime to redraw alone") {
            trackCount(follower.shown) == 8
        }
    }
}
