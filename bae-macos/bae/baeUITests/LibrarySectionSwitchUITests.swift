import XCTest

/// The person leaves the library for Import with an album's detail open and
/// comes back, in the running app on a library core built, with real clicks,
/// read from the app's own recording of its grid (`MotionRecording`). The
/// library comes back on its first frame as it left: the detail open at its
/// height, and nothing moving.
final class LibrarySectionSwitchUITests: XCTestCase {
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
        executionTimeAllowance = 240
    }

    @MainActor
    func testLibraryComesBackWithItsDetailOpenAndNothingMoving() throws {
        let folder = FileManager.default.temporaryDirectory
            .appendingPathComponent(UUID().uuidString, isDirectory: true)
        try FileManager.default.createDirectory(
            at: folder,
            withIntermediateDirectories: true
        )
        addTeardownBlock { try FileManager.default.removeItem(at: folder) }
        let recording = MotionRecording(folder: folder)
        let app = try launchApp(
            library: LibraryFixture(albums: Self.albums),
            recordingMotionIn: folder
        )
        let grid = AlbumGrid(app: app)
        XCTAssertTrue(
            waitUntil {
                recording.started
                    && !grid.rowsFromTop(titledFrom: "Album ").isEmpty
            }
        )
        let first = try XCTUnwrap(
            grid.rowsFromTop(titledFrom: "Album ").first?.first
        )
        _ = recording.afterRest(in: self) {
            grid.scrollView.staticTexts
                .matching(NSPredicate(format: "value == %@", first))
                .firstMatch.click()
        }
        let open = try XCTUnwrap(recording.passes().last?.detail)
        XCTAssertGreaterThan(open.height, 40, "the detail opened")
        let window = app.windows.firstMatch

        for round in 1...2 {
            window.sectionTab("Import").click()
            // Import draws no grid, so no pass says when it has appeared.
            Thread.sleep(forTimeInterval: 1)
            let back = recording.afterRest(in: self) {
                window.sectionTab("Library").click()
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
