import BaeKit
import Foundation
import os.log

private let logger = Logger.bae("SessionMessages")

/// One thing the session tells the person in an alert.
enum SessionMessage {
    /// A failure, with Retry when making the same call again can get past
    /// it.
    case failure(DisplayError, retry: (() -> Void)?)
    /// How many tracks an add put in the queue.
    case added(Int)
    /// A problem the Activity sheet lists: what failed, what to do next, and
    /// the error behind it.
    case problem(AppProblem)
}

/// What a library's screens tell the person, one alert at a time: a later
/// message replaces the one showing.
@MainActor
@Observable
final class SessionMessages {
    private(set) var shown: SessionMessage?

    /// Show `error`, with no Retry.
    func show(_ error: DisplayError) {
        shown = .failure(error, retry: nil)
    }

    /// Show `error` when core gives it a line; a cancellation shows nothing.
    func show(_ error: any Error) {
        guard let displayed = DisplayError(error) else { return }
        show(displayed)
    }

    /// Show how many tracks an add put in the queue.
    func showAdded(_ count: Int) {
        shown = .added(count)
    }

    /// Show a problem the Activity sheet lists, with its causes.
    func show(_ problem: AppProblem) {
        shown = .problem(problem)
    }

    func dismiss() {
        shown = nil
    }

    /// Run `work`, and when it fails show why, with Retry, which runs it
    /// again, when making the same call again can get past the failure.
    func perform(
        _ operation: String,
        _ work: @escaping @MainActor () async throws -> Void
    ) {
        Task {
            do {
                try await work()
            }
            catch {
                logger.error("\(operation) failed: \(String(reflecting: error))")
                guard let displayed = DisplayError(error) else { return }
                let retry: (() -> Void)? =
                    displayed.offersRetry
                    ? { [weak self] in self?.perform(operation, work) } : nil
                shown = .failure(displayed, retry: retry)
            }
        }
    }
}
