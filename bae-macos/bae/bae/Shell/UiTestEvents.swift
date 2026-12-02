#if DEBUG
    import Foundation
    import QuartzCore

    /// The events a UI test waits for. Under the UI-testing environment, the
    /// app writes one line to the file `BAE_UI_TESTING_EVENTS` names at the
    /// moment a change finishes showing; the test's runner watches that file.
    /// Nothing else in the app uses this, and without the variable no event is
    /// written.
    ///
    /// The wire format is one JSON object per line: an `event` and, for the
    /// events that name one, the field below it, a string.
    ///
    /// | `event`            | field      | the change that finished showing     |
    /// |--------------------|------------|--------------------------------------|
    /// | `grid_ready`       |            | the album grid's first rows          |
    /// | `detail_opened`    | `album_id` | a detail opened under its card       |
    /// | `detail_closed`    | `album_id` | a detail closed                      |
    /// | `detail_switched`  | `album_id` | the open detail now shows this album |
    /// | `side_pane_opened` |            | the side pane came to rest open      |
    /// | `side_pane_closed` |            | the side pane came to rest closed    |
    /// | `section_shown`    | `section`  | a section of the main window showed  |
    enum UiTestEvent {
        case gridReady
        case detailOpened(albumId: String)
        case detailClosed(albumId: String)
        case detailSwitched(albumId: String)
        case sidePaneOpened
        case sidePaneClosed
        case sectionShown(section: String)

        /// Writes the event's line, once the main loop has finished the pass
        /// that is running, so a test that wakes on it finds the pass the
        /// change drew.
        func emit() {
            let object: [String: String]
            let posted = CACurrentMediaTime()
            switch self {
            case .gridReady: object = ["event": "grid_ready"]
            case .detailOpened(let id):
                object = ["event": "detail_opened", "album_id": id]
            case .detailClosed(let id):
                object = ["event": "detail_closed", "album_id": id]
            case .detailSwitched(let id):
                object = ["event": "detail_switched", "album_id": id]
            case .sidePaneOpened: object = ["event": "side_pane_opened"]
            case .sidePaneClosed: object = ["event": "side_pane_closed"]
            case .sectionShown(let section):
                object = ["event": "section_shown", "section": section]
            }
            guard
                let path = baeAppProcessEnvironment["BAE_UI_TESTING_EVENTS"]
            else { return }
            DispatchQueue.main.async {
                // The times, on `CACurrentMediaTime`'s clock, that the change
                // finished showing and that the line was written, which a
                // test compares with when it saw the line.
                var object: [String: Any] = object
                object["posted"] = posted
                object["written"] = CACurrentMediaTime()
                guard
                    var line = try? JSONSerialization.data(
                        withJSONObject: object,
                        options: [.sortedKeys]
                    ),
                    let handle = FileHandle(forWritingAtPath: path)
                else { return }
                line.append(10)
                defer { try? handle.close() }
                _ = try? handle.seekToEnd()
                try? handle.write(contentsOf: line)
            }
        }
    }
#endif
