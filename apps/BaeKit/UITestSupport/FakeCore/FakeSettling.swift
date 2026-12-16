#if DEBUG
    import BaeKitStore
    import Foundation

    /// What the fake core adds to a settle wait, on either Apple app: the
    /// answers it owes and the answers it handed on that the app has not taken.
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

        /// The one wait of the hosted tests on either Apple app: returns once
        /// `readings` consecutive readings find the app settled and `condition`
        /// holds, or throws `SettleTimedOut` naming `what` and what still ran when
        /// `seconds` have passed first.
        ///
        /// `nextReading` waits for the platform's next display frame and the next
        /// idle of the main run loop, and throws when `end` passes first. The
        /// wait reads the app after each: a Core Animation animation runs, and
        /// the fake hands a change to its reads, off the main thread, with
        /// nothing that wakes the main run loop, so a frame wakes it. `unsettled`
        /// is the platform's reading: the windows' work, and the fake's own
        /// answers (`unsettled(line:windowWork:)`) where the screen reads a fake.
        @MainActor
        public static func wait(
            _ what: @autoclosure () -> String,
            within seconds: Double = 5,
            readings: Int = 1,
            nextReading: (ContinuousClock.Instant) async throws -> Void,
            unsettled reading: () -> String?,
            until condition: () throws -> Bool
        ) async throws {
            let end = ContinuousClock.now.advanced(by: .seconds(seconds))
            var calm = 0
            var busy = "the app had not been read"
            while true {
                if ContinuousClock.now >= end {
                    throw SettleTimedOut(
                        what: what(),
                        seconds: seconds,
                        busy: busy
                    )
                }
                try await nextReading(end)
                if let running = reading() {
                    busy = running
                    calm = 0
                    continue
                }
                calm += 1
                guard calm >= readings else { continue }
                if try autoreleasepool(invoking: condition) { return }
                busy = "the app had settled, and the condition did not hold"
            }
        }
    }
#endif
