import BaeKitStore
import Foundation

#if DEBUG
    /// The requests a fixed query answers: the latest one not yet answered,
    /// handed to the one reader waiting for it. A request counts in `answers`
    /// from when it is made until its reader asks for the next one, or the
    /// query closes; one replacing a request no reader has taken yet is the
    /// same read asked again.
    final class FixedRequests<Request: Sendable>: @unchecked Sendable {
        private let answers: UnansweredCount
        private let lock = NSLock()
        private var pending: Request?
        private var waiter: CheckedContinuation<Request, any Error>?
        /// A request handed to the reader whose answer it has not taken up.
        private var handedOut = false
        private var closed = false

        init(answers: UnansweredCount) {
            self.answers = answers
        }

        func request(_ request: Request) {
            let (waiter, asked):
                (CheckedContinuation<Request, any Error>?, Int) =
                    lock.withLock {
                        // A closed query answers nothing more.
                        if closed { return (nil, 0) }
                        if let waiter = self.waiter {
                            self.waiter = nil
                            handedOut = true
                            return (waiter, 1)
                        }
                        let asked = pending == nil ? 1 : 0
                        pending = request
                        return (nil, asked)
                    }
            answers.change(by: asked)
            waiter?.resume(returning: request)
        }

        /// The next request, once there is one. Asking again means the
        /// reader took up the answer to the last.
        func take() async throws -> Request {
            let answered = lock.withLock {
                defer { handedOut = false }
                return handedOut ? 1 : 0
            }
            answers.change(by: -answered)
            return try await withCheckedThrowingContinuation { continuation in
                let result: Result<Request, any Error>? = lock.withLock {
                    if closed { return .failure(CancellationError()) }
                    if let pending {
                        self.pending = nil
                        handedOut = true
                        return .success(pending)
                    }
                    waiter = continuation
                    return nil
                }
                if let result { continuation.resume(with: result) }
            }
        }

        func close() {
            let (waiter, open):
                (CheckedContinuation<Request, any Error>?, Int) =
                    lock.withLock {
                        closed = true
                        let waiter = self.waiter
                        self.waiter = nil
                        let open =
                            (handedOut ? 1 : 0) + (pending == nil ? 0 : 1)
                        handedOut = false
                        pending = nil
                        return (waiter, open)
                    }
            answers.change(by: -open)
            waiter?.resume(throwing: CancellationError())
        }
    }
#endif
