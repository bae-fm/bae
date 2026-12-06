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

/// What one followed key has delivered of its two reads, its runtime and its
/// cards, and the two subscriptions that deliver them.
@MainActor
@Observable
private final class FollowedKey {
    var runtime: BridgeCandidateRuntimeSnapshot?
    var cards: BridgeCandidateCards?
    @ObservationIgnored
    var runtimeSubscription: ScreenSubscription<CandidateRuntimeSubscription>?
    @ObservationIgnored
    var cardsSubscription: ScreenSubscription<CandidateCardsSubscription>?

    /// The key's values once both reads have answered.
    var shown: CandidateIdentifyRead? {
        guard let runtime, let cards else { return nil }
        return CandidateIdentifyRead(runtime: runtime, cards: cards)
    }
}

/// Follows the two reads of one key and shows the key's values once both have
/// answered: a pane holds a new key until both reads have delivered, and
/// after that each part redraws as its own read delivers.
@MainActor
@Observable
final class CandidateIdentifyFollower {
    private var following: FollowedKey?

    /// What the followed key shows; `nil` until both of its reads answer.
    var shown: CandidateIdentifyRead? {
        following?.shown
    }

    /// Follow `key`'s reads through `importer`; ends the previous key's.
    func follow(
        key: Data,
        importer: Importer?,
        onError: @escaping @MainActor @Sendable (any Error) -> Void
    ) {
        let next = FollowedKey()
        following = next
        guard let importer else { return }
        if let source = importer.subscribeCandidateRuntime(key) {
            next.runtimeSubscription = ScreenSubscription(
                source,
                onValue: { [weak next] in next?.runtime = $0 },
                onError: onError
            )
        }
        if let source = importer.subscribeCandidateCards(key) {
            next.cardsSubscription = ScreenSubscription(
                source,
                onValue: { [weak next] in next?.cards = $0 },
                onError: onError
            )
        }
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
                    importer: importer,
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
