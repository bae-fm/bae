import Foundation

/// A clock a test moves by hand: a sleep ends when `advance(by:)` reaches its
/// deadline, never because time passed, and a cancelled sleep ends at once.
///
/// `untilSleeps(begun:)` returns once that many sleeps have begun, and
/// `untilSleepIsPending()` once a sleep waits for a later time, so a test
/// waits for a debounce to be armed instead of polling for it. A wait that
/// reaches its time limit throws `SleepNotBegun`, which says what the clock
/// saw.
public final class ManualClock: Clock, @unchecked Sendable {
    public struct Instant: InstantProtocol {
        var offset: Duration

        public func advanced(by duration: Duration) -> Instant {
            Instant(offset: offset + duration)
        }

        public func duration(to other: Instant) -> Duration {
            other.offset - offset
        }

        public static func < (lhs: Instant, rhs: Instant) -> Bool {
            lhs.offset < rhs.offset
        }
    }

    private struct Sleeper {
        let deadline: Instant
        let continuation: CheckedContinuation<Void, any Error>
    }

    /// What a wait waits for.
    private enum Awaited {
        /// This many sleeps to have begun, ended or not.
        case begun(Int)
        /// A sleep that waits for a later time.
        case pending
    }

    private struct Waiter {
        let awaited: Awaited
        let continuation: CheckedContinuation<Void, any Error>
        /// Ends the wait when its time limit passes.
        let limit: Task<Void, any Error>
    }

    /// A wait that reached its time limit: what it waited for and what the
    /// clock saw.
    public struct SleepNotBegun: Error, CustomStringConvertible {
        public let description: String
    }

    /// The real time a wait may take before it fails, the time the app's test
    /// harness gives each of its waits.
    public static let waitLimit: Duration = .seconds(45)

    private let lock = NSLock()
    private var current = Instant(offset: .zero)
    private var sleepers: [UInt64: Sleeper] = [:]
    private var nextId: UInt64 = 0
    private var begun = 0
    /// Sleeps that never waited, so `begun` doesn't count them.
    private var askedByCancelledTask = 0
    private var askedAfterDeadline = 0
    private var waiters: [UInt64: Waiter] = [:]

    public init() {}

    public var now: Instant { lock.withLock { current } }
    public var minimumResolution: Duration { .zero }

    /// How many sleeps have begun on this clock, ended or not.
    public var sleepsBegun: Int { lock.withLock { begun } }

    /// How many sleeps wait on this clock for a later time.
    public var sleepsWaiting: Int { lock.withLock { sleepers.count } }

    /// Return once `count` sleeps have begun on this clock, ended or not.
    public func untilSleeps(
        begun count: Int,
        within limit: Duration = ManualClock.waitLimit,
        file: StaticString = #fileID,
        line: UInt = #line
    ) async throws {
        try await wait(
            for: .begun(count),
            within: limit,
            file: file,
            line: line
        )
    }

    /// Return once a sleep waits on this clock for a later time.
    public func untilSleepIsPending(
        within limit: Duration = ManualClock.waitLimit,
        file: StaticString = #fileID,
        line: UInt = #line
    ) async throws {
        try await wait(for: .pending, within: limit, file: file, line: line)
    }

    /// The sleep that ends the wait, the time limit and the waiting task's
    /// cancellation each remove the waiter under the lock, and only the one
    /// that removed it resumes it.
    private func wait(
        for awaited: Awaited,
        within limit: Duration,
        file: StaticString,
        line: UInt
    ) async throws {
        let id = newId()
        try await withTaskCancellationHandler {
            try await withCheckedThrowingContinuation { continuation in
                let outcome: Result<Void, any Error>? = lock.withLock {
                    if Task.isCancelled { return .failure(CancellationError()) }
                    if isMet(awaited) { return .success(()) }
                    // The limit's task is not on the main actor, so a test
                    // that keeps the main actor busy can't delay it.
                    waiters[id] = Waiter(
                        awaited: awaited,
                        continuation: continuation,
                        limit: Task { @concurrent in
                            try await ContinuousClock().sleep(for: limit)
                            self.expire(
                                id,
                                after: limit,
                                at: "\(file):\(line)"
                            )
                        }
                    )
                    return nil
                }
                if let outcome {
                    continuation.resume(with: outcome)
                }
            }
        } onCancel: {
            let waiter = lock.withLock { waiters.removeValue(forKey: id) }
            waiter?.limit.cancel()
            waiter?.continuation.resume(throwing: CancellationError())
        }
    }

    private func expire(_ id: UInt64, after limit: Duration, at place: String) {
        let expired: (Waiter, SleepNotBegun)? = lock.withLock {
            guard let waiter = waiters.removeValue(forKey: id) else {
                return nil
            }
            let missing =
                switch waiter.awaited {
                case .begun(let count): "sleep \(count) did not begin"
                case .pending: "no sleep was waiting"
                }
            let error = SleepNotBegun(
                description: "\(place): \(missing) on the manual clock "
                    + "within \(limit). Sleeps begun: \(begun). "
                    + "Waiting now: \(sleepers.count). "
                    + "Asked for by a cancelled task: \(askedByCancelledTask). "
                    + "Asked for after their deadline: \(askedAfterDeadline)."
            )
            return (waiter, error)
        }
        if let (waiter, error) = expired {
            waiter.continuation.resume(throwing: error)
        }
    }

    /// The caller holds the lock.
    private func isMet(_ awaited: Awaited) -> Bool {
        switch awaited {
        case .begun(let count): begun >= count
        case .pending: !sleepers.isEmpty
        }
    }

    private func newId() -> UInt64 {
        lock.withLock {
            nextId += 1
            return nextId
        }
    }

    public func sleep(until deadline: Instant, tolerance: Duration?)
        async throws
    {
        let id = newId()
        try await withTaskCancellationHandler {
            try await withCheckedThrowingContinuation { continuation in
                var ended: [Waiter] = []
                let outcome: Result<Void, any Error>? = lock.withLock {
                    if Task.isCancelled {
                        askedByCancelledTask += 1
                        return .failure(CancellationError())
                    }
                    if deadline <= current {
                        askedAfterDeadline += 1
                        return .success(())
                    }
                    sleepers[id] = Sleeper(
                        deadline: deadline,
                        continuation: continuation
                    )
                    ended = countSleep()
                    return nil
                }
                if let outcome {
                    continuation.resume(with: outcome)
                }
                for waiter in ended {
                    waiter.limit.cancel()
                    waiter.continuation.resume()
                }
            }
        } onCancel: {
            let sleeper = lock.withLock { sleepers.removeValue(forKey: id) }
            sleeper?.continuation.resume(throwing: CancellationError())
        }
    }

    /// Counts a sleep that begins to wait and removes and returns the waits
    /// that it ends. The caller holds the lock, so that whoever sees the sleep
    /// pending also sees it counted.
    private func countSleep() -> [Waiter] {
        begun += 1
        let met = waiters.filter { isMet($0.value.awaited) }
        for id in met.keys { waiters[id] = nil }
        return Array(met.values)
    }

    /// Move time forward, ending every sleep whose deadline it reaches.
    public func advance(by duration: Duration) {
        let due: [Sleeper] = lock.withLock {
            current = current.advanced(by: duration)
            let ids = sleepers.filter { $0.value.deadline <= current }.keys
            return ids.compactMap { sleepers.removeValue(forKey: $0) }
        }
        for sleeper in due {
            sleeper.continuation.resume()
        }
    }
}
