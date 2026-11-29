import BaeKit
import Foundation
import os.log

private let logger = Logger.bae("SettingsRead")

/// One live read a settings screen follows while it shows: loading before
/// its first answer, then the latest value, or why the read failed. A
/// failure replaces the value, and the next value replaces the failure, as
/// Android's `SettingsRead` does. `follow` runs the read until the calling
/// task is cancelled, and `retry` starts the read it runs again.
@MainActor
@Observable
final class SettingsRead<Value: Sendable> {
    private(set) var state: SectionLoad<Value> = .loading
    /// What the read is, for the log.
    @ObservationIgnored
    private let what: String
    /// The read `follow` runs and its subscription, while it runs.
    @ObservationIgnored
    private var following: Following?

    init(_ what: String) {
        self.what = what
    }

    /// The latest value, while the read holds one.
    var value: Value? { state.value }

    /// Follow the read `subscribe` starts until the calling task is
    /// cancelled.
    func follow(_ subscribe: @escaping @MainActor () -> PulledValues<Value>) async {
        following = Following(subscribe: subscribe, pulls: start(subscribe))
        await Task.untilCancelled()
        following?.pulls.stop()
        following = nil
    }

    /// Read again after a failure, while the screen follows the read.
    func retry() {
        guard let current = following else {
            logger.error("Retry of the \(what) read came after its screen stopped following it")
            return
        }
        current.pulls.stop()
        following = Following(subscribe: current.subscribe, pulls: start(current.subscribe))
    }

    /// A read and the subscription that pulls it.
    private struct Following {
        let subscribe: @MainActor () -> PulledValues<Value>
        let pulls: ScreenSubscription<PulledValues<Value>>
    }

    private func start(
        _ subscribe: @MainActor () -> PulledValues<Value>
    ) -> ScreenSubscription<PulledValues<Value>> {
        ScreenSubscription(
            subscribe(),
            onValue: { [weak self] value in self?.state = .loaded(value) },
            onError: { [weak self, what] error in
                logger.error("\(what) read failed: \(String(reflecting: error))")
                // A cancelled read shows nothing and leaves the value as it was.
                guard let shown = DisplayError(error) else { return }
                self?.state = .failed(shown)
            }
        )
    }
}
