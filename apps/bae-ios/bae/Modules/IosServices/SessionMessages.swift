import BaeKit
import BaeKitServices
import BaeKitStore
import Foundation
import os.log

private let logger = Logger.bae("SessionMessages")

/// One thing the session tells the person in an alert.
public enum SessionMessage {
    /// A failure, with Retry when making the same call again can get past
    /// it.
    case failure(DisplayError, retry: (() -> Void)?)
    /// How many tracks an add put in the queue.
    case added(Int)
    /// A problem the Activity sheet lists: what failed, what to do next, and
    /// the error behind it.
    case problem(AppProblem)
    /// What a removed device's cut-off leaves for the person to do.
    case cutOff(DeviceCutOffStep)
}

/// What a library's screens tell the person, one alert at a time: a later
/// message waits until the person dismisses the ones before it, as the
/// Android app's snackbars do.
@MainActor
@Observable
public final class SessionMessages {
    public private(set) var shown: SessionMessage?
    /// The messages sent while another showed, in the order they came.
    @ObservationIgnored
    private var waiting: [SessionMessage] = []
    /// Where each command `perform` starts counts until it ends.
    @ObservationIgnored
    private let unanswered: UnansweredCount?

    public init(unanswered: UnansweredCount? = nil) {
        self.unanswered = unanswered
    }

    /// Show `error`, with no Retry.
    public func show(_ error: DisplayError) {
        send(.failure(error, retry: nil))
    }

    /// Show `error` when core gives it a line; a cancellation shows nothing.
    public func show(_ error: any Error) {
        guard let displayed = DisplayError(error) else { return }
        show(displayed)
    }

    /// Show how many tracks an add put in the queue.
    func showAdded(_ count: Int) {
        send(.added(count))
    }

    /// Show a problem the Activity sheet lists, with its causes.
    public func show(_ problem: AppProblem) {
        send(.problem(problem))
    }

    /// Ask about `step` of a removed device's cut-off.
    public func show(_ step: DeviceCutOffStep) {
        send(.cutOff(step))
    }

    /// Close the message showing, and show the next that waits.
    public func dismiss() {
        shown = waiting.isEmpty ? nil : waiting.removeFirst()
    }

    private func send(_ message: SessionMessage) {
        if shown == nil {
            shown = message
        }
        else {
            waiting.append(message)
        }
    }

    /// Ask sync to retry everything now with `retry`, which returns once the
    /// pass after it ends. A retry that didn't sync shows why, with Retry,
    /// which asks again, when asking again can get past it.
    public func retrySync(
        _ retry: @escaping @Sendable () async throws -> BridgeSyncRetryOutcome
    ) {
        perform("retry sync") { [weak self] in
            guard let failure = try await retry().failure else { return }
            let again: (() -> Void)? =
                failure.offersRetry ? { [weak self] in self?.retrySync(retry) } : nil
            self?.send(.failure(failure, retry: again))
        }
    }

    /// Start a command that takes effect even if its view closes. A receiver
    /// returns whether it handled the answer. The session shows an error
    /// the receiver leaves for it, with Retry when the failure allows it.
    public func perform(
        _ operation: String,
        receive: (@MainActor (Result<Void, any Error>) -> Bool)? = nil,
        _ work: @escaping @MainActor () async throws -> Void
    ) {
        UnansweredCommand.task(counting: unanswered) { [self] in
            do {
                try await work()
                _ = receive?(.success(()))
            }
            catch {
                logger.error("\(operation) failed: \(String(reflecting: error))")
                guard receive?(.failure(error)) != true,
                    let displayed = DisplayError(error)
                else { return }
                let retry: (() -> Void)? =
                    displayed.offersRetry
                    ? { [weak self] in self?.perform(operation, work) } : nil
                send(.failure(displayed, retry: retry))
            }
        }
    }
}
