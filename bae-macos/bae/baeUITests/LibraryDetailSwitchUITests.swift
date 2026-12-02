import XCTest

/// The person opens another album while a detail is open, in the running
/// app on a library core built, with real clicks, read from the app's own
/// recording of its grid (`MotionRecording`). One rule holds for every
/// switch: the old detail closes and the new one opens under the clicked
/// card, both on one spring, and the clicked card stays where it stands on
/// screen. In the same row the detail's slot stays and shows the new album;
/// in another row the old slot shrinks while the new one grows, and no
/// panel ever moves between rows.
final class LibraryDetailSwitchUITests: XCTestCase {
    private static func albums(count: Int, tracks: Int)
        -> [LibraryFixture.Album]
    {
        (0..<count)
            .map { index in
                LibraryFixture.Album(
                    title: String(format: "Album %02d", index),
                    artists: ["Artist"],
                    tracks: (1...tracks)
                        .map {
                            String(format: "Album %02d Track %d", index, $0)
                        }
                )
            }
    }

    override func setUp() {
        continueAfterFailure = false
    }

    @MainActor
    func testAnotherAlbumOfTheSameRowTakesTheSlot() throws {
        let run = try GridApp(self, albums: Self.albums(count: 12, tracks: 3))
        let first = try XCTUnwrap(run.recording.cardRows().first)
        _ = try run.click(
            card: first[0].title,
            expecting: .detailOpened(first[0].title)
        )
        let switched = try run.switching(to: first[1].title)
        var found = switched.clickedCardMoves()
        let keys = Set(
            switched.passes.flatMap { $0.slots.keys }
                .filter { $0.hasPrefix("detail") }
        )
        if keys.count != 1 {
            found.append(
                "the detail has \(keys.count) slots, not one: \(keys.sorted())"
            )
        }
        found += switched.panelMovesFromItsCard(clicked: switched.clickedKey)
        XCTAssertTrue(found.isEmpty, found.prefix(8).joined(separator: " / "))
    }

    @MainActor
    func testAnotherRowClosesTheOldDetailWhileTheNewOneOpens() throws {
        let run = try GridApp(self, albums: Self.albums(count: 40, tracks: 3))
        let rows = run.recording.cardRows()
        // The detail of the second row's album is open; the first row's
        // album, above it, is clicked.
        _ = try run.click(
            card: rows[1][0].title,
            expecting: .detailOpened(rows[1][0].title)
        )
        let switched = try run.switching(to: rows[0][0].title)
        var found = switched.clickedCardMoves()
        found += switched.panelMovesFromItsCard(clicked: switched.clickedKey)
        found += switched.opensAndClosesTogether()
        XCTAssertTrue(found.isEmpty, found.prefix(8).joined(separator: " / "))
    }

    @MainActor
    func testOldDetailAboveTheViewClosesThereAndOnlyTheOpeningShows() throws {
        let run = try GridApp(self, albums: Self.albums(count: 40, tracks: 20))
        let first = try XCTUnwrap(run.recording.cardRows().first?.first)
        _ = try run.click(
            card: first.title,
            expecting: .detailOpened(first.title)
        )
        // Scroll until the open detail stands above the view.
        let pass = try XCTUnwrap(run.recording.passes().last)
        let detail = try XCTUnwrap(pass.detail)
        run.app.scrollViews["album-grid"]
            .scroll(
                byDeltaX: 0,
                deltaY: -(detail.maxY - pass.visible.minY + 60)
            )
        XCTAssertTrue(
            run.recording.wait {
                guard let pass = run.recording.passes().last,
                    let detail = pass.detail
                else { return false }
                return detail.maxY < pass.visible.minY
            },
            "the detail did not scroll out of view"
        )
        let rows = run.recording.cardRows()
        let middle = try XCTUnwrap(rows[rows.count / 2].first)
        let switched = try run.switching(to: middle.title)
        var found = switched.clickedCardMoves()
        found += switched.panelMovesFromItsCard(clicked: switched.clickedKey)
        found += switched.oldDetailStaysOutOfView()
        XCTAssertTrue(found.isEmpty, found.prefix(8).joined(separator: " / "))
    }
}

extension GridApp {
    /// Clicks the card titled `title` while a detail is open and waits for
    /// the app to announce the switch.
    func switching(to title: String) throws -> Switch {
        let before = recording.passes().last
        let card = try XCTUnwrap(recording.card(title))
        let change = try change(expecting: .detailSwitched(title)) {
            try click(card: title)
        }
        let key = before.flatMap { pass in
            pass.slots.first {
                $0.key.hasPrefix("album") && $0.value == card.frame
            }?
            .key
        }
        return Switch(
            change: change,
            before: before,
            clickedKey: try XCTUnwrap(key, "no slot for \(title)")
        )
    }
}

/// What the grid did for one click on a card while a detail was open.
struct Switch {
    let change: RecordedChange
    let before: MotionRecording.Pass?
    let clickedKey: String
    var passes: [MotionRecording.Pass] { change.passes }

    /// The passes where the clicked card is not where it stood.
    func clickedCardMoves() -> [String] {
        guard let start = before?.slots[clickedKey] else {
            return ["the clicked card was not in view before the click"]
        }
        return passes.compactMap { pass in
            guard let card = pass.slots[clickedKey] else { return nil }
            return abs(card.minY - start.minY) > 1
                ? "the clicked card moved from \(Int(start.minY)) to \(Int(card.minY)) at \(String(format: "%.3f", pass.time)), offset \(Int(pass.offset)), shift \(Int(pass.shift)), motion \(pass.motion)"
                : nil
        }
    }

    /// The passes where a detail panel that is open stands anywhere but
    /// under the clicked card's row or, for the one that closes, away from
    /// the row it stood under: a panel never moves between rows, so each
    /// detail slot keeps its distance below its own row from first to last
    /// pass.
    func panelMovesFromItsCard(clicked: String) -> [String] {
        var first: [String: (top: Double, pass: MotionRecording.Pass)] = [:]
        var found: [String] = []
        for pass in passes {
            for (key, frame) in pass.slots
            where key.hasPrefix("detail")
                && frame.height > 2
            {
                // `screenY = top - shift - offset`.
                let top =
                    frame.minY - pass.visible.minY + pass.shift
                    + pass.offset
                guard let start = first[key] else {
                    first[key] = (top, pass)
                    continue
                }
                if abs(top - start.top) > 2 {
                    found.append(
                        "\(key) moved from \(Int(start.top)) to \(Int(top)) in the document: at \(String(format: "%.3f", start.pass.time)) y \(Int(start.pass.slots[key]?.minY ?? 0)) offset \(Int(start.pass.offset)) shift \(Int(start.pass.shift)); at \(String(format: "%.3f", pass.time)) y \(Int(frame.minY)) offset \(Int(pass.offset)) shift \(Int(pass.shift)), height \(Int(frame.height))"
                    )
                    break
                }
            }
        }
        return found
    }

    /// The old detail shrinks while the new one grows on the same frames:
    /// at each pass the share the old has closed equals the share the new
    /// has opened.
    func opensAndClosesTogether() -> [String] {
        let keys = Set(
            passes.flatMap { $0.slots.keys }
                .filter { $0.hasPrefix("detail") }
        )
        guard keys.count == 2, let start = before else {
            return ["the switch has \(keys.count) detail slots, not two"]
        }
        guard let old = keys.first(where: { start.slots[$0] != nil }),
            let new = keys.first(where: { $0 != old }),
            let oldHeight = start.slots[old]?.height,
            let newHeight = passes.last?.slots[new]?.height, newHeight > 40
        else { return ["the switch's slots are not an old and a new one"] }
        return passes.compactMap { pass in
            let closed = 1 - (pass.slots[old]?.height ?? 0) / oldHeight
            let opened = (pass.slots[new]?.height ?? 0) / newHeight
            return abs(closed - opened) > 0.08
                ? "at \(String(format: "%.3f", pass.time)) the old detail has closed \(Int(closed * 100))% and the new one opened \(Int(opened * 100))%"
                : nil
        }
    }

    /// No pass draws the old detail in view: it closes above the view.
    func oldDetailStaysOutOfView() -> [String] {
        guard let start = before, let old = start.detail else { return [] }
        return passes.compactMap { pass in
            guard
                let slot = pass.slots.first(where: {
                    $0.key.hasPrefix("detail") && $0.value.height > 2
                        && abs($0.value.minY - old.minY) < 1
                })?
                .value
            else { return nil }
            return slot.maxY > pass.visible.minY
                ? "the old detail shows in view at \(String(format: "%.3f", pass.time))"
                : nil
        }
    }
}
