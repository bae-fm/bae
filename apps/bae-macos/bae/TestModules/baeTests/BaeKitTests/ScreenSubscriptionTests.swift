import BaeKit
import BaeKitStore
import Foundation
import Observation
import Testing

@testable import ShotsHarness

/// A pulled subscription answering with queued reads, each a value or a
/// failure, and parking a pull until the next one is queued. It counts the
/// pulls and the cancels it was asked for.
private final class QueuedReads: PulledSubscription, @unchecked Sendable {
    private struct ReadFailed: Error {}

    private struct State {
        var queued: [Result<Int, any Error>] = []
        var waiter: CheckedContinuation<Int, any Error>?
        var pulls = 0
        var cancels = 0
    }

    private let state = Recorded(State())

    var pulls: Int { state.value.pulls }
    var cancels: Int { state.value.cancels }

    func answer(_ value: Int) {
        queue(.success(value))
    }

    func fail() {
        queue(.failure(ReadFailed()))
    }

    /// Queue that the runtime is shutting down, as the bridge answers a
    /// pull it dropped at the process's end.
    func failShuttingDown() {
        queue(.failure(BridgeError.ShuttingDown))
    }

    func next() async throws -> Int {
        try await withCheckedThrowingContinuation { continuation in
            let ready: Result<Int, any Error>? = state.change {
                $0.pulls += 1
                if $0.queued.isEmpty {
                    $0.waiter = continuation
                    return nil
                }
                return $0.queued.removeFirst()
            }
            if let ready { continuation.resume(with: ready) }
        }
    }

    func cancel() async throws {
        let waiter = state.change {
            $0.cancels += 1
            let waiter = $0.waiter
            $0.waiter = nil
            return waiter
        }
        waiter?.resume(throwing: BridgeError.Cancelled)
    }

    private func queue(_ read: Result<Int, any Error>) {
        let waiter = state.change {
            let waiter = $0.waiter
            $0.waiter = nil
            if waiter == nil { $0.queued.append(read) }
            return waiter
        }
        waiter?.resume(with: read)
    }
}

/// What a screen subscription handed on: each value, and how many failed
/// reads.
@MainActor
@Observable
private final class Handed {
    var values: [Int] = []
    var errors = 0
}

/// What only a reader's handlers hold: it deinitializes when the reader
/// ends and lets its handlers go.
private final class HeldByTheReader: Sendable {}

@Suite("Screen subscription")
struct ScreenSubscriptionTests {
    @Test("pulled values turn each value of their source, and end it")
    func pulledValuesTurnEachValueAndEndTheSource() async throws {
        let source = QueuedReads()
        let values = PulledValues(source, holding: nil) { "value \($0)" }
        source.answer(1)
        source.answer(2)

        #expect(try await values.next() == "value 1")
        #expect(try await values.next() == "value 2")
        try await values.cancel()
        #expect(source.cancels == 1)
    }

    @MainActor
    @Test("a failed read is handed on and the pulls go on")
    func pullsGoOnAfterAFailedRead() async throws {
        let source = QueuedReads()
        let handed = Handed()
        let subscription = ScreenSubscription(
            source,
            holding: nil,
            onValue: { handed.values.append($0) },
            onError: { _ in handed.errors += 1 }
        )
        source.answer(1)
        source.fail()
        source.answer(2)

        try await Wait.until { handed.values == [1, 2] }
        #expect(handed.errors == 1)

        subscription.stop()
        try await Wait.until { source.cancels >= 1 }
    }

    @MainActor
    @Test("a pull that answers the runtime is shutting down ends the reader")
    func shuttingDownEndsTheReader() async throws {
        let source = QueuedReads()
        let handed = Handed()
        var held: HeldByTheReader? = HeldByTheReader()
        let readerReleased = Wait.release(of: try #require(held))
        let subscription = ScreenSubscription(
            source,
            holding: nil,
            onValue: { [held] in
                _ = held
                handed.values.append($0)
            },
            onError: { _ in handed.errors += 1 }
        )
        held = nil
        source.answer(1)
        source.failShuttingDown()
        source.answer(2)

        // The reader lets its handlers go once it ends. A reader that pulled
        // on would hold them, parked on a pull past the queued answers.
        try await Wait.until { readerReleased.value }

        #expect(handed.values == [1])
        #expect(handed.errors == 0)
        #expect(source.pulls == 2)

        subscription.stop()
        try await Wait.until { source.cancels >= 1 }
    }

    @MainActor
    @Test("a holder hands each value on in its own turn, and only its reads'")
    func aHolderHandsValuesOnOneAtATime() async throws {
        let holder = HeldAnswers()
        let held = QueuedReads()
        let other = QueuedReads()
        let (heldValues, otherValues) = (Handed(), Handed())
        let heldRead = ScreenSubscription(
            held,
            holding: holder,
            onValue: { heldValues.values.append($0) },
            onError: { _ in heldValues.errors += 1 }
        )
        // A read with no holder takes its values at once, while the holder
        // holds the answers of the reads it was handed.
        let otherRead = ScreenSubscription(
            other,
            holding: nil,
            onValue: { otherValues.values.append($0) },
            onError: { _ in otherValues.errors += 1 }
        )
        holder.hold()
        held.answer(1)
        held.answer(2)
        other.answer(10)

        try await Wait.until {
            holder.waiting == 2 && otherValues.values == [10]
        }
        #expect(heldValues.values.isEmpty)

        #expect(holder.release())
        #expect(heldValues.values == [1])
        #expect(holder.release())
        #expect(heldValues.values == [1, 2])
        #expect(!holder.release())

        held.answer(3)
        try await Wait.until { holder.waiting == 1 }
        holder.stopHolding()
        #expect(heldValues.values == [1, 2, 3])

        heldRead.stop()
        otherRead.stop()
        try await Wait.until { held.cancels >= 1 && other.cancels >= 1 }
    }
}
