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
        executionTimeAllowance = 240
    }

    @MainActor
    func testAnotherAlbumOfTheSameRowTakesTheSlot() throws {
        let run = try Run(self, albums: Self.albums(count: 12, tracks: 3))
        let rows = run.grid.rowsFromTop(titledFrom: "Album ")
        let first = rows[0][0]
        let beside = rows[0][1]
        run.open(first)
        let switched = try run.click(beside)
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
        let run = try Run(self, albums: Self.albums(count: 12, tracks: 3))
        let rows = run.grid.rowsFromTop(titledFrom: "Album ")
        run.open(rows[0][0])
        let below = run.grid.rowsFromTop(titledFrom: "Album ")
        // The row under the open detail, whichever the grid lists first
        // below it.
        let next = try XCTUnwrap(
            below.first {
                $0.first.flatMap { run.grid.laidOutFrames(of: $0).first }
                    .map { $0.minY > run.detailBottom() } ?? false
            }
        )
        let switched = try run.click(next[0])
        var found = switched.clickedCardMoves()
        found += switched.panelMovesFromItsCard(clicked: switched.clickedKey)
        found += switched.opensAndClosesTogether()
        XCTAssertTrue(found.isEmpty, found.prefix(8).joined(separator: " / "))
    }

    @MainActor
    func testOldDetailAboveTheViewClosesThereAndOnlyTheOpeningShows() throws {
        let run = try Run(self, albums: Self.albums(count: 40, tracks: 20))
        let rows = run.grid.rowsFromTop(titledFrom: "Album ")
        run.open(rows[0][0])
        // Scroll until the open detail stands above the view.
        run.scrollUntilDetailIsAbove()
        let visible = run.grid.rowsFromTop(titledFrom: "Album ")
        let last = try XCTUnwrap(visible.last?.first)
        let switched = try run.click(last)
        var found = switched.clickedCardMoves()
        found += switched.panelMovesFromItsCard(clicked: switched.clickedKey)
        found += switched.oldDetailStaysOutOfView()
        XCTAssertTrue(found.isEmpty, found.prefix(8).joined(separator: " / "))
    }
}

/// One launch of the app on a library, with its recording.
@MainActor
private struct Run {
    let test: XCTestCase
    let app: XCUIApplication
    let grid: AlbumGrid
    let recording: MotionRecording

    init(_ test: XCTestCase, albums: [LibraryFixture.Album]) throws {
        let folder = FileManager.default.temporaryDirectory
            .appendingPathComponent(UUID().uuidString, isDirectory: true)
        try FileManager.default.createDirectory(
            at: folder,
            withIntermediateDirectories: true
        )
        test.addTeardownBlock {
            try FileManager.default.removeItem(at: folder)
        }
        let recording = MotionRecording(folder: folder)
        let app = try test.launchApp(
            library: LibraryFixture(albums: albums),
            recordingMotionIn: folder
        )
        let grid = AlbumGrid(app: app)
        XCTAssertTrue(
            test.waitUntil {
                recording.started
                    && !grid.rowsFromTop(titledFrom: "Album ").isEmpty
            }
        )
        self.recording = recording
        self.app = app
        self.grid = grid
        self.test = test
    }

    private func card(_ title: String) -> XCUIElement {
        grid.scrollView.staticTexts
            .matching(NSPredicate(format: "value == %@", title))
            .firstMatch
    }

    /// Clicks the card titled `title` and waits for the grid to rest.
    func open(_ title: String) {
        _ = recording.afterRest(in: test) { card(title).click() }
    }

    /// The bottom of the open detail on screen, in screen points.
    func detailBottom() -> CGFloat {
        let window = app.windows.firstMatch.frame
        return window.minY + (recording.passes().last?.detail?.maxY ?? 0)
    }

    /// Clicks the card titled `title` and returns what the grid recorded.
    func click(_ title: String) throws -> Switch {
        let element = card(title)
        let point = CGPoint(x: element.frame.midX, y: element.frame.midY)
        let window = app.windows.firstMatch.frame
        let inWindow = CGPoint(
            x: point.x - window.minX,
            y: point.y - window.minY
        )
        let before = recording.passes().last
        let change = recording.afterRest(in: test) { element.click() }
        let key = before.flatMap { pass in
            pass.slots.first {
                $0.key.hasPrefix("album") && $0.value.contains(inWindow)
            }?
            .key
        }
        return Switch(
            change: change,
            before: before,
            clickedKey: try XCTUnwrap(key, "no card slot at \(inWindow)")
        )
    }

    /// Scrolls the grid down until the open detail stands above the view.
    func scrollUntilDetailIsAbove() {
        for _ in 0..<4 {
            guard let pass = recording.passes().last,
                let detail = pass.detail
            else { return }
            if detail.maxY < pass.visible.minY { return }
            grid.scroll(by: -(detail.maxY - pass.visible.minY + 60))
            Thread.sleep(forTimeInterval: 1)
        }
    }
}

/// What the grid did for one click on a card while a detail was open.
private struct Switch {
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
                ? "the clicked card moved from \(Int(start.minY)) to \(Int(card.minY)) at \(String(format: "%.3f", pass.time))"
                : nil
        }
    }

    /// The passes where a detail panel that is open stands anywhere but
    /// under the clicked card's row or, for the one that closes, away from
    /// the row it stood under: a panel never moves between rows, so each
    /// detail slot keeps its distance below its own row from first to last
    /// pass.
    func panelMovesFromItsCard(clicked: String) -> [String] {
        var tops: [String: Double] = [:]
        var found: [String] = []
        for pass in passes {
            for (key, frame) in pass.slots
            where key.hasPrefix("detail")
                && frame.height > 2
            {
                let top = frame.minY - pass.visible.minY + pass.offset
                if let first = tops[key], abs(top - first) > 2 + abs(pass.shift)
                {
                    found.append(
                        "\(key) moved from \(Int(first)) to \(Int(top)) in the document"
                    )
                    break
                }
                tops[key] = tops[key] ?? top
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
