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
