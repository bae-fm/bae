import os

/// An answer that comes once, for the one task that waits for it, whichever
/// of the two comes first.
public final class OneAnswer<Value: Sendable>: Sendable {
    private enum State {
        case neither
        case waiting(CheckedContinuation<Value, Never>)
        case given(Value)
    }

    private let state = OSAllocatedUnfairLock(initialState: State.neither)

    public init() {}

    /// Gives the answer. Called once.
    public func give(_ value: Value) {
        let waiter: CheckedContinuation<Value, Never>? = state.withLock {
            switch $0 {
            case .neither:
                $0 = .given(value)
                return nil
            case .waiting(let waiter):
                $0 = .given(value)
                return waiter
            case .given:
                assertionFailure("an answer is given once")
                return nil
            }
        }
        waiter?.resume(returning: value)
    }

    /// The answer, once it is given. One task waits for it.
    public var value: Value {
        get async {
            await withCheckedContinuation { continuation in
                let given: Value? = state.withLock {
                    if case .given(let value) = $0 { return value }
                    $0 = .waiting(continuation)
                    return nil
                }
                if let given { continuation.resume(returning: given) }
            }
        }
    }
}
