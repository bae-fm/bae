import XCTest

/// The running app's album grid: what it draws inside the part of it on
/// screen, and scrolling it. An album's title is on its card and atop its
/// open detail; a track's title is on its row in its album's open detail.
@MainActor
struct AlbumGrid {
    let app: XCUIApplication

    /// The grid's scroll view, which the library mounts only while it shows
    /// its albums.
    var scrollView: XCUIElement {
        app.scrollViews["album-grid"]
    }

    /// Where each text reading `text` is drawn wholly inside the grid's
    /// visible area, top to bottom: nowhere while the library has not
    /// mounted the grid, as while the app is still opening it.
    func frames(of text: String) -> [CGRect] {
        let laidOut = laidOutFrames(of: text)
        guard !laidOut.isEmpty else { return [] }
        let visible = scrollView.frame
        return laidOut.filter { visible.contains($0) }
    }

    /// Where each text reading `text` is laid out in the grid, in view or
    /// scrolled out of it, top to bottom: the grid lays out the rows near
    /// the ones in view too.
    func laidOutFrames(of text: String) -> [CGRect] {
        texts()
            .filter { $0.text == text }
            .map(\.frame)
            .sorted { $0.minY < $1.minY }
    }

    /// Every static text laid out in the grid with its words and frame, from
    /// one snapshot of the grid: reading each element's value and frame
    /// through its own query costs a round trip to the app for each.
    private func texts() -> [(text: String, frame: CGRect)] {
        // The grid is mounted only while the library shows its albums.
        guard scrollView.exists else { return [] }
        let snapshot: any XCUIElementSnapshot
        do {
            snapshot = try scrollView.snapshot()
        }
        catch {
            XCTFail("the album grid's snapshot failed: \(error)")
            return []
        }
        var found: [(text: String, frame: CGRect)] = []
        func collect(_ element: any XCUIElementSnapshot) {
            if element.elementType == .staticText,
                let text = element.value as? String
            {
                found.append((text, element.frame))
            }
            element.children.forEach(collect)
        }
        collect(snapshot)
        return found
    }

    /// Whether text reading `text` is drawn inside the grid's visible area.
    func shows(_ text: String) -> Bool {
        !frames(of: text).isEmpty
    }

    /// Whether `album`'s detail is open under its card: its title is laid out
    /// on both, the detail's below the visible area when the grid is short.
    func isOpen(_ album: String) -> Bool {
        laidOutFrames(of: album).count >= 2
    }

    /// The titles of the album cards from the top of the visible area down,
    /// row by row, each row left to right: the top row is the first whose
    /// titles are not scrolled above the visible area, and the rows the grid
    /// lays out below the visible area follow it, so a grid shorter than
    /// two rows still lists the row under its top one. Every title begins
    /// with `prefix`.
    func rowsFromTop(titledFrom prefix: String) -> [[String]] {
        let top = scrollView.frame.minY
        let titles = texts()
            .filter { $0.text.hasPrefix(prefix) && $0.frame.minY >= top }
            .sorted {
                ($0.frame.minY, $0.frame.minX) < ($1.frame.minY, $1.frame.minX)
            }
        var rows: [(minY: CGFloat, titles: [String])] = []
        for title in titles {
            if let last = rows.last, abs(last.minY - title.frame.minY) < 2 {
                rows[rows.count - 1].titles.append(title.text)
            }
            else {
                rows.append((title.frame.minY, [title.text]))
            }
        }
        return rows.map(\.titles)
    }

    /// Click the middle of the first text reading `text` where the grid lays
    /// it out, which the grid's own frames give, so the click needs no
    /// answer from the element about whether it can be hit.
    func clickCard(of text: String) {
        guard let frame = laidOutFrames(of: text).first else {
            XCTFail(
                "\(text) is not laid out in the grid, so it cannot be clicked"
            )
            return
        }
        let origin = scrollView.frame.origin
        scrollView.coordinate(withNormalizedOffset: .zero)
            .withOffset(
                CGVector(
                    dx: frame.midX - origin.x,
                    dy: frame.midY - origin.y
                )
            )
            .click()
    }

    /// Scroll the grid by `deltaY` points: down when negative.
    func scroll(by deltaY: CGFloat) {
        scrollView.scroll(byDeltaX: 0, deltaY: deltaY)
    }
}

extension XCTestCase {
    /// Whether `condition` holds within the hang guard, checked as the app
    /// runs. A condition that already holds returns at once, without
    /// spending the expectation's polling interval.
    @MainActor
    func waitUntil(_ condition: @escaping () -> Bool) -> Bool {
        if condition() { return true }
        let expectation = XCTNSPredicateExpectation(
            predicate: NSPredicate { _, _ in condition() },
            object: nil
        )
        return XCTWaiter.wait(for: [expectation], timeout: HangGuard.seconds)
            == .completed
    }

    /// Search for `title` in the title bar and pick the result it titles.
    @MainActor
    func pickSearchResult(_ title: String, in app: XCUIApplication) {
        // The field's element type is a search field, so XCUIElement lists
        // it in `searchFields` and not in `textFields`.
        let field = app.searchFields
            .matching(NSPredicate(format: "label == %@", "Search"))
            .firstMatch
        XCTAssertTrue(field.appears())
        field.click()
        field.typeText(title)
        // A result's label is its title, then what its subtitle says.
        let result = app.buttons
            .matching(NSPredicate(format: "label BEGINSWITH %@", "\(title),"))
            .firstMatch
        XCTAssertTrue(
            result.appears(),
            title
        )
        result.click()
    }
}

extension LibraryFixture.Album {
    /// `count` albums titled `Album 000` on, each of one track titled
    /// `Track 000` on, all by one artist.
    static func numbered(_ count: Int) -> [Self] {
        (0..<count)
            .map { index in
                Self(
                    title: String(format: "Album %03d", index),
                    artists: ["Artist"],
                    tracks: [String(format: "Track %03d", index)]
                )
            }
    }
}
