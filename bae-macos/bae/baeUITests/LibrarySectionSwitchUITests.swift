import XCTest

/// The person leaves the library for Import with an album's detail open and
/// comes back, in the running app on a library core built, with real clicks,
/// read from the app's own recording of its grid (`MotionRecording`). The
/// library comes back on its first frame as it left: the detail open at its
/// height, and nothing moving.
final class LibrarySectionSwitchUITests: GridTestCase {
    private static let albums = (0..<12)
        .map { index in
            LibraryFixture.Album(
                title: String(format: "Album %02d", index),
                artists: ["Artist"],
                tracks: (1...8)
                    .map { String(format: "Album %02d Track %d", index, $0) }
            )
        }

    override func setUp() {
        continueAfterFailure = false
    }

    @MainActor
    func testLibraryComesBackWithItsDetailOpenAndNothingMoving() throws {
        let run = try GridApp(self, albums: Self.albums)
        let first = try XCTUnwrap(run.recording.cardRows().first?.first)
        _ = try run.click(
            card: first.title,
            expecting: .detailOpened(first.title)
        )
        let open = try XCTUnwrap(run.recording.passes().last?.detail)
        XCTAssertGreaterThan(open.height, 40, "the detail opened")

        for round in 1...1 {
            _ = try run.change(expecting: .sectionShown("import")) {
                run.window.sectionTab("Import").click()
            }
            // The library is built again: its grid shows its first rows.
            let back = try run.change(expecting: .gridReady) {
                run.window.sectionTab("Library").click()
            }
            let found = Self.problems(of: back.passes, open: open)
            XCTAssertTrue(
                found.isEmpty,
                "round \(round): \(found.count) passes: \(found.prefix(8).joined(separator: " / "))"
            )
        }
    }

    /// Every pass the library draws, from its first, shows the detail where
    /// and as high as `open` has it, and no pass has a motion.
    private static func problems(
        of passes: [MotionRecording.Pass],
        open: CGRect
    ) -> [String] {
        var found: [String] = []
        if passes.isEmpty {
            found.append("the library recorded no pass")
        }
        for pass in passes {
            let at = String(format: "%.3f", pass.time)
            guard let detail = pass.detail else {
                found.append("\(at): no detail")
                continue
            }
            if abs(detail.height - open.height) > 1 {
                found.append(
                    "\(at): the detail is \(Int(detail.height)) high, not \(Int(open.height))"
                )
            }
            if abs(detail.minY - open.minY) > 1 {
                found.append(
                    "\(at): the detail's top is \(Int(detail.minY)), not \(Int(open.minY))"
                )
            }
            if pass.motion {
                found.append("\(at): a motion runs")
            }
        }
        return found
    }
}
