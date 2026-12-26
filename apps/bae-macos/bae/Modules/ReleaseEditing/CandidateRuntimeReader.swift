import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import MacServices
import SwiftUI
import os.log

private let logger = Logger.bae("CandidateRuntimeReader")

// MARK: - What a key shows

/// A typed search with its three reads put together for the result area.
struct TypedSearch {
    let head: BridgeTypedSearchHead
    let sources: [BridgeSourceSearchEntry]
    let groups: [BridgeReleaseGroup]
}

/// What one key's pane shows of identification, as its five reads answer:
/// what is in flight for it, the match cards of its identify state, and its
/// search's head with the clues the form suggests, each source's part and its
/// match cards, the last two empty while the key holds no typed search. Each
/// read has the failure over it while it fails. A read that answers with what
/// the pane shows already changes nothing the pane draws, and equal values
/// notify no view.
struct CandidateIdentifyRead: Equatable {
    var runtime = LibraryProjectionState<BridgeCandidateRuntimeSnapshot>()
    var cards = LibraryProjectionState<BridgeCandidateCards>()
    var searchHead = LibraryProjectionState<BridgeSearchHead>()
    var searchSources = LibraryProjectionState<BridgeSearchSources>()
    var searchCards = LibraryProjectionState<BridgeSearchCards>()

    /// Whether each of the five reads has delivered a value or failed.
    var isAnswered: Bool {
        runtime.isAnswered && cards.isAnswered && searchHead.isAnswered
            && searchSources.isAnswered && searchCards.isAnswered
    }

    /// The typed search as the pane's result area draws it, which its three
    /// reads answer together, with no value while the key holds none. Its
    /// failure is the head's, else the sources', else the cards'.
    var typedSearch: LibraryProjectionState<TypedSearch> {
        var answered: TypedSearch??
        if let head = searchHead.value, let sources = searchSources.value,
            let cards = searchCards.value
        {
            answered = .some(
                head.typed.map {
                    TypedSearch(
                        head: $0,
                        sources: sources.sources,
                        groups: cards.groups
                    )
                }
            )
        }
        return LibraryProjectionState.settled(
            failure: searchHead.error ?? searchSources.error
                ?? searchCards.error,
            answered: answered
        ) ?? LibraryProjectionState()
    }
}

extension LibraryProjectionState {
    /// Whether the read has delivered a value or failed.
    fileprivate var isAnswered: Bool { delivered || error != nil }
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

/// What a follower shows: the values of one key's reads.
struct ShownCandidateIdentify: Equatable {
    let key: Data
    let read: CandidateIdentifyRead
}

/// What one followed key's five reads have answered so far, and the
/// subscriptions that deliver the answers.
@MainActor
private final class FollowedKey {
    var read = CandidateIdentifyRead()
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
/// each of the five reads has delivered or failed, and the previous key's
/// until then, with the key they are of; after that each part redraws as its
/// own read delivers or fails. A reader draws the candidate of that key with
/// these values. A follower outlives its readers, so that a reader of the next
/// candidate draws the previous one until its own reads answer.
@MainActor
@Observable
public final class CandidateIdentifyFollower {
    /// The followed key's values once all of its reads have answered or
    /// failed, until then the previous key's; `nil` until a key has shown.
    private(set) var shown: ShownCandidateIdentify?

    /// The candidate a reader drew for the shown key.
    @ObservationIgnored
    let drawn = HeldValue<Candidate>()

    @ObservationIgnored
    private var following: FollowedKey?

    public init() {}

    /// End the followed key's reads and forget what showed, so that the next
    /// key followed shows nothing until its own reads answer.
    public func stop() {
        following = nil
        shown = nil
    }

    /// Follow `key`'s reads; ends the previous key's.
    func follow(key: Data, opening: CandidateIdentifyOpening) {
        let next = FollowedKey(key: key)
        following = next
        if let source = opening.runtime(key) {
            next.subscriptions.append(
                subscribe(source, to: next, into: \.runtime)
            )
        }
        if let source = opening.cards(key) {
            next.subscriptions.append(
                subscribe(source, to: next, into: \.cards)
            )
        }
        if let source = opening.searchHead(key) {
            next.subscriptions.append(
                subscribe(source, to: next, into: \.searchHead)
            )
        }
        if let source = opening.searchSources(key) {
            next.subscriptions.append(
                subscribe(source, to: next, into: \.searchSources)
            )
        }
        if let source = opening.searchCards(key) {
            next.subscriptions.append(
                subscribe(source, to: next, into: \.searchCards)
            )
        }
    }

    /// One read of `key`, which writes each value it delivers, and each
    /// failure over the value before it, into `state`, and then shows the key
    /// if every read has answered.
    private func subscribe<Value: Sendable>(
        _ source: PulledValues<Value>,
        to key: FollowedKey,
        into state: WritableKeyPath<
            CandidateIdentifyRead, LibraryProjectionState<Value>
        >
    ) -> ScreenSubscription<PulledValues<Value>> {
        ScreenSubscription(
            source,
            onValue: { [weak self, weak key] value in
                guard let self, let key, following === key else { return }
                key.read[keyPath: state] = LibraryProjectionState(
                    value: value,
                    delivered: true
                )
                show(key)
            },
            onError: { [weak self, weak key] error in
                logger.error(
                    "a candidate read failed: \(String(reflecting: error))"
                )
                guard let self, let key, following === key else { return }
                key.read[keyPath: state] = key.read[keyPath: state]
                    .failed(error)
                show(key)
            }
        )
    }

    private func show(_ key: FollowedKey) {
        guard key.read.isAnswered else { return }
        shown = ShownCandidateIdentify(key: key.key, read: key.read)
    }
}

// MARK: - Reader

/// The last value drawn for a key whose reads had all answered or failed,
/// which the pane keeps drawing, with that key's values, until the next key's
/// reads have too.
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
/// which only a native bar reads. A read that failed comes with its failure,
/// which `content` states where what that read reads would show.
///
/// While the reads of a newly given candidate are out, `content` gets the
/// previous candidate with its values, so the pane never empties and its
/// buttons act on the candidate it shows.
struct CandidateRuntimeReader<Content: View>: View {
    @CountsBody(CandidateRuntimeReader.self)
    private var countsBody

    let candidate: Candidate
    /// What follows the candidate's reads. The host gives it, and it decides
    /// how long the previous candidate is kept.
    let follower: CandidateIdentifyFollower
    /// What to draw: the candidate whose values these are, its values (`nil`
    /// before the first key's reads have answered or failed), and whether
    /// they are the previous candidate's, which the store no longer holds, so
    /// nothing the pane offers can act on it.
    @ViewBuilder
    let content: (Candidate, CandidateIdentifyRead?, Bool) -> Content

    @Environment(\.heldCandidateIdentify)
    private var held
    @Environment(Importer.self)
    private var importer: Importer?

    private var key: Data { candidate.key }

    var body: some View {
        Group {
            if let held {
                content(candidate, held[key], false)
            }
            else {
                let pane = follower.drawn.drawn(
                    own: candidate,
                    key: key,
                    shownKey: follower.shown?.key
                )
                VStack(spacing: 0) {
                    content(
                        pane.value,
                        follower.shown.flatMap {
                            $0.key == pane.key ? $0.read : nil
                        },
                        pane.key != key
                    )
                }
                .readTask(id: key) {
                    follower.follow(key: key, opening: .through(importer))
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
