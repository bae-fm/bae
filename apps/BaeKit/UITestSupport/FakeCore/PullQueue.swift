#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// The state of one read in the line: the answers its test owes it, and the
    /// reader that waits for the next one. Every change is made under the
    /// line's lock.
    final class ReadSlot<Value: Sendable>: OwingRead, @unchecked Sendable {
        let line: OwedAnswers
        var number = -1
        let name: String
        /// The answers the test owes the reader, first owed first.
        var pending: [Result<Value, any Error>] = []
        /// The reader that waits for its next answer.
        var puller: CheckedContinuation<Value, any Error>?
        /// Answers the test handed on before the reader waited for them.
        var authorized = 0
        /// Whether the last answer handed on has not been taken yet.
        var isOnItsWay = false
        enum Ending {
            case open, waitingForTurn, ended
        }
        var ending = Ending.open

        init(line: OwedAnswers, name: String) {
            self.line = line
            self.name = name
        }

        var isWaiting: Bool { number >= 0 && puller != nil }

        var isOwed: Bool { ending == .open && isWaiting && !pending.isEmpty }

        func takeWaiting() -> (() -> Void)? {
            guard let puller else { return nil }
            self.puller = nil
            return { puller.resume(throwing: BridgeError.Cancelled) }
        }

        func takeOwed() -> () -> Void {
            let puller = self.puller
            self.puller = nil
            let result = pending.removeFirst()
            isOnItsWay = true
            return { puller?.resume(with: result) }
        }
    }

    /// The answers a test gives a read, one for each pull of the app's reader.
    ///
    /// Each answer waits in the fake's line until the test hands it on
    /// (`OwedAnswers.handOnNext`), and counts as on its way until the reader
    /// pulls again or the read ends. `deliver` and `fail` owe an answer and
    /// hand it on as soon as the reader waits for it, for a test that waits for
    /// the screen by itself. Cancelling answers a waiting pull that it was
    /// cancelled.
    public final class PullQueue<Value: Sendable>: @unchecked Sendable {
        let slot: ReadSlot<Value>

        /// A read of the fake core, named `name` in the failure of a read made
        /// off the main thread. The line numbers it now, or when `made()` says
        /// the app made it when `registered` is false, for a read that outlives
        /// the app's calls for it.
        public init(
            line: OwedAnswers,
            name: String = "\(Value.self)",
            registered: Bool = true
        ) {
            slot = ReadSlot(line: line, name: name)
            if registered { made() }
        }

        /// The app made the read: the line numbers it, once.
        public func made() {
            slot.line.locked { slot.ending = .open }
            slot.line.register(slot, named: slot.name)
        }

        /// A call's answer made the read, on the thread that answers the call.
        /// The test hands on one call's answer at a time, so the line numbers
        /// the read at the same place on every run.
        public func madeByCallsAnswer() {
            slot.line.register(slot, named: slot.name, answeringCall: true)
        }

        /// The next pull answers `value`, once the test hands it on.
        public func owe(_ value: Value) { oweResult(.success(value)) }

        /// The next pull answers that its read failed with `error`, once the
        /// test hands it on.
        public func owe(failure error: any Error) { oweResult(.failure(error)) }

        /// Owes `value` and hands it on as soon as the reader waits for it.
        public func deliver(_ value: Value) { deliverResult(.success(value)) }

        /// Owes a failed read and hands it on as soon as the reader waits for
        /// it.
        public func fail(_ error: any Error) { deliverResult(.failure(error)) }

        private func oweResult(_ result: Result<Value, any Error>) {
            slot.line.locked {
                guard slot.ending == .open else { return }
                slot.pending.append(result)
                slot.line.recount()
            }
        }

        private func deliverResult(_ result: Result<Value, any Error>) {
            let handOn: (() -> Void)? = slot.line.locked {
                guard slot.ending == .open else { return nil }
                slot.pending.append(result)
                guard slot.puller != nil else {
                    slot.authorized += 1
                    slot.line.recount()
                    return nil
                }
                return handOnFirst()
            }
            handOn?()
        }

        /// Hands on the first owed answer. Call under the line's lock with a
        /// waiting reader.
        private func handOnFirst() -> () -> Void {
            let resume = slot.takeOwed()
            slot.line.handedOn()
            slot.line.recount()
            return resume
        }

        public func next() async throws -> Value {
            try await withCheckedThrowingContinuation { continuation in
                let handOn: (() -> Void)? = slot.line.locked {
                    if slot.ending == .ended {
                        return {
                            continuation.resume(throwing: BridgeError.Cancelled)
                        }
                    }
                    // The reader pulls again: it has taken the last answer.
                    takeLast()
                    if slot.line.isClosed {
                        return {
                            continuation.resume(throwing: BridgeError.Cancelled)
                        }
                    }
                    slot.puller = continuation
                    if slot.ending == .open, slot.authorized > 0,
                        !slot.pending.isEmpty
                    {
                        slot.authorized -= 1
                        return handOnFirst()
                    }
                    slot.line.recount()
                    return nil
                }
                handOn?()
            }
        }

        /// Ends the read through the answer line. The last value stops
        /// counting when cancellation begins, but a waiting pull receives
        /// its cancellation error when the test hands on the call's answer.
        func cancelWhenHandedOn() async throws {
            slot.line.locked {
                if slot.ending == .open { slot.ending = .waitingForTurn }
                takeLast()
                slot.pending.removeAll()
                slot.line.recount()
            }
            try await slot.line.call("\(slot.name).cancel") {
                let puller = self.slot.line.locked {
                    self.slot.ending = .ended
                    let puller = self.slot.puller
                    self.slot.puller = nil
                    self.slot.line.recount()
                    return puller
                }
                puller?.resume(throwing: BridgeError.Cancelled)
            }
        }

        public func cancel() {
            let puller: CheckedContinuation<Value, any Error>? = slot.line
                .locked {
                    takeLast()
                    slot.ending = .ended
                    slot.pending.removeAll()
                    slot.authorized = 0
                    let puller = slot.puller
                    slot.puller = nil
                    slot.line.recount()
                    return puller
                }
            puller?.resume(throwing: BridgeError.Cancelled)
        }

        /// The reader has taken the answer last handed on. Call under the
        /// line's lock.
        private func takeLast() {
            if slot.isOnItsWay {
                slot.isOnItsWay = false
                slot.line.answerTaken()
            }
        }
    }
#endif
