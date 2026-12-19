#if DEBUG
    import BaeKitStore

    /// What the fake core adds to a settle wait: the answers it owes, the
    /// answers it handed on that the app has not taken, and the commands the
    /// app sent that have yet to end.
    ///
    /// A test hands the fake's answers on one at a time, and waits for the
    /// screen to settle before it hands on the next, so an interaction counts
    /// the same work on every run. The app has settled when the window has
    /// nothing to lay out, compose or animate, no answer the fake handed on
    /// waits to be taken, the app's reads that wait for a first value and its
    /// images that wait for a picture all wait in the fake, the fake owes
    /// nothing, and each command the app sent has ended or waits for a call
    /// the test holds.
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
            return unansweredCommands(line: line)
        }

        /// The commands the app sent that wait for neither an answer the fake
        /// owes nor a call the test holds, in words; nil when none do. Such a
        /// command still runs in the app, as between two of its calls.
        @MainActor
        private static func unansweredCommands(line: OwedAnswers) -> String? {
            let running = UnansweredCount.commands.value - line.heldCalls
            guard running > 0 else { return nil }
            return "\(running) commands the app sent have yet to end"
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
            let unanswered = line.unanswered.value
            let inTheFake = line.readersWaiting + line.imagesOwed
            if unanswered > inTheFake {
                return
                    "\(unanswered - inTheFake) reads or images wait for an answer that is not in the fake"
            }
            return nil
        }
    }
#endif
