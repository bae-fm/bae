import BaeKit
import BaeKitConcurrency
import BaeKitStore
import Foundation
import Observation
import os.log

private let logger = Logger.bae("AsyncSubscriptionReader")

/// The live read of a subscription that an async call opens, such as what the
/// sources a person's records lead to answer or where a catalog's search
/// stands: it opens the subscription in a task and delivers each value that
/// differs from the one it holds, so a read opened again that answers the
/// same draws nothing again. A read that fails keeps its failure until it
/// delivers a value, for a screen that says so where the value shows.
@MainActor
@Observable
public final class AsyncSubscriptionReader<Value: Sendable & Equatable> {
    /// The latest value; `nil` until the read delivers its first.
    public private(set) var value: Value?
    /// Why the read open now could not open, or why it last failed; `nil`
    /// once it delivers a value.
    public private(set) var failure: DisplayError?

    public init() {}

    @ObservationIgnored
    private var stop: (() -> Void)?
    private let opening = CancellableTaskSlot()

    /// Read what `subscribe` opens, ending the read before. The value stays
    /// until the new read delivers its first, so a screen keeps drawing the
    /// last answer.
    ///
    /// The opening counts in `unanswered` from now until its subscription
    /// counts its own first value, except while the call waits in a fake
    /// core, so a test that waits for the app to settle also waits while the
    /// call is on its way to core.
    ///
    /// `onValue` runs after each value the read delivers is in `value`.
    public func open(
        counting unanswered: UnansweredCount?,
        _ subscribe: @escaping @Sendable () async throws -> PulledValues<Value>,
        onValue: @escaping @MainActor (Value) -> Void = { _ in },
        onError: @escaping @MainActor (any Error) -> Void
    ) {
        endRead()
        opening.replace(counting: unanswered) { [weak self] in
            let failed: @MainActor (any Error) -> Void = { error in
                let what = "a read of \(String(describing: Value.self)) failed"
                let failure = logger.failure(what, error)
                self?.failure = failure
                onError(error)
            }
            do {
                let values = try await subscribe()
                let subscription = ScreenSubscription(
                    values,
                    onValue: { value in
                        if self?.failure != nil { self?.failure = nil }
                        if self?.value != value { self?.value = value }
                        onValue(value)
                    },
                    onError: failed
                )
                if Task.isCancelled {
                    // A newer read took this one's place; end only this one.
                    subscription.stop()
                }
                else {
                    self?.stop = { subscription.stop() }
                }
            }
            catch {
                if !Task.isCancelled { failed(error) }
            }
        }
    }

    /// End the read and keep the value, which a covered screen draws again
    /// until the next read delivers.
    public func suspend() {
        endRead()
    }

    /// End the read and forget the value.
    public func close() {
        endRead()
        value = nil
    }

    private func endRead() {
        opening.cancel()
        stop?()
        stop = nil
        if failure != nil { failure = nil }
    }
}
