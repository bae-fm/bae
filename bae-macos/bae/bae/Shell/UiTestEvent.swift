#if DEBUG
    import Foundation

    /// The events a grid test waits for. The app announces one to the test's
    /// `MotionRecorder` at the moment a change finishes showing. Without a
    /// recorder no event is announced.
    ///
    /// | event              | the change that finished showing              |
    /// |--------------------|-----------------------------------------------|
    /// | `gridReady`        | the album grid's first rows                   |
    /// | `detailOpened`     | a detail opened under its card                |
    /// | `detailClosed`     | a detail closed                               |
    /// | `detailSwitched`   | the open detail now shows this album          |
    /// | `sidePaneMoved`    | the side pane's spring began, which the recorder times |
    /// | `sidePaneOpened`   | the side pane came to rest open               |
    /// | `sidePaneClosed`   | the side pane came to rest closed             |
    /// | `sectionShown`     | a section of the main window showed           |
    /// | `scrollRested`     | a scroll of the grid came to rest             |
    /// | `trackRevealed`    | a revealed track's row showed in full view    |
    enum UiTestEvent: Equatable, Sendable {
        case gridReady
        case detailOpened(albumId: String)
        case detailClosed(albumId: String)
        case detailSwitched(albumId: String)
        case sidePaneMoved
        case sidePaneOpened
        case sidePaneClosed
        case sectionShown(section: String)
        case scrollRested
        case trackRevealed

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
