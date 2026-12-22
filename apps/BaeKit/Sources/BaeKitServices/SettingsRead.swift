import BaeKit
import BaeKitStore
import Foundation
import Observation
import os.log

private let logger = Logger.bae("SettingsRead")

/// One live read a settings screen shows: loading before its first answer,
/// then the latest value, or why the read failed, which it keeps while
/// nothing reads it, so that a screen that shows again shows its last
/// content while the read starts again. An answer equal to the state it holds
/// changes nothing, so that screen draws nothing again. A failure replaces the
/// value, and the next value replaces the failure, as Android's `SettingsRead`
/// does. `follow` runs the read until the calling task is cancelled, `start`
/// and `stop` run it for a store that several screens follow, and `retry`
/// starts the running read again.
@MainActor
@Observable
public final class SettingsRead<Value: Equatable & Sendable> {
    public private(set) var state: SectionLoad<Value> = .loading
    /// What the read is, for the log.
    @ObservationIgnored
    private let what: String
    /// The read and its subscription, while it runs.
    @ObservationIgnored
    private var running: Running?

    public init(_ what: String) {
        self.what = what
    }

    /// The latest value, while the read holds one.
    public var value: Value? { state.value }

    /// Run the read `subscribe` starts until the calling task is cancelled.
    public func follow(
        _ subscribe: @escaping @MainActor () -> PulledValues<Value>
    ) async {
        start(subscribe)
        await Task.untilCancelled()
        stop()
    }

    /// Run the read `subscribe` starts until `stop`.
    public func start(
        _ subscribe: @escaping @MainActor () -> PulledValues<Value>
    ) {
        running?.pulls.stop()
        running = Running(subscribe: subscribe, pulls: pull(subscribe))
    }

    /// Stop the read, which keeps its last answer.
    public func stop() {
        running?.pulls.stop()
        running = nil
    }

    /// Read again after a failure, while the read runs.
    public func retry() {
        guard let current = running else {
            logger.error("Retry of the \(self.what) read came after it stopped")
            return
        }
        start(current.subscribe)
    }

    private func pull(
        _ subscribe: @MainActor () -> PulledValues<Value>
    ) -> ScreenSubscription<PulledValues<Value>> {
        ScreenSubscription(
            subscribe(),
            onValue: { [weak self] value in self?.show(.loaded(value)) },
            onError: { [weak self, what] error in
                logger.error(
                    "\(what) read failed: \(String(reflecting: error))"
                )
                // A cancelled read shows nothing and leaves the value as it was.
                guard let shown = DisplayError(error) else { return }
                self?.show(.failed(shown))
            }
        )
    }

    /// Replace the state with `answer` when it differs: assigning an equal
    /// state would still redraw each view that reads it.
    private func show(_ answer: SectionLoad<Value>) {
        if state != answer { state = answer }
    }

    /// A read and the subscription that pulls it.
    private struct Running {
        let subscribe: @MainActor () -> PulledValues<Value>
        let pulls: ScreenSubscription<PulledValues<Value>>
    }
}
