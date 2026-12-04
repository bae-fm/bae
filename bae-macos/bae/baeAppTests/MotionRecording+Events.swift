import Foundation

@testable import bae

extension MotionRecording {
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
        case scrollRested
    }

    /// How many events there are now: the point a test waits after.
    func mark() -> Int { recorder.events.count }

    /// The album id of each title the grid has drawn.
    func albumIds() -> [String: String] {
        Dictionary(
            recorder.titles.map { ($0.value, $0.key) },
            uniquingKeysWith: { first, _ in first }
        )
    }

    /// Whether `event` is among the events after the first `mark`.
    func has(_ event: Event, since mark: Int = 0) -> Bool {
        let ids = albumIds()
        let announced: UiTestEvent
        switch event {
        case .gridReady: announced = .gridReady
        case .detailOpened(let title):
            guard let id = ids[title] else { return false }
            announced = .detailOpened(albumId: id)
        case .detailClosed(let title):
            guard let id = ids[title] else { return false }
            announced = .detailClosed(albumId: id)
        case .detailSwitched(let title):
            guard let id = ids[title] else { return false }
            announced = .detailSwitched(albumId: id)
        case .sidePaneOpened: announced = .sidePaneOpened
        case .sidePaneClosed: announced = .sidePaneClosed
        case .sectionShown(let section):
            announced = .sectionShown(section: section)
        case .scrollRested: announced = .scrollRested
        }
        return recorder.events.dropFirst(mark)
            .contains { $0.event == announced }
    }

    /// Whether the last event after the first `mark` events is a detail that
    /// opened.
    func lastEventOpenedDetail(since mark: Int) -> Bool {
        if case .detailOpened? = recorder.events.dropFirst(mark).last?.event {
            return true
        }
        return false
    }

    /// Waits for `event` to be announced after the first `mark` events,
    /// whenever it arrived: the recorder keeps every event the app has
    /// announced. The failure says what the app announced instead.
    func waitFor(
        _ event: Event,
        since mark: Int = 0,
        within seconds: Double = 5
    ) async throws {
        try await Wait.until(
            "the app to announce \(event); it announced \(recorder.events.dropFirst(mark).map(\.event))",
            within: seconds
        ) {
            has(event, since: mark)
        }
    }

    /// Waits for a picture of the window to follow the grid's last pass that
    /// changes what the window draws, which a picture of the window shows
    /// once the app has drawn it.
    func picturesCatchUp() async throws {
        try await Wait.until("a picture of the window after the last pass") {
            guard let time = lastChangingPassTime() else { return true }
            return (frames().last?.time ?? 0) > time
        }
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
        let titleOf = recorder.titles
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
