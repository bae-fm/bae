import BaeKit
import Foundation
import os.log

private let logger = Logger.bae("SettingsRead")

/// One live read a settings screen follows while it shows: loading before
/// its first answer, then the latest value, or why the read failed. A
/// failure replaces the value, and the next value replaces the failure, as
/// Android's `SettingsRead` does. `follow` runs the read until the calling
/// task is cancelled, and a screen keys that task by `attempt`, which
/// `retry` moves on, so Retry runs the read again.
@MainActor
@Observable
final class SettingsRead<Value: Sendable> {
    private(set) var state: SectionLoad<Value> = .loading
    /// What the read is, for the log.
    @ObservationIgnored
    private let what: String
    /// How many times the person asked to read again, which restarts the
    /// screen's `follow`.
    private(set) var attempt = 0

    init(_ what: String) {
        self.what = what
    }

    /// The latest value, while the read holds one.
    var value: Value? { state.value }

    /// Follow the read `subscribe` starts until the calling task is
    /// cancelled.
    func follow(_ subscribe: @MainActor () -> PulledValues<Value>) async {
        let pulls = ScreenSubscription(
            subscribe(),
            onValue: { [weak self] value in self?.state = .loaded(value) },
            onError: { [weak self, what] error in
                logger.error("\(what) read failed: \(String(reflecting: error))")
                // A cancelled read shows nothing and leaves the value as it was.
                guard let shown = DisplayError(error) else { return }
                self?.state = .failed(shown)
            }
        )
        await Task.untilCancelled()
        pulls.stop()
    }

    /// Read again after a failure.
    func retry() {
        attempt += 1
    }
}
