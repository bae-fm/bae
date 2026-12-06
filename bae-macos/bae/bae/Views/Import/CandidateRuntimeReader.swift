import BaeKit
import SwiftUI

// MARK: - What a key shows

/// What one key's pane shows of identification: what is in flight for it and
/// the match cards of its identify state, which two reads return.
struct CandidateIdentifyRead {
    let runtime: BridgeCandidateRuntimeSnapshot
    let cards: BridgeCandidateCards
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

/// What one followed key's two reads have delivered so far, and the two
/// subscriptions that deliver them.
@MainActor
private final class FollowedKey {
    var runtime: BridgeCandidateRuntimeSnapshot?
    var cards: BridgeCandidateCards?
    var runtimeSubscription:
        ScreenSubscription<PulledValues<BridgeCandidateRuntimeSnapshot>>?
    var cardsSubscription:
        ScreenSubscription<PulledValues<BridgeCandidateCards>>?
}

/// How a follower opens the two reads of a key: through the importer in the
/// app, through values a test supplies.
struct CandidateIdentifyOpening {
    let runtime:
        @MainActor (Data) -> PulledValues<BridgeCandidateRuntimeSnapshot>?
    let cards: @MainActor (Data) -> PulledValues<BridgeCandidateCards>?

    /// The reads `importer` opens; none without one.
    @MainActor
    static func through(_ importer: Importer?) -> CandidateIdentifyOpening {
        CandidateIdentifyOpening(
            runtime: { key in
                importer?.subscribeCandidateRuntime(key)
                    .map { PulledValues($0) }
            },
            cards: { key in
                importer?.subscribeCandidateCards(key).map { PulledValues($0) }
            }
        )
    }
}

/// Follows the two reads of one key. A pane keeps drawing the previous key's
/// values until both reads of the new key have delivered, then draws the new
/// key's together; after that each part redraws as its own read delivers.
@MainActor
@Observable
final class CandidateIdentifyFollower {
    /// What the pane draws: the followed key's values once both of its reads
    /// have delivered, until then the previous key's.
    private(set) var shown: CandidateIdentifyRead?

    /// What the followed key's runtime read last delivered, whether or not
    /// the key is shown yet.
    private(set) var followedRuntime: BridgeCandidateRuntimeSnapshot?

    @ObservationIgnored
    private var following: FollowedKey?

    /// Follow `key`'s reads; ends the previous key's.
    func follow(
        key: Data,
        opening: CandidateIdentifyOpening,
        onError: @escaping @MainActor @Sendable (any Error) -> Void
    ) {
        let next = FollowedKey()
        following = next
        followedRuntime = nil
        if let source = opening.runtime(key) {
            next.runtimeSubscription = ScreenSubscription(
                source,
                onValue: { [weak self, weak next] in
                    guard let self, let next, following === next else { return }
                    next.runtime = $0
                    followedRuntime = $0
                    show(next)
                },
                onError: onError
            )
        }
        if let source = opening.cards(key) {
            next.cardsSubscription = ScreenSubscription(
                source,
                onValue: { [weak self, weak next] in
                    guard let self, let next, following === next else { return }
                    next.cards = $0
                    show(next)
                },
                onError: onError
            )
        }
    }

    private func show(_ key: FollowedKey) {
        guard let runtime = key.runtime, let cards = key.cards else { return }
        shown = CandidateIdentifyRead(runtime: runtime, cards: cards)
    }
}

// MARK: - Reader

/// Draws `content` with what one key shows of identification: a run's
/// identify state and the signals it last read, a running import's step, its
/// typed search, and the match cards of the identify state. It follows the
/// key's own two subscriptions, so it redraws only as that key changes; how
/// far an import has got is not here but in the import percents' stream,
/// which only a native bar reads.
struct CandidateRuntimeReader<Content: View>: View {
    let key: Data
    @ViewBuilder
    let content: (CandidateIdentifyRead?) -> Content

    @Environment(\.heldCandidateIdentify)
    private var held
    @Environment(Importer.self)
    private var importer: Importer?
    @Environment(UiStore.self)
    private var uiStore: UiStore?

    @State
    private var follower = CandidateIdentifyFollower()

    var body: some View {
        if let held {
            content(held[key])
        }
        else {
            VStack(spacing: 0) {
                content(follower.shown)
            }
            .task(id: key) {
                follower.follow(
                    key: key,
                    opening: .through(importer),
                    onError: { error in uiStore?.showError(error) }
                )
            }
        }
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
