import Combine
import Observation
import Sparkle

/// Whether Sparkle can check for updates now, and the check itself, for the
/// app menu's and the About pane's "Check for Updates" items.
@MainActor
@Observable
public final class CheckForUpdatesViewModel {
    public private(set) var canCheckForUpdates = false

    @ObservationIgnored
    private let check: @MainActor () -> Void
    @ObservationIgnored
    private var canCheckSubscription: AnyCancellable?

    public convenience init(updater: SPUUpdater) {
        self.init(
            canCheck: updater.publisher(for: \.canCheckForUpdates),
            check: { updater.checkForUpdates() }
        )
    }

    /// `canCheck` says whether `check`, the check itself, can run now.
    init(
        canCheck: some Publisher<Bool, Never>,
        check: @escaping @MainActor () -> Void
    ) {
        self.check = check
        canCheckSubscription = canCheck.sink { [weak self] canCheck in
            self?.canCheckForUpdates = canCheck
        }
    }

    public func checkForUpdates() {
        check()
    }
}
