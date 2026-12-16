#if DEBUG
    import BaeKitStore

    /// What the fake core adds to a settle wait: the answers it owes and the
    /// answers it handed on that the app has not taken.
    ///
    /// A test hands the fake's answers on one at a time, and waits for the
    /// screen to settle before it hands on the next, so an interaction counts
    /// the same work on every run. The app has settled when the window has
    /// nothing to lay out, compose or animate, no answer the fake handed on
    /// waits to be taken, the app's reads that wait for a first value and its
    /// images that wait for a picture all wait in the fake, and the fake owes
    /// nothing.
    public enum FakeSettling {
        /// What keeps the app from settling, in words a test's failure shows; nil
        /// once it has settled. `windowWork` is what the platform's window still
        /// has to lay out or animate, nil when nothing. When the window is quiet
        /// and the fake owes an answer, this hands on the next one and says so,
        /// and the wait reads the app again.
        @MainActor
        public static func unsettled(
            line: OwedAnswers,
            windowWork: String?
        ) -> String? {
            if let windowWork { return windowWork }
            let onTheirWay = line.onTheirWay
            if onTheirWay > 0 {
                return
                    "\(onTheirWay) answers the fake handed on wait for the app to take them"
            }
            let unanswered = UnansweredCount.unanswered
            let inTheFake = line.readersWaiting + line.imagesOwed
            if unanswered > inTheFake {
                return
                    "\(unanswered - inTheFake) reads or images wait for an answer that is not in the fake"
            }
            if line.handOnNext() {
                return "the fake handed on an answer"
            }
            return nil
        }
    }
#endif
