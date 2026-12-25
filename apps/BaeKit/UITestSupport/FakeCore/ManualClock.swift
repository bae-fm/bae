import Foundation

/// A clock a test moves by hand: a sleep ends when `advance(by:)` reaches its
/// deadline, never because time passed, and a cancelled sleep ends at once.
///
/// `untilSleeps(begun:)` returns once that many sleeps have begun, and
/// `untilSleepIsPending()` once a sleep waits for a later time, so a test
/// waits for a debounce to be armed instead of polling for it.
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

    private let lock = NSLock()
    private var current = Instant(offset: .zero)
    private var sleepers: [UInt64: Sleeper] = [:]
    private var nextId: UInt64 = 0
    private var begun = 0
    private var begunWaiters:
        [(count: Int, continuation: CheckedContinuation<Void, Never>)] = []
    private var pendingWaiters: [CheckedContinuation<Void, Never>] = []

    public init() {}

    public var now: Instant { lock.withLock { current } }
    public var minimumResolution: Duration { .zero }

    /// How many sleeps have begun on this clock, ended or not.
    public var sleepsBegun: Int { lock.withLock { begun } }

    /// How many sleeps wait on this clock for a later time.
    public var sleepsWaiting: Int { lock.withLock { sleepers.count } }

    /// Return once `count` sleeps have begun on this clock, ended or not.
    public func untilSleeps(begun count: Int) async {
        await withCheckedContinuation { continuation in
            let ready = lock.withLock {
                if begun >= count { return true }
                begunWaiters.append((count, continuation))
                return false
            }
            if ready { continuation.resume() }
        }
    }

    /// Return once a sleep waits on this clock for a later time.
    public func untilSleepIsPending() async {
        await withCheckedContinuation { continuation in
            let ready = lock.withLock {
                if !sleepers.isEmpty { return true }
                pendingWaiters.append(continuation)
                return false
            }
            if ready { continuation.resume() }
        }
    }

    public func sleep(until deadline: Instant, tolerance: Duration?)
        async throws
    {
        let id = lock.withLock {
            nextId += 1
            return nextId
        }
        try await withTaskCancellationHandler {
            try await withCheckedThrowingContinuation { continuation in
                var ended: [CheckedContinuation<Void, Never>] = []
                let outcome: Result<Void, any Error>? = lock.withLock {
                    if Task.isCancelled { return .failure(CancellationError()) }
                    if deadline <= current { return .success(()) }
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
                for waiter in ended { waiter.resume() }
            }
        } onCancel: {
            let sleeper = lock.withLock { sleepers.removeValue(forKey: id) }
            sleeper?.continuation.resume(throwing: CancellationError())
        }
    }

    /// Counts a sleep that begins to wait and returns the waits that it
    /// ends. The caller holds the lock, so that whoever sees the sleep pending
    /// also sees it counted.
    private func countSleep() -> [CheckedContinuation<Void, Never>] {
        begun += 1
        let due = begunWaiters.filter { $0.count <= begun }
        begunWaiters.removeAll { $0.count <= begun }
        let pending = pendingWaiters
        pendingWaiters = []
        return due.map(\.continuation) + pending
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
