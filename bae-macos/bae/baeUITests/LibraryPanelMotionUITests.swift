import XCTest

/// The person opens an album whose detail is taller than the grid's visible
/// area, and closes it, in the running app on a library core built, with real
/// clicks. The app records its own window (`MotionRecording`); on every
/// picture that shows the detail's panel, the panel's top edge stands at its
/// slot's top, so the panel opens and closes with its row and is never drawn
/// above it.
final class LibraryPanelMotionUITests: GridTestCase {
    /// Tracks enough to make the detail taller than the visible area.
    private static let tracks = 60

    private static let albums = (0..<12)
        .map { index in
            LibraryFixture.Album(
                title: String(format: "Album %02d", index),
                artists: ["Artist"],
                tracks: (1...tracks)
                    .map { String(format: "Album %02d Track %d", index, $0) }
            )
        }

    override func setUp() {
        continueAfterFailure = false
    }

    @MainActor
    func testPanelStaysAtTheTopOfItsRowAsItOpensAndCloses() throws {
        let run = try GridApp(self, albums: Self.albums)
        // Every album's detail is taller than the visible area, so the card
        // on top opens one whichever order the list has.
        let title = try XCTUnwrap(run.recording.cardRows().first?.first).title
        let opened = try run.click(card: title, expecting: .detailOpened(title))
        let slot = try XCTUnwrap(opened.passes.last?.detail)
        // Well inside the panel: clear of its rounded corner and its close button.
        let x = Int(slot.maxX) - 70
        let last = try XCTUnwrap(opened.frames.last?.pixels())
        let panel = last.colour(x: x, y: Int(slot.minY) + 20)
        // The panel's drawn top stands a fixed distance below its slot's
        // top at rest, which every frame keeps.
        let inset =
            try XCTUnwrap(last.run(x: x, colour: panel)).lowerBound
            - Int(slot.minY)
        var found = opened.offTop("open", panel: panel, x: x, inset: inset)

        // The open card, clicked again, closes the detail.
        let closed = try run.click(card: title, expecting: .detailClosed(title))
        found += closed.offTop("close", panel: panel, x: x, inset: inset)
        XCTAssertTrue(
            found.isEmpty,
            "\(found.count) frames draw the panel off its slot's top: \(found.prefix(10).joined(separator: " / "))"
        )
    }
}

extension RecordedChange {
    /// The pictures whose panel, found by its colour down column `x`, has its
    /// top anywhere but at its slot's top.
    func offTop(_ step: String, panel: [UInt8], x: Int, inset: Int)
        -> [String]
    {
        let first = frames.first?.time ?? 0
        return frames.compactMap { frame in
            guard
                let pass = passes.last(where: { $0.time <= frame.time }),
                let slot = pass.detail, slot.height > 100,
                let pixels = frame.pixels(),
                let run = pixels.run(
                    x: x,
                    containing: Int(max(slot.minY, pass.visible.minY))
                        + inset + 12,
                    colour: panel
                )
            else { return nil }
            // The panel draws only inside the visible area.
            let top = max(Double(run.lowerBound), pass.visible.minY)
            let slotTop = max(slot.minY, pass.visible.minY) + Double(inset)
            guard abs(top - slotTop) > 2 else { return nil }
            // The part of the picture around the slot's top, for whoever
            // reads the failure (base64 of a PNG).
            if let crop = frame.png(
                of: CGRect(
                    x: max(0, x - 200),
                    y: max(0, Int(slotTop) - 40),
                    width: 216,
                    height: 150
                )
            ) {
                print(
                    "PANEL-CROP \(step) t=\(Int((frame.time - first) * 1000)) top=\(Int(top)) slot=\(Int(slotTop)) \(crop.base64EncodedString())"
                )
            }
            return
                "\(step) t=\(Int((frame.time - first) * 1000))ms: the panel's top is at \(Int(top)), its slot's at \(Int(slotTop))"
        }
    }
}
