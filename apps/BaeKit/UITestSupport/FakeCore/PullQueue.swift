#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation
    import os.log

    private let logger = Logger.bae("PullQueue")

    /// The state of one read in the line: the answers its test owes it, and the
    /// reader that waits for the next one. Every change is made under the
    /// line's lock.
    final class ReadSlot<Value: Sendable>: OwingRead, @unchecked Sendable {
        let line: OwedAnswers
        var number = -1
        let name: String
        /// What the read is of, such as the id a detail read shows. Changed
        /// under the line's lock.
        var arguments: String
        /// The reader that waits for its next answer.
        var puller: CheckedContinuation<Value, any Error>?
        /// Whether the app counts the read as unanswered until its first
        /// answer, as it counts every read but a stream of changes.
        let owesFirstAnswer: Bool
        enum State {
            case open(Open)
            case waitingForTurn(hasAnswered: Bool)
            case ended
        }

        final class Open {
            /// The answers the test owes the reader, first owed first.
            var pending: [Result<Value, any Error>] = []
            /// Answers the test handed on before the reader waited for them.
            var authorized = 0
            /// Whether the last answer handed on has not been taken yet.
            var isOnItsWay = false
            /// How many answers the reader has taken.
            var taken = 0
            /// Whether the read has handed its reader an answer since the app
            /// made it or last moved it.
            var hasAnswered = false
            /// How many of `pending` are answers for what the read moved away
            /// from, which the reader drops.
            var stale = 0
        }

        var state = State.open(Open())

        /// What waits until the reader has caught up with the read.
        var followers: [() -> Void] = []

        /// Whether the reader has taken each answer the read owed and pulled
        /// again, or the read has ended.
        var isCaughtUp: Bool {
            guard let open else { return true }
            return open.pending.isEmpty && !open.isOnItsWay
        }

        /// The waits to resume now that the reader has caught up, none while
        /// it has not. Call under the line's lock.
        func takeFollowers() -> [() -> Void] {
            guard isCaughtUp else { return [] }
            defer { followers = [] }
            return followers
        }

        var open: Open? {
            if case .open(let open) = state { return open }
            return nil
        }

        func openForAnswer(_ result: Result<Value, any Error>) -> Open? {
            switch state {
            case .open(let open): return open
            case .waitingForTurn:
                logSkipped(
                    result,
                    because: "cancellation is waiting for its turn"
                )
            case .ended:
                logSkipped(result, because: "the read has ended")
            }
            return nil
        }

        private func logSkipped(
            _ result: Result<Value, any Error>,
            because reason: String
        ) {
            switch result {
            case .success:
                logger.info(
                    "Skipped an answer for \(self.name) because \(reason)."
                )
            case .failure(let error):
                logger.error(
                    "Skipped a failure for \(self.name) because \(reason). \(String(reflecting: error))"
                )
            }
        }

        init(
            line: OwedAnswers,
            name: String,
            arguments: ReadArguments,
            owesFirstAnswer: Bool
        ) {
            self.line = line
            self.name = name
            self.arguments = arguments.text
            self.owesFirstAnswer = owesFirstAnswer
        }

        var isWaiting: Bool { number >= 0 && puller != nil }

        var waitsForFirstAnswer: Bool {
            guard owesFirstAnswer, isWaiting else { return false }
            switch state {
            case .open(let open): return !open.hasAnswered
            case .waitingForTurn(let hasAnswered): return !hasAnswered
            case .ended: return false
            }
        }

        var openRead: OpenFakeRead? {
            guard open != nil else { return nil }
            return OpenFakeRead(
                read: ObjectIdentifier(self),
                subscription: RecordedCall(name, arguments)
            )
        }

        var isOwed: Bool { owed != nil }

        var owesBeforePull: Bool {
            guard number >= 0, puller == nil, let open else { return false }
            return !open.isOnItsWay && !open.pending.isEmpty
        }

        private var owed: Open? {
            guard isWaiting, let open, !open.pending.isEmpty else { return nil }
            return open
        }

        func untaken() -> (() -> Bool)? {
            guard let open, puller != nil || open.isOnItsWay else { return nil }
            let values = open.pending.count + (open.isOnItsWay ? 1 : 0)
            guard values > 0 else { return nil }
            let last = open.taken + values
            return { self.open !== open || open.taken >= last }
        }

        func takeWaiting() -> (() -> Void)? {
            let puller = self.puller
            let followers = self.followers
            self.puller = nil
            self.followers = []
            guard puller != nil || !followers.isEmpty else { return nil }
            return {
                puller?.resume(throwing: BridgeError.Cancelled)
                for resume in followers { resume() }
            }
        }

        func takeOwed() -> (() -> Void)? {
            guard let owed else { return nil }
            return takeFirst(from: owed)
        }

        func takeFirst(from open: Open) -> () -> Void {
            let puller = self.puller
            self.puller = nil
            let result = open.pending.removeFirst()
            if open.authorized > 0 { open.authorized -= 1 }
            open.isOnItsWay = true
            if open.stale > 0 {
                open.stale -= 1
            }
            else {
                open.hasAnswered = true
            }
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
        /// the app's calls for it. `owesFirstAnswer` is false for a stream of
        /// changes, which the app reads with no first value owed.
        public init(
            line: OwedAnswers,
            name: String = "\(Value.self)",
            arguments: ReadArguments,
            registered: Bool = true,
            owesFirstAnswer: Bool
        ) {
            slot = ReadSlot(
                line: line,
                name: name,
                arguments: arguments,
                owesFirstAnswer: owesFirstAnswer
            )
            if registered { made() }
        }

        /// The app made the read: the line numbers it, once.
        public func made() {
            slot.line.locked {
                if slot.open == nil {
                    slot.state = .open(.init())
                }
            }
            slot.line.readsMade.record(slot.name)
            slot.line.register(slot, named: slot.name)
        }

        /// A call's answer made the read, on the thread that answers the call.
        /// The test hands on one call's answer at a time, so the line numbers
        /// the read at the same place on every run.
        public func madeByCallsAnswer() {
            slot.line.readsMade.record(slot.name)
            slot.line.register(slot, named: slot.name, answeringCall: true)
        }

        /// The read now reads `arguments`: the id or query it moved to. The app
        /// counts a read that a `KeyedDetailReader` moves as unanswered until
        /// the moved read's first answer, so with `awaitsFirstAnswer` the read
        /// waits for a first answer again. It counts no other move, such as a
        /// search read's new query.
        public func reads(
            _ arguments: String,
            awaitsFirstAnswer: Bool = true
        ) {
            slot.line.locked {
                guard slot.arguments != arguments else { return }
                slot.arguments = arguments
                if awaitsFirstAnswer, let open = slot.open {
                    open.hasAnswered = false
                    open.stale = open.pending.count
                }
                slot.line.recount()
            }
        }

        /// The next pull answers `value`, once the test hands it on.
        public func owe(_ value: Value) { oweResult(.success(value)) }

        /// The next pull answers that its read failed with `error`, once the
        /// test hands it on.
        public func owe(failure error: any Error) { oweResult(.failure(error)) }

        func owe(_ result: Result<Value, any Error>) { oweResult(result) }

        /// Owes `value` and hands it on as soon as the reader waits for it.
        public func deliver(_ value: Value) { deliverResult(.success(value)) }

        /// Owes a failed read and hands it on as soon as the reader waits for
        /// it.
        public func fail(_ error: any Error) { deliverResult(.failure(error)) }

        private func oweResult(_ result: Result<Value, any Error>) {
            slot.line.locked {
                guard let open = slot.openForAnswer(result) else { return }
                open.pending.append(result)
                slot.line.recount()
            }
        }

        private func deliverResult(_ result: Result<Value, any Error>) {
            let handOn: (() -> Void)? = slot.line.locked {
                guard let open = slot.openForAnswer(result) else { return nil }
                open.pending.append(result)
                guard slot.puller != nil else {
                    open.authorized += 1
                    slot.line.recount()
                    return nil
                }
                return handOnFirst(from: open)
            }
            handOn?()
        }

        /// Hands on the first owed answer. Call under the line's lock with a
        /// waiting reader.
        private func handOnFirst(from open: ReadSlot<Value>.Open) -> () -> Void
        {
            let resume = slot.takeFirst(from: open)
            slot.line.handedOn()
            slot.line.recount()
            return resume
        }

        public func next() async throws -> Value {
            try await withCheckedThrowingContinuation { continuation in
                defer { resumeFollowers() }
                let handOn: (() -> Void)? = slot.line.locked {
                    if case .ended = slot.state {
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
                    if let open = slot.open, open.authorized > 0 {
                        return handOnFirst(from: open)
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
            try await slot.line.call(
                "\(slot.name).cancel",
                "",
                whenParked: {
                    self.takeLast()
                    if let open = self.slot.open {
                        self.slot.state = .waitingForTurn(
                            hasAnswered: open.hasAnswered
                        )
                    }
                },
                answer: {
                    self.cancel()
                }
            )
        }

        public func cancel() {
            let resume = slot.line.locked {
                takeLast()
                slot.state = .ended
                let resume = slot.takeWaiting()
                slot.line.recount()
                return resume
            }
            resume?()
        }

        /// Returns once the reader has taken each answer the read owes and
        /// pulled again, or the read has ended. The wait takes no turn in the
        /// line and no place in its log of calls.
        public func caughtUp() async {
            let command = UnansweredCommand.current
            await withCheckedContinuation { continuation in
                let waits = slot.line.locked {
                    guard !slot.isCaughtUp else { return false }
                    slot.followers.append {
                        command?.changeWaits(by: -1)
                        continuation.resume()
                    }
                    return true
                }
                if waits {
                    command?.changeWaits(by: 1)
                }
                else {
                    continuation.resume()
                }
            }
        }

        /// Resumes the waits for the reader to catch up, once it has.
        private func resumeFollowers() {
            let followers = slot.line.locked { slot.takeFollowers() }
            for resume in followers { resume() }
        }

        /// The reader has taken the answer last handed on. Call under the
        /// line's lock.
        private func takeLast() {
            if let open = slot.open, open.isOnItsWay {
                open.isOnItsWay = false
                open.taken += 1
                slot.line.answerTaken()
            }
        }
    }
#endif
