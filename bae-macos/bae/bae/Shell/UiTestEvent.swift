#if DEBUG
    import Foundation

    /// The events a grid test waits for where the app's settled signal
    /// (`Settled`) cannot see the end: AppKit ends a scroll of the person's
    /// wheel on its own schedule, once it has waited for the gesture's last
    /// events. The app announces one to the test's `MotionRecorder` at the
    /// moment the change finishes. Without a recorder no event is announced.
    ///
    /// | event              | the change                                    |
    /// |--------------------|-----------------------------------------------|
    /// | `sidePaneMoved`    | the side pane's spring began, which the recorder times |
    /// | `scrollRested`     | a scroll of the grid finished, at rest        |
    enum UiTestEvent: Equatable, Sendable {
        case sidePaneMoved
        case scrollRested

        /// Announces the event once the main loop has finished the pass that
        /// is running, so a test that wakes on it finds the pass the change
        /// drew.
        func emit(to recorder: MotionRecorder?) {
            DispatchQueue.main.async {
                MainActor.assumeIsolated {
                    recorder?.announce(self)
                }
            }
        }
    }
#endif
