#if DEBUG
    import Foundation

    /// The events a grid test waits for where the app's settled signal
    /// (`Settled`) cannot see the end: AppKit ends a scroll of the person's
    /// wheel on its own schedule, once it has waited for the gesture's last
    /// events, and a track's reveal ends as its row's 3 s flash begins,
    /// which the signal waits out. The app announces one to the test's
    /// `MotionRecorder` at the moment the change finishes. Without a
    /// recorder no event is announced.
    ///
    /// | event              | the change                                    |
    /// |--------------------|-----------------------------------------------|
    /// | `sidePaneMoved`    | the side pane's spring began, which the recorder times |
    /// | `scrollRested`     | a scroll of the grid came to rest             |
    /// | `trackRevealed`    | a revealed track's row showed in full view    |
    public enum UiTestEvent: Equatable, Sendable {
        case sidePaneMoved
        case scrollRested
        case trackRevealed

        /// Announces the event once the main loop has finished the pass that
        /// is running, so a test that wakes on it finds the pass the change
        /// drew.
        public func emit(to recorder: MotionRecorder?) {
            DispatchQueue.main.async {
                MainActor.assumeIsolated {
                    recorder?.announce(self)
                }
            }
        }
    }
#endif
