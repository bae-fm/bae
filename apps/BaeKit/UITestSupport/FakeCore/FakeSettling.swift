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
        /// What a settle wait waits for before it looks at the app again.
        public enum Awaited: Sendable {
            case frame
            case idle
            /// The Mac's wait for the window's sheet to take the keys.
            case sheetKeys

            /// What the failure of a wait that ran out while it waited for
            /// this says the app was doing: what the last look `found`, or,
            /// with no look since `start`, that this did not come.
            public func atTheEnd(found: String?, since start: String) -> String
            {
                guard let found else { return "\(missing) since \(start)" }
                return "\(found), and it waited for \(name)"
            }

            private var name: String {
                switch self {
                case .frame: "a frame of the display"
                case .idle: "an idle of the main run loop"
                case .sheetKeys: "the window's sheet to take the keys"
                }
            }

            /// What did not happen when this kept the wait from looking at
            /// the app again.
            fileprivate var missing: String {
                switch self {
                case .frame: "no frame of the display came"
                case .idle: "no idle of the main run loop came"
                case .sheetKeys: "the window's sheet did not take the keys"
                }
            }
        }

        /// When a settle wait gives up: once the app takes longer than
        /// `duration` over one answer, or the wait has handed on more than
        /// `mostAnswers`. Each answer that the line hands on gives the app
        /// the whole duration again, so the time that a chain of answers
        /// takes together does not run the wait out. The count ends the wait
        /// of an app that asks for answers without end. The caller reads the
        /// clock, and notes what each look found, which the failure of a wait
        /// that ran out says.
        public struct Limit {
            /// How long a wait gives the app over one answer unless it names
            /// another time. A busy machine can take more than 5 s over one:
            /// a picture decodes on a thread that waits for a core, and iOS
            /// loads the keyboard on the main thread the first time a field of
            /// the process takes it. A wait ends as soon as the app settles,
            /// so only a wait that fails takes this long.
            public static let answerDuration: Duration = .seconds(30)

            /// The answers a wait takes unless it names another count.
            public static let mostAnswers = 1000

            private let duration: Duration
            private let line: OwedAnswers
            private let mostAnswers: Int
            private let began: ContinuousClock.Instant
            private let answersBefore: Int
            private var handedOn: Int
            private var end: ContinuousClock.Instant
            /// What the last look found the app doing, nil before the first.
            private var found: String?
            /// The count of answers handed on when the last look ended.
            private var handedOnAtLook: Int
            /// Whether the last look handed on an answer.
            private var lastLookAnswered = false

            public init(
                _ duration: Duration = Limit.answerDuration,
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
                handedOnAtLook = answersBefore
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

            /// Notes what a look at the app found it doing, once the look
            /// has read the app and handed on any answer.
            public mutating func looked(found busy: String) {
                let answered = line.answersHandedOn
                lastLookAnswered = answered != handedOnAtLook
                handedOnAtLook = answered
                found = busy
            }

            /// What the failure of a wait that ran out while it waited for
            /// `awaited` says the app was doing (`Awaited.atTheEnd`), where a
            /// look that handed on an answer says nothing of the app after
            /// it. Once the wait handed on more answers than it takes, it
            /// says that too, with the last calls and reads answered, which
            /// show what the app keeps asking for.
            public func atTheEnd(waitingFor awaited: Awaited) -> String {
                if askedWithoutEnd {
                    let last = line.lastAnswered.map(\.description)
                    return
                        "\(found ?? awaited.missing); the wait had handed on more than \(mostAnswers) answers, more than a wait takes, the last of them to \(last.joined(separator: ", "))"
                }
                return awaited.atTheEnd(
                    found: lastLookAnswered ? nil : found,
                    since: line.answersHandedOn == answersBefore
                        ? "the wait began" : "the last answer"
                )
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
