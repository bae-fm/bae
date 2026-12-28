#if DEBUG
    /// What the fake core adds to a settle wait: the answers it owes, the
    /// answers it handed on that the app has not taken, and the app's reads,
    /// images and commands that wait for no answer in the fake, and work
    /// the app still has to finish.
    ///
    /// A test hands the fake's answers on one at a time, and waits for the
    /// screen to settle before it hands on the next, so an interaction counts
    /// the same work on every run. The app has settled when the window has
    /// nothing to lay out, compose or animate, no answer the fake handed on
    /// waits to be taken, each read that the fake owes an answer has pulled
    /// it, the app's reads that wait for a first value and its images that
    /// wait for a picture all wait in the fake, each command the app sent has
    /// ended or waits in the fake for a call's answer, and the fake owes
    /// nothing. Unfinished app work can keep the app from settling while the
    /// fake hands on its next answer.
    public enum FakeSettling {
        /// When a settle wait gives up: once the app takes longer than
        /// `duration` over one answer, or the wait has handed on more than
        /// `mostAnswers`. Each answer that the line hands on gives the app
        /// the whole duration again, so the time that a chain of answers
        /// takes together does not run the wait out. The count ends the wait
        /// of an app that asks for answers without end. The caller reads the
        /// clock.
        public struct Limit {
            /// The answers a wait takes unless it names another count.
            public static let mostAnswers = 1000

            private let duration: Duration
            private let line: OwedAnswers
            private let mostAnswers: Int
            private let began: ContinuousClock.Instant
            private let answersBefore: Int
            private var handedOn: Int
            private var end: ContinuousClock.Instant

            public init(
                _ duration: Duration,
                for line: OwedAnswers,
                mostAnswers: Int = Limit.mostAnswers,
                began: ContinuousClock.Instant = .now
            ) {
                self.duration = duration
                self.line = line
                self.mostAnswers = mostAnswers
                self.began = began
                answersBefore = line.answersHandedOn
                handedOn = answersBefore
                end = began.advanced(by: duration)
            }

            /// The end of the wait, which this reads at `now`: `duration`
            /// after the reading that first saw the last answer handed on.
            /// Once the wait has handed on more than `mostAnswers`, the end
            /// is the wait's start, so that it runs out at its next check, as
            /// at a deadline.
            public mutating func current(
                at now: ContinuousClock.Instant = .now
            ) -> ContinuousClock.Instant {
                if askedWithoutEnd { return began }
                let answered = line.answersHandedOn
                if answered != handedOn {
                    handedOn = answered
                    end = now.advanced(by: duration)
                }
                return end
            }

            /// What the failure of a wait that ran out says the app was
            /// doing: `busy`, and, once the wait handed on more answers than
            /// it takes, that too, with the last calls and reads answered,
            /// which show what the app keeps asking for.
            public func atTheEnd(_ busy: String) -> String {
                guard askedWithoutEnd else { return busy }
                let last = line.lastAnswered.map(\.description)
                return
                    "\(busy); the wait had handed on more than \(mostAnswers) answers, more than a wait takes, the last of them to \(last.joined(separator: ", "))"
            }

            private var askedWithoutEnd: Bool {
                line.answersHandedOn - answersBefore > mostAnswers
            }
        }

        /// Hands on the next answer when the window and the fake are ready.
        @MainActor
        public static func unsettled(line: OwedAnswers, windowWork: String?)
            throws -> String?
        {
            try line.checkForFailure()
            if let pending = pendingWork(line: line, windowWork: windowWork) {
                return pending
            }
            if line.handOnNext() { return "the fake handed on an answer" }
            let pending = line.unanswered.pendingWork
            if pending > 0 {
                return "the app has \(pending) operations to finish"
            }
            return nil
        }

        /// Hands on the fake's answers one at a time until it owes none.
        /// Returns what `drawn` reads before the first answer and after each
        /// one, each time once `taken` has waited for the app to take what
        /// the fake handed on.
        @MainActor
        public static func drawnAtEachAnswer<Value>(
            line: OwedAnswers,
            taken: @MainActor () async throws -> Void,
            drawn: @MainActor () throws -> Value
        ) async throws -> [Value] {
            var steps: [Value] = []
            repeat {
                try await taken()
                steps.append(try drawn())
            } while line.handOnNext()
            return steps
        }

        /// Work that must finish before the test can hand on the next answer.
        @MainActor
        public static func pendingWork(
            line: OwedAnswers,
            windowWork: String?
        ) -> String? {
            if let windowWork { return windowWork }
            let onTheirWay = line.onTheirWay
            if onTheirWay > 0 {
                return
                    "\(onTheirWay) answers the fake handed on wait for the app to take them"
            }
            let owedBeforePull = line.owedBeforePull
            if owedBeforePull > 0 {
                return
                    "\(owedBeforePull) reads have yet to pull an answer the fake owes them"
            }
            let commands = line.unanswered.commandsRunning
            if commands > 0 {
                return "\(commands) commands run in the app"
            }
            let unanswered = line.unanswered.value
            let inTheFake = line.firstAnswersAwaited + line.imagesOwed
            if unanswered > inTheFake {
                return
                    "\(unanswered - inTheFake) reads or images wait for an answer that is not in the fake"
            }
            return nil
        }
    }
#endif
