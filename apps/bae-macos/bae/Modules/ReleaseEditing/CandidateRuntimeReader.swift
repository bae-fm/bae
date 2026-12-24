import BaeKit
import BaeKitStore
import BaeKitViews
import MacServices
import SwiftUI

// MARK: - What a key shows

/// What one key's pane shows of its search: the head with the clues the form
/// suggests, each source's part of the typed search and its match cards,
/// which three reads return. The sources and the cards are empty while the key
/// holds no typed search.
struct CandidateSearchRead: Equatable {
    let head: BridgeSearchHead
    let sources: BridgeSearchSources
    let cards: BridgeSearchCards

    /// The typed search as the pane's result area draws it; `nil` while the
    /// key holds none.
    var typed: TypedSearch? {
        head.typed.map {
            TypedSearch(
                head: $0,
                sources: sources.sources,
                groups: cards.groups
            )
        }
    }
}

/// A typed search with its three reads put together for the result area.
struct TypedSearch {
    let head: BridgeTypedSearchHead
    let sources: [BridgeSourceSearchEntry]
    let groups: [BridgeReleaseGroup]
}

/// What one key's pane shows of identification: what is in flight for it,
/// the match cards of its identify state and its search, which five reads
/// return. A read that answers with what the pane shows already changes
/// nothing the pane draws, and equal values notify no view.
struct CandidateIdentifyRead: Equatable {
    let runtime: BridgeCandidateRuntimeSnapshot
    let cards: BridgeCandidateCards
    let search: CandidateSearchRead
}

// MARK: - Environment key

extension EnvironmentValues {
    /// What each candidate shows of identification, by key, for a shot or a
    /// test with no bridge behind it: a reader under it draws its key's entry
    /// and subscribes to nothing. `nil` in the app.
    @Entry
    var heldCandidateIdentify: [Data: CandidateIdentifyRead]?
}

// MARK: - Following a key

/// What one followed key's five reads have delivered so far, and the
/// subscriptions that deliver them.
@MainActor
private final class FollowedKey {
    var runtime: BridgeCandidateRuntimeSnapshot?
    var cards: BridgeCandidateCards?
    var searchHead: BridgeSearchHead?
    var searchSources: BridgeSearchSources?
    var searchCards: BridgeSearchCards?
    var subscriptions: [any Sendable] = []
    let key: Data

    init(key: Data) {
        self.key = key
    }
}

/// How a follower opens the five reads of a key: through the importer in the
/// app, through values a test supplies.
struct CandidateIdentifyOpening {
    let runtime:
        @MainActor (Data) -> PulledValues<BridgeCandidateRuntimeSnapshot>?
    let cards: @MainActor (Data) -> PulledValues<BridgeCandidateCards>?
    let searchHead: @MainActor (Data) -> PulledValues<BridgeSearchHead>?
    let searchSources: @MainActor (Data) -> PulledValues<BridgeSearchSources>?
    let searchCards: @MainActor (Data) -> PulledValues<BridgeSearchCards>?

    /// The reads `importer` opens; none without one.
    @MainActor
    static func through(_ importer: Importer?) -> CandidateIdentifyOpening {
        CandidateIdentifyOpening(
            runtime: { key in
                importer?.subscribeCandidateRuntime(key)
                    .map { PulledValues($0, unanswered: importer?.unanswered) }
            },
            cards: { key in
                importer?.subscribeCandidateCards(key)
                    .map { PulledValues($0, unanswered: importer?.unanswered) }
            },
            searchHead: { key in
                importer?.subscribeCandidateSearchHead(key)
                    .map { PulledValues($0, unanswered: importer?.unanswered) }
            },
            searchSources: { key in
                importer?.subscribeCandidateSearchSources(key)
                    .map { PulledValues($0, unanswered: importer?.unanswered) }
            },
            searchCards: { key in
                importer?.subscribeCandidateSearchCards(key)
                    .map { PulledValues($0, unanswered: importer?.unanswered) }
            }
        )
    }
}

/// Follows the five reads of one key. It shows the key's values together once
/// all five reads have delivered, and the previous key's until then, with the
/// key they are of in `shownKey`; after that each part redraws as its own read
/// delivers. A reader draws the candidate of `shownKey` with these values.
@MainActor
@Observable
final class CandidateIdentifyFollower {
    /// The followed key's values once all of its reads have delivered, until
    /// then the previous key's.
    private(set) var shown: CandidateIdentifyRead?

    /// The key `shown` is of; `nil` until a key has shown.
    private(set) var shownKey: Data?

    @ObservationIgnored
    private var following: FollowedKey?

    /// Follow `key`'s reads; ends the previous key's.
    func follow(
        key: Data,
        opening: CandidateIdentifyOpening,
        onError: @escaping @MainActor @Sendable (any Error) -> Void
    ) {
        let next = FollowedKey(key: key)
        following = next
        if let source = opening.runtime(key) {
            next.subscriptions.append(
                subscribe(source, to: next, onError: onError) {
                    $0.runtime = $1
                }
            )
        }
        if let source = opening.cards(key) {
            next.subscriptions.append(
                subscribe(source, to: next, onError: onError) { $0.cards = $1 }
            )
        }
        if let source = opening.searchHead(key) {
            next.subscriptions.append(
                subscribe(source, to: next, onError: onError) {
                    $0.searchHead = $1
                }
            )
        }
        if let source = opening.searchSources(key) {
            next.subscriptions.append(
                subscribe(source, to: next, onError: onError) {
                    $0.searchSources = $1
                }
            )
        }
        if let source = opening.searchCards(key) {
            next.subscriptions.append(
                subscribe(source, to: next, onError: onError) {
                    $0.searchCards = $1
                }
            )
        }
    }

    /// One read of `key`, which stores each value it delivers with `store`
    /// and then shows the key if every read has delivered.
    private func subscribe<Value: Sendable>(
        _ source: PulledValues<Value>,
        to key: FollowedKey,
        onError: @escaping @MainActor @Sendable (any Error) -> Void,
        store: @escaping @MainActor (FollowedKey, Value) -> Void
    ) -> ScreenSubscription<PulledValues<Value>> {
        ScreenSubscription(
            source,
            onValue: { [weak self, weak key] value in
                guard let self, let key, following === key else { return }
                store(key, value)
                show(key)
            },
            onError: onError
        )
    }

    private func show(_ key: FollowedKey) {
        guard let runtime = key.runtime, let cards = key.cards,
            let head = key.searchHead, let sources = key.searchSources,
            let searchCards = key.searchCards
        else { return }
        shownKey = key.key
        shown = CandidateIdentifyRead(
            runtime: runtime,
            cards: cards,
            search: CandidateSearchRead(
                head: head,
                sources: sources,
                cards: searchCards
            )
        )
    }
}

// MARK: - Reader

/// The last value drawn for a key whose reads had all answered, which the
/// pane keeps drawing, with that key's values, until the next key's reads have
/// answered.
final class HeldValue<Value> {
    private var held: (key: Data, value: Value)?

    /// What to draw for `own`, the value of `key`, while the follower shows
    /// the values of `shownKey`: `own` once `key` is the one shown, the last
    /// value drawn for `shownKey` until then, and `own` while nothing has been
    /// shown yet. Each call that draws `own` remembers it.
    func drawn(own: Value, key: Data, shownKey: Data?) -> (
        key: Data, value: Value
    ) {
        if shownKey == key {
            held = (key, own)
            return (key, own)
        }
        if let held, held.key == shownKey {
            return held
        }
        return (key, own)
    }
}

/// Draws `content` with what one key shows of identification: a run's
/// identify state, a running import's step, the match cards of the identify
/// state, and the key's search with the clues the form suggests. It follows
/// the key's own five subscriptions, so it redraws only as that key changes; how
/// far an import has got is not here but in the import percents' stream,
/// which only a native bar reads.
///
/// While the reads of a newly given candidate are out, `content` gets the
/// previous candidate with its values, so the pane never empties and its
/// buttons act on the candidate it shows.
struct CandidateRuntimeReader<Content: View>: View {
    @CountsBody(CandidateRuntimeReader.self)
    private var countsBody

    let candidate: FindOnlineCandidate
    /// What to draw: the candidate whose values these are, its values (`nil`
    /// before the first key's reads have answered), and whether they are the
    /// previous candidate's, which the store no longer holds, so nothing the
    /// pane offers can act on it.
    @ViewBuilder
    let content: (FindOnlineCandidate, CandidateIdentifyRead?, Bool) -> Content

    @Environment(\.heldCandidateIdentify)
    private var held
    @Environment(Importer.self)
    private var importer: Importer?
    @Environment(UiStore.self)
    private var uiStore: UiStore?

    @State
    private var follower = CandidateIdentifyFollower()
    @State
    private var drawn = HeldValue<FindOnlineCandidate>()

    private var key: Data { candidate.key }

    var body: some View {
        Group {
            if let held {
                content(candidate, held[key], false)
            }
            else {
                let pane = drawn.drawn(
                    own: candidate,
                    key: key,
                    shownKey: follower.shownKey
                )
                VStack(spacing: 0) {
                    content(
                        pane.value,
                        follower.shownKey == pane.key ? follower.shown : nil,
                        pane.key != key
                    )
                }
                .readTask(id: key) {
                    follower.follow(
                        key: key,
                        opening: .through(importer),
                        onError: { error in uiStore?.showError(error) }
                    )
                }
            }
        }
        .countsLayout(countsBody)
    }
}

// MARK: - The state a surface shows

extension IdentifyState {
    /// The identify state core says a candidate's pane shows.
    init(shown: BridgeShownIdentifyState) {
        switch shown {
        case .queued: self = .queued
        case .state(let state): self.init(bridge: state)
        }
    }
}
