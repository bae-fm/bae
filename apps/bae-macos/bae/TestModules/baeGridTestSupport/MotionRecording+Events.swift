import Foundation

@testable import MacComponents
@testable import ShotsHarness
@testable import baeAppTestSupport

extension MotionRecording {
    // MARK: Events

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
    func has(_ event: UiTestEvent, since mark: Int = 0) -> Bool {
        recorder.events.dropFirst(mark).contains { $0.event == event }
    }

    /// Waits for `event` to be announced after the first `mark` events,
    /// whenever it arrived: the recorder keeps every event the app has
    /// announced. The failure says what the app announced instead.
    func waitFor(
        _ event: UiTestEvent,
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

    /// Waits for a picture of the window that is later than the grid's last
    /// pass that changes what the window draws. The window commits a pass at
    /// the end of the main loop's turn that ran it, so that picture can still
    /// show the grid as it stood before the pass. A test that needs a picture
    /// of the pass itself waits for what the picture shows, as
    /// `GridWindow.waitForCovers()` does.
    func picturesCatchUp() async throws {
        guard recorder.isRecording else { throw PicturesNotRecorded() }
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
                guard let albumId = pass.albums[key],
                    let title = titleOf[albumId],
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

/// A test recorded a stretch whose pictures passed the recorder's cap, so the
/// recorder dropped them.
struct StretchPastCap: Error, CustomStringConvertible {
    let test: String
    let bytes: Int

    var description: String {
        "\(test) records \(bytes / 1_000_000) MB of its window's pictures in one stretch, more than \(MotionRecorder.Pictures.cap / 1_000_000) MB: shorten the stretch"
    }
}

/// A test read the window's pictures, which the window takes only when
/// the test opens it with `pictures: true`.
struct PicturesNotRecorded: Error, CustomStringConvertible {
    var description: String {
        "the window takes pictures only when opened with pictures: true"
    }
}
