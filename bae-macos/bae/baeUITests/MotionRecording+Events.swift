import Foundation
import XCTest

extension MotionRecording {
    /// Has `app` record its window and write its events here.
    func configure(_ app: XCUIApplication) {
        app.launchEnvironment["BAE_UI_TESTING_MOTION_FOLDER"] = folder.path
        // The app writes the events a test waits for to this file.
        FileManager.default.createFile(atPath: eventsFile.path, contents: nil)
        app.launchEnvironment["BAE_UI_TESTING_EVENTS"] = eventsFile.path
    }

    // MARK: Events

    /// What the app announces once a change has finished showing, with the
    /// album's title, or the section's name.
    enum Event: Equatable {
        case gridReady
        case detailOpened(String)
        case detailClosed(String)
        case detailSwitched(String)
        case sidePaneOpened
        case sidePaneClosed
        case sectionShown(String)
    }

    var eventsFile: URL { folder.appendingPathComponent("events.jsonl") }

    func lines(of file: URL) -> [[String: Any]] {
        guard let text = try? String(contentsOf: file, encoding: .utf8) else {
            return []
        }
        return text.split(separator: "\n")
            .compactMap {
                try? JSONSerialization.jsonObject(with: Data($0.utf8))
                    as? [String: Any]
            }
    }

    /// The facts the app wrote so far, a line each.
    func facts() -> [[String: Any]] {
        lines(of: folder.appendingPathComponent("facts.jsonl"))
    }

    /// The events written so far, as core writes them.
    func events() -> [[String: Any]] { lines(of: eventsFile) }

    /// How many events there are now: the point a test waits after.
    func mark() -> Int { events().count }

    /// The album id of each title the grid has drawn.
    func albumIds() -> [String: String] {
        var ids: [String: String] = [:]
        for line in facts() {
            if let id = line["albumId"] as? String,
                let title = line["title"] as? String
            {
                ids[title] = id
            }
        }
        return ids
    }

    /// Whether `event` is among the events after the first `mark`.
    func has(_ event: Event, since mark: Int = 0) -> Bool {
        let ids = albumIds()
        let name: String
        var field: (String, String?)?
        switch event {
        case .gridReady: name = "grid_ready"
        case .detailOpened(let title):
            name = "detail_opened"
            field = ("album_id", ids[title])
        case .detailClosed(let title):
            name = "detail_closed"
            field = ("album_id", ids[title])
        case .detailSwitched(let title):
            name = "detail_switched"
            field = ("album_id", ids[title])
        case .sidePaneOpened: name = "side_pane_opened"
        case .sidePaneClosed: name = "side_pane_closed"
        case .sectionShown(let section):
            name = "section_shown"
            field = ("section", section)
        }
        return events().dropFirst(mark)
            .contains { line in
                guard line["event"] as? String == name else { return false }
                guard let (key, value) = field else { return true }
                return value != nil && line[key] as? String == value
            }
    }

    /// Returns once the app has laid out nothing and announced nothing for
    /// `quiet` seconds: after a scroll the person made, which announces no
    /// event. The window's pictures are not watched, because their files go
    /// on being written while the recorder encodes the frames it has; a grid
    /// that still lays out after `within` seconds returns false.
    func settle(quiet: TimeInterval = 0.5, within: TimeInterval = 4) -> Bool {
        let woken = DispatchSemaphore(value: 0)
        let watching = watchers(pictures: false) { woken.signal() }
        defer { watching() }
        let deadline = Date().addingTimeInterval(within)
        while woken.wait(timeout: .now() + quiet) == .success {
            if Date() > deadline { return false }
        }
        return true
    }

    /// Calls `wake` on each write to the app's files; the result stops it.
    private func watchers(
        pictures: Bool = true,
        _ wake: @escaping @Sendable () -> Void
    ) -> () -> Void {
        var sources: [DispatchSourceFileSystemObject] = []
        var descriptors: [Int32] = []
        var watched = [
            folder.appendingPathComponent("facts.jsonl"), eventsFile,
        ]
        if pictures {
            watched += [folder, folder.appendingPathComponent("frames")]
        }
        for url in watched {
            let descriptor = open(url.path, O_EVTONLY)
            guard descriptor >= 0 else { continue }
            descriptors.append(descriptor)
            let source = DispatchSource.makeFileSystemObjectSource(
                fileDescriptor: descriptor,
                eventMask: [.write, .extend],
                queue: .global()
            )
            source.setEventHandler(handler: wake)
            source.resume()
            sources.append(source)
        }
        return { [sources, descriptors] in
            for source in sources { source.cancel() }
            for descriptor in descriptors { close(descriptor) }
        }
    }

    /// How long a change that the test causes can take to finish and post its
    /// event: the longest spring, with a margin of a few seconds. Events are
    /// deterministic, so a missing one fails at once after this.
    static let eventWait: TimeInterval = 5

    /// Wakes the test on each write to the app's files, and returns once
    /// `condition` holds: no polling, and no wait for a time without change.
    /// `timeout` is how long the condition may take.
    func wait(
        timeout: TimeInterval = MotionRecording.eventWait,
        until condition: @escaping @Sendable () -> Bool
    ) -> Bool {
        if condition() { return true }
        let woken = DispatchSemaphore(value: 0)
        let watching = watchers { woken.signal() }
        defer { watching() }
        let deadline = DispatchTime.now() + timeout
        while !condition() {
            if woken.wait(timeout: deadline) == .timedOut {
                return condition()
            }
        }
        return true
    }

    /// Waits for `event` to be written after the first `mark` events,
    /// whenever it arrived: the file holds every event the app has posted.
    func waitFor(
        _ event: Event,
        since mark: Int = 0,
        within timeout: TimeInterval = MotionRecording.eventWait
    ) -> Bool {
        wait(timeout: timeout) { self.has(event, since: mark) }
    }

    /// Waits for a picture of the window to follow the grid's last pass that
    /// changes what the window draws, which a picture of the window shows
    /// once the app has drawn it. Returns whether one did; a test that
    /// reads pictures says so when none did.
    @discardableResult
    func picturesCatchUp(within timeout: TimeInterval = 2) -> Bool {
        let caught = wait(timeout: timeout) {
            guard let time = self.lastChangingPassTime() else { return true }
            return (self.frames().last?.time ?? 0) > time
        }
        if !caught {
            let frames = self.frames()
            print(
                "PICTURES did not catch up: \(frames.count) pictures, the last \(Int(((frames.last?.time ?? 0) - (self.lastChangingPassTime() ?? 0)) * 1000)) ms after the last changing pass"
            )
        }
        return caught
    }

    /// When the last pass that moved anything happened: the pictures of the
    /// window show the change once one comes after it, and a pass that moves
    /// nothing draws no picture.
    func lastChangingPassTime() -> Double? {
        let all = passes()
        for index in all.indices.reversed() {
            guard index > 0 else { return all[index].time }
            let pass = all[index]
            let before = all[index - 1]
            if pass.looksDifferent(from: before) {
                return pass.time
            }
        }
        return nil
    }

    // MARK: Cards

    /// One card in the grid's last pass, in points from the window's top left.
    struct Card {
        let title: String
        let frame: CGRect
    }

    /// The cards the last pass draws wholly inside the visible area, row by
    /// row from the top, each row left to right.
    func cardRows() -> [[Card]] {
        guard let pass = passes().last else { return [] }
        let titleOf = Dictionary(
            albumIds().map { ($0.value, $0.key) },
            uniquingKeysWith: { first, _ in first }
        )
        let cards = pass.slots
            .compactMap { key, frame -> Card? in
                // An album's slot is named `album("<id>", sectionId: nil)`.
                let parts = key.split(separator: "\"")
                guard key.hasPrefix("album("), parts.count > 1,
                    let title = titleOf[String(parts[1])],
                    pass.visible.contains(frame)
                else { return nil }
                return Card(title: title, frame: frame)
            }
            .sorted {
                ($0.frame.minY, $0.frame.minX) < ($1.frame.minY, $1.frame.minX)
            }
        var rows: [[Card]] = []
        for card in cards {
            if let last = rows.last?.first,
                abs(last.frame.minY - card.frame.minY) < 2
            {
                rows[rows.count - 1].append(card)
            }
            else {
                rows.append([card])
            }
        }
        return rows
    }

    /// The slot name the pass gives the card of the album titled `title`.
    func key(of title: String, in pass: Pass) -> String? {
        guard let id = albumIds()[title] else { return nil }
        return pass.slots.keys.first { $0.hasPrefix("album(\"\(id)\"") }
    }

    /// The card titled `title` in the last pass.
    func card(_ title: String) -> Card? {
        cardRows().flatMap { $0 }.first { $0.title == title }
    }
}
